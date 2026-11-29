//! Generación y validación local de XML VERI*FACTU (RegistroAlta / RegistroAnulacion).
//!
//! - Construye XML según namespaces AEAT (`SuministroLR` + `SuministroInformacion`).
//! - Calcula huellas SHA-256 del material de registro (encadenado con factura previa).
//! - Valida contra XSD bundled vía `tools/validate-verifactu-xsd.ps1` (Windows).
//!
//! No envía a la AEAT: eso lo hace el sidecar (`services::verifactu_submit`). En modo
//! VERI*FACTU los registros no se firman (RD 1007/2023 art. 16.3); basta la huella.

use crate::db::{InvoicePdfData, PreviousInvoiceLink};
use crate::domain::fabricante;
use crate::domain::tax::VatTreatment;
use chrono::{DateTime, Datelike};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const NS_SF_LR: &str = "https://www2.agenciatributaria.gob.es/static_files/common/internet/dep/aplicaciones/es/aeat/tike/cont/ws/SuministroLR.xsd";
const NS_SF: &str = "https://www2.agenciatributaria.gob.es/static_files/common/internet/dep/aplicaciones/es/aeat/tike/cont/ws/SuministroInformacion.xsd";
const NS_DS: &str = "http://www.w3.org/2000/09/xmldsig#";

/// Rutas al script PowerShell y al directorio `resources/xsd/verifactu`.
#[derive(Debug, Clone)]
pub struct VerifactuXsdAssets {
    pub script_path: PathBuf,
    pub schema_dir: PathBuf,
}

impl VerifactuXsdAssets {
    /// Comprueba que existan el script, el dir de schemas y `SuministroLR.xsd`.
    pub fn new(script_path: PathBuf, schema_dir: PathBuf) -> Result<Self, String> {
        if !script_path.exists() {
            return Err(format!(
                "VERI*FACTU XSD validator script not found: {}",
                script_path.display()
            ));
        }
        if !schema_dir.exists() {
            return Err(format!(
                "VERI*FACTU XSD schema directory not found: {}",
                schema_dir.display()
            ));
        }
        let root_schema = schema_dir.join("SuministroLR.xsd");
        if !root_schema.exists() {
            return Err(format!(
                "VERI*FACTU XSD root schema not found: {}",
                root_schema.display()
            ));
        }

        Ok(Self {
            script_path,
            schema_dir,
        })
    }
}

/// Genera XML Alta y lo escribe en un path nuevo (sin validar XSD).
pub fn write_verifactu_xml_draft(
    target_path: &str,
    invoice: &InvoicePdfData,
    previous: Option<&PreviousInvoiceLink>,
) -> Result<(), String> {
    let xml = build_verifactu_xml_draft(invoice, previous)?;
    write_xml(target_path, xml)
}

/// Persistencia fail-safe: no sobrescribe; crea padres si faltan.
fn write_xml(target_path: &str, xml: String) -> Result<(), String> {
    let path = PathBuf::from(target_path);
    if path.exists() {
        return Err("target XML already exists".to_string());
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|err| format!("XML directory error: {err}"))?;
    }

    fs::write(path, xml).map_err(|err| format!("XML write error: {err}"))
}

/// N4: copia archivada del registro, `<app_data>/registros/<año>/<NIF>_<NumSerieFactura>-<tipo>.xml`
/// (RD 1007/2023 art. 8.2.c: conservar los registros generados). El NIF separa empresas con la misma
/// serie; lo que no sea letra, dígito, `-`, `_` o `.` (p. ej. el `/` de `F2026/0012`) pasa a `_`.
pub fn archive_xml_path(
    app_data: &Path,
    fiscal_year: i32,
    issuer_tax_id: &str,
    num_serie: &str,
    record_type: &str,
) -> PathBuf {
    let safe = |value: &str| -> String {
        value
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.') {
                    c
                } else {
                    '_'
                }
            })
            .collect()
    };
    app_data
        .join("registros")
        .join(fiscal_year.to_string())
        .join(format!(
            "{}_{}-{}.xml",
            safe(issuer_tax_id),
            safe(num_serie),
            safe(record_type)
        ))
}

/// Escribe la copia archivada. Nunca sobrescribe: la ruta sale de `db::free_archive_path`, y si
/// aun así existe (otra copia de la app escribiendo a la vez) falla en vez de pisar un registro.
pub fn write_archive_xml(path: &Path, xml: &str) -> Result<(), String> {
    use std::io::Write;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|err| format!("XML archive directory error: {err}"))?;
    }
    fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .and_then(|mut file| file.write_all(xml.as_bytes()))
        .map_err(|err| format!("XML archive write error: {err}"))
}

/// Alta + validación XSD; si falla, borra el XML escrito.
pub fn write_verifactu_xml_draft_validated(
    target_path: &str,
    invoice: &InvoicePdfData,
    previous: Option<&PreviousInvoiceLink>,
    assets: &VerifactuXsdAssets,
) -> Result<(), String> {
    write_verifactu_xml_draft(target_path, invoice, previous)?;
    let path = PathBuf::from(target_path);
    if let Err(err) = validate_verifactu_xml_file(&path, assets) {
        let _ = fs::remove_file(&path);
        return Err(err);
    }
    Ok(())
}

/// Anulación + validación XSD (requiere enlace a registro previo).
pub fn write_verifactu_anulacion_xml_draft_validated(
    target_path: &str,
    invoice: &InvoicePdfData,
    previous: &PreviousInvoiceLink,
    generated_at: &str,
    flags: AnulacionFlags,
    assets: &VerifactuXsdAssets,
) -> Result<(), String> {
    let xml = build_verifactu_anulacion_xml_draft(invoice, previous, generated_at, flags)?;
    write_xml(target_path, xml)?;
    let path = PathBuf::from(target_path);
    if let Err(err) = validate_verifactu_xml_file(&path, assets) {
        let _ = fs::remove_file(&path);
        return Err(err);
    }
    Ok(())
}

