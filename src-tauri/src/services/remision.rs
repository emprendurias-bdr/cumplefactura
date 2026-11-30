//! S4: cola de remisión a la AEAT, dentro del proceso de la app (no es un servicio de Windows).
//!
//! Norma:
//! - RD 1007/2023, art. 16.1: remisión «de forma continuada, segura, correcta, íntegra,
//!   automática, consecutiva, instantánea y fehaciente» de todos los registros.
//! - Orden HAC/1177/2024, art. 16.2: control de flujo con `TiempoEsperaEnvio` (60 s al
//!   principio, el que devuelva la AEAT después) y máximo de registros por envío.
//! - Orden HAC/1177/2024, art. 16.4: si una incidencia impide remitir, se remite en cuanto
//!   sea posible «respetando el orden temporal de generación», se reintenta «al menos una
//!   vez cada hora» y se avisa de cuántos registros faltan mientras quede alguno.
//!
//! Cómo funciona:
//! - `send` es el único camino de envío (cola automática y «Reintentar ahora»): comprueba el
//!   XML exportado, respeta `TiempoEsperaEnvio`, llama al sidecar y guarda cada intento.
//! - `Queue::run` recorre `db::pending_remision` en orden de cadena por empresa. Una empresa
//!   se detiene en su primer registro que no obtiene respuesta definitiva (sin confirmar,
//!   espera de la AEAT o fallo al preparar), así ningún registro sale antes que su anterior.
//!   Si el sidecar o el certificado fallan antes de salir hacia la AEAT, se para todo.
//! - Un envío lleva un registro (máximo del diseño de registro: 1.000). La AEAT pide esperar
//!   tras cada envío, así que el siguiente sale en la siguiente vuelta (`next_attempt_at`).
//! - T9a (art. 16.4, párr. 1.º): un registro con prueba de fallo técnico (`db::remision_incidencia`)
//!   sale con `Incidencia=S` en la Cabecera, en una copia del XML con otro `xml_sha256`; el
//!   registro y su huella no cambian. Si ya había llegado, la AEAT lo marca como
//!   `RegistroDuplicado` (va por `IDFactura`) y el sidecar devuelve el estado que ya consta allí.
//! - Con el envío real apagado (S3), las vueltas automáticas no envían nada.
//! - Cada intento deja el evento de auditoría `remision_attempted` (S2), también los que
//!   fallan antes de llegar a la AEAT; los que llegan dejan además `verifactu_submitted`.
//! - `AppState::remision` impide dos envíos a la vez: si ya hay una vuelta en curso, se
//!   devuelve el estado sin enviar.
//!
//! Quién la mueve: la interfaz (al abrir la app, tras emitir o anular, cada hora y cuando
//! termina la espera de la AEAT). En modo de contraseña «solo durante esta sesión» la
//! contraseña vive en la interfaz (ADR-002) y llega en cada vuelta.

use crate::db::{self, AppState, ExportedXml, PendingRemision};
use crate::services::sidecar_process::SidecarClient;
use crate::services::verifactu;
use crate::services::verifactu_submit::{self, SubmitInput};
use chrono::Utc;
use fiscal_contract::messages::InvokeSubmitResponse;
use rusqlite::Connection;
use serde::Serialize;
use std::path::Path;

const WAIT_PREFIX: &str = "aeat_wait_time_pending:";

/// Estado de la cola para el chip de la barra superior y la pantalla VERI*FACTU.
#[derive(Debug, Clone, Serialize)]
pub struct RemisionStatus {
    /// Registros sin respuesta definitiva de la AEAT.
    pub pending: usize,
    /// `generated_at` del registro pendiente más antiguo.
    pub oldest_pending_at: Option<String>,
    /// Hora del último intento (evento `remision_attempted`).
    pub last_attempt_at: Option<String>,
    /// Primer momento (UTC) en que la AEAT deja volver a enviar, si pidió esperar.
    pub next_attempt_at: Option<String>,
    /// Motivo por el que la última vuelta no remitió todo.
    pub last_error: Option<String>,
    pub sending_enabled: bool,
    /// Había otra vuelta en curso: esta no envió nada.
    pub busy: bool,
}

/// Certificado con el que envía la vuelta (la contraseña no se guarda nunca).
#[derive(Clone)]
pub struct Credentials {
    pub certificate_ref: String,
    pub certificate_password: Option<String>,
}

/// Comprobaciones comunes a preflight y envío. Devuelve el XML y el endpoint del entorno elegido.
/// En modo `env` descarta la contraseña que llegue de la interfaz: manda el entorno del sidecar.
pub fn checked_submission(
    state: &AppState,
    input: &mut SubmitInput,
) -> Result<(String, String), String> {
    let xml = verifactu_submit::read_checked_xml(input)?;
    let conn = state.lock()?;
    if !db::fiscal_export_matches(
        &conn,
        &input.export_id,
        &input.invoice_id,
        &input.xml_sha256,
    )? {
        return Err("export_not_found: exporta de nuevo el XML de esta factura".to_string());
    }
    if db::verifactu_xml_already_accepted(&conn, &input.xml_sha256)? {
        return Err("xml_already_accepted_by_aeat".to_string());
    }
    db::check_anulacion_export_is_current(&conn, &input.export_id, &input.invoice_id)?;
    let settings = db::get_app_settings(&conn)?;
    if !settings.sends_certificate_password() {
        input.certificate_password = None;
    }
    Ok((xml, settings.effective_endpoint().as_str().to_string()))
}

