//! Red de seguridad (lote 0): fija la salida que hoy escribe la app, byte a byte.
//!
//! Qué fija:
//! - XML VERI*FACTU de anulación y de alta con recargo de equivalencia, con cliente `IDOtro` y con
//!   `Incidencia=S` (ficheros de `testdata/golden`). El alta normal y la rectificativa ya están en
//!   `services/testdata` y no se duplican: aquí solo se comprueba que la factura base las reproduce.
//! - `AuditEvent::chain_hash` de un evento con y sin `previous_hash`.
//! - Orden, entidad, acción, actor y payload exacto de cada evento de auditoría que escribe hoy la
//!   app, recorriendo el camino real sobre SQLite en memoria (`EVENTOS`). `audit_events` solo guarda
//!   el SHA-256 del payload: se comprueba que el texto escrito aquí a mano da ese hash.
//! - Nombre persistido de cada variante de los enums que se guardan con `{:?}` y se leen con serde.
//! - JSON de `invoice_export_json` y CSV del libro de expedidas de una factura con IVA general y
//!   recargo (`testdata/golden`).
//!
//! Reglas para los lotes siguientes: si cambia una firma se ajusta la llamada, nunca los valores
//! esperados (constantes y ficheros). Si un test de aquí falla, el cambio alteró la salida.
//!
//! Regenerar, solo si el cambio de salida es intencionado y está decidido: con `GOLDEN_UPDATE=1`,
//! `cargo test golden` reescribe los ficheros de `testdata/golden`. Las constantes de hash se
//! copian del mensaje del `assert` que falla. Los payloads de `EVENTOS` no: `audit_events` solo
//! guarda su SHA-256, así que el texto nuevo se escribe a mano con la misma serialización que usa
//! la app (`serde_json::to_string` del valor que se pasa a `audit_change`; claves de `json!` en
//! orden alfabético) y se comprueba con el test. Revisa el diff antes de confirmarlo.
//!
//! Lo no determinista (UUID, horas `now()`, rutas temporales, actor del sistema) se sustituye por
//! marcadores `<nombre>` antes de comparar; `occurred_at` de la auditoría no se compara. El id y
//! la hora que generan `Company/Customer/Product::from_input` se fijan tras llamarlas.
//!
//! Acciones de auditoría que hoy existen y no se fijan aquí:
//! - `invoice_void_accepted`: mismo payload que `invoice_void_rejected` (fijado); exigiría otra
//!   anulación pendiente.
//! - `commercial_document_accepted` y `commercial_document_created` con origen: salen del mismo
//!   `json!` que `_sent`/`_paid` y `_created` (fijados).
//! - `commercial_document_invoiced`: emitir el borrador de un albarán usa el año de
//!   `Local::now()` y movería la cadena fiscal de este escenario.
//! - `company_logo_set`: necesita una imagen JPEG/PNG real.
//! - `xml_exported` de la copia con incidencia (`remision.rs:348`): necesita una segunda vuelta.
//! - `backup_restored` / `backup_restore_rolled_back`: `record_restore_event` es privada del
//!   comando Tauri y no se alcanza sin `AppHandle`.

use crate::db::{
    self, AppState, CommercialDocumentInput, CommercialDocumentLine, CommercialSeriesConfigInput,
    InvoicePdfData, InvoicePdfLine, PaymentInput, PreviousInvoiceLink, RecurringInvoiceInput,
    RecurringTemplate, VerifactuSubmissionRecord,
};
use crate::domain::company::{Company, CompanyInput, CompanyUpdateInput, InvoiceSeriesConfigInput};
use crate::domain::customer::{Customer, CustomerInput, CustomerKind};
use crate::domain::invoice::{
    InvoiceDraftInput, InvoiceIssueInput, InvoiceKind, InvoiceLineInput, InvoiceStatus,
    RectificationMethod, RectificationReasonCode,
};
use crate::domain::product::{Product, ProductInput, ProductKind};
use crate::domain::settings::{
    default_endpoint_name, default_flags, AppSettings, AppSettingsInput,
};
use crate::domain::tax::{TerritoryFlag, VatTreatment};
use crate::services::audit::{self, AuditEvent};
use crate::services::sidecar_process::SidecarClient;
use crate::services::{export, fiscal_chain, libro_registro, pdf, remision, verifactu};
use crate::services::{verifactu::AnulacionFlags, verifactu_submit};
use fiscal_contract::messages::{ErrorRegistro, InvokeSubmitResponse};
use rusqlite::Connection;
use serde_json::json;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

const GOLDEN_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/src/testdata/golden");

fn assert_golden(name: &str, actual: &str) {
    let path = Path::new(GOLDEN_DIR).join(name);
    if std::env::var("GOLDEN_UPDATE").as_deref() == Ok("1") {
        std::fs::write(&path, actual).expect("golden write");
    }
    let expected = std::fs::read_to_string(&path).unwrap_or_else(|err| panic!("{name}: {err}"));
    assert!(actual == expected, "{name} cambió:\n{actual}");
}