/// Invoca el validador PowerShell local contra el XSD bundled.
pub fn validate_verifactu_xml_file(path: &Path, assets: &VerifactuXsdAssets) -> Result<(), String> {
    if !path.exists() {
        return Err(format!("VERI*FACTU XML not found: {}", path.display()));
    }

    let output = Command::new("powershell")
        .arg("-NoProfile")
        .arg("-ExecutionPolicy")
        .arg("Bypass")
        .arg("-File")
        .arg(&assets.script_path)
        .arg("-XmlPath")
        .arg(path)
        .arg("-SchemaDir")
        .arg(&assets.schema_dir)
        .output()
        .map_err(|err| format!("VERI*FACTU XSD validator error: {err}"))?;

    if output.status.success() {
        return Ok(());
    }

    Err(format!(
        "VERI*FACTU XSD validation failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    ))
}

/// Resuelve assets en árbol de desarrollo (`tools/` + `resources/xsd/verifactu`).
pub fn dev_verifactu_xsd_assets() -> Result<VerifactuXsdAssets, String> {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let app_root = manifest_dir
        .parent()
        .ok_or_else(|| "cannot resolve CumpleFactura app root".to_string())?;
    VerifactuXsdAssets::new(
        app_root.join("tools").join("validate-verifactu-xsd.ps1"),
        manifest_dir.join("resources").join("xsd").join("verifactu"),
    )
}

/// T9a: marca `Incidencia=S` en la Cabecera de un XML ya generado y validado.
/// - Orden HAC/1177/2024, art. 16.4, párr. 1.º: los mensajes con registros afectados por una
///   incidencia técnica lo avisan «dentro del campo habilitado a tal efecto» (anexo ap. 4):
///   `Cabecera/RemisionVoluntaria/Incidencia` (Diseño de registro, hoja 1, fila 7).
/// - XSD `SuministroInformacion`, `CabeceraType`: `ObligadoEmision`, `Representante?`,
///   `RemisionVoluntaria?` (`FechaFinVeriFactu?`, `Incidencia?`), `RemisionRequerimiento?`.
/// - Solo cambia la Cabecera: `RegistroFactura` queda igual byte a byte y la huella no cambia
///   (especificación de huella, ap. a y b: solo usa campos de `RegistroAlta`/`RegistroAnulacion`).
///
/// Idempotente. Espera los prefijos `sfLR:`/`sf:` que usa este módulo.
pub fn with_incidencia(xml: &str) -> Result<String, String> {
    const MARK: &str = "<sf:Incidencia>S</sf:Incidencia>";
    let start = xml
        .find("<sfLR:Cabecera>")
        .ok_or("incidencia_cabecera_not_found")?;
    let end = start
        + xml[start..]
            .find("</sfLR:Cabecera>")
            .ok_or("incidencia_cabecera_not_found")?;
    let cabecera = &xml[start..end];
    if cabecera.contains(MARK) {
        return Ok(xml.to_string());
    }
    if cabecera.contains("<sf:Incidencia>N</sf:Incidencia>") {
        let marked = cabecera.replacen("<sf:Incidencia>N</sf:Incidencia>", MARK, 1);
        return Ok(format!("{}{marked}{}", &xml[..start], &xml[end..]));
    }
    // `Incidencia` es el último hijo de `RemisionVoluntaria`: va justo antes de su cierre.
    let (at, insert) = match cabecera.find("</sf:RemisionVoluntaria>") {
        Some(pos) => (start + pos, MARK.to_string()),
        None => {
            let after = ["</sf:Representante>", "</sf:ObligadoEmision>"]
                .iter()
                .find_map(|tag| cabecera.find(tag).map(|pos| pos + tag.len()))
                .ok_or("incidencia_obligado_emision_not_found")?;
            (
                start + after,
                format!(
                    "\n    <sf:RemisionVoluntaria>\n      {MARK}\n    </sf:RemisionVoluntaria>"
                ),
            )
        }
    };
    Ok(format!("{}{insert}{}", &xml[..at], &xml[at..]))
}

/// Serializa `RegFactuSistemaFacturacion` con un `RegistroAlta` a partir de la factura emitida.
pub fn build_verifactu_xml_draft(
    invoice: &InvoicePdfData,
    previous: Option<&PreviousInvoiceLink>,
) -> Result<String, String> {
    let current_invoice_number = invoice_num_serie(invoice)?;
    let issued_at = invoice
        .issued_at
        .as_deref()
        .ok_or_else(|| "VERI*FACTU XML requires issued_at".to_string())?;
    let generated_at = record_generated_at(invoice)?;
    let expedition_date = aeat_date(issued_at)?;
    let description = operation_description(invoice);
    let invoice_type = registro_alta_invoice_type(invoice)?;
    let fiscal_hash = calculate_invoice_registro_alta_hash(invoice, previous)?;
    let mut xml = String::new();

    xml.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    xml.push_str(&format!(
        "<sfLR:RegFactuSistemaFacturacion xmlns:sfLR=\"{}\" xmlns:sf=\"{}\" xmlns:ds=\"{}\">\n",
        NS_SF_LR, NS_SF, NS_DS
    ));
    xml.push_str("  <sfLR:Cabecera>\n");
    xml.push_str("    <sf:ObligadoEmision>\n");
    push_text(&mut xml, 6, "sf:NombreRazon", &invoice.company_legal_name);
    push_text(&mut xml, 6, "sf:NIF", &invoice.company_tax_id);
    xml.push_str("    </sf:ObligadoEmision>\n");
    xml.push_str("  </sfLR:Cabecera>\n");
    xml.push_str("  <sfLR:RegistroFactura>\n");
    xml.push_str("    <sf:RegistroAlta>\n");
    push_text(&mut xml, 6, "sf:IDVersion", "1.0");
    xml.push_str("      <sf:IDFactura>\n");
    push_text(&mut xml, 8, "sf:IDEmisorFactura", &invoice.company_tax_id);
    push_text(&mut xml, 8, "sf:NumSerieFactura", current_invoice_number);
    push_text(&mut xml, 8, "sf:FechaExpedicionFactura", &expedition_date);
    xml.push_str("      </sf:IDFactura>\n");
    push_text(
        &mut xml,
        6,
        "sf:NombreRazonEmisor",
        &invoice.company_legal_name,
    );
    push_text(&mut xml, 6, "sf:TipoFactura", invoice_type);
    push_rectification_info(&mut xml, invoice)?;
    // D5: la recapitulativa (varios albaranes) no lleva FechaOperacion; las fechas de cada
    // albarán van en sus líneas del PDF. Pendiente de confirmar con la AEAT antes de homologar.
    if !invoice.is_recapitulative {
        push_text(&mut xml, 6, "sf:FechaOperacion", &expedition_date);
    }
    push_text(&mut xml, 6, "sf:DescripcionOperacion", &description);
    push_recipient(&mut xml, invoice, invoice_type)?;
    push_tax_breakdown(&mut xml, invoice)?;
    push_text(&mut xml, 6, "sf:CuotaTotal", &money(invoice.tax_cents));
    push_text(&mut xml, 6, "sf:ImporteTotal", &money(invoice.total_cents));
    xml.push_str("      <sf:Encadenamiento>\n");
    if let Some(previous) = previous {
        let previous_date = aeat_date(&previous.issued_at)?;
        xml.push_str("        <sf:RegistroAnterior>\n");
        push_text(&mut xml, 10, "sf:IDEmisorFactura", &previous.company_tax_id);
        push_text(&mut xml, 10, "sf:NumSerieFactura", &previous.num_serie);
        push_text(&mut xml, 10, "sf:FechaExpedicionFactura", &previous_date);
        push_text(
            &mut xml,
            10,
            "sf:Huella",
            &previous.fiscal_hash.to_uppercase(),
        );
        xml.push_str("        </sf:RegistroAnterior>\n");
    } else {
        push_text(&mut xml, 8, "sf:PrimerRegistro", "S");
    }
    xml.push_str("      </sf:Encadenamiento>\n");
    push_system_info(&mut xml, invoice);
    push_text(&mut xml, 6, "sf:FechaHoraHusoGenRegistro", generated_at);
    push_text(&mut xml, 6, "sf:TipoHuella", "01");
    push_text(&mut xml, 6, "sf:Huella", &fiscal_hash);
    xml.push_str("    </sf:RegistroAlta>\n");
    xml.push_str("  </sfLR:RegistroFactura>\n");
    xml.push_str("</sfLR:RegFactuSistemaFacturacion>\n");

    Ok(xml)
}

/// Indicadores opcionales del `RegistroAnulacion` (Diseño de registro VERI*FACTU,
/// hoja 3 y cuadro B «Cuadro Operativa Anulación»). Ninguno entra en la huella.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AnulacionFlags {
    /// La anulación anterior de esta factura fue rechazada: `RechazoPrevio=S`
    /// («Anulación por rechazo»).
    pub rechazo_previo: bool,
    /// El alta no consta en la AEAT: `SinRegistroPrevio=S` («Anulación sin registro
    /// previo»; con `rechazo_previo`, «Anulación por rechazo sin registro previo»).
    pub sin_registro_previo: bool,
}

/// Serializa un `RegistroAnulacion` enlazado a la cadena previa. Orden del XSD
/// (`RegistroFacturacionAnulacionType`): `IDFactura`, `SinRegistroPrevio`,
/// `RechazoPrevio`, `Encadenamiento`.
pub fn build_verifactu_anulacion_xml_draft(
    invoice: &InvoicePdfData,
    previous: &PreviousInvoiceLink,
    generated_at: &str,
    flags: AnulacionFlags,
) -> Result<String, String> {
    let invoice_number = invoice_num_serie(invoice)?;
    let issued_at = invoice
        .issued_at
        .as_deref()
        .ok_or_else(|| "VERI*FACTU anulacion XML requires issued_at".to_string())?;
    let expedition_date = aeat_date(issued_at)?;
    let previous_date = aeat_date(&previous.issued_at)?;
    let previous_invoice_number = previous.num_serie.as_str();
    let cancellation_hash =
        calculate_invoice_registro_anulacion_hash(invoice, &previous.fiscal_hash, generated_at)?;
    let mut xml = String::new();

    xml.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    xml.push_str(&format!(
        "<sfLR:RegFactuSistemaFacturacion xmlns:sfLR=\"{}\" xmlns:sf=\"{}\" xmlns:ds=\"{}\">\n",
        NS_SF_LR, NS_SF, NS_DS
    ));
    xml.push_str("  <sfLR:Cabecera>\n");
    xml.push_str("    <sf:ObligadoEmision>\n");
    push_text(&mut xml, 6, "sf:NombreRazon", &invoice.company_legal_name);
    push_text(&mut xml, 6, "sf:NIF", &invoice.company_tax_id);
    xml.push_str("    </sf:ObligadoEmision>\n");
    xml.push_str("  </sfLR:Cabecera>\n");
    xml.push_str("  <sfLR:RegistroFactura>\n");
    xml.push_str("    <sf:RegistroAnulacion>\n");
    push_text(&mut xml, 6, "sf:IDVersion", "1.0");
    xml.push_str("      <sf:IDFactura>\n");
    push_text(
        &mut xml,
        8,
        "sf:IDEmisorFacturaAnulada",
        &invoice.company_tax_id,
    );
    push_text(&mut xml, 8, "sf:NumSerieFacturaAnulada", invoice_number);
    push_text(
        &mut xml,
        8,
        "sf:FechaExpedicionFacturaAnulada",
        &expedition_date,
    );
    xml.push_str("      </sf:IDFactura>\n");
    if flags.sin_registro_previo {
        push_text(&mut xml, 6, "sf:SinRegistroPrevio", "S");
    }
    if flags.rechazo_previo {
        push_text(&mut xml, 6, "sf:RechazoPrevio", "S");
    }
    xml.push_str("      <sf:Encadenamiento>\n");
    xml.push_str("        <sf:RegistroAnterior>\n");
    push_text(&mut xml, 10, "sf:IDEmisorFactura", &previous.company_tax_id);
    push_text(&mut xml, 10, "sf:NumSerieFactura", previous_invoice_number);
    push_text(&mut xml, 10, "sf:FechaExpedicionFactura", &previous_date);
    push_text(
        &mut xml,
        10,
        "sf:Huella",
        &previous.fiscal_hash.to_uppercase(),
    );
    xml.push_str("        </sf:RegistroAnterior>\n");
    xml.push_str("      </sf:Encadenamiento>\n");
    push_system_info(&mut xml, invoice);
    push_text(&mut xml, 6, "sf:FechaHoraHusoGenRegistro", generated_at);
    push_text(&mut xml, 6, "sf:TipoHuella", "01");
    push_text(&mut xml, 6, "sf:Huella", &cancellation_hash);
    xml.push_str("    </sf:RegistroAnulacion>\n");
    xml.push_str("  </sfLR:RegistroFactura>\n");
    xml.push_str("</sfLR:RegFactuSistemaFacturacion>\n");

    Ok(xml)
}

/// Huella Alta desde datos de factura + enlace previo.
pub fn calculate_invoice_registro_alta_hash(
    invoice: &InvoicePdfData,
    previous: Option<&PreviousInvoiceLink>,
) -> Result<String, String> {
    IssuedAlta {
        issuer_tax_id: &invoice.company_tax_id,
        invoice_number: invoice_num_serie(invoice)?,
        issued_at: invoice
            .issued_at
            .as_deref()
            .ok_or_else(|| "VERI*FACTU hash requires issued_at".to_string())?,
        generated_at: record_generated_at(invoice)?,
        tax_cents: invoice.tax_cents,
        total_cents: invoice.total_cents,
        invoice_type: registro_alta_invoice_type(invoice)?,
        previous_hash: previous.map(|item| item.fiscal_hash.as_str()),
    }
    .hash()
}

/// Factura emitida tal y como entra en la huella de su RegistroAlta.
pub struct IssuedAlta<'a> {
    pub issuer_tax_id: &'a str,
    /// `NumSerieFactura` guardado en la factura.
    pub invoice_number: &'a str,
    /// RFC 3339; solo da la fecha de expedición.
    pub issued_at: &'a str,
    /// `FechaHoraHusoGenRegistro`: momento de generación del registro (reloj del sistema).
    pub generated_at: &'a str,
    pub tax_cents: i64,
    pub total_cents: i64,
    /// `TipoFactura` AEAT (F1, F2, R1…).
    pub invoice_type: &'a str,
    pub previous_hash: Option<&'a str>,
}