/// Envía a la AEAT el XML exportado y guarda el intento. Devuelve la fila guardada.
/// Si falla después de poder llegar a la AEAT (sin respuesta, respuesta ilegible o
/// incoherente), se guarda como `transport_error` («sin confirmar»), nunca como aceptado
/// ni rechazado. Si el XML era una anulación, la respuesta decide el estado de la factura
/// (`db::record_verifactu_submission`).
pub fn send(
    state: &AppState,
    client: &dyn Fn() -> Result<SidecarClient, String>,
    mut input: SubmitInput,
) -> Result<(String, InvokeSubmitResponse), String> {
    let (xml, endpoint_name) = checked_submission(state, &mut input)?;
    {
        let conn = state.lock()?;
        verifactu_submit::check_wait_time(&conn, &input.invoice_id, &endpoint_name, Utc::now())?;
    }
    let client = client()?;
    // Sin bloqueo de base de datos durante la llamada a la AEAT (hasta 30 s).
    let aeat = match verifactu_submit::submit(&client, &input, xml, &endpoint_name) {
        Ok(aeat) => aeat,
        Err(err) if verifactu_submit::failed_before_aeat(&err) => return Err(err),
        Err(err) => verifactu_submit::unconfirmed_response(&input, &endpoint_name, &err),
    };
    let mut conn = state.lock()?;
    let submission_id = db::record_verifactu_submission(
        &mut conn,
        db::VerifactuSubmissionRecord {
            invoice_id: &input.invoice_id,
            fiscal_export_id: &input.export_id,
            response: &aeat,
        },
    )?;
    Ok((submission_id, aeat))
}

/// Cola de remisión con sus dependencias (sidecar y generación del XML de alta).
pub struct Queue<'a> {
    pub state: &'a AppState,
    pub client: &'a dyn Fn() -> Result<SidecarClient, String>,
    /// Carpeta de la app donde la cola deja el XML de alta de cada factura.
    pub xml_dir: &'a Path,
    /// Escribe y valida contra el XSD el XML de alta de la factura en la ruta dada.
    pub write_alta_xml: &'a dyn Fn(&Connection, &str, &str) -> Result<(), String>,
    /// Valida contra el XSD el XML de la ruta dada (la copia con `Incidencia=S`).
    pub validate_xml: &'a dyn Fn(&Path) -> Result<(), String>,
}