fn sha256_hex(text: &str) -> String {
    Sha256::digest(text.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

// ---------------------------------------------------------------- XML VERI*FACTU (funciones puras)

fn linea(description: &str, base: i64, tax: i64) -> InvoicePdfLine {
    InvoicePdfLine {
        description: description.to_string(),
        quantity: 1,
        unit_price_cents: base,
        taxable_base_cents: base,
        tax_rate_basis_points: 2_100,
        tax_cents: tax,
        ..Default::default()
    }
}

/// Factura base: la misma que da `services/testdata/verifactu_alta_normal.xml`.
fn factura() -> InvoicePdfData {
    InvoicePdfData {
        id: "i1".to_string(),
        company_id: "c1".to_string(),
        company_legal_name: "Demo & Test SL".to_string(),
        company_tax_id: "B00000000".to_string(),
        customer_display_name: "Cliente <Uno>".to_string(),
        customer_tax_id: "00000000T".to_string(),
        customer_country_code: "ES".to_string(),
        fiscal_year: 2026,
        series: "A".to_string(),
        number: Some(7),
        kind: "Complete".to_string(),
        status: "Issued".to_string(),
        taxable_base_cents: 10_000,
        tax_cents: 2_100,
        total_cents: 12_100,
        fiscal_hash: Some("a".repeat(64)),
        issued_at: Some("2026-05-28T12:00:00Z".to_string()),
        num_serie: Some("A-7".to_string()),
        record_generated_at: Some("2026-05-28T12:00:00Z".to_string()),
        lines: vec![linea("Servicio & soporte", 10_000, 2_100)],
        ..Default::default()
    }
}

fn factura_con_recargo() -> InvoicePdfData {
    let mut invoice = factura();
    invoice.lines = vec![InvoicePdfLine {
        surcharge_rate_basis_points: 520,
        surcharge_cents: 520,
        ..linea("Mercancía para minorista", 10_000, 2_100)
    }];
    // `CuotaTotal` = IVA + recargo.
    invoice.tax_cents = 2_620;
    invoice.total_cents = 12_620;
    invoice
}

/// Cliente francés con NIF-IVA ficticio.
fn factura_idotro() -> InvoicePdfData {
    let mut invoice = factura();
    invoice.customer_display_name = "Client Exemple SARL".to_string();
    invoice.customer_country_code = "FR".to_string();
    invoice.customer_id_type = Some("02".to_string());
    invoice.customer_tax_id = "FR12345678901".to_string();
    invoice
}

fn registro_anterior() -> PreviousInvoiceLink {
    PreviousInvoiceLink {
        company_tax_id: "B00000000".to_string(),
        series: "A".to_string(),
        number: 7,
        num_serie: "A-7".to_string(),
        issued_at: "2026-05-28T12:00:00Z".to_string(),
        fiscal_hash: "a".repeat(64),
    }
}

#[test]
fn factura_base_reproduce_el_alta_normal_ya_fijada() {
    let xml = verifactu::build_verifactu_xml_draft(&factura(), None).expect("alta");
    assert_eq!(
        xml,
        include_str!("services/testdata/verifactu_alta_normal.xml")
    );
}

#[test]
fn xml_anulacion_completo() {
    let xml = verifactu::build_verifactu_anulacion_xml_draft(
        &factura(),
        &registro_anterior(),
        "2026-05-28T12:05:00Z",
        AnulacionFlags::default(),
    )
    .expect("anulación");
    assert_golden("verifactu_anulacion.xml", &xml);
}

#[test]
fn xml_alta_con_recargo_de_equivalencia() {
    let xml = verifactu::build_verifactu_xml_draft(&factura_con_recargo(), None).expect("alta");
    assert_golden("verifactu_alta_recargo.xml", &xml);
}

#[test]
fn xml_alta_cliente_idotro() {
    let xml = verifactu::build_verifactu_xml_draft(&factura_idotro(), None).expect("alta");
    assert_golden("verifactu_alta_idotro.xml", &xml);
}

#[test]
fn xml_alta_con_incidencia() {
    let alta = verifactu::build_verifactu_xml_draft(&factura(), None).expect("alta");
    let xml = verifactu::with_incidencia(&alta).expect("incidencia");
    assert_golden("verifactu_alta_incidencia.xml", &xml);
}

// ---------------------------------------------------------------- Eslabón de auditoría

fn evento(previous_hash: Option<String>) -> AuditEvent {
    AuditEvent {
        id: "evento-golden".to_string(),
        entity_type: "invoice".to_string(),
        entity_id: "factura-golden".to_string(),
        action: "invoice_issued".to_string(),
        actor: "usuario@equipo".to_string(),
        occurred_at: "2026-05-28T12:00:00+00:00".to_string(),
        payload_hash: "a".repeat(64),
        previous_hash,
    }
}

#[test]
fn chain_hash_fijo_con_y_sin_previous_hash() {
    assert_eq!(
        evento(None).chain_hash(),
        "b95224db954b7bd315b126fc7b49d8936f6e59f28ed258578f697cd65a4ebf3a"
    );
    assert_eq!(
        evento(Some("b".repeat(64))).chain_hash(),
        "d11b1f812a4d56bfe0e4bcfe7a07581b71748530ad20ac4c7e3065f934973174"
    );
}

// ---------------------------------------------------------------- Enums persistidos

/// Debug (lo que se guarda) == nombre serde (lo que se lee) == literal escrito aquí.
fn fija<T>(variantes: Vec<(T, &str)>)
where
    T: std::fmt::Debug + serde::Serialize + serde::de::DeserializeOwned,
{
    for (valor, literal) in variantes {
        assert_eq!(format!("{valor:?}"), literal);
        assert_eq!(serde_json::to_value(&valor).expect("serde"), json!(literal));
        let leido: T = serde_json::from_value(json!(literal)).expect(literal);
        assert_eq!(format!("{leido:?}"), literal);
    }
}

#[test]
fn enums_persistidos_debug_serde_y_literal_coinciden() {
    // Los `match` sin comodín no compilan si aparece una variante: hay que añadirla a la tabla.
    let _ = |v: InvoiceStatus| match v {
        InvoiceStatus::Draft
        | InvoiceStatus::Issued
        | InvoiceStatus::VoidPending
        | InvoiceStatus::VoidRejected
        | InvoiceStatus::Void
        | InvoiceStatus::Rectified => (),
    };
    fija(vec![
        (InvoiceStatus::Draft, "Draft"),
        (InvoiceStatus::Issued, "Issued"),
        (InvoiceStatus::VoidPending, "VoidPending"),
        (InvoiceStatus::VoidRejected, "VoidRejected"),
        (InvoiceStatus::Void, "Void"),
        (InvoiceStatus::Rectified, "Rectified"),
    ]);
    // El SQL escribe estos estados con constantes `&str` que luego lee `stored_enum`.
    assert_eq!(db::VOID_PENDING, "VoidPending");
    assert_eq!(db::VOID_REJECTED, "VoidRejected");
    let _ = |v: InvoiceKind| match v {
        InvoiceKind::Complete | InvoiceKind::Simplified | InvoiceKind::Rectifying => (),
    };
    fija(vec![
        (InvoiceKind::Complete, "Complete"),
        (InvoiceKind::Simplified, "Simplified"),
        (InvoiceKind::Rectifying, "Rectifying"),
    ]);
    let _ = |v: CustomerKind| match v {
        CustomerKind::Business | CustomerKind::Individual | CustomerKind::PublicAdministration => {}
    };
    fija(vec![
        (CustomerKind::Business, "Business"),
        (CustomerKind::Individual, "Individual"),
        (CustomerKind::PublicAdministration, "PublicAdministration"),
    ]);
    let _ = |v: ProductKind| match v {
        ProductKind::Service | ProductKind::Product => (),
    };
    fija(vec![
        (ProductKind::Service, "Service"),
        (ProductKind::Product, "Product"),
    ]);
    let _ = |v: RectificationReasonCode| match v {
        RectificationReasonCode::R1
        | RectificationReasonCode::R2
        | RectificationReasonCode::R3
        | RectificationReasonCode::R4
        | RectificationReasonCode::R5 => (),
    };
    fija(vec![
        (RectificationReasonCode::R1, "R1"),
        (RectificationReasonCode::R2, "R2"),
        (RectificationReasonCode::R3, "R3"),
        (RectificationReasonCode::R4, "R4"),
        (RectificationReasonCode::R5, "R5"),
    ]);
    let _ = |v: RectificationMethod| match v {
        RectificationMethod::I | RectificationMethod::S => (),
    };
    fija(vec![
        (RectificationMethod::I, "I"),
        (RectificationMethod::S, "S"),
    ]);
    let _ = |v: TerritoryFlag| match v {
        TerritoryFlag::CommonTerritory
        | TerritoryFlag::Sii
        | TerritoryFlag::VeriFactu
        | TerritoryFlag::TicketBaiBizkaia
        | TerritoryFlag::TicketBaiAraba
        | TerritoryFlag::TicketBaiGipuzkoa
        | TerritoryFlag::NavarraHtn => (),
    };
    fija(vec![
        (TerritoryFlag::CommonTerritory, "CommonTerritory"),
        (TerritoryFlag::Sii, "Sii"),
        (TerritoryFlag::VeriFactu, "VeriFactu"),
        (TerritoryFlag::TicketBaiBizkaia, "TicketBaiBizkaia"),
        (TerritoryFlag::TicketBaiAraba, "TicketBaiAraba"),
        (TerritoryFlag::TicketBaiGipuzkoa, "TicketBaiGipuzkoa"),
        (TerritoryFlag::NavarraHtn, "NavarraHtn"),
    ]);
    let _ = |v: VatTreatment| match v {
        VatTreatment::S1
        | VatTreatment::S2
        | VatTreatment::E1
        | VatTreatment::E2
        | VatTreatment::E3
        | VatTreatment::E4
        | VatTreatment::E5
        | VatTreatment::E6
        | VatTreatment::N1
        | VatTreatment::N2 => (),
    };
    let vat = vec![
        (VatTreatment::S1, "S1"),
        (VatTreatment::S2, "S2"),
        (VatTreatment::E1, "E1"),
        (VatTreatment::E2, "E2"),
        (VatTreatment::E3, "E3"),
        (VatTreatment::E4, "E4"),
        (VatTreatment::E5, "E5"),
        (VatTreatment::E6, "E6"),
        (VatTreatment::N1, "N1"),
        (VatTreatment::N2, "N2"),
    ];
    for (valor, literal) in &vat {
        // `invoice_lines.vat_treatment` se escribe con `code()`.
        assert_eq!(valor.code(), *literal);
    }
    fija(vat);
}

// ---------------------------------------------------------------- Camino real sobre SQLite

const EMPRESA: &str = "empresa-golden";
const CLIENTE: &str = "cliente-golden";

#[derive(Default)]
struct Marcas(Vec<(String, String)>);

impl Marcas {
    fn add(&mut self, name: &str, value: &str) {
        self.0.push((name.to_string(), value.to_string()));
    }

    /// Ruta: cruda para `entity_id` y escapada como cadena JSON (`<nombre_js>`) para payloads.
    fn ruta(&mut self, name: &str, path: &Path) -> String {
        let raw = path.to_string_lossy().to_string();
        let js = serde_json::to_string(&raw).expect("json");
        self.add(name, &raw);
        self.add(&format!("{name}_js"), &js[1..js.len() - 1]);
        raw
    }

    fn rellena(&self, template: &str) -> String {
        self.0
            .iter()
            .fold(template.to_string(), |text, (name, value)| {
                text.replace(&format!("<{name}>"), value)
            })
    }
}

struct Escenario {
    conn: Connection,
    marcas: Marcas,
    factura_a: String,
    json_a: String,
    dir: PathBuf,
}

impl Drop for Escenario {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn linea_input(description: &str, price: i64, surcharge: Option<i32>) -> InvoiceLineInput {
    InvoiceLineInput {
        description: description.to_string(),
        quantity: 1,
        unit_price_cents: price,
        discount_rate_basis_points: None,
        tax_rate_basis_points: 2_100,
        withholding_rate_basis_points: None,
        price_pending: None,
        vat_treatment: VatTreatment::S1,
        surcharge_rate_basis_points: surcharge,
    }
}

fn emite(conn: &mut Connection, lines: Vec<InvoiceLineInput>, issued_at: &str, at: &str) -> String {
    let input = InvoiceIssueInput {
        draft: InvoiceDraftInput {
            company_id: EMPRESA.to_string(),
            customer_id: CLIENTE.to_string(),
            fiscal_year: 2026,
            series: "A".to_string(),
            number: None,
            kind: InvoiceKind::Complete,
            territory_flags: default_flags(),
            lines,
            rectifies_invoice_id: None,
            rectification_reason_code: None,
            rectification_method: None,
            notes: String::new(),
        },
        number: 0,
        issued_at: issued_at.to_string(),
        actor: "golden".to_string(),
        previous_audit_hash: None,
    };
    db::issue_invoice(conn, input, None, at, None)
        .expect("emisión")
        .invoice
        .id
}

fn documento(kind: &str, price: i64) -> CommercialDocumentInput {
    CommercialDocumentInput {
        id: None,
        company_id: EMPRESA.to_string(),
        customer_id: CLIENTE.to_string(),
        kind: kind.to_string(),
        series_code: None,
        issue_date: "2026-05-10".to_string(),
        valid_until: (kind == "quote").then(|| "2026-06-30".to_string()),
        delivery_date: (kind == "delivery_note").then(|| "2026-05-15".to_string()),
        show_prices: true,
        notes: "Nota comercial".to_string(),
        lines: vec![CommercialDocumentLine {
            line: linea_input("Proyecto web", price, None),
            product_id: None,
            position: 0,
        }],
    }
}

/// Los comandos Tauri piden `State`/`AppHandle`: se repiten aquí sus mismas llamadas a `db`.
fn escenario() -> Escenario {
    let mut conn = db::test_conn();
    let dir = std::env::temp_dir().join(format!("cf-golden-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).expect("dir");
    let mut m = Marcas::default();
    m.add("actor", &audit::system_actor());

    // commands/settings.rs `app_settings_update`: dos eventos en este orden.
    let input = AppSettingsInput {
        export_dir: None,
        default_territory_flags: default_flags(),
        onboarding_completed: true,
        verifactu_endpoint_name: default_endpoint_name(),
        certificate_password_mode: "session".to_string(),
        qr_environment: "test".to_string(),
        aeat_sending_enabled: true,
        verifactu_environment: "test".to_string(),
        production_confirmed: false,
    };
    let tx = db::write_tx(&conn).expect("tx");
    let before = db::get_app_settings(&tx).expect("antes");
    let settings = db::update_app_settings(&tx, input).expect("ajustes");
    db::audit_change(&tx, "app_settings", "app", "settings_updated", &settings).expect("audit");
    let sending = |s: &AppSettings| (s.aeat_sending_enabled, s.verifactu_environment.clone());
    if sending(&before) != sending(&settings) {
        db::audit_change(
            &tx,
            "app_settings",
            "app",
            "aeat_sending_changed",
            &json!({
                "aeat_sending_enabled": settings.aeat_sending_enabled,
                "verifactu_environment": settings.verifactu_environment,
                "endpoint_name": settings.effective_endpoint().as_str(),
            }),
        )
        .expect("audit");
    }
    tx.commit().expect("commit");
    m.add("ajustes_hora", &settings.updated_at);

    // commands/company.rs `company_create` y `company_update`.
    let input = CompanyInput {
        legal_name: "Demo Golden SL".to_string(),
        tax_id: "B00000000".to_string(),
        address: "Calle Inventada 1".to_string(),
        postal_code: "46001".to_string(),
        municipality: "Valencia".to_string(),
        province: "Valencia".to_string(),
        country_code: "ES".to_string(),
        default_series: None,
    };
    input.validate().expect("empresa válida");
    let mut company = Company::from_input(input);
    // `from_input` da UUID y hora actuales: se fijan para que el resto del escenario sea estable.
    company.id = EMPRESA.to_string();
    company.created_at = "2026-01-02T09:00:00+00:00".to_string();
    let tx = db::write_tx(&conn).expect("tx");
    db::insert_company(&tx, &company).expect("empresa");
    db::audit_change(&tx, "company", &company.id, "company_created", &company).expect("audit");
    tx.commit().expect("commit");
    let update = CompanyUpdateInput {
        id: EMPRESA.to_string(),
        legal_name: "Demo Golden SL".to_string(),
        tax_id: "B00000000".to_string(),
        address: "Calle Inventada 2".to_string(),
        postal_code: "46001".to_string(),
        municipality: "Valencia".to_string(),
        province: "Valencia".to_string(),
        country_code: "ES".to_string(),
        default_series: Some("A".to_string()),
    };
    let tx = db::write_tx(&conn).expect("tx");
    let updated = db::update_company(&tx, &update).expect("empresa");
    db::audit_change(&tx, "company", &updated.id, "company_updated", &updated).expect("audit");
    tx.commit().expect("commit");
    db::clear_company_logo(&mut conn, EMPRESA).expect("logo");

    let series = db::upsert_invoice_series_config(
        &mut conn,
        InvoiceSeriesConfigInput {
            company_id: EMPRESA.to_string(),
            label: "Principal".to_string(),
            series_code: "A".to_string(),
            fiscal_year: 2026,
            include_year: false,
            separator: "-".to_string(),
            padding: 4,
            next_number: 1,
            is_default: true,
        },
    )
    .expect("serie");
    m.add("serie", &series.id);
    m.add("serie_creada", &series.created_at);

    // commands/customers.rs `customer_upsert` y commands/products.rs `product_upsert`.
    // Entradas sin normalizar para que el payload fije también la limpieza de `from_input`.
    // La edición repite los datos: el JSON y el libro fijados muestran este cliente.
    for id in [None, Some(CLIENTE)] {
        let input = CustomerInput {
            id: id.map(str::to_string),
            display_name: "Cliente Golden SA".to_string(),
            tax_id: "00000000T".to_string(),
            kind: CustomerKind::Business,
            address: "Avenida Ficticia 5".to_string(),
            postal_code: "28001".to_string(),
            municipality: "Madrid".to_string(),
            province: "Madrid".to_string(),
            country_code: "ES".to_string(),
            id_type: Some(String::new()),
        };
        input.validate().expect("cliente válido");
        let action = match input.id {
            Some(_) => "customer_updated",
            None => "customer_created",
        };
        let mut customer = Customer::from_input(input);
        // `from_input` da UUID y hora actuales: se fijan para que el resto del escenario sea estable.
        customer.id = CLIENTE.to_string();
        customer.updated_at = "2026-01-02T09:05:00+00:00".to_string();
        let tx = db::write_tx(&conn).expect("tx");
        db::upsert_customer(&tx, &customer).expect("cliente");
        db::audit_change(&tx, "customer", &customer.id, action, &customer).expect("audit");
        tx.commit().expect("commit");
    }
    for (id, price) in [(None, 5_000), (Some("producto-golden"), 6_000)] {
        let input = ProductInput {
            id: id.map(str::to_string),
            company_id: EMPRESA.to_string(),
            sku: "cons-01".to_string(),
            name: " Consultoría ".to_string(),
            description: " Hora de consultoría ".to_string(),
            kind: ProductKind::Service,
            unit_price_cents: price,
            tax_rate_basis_points: 2_100,
            withholding_rate_basis_points: None,
            discount_rate_basis_points: None,
            active: true,
        };
        input.validate().expect("producto válido");
        let action = match input.id {
            Some(_) => "product_updated",
            None => "product_created",
        };
        let mut product = Product::from_input(input);
        // `from_input` da UUID y hora actuales: se fijan para que el resto del escenario sea estable.
        product.id = "producto-golden".to_string();
        product.updated_at = "2026-01-02T09:10:00+00:00".to_string();
        let tx = db::write_tx(&conn).expect("tx");
        db::upsert_product(&tx, &product).expect("producto");
        db::audit_change(&tx, "product", &product.id, action, &product).expect("audit");
        tx.commit().expect("commit");
    }

    // A no se anula para que el JSON y el libro de mayo muestren IVA general y recargo vigentes.
    let factura_a = emite(
        &mut conn,
        vec![
            InvoiceLineInput {
                quantity: 2,
                ..linea_input("Servicio de consultoría", 5_000, None)
            },
            linea_input("Material con recargo", 4_000, Some(520)),
        ],
        "2026-05-28T10:00:00+02:00",
        "2026-05-28T10:00:05+02:00",
    );
    m.add("factura_a", &factura_a);
    let factura_b = emite(
        &mut conn,
        vec![linea_input("Mantenimiento mensual", 20_000, None)],
        "2026-06-02T09:00:00+02:00",
        "2026-06-02T09:00:05+02:00",
    );
    m.add("factura_b", &factura_b);

    // Dos cobros para poder borrar uno y que `payment_deleted` quede fijado.
    let cobro = |conn: &mut Connection, amount_cents, paid_at: &str, method: &str| {
        db::register_payment(
            conn,
            PaymentInput {
                invoice_id: Some(factura_b.clone()),
                commercial_document_id: None,
                amount_cents,
                paid_at: paid_at.to_string(),
                method: method.to_string(),
                reference: Some("REF-GOLDEN".to_string()),
            },
        )
        .expect("cobro")
        .id
    };
    let cobro_1 = cobro(&mut conn, 5_000, "2026-06-05", "transferencia");
    let cobro_2 = cobro(&mut conn, 1_000, "2026-06-06", "bizum");
    m.add("cobro_1", &cobro_1);
    m.add("cobro_2", &cobro_2);
    db::delete_payment(&mut conn, &cobro_2).expect("borrar cobro");
    db::set_invoice_due_date(&mut conn, &factura_b, Some("2026-07-02")).expect("vencimiento");

    // Sin XSD ni copia a la carpeta de la app: el XSD ya se prueba en verifactu::tests.
    let invoice = db::invoice_pdf_data(&conn, &factura_b).expect("factura b");
    let generated_at = "2026-06-10T11:00:00+02:00";
    let previous = db::latest_fiscal_record_link_for_company(&conn, EMPRESA)
        .expect("enlace")
        .expect("alta b");
    let cancellation_hash = verifactu::calculate_invoice_registro_anulacion_hash(
        &invoice,
        &previous.fiscal_hash,
        generated_at,
    )
    .expect("huella");
    let audit_event = AuditEvent::invoice_voided(
        invoice.id.clone(),
        audit::system_actor(),
        cancellation_hash.clone(),
        db::latest_audit_hash(&conn).expect("hash"),
    );
    let target = dir.join("anulacion.xml");
    let target_text = target.to_string_lossy().to_string();
    let xml = verifactu::build_verifactu_anulacion_xml_draft(
        &invoice,
        &previous,
        generated_at,
        AnulacionFlags::default(),
    )
    .expect("xml anulación");
    let export_anulacion = db::audited_file_export(
        &conn,
        &target_text,
        || std::fs::write(&target, &xml).map_err(|err| err.to_string()),
        |tx, ()| {
            db::insert_anulacion_record_tx(
                tx,
                &factura_b,
                &cancellation_hash,
                Some(&previous.fiscal_hash),
                generated_at,
                "registros/anulacion-golden.xml",
                &audit_event,
                "Error en los datos del cliente",
            )?;
            let export = verifactu_submit::record_xml_export(
                tx,
                &factura_b,
                &target_text,
                db::ANULACION_PAYLOAD_VERSION,
            )?;
            db::audit_change(tx, "invoice", &factura_b, "xml_exported", &export)?;
            Ok(export)
        },
    )
    .expect("anulación");
    m.add("export_anulacion", &export_anulacion.export_id);

    // commands/fiscal.rs `invoice_export_json`.
    let data_a = db::invoice_pdf_data(&conn, &factura_a).expect("factura a");
    let path = m.ruta("ruta_json", &dir.join("factura.json"));
    db::audited_file_export(
        &conn,
        &path,
        || export::write_invoice_json(&path, &data_a),
        |tx, ()| {
            let payload = json!({ "target_path": path });
            db::audit_change(tx, "invoice", &factura_a, "json_exported", &payload)
        },
    )
    .expect("json");
    let json_a = std::fs::read_to_string(&path).expect("json leído");

    // commands/invoices.rs `invoice_export_pdf`.
    let qr_environment =
        crate::commands::invoices::pdf_qr_environment(&conn, &factura_a).expect("qr");
    let path = m.ruta("ruta_pdf", &dir.join("factura.pdf"));
    db::audited_file_export(
        &conn,
        &path,
        || pdf::write_invoice_pdf(&path, &data_a, qr_environment),
        |tx, _| {
            db::audit_change(
                tx,
                "invoice",
                &factura_a,
                "pdf_exported",
                &json!({ "target_path": path }),
            )
        },
    )
    .expect("pdf");

    // commands/fiscal.rs `invoice_export_csv` y `fiscal_audit_export` sin filtros.
    let invoices = db::list_invoices_filtered(&conn, Default::default()).expect("facturas");
    let path = m.ruta("ruta_csv", &dir.join("facturas.csv"));
    db::audited_file_export(
        &conn,
        &path,
        || export::write_invoice_csv(&path, &invoices),
        |tx, ()| {
            let payload = json!({ "target_path": path, "invoices": invoices.len() });
            db::audit_change(tx, "export", &path, "csv_exported", &payload)
        },
    )
    .expect("csv");
    let events = db::list_audit_events(&conn).expect("eventos");
    let records = db::list_fiscal_records(&conn).expect("registros");
    let verification = fiscal_chain::verify(&conn).expect("cadena");
    let path = m.ruta("ruta_auditoria", &dir.join("auditoria.json"));
    db::audited_file_export(
        &conn,
        &path,
        || export::write_fiscal_audit_json(&path, invoices, events, records, verification),
        |tx, ()| {
            let payload = json!({ "target_path": path, "filtered": false });
            db::audit_change(tx, "export", &path, "fiscal_audit_exported", &payload)
        },
    )
    .expect("auditoría");

    // commands/fiscal.rs `backup_export`: la copia se identifica por su SHA-256.
    let path = m.ruta("ruta_copia", &dir.join("copia.sqlite3"));
    db::audited_file_export(
        &conn,
        &path,
        || db::backup_database(&conn, &path),
        |tx, ()| {
            let sha = Sha256::digest(std::fs::read(&path).map_err(|err| err.to_string())?);
            let entity_id: String = sha.iter().map(|byte| format!("{byte:02x}")).collect();
            let payload = json!({ "target_path": path });
            db::audit_change(tx, "backup", &entity_id, "backup_exported", &payload)
        },
    )
    .expect("copia");
    let copia: String = Sha256::digest(std::fs::read(&path).expect("copia"))
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    m.add("copia_sha", &copia);

    // Fecha fija: `today` decide `next_run_date` y el periodo, que van en los payloads.
    let today = chrono::NaiveDate::from_ymd_opt(2026, 1, 15).expect("fecha");
    let recurrente = |id: Option<String>, label: &str| RecurringInvoiceInput {
        id,
        company_id: EMPRESA.to_string(),
        customer_id: CLIENTE.to_string(),
        label: label.to_string(),
        series_code: "A".to_string(),
        frequency: "monthly".to_string(),
        day_of_period: 1,
        start_date: "2026-01-01".to_string(),
        end_date: Some("2026-01-31".to_string()),
        template: RecurringTemplate {
            lines: vec![linea_input("Cuota de mantenimiento", 10_000, None)],
            notes: "Cuota".to_string(),
        },
    };
    let recurring =
        db::save_recurring(&mut conn, recurrente(None, "Cuota mensual"), today).expect("alta");
    m.add("recurrente", &recurring.id);
    m.add("recurrente_hora", &recurring.created_at);
    let generated = db::generate_due_recurring(&mut conn, today).expect("generar");
    let borrador = generated.created[0].clone();
    m.add("borrador_recurrente", &borrador);
    let updated = db::save_recurring(
        &mut conn,
        recurrente(Some(recurring.id.clone()), "Cuota mensual revisada"),
        today,
    )
    .expect("edición");
    m.add("recurrente_editada", &updated.updated_at);
    let draft = db::update_invoice_draft(
        &mut conn,
        &borrador,
        InvoiceDraftInput {
            company_id: EMPRESA.to_string(),
            customer_id: CLIENTE.to_string(),
            fiscal_year: 2026,
            series: "A".to_string(),
            number: None,
            kind: InvoiceKind::Complete,
            territory_flags: default_flags(),
            lines: vec![linea_input("Cuota de mantenimiento enero", 12_000, None)],
            rectifies_invoice_id: None,
            rectification_reason_code: None,
            rectification_method: None,
            notes: "Cuota revisada".to_string(),
        },
    )
    .expect("borrador editado");
    m.add("linea_borrador", &draft.lines[0].id);
    m.add("borrador_hora", &draft.created_at);
    db::set_recurring_active(&mut conn, &recurring.id, false, today).expect("pausa");
    db::set_recurring_active(&mut conn, &recurring.id, true, today).expect("reactivación");
    db::delete_recurring(&mut conn, &recurring.id).expect("borrado");

    // Proforma, presupuesto y albarán: cada estado escribe una acción `commercial_document_*` distinta.
    db::configure_commercial_series(
        &mut conn,
        CommercialSeriesConfigInput {
            company_id: EMPRESA.to_string(),
            kind: "proforma".to_string(),
            series_code: "PRF".to_string(),
            padding: Some(3),
        },
    )
    .expect("serie comercial");
    let proforma = db::save_commercial_draft(&mut conn, documento("proforma", 30_000))
        .expect("proforma")
        .header
        .id;
    m.add("proforma", &proforma);
    db::send_commercial_document(&mut conn, &proforma).expect("enviar");
    let cobro_pf = db::register_payment(
        &mut conn,
        PaymentInput {
            invoice_id: None,
            commercial_document_id: Some(proforma.clone()),
            amount_cents: 10_000,
            paid_at: "2026-05-12".to_string(),
            method: "transferencia".to_string(),
            reference: None,
        },
    )
    .expect("anticipo")
    .id;
    m.add("cobro_pf", &cobro_pf);
    db::set_commercial_status(&mut conn, &proforma, "paid", None).expect("pagada");
    let draft =
        db::commercial_documents_to_invoice_draft(&mut conn, std::slice::from_ref(&proforma))
            .expect("conversión");
    m.add("borrador_proforma", &draft.id);
    let quote = db::save_commercial_draft(&mut conn, documento("quote", 15_000))
        .expect("presupuesto")
        .header
        .id;
    m.add("presupuesto", &quote);
    db::delete_commercial_draft(&mut conn, &quote).expect("borrar presupuesto");
    let note = db::save_commercial_draft(&mut conn, documento("delivery_note", 8_000))
        .expect("albarán")
        .header
        .id;
    m.add("albaran", &note);
    db::send_commercial_document(&mut conn, &note).expect("entregar");
    db::set_commercial_status(&mut conn, &note, "void", Some("Entrega cancelada"))
        .expect("anular albarán");

    // services/remision.rs: una vuelta manual sin sidecar (falla antes de la AEAT, sin red).
    let state = AppState {
        conn: std::sync::Mutex::new(conn),
        remision: std::sync::Mutex::new(()),
    };
    let client = || -> Result<SidecarClient, String> {
        Err("sidecar_connection_error: golden sin sidecar".to_string())
    };
    // Copia de commands/fiscal.rs `write_alta_xml` sin XSD (necesita el esquema y PowerShell).
    let write_alta = |conn: &Connection, id: &str, path: &str| -> Result<(), String> {
        let data = db::invoice_pdf_data(conn, id)?;
        let previous = match db::previous_fiscal_record_link_for_invoice(conn, id, "Alta")? {
            Some(link) => Some(link),
            None => db::previous_issued_invoice_link(conn, id)?,
        };
        export::write_new_file(
            path,
            verifactu::build_verifactu_xml_draft(&data, previous.as_ref())?,
        )
    };
    let validate = |_: &Path| -> Result<(), String> { Ok(()) };
    let xml_dir = dir.join("remision");
    remision::Queue {
        state: &state,
        client: &client,
        xml_dir: &xml_dir,
        write_alta_xml: &write_alta,
        validate_xml: &validate,
    }
    .run(
        &remision::Credentials {
            certificate_ref: "certificado-golden".to_string(),
            certificate_password: None,
        },
        false,
    )
    .expect("vuelta");
    let mut conn = state.conn.into_inner().expect("conexión");
    let (registro_a, export_remision): (String, String) = conn
        .query_row(
            "SELECT fr.id, fe.id FROM fiscal_records fr, fiscal_exports fe
             WHERE fr.invoice_id = ?1 AND fr.record_type = 'Alta' AND fe.invoice_id = ?1",
            [&factura_a],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .expect("registro a");
    m.add("registro_a", &registro_a);
    m.add("export_remision", &export_remision);

    // Respuesta de la AEAT inventada (sin red): el rechazo es el único camino que llega a desistir.
    let errores = vec![ErrorRegistro {
        codigo: Some("9999".to_string()),
        descripcion: Some("Error ficticio de prueba".to_string()),
    }];
    let respuesta = InvokeSubmitResponse {
        xml_sha256: "F2F16C1CD9802B8EA76F8D5103A922C05FEA65DC9CBCD5B6F09687B24D199B40".to_string(),
        endpoint_name: default_endpoint_name(),
        operation: "RegFactuSistemaFacturacion".to_string(),
        status: "rejected".to_string(),
        http_status: Some(200),
        csv: None,
        estado_envio: Some("Incorrecto".to_string()),
        estado_registro: Some("Incorrecto".to_string()),
        codigo_error: Some("9999".to_string()),
        descripcion_error: Some("Error ficticio de prueba".to_string()),
        tiempo_espera_envio_seconds: Some(60),
        soap_fault: None,
        errores,
        external_call_performed: true,
    };
    let envio = db::record_verifactu_submission(
        &mut conn,
        VerifactuSubmissionRecord {
            invoice_id: &factura_b,
            fiscal_export_id: &export_anulacion.export_id,
            response: &respuesta,
        },
    )
    .expect("envío");
    m.add("envio", &envio);
    db::desist_rejected_anulacion(&mut conn, &factura_b).expect("desistir");
    let registro_anulacion: String = conn
        .query_row(
            "SELECT id FROM fiscal_records WHERE invoice_id = ?1 AND record_type = 'Anulacion'",
            [&factura_b],
            |row| row.get(0),
        )
        .expect("registro anulación");
    m.add("registro_anulacion", &registro_anulacion);

    Escenario {
        conn,
        marcas: m,
        factura_a,
        json_a,
        dir,
    }
}

/// `hash:<hex>`: invoice_issued/voided guardan la huella fiscal como `payload_hash`, no un SHA del texto.
const EVENTOS: &[(&str, &str, &str, &str, &str)] = &[
    // commands/settings.rs: primero el cambio, después el del envío a la AEAT.
    (
        "app_settings",
        "app",
        "settings_updated",
        "<actor>",
        r#"{"export_dir":null,"default_territory_flags":["CommonTerritory","VeriFactu"],"onboarding_completed":true,"verifactu_endpoint_name":"SistemaVerifactuPruebas","certificate_password_mode":"session","qr_environment":"test","aeat_sending_enabled":true,"verifactu_environment":"test","updated_at":"<ajustes_hora>"}"#,
    ),
    (
        "app_settings",
        "app",
        "aeat_sending_changed",
        "<actor>",
        r#"{"aeat_sending_enabled":true,"endpoint_name":"SistemaVerifactuPruebas","verifactu_environment":"test"}"#,
    ),
    (
        "company",
        EMPRESA,
        "company_created",
        "<actor>",
        r#"{"id":"empresa-golden","legal_name":"Demo Golden SL","tax_id":"B00000000","address":"Calle Inventada 1","postal_code":"46001","municipality":"Valencia","province":"Valencia","country_code":"ES","default_series":"A","created_at":"2026-01-02T09:00:00+00:00"}"#,
    ),
    (
        "company",
        EMPRESA,
        "company_updated",
        "<actor>",
        r#"{"id":"empresa-golden","legal_name":"Demo Golden SL","tax_id":"B00000000","address":"Calle Inventada 2","postal_code":"46001","municipality":"Valencia","province":"Valencia","country_code":"ES","default_series":"A","created_at":"2026-01-02T09:00:00+00:00"}"#,
    ),
    (
        "company",
        EMPRESA,
        "company_logo_cleared",
        "<actor>",
        EMPRESA,
    ),
    (
        "invoice_series",
        "<serie>",
        "series_saved",
        "<actor>",
        r#"{"id":"<serie>","company_id":"empresa-golden","label":"Principal","series_code":"A","fiscal_year":2026,"include_year":false,"separator":"-","padding":4,"next_number":1,"is_default":true,"active":true,"resolved_series":"A","preview":"A-0001","created_at":"<serie_creada>"}"#,
    ),
    (
        "customer",
        CLIENTE,
        "customer_created",
        "<actor>",
        r#"{"id":"cliente-golden","display_name":"Cliente Golden SA","tax_id":"00000000T","kind":"Business","address":"Avenida Ficticia 5","postal_code":"28001","municipality":"Madrid","province":"Madrid","country_code":"ES","id_type":null,"updated_at":"2026-01-02T09:05:00+00:00"}"#,
    ),
    (
        "customer",
        CLIENTE,
        "customer_updated",
        "<actor>",
        r#"{"id":"cliente-golden","display_name":"Cliente Golden SA","tax_id":"00000000T","kind":"Business","address":"Avenida Ficticia 5","postal_code":"28001","municipality":"Madrid","province":"Madrid","country_code":"ES","id_type":null,"updated_at":"2026-01-02T09:05:00+00:00"}"#,
    ),
    (
        "product",
        "producto-golden",
        "product_created",
        "<actor>",
        r#"{"id":"producto-golden","company_id":"empresa-golden","sku":"CONS-01","name":"Consultoría","description":"Hora de consultoría","kind":"Service","unit_price_cents":5000,"tax_rate_basis_points":2100,"withholding_rate_basis_points":null,"discount_rate_basis_points":null,"active":true,"updated_at":"2026-01-02T09:10:00+00:00"}"#,
    ),
    (
        "product",
        "producto-golden",
        "product_updated",
        "<actor>",
        r#"{"id":"producto-golden","company_id":"empresa-golden","sku":"CONS-01","name":"Consultoría","description":"Hora de consultoría","kind":"Service","unit_price_cents":6000,"tax_rate_basis_points":2100,"withholding_rate_basis_points":null,"discount_rate_basis_points":null,"active":true,"updated_at":"2026-01-02T09:10:00+00:00"}"#,
    ),
    (
        "invoice",
        "<factura_a>",
        "invoice_issued",
        "golden",
        "hash:44D4B320503C858DC211831537E3E6874559982C71F91E5536CA9275533C18AB",
    ),
    (
        "invoice",
        "<factura_b>",
        "invoice_issued",
        "golden",
        "hash:5FD2D6F41E642DC45CCCFBA0F168473517A44E3F2ECE46E240DDEDA666A07A4F",
    ),
    (
        "invoice",
        "<factura_b>",
        "payment_registered",
        "<actor>",
        "<cobro_1>|5000|2026-06-05|transferencia",
    ),
    (
        "invoice",
        "<factura_b>",
        "payment_registered",
        "<actor>",
        "<cobro_2>|1000|2026-06-06|bizum",
    ),
    (
        "invoice",
        "<factura_b>",
        "payment_deleted",
        "<actor>",
        "<cobro_2>",
    ),
    (
        "invoice",
        "<factura_b>",
        "due_date_set",
        "<actor>",
        "2026-07-02",
    ),
    (
        "invoice",
        "<factura_b>",
        "invoice_voided",
        "<actor>",
        "hash:66E58A8D7934BE9227E99CCB1BCB9A96E2DC11F9C1D0A1BA5E44E570AB673A27",
    ),
    (
        "invoice",
        "<factura_b>",
        "invoice_void_reason",
        "<actor>",
        r#"{"reason":"Error en los datos del cliente"}"#,
    ),
    (
        "invoice",
        "<factura_b>",
        "xml_exported",
        "<actor>",
        r#"{"export_id":"<export_anulacion>","xml_sha256":"F2F16C1CD9802B8EA76F8D5103A922C05FEA65DC9CBCD5B6F09687B24D199B40","xml_bytes":2273}"#,
    ),
    (
        "invoice",
        "<factura_a>",
        "json_exported",
        "<actor>",
        r#"{"target_path":"<ruta_json_js>"}"#,
    ),
    (
        "invoice",
        "<factura_a>",
        "pdf_exported",
        "<actor>",
        r#"{"target_path":"<ruta_pdf_js>"}"#,
    ),
    (
        "export",
        "<ruta_csv>",
        "csv_exported",
        "<actor>",
        r#"{"invoices":2,"target_path":"<ruta_csv_js>"}"#,
    ),
    (
        "export",
        "<ruta_auditoria>",
        "fiscal_audit_exported",
        "<actor>",
        r#"{"filtered":false,"target_path":"<ruta_auditoria_js>"}"#,
    ),
    (
        "backup",
        "<copia_sha>",
        "backup_exported",
        "<actor>",
        r#"{"target_path":"<ruta_copia_js>"}"#,
    ),
    (
        "recurring_invoice",
        "<recurrente>",
        "recurring_created",
        "<actor>",
        r#"{"id":"<recurrente>","company_id":"empresa-golden","customer_id":"cliente-golden","label":"Cuota mensual","series_code":"A","frequency":"monthly","day_of_period":1,"start_date":"2026-01-01","end_date":"2026-01-31","next_run_date":"2026-01-01","template":{"lines":[{"description":"Cuota de mantenimiento","quantity":1,"unit_price_cents":10000,"discount_rate_basis_points":null,"tax_rate_basis_points":2100,"withholding_rate_basis_points":null,"vat_treatment":"S1","surcharge_rate_basis_points":null}],"notes":"Cuota"},"active":true,"created_at":"<recurrente_hora>","updated_at":"<recurrente_hora>","last_period_key":null,"total_cents":12100}"#,
    ),
    (
        "invoice",
        "<borrador_recurrente>",
        "recurring_draft_generated",
        "<actor>",
        "<recurrente>|2026-01|<borrador_recurrente>",
    ),
    (
        "recurring_invoice",
        "<recurrente>",
        "recurring_updated",
        "<actor>",
        r#"{"id":"<recurrente>","company_id":"empresa-golden","customer_id":"cliente-golden","label":"Cuota mensual revisada","series_code":"A","frequency":"monthly","day_of_period":1,"start_date":"2026-01-01","end_date":"2026-01-31","next_run_date":"2026-02-01","template":{"lines":[{"description":"Cuota de mantenimiento","quantity":1,"unit_price_cents":10000,"discount_rate_basis_points":null,"tax_rate_basis_points":2100,"withholding_rate_basis_points":null,"vat_treatment":"S1","surcharge_rate_basis_points":null}],"notes":"Cuota"},"active":true,"created_at":"<recurrente_hora>","updated_at":"<recurrente_editada>","last_period_key":"2026-01","total_cents":12100}"#,
    ),
    (
        "invoice",
        "<borrador_recurrente>",
        "invoice_draft_updated",
        "<actor>",
        r#"{"id":"<borrador_recurrente>","company_id":"empresa-golden","customer_id":"cliente-golden","fiscal_year":2026,"series":"A","number":null,"num_serie":null,"kind":"Complete","status":"Draft","territory_flags":["CommonTerritory","VeriFactu"],"rectifies_invoice_id":null,"rectification_reason_code":null,"rectification_method":null,"lines":[{"id":"<linea_borrador>","description":"Cuota de mantenimiento enero","quantity":1,"unit_price_cents":12000,"discount_rate_basis_points":0,"taxable_base_cents":12000,"tax_rate_basis_points":2100,"tax_cents":2520,"withholding_rate_basis_points":0,"withholding_cents":0,"price_pending":false}],"totals":{"taxable_base_cents":12000,"tax_cents":2520,"withholding_cents":0,"total_cents":14520},"created_at":"<borrador_hora>","issued_at":null,"notes":"Cuota revisada"}"#,
    ),
    (
        "recurring_invoice",
        "<recurrente>",
        "recurring_paused",
        "<actor>",
        "<recurrente>",
    ),
    (
        "recurring_invoice",
        "<recurrente>",
        "recurring_activated",
        "<actor>",
        "<recurrente>",
    ),
    (
        "recurring_invoice",
        "<recurrente>",
        "recurring_deleted",
        "<actor>",
        "<recurrente>",
    ),
    (
        "commercial_document",
        EMPRESA,
        "commercial_series_configured",
        "<actor>",
        r#"{"kind":"proforma","padding":3,"series_code":"PRF"}"#,
    ),
    (
        "commercial_document",
        "<proforma>",
        "commercial_document_created",
        "<actor>",
        r#"{"kind":"proforma","source_document_id":null,"total_cents":36300}"#,
    ),
    (
        "commercial_document",
        "<proforma>",
        "commercial_document_sent",
        "<actor>",
        r#"{"from":"draft","number":1,"reason":null,"to":"sent"}"#,
    ),
    (
        "commercial_document",
        "<proforma>",
        "payment_registered",
        "<actor>",
        "<cobro_pf>|10000|2026-05-12|transferencia",
    ),
    (
        "commercial_document",
        "<proforma>",
        "commercial_document_paid",
        "<actor>",
        r#"{"from":"sent","number":1,"reason":null,"to":"paid"}"#,
    ),
    (
        "commercial_document",
        "<proforma>",
        "commercial_document_converted",
        "<actor>",
        r#"{"invoice_id":"<borrador_proforma>","status":"converted"}"#,
    ),
    (
        "commercial_document",
        "<presupuesto>",
        "commercial_document_created",
        "<actor>",
        r#"{"kind":"quote","source_document_id":null,"total_cents":18150}"#,
    ),
    (
        "commercial_document",
        "<presupuesto>",
        "commercial_document_deleted",
        "<actor>",
        r#"{"kind":"quote"}"#,
    ),
    (
        "commercial_document",
        "<albaran>",
        "commercial_document_created",
        "<actor>",
        r#"{"kind":"delivery_note","source_document_id":null,"total_cents":9680}"#,
    ),
    (
        "commercial_document",
        "<albaran>",
        "commercial_document_delivered",
        "<actor>",
        r#"{"from":"draft","number":1,"reason":null,"to":"delivered"}"#,
    ),
    (
        "commercial_document",
        "<albaran>",
        "commercial_document_void",
        "<actor>",
        r#"{"from":"delivered","number":1,"reason":"Entrega cancelada","to":"void"}"#,
    ),
    // services/remision.rs:254, 371 y 389.
    (
        "invoice",
        "<factura_a>",
        "xml_exported",
        "<actor>",
        r#"{"export_id":"<export_remision>","xml_sha256":"7826C1A8242D2D0686215684BA93AD1C439E1C497A987DB753D11FE1263C4D68","xml_bytes":3492}"#,
    ),
    (
        "invoice",
        "<factura_a>",
        "remision_attempted",
        "<actor>",
        r#"{"error":"sidecar_connection_error: golden sin sidecar","fiscal_record_id":"<registro_a>","record_type":"Alta","result":"error","submission_id":null,"trigger":"manual"}"#,
    ),
    (
        "fiscal_record",
        "<registro_a>",
        "remision_incidencia",
        "<actor>",
        r#"{"attempted":"<registro_a>","error":"sidecar_connection_error: golden sin sidecar","invoice_id":"<factura_a>"}"#,
    ),
    (
        "invoice",
        "<factura_b>",
        "verifactu_submitted",
        "<actor>",
        r#"{"codigo_error":"9999","csv":null,"endpoint_name":"SistemaVerifactuPruebas","fiscal_export_id":"<export_anulacion>","status":"rejected","submission_id":"<envio>"}"#,
    ),
    (
        "invoice",
        "<factura_b>",
        "invoice_void_rejected",
        "<actor>",
        r#"{"codigo_error":"9999","descripcion_error":"Error ficticio de prueba","errores":[{"codigo":"9999","descripcion":"Error ficticio de prueba"}],"submission_id":"<envio>"}"#,
    ),
    (
        "invoice",
        "<factura_b>",
        "invoice_void_desisted",
        "<actor>",
        r#"{"fiscal_record_id":"<registro_anulacion>"}"#,
    ),
];

#[test]
fn auditoria_orden_y_payload_de_cada_accion() {
    let escenario = escenario();
    let mut stmt = escenario
        .conn
        .prepare(
            "SELECT entity_type, entity_id, action, actor, payload_hash
             FROM audit_events ORDER BY rowid",
        )
        .expect("consulta");
    let rows: Vec<[String; 5]> = stmt
        .query_map([], |row| {
            Ok([
                row.get(0)?,
                row.get(1)?,
                row.get(2)?,
                row.get(3)?,
                row.get(4)?,
            ])
        })
        .expect("filas")
        .collect::<Result<_, _>>()
        .expect("filas");
    let m = &escenario.marcas;
    assert_eq!(rows.len(), EVENTOS.len(), "número de eventos");
    for (index, (row, expected)) in rows.iter().zip(EVENTOS).enumerate() {
        let (entity_type, entity_id, action, actor, payload) = *expected;
        let label = format!("evento {index} ({action})");
        assert_eq!(row[0], entity_type, "{label}: entity_type");
        assert_eq!(row[1], m.rellena(entity_id), "{label}: entity_id");
        assert_eq!(row[2], action, "{label}");
        assert_eq!(row[3], m.rellena(actor), "{label}: actor");
        let text = m.rellena(payload);
        match payload.strip_prefix("hash:") {
            Some(hash) => assert_eq!(row[4], hash, "{label}: payload_hash"),
            None => assert_eq!(row[4], sha256_hex(&text), "{label}: payload {text}"),
        }
    }
}

#[test]
fn json_de_factura_exportada() {
    let escenario = escenario();
    let json = escenario
        .json_a
        .replace(&escenario.factura_a, "<factura_a>");
    assert_golden("factura_export.json", &json);
}

#[test]
fn csv_libro_expedidas_iva_general_y_recargo() {
    let escenario = escenario();
    let (csv, resumen) = libro_registro::libro_expedidas_csv(
        &escenario.conn,
        EMPRESA,
        "2026-05-01",
        "2026-05-31",
        false,
    )
    .expect("libro");
    assert_eq!(
        (resumen.facturas, resumen.filas, resumen.anuladas),
        (1, 2, 0)
    );
    assert_golden("libro_expedidas.csv", &csv);
}