impl IssuedAlta<'_> {
    pub fn hash(&self) -> Result<String, String> {
        Ok(AltaHash {
            issuer_tax_id: self.issuer_tax_id,
            invoice_number: self.invoice_number,
            expedition_date: &aeat_date(self.issued_at)?,
            invoice_type: self.invoice_type,
            tax_total: &money(self.tax_cents),
            invoice_total: &money(self.total_cents),
            previous_hash: self.previous_hash,
            generated_at: self.generated_at,
        }
        .hash())
    }
}

/// Campos de la huella de RegistroAlta, ya en el formato del documento técnico AEAT.
pub struct AltaHash<'a> {
    pub issuer_tax_id: &'a str,
    pub invoice_number: &'a str,
    pub expedition_date: &'a str,
    pub invoice_type: &'a str,
    pub tax_total: &'a str,
    pub invoice_total: &'a str,
    pub previous_hash: Option<&'a str>,
    pub generated_at: &'a str,
}

impl AltaHash<'_> {
    pub fn hash(&self) -> String {
        aeat_hash(&[
            ("IDEmisorFactura", self.issuer_tax_id),
            ("NumSerieFactura", self.invoice_number),
            ("FechaExpedicionFactura", self.expedition_date),
            ("TipoFactura", self.invoice_type),
            ("CuotaTotal", self.tax_total),
            ("ImporteTotal", self.invoice_total),
            ("Huella", &self.previous_hash.unwrap_or("").to_uppercase()),
            ("FechaHoraHusoGenRegistro", self.generated_at),
        ])
    }
}

/// Huella Anulación desde factura + previo.
pub fn calculate_invoice_registro_anulacion_hash(
    invoice: &InvoicePdfData,
    previous_hash: &str,
    generated_at: &str,
) -> Result<String, String> {
    let issued_at = invoice
        .issued_at
        .as_deref()
        .ok_or_else(|| "VERI*FACTU anulacion hash requires issued_at".to_string())?;
    calculate_issued_invoice_registro_anulacion_hash(
        &invoice.company_tax_id,
        invoice_num_serie(invoice)?,
        issued_at,
        previous_hash,
        generated_at,
    )
}

/// Huella Anulación para factura emitida.
pub fn calculate_issued_invoice_registro_anulacion_hash(
    issuer_tax_id: &str,
    invoice_number: &str,
    issued_at: &str,
    previous_hash: &str,
    generated_at: &str,
) -> Result<String, String> {
    Ok(AnulacionHash {
        issuer_tax_id,
        invoice_number,
        expedition_date: &aeat_date(issued_at)?,
        previous_hash,
        generated_at,
    }
    .hash())
}

/// Campos de la huella de RegistroAnulacion en formato AEAT.
pub struct AnulacionHash<'a> {
    pub issuer_tax_id: &'a str,
    pub invoice_number: &'a str,
    pub expedition_date: &'a str,
    pub previous_hash: &'a str,
    pub generated_at: &'a str,
}

impl AnulacionHash<'_> {
    pub fn hash(&self) -> String {
        aeat_hash(&[
            ("IDEmisorFacturaAnulada", self.issuer_tax_id),
            ("NumSerieFacturaAnulada", self.invoice_number),
            ("FechaExpedicionFacturaAnulada", self.expedition_date),
            ("Huella", &self.previous_hash.to_uppercase()),
            ("FechaHoraHusoGenRegistro", self.generated_at),
        ])
    }
}

/// SHA-256 en mayúsculas de `Campo1=valor1&Campo2=valor2…`, el material de huella
/// del documento técnico de la AEAT. Cada valor va sin espacios alrededor.
fn aeat_hash(fields: &[(&str, &str)]) -> String {
    let material = fields
        .iter()
        .map(|(name, value)| format!("{name}={}", value.trim()))
        .collect::<Vec<_>>()
        .join("&");
    fiscal_contract::sha256_hex(material.as_bytes()).to_uppercase()
}

/// Bloque Desglose del XML Alta: un `DetalleDesglose` por calificación, tipo y recargo, con
/// las sumas guardadas en las líneas (las facturas ya emitidas dan el mismo XML).
///
/// - Impuesto `01` (IVA) y ClaveRegimen `01` (régimen general) siempre: IGIC, IPSI y los
///   regímenes especiales no están implementados (listas L1 y L8A de la Orden HAC/1177/2024).
/// - S1: tipo, cuota y, si lo hay, recargo de equivalencia.
/// - S2: tipo y cuota a 0; la cuota la declara el destinatario (Ley 37/1992 art. 84.Uno.2º).
/// - E1–E6 (`OperacionExenta`), N1 y N2: solo la base o el importe no sujeto.
fn push_tax_breakdown(xml: &mut String, invoice: &InvoicePdfData) -> Result<(), String> {
    let mut groups: BTreeMap<(VatTreatment, i64, i64), (i64, i64, i64)> = BTreeMap::new();
    for line in &invoice.lines {
        let entry = groups
            .entry((
                line.vat_treatment,
                line.tax_rate_basis_points,
                line.surcharge_rate_basis_points,
            ))
            .or_insert((0, 0, 0));
        entry.0 += line.taxable_base_cents;
        entry.1 += line.tax_cents;
        entry.2 += line.surcharge_cents;
    }
    // XSD: `DetalleDesglose` maxOccurs="12".
    if groups.len() > 12 {
        return Err(format!("desglose_too_many_groups:{}", groups.len()));
    }

    xml.push_str("      <sf:Desglose>\n");
    for ((treatment, rate, surcharge_rate), (base, tax, surcharge)) in groups {
        xml.push_str("        <sf:DetalleDesglose>\n");
        push_text(xml, 10, "sf:Impuesto", "01");
        push_text(xml, 10, "sf:ClaveRegimen", "01");
        if treatment.is_exempt() {
            push_text(xml, 10, "sf:OperacionExenta", treatment.code());
        } else {
            push_text(xml, 10, "sf:CalificacionOperacion", treatment.code());
        }
        let charges_vat = matches!(treatment, VatTreatment::S1 | VatTreatment::S2);
        if charges_vat {
            push_text(xml, 10, "sf:TipoImpositivo", &rate_value(rate));
        }
        push_text(xml, 10, "sf:BaseImponibleOimporteNoSujeto", &money(base));
        if charges_vat {
            push_text(xml, 10, "sf:CuotaRepercutida", &money(tax));
        }
        if surcharge_rate != 0 {
            push_text(
                xml,
                10,
                "sf:TipoRecargoEquivalencia",
                &rate_value(surcharge_rate),
            );
            push_text(xml, 10, "sf:CuotaRecargoEquivalencia", &money(surcharge));
        }
        xml.push_str("        </sf:DetalleDesglose>\n");
    }
    xml.push_str("      </sf:Desglose>\n");
    Ok(())
}