impl Queue<'_> {
    /// Una vuelta de la cola. `automatic`: lanzada por la app (no envía con el envío real
    /// apagado); `false`: «Reintentar ahora» de la persona.
    pub fn run(
        &self,
        credentials: &Credentials,
        automatic: bool,
    ) -> Result<RemisionStatus, String> {
        let Ok(_running) = self.state.remision.try_lock() else {
            return status(self.state, None, true);
        };
        let (pending, sending_enabled) = {
            let conn = self.state.lock()?;
            (
                db::pending_remision(&conn)?,
                db::get_app_settings(&conn)?.aeat_sending_enabled,
            )
        };
        if automatic && !sending_enabled {
            return status(self.state, None, false);
        }
        let mut stopped: Vec<String> = Vec::new();
        let mut last_error = None;
        for (index, item) in pending.iter().enumerate() {
            if stopped.contains(&item.company_id) {
                continue;
            }
            let outcome = self
                .package(item, credentials)
                .and_then(|input| send(self.state, self.client, input));
            if let Err(err) = &outcome {
                if err.starts_with(WAIT_PREFIX) {
                    // La AEAT pidió esperar: no es un intento; sale en la siguiente vuelta.
                    stopped.push(item.company_id.clone());
                    continue;
                }
            }
            // T9a: un fallo del sidecar o del certificado para la vuelta entera, así que las
            // empresas que quedan sin intentar también tienen la cola parada por él: su primer
            // registro pendiente se lleva la prueba (`pending` va ordenado por empresa).
            let mut blocked: Vec<&PendingRemision> = Vec::new();
            if matches!(&outcome, Err(err) if verifactu_submit::failed_before_aeat(err)) {
                for other in &pending[index + 1..] {
                    if other.company_id != item.company_id
                        && blocked
                            .last()
                            .is_none_or(|b| b.company_id != other.company_id)
                    {
                        blocked.push(other);
                    }
                }
            }
            self.audit(item, automatic, &outcome, &blocked)?;
            match outcome {
                Ok((_, aeat)) if aeat.status == "transport_error" => {
                    last_error = aeat.descripcion_error.or(Some("transport_error".into()));
                    stopped.push(item.company_id.clone());
                }
                Ok(_) => {}
                Err(err) if verifactu_submit::failed_before_aeat(&err) => {
                    return status(self.state, Some(err), false);
                }
                Err(err) => {
                    last_error = Some(err);
                    stopped.push(item.company_id.clone());
                }
            }
        }
        status(self.state, last_error, false)
    }

    /// Paquete de envío del registro: el XML de alta lo genera la cola en su carpeta (y lo
    /// reusa en los reintentos); el de anulación es el exportado al anular.
    fn package(
        &self,
        item: &PendingRemision,
        credentials: &Credentials,
    ) -> Result<SubmitInput, String> {
        let conn = self.state.lock()?;
        let export = if item.record_type == "Alta" {
            let path = self.xml_dir.join(format!("{}-alta.xml", item.invoice_id));
            let reused = reusable_export(&path, |sha| {
                db::alta_export_with_hash(&conn, &item.invoice_id, sha)
            })?;
            match reused {
                Some(found) => found,
                None => {
                    self.fresh_path(&path)?;
                    let path_text = path.to_string_lossy().to_string();
                    // S2b: exportación y su evento en una transacción; sin commit no queda el XML.
                    let export = db::audited_file_export(
                        &conn,
                        &path_text,
                        || (self.write_alta_xml)(&conn, &item.invoice_id, &path_text),
                        |tx, ()| {
                            verifactu_submit::record_xml_export_audited(
                                tx,
                                &item.invoice_id,
                                &path_text,
                                verifactu_submit::PAYLOAD_VERSION,
                            )
                        },
                    )?;
                    ExportedXml {
                        export_id: export.export_id,
                        xml_path: path_text,
                        xml_sha256: export.xml_sha256,
                    }
                }
            }
        } else {
            db::pending_anulacion_export(&conn, &item.invoice_id)?
                .ok_or_else(|| "anulacion_not_pending".to_string())?
        };
        let endpoint = db::get_app_settings(&conn)?.effective_endpoint();
        let export = if db::remision_incidencia(&conn, item, endpoint.as_str())? {
            self.incidencia_copy(&conn, item, &export.xml_path, &export.xml_sha256)?
        } else {
            export
        };
        Ok(SubmitInput {
            invoice_id: item.invoice_id.clone(),
            export_id: export.export_id,
            xml_path: export.xml_path,
            xml_sha256: export.xml_sha256,
            certificate_ref: credentials.certificate_ref.clone(),
            certificate_password: credentials.certificate_password.clone(),
        })
    }

    /// Prepara `path` para un XML nuevo: crea la carpeta de la cola y quita el resto de un
    /// intento fallido (un XML sin su exportación registrada se regenera).
    fn fresh_path(&self, path: &Path) -> Result<(), String> {
        std::fs::create_dir_all(self.xml_dir)
            .map_err(|err| format!("remision_dir_error: {err}"))?;
        let _ = std::fs::remove_file(path);
        Ok(())
    }

    /// T9a: copia del XML ya exportado del registro con `Incidencia=S` (`verifactu::with_incidencia`),
    /// validada contra el XSD y registrada con su evento (S2b). Se reusa en los reintentos.
    fn incidencia_copy(
        &self,
        conn: &Connection,
        item: &PendingRemision,
        base_path: &str,
        base_sha256: &str,
    ) -> Result<ExportedXml, String> {
        let alta = item.record_type == "Alta";
        // Una anulación por registro (tras un rechazo hay otra): la copia va por registro.
        let owner = if alta {
            &item.invoice_id
        } else {
            &item.fiscal_record_id
        };
        let path = self.xml_dir.join(format!(
            "{owner}-{}-incidencia.xml",
            item.record_type.to_lowercase()
        ));
        let path_text = path.to_string_lossy().to_string();
        let reused = reusable_export(&path, |sha| {
            if alta {
                db::alta_export_with_hash(conn, &item.invoice_id, sha)
            } else {
                db::anulacion_incidencia_export_with_hash(conn, &item.invoice_id, sha)
            }
        })?;
        if let Some(found) = reused {
            return Ok(found);
        }
        let base = std::fs::read_to_string(base_path)
            .map_err(|err| format!("remision_xml_read_error: {err}"))?;
        // Solo se marca el XML que se exportó y validó: nunca uno cambiado después.
        if !verifactu_submit::sha256_upper(base.as_bytes()).eq_ignore_ascii_case(base_sha256) {
            return Err("remision_xml_hash_mismatch".to_string());
        }
        let marked = verifactu::with_incidencia(&base)?;
        self.fresh_path(&path)?;
        let version = if alta {
            verifactu_submit::PAYLOAD_VERSION
        } else {
            db::ANULACION_INCIDENCIA_PAYLOAD_VERSION
        };
        let export = db::audited_file_export(
            conn,
            &path_text,
            || {
                std::fs::write(&path, &marked)
                    .map_err(|err| format!("remision_xml_write_error: {err}"))?;
                (self.validate_xml)(&path).inspect_err(|_| {
                    let _ = std::fs::remove_file(&path);
                })
            },
            |tx, ()| {
                verifactu_submit::record_xml_export_audited(
                    tx,
                    &item.invoice_id,
                    &path_text,
                    version,
                )
            },
        )?;
        Ok(ExportedXml {
            export_id: export.export_id,
            xml_path: path_text,
            xml_sha256: export.xml_sha256,
        })
    }

    /// Evento `remision_attempted` de cada intento, con su resultado. `blocked`: primer
    /// registro de las empresas que la vuelta deja sin intentar por el mismo fallo.
    fn audit(
        &self,
        item: &PendingRemision,
        automatic: bool,
        outcome: &Result<(String, InvokeSubmitResponse), String>,
        blocked: &[&PendingRemision],
    ) -> Result<(), String> {
        let (submission_id, result, error) = match outcome {
            Ok((id, aeat)) => (Some(id.as_str()), aeat.status.as_str(), None),
            Err(err) => (None, "error", Some(err.as_str())),
        };
        let conn = self.state.lock()?;
        // S2b: IMMEDIATE, como el resto de escrituras con evento de auditoría.
        db::audited(&conn, |tx| {
            db::audit_change(
                tx,
                "invoice",
                &item.invoice_id,
                "remision_attempted",
                &serde_json::json!({
                    "fiscal_record_id": item.fiscal_record_id,
                    "record_type": item.record_type,
                    "trigger": if automatic { "automatic" } else { "manual" },
                    "submission_id": submission_id,
                    "result": result,
                    "error": error,
                }),
            )?;
            // T9a: prueba del fallo antes de llegar a la AEAT (art. 16.4, párr. 3.º). Las esperas
            // no llegan aquí y los rechazos de configuración del sidecar no son incidencia.
            if let Some(err) = error.filter(|err| !configuration_error(err)) {
                for record in std::iter::once(item).chain(blocked.iter().copied()) {
                    db::audit_change(
                        tx,
                        "fiscal_record",
                        &record.fiscal_record_id,
                        db::INCIDENCIA_ACTION,
                        &serde_json::json!({
                            "invoice_id": record.invoice_id,
                            "error": err,
                            "attempted": item.fiscal_record_id,
                        }),
                    )?;
                }
            }
            Ok(())
        })
    }
}