/// Bloque FacturasRectificadas / TipoRectificativa si aplica.
fn push_rectification_info(xml: &mut String, invoice: &InvoicePdfData) -> Result<(), String> {
    if invoice.kind != "Rectifying" {
        return Ok(());
    }
    let source = invoice
        .rectified_invoice
        .as_ref()
        .ok_or_else(|| "rectifying VERI*FACTU XML requires rectified invoice link".to_string())?;
    let rectification_method = invoice
        .rectification_method
        .as_deref()
        .ok_or_else(|| "rectifying VERI*FACTU XML requires rectification method".to_string())?;
    let source_date = aeat_date(&source.issued_at)?;

    push_text(xml, 6, "sf:TipoRectificativa", rectification_method);
    xml.push_str("      <sf:FacturasRectificadas>\n");
    xml.push_str("        <sf:IDFacturaRectificada>\n");
    push_text(xml, 10, "sf:IDEmisorFactura", &source.company_tax_id);
    push_text(xml, 10, "sf:NumSerieFactura", &source.num_serie);
    push_text(xml, 10, "sf:FechaExpedicionFactura", &source_date);
    xml.push_str("        </sf:IDFacturaRectificada>\n");
    xml.push_str("      </sf:FacturasRectificadas>\n");
    if rectification_method == "S" {
        xml.push_str("      <sf:ImporteRectificacion>\n");
        push_text(
            xml,
            8,
            "sf:BaseRectificada",
            &money(source.taxable_base_cents),
        );
        // CuotaRectificada es solo IVA; el recargo va aparte (`DesgloseRectificacionType`).
        push_text(
            xml,
            8,
            "sf:CuotaRectificada",
            &money(source.tax_cents - source.surcharge_cents),
        );
        if source.surcharge_cents != 0 {
            push_text(
                xml,
                8,
                "sf:CuotaRecargoRectificado",
                &money(source.surcharge_cents),
            );
        }
        xml.push_str("      </sf:ImporteRectificacion>\n");
    }
    Ok(())
}

/// Bloque Destinatarios. La simplificada (F2) no lo lleva: RD 1619/2012 art. 7.1 no exige
/// identificar al destinatario y la AEAT rechaza el bloque en F2 (validaciones de `TipoFactura`).
/// Cliente español: `NIF`; extranjero: `IDOtro` (CodigoPais, IDType L7, ID).
fn push_recipient(
    xml: &mut String,
    invoice: &InvoicePdfData,
    invoice_type: &str,
) -> Result<(), String> {
    if invoice_type == "F2" {
        return Ok(());
    }
    xml.push_str("      <sf:Destinatarios>\n");
    xml.push_str("        <sf:IDDestinatario>\n");
    push_text(xml, 10, "sf:NombreRazon", &invoice.customer_display_name);
    match invoice
        .customer_id_type
        .as_deref()
        .filter(|value| !value.is_empty())
    {
        None if invoice.customer_country_code == "ES" => {
            push_text(xml, 10, "sf:NIF", &invoice.customer_tax_id)
        }
        // Cliente extranjero guardado antes de N2, sin tipo de identificación.
        None => return Err("foreign_customer_id_type_required".to_string()),
        Some(id_type) => {
            xml.push_str("          <sf:IDOtro>\n");
            push_text(xml, 12, "sf:CodigoPais", &invoice.customer_country_code);
            push_text(xml, 12, "sf:IDType", id_type);
            push_text(xml, 12, "sf:ID", &invoice.customer_tax_id);
            xml.push_str("          </sf:IDOtro>\n");
        }
    }
    xml.push_str("        </sf:IDDestinatario>\n");
    xml.push_str("      </sf:Destinatarios>\n");
    Ok(())
}

/// Bloque SistemaInformatico: datos del productor del SIF, no del emisor (Orden HAC/1177/2024,
/// «Diseño de registro», bloque `SistemaInformatico` y su nota).
fn push_system_info(xml: &mut String, invoice: &InvoicePdfData) {
    xml.push_str("      <sf:SistemaInformatico>\n");
    push_text(xml, 8, "sf:NombreRazon", fabricante::RAZON_SOCIAL);
    push_text(xml, 8, "sf:NIF", fabricante::NIF);
    push_text(
        xml,
        8,
        "sf:NombreSistemaInformatico",
        fabricante::NOMBRE_SISTEMA,
    );
    push_text(xml, 8, "sf:IdSistemaInformatico", fabricante::ID_SISTEMA);
    push_text(xml, 8, "sf:Version", fabricante::VERSION);
    push_text(
        xml,
        8,
        "sf:NumeroInstalacion",
        &format!("LOCAL-{}", invoice.company_tax_id),
    );
    // Solo VERI*FACTU: la app no firma registros (RD 1007/2023 art. 16.3), así que no puede
    // funcionar como «NO VERI*FACTU», que exige firma electrónica.
    push_text(xml, 8, "sf:TipoUsoPosibleSoloVerifactu", "S");
    // La app admite varias empresas (obligados tributarios) con facturación independiente.
    push_text(xml, 8, "sf:TipoUsoPosibleMultiOT", "S");
    // Sale de las empresas que hay en la base; el usuario no lo elige («Diseño de registro»).
    let multiple_ot = if invoice.multiple_ot { "S" } else { "N" };
    push_text(xml, 8, "sf:IndicadorMultiplesOT", multiple_ot);
    xml.push_str("      </sf:SistemaInformatico>\n");
}

/// Emite un elemento XML de texto escapado con indentación.
fn push_text(xml: &mut String, indent: usize, tag: &str, value: &str) {
    xml.push_str(&" ".repeat(indent));
    xml.push('<');
    xml.push_str(tag);
    xml.push('>');
    xml.push_str(&escape_xml(value));
    xml.push_str("</");
    xml.push_str(tag);
    xml.push_str(">\n");
}

fn operation_description(invoice: &InvoicePdfData) -> String {
    let text = if invoice.lines.is_empty() {
        invoice.title()
    } else {
        invoice
            .lines
            .iter()
            .map(|line| line.description.as_str())
            .collect::<Vec<_>>()
            .join("; ")
    };
    text.chars().take(500).collect()
}

/// Convierte RFC3339 / ISO a fecha AEAT `dd-mm-yyyy`.
pub(crate) fn aeat_date(value: &str) -> Result<String, String> {
    let dt = DateTime::parse_from_rfc3339(value)
        .map_err(|err| format!("invalid issued_at for AEAT date: {err}"))?;
    Ok(format!(
        "{:02}-{:02}-{:04}",
        dt.day(),
        dt.month(),
        dt.year()
    ))
}

/// `NumSerieFactura` guardado al emitir; nunca se recompone a partir de serie y número.
pub(crate) fn invoice_num_serie(invoice: &InvoicePdfData) -> Result<&str, String> {
    invoice
        .num_serie
        .as_deref()
        .ok_or_else(|| "VERI*FACTU requires an issued invoice number".to_string())
}

/// `FechaHoraHusoGenRegistro` del alta, guardado en `fiscal_records` al emitir.
fn record_generated_at(invoice: &InvoicePdfData) -> Result<&str, String> {
    invoice
        .record_generated_at
        .as_deref()
        .ok_or_else(|| "VERI*FACTU requires the Alta record generation time".to_string())
}

/// `FechaHoraHusoGenRegistro` = ahora, con el huso horario del sistema (`2024-01-01T19:20:30+01:00`).
pub fn generated_at_now() -> String {
    chrono::Local::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, false)
}