/// Exportación ya registrada del XML que hay en `path`, si su hash sigue coincidiendo con
/// una de `lookup` (reintentos de la cola); `None` si no hay fichero o no consta.
fn reusable_export(
    path: &Path,
    lookup: impl FnOnce(&str) -> Result<Option<String>, String>,
) -> Result<Option<ExportedXml>, String> {
    let Ok(bytes) = std::fs::read(path) else {
        return Ok(None);
    };
    let sha = verifactu_submit::sha256_upper(&bytes);
    Ok(lookup(&sha)?.map(|export_id| ExportedXml {
        export_id,
        xml_path: path.to_string_lossy().to_string(),
        xml_sha256: sha,
    }))
}

/// Rechazos del sidecar por configuración, no por un fallo técnico (T9a): envío real
/// apagado (S3: sin `--allow-aeat`, o sin `--allow-production` en producción) o puerto no
/// permitido. Ver `sidecar/src/handlers.rs`, `invoke_submit`.
fn configuration_error(err: &str) -> bool {
    const CODES: [&str; 3] = [
        "aeat_calls_disabled",
        "production_endpoint_disabled",
        "endpoint_name_not_allowed",
    ];
    err.strip_prefix("sidecar_http_")
        .and_then(|rest| rest.split_once(": "))
        .is_some_and(|(_, code)| CODES.contains(&code))
}

/// Estado de la cola sin enviar nada.
pub fn status(
    state: &AppState,
    last_error: Option<String>,
    busy: bool,
) -> Result<RemisionStatus, String> {
    let conn = state.lock()?;
    let pending = db::pending_remision(&conn)?;
    let settings = db::get_app_settings(&conn)?;
    let endpoint = settings.effective_endpoint();
    let now = Utc::now();
    let mut next_attempt_at: Option<String> = None;
    let mut seen: Vec<&str> = Vec::new();
    for item in &pending {
        if seen.contains(&item.company_id.as_str()) {
            continue;
        }
        seen.push(&item.company_id);
        if let Err(err) =
            verifactu_submit::check_wait_time(&conn, &item.invoice_id, endpoint.as_str(), now)
        {
            if let Some(at) = err.strip_prefix(WAIT_PREFIX) {
                // RFC 3339 en UTC con el mismo formato: el orden de texto es el de tiempo.
                if next_attempt_at
                    .as_deref()
                    .is_none_or(|current| at < current)
                {
                    next_attempt_at = Some(at.to_string());
                }
            }
        }
    }
    Ok(RemisionStatus {
        pending: pending.len(),
        oldest_pending_at: pending
            .iter()
            .filter_map(|item| chronological(&item.generated_at).map(|at| (at, &item.generated_at)))
            .min()
            .map(|(_, text)| text.clone()),
        last_attempt_at: db::last_remision_attempt(&conn)?,
        next_attempt_at,
        last_error,
        sending_enabled: settings.aeat_sending_enabled,
        busy,
    })
}

/// `generated_at` lleva zona horaria variable: se compara como instante, no como texto.
fn chronological(value: &str) -> Option<chrono::DateTime<Utc>> {
    chrono::DateTime::parse_from_rfc3339(value)
        .ok()
        .map(|at| at.with_timezone(&Utc))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::tests::{company, invoice, seeded_conn};
    use crate::domain::invoice::InvoiceStatus;
    use crate::domain::settings::AppSettingsInput;
    use crate::services::audit::AuditEvent;
    use fiscal_contract::http::{read_http_message, response_bytes};
    use fiscal_contract::{verify_hmac_hex, HEADER_SIGNATURE, MAX_BODY_BYTES};
    use serde_json::Value;
    use std::io::{BufReader, Write};
    use std::net::TcpListener;
    use std::path::PathBuf;
    use std::sync::{Arc, Mutex};

    const SECRET: [u8; 32] = [7; 32];

    type Reply = Box<dyn FnOnce(&Value) -> Value + Send>;

    /// Servidor local que habla el protocolo del sidecar (HMAC por loopback) y contesta
    /// las respuestas de `replies` en orden. Guarda el `xml` de cada petición.
    struct FakeSidecar {
        client: SidecarClient,
        received: Arc<Mutex<Vec<String>>>,
    }

    fn fake_sidecar(replies: Vec<Reply>) -> FakeSidecar {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let received = Arc::new(Mutex::new(Vec::new()));
        let log = Arc::clone(&received);
        std::thread::spawn(move || {
            for reply in replies {
                let Ok((stream, _)) = listener.accept() else {
                    return;
                };
                let request =
                    read_http_message(&mut BufReader::new(&stream), MAX_BODY_BYTES).unwrap();
                assert!(verify_hmac_hex(
                    &SECRET,
                    &request.body,
                    request.header(HEADER_SIGNATURE).unwrap()
                ));
                let body: Value = serde_json::from_slice(&request.body).unwrap();
                log.lock()
                    .unwrap()
                    .push(body["xml"].as_str().unwrap().to_string());
                let answer = reply(&body);
                // Como el sidecar real: sus rechazos llevan `error` y van con 409.
                let code = if answer.get("error").is_some() {
                    409
                } else {
                    200
                };
                (&stream)
                    .write_all(&response_bytes(
                        code,
                        "application/json",
                        answer.to_string().as_bytes(),
                    ))
                    .unwrap();
            }
        });
        FakeSidecar {
            client: SidecarClient {
                port,
                secret: SECRET.to_vec(),
            },
            received,
        }
    }

    fn aeat(status: &'static str, wait: Option<u64>) -> Reply {
        Box::new(move |body: &Value| {
            serde_json::json!({
                "xml_sha256": body["xml_sha256"], "endpoint_name": body["endpoint_name"],
                "operation": "RegFactuSistemaFacturacion", "status": status, "http_status": 200,
                "csv": if status.starts_with("accepted") { Some("A-CSV") } else { None },
                "estado_envio": null, "estado_registro": null, "codigo_error": null,
                "descripcion_error": if status == "transport_error" { Some("aeat_timeout") } else { None },
                "tiempo_espera_envio_seconds": wait, "soap_fault": null, "errores": [],
                "external_call_performed": true
            })
        })
    }

    /// Rechazo del sidecar antes de llamar a la AEAT (`handlers::invoke_submit`).
    fn sidecar_rejects(code: &'static str) -> Reply {
        Box::new(
            move |_: &Value| serde_json::json!({ "error": code, "external_call_performed": false }),
        )
    }

    struct Fixture {
        state: AppState,
        invoices: Vec<String>,
        dir: PathBuf,
        company_id: String,
        customer_id: String,
    }

    /// Emite otra factura de la empresa, encadenada a la última, generada a `issued_at`.
    fn issue(
        conn: &mut Connection,
        company_id: &str,
        customer_id: &str,
        issued_at: String,
    ) -> String {
        let (count, previous): (i64, Option<String>) = conn
            .query_row(
                "SELECT COUNT(*), (SELECT fiscal_hash FROM fiscal_records ORDER BY rowid DESC LIMIT 1)
                 FROM fiscal_records",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap();
        let mut issued = invoice(company_id.to_string(), customer_id.to_string());
        issued.number = Some(count + 1);
        issued.status = InvoiceStatus::Issued;
        issued.issued_at = Some(issued_at);
        let hash = format!("{count:X}").repeat(64)[..64].to_string();
        let event = AuditEvent::invoice_issued(
            issued.id.clone(),
            "tester".to_string(),
            hash.clone(),
            db::latest_audit_hash(conn).unwrap(),
        );
        db::insert_issued_invoice_from_draft(
            conn,
            &issued,
            &hash,
            previous.as_deref(),
            &event,
            None,
        )
        .unwrap();
        issued.id
    }

    /// `n` facturas emitidas y encadenadas de una empresa, con el envío real encendido.
    fn fixture(n: usize, sending_enabled: bool) -> Fixture {
        let (mut conn, company, customer) = seeded_conn();
        // Hora local con desfase, como guarda la app las altas.
        let invoices = (0..n)
            .map(|index| {
                let at = format!("2026-05-28T12:0{index}:00+02:00");
                issue(&mut conn, &company.id, &customer.id, at)
            })
            .collect();
        set_settings(&conn, sending_enabled, "test");
        let dir = std::env::temp_dir().join(format!("cf-remision-{}", uuid::Uuid::new_v4()));
        Fixture {
            state: AppState {
                conn: std::sync::Mutex::new(conn),
                remision: std::sync::Mutex::new(()),
            },
            invoices,
            dir,
            company_id: company.id,
            customer_id: customer.id,
        }
    }

    fn set_settings(conn: &Connection, sending_enabled: bool, environment: &str) {
        db::update_app_settings(
            conn,
            AppSettingsInput {
                certificate_password_mode: "env".to_string(),
                aeat_sending_enabled: sending_enabled,
                verifactu_environment: environment.to_string(),
                production_confirmed: true,
                ..crate::db::tests::settings_input()
            },
        )
        .unwrap();
    }

    /// Emite una factura ahora de la empresa, con la cola en el estado que haya dejado el test.
    fn issue_now(fx: &Fixture, company_id: &str) -> String {
        // Milisegundos de margen: `julianday` compara con esa precisión.
        std::thread::sleep(std::time::Duration::from_millis(5));
        let mut conn = fx.state.lock().unwrap();
        let at = chrono::Local::now().to_rfc3339();
        let id = issue(&mut conn, company_id, &fx.customer_id, at);
        std::thread::sleep(std::time::Duration::from_millis(5));
        id
    }

    /// XML con la forma de la Cabecera real; el registro es solo el id de la factura.
    fn xml_with(registro: &str) -> String {
        format!(
            "<sfLR:RegFactuSistemaFacturacion>\n  <sfLR:Cabecera>\n    <sf:ObligadoEmision>\n    </sf:ObligadoEmision>\n  </sfLR:Cabecera>\n  <sfLR:RegistroFactura>{registro}</sfLR:RegistroFactura>\n</sfLR:RegFactuSistemaFacturacion>\n"
        )
    }

    fn write_alta(_: &Connection, invoice_id: &str, path: &str) -> Result<(), String> {
        std::fs::write(path, xml_with(invoice_id)).map_err(|err| err.to_string())
    }

    /// El XSD real se prueba en `verifactu::tests`.
    fn validate(_: &Path) -> Result<(), String> {
        Ok(())
    }

    fn incidencia(xml: &str) -> bool {
        xml.contains("<sf:Incidencia>S</sf:Incidencia>")
    }

    fn registro(xml: &str) -> &str {
        &xml[xml.find("<sfLR:RegistroFactura>").unwrap()..]
    }

    fn credentials() -> Credentials {
        Credentials {
            certificate_ref: "vault://certs/empresa".to_string(),
            certificate_password: None,
        }
    }

    fn run(fx: &Fixture, sidecar: &FakeSidecar, automatic: bool) -> RemisionStatus {
        let client = sidecar.client.clone();
        let connect = move || Ok(client.clone());
        Queue {
            state: &fx.state,
            client: &connect,
            xml_dir: &fx.dir,
            write_alta_xml: &write_alta,
            validate_xml: &validate,
        }
        .run(&credentials(), automatic)
        .unwrap()
    }

    /// Vuelta con el sidecar caído (no se pudo hablar con él).
    fn run_down(fx: &Fixture) -> RemisionStatus {
        let down = || Err::<SidecarClient, String>("sidecar_connection_error: refused".into());
        Queue {
            state: &fx.state,
            client: &down,
            xml_dir: &fx.dir,
            write_alta_xml: &write_alta,
            validate_xml: &validate,
        }
        .run(&credentials(), true)
        .unwrap()
    }

    fn incidencia_events(fx: &Fixture) -> i64 {
        fx.state
            .lock()
            .unwrap()
            .query_row(
                "SELECT COUNT(*) FROM audit_events WHERE action = ?1",
                [db::INCIDENCIA_ACTION],
                |row| row.get(0),
            )
            .unwrap()
    }

    fn sent_invoices(sidecar: &FakeSidecar, fx: &Fixture) -> Vec<usize> {
        sidecar
            .received
            .lock()
            .unwrap()
            .iter()
            .map(|xml| fx.invoices.iter().position(|id| xml.contains(id)).unwrap())
            .collect()
    }

    fn attempts(fx: &Fixture) -> i64 {
        fx.state
            .lock()
            .unwrap()
            .query_row(
                "SELECT COUNT(*) FROM audit_events WHERE action = 'remision_attempted'",
                [],
                |row| row.get(0),
            )
            .unwrap()
    }

    /// Simula que la espera de la AEAT ya pasó (las respuestas son inalterables salvo aquí).
    fn forget_wait(fx: &Fixture) {
        fx.state
            .lock()
            .unwrap()
            .execute(
                "UPDATE verifactu_submissions SET submitted_at = '2000-01-01T00:00:00Z'",
                [],
            )
            .unwrap();
    }

    #[test]
    fn sends_each_new_record_as_soon_as_it_runs() {
        let fx = fixture(1, true);
        let sidecar = fake_sidecar(vec![aeat("accepted", Some(60))]);
        let status = run(&fx, &sidecar, true);
        assert_eq!(sent_invoices(&sidecar, &fx), vec![0]);
        assert_eq!(status.pending, 0);
        assert!(status.last_attempt_at.is_some());
        assert_eq!(attempts(&fx), 1);
    }

    #[test]
    fn network_failure_leaves_it_pending_and_retry_marks_incidencia() {
        let fx = fixture(2, true);
        let sidecar = fake_sidecar(vec![
            aeat("transport_error", None),
            aeat("accepted", None),
            aeat("accepted", None),
        ]);
        let first = run(&fx, &sidecar, true);
        // Sin confirmar: el primero queda pendiente y el segundo no sale antes que él.
        assert_eq!(sent_invoices(&sidecar, &fx), vec![0]);
        assert_eq!(first.pending, 2);
        assert_eq!(first.last_error.as_deref(), Some("aeat_timeout"));

        let second = run(&fx, &sidecar, false);
        assert_eq!(sent_invoices(&sidecar, &fx), vec![0, 0, 1]);
        assert_eq!(second.pending, 0);
        let received = sidecar.received.lock().unwrap().clone();
        // T9a: el reintento avisa de la incidencia; el registro (y su huella) es el mismo.
        assert!(!incidencia(&received[0]) && incidencia(&received[1]));
        assert_eq!(registro(&received[0]), registro(&received[1]));
        // El segundo se generó antes del fallo: no estuvo parado por él.
        assert!(!incidencia(&received[2]));
        assert_eq!(attempts(&fx), 3);
    }

    #[test]
    fn record_generated_while_the_queue_is_blocked_marks_incidencia() {
        let fx = fixture(1, true);
        let sidecar = fake_sidecar(vec![
            aeat("transport_error", None),
            aeat("accepted", None),
            aeat("accepted", None),
            aeat("accepted", None),
        ]);
        run(&fx, &sidecar, true);
        let blocked = issue_now(&fx, &fx.company_id);
        run(&fx, &sidecar, true);
        // Tras una respuesta definitiva la cola ya no está parada: el siguiente va sin marca.
        let after = issue_now(&fx, &fx.company_id);
        run(&fx, &sidecar, true);
        let received = sidecar.received.lock().unwrap().clone();
        assert_eq!(received.len(), 4);
        assert!(received[2].contains(&blocked) && incidencia(&received[2]));
        assert!(received[3].contains(&after) && !incidencia(&received[3]));
    }

    #[test]
    fn rejection_is_not_an_incidencia() {
        let fx = fixture(1, true);
        let sidecar = fake_sidecar(vec![aeat("rejected", None), aeat("accepted", None)]);
        run(&fx, &sidecar, true);
        issue_now(&fx, &fx.company_id);
        run(&fx, &sidecar, true);
        let received = sidecar.received.lock().unwrap().clone();
        assert_eq!(received.len(), 2);
        assert!(!received.iter().any(|xml| incidencia(xml)));
    }

    #[test]
    fn respects_tiempo_espera_envio_and_chain_order() {
        let fx = fixture(3, true);
        let sidecar = fake_sidecar(vec![
            aeat("accepted", Some(60)),
            aeat("accepted", Some(60)),
            aeat("accepted", Some(60)),
        ]);
        let status = run(&fx, &sidecar, true);
        assert_eq!(sent_invoices(&sidecar, &fx), vec![0]);
        assert_eq!(status.pending, 2);
        assert!(
            status.next_attempt_at.is_some(),
            "la interfaz sabe cuándo volver"
        );
        // Otra vuelta durante la espera no envía ni cuenta como intento.
        run(&fx, &sidecar, true);
        assert_eq!(sent_invoices(&sidecar, &fx), vec![0]);
        assert_eq!(attempts(&fx), 1);

        forget_wait(&fx);
        run(&fx, &sidecar, true);
        forget_wait(&fx);
        run(&fx, &sidecar, true);
        assert_eq!(sent_invoices(&sidecar, &fx), vec![0, 1, 2]);
        // La espera de la AEAT es control de flujo (art. 16.2), no incidencia.
        assert!(!sidecar
            .received
            .lock()
            .unwrap()
            .iter()
            .any(|xml| incidencia(xml)));
    }

    #[test]
    fn duplicate_after_unconfirmed_closes_the_record_without_sending_again() {
        let fx = fixture(1, true);
        // El sidecar traduce `RegistroDuplicado` con estado `Correcta` a `accepted`.
        let sidecar = fake_sidecar(vec![aeat("transport_error", None), aeat("accepted", None)]);
        run(&fx, &sidecar, true);
        let status = run(&fx, &sidecar, true);
        assert_eq!(status.pending, 0);
        let again = run(&fx, &sidecar, false);
        assert_eq!(again.pending, 0);
        assert_eq!(
            sent_invoices(&sidecar, &fx).len(),
            2,
            "nada más tras aceptarse"
        );
    }

    #[test]
    fn rejected_record_does_not_block_the_next_one() {
        let fx = fixture(2, true);
        let sidecar = fake_sidecar(vec![aeat("rejected", None), aeat("accepted", None)]);
        let status = run(&fx, &sidecar, true);
        assert_eq!(sent_invoices(&sidecar, &fx), vec![0, 1]);
        assert_eq!(status.pending, 0);
    }

    #[test]
    fn sending_disabled_sends_nothing_and_reports_pending() {
        let fx = fixture(2, false);
        let sidecar = fake_sidecar(vec![]);
        let status = run(&fx, &sidecar, true);
        assert!(sidecar.received.lock().unwrap().is_empty());
        assert_eq!(status.pending, 2);
        assert!(!status.sending_enabled);
        assert_eq!(attempts(&fx), 0);
    }

    #[test]
    fn sidecar_down_stops_the_round_and_audits_the_attempt() {
        let fx = fixture(2, true);
        let status = run_down(&fx);
        assert_eq!(status.pending, 2);
        assert!(status
            .last_error
            .unwrap()
            .starts_with("sidecar_connection_error"));
        assert_eq!(attempts(&fx), 1, "se audita y no se intenta el siguiente");

        // T9a: el intento fallido es prueba de incidencia para ese registro, no para el otro.
        let sidecar = fake_sidecar(vec![aeat("accepted", None), aeat("accepted", None)]);
        run(&fx, &sidecar, true);
        let received = sidecar.received.lock().unwrap().clone();
        assert!(incidencia(&received[0]) && !incidencia(&received[1]));
    }

    #[test]
    fn sidecar_down_marks_every_company_it_stops() {
        let fx = fixture(1, true);
        let other = {
            let mut conn = fx.state.lock().unwrap();
            let mut company = company();
            company.tax_id = "B00000001".to_string();
            db::insert_company(&conn, &company).unwrap();
            let at = "2026-05-28T12:05:00+02:00".to_string();
            issue(&mut conn, &company.id, &fx.customer_id, at);
            company.id
        };
        run_down(&fx);
        assert_eq!(attempts(&fx), 1, "solo se intentó la primera empresa");
        // La otra empresa emite durante la caída: su cola también está parada.
        let during = issue_now(&fx, &other);
        let sidecar = fake_sidecar(vec![
            aeat("accepted", None),
            aeat("accepted", None),
            aeat("accepted", None),
        ]);
        run(&fx, &sidecar, true);
        let received = sidecar.received.lock().unwrap().clone();
        assert_eq!(received.len(), 3);
        assert!(received.iter().any(|xml| xml.contains(&during)));
        assert!(received.iter().all(|xml| incidencia(xml)));
    }

    #[test]
    fn local_failure_is_cleared_by_a_response_in_another_endpoint() {
        let fx = fixture(1, true);
        run_down(&fx);
        let sidecar = fake_sidecar(vec![aeat("accepted", None), aeat("accepted", None)]);
        run(&fx, &sidecar, true);
        // Tras responder Pruebas, se pasa a producción: el fallo antiguo ya no para la cola.
        set_settings(&fx.state.lock().unwrap(), true, "production");
        let new = issue_now(&fx, &fx.company_id);
        run(&fx, &sidecar, true);
        let received = sidecar.received.lock().unwrap().clone();
        assert!(incidencia(&received[0]));
        assert!(received[1].contains(&new) && !incidencia(&received[1]));
    }

    #[test]
    fn sending_disabled_rejections_are_not_an_incidencia() {
        for code in ["aeat_calls_disabled", "production_endpoint_disabled"] {
            let fx = fixture(1, false);
            let sidecar = fake_sidecar(vec![sidecar_rejects(code), aeat("accepted", None)]);
            // «Reintentar ahora» con el envío apagado: el sidecar lo rechaza por configuración.
            let status = run(&fx, &sidecar, false);
            assert_eq!(status.last_error, Some(format!("sidecar_http_409: {code}")));
            assert_eq!(incidencia_events(&fx), 0, "{code}");
            set_settings(&fx.state.lock().unwrap(), true, "test");
            run(&fx, &sidecar, true);
            let received = sidecar.received.lock().unwrap().clone();
            assert_eq!(received.len(), 2);
            assert!(!incidencia(&received[1]), "{code}");
        }
    }

    #[test]
    fn only_one_round_at_a_time() {
        let fx = fixture(1, true);
        let sidecar = fake_sidecar(vec![]);
        let _held = fx.state.remision.lock().unwrap();
        let status = run(&fx, &sidecar, true);
        assert!(status.busy);
        assert!(sidecar.received.lock().unwrap().is_empty());
    }

    /// Anulación pendiente de la primera factura, con su XML exportado (`anulacion`).
    fn void_pending(fx: &Fixture) -> String {
        let invoice_id = fx.invoices[0].clone();
        std::fs::create_dir_all(&fx.dir).unwrap();
        let path = fx.dir.join("anulacion.xml").to_string_lossy().to_string();
        std::fs::write(&path, xml_with("anulacion")).unwrap();
        {
            let conn = fx.state.lock().unwrap();
            let hash = "E".repeat(64);
            let event = AuditEvent::invoice_voided(
                invoice_id.clone(),
                "tester".to_string(),
                hash.clone(),
                db::latest_audit_hash(&conn).unwrap(),
            );
            db::audited(&conn, |tx| {
                db::insert_anulacion_record_tx(
                    tx,
                    &invoice_id,
                    &hash,
                    Some(&"0".repeat(64)),
                    // 10:30Z es posterior al alta (10:00Z), pero su texto ordena antes de «12:00+02:00».
                    "2026-05-28T10:30:00Z",
                    &path,
                    &event,
                    "Error en el importe",
                )
            })
            .unwrap();
            verifactu_submit::record_xml_export(
                &conn,
                &invoice_id,
                &path,
                db::ANULACION_PAYLOAD_VERSION,
            )
            .unwrap();
        }
        invoice_id
    }

    fn invoice_status(fx: &Fixture, invoice_id: &str) -> String {
        fx.state
            .lock()
            .unwrap()
            .query_row(
                "SELECT status FROM invoices WHERE id = ?1",
                [invoice_id],
                |row| row.get(0),
            )
            .unwrap()
    }

    #[test]
    fn sends_pending_anulacion_after_its_alta() {
        let fx = fixture(1, true);
        let invoice_id = void_pending(&fx);
        let sidecar = fake_sidecar(vec![aeat("accepted", None), aeat("accepted", None)]);
        let status = run(&fx, &sidecar, true);
        let received = sidecar.received.lock().unwrap().clone();
        assert_eq!(received.len(), 2);
        assert!(received[0].contains(&invoice_id), "primero el alta");
        assert!(received[1].contains("anulacion"));
        assert_eq!(status.pending, 0);
        assert_eq!(invoice_status(&fx, &invoice_id), "Void");
    }

    #[test]
    fn anulacion_retry_after_failure_marks_incidencia_and_voids() {
        let fx = fixture(1, true);
        let invoice_id = void_pending(&fx);
        let sidecar = fake_sidecar(vec![
            aeat("accepted", None),
            aeat("transport_error", None),
            aeat("transport_error", None),
            aeat("accepted", None),
        ]);
        run(&fx, &sidecar, true);
        run(&fx, &sidecar, true);
        let status = run(&fx, &sidecar, true);
        let received = sidecar.received.lock().unwrap().clone();
        assert_eq!(received.len(), 4);
        assert!(!incidencia(&received[1]) && incidencia(&received[2]));
        assert_eq!(registro(&received[1]), registro(&received[2]));
        assert_eq!(received[2], received[3], "la copia marcada se reusa");
        assert_eq!(status.pending, 0);
        assert_eq!(invoice_status(&fx, &invoice_id), "Void");
    }
}