/// El registro nuevo no puede ser anterior al último de la cadena. También exige que el texto no
/// ordene antes (la cabeza de la cadena se elige ordenando `generated_at`): en el cambio de hora
/// de octubre pide esperar en lugar de encadenar mal.
pub fn check_generated_at_after(previous: Option<&str>, generated_at: &str) -> Result<(), String> {
    let current = DateTime::parse_from_rfc3339(generated_at)
        .map_err(|err| format!("invalid FechaHoraHusoGenRegistro: {err}"))?;
    let Some(previous) = previous else {
        return Ok(());
    };
    let previous_instant = DateTime::parse_from_rfc3339(previous)
        .map_err(|err| format!("invalid previous FechaHoraHusoGenRegistro: {err}"))?;
    if current < previous_instant || generated_at < previous {
        return Err(format!("clock_before_previous_record:{previous}"));
    }
    Ok(())
}

/// Importe AEAT con 2 decimales desde céntimos.
pub(crate) fn money(cents: i64) -> String {
    let sign = if cents < 0 { "-" } else { "" };
    let abs = cents.abs();
    format!("{}{}.{:02}", sign, abs / 100, abs % 100)
}

/// Tipo impositivo desde basis points (p.ej. 2100 → 21.00).
fn rate_value(basis_points: i64) -> String {
    let sign = if basis_points < 0 { "-" } else { "" };
    let abs = basis_points.abs();
    format!("{}{}.{:02}", sign, abs / 100, abs % 100)
}

fn registro_alta_invoice_type(invoice: &InvoicePdfData) -> Result<&'static str, String> {
    registro_alta_invoice_type_for_kind(&invoice.kind, invoice.rectification_reason_code.as_deref())
}

/// Mapea kind interno → TipoFactura AEAT (F1, R1…).
pub fn registro_alta_invoice_type_for_kind(
    kind: &str,
    rectification_reason_code: Option<&str>,
) -> Result<&'static str, String> {
    match kind {
        "Complete" => Ok("F1"),
        "Simplified" => Ok("F2"),
        "Rectifying" => match rectification_reason_code {
            Some("R1") => Ok("R1"),
            Some("R2") => Ok("R2"),
            Some("R3") => Ok("R3"),
            Some("R4") => Ok("R4"),
            Some("R5") => Ok("R5"),
            _ => Err("rectifying VERI*FACTU Alta requires R1-R5 reason code".to_string()),
        },
        other => Err(format!(
            "unsupported invoice kind for VERI*FACTU Alta: {other}"
        )),
    }
}

fn escape_xml(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::{InvoicePdfData, InvoicePdfLine, RectifiedInvoiceLink};
    use crate::services::pdf::tests::sample_invoice;

    fn invoice() -> InvoicePdfData {
        InvoicePdfData {
            company_legal_name: "Demo & Test SL".to_string(),
            customer_display_name: "Cliente <Uno>".to_string(),
            number: Some(7),
            fiscal_hash: Some("a".repeat(64)),
            issued_at: Some("2026-05-28T12:00:00Z".to_string()),
            num_serie: Some("A-7".to_string()),
            record_generated_at: Some("2026-05-28T12:00:00Z".to_string()),
            lines: vec![InvoicePdfLine {
                description: "Servicio & soporte".to_string(),
                quantity: 1,
                unit_price_cents: 10_000,
                discount_rate_basis_points: 0,
                taxable_base_cents: 10_000,
                tax_rate_basis_points: 2_100,
                tax_cents: 2_100,
                ..Default::default()
            }],
            ..sample_invoice()
        }
    }

    fn rectifying_invoice() -> InvoicePdfData {
        let mut invoice = invoice();
        invoice.id = "i2".to_string();
        invoice.number = Some(8);
        invoice.num_serie = Some("A-8".to_string());
        invoice.kind = "Rectifying".to_string();
        invoice.rectifies_invoice_id = Some("i1".to_string());
        invoice.rectification_reason_code = Some("R4".to_string());
        invoice.rectification_method = Some("I".to_string());
        invoice.taxable_base_cents = -1_000;
        invoice.tax_cents = -210;
        invoice.total_cents = -1_210;
        invoice.fiscal_hash = None;
        invoice.lines = vec![InvoicePdfLine {
            description: "Rectificacion parcial".to_string(),
            quantity: 1,
            unit_price_cents: -1_000,
            discount_rate_basis_points: 0,
            taxable_base_cents: -1_000,
            tax_rate_basis_points: 2_100,
            tax_cents: -210,
            ..Default::default()
        }];
        invoice.rectified_invoice = Some(RectifiedInvoiceLink {
            company_tax_id: "B00000000".to_string(),
            series: "A".to_string(),
            number: 7,
            num_serie: "A-7".to_string(),
            issued_at: "2026-05-28T12:00:00Z".to_string(),
            taxable_base_cents: 10_000,
            tax_cents: 2_100,
            surcharge_cents: 0,
        });
        invoice
    }

    fn previous_link() -> PreviousInvoiceLink {
        PreviousInvoiceLink {
            company_tax_id: "B00000000".to_string(),
            series: "A".to_string(),
            number: 7,
            num_serie: "A-7".to_string(),
            issued_at: "2026-05-28T12:00:00Z".to_string(),
            fiscal_hash: "a".repeat(64),
        }
    }

    /// Fijados con el código anterior a R2: las facturas normales no cambian ni un byte.
    const NORMAL_FIXTURE: &str = include_str!("testdata/verifactu_alta_normal.xml");
    const RECTIFYING_FIXTURE: &str = include_str!("testdata/verifactu_alta_rectificativa.xml");
    const FECHA_OPERACION: &str = "      <sf:FechaOperacion>28-05-2026</sf:FechaOperacion>\n";

    fn with_operational_fields(mut invoice: InvoicePdfData) -> InvoicePdfData {
        invoice.notes = "Observaciones que no son fiscales".to_string();
        invoice.due_date = Some("2026-06-30".to_string());
        invoice.paid_cents = 500;
        invoice.recurring_label = Some("Cuota".to_string());
        invoice.company_logo_path = Some("logo.png".to_string());
        invoice
    }

    #[test]
    fn normal_invoice_xml_is_byte_identical_to_pre_r2_and_ignores_notes() {
        let normal = build_verifactu_xml_draft(&invoice(), None).expect("xml");
        assert_eq!(normal, NORMAL_FIXTURE);
        let with_notes =
            build_verifactu_xml_draft(&with_operational_fields(invoice()), None).expect("xml");
        assert_eq!(with_notes, NORMAL_FIXTURE);
        let previous = previous_link();
        for source in [
            rectifying_invoice(),
            with_operational_fields(rectifying_invoice()),
        ] {
            let xml = build_verifactu_xml_draft(&source, Some(&previous)).expect("xml");
            assert_eq!(xml, RECTIFYING_FIXTURE);
        }
        assert_eq!(
            calculate_invoice_registro_alta_hash(&invoice(), None).expect("hash"),
            calculate_invoice_registro_alta_hash(&with_operational_fields(invoice()), None)
                .expect("hash")
        );
    }

    #[test]
    fn recapitulative_xml_only_drops_fecha_operacion() {
        let mut recap = invoice();
        recap.is_recapitulative = true;
        let xml = build_verifactu_xml_draft(&recap, None).expect("xml");
        assert!(NORMAL_FIXTURE.contains(FECHA_OPERACION));
        assert_eq!(xml, NORMAL_FIXTURE.replace(FECHA_OPERACION, ""));
    }

    /// Con PowerShell en el PATH (Windows o Linux con `pwsh`); si no, se salta.
    #[test]
    fn recapitulative_xml_passes_local_xsd_contract() {
        if Command::new("powershell").arg("-Version").output().is_err() {
            eprintln!("powershell no disponible: XSD de la recapitulativa sin validar");
            return;
        }
        let mut recap = invoice();
        recap.is_recapitulative = true;
        let target =
            std::env::temp_dir().join(format!("cumplefactura-recap-{}.xml", uuid::Uuid::new_v4()));
        let xml = build_verifactu_xml_draft(&recap, None).expect("xml");
        let assets = dev_verifactu_xsd_assets().expect("dev xsd assets");
        std::fs::write(&target, &xml).expect("write");
        let result = validate_verifactu_xml_file(&target, &assets);
        // Control negativo: el validador de verdad rechaza un TipoFactura inexistente.
        std::fs::write(&target, xml.replace(">F1<", ">ZZ<")).expect("write broken");
        let broken = validate_verifactu_xml_file(&target, &assets);
        let _ = std::fs::remove_file(&target);
        result.expect("recapitulative XML should pass local XSD contract");
        assert!(broken.is_err(), "validator must reject invalid XML");
    }

    /// Desde `<sfLR:RegistroFactura>` hasta el final: lo que no puede cambiar la marca.
    fn registro(xml: &str) -> &str {
        &xml[xml.find("<sfLR:RegistroFactura>").expect("registro")..]
    }

    #[test]
    fn incidencia_only_touches_the_cabecera_and_is_idempotent() {
        let alta = build_verifactu_xml_draft(&invoice(), None).expect("alta");
        let anulacion = build_verifactu_anulacion_xml_draft(
            &invoice(),
            &previous_link(),
            "2026-05-28T12:05:00Z",
            AnulacionFlags::default(),
        )
        .expect("anulacion");
        for xml in [alta, anulacion] {
            let marked = with_incidencia(&xml).expect("marked");
            assert!(marked.contains(
                "</sf:ObligadoEmision>\n    <sf:RemisionVoluntaria>\n      <sf:Incidencia>S</sf:Incidencia>\n    </sf:RemisionVoluntaria>\n  </sfLR:Cabecera>"
            ));
            assert_eq!(
                registro(&marked),
                registro(&xml),
                "huella y registro intactos"
            );
            assert_eq!(with_incidencia(&marked).expect("again"), marked);
        }
    }

    /// Cabecera con `Representante` y con `RemisionVoluntaria` ya informada (XSD `CabeceraType`).
    fn cabeceras() -> (String, String) {
        let alta = build_verifactu_xml_draft(&invoice(), None).expect("alta");
        let representante = alta.replace(
            "</sf:ObligadoEmision>\n",
            "</sf:ObligadoEmision>\n    <sf:Representante>\n      <sf:NombreRazon>Asesor</sf:NombreRazon>\n      <sf:NIF>B00000000</sf:NIF>\n    </sf:Representante>\n",
        );
        let voluntaria = alta.replace(
            "</sf:ObligadoEmision>\n",
            "</sf:ObligadoEmision>\n    <sf:RemisionVoluntaria>\n      <sf:FechaFinVeriFactu>31-12-2026</sf:FechaFinVeriFactu>\n    </sf:RemisionVoluntaria>\n",
        );
        (representante, voluntaria)
    }

    #[test]
    fn incidencia_goes_after_representante_and_inside_remision_voluntaria() {
        let (representante, voluntaria) = cabeceras();
        let marked = with_incidencia(&representante).expect("representante");
        assert!(marked.contains("</sf:Representante>\n    <sf:RemisionVoluntaria>"));
        assert_eq!(registro(&marked), registro(&representante));
        let marked = with_incidencia(&voluntaria).expect("voluntaria");
        assert!(marked.contains(
            "</sf:FechaFinVeriFactu>\n    <sf:Incidencia>S</sf:Incidencia></sf:RemisionVoluntaria>"
        ));
        assert_eq!(marked.matches("<sf:RemisionVoluntaria>").count(), 1);
        assert!(with_incidencia("<sfLR:RegistroFactura/>").is_err());
    }

    /// Con PowerShell en el PATH; si no, se salta (como la recapitulativa).
    #[test]
    fn incidencia_xml_passes_local_xsd_contract() {
        if Command::new("powershell").arg("-Version").output().is_err() {
            eprintln!("powershell no disponible: XSD de Incidencia sin validar");
            return;
        }
        let assets = dev_verifactu_xsd_assets().expect("dev xsd assets");
        let (representante, voluntaria) = cabeceras();
        let alta = build_verifactu_xml_draft(&invoice(), None).expect("alta");
        for xml in [alta, representante, voluntaria] {
            let target = std::env::temp_dir().join(format!(
                "cumplefactura-incidencia-{}.xml",
                uuid::Uuid::new_v4()
            ));
            std::fs::write(&target, with_incidencia(&xml).expect("marked")).expect("write");
            let result = validate_verifactu_xml_file(&target, &assets);
            let _ = std::fs::remove_file(&target);
            result.expect("XML with Incidencia should pass local XSD contract");
        }
    }

    #[test]
    fn builds_registro_alta_xml_shape() {
        let xml = build_verifactu_xml_draft(&invoice(), None).expect("xml");

        assert!(xml.contains("<sfLR:RegFactuSistemaFacturacion"));
        assert!(xml.contains("<sf:IDVersion>1.0</sf:IDVersion>"));
        assert!(xml.contains("<sf:TipoFactura>F1</sf:TipoFactura>"));
        assert!(xml.contains("<sf:FechaExpedicionFactura>28-05-2026</sf:FechaExpedicionFactura>"));
        assert!(xml.contains("<sf:PrimerRegistro>S</sf:PrimerRegistro>"));
        assert!(xml.contains("Demo &amp; Test SL"));
        assert!(xml.contains("Cliente &lt;Uno&gt;"));
        assert!(xml.contains("<sf:TipoHuella>01</sf:TipoHuella>"));
    }

    #[test]
    fn calculates_official_aeat_first_registro_alta_hash_example() {
        let hash = AltaHash {
            issuer_tax_id: "89890001K",
            invoice_number: "12345678/G33",
            expedition_date: "01-01-2024",
            invoice_type: "F1",
            tax_total: "12.35",
            invoice_total: "123.45",
            previous_hash: None,
            generated_at: "2024-01-01T19:20:30+01:00",
        }
        .hash();

        assert_eq!(
            hash,
            "3C464DAF61ACB827C65FDA19F352A4E3BDC2C640E9E9FC4CC058073F38F12F60"
        );
    }

    #[test]
    fn calculates_official_aeat_chained_registro_alta_hash_example() {
        let hash = AltaHash {
            issuer_tax_id: "89890001K",
            invoice_number: "12345679/G34",
            expedition_date: "01-01-2024",
            invoice_type: "F1",
            tax_total: "12.35",
            invoice_total: "123.45",
            previous_hash: Some("3C464DAF61ACB827C65FDA19F352A4E3BDC2C640E9E9FC4CC058073F38F12F60"),
            generated_at: "2024-01-01T19:20:35+01:00",
        }
        .hash();

        assert_eq!(
            hash,
            "F7B94CFD8924EDFF273501B01EE5153E4CE8F259766F88CF6ACB8935802A2B97"
        );
    }

    #[test]
    fn calculates_official_aeat_registro_anulacion_hash_example() {
        let hash = AnulacionHash {
            issuer_tax_id: "89890001K",
            invoice_number: "12345679/G34",
            expedition_date: "01-01-2024",
            previous_hash: "F7B94CFD8924EDFF273501B01EE5153E4CE8F259766F88CF6ACB8935802A2B97",
            generated_at: "2024-01-01T19:20:40+01:00",
        }
        .hash();

        assert_eq!(
            hash,
            "177547C0D57AC74748561D054A9CEC14B4C4EA23D1BEFD6F2E69E3A388F90C68"
        );
    }

    #[test]
    fn builds_registro_anulacion_xml_shape() {
        let xml = build_verifactu_anulacion_xml_draft(
            &invoice(),
            &previous_link(),
            "2026-05-28T12:05:00Z",
            AnulacionFlags::default(),
        )
        .expect("xml");
        assert!(!xml.contains("RechazoPrevio"));
        assert!(!xml.contains("SinRegistroPrevio"));
        let retry = build_verifactu_anulacion_xml_draft(
            &invoice(),
            &previous_link(),
            "2026-05-28T12:05:00Z",
            AnulacionFlags {
                rechazo_previo: true,
                sin_registro_previo: false,
            },
        )
        .expect("xml");
        // Va tras IDFactura y antes de Encadenamiento, como pide el XSD.
        assert!(retry.contains(
            "</sf:IDFactura>\n      <sf:RechazoPrevio>S</sf:RechazoPrevio>\n      <sf:Encadenamiento>"
        ));
        // Cuadro B «Anulación por rechazo sin registro previo»: SinRegistroPrevio antes
        // que RechazoPrevio (orden de `RegistroFacturacionAnulacionType`).
        let sin_registro = build_verifactu_anulacion_xml_draft(
            &invoice(),
            &previous_link(),
            "2026-05-28T12:05:00Z",
            AnulacionFlags {
                rechazo_previo: true,
                sin_registro_previo: true,
            },
        )
        .expect("xml");
        assert!(sin_registro.contains(
            "</sf:IDFactura>\n      <sf:SinRegistroPrevio>S</sf:SinRegistroPrevio>\n      <sf:RechazoPrevio>S</sf:RechazoPrevio>\n      <sf:Encadenamiento>"
        ));

        assert!(xml.contains("<sf:RegistroAnulacion>"));
        assert!(xml.contains("<sf:IDEmisorFacturaAnulada>B00000000</sf:IDEmisorFacturaAnulada>"));
        assert!(xml.contains("<sf:NumSerieFacturaAnulada>A-7</sf:NumSerieFacturaAnulada>"));
        assert!(xml.contains("<sf:RegistroAnterior>"));
        assert!(xml.contains("<sf:TipoHuella>01</sf:TipoHuella>"));
    }

    #[test]
    fn links_previous_invoice_when_present() {
        let previous = PreviousInvoiceLink {
            company_tax_id: "B00000000".to_string(),
            series: "A".to_string(),
            number: 6,
            num_serie: "A-6".to_string(),
            issued_at: "2026-05-27T09:00:00Z".to_string(),
            fiscal_hash: "b".repeat(64),
        };

        let xml = build_verifactu_xml_draft(&invoice(), Some(&previous)).expect("xml");

        assert!(xml.contains("<sf:RegistroAnterior>"));
        assert!(xml.contains("<sf:NumSerieFactura>A-6</sf:NumSerieFactura>"));
        assert!(!xml.contains("<sf:PrimerRegistro>S</sf:PrimerRegistro>"));
    }

    #[test]
    fn builds_rectifying_registro_alta_xml_shape() {
        let xml = build_verifactu_xml_draft(&rectifying_invoice(), Some(&previous_link()))
            .expect("rectifying xml");

        assert!(xml.contains("<sf:TipoFactura>R4</sf:TipoFactura>"));
        assert!(xml.contains("<sf:TipoRectificativa>I</sf:TipoRectificativa>"));
        assert!(xml.contains("<sf:FacturasRectificadas>"));
        assert!(xml.contains("<sf:NumSerieFactura>A-7</sf:NumSerieFactura>"));
        assert!(xml.contains(
            "<sf:BaseImponibleOimporteNoSujeto>-10.00</sf:BaseImponibleOimporteNoSujeto>"
        ));
    }

    #[test]
    fn builds_substitutive_rectifying_registro_alta_xml_shape() {
        let mut invoice = rectifying_invoice();
        invoice.rectification_reason_code = Some("R1".to_string());
        invoice.rectification_method = Some("S".to_string());

        let xml = build_verifactu_xml_draft(&invoice, Some(&previous_link()))
            .expect("substitutive rectifying xml");

        assert!(xml.contains("<sf:TipoFactura>R1</sf:TipoFactura>"));
        assert!(xml.contains("<sf:TipoRectificativa>S</sf:TipoRectificativa>"));
        assert!(xml.contains("<sf:ImporteRectificacion>"));
        assert!(xml.contains("<sf:BaseRectificada>100.00</sf:BaseRectificada>"));
        assert!(xml.contains("<sf:CuotaRectificada>21.00</sf:CuotaRectificada>"));
    }

    #[test]
    fn rejects_unissued_invoice() {
        let mut invoice = invoice();
        invoice.number = None;
        invoice.num_serie = None;

        let error = build_verifactu_xml_draft(&invoice, None).expect_err("must reject draft");

        assert!(error.contains("issued invoice number"));
    }

    #[test]
    fn registro_alta_uses_generation_time_not_issue_time() {
        let mut invoice = invoice();
        invoice.record_generated_at = Some("2026-05-28T14:00:07+02:00".to_string());
        let xml = build_verifactu_xml_draft(&invoice, None).expect("xml");

        assert!(xml.contains(
            "<sf:FechaHoraHusoGenRegistro>2026-05-28T14:00:07+02:00</sf:FechaHoraHusoGenRegistro>"
        ));
        assert!(xml.contains("<sf:FechaExpedicionFactura>28-05-2026</sf:FechaExpedicionFactura>"));
        assert_ne!(
            calculate_invoice_registro_alta_hash(&invoice, None).expect("hash"),
            calculate_invoice_registro_alta_hash(&self::invoice(), None).expect("hash")
        );
    }

    #[test]
    fn generation_time_has_offset_and_never_goes_back() {
        let now = generated_at_now();
        assert!(DateTime::parse_from_rfc3339(&now).is_ok());
        assert!(!now.ends_with('Z'), "huso explícito: {now}");

        assert!(check_generated_at_after(None, "2026-05-28T12:00:00+02:00").is_ok());
        assert!(check_generated_at_after(
            Some("2026-05-28T10:00:00Z"),
            "2026-05-28T12:00:01+02:00"
        )
        .is_ok());
        let error = check_generated_at_after(
            Some("2026-05-28T12:00:00+02:00"),
            "2026-05-28T11:59:59+02:00",
        )
        .expect_err("earlier than previous");
        assert!(error.starts_with("clock_before_previous_record:"));
        // Mismo instante pero ordenaría antes que la cabeza de la cadena: se rechaza.
        assert!(check_generated_at_after(
            Some("2026-10-25T02:30:00+02:00"),
            "2026-10-25T02:10:00+01:00"
        )
        .is_err());
    }

    fn simplified_invoice() -> InvoicePdfData {
        let mut invoice = invoice();
        invoice.kind = "Simplified".to_string();
        invoice
    }

    /// Cliente francés con NIF-IVA (ficticio).
    fn foreign_invoice() -> InvoicePdfData {
        let mut invoice = invoice();
        invoice.customer_country_code = "FR".to_string();
        invoice.customer_id_type = Some("02".to_string());
        invoice.customer_tax_id = "FR12345678901".to_string();
        invoice
    }

    #[test]
    fn n2_recipient_and_system_blocks() {
        let simplified = build_verifactu_xml_draft(&simplified_invoice(), None).expect("F2");
        assert!(simplified.contains("<sf:TipoFactura>F2</sf:TipoFactura>"));
        assert!(!simplified.contains("Destinatarios"));

        let foreign = build_verifactu_xml_draft(&foreign_invoice(), None).expect("foreign");
        assert!(foreign.contains(
            "          <sf:IDOtro>\n            <sf:CodigoPais>FR</sf:CodigoPais>\n            <sf:IDType>02</sf:IDType>\n            <sf:ID>FR12345678901</sf:ID>\n          </sf:IDOtro>\n"
        ));
        assert!(!foreign.contains("<sf:NIF>FR12345678901</sf:NIF>"));

        let mut legacy = foreign_invoice();
        legacy.customer_id_type = None;
        assert_eq!(
            build_verifactu_xml_draft(&legacy, None).expect_err("sin tipo"),
            "foreign_customer_id_type_required"
        );

        let mut multi = invoice();
        multi.multiple_ot = true;
        let xml = build_verifactu_xml_draft(&multi, None).expect("multi");
        assert!(xml.contains("<sf:IndicadorMultiplesOT>S</sf:IndicadorMultiplesOT>"));
        assert!(xml.contains("<sf:NIF>B98945173</sf:NIF>"));
        assert!(xml.contains("<sf:TipoUsoPosibleSoloVerifactu>S</sf:TipoUsoPosibleSoloVerifactu>"));
        let anulacion = build_verifactu_anulacion_xml_draft(
            &multi,
            &previous_link(),
            "2026-05-28T12:05:00Z",
            AnulacionFlags::default(),
        )
        .expect("anulacion");
        assert!(anulacion.contains("<sf:IndicadorMultiplesOT>S</sf:IndicadorMultiplesOT>"));
    }

    /// F2 y cliente extranjero contra el XSD (F1, rectificativa y anulación: tests de abajo).
    #[cfg(target_os = "windows")]
    #[test]
    fn simplified_and_foreign_xml_pass_local_xsd_contract() {
        let assets = dev_verifactu_xsd_assets().expect("dev xsd assets");
        for (name, source) in [("f2", simplified_invoice()), ("idotro", foreign_invoice())] {
            let target = std::env::temp_dir().join(format!(
                "cumplefactura-n2-{name}-{}.xml",
                uuid::Uuid::new_v4()
            ));
            let xml = build_verifactu_xml_draft(&source, None).expect("xml");
            std::fs::write(&target, xml).expect("write");
            let result = validate_verifactu_xml_file(&target, &assets);
            let _ = std::fs::remove_file(&target);
            result.unwrap_or_else(|err| panic!("{name}: {err}"));
        }
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn generated_xml_passes_local_xsd_contract() {
        let xml = build_verifactu_xml_draft(&invoice(), None).expect("xml");
        let target = std::env::temp_dir().join(format!(
            "cumplefactura-verifactu-{}.xml",
            uuid::Uuid::new_v4()
        ));
        std::fs::write(&target, xml).expect("write generated xml");

        let assets = dev_verifactu_xsd_assets().expect("dev xsd assets");
        let result = validate_verifactu_xml_file(&target, &assets);

        let _ = std::fs::remove_file(&target);

        result.expect("generated XML should pass local XSD contract");
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn write_validated_xml_export_checks_xsd_before_success() {
        let target = std::env::temp_dir().join(format!(
            "cumplefactura-verifactu-export-{}.xml",
            uuid::Uuid::new_v4()
        ));
        let assets = dev_verifactu_xsd_assets().expect("dev xsd assets");

        write_verifactu_xml_draft_validated(
            target.to_str().expect("temp path"),
            &invoice(),
            None,
            &assets,
        )
        .expect("validated export");

        assert!(target.exists());
        let _ = std::fs::remove_file(&target);
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn write_validated_anulacion_xml_export_checks_xsd_before_success() {
        let target = std::env::temp_dir().join(format!(
            "cumplefactura-verifactu-anulacion-export-{}.xml",
            uuid::Uuid::new_v4()
        ));
        let assets = dev_verifactu_xsd_assets().expect("dev xsd assets");

        write_verifactu_anulacion_xml_draft_validated(
            target.to_str().expect("temp path"),
            &invoice(),
            &previous_link(),
            "2026-05-28T12:05:00Z",
            AnulacionFlags {
                rechazo_previo: true,
                sin_registro_previo: false,
            },
            &assets,
        )
        .expect("validated anulacion export");

        assert!(target.exists());
        let _ = std::fs::remove_file(&target);
    }

    /// Decisión 12.2: el XML con `SinRegistroPrevio=S` y `RechazoPrevio=S` pasa el XSD real.
    #[cfg(target_os = "windows")]
    #[test]
    fn write_validated_anulacion_sin_registro_previo_passes_xsd() {
        let target = std::env::temp_dir().join(format!(
            "cumplefactura-verifactu-anulacion-srp-{}.xml",
            uuid::Uuid::new_v4()
        ));
        let assets = dev_verifactu_xsd_assets().expect("dev xsd assets");

        write_verifactu_anulacion_xml_draft_validated(
            target.to_str().expect("temp path"),
            &invoice(),
            &previous_link(),
            "2026-05-28T12:05:00Z",
            AnulacionFlags {
                rechazo_previo: true,
                sin_registro_previo: true,
            },
            &assets,
        )
        .expect("validated anulacion export with SinRegistroPrevio=S");

        let xml = std::fs::read_to_string(&target).expect("xml");
        assert!(xml.contains("<sf:SinRegistroPrevio>S</sf:SinRegistroPrevio>"));
        let _ = std::fs::remove_file(&target);
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn write_validated_rectifying_xml_export_checks_xsd_before_success() {
        let target = std::env::temp_dir().join(format!(
            "cumplefactura-verifactu-rectifying-export-{}.xml",
            uuid::Uuid::new_v4()
        ));
        let assets = dev_verifactu_xsd_assets().expect("dev xsd assets");

        write_verifactu_xml_draft_validated(
            target.to_str().expect("temp path"),
            &rectifying_invoice(),
            Some(&previous_link()),
            &assets,
        )
        .expect("validated rectifying export");

        assert!(target.exists());
        let _ = std::fs::remove_file(&target);
    }

    /// N3: una línea por calificación (L9/L10) y otra S1 con recargo de equivalencia.
    fn breakdown_invoice() -> InvoicePdfData {
        let mut invoice = invoice();
        let zero_rate = [
            VatTreatment::S2,
            VatTreatment::E1,
            VatTreatment::E2,
            VatTreatment::E3,
            VatTreatment::E4,
            VatTreatment::E5,
            VatTreatment::E6,
            VatTreatment::N1,
            VatTreatment::N2,
        ];
        let mut lines = vec![
            InvoicePdfLine {
                description: "General".to_string(),
                quantity: 1,
                unit_price_cents: 10_000,
                taxable_base_cents: 10_000,
                tax_rate_basis_points: 2_100,
                tax_cents: 2_100,
                ..Default::default()
            },
            InvoicePdfLine {
                description: "Minorista con recargo".to_string(),
                quantity: 1,
                unit_price_cents: 10_000,
                taxable_base_cents: 10_000,
                tax_rate_basis_points: 2_100,
                tax_cents: 2_100,
                surcharge_rate_basis_points: 520,
                surcharge_cents: 520,
                ..Default::default()
            },
        ];
        lines.extend(zero_rate.iter().map(|&treatment| InvoicePdfLine {
            description: treatment.code().to_string(),
            quantity: 1,
            unit_price_cents: 1_000,
            taxable_base_cents: 1_000,
            vat_treatment: treatment,
            ..Default::default()
        }));
        invoice.lines = lines;
        invoice.taxable_base_cents = 29_000;
        invoice.tax_cents = 4_720;
        invoice.total_cents = 33_720;
        invoice
    }

    #[test]
    fn breakdown_groups_by_treatment_rate_and_surcharge() {
        let xml = build_verifactu_xml_draft(&breakdown_invoice(), None).expect("xml");
        assert_eq!(xml.matches("<sf:DetalleDesglose>").count(), 11);
        assert!(xml.contains(
            "          <sf:TipoRecargoEquivalencia>5.20</sf:TipoRecargoEquivalencia>\n          <sf:CuotaRecargoEquivalencia>5.20</sf:CuotaRecargoEquivalencia>\n"
        ));
        assert!(xml.contains(
            "          <sf:CalificacionOperacion>S2</sf:CalificacionOperacion>\n          <sf:TipoImpositivo>0.00</sf:TipoImpositivo>\n          <sf:BaseImponibleOimporteNoSujeto>10.00</sf:BaseImponibleOimporteNoSujeto>\n          <sf:CuotaRepercutida>0.00</sf:CuotaRepercutida>\n"
        ));
        // Exentas y no sujetas: solo la base, sin tipo ni cuota.
        assert!(xml.contains(
            "          <sf:OperacionExenta>E5</sf:OperacionExenta>\n          <sf:BaseImponibleOimporteNoSujeto>10.00</sf:BaseImponibleOimporteNoSujeto>\n        </sf:DetalleDesglose>\n"
        ));
        assert!(xml.contains(
            "          <sf:CalificacionOperacion>N2</sf:CalificacionOperacion>\n          <sf:BaseImponibleOimporteNoSujeto>10.00</sf:BaseImponibleOimporteNoSujeto>\n        </sf:DetalleDesglose>\n"
        ));
        assert!(xml.contains("<sf:CuotaTotal>47.20</sf:CuotaTotal>"));
    }

    #[test]
    fn substitutive_rectification_splits_vat_and_surcharge() {
        let mut invoice = rectifying_invoice();
        invoice.rectification_method = Some("S".to_string());
        let source = invoice.rectified_invoice.as_mut().expect("source");
        source.tax_cents = 2_620;
        source.surcharge_cents = 520;
        let xml = build_verifactu_xml_draft(&invoice, Some(&previous_link())).expect("xml");
        assert!(xml.contains(
            "        <sf:CuotaRectificada>21.00</sf:CuotaRectificada>
        <sf:CuotaRecargoRectificado>5.20</sf:CuotaRecargoRectificado>
"
        ));
    }

    #[test]
    fn breakdown_over_twelve_groups_is_an_error() {
        let mut invoice = invoice();
        invoice.lines = (0..13)
            .map(|i| InvoicePdfLine {
                description: format!("L{i}"),
                taxable_base_cents: 100,
                tax_rate_basis_points: i,
                ..Default::default()
            })
            .collect();
        let err = build_verifactu_xml_draft(&invoice, None).expect_err("13 grupos");
        assert_eq!(err, "desglose_too_many_groups:13");
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn every_treatment_and_surcharge_pass_local_xsd_contract() {
        let target = std::env::temp_dir().join(format!(
            "cumplefactura-verifactu-desglose-{}.xml",
            uuid::Uuid::new_v4()
        ));
        let assets = dev_verifactu_xsd_assets().expect("dev xsd assets");
        write_verifactu_xml_draft_validated(
            target.to_str().expect("temp path"),
            &breakdown_invoice(),
            None,
            &assets,
        )
        .expect("XSD verde para S1, S2, E1–E6, N1, N2 y recargo");
        let _ = std::fs::remove_file(&target);

        let mut substitutive = rectifying_invoice();
        substitutive.rectification_method = Some("S".to_string());
        let source = substitutive.rectified_invoice.as_mut().expect("source");
        source.tax_cents = 2_620;
        source.surcharge_cents = 520;
        write_verifactu_xml_draft_validated(
            target.to_str().expect("temp path"),
            &substitutive,
            Some(&previous_link()),
            &assets,
        )
        .expect("XSD verde con CuotaRecargoRectificado");
        let _ = std::fs::remove_file(&target);
    }
}
