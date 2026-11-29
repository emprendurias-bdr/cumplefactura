//! IPC fiscal local: exportaciones, XML VERI*FACTU, cadena, copia de seguridad y envío.
//!
//! El envío a la AEAT pasa siempre por el sidecar (`services::sidecar_process`):
//! la app nunca abre certificados ni conexiones salientes. Toda respuesta del envío
//! se guarda (`verifactu_submission_list`); reenviar es siempre decisión del usuario.
//! `backup_restore` solo valida salvo con `confirm = true` (ver `db::backup`).

use crate::db::{
    self, AppState, AuditSummary, FiscalRecordSummary, InvoiceListFilters, ListPagination,
    PreviousInvoiceLink, VerifactuSubmissionSummary,
};
use crate::domain::require;
use crate::services::audit::{self, AuditEvent};
use crate::services::export;
use crate::services::fiscal_chain::{self, FiscalChainVerification};
use crate::services::rectification_advisor::{self, RectificationAdvice, RectificationAdviceInput};
use crate::services::sidecar_process::{LaunchConfig, SidecarManager};
use crate::services::verifactu;
use crate::services::verifactu_submit::{self, SubmitInput, XmlExport};
use chrono::Utc;
use fiscal_contract::messages::{InvokeSubmitResponse, SubmitPreflightResponse};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;
use tauri::{AppHandle, Manager, State};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupResult {
    pub target_path: String,
    pub status: String,
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VerifactuXmlResult {
    pub target_path: String,
    pub status: String,
    pub xsd_validated: bool,
    /// Exportación registrada: su `export_id` y `xml_sha256` habilitan el envío.
    #[serde(flatten)]
    pub export: XmlExport,
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupRestoreResult {
    pub source_path: String,
    /// `validated-only` · `restored` · `rolled_back`.
    pub status: String,
    pub destructive_restore_performed: bool,
    /// Copia de la base anterior, hecha antes de sustituirla.
    pub safety_backup_path: Option<String>,
    pub chain_ok: Option<bool>,
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportResult {
    pub target_path: String,
    pub status: String,
    pub notes: Vec<String>,
}

/// Resultado del envío: respuesta AEAT interpretada y el identificador de la fila
/// guardada en `verifactu_submissions` (también si fue `transport_error`).
#[derive(Debug, Clone, Serialize)]
pub struct VerifactuSubmission {
    pub invoice_id: String,
    pub export_id: String,
    pub submission_id: String,
    #[serde(flatten)]
    pub aeat: InvokeSubmitResponse,
}

/// Asistente técnico R1–R5 / S|I (no decide causa jurídica).
#[tauri::command]
pub fn rectification_advice(
    input: RectificationAdviceInput,
) -> Result<RectificationAdvice, String> {
    Ok(rectification_advisor::advise(input))
}

/// Copia de seguridad SQLite a path nuevo.
#[tauri::command]
pub fn backup_export(
    state: State<'_, AppState>,
    target_path: String,
) -> Result<BackupResult, String> {
    require("target_path", &target_path)?;

    let conn = state.lock()?;
    db::audited_file_export(
        &conn,
        &target_path,
        || db::backup_database(&conn, &target_path),
        |tx, ()| {
            // La copia se identifica por su SHA-256, no por la ruta (dato personal).
            let entity_id = file_sha256(&target_path)?;
            let payload = serde_json::json!({ "target_path": target_path });
            db::audit_change(tx, "backup", &entity_id, "backup_exported", &payload)
        },
    )?;
    // N4: junto a la copia, los XML archivados en `<app_data>/registros`.
    let archived = db::backup_xml_archive(&conn, Path::new(&target_path))?;

    Ok(BackupResult {
        notes: vec![
            "SQLite backup created with VACUUM INTO.".to_string(),
            format!(
                "XML archivados copiados en {}: {archived}.",
                db::xml_archive_backup_dir(Path::new(&target_path)).display()
            ),
        ],
        target_path,
        status: "created".to_string(),
    })
}

/// Restaurar copia. Sin `confirm` (o `false`) solo valida; con `true` sustituye la
/// base activa con copia previa y vuelta atrás si la cadena fiscal no verifica.
#[tauri::command]
pub fn backup_restore(
    state: State<'_, AppState>,
    source_path: String,
    confirm: Option<bool>,
) -> Result<BackupRestoreResult, String> {
    require("source_path", &source_path)?;
    export::validate_restore_source(&source_path)?;
    db::validate_backup_file(Path::new(&source_path))?;
    if !confirm.unwrap_or(false) {
        return Ok(BackupRestoreResult {
            source_path,
            status: "validated-only".to_string(),
            destructive_restore_performed: false,
            safety_backup_path: None,
            chain_ok: None,
            notes: vec![
                "Copia válida. Confirma para sustituir la base actual (se guarda antes una copia previa).".to_string(),
            ],
        });
    }
    // El evento identifica la copia por su SHA-256, no por la ruta (dato personal).
    let source_sha256 = file_sha256(&source_path)?;
    let mut conn = state.lock()?;
    let outcome = db::restore_database(&mut conn, Path::new(&source_path))?;
    // Restauración de copia (TipoEvento 07 de EventosSIF), en la base que queda activa.
    let action = if outcome.status == "restored" {
        "backup_restored"
    } else {
        "backup_restore_rolled_back"
    };
    let payload = serde_json::json!({
        "source_path": source_path,
        "safety_backup_path": outcome.safety_backup_path,
        "chain_ok": outcome.chain_ok,
    });
    // Sin evento la restauración no queda registrada: el fallo llega a la interfaz con el
    // estado y la copia previa, para poder volver atrás.
    record_restore_event(&conn, &source_sha256, action, &payload).map_err(|err| {
        format!(
            "restore_audit_failed: {err}; estado {}; copia previa en {}",
            outcome.status, outcome.safety_backup_path
        )
    })?;
    Ok(BackupRestoreResult {
        source_path,
        status: outcome.status.to_string(),
        destructive_restore_performed: outcome.status == "restored",
        safety_backup_path: Some(outcome.safety_backup_path),
        chain_ok: outcome.chain_ok,
        notes: outcome.notes,
    })
}

#[tauri::command]
pub fn invoice_export_json(
    state: State<'_, AppState>,
    invoice_id: String,
    target_path: String,
) -> Result<ExportResult, String> {
    require("invoice_id", &invoice_id)?;
    require("target_path", &target_path)?;
    let conn = state.lock()?;
    let invoice = db::invoice_pdf_data(&conn, &invoice_id)?;
    db::audited_file_export(
        &conn,
        &target_path,
        || export::write_invoice_json(&target_path, &invoice),
        |tx, ()| {
            let payload = serde_json::json!({ "target_path": target_path });
            db::audit_change(tx, "invoice", &invoice_id, "json_exported", &payload)
        },
    )?;
    Ok(ExportResult {
        target_path,
        status: "created".to_string(),
        notes: vec!["Invoice JSON export created locally.".to_string()],
    })
}

/// CSV de facturas con los mismos filtros que el listado (`InvoiceListFilters`).
#[tauri::command]
pub fn invoice_export_csv(
    state: State<'_, AppState>,
    filters: Option<InvoiceListFilters>,
    target_path: String,
) -> Result<ExportResult, String> {
    require("target_path", &target_path)?;
    let conn = state.lock()?;
    let filtered = filters.is_some();
    let invoices = db::list_invoices_filtered(&conn, filters.unwrap_or_default())?;
    db::audited_file_export(
        &conn,
        &target_path,
        || export::write_invoice_csv(&target_path, &invoices),
        |tx, ()| {
            let payload =
                serde_json::json!({ "target_path": target_path, "invoices": invoices.len() });
            db::audit_change(tx, "export", &target_path, "csv_exported", &payload)
        },
    )?;
    Ok(ExportResult {
        target_path,
        status: "created".to_string(),
        notes: vec![
            "Invoice CSV export created locally.".to_string(),
            filters_note(filtered, invoices.len()),
        ],
    })
}

/// Auditoría fiscal. Con filtros: facturas filtradas y solo los registros fiscales y
/// eventos de auditoría de esas facturas. La verificación de la cadena es siempre
/// completa: una cadena no se puede comprobar a trozos.
#[tauri::command]
pub fn fiscal_audit_export(
    state: State<'_, AppState>,
    filters: Option<InvoiceListFilters>,
    target_path: String,
) -> Result<ExportResult, String> {
    require("target_path", &target_path)?;
    let conn = state.lock()?;
    let filtered = filters.is_some();
    let invoices = db::list_invoices_filtered(&conn, filters.unwrap_or_default())?;
    let (audit_events, fiscal_records) = audit_rows_for(&conn, &invoices, filtered)?;
    let note = filters_note(filtered, invoices.len());
    let verification = fiscal_chain::verify(&conn)?;
    db::audited_file_export(
        &conn,
        &target_path,
        || {
            export::write_fiscal_audit_json(
                &target_path,
                invoices,
                audit_events,
                fiscal_records,
                verification,
            )
        },
        |tx, ()| {
            let payload = serde_json::json!({ "target_path": target_path, "filtered": filtered });
            db::audit_change(
                tx,
                "export",
                &target_path,
                "fiscal_audit_exported",
                &payload,
            )
        },
    )?;
    Ok(ExportResult {
        target_path,
        status: "created".to_string(),
        notes: vec![
            "Fiscal audit export created locally.".to_string(),
            note,
            "This is traceability evidence, not certification.".to_string(),
        ],
    })
}

/// Eventos de auditoría y registros fiscales completos; con filtros, solo los de `invoices`.
fn audit_rows_for(
    conn: &rusqlite::Connection,
    invoices: &[db::InvoiceSummary],
    filtered: bool,
) -> Result<(Vec<AuditSummary>, Vec<FiscalRecordSummary>), String> {
    let mut events = db::list_audit_events(conn)?;
    let mut records = db::list_fiscal_records(conn)?;
    if filtered {
        let ids: std::collections::HashSet<&str> =
            invoices.iter().map(|invoice| invoice.id.as_str()).collect();
        events.retain(|event| ids.contains(event.entity_id.as_str()));
        records.retain(|record| ids.contains(record.invoice_id.as_str()));
    }
    Ok((events, records))
}

fn filters_note(filtered: bool, invoices: usize) -> String {
    if filtered {
        format!("Filters applied; {invoices} invoices exported.")
    } else {
        format!("No filters supplied; all {invoices} invoices exported.")
    }
}

#[tauri::command]
pub fn verifactu_xml_draft_export(
    app: AppHandle,
    state: State<'_, AppState>,
    invoice_id: String,
    target_path: String,
) -> Result<VerifactuXmlResult, String> {
    require("invoice_id", &invoice_id)?;
    require("target_path", &target_path)?;

    let conn = state.lock()?;
    let invoice = db::invoice_pdf_data(&conn, &invoice_id)?;
    let previous = match db::previous_fiscal_record_link_for_invoice(&conn, &invoice_id, "Alta")? {
        Some(link) => Some(link),
        None => db::previous_issued_invoice_link(&conn, &invoice_id)?,
    };
    let has_previous = previous.is_some();
    let assets = resolve_verifactu_xsd_assets(&app)?;
    let export = db::audited_file_export(
        &conn,
        &target_path,
        || {
            verifactu::write_verifactu_xml_draft_validated(
                &target_path,
                &invoice,
                previous.as_ref(),
                &assets,
            )
        },
        |tx, _| {
            let export = verifactu_submit::record_xml_export(
                tx,
                &invoice_id,
                &target_path,
                verifactu_submit::PAYLOAD_VERSION,
            )?;
            db::audit_change(tx, "invoice", &invoice_id, "xml_exported", &export)?;
            Ok(export)
        },
    )?;

    Ok(VerifactuXmlResult {
        target_path,
        status: "draft-created-xsd-valid".to_string(),
        xsd_validated: true,
        export,
        notes: vec![
            "XML alta generated and validated against local AEAT XSD; not submitted yet."
                .to_string(),
            "XSD validation is structural, not full fiscal/legal compliance.".to_string(),
            if has_previous {
                "Includes provisional RegistroAnterior."
            } else {
                "Marked as provisional PrimerRegistro."
            }
            .to_string(),
        ],
    })
}

#[tauri::command]
pub fn verifactu_xml_anulacion_draft_export(
    app: AppHandle,
    state: State<'_, AppState>,
    invoice_id: String,
    target_path: String,
    reason: String,
    sin_registro_previo: Option<bool>,
) -> Result<VerifactuXmlResult, String> {
    require("invoice_id", &invoice_id)?;
    require("target_path", &target_path)?;
    // Motivo obligatorio (design.md §7.7): solo va a la factura y a la auditoría, nunca al XML.
    if reason.trim().is_empty() {
        return Err("reason_required".to_string());
    }

    let conn = state.lock()?;
    let invoice = db::invoice_pdf_data(&conn, &invoice_id)?;
    // Desde «Anulación rechazada» se reintenta con un registro nuevo (decisión 12.1).
    if invoice.status != "Issued" && invoice.status != db::VOID_REJECTED {
        return Err("anulacion requires invoice status Issued or VoidRejected".to_string());
    }
    if invoice.fiscal_hash.is_none() {
        return Err("anulacion requires an issued invoice fiscal_hash".to_string());
    }
    // N4: hora local con desfase, nunca anterior al último registro de la empresa.
    let generated_at = verifactu::generated_at_now();
    let head = db::latest_fiscal_record_head(&conn, &invoice.company_id)?;
    verifactu::check_generated_at_after(head.as_ref().map(|(_, at)| at.as_str()), &generated_at)?;
    let rechazo_previo = db::latest_anulacion_rejected(&conn, &invoice_id)?;
    // Decisión 12.2: solo si la AEAT rechazó la última anulación porque el alta no consta
    // y la persona lo ha confirmado en la interfaz.
    let sin_registro_previo = sin_registro_previo.unwrap_or(false);
    if sin_registro_previo
        && (invoice.status != db::VOID_REJECTED
            || !db::latest_anulacion_rejection(&conn, &invoice_id)?
                .is_some_and(|rejection| rejection.propose_sin_registro_previo))
    {
        return Err("sin_registro_previo_not_proposed".to_string());
    }
    let flags = verifactu::AnulacionFlags {
        rechazo_previo,
        sin_registro_previo,
    };
    let previous = match db::latest_fiscal_record_link_for_company(&conn, &invoice.company_id)? {
        Some(link) => link,
        None => invoice_self_link(&invoice)?,
    };
    let cancellation_hash = verifactu::calculate_invoice_registro_anulacion_hash(
        &invoice,
        &previous.fiscal_hash,
        &generated_at,
    )?;
    let assets = resolve_verifactu_xsd_assets(&app)?;
    let previous_audit_hash = db::latest_audit_hash(&conn)?;
    let audit_event = AuditEvent::invoice_voided(
        invoice.id.clone(),
        audit::system_actor(),
        cancellation_hash.clone(),
        previous_audit_hash,
    );
    // Registro de anulación, exportación del XML y sus eventos: una sola transacción (S2b).
    // N4: el registro guarda la copia de `<app_data>/registros`, no la ruta elegida por el usuario.
    let mut archived: Option<std::path::PathBuf> = None;
    let export = db::audited_file_export(
        &conn,
        &target_path,
        || {
            verifactu::write_verifactu_anulacion_xml_draft_validated(
                &target_path,
                &invoice,
                &previous,
                &generated_at,
                flags,
                &assets,
            )?;
            // `audited_file_export` solo borra el exportado si falla la transacción, no aquí.
            let archive =
                archive_anulacion_xml(&app, &conn, &invoice, &target_path).inspect_err(|_| {
                    let _ = fs::remove_file(&target_path);
                })?;
            archived = Some(archive.clone());
            Ok(archive)
        },
        |tx, archive| {
            db::insert_anulacion_record_tx(
                tx,
                &invoice_id,
                &cancellation_hash,
                Some(&previous.fiscal_hash),
                &generated_at,
                &archive.to_string_lossy(),
                &audit_event,
                &reason,
            )?;
            let export = verifactu_submit::record_xml_export(
                tx,
                &invoice_id,
                &target_path,
                db::ANULACION_PAYLOAD_VERSION,
            )?;
            db::audit_change(tx, "invoice", &invoice_id, "xml_exported", &export)?;
            Ok(export)
        },
    );
    // Sin registro no debe quedar copia archivada (el exportado ya lo borra `audited_file_export`).
    if export.is_err() {
        if let Some(archive) = &archived {
            let _ = fs::remove_file(archive);
        }
    }
    let export = export?;

    let mut notes = vec![
        "XML anulacion generated, XSD-validated and recorded in fiscal chain; invoice is VoidPending until the AEAT accepts it."
            .to_string(),
        "Not submitted to AEAT yet.".to_string(),
        "XSD validation is structural, not full fiscal/legal compliance.".to_string(),
    ];
    if rechazo_previo {
        notes.push("Previous anulacion was rejected by the AEAT: RechazoPrevio=S.".to_string());
    }
    if sin_registro_previo {
        notes.push("Alta not registered at the AEAT: SinRegistroPrevio=S.".to_string());
    }
    Ok(VerifactuXmlResult {
        target_path,
        status: "anulacion-created-xsd-valid-recorded".to_string(),
        xsd_validated: true,
        export,
        notes,
    })
}

#[tauri::command]
pub fn audit_list(
    state: State<'_, AppState>,
    pagination: Option<ListPagination>,
) -> Result<Vec<AuditSummary>, String> {
    let conn = state.lock()?;
    db::list_audit_events_paginated(&conn, pagination.unwrap_or_default())
}

#[tauri::command]
pub fn fiscal_record_list(
    state: State<'_, AppState>,
    pagination: Option<ListPagination>,
) -> Result<Vec<FiscalRecordSummary>, String> {
    let conn = state.lock()?;
    db::list_fiscal_records_paginated(&conn, pagination.unwrap_or_default())
}

/// Verifica cadena de huellas fiscales en SQLite.
#[tauri::command]
pub fn fiscal_chain_verify(state: State<'_, AppState>) -> Result<FiscalChainVerification, String> {
    let conn = state.lock()?;
    fiscal_chain::verify(&conn)
}

/// Comprueba con el sidecar si el XML exportado se podría enviar ahora.
/// No llama a la AEAT.
#[tauri::command]
pub fn verifactu_submit_preflight(
    app: AppHandle,
    state: State<'_, AppState>,
    sidecar: State<'_, SidecarManager>,
    mut input: SubmitInput,
) -> Result<SubmitPreflightResponse, String> {
    let (_, endpoint_name) = checked_submission(&state, &mut input)?;
    let client = sidecar.client(|| LaunchConfig::resolve(&app))?;
    verifactu_submit::preflight(&client, &input, &endpoint_name)
}

/// Envía el XML exportado a la AEAT a través del sidecar y guarda cada intento.
/// Si falla después de poder llegar a la AEAT (sin respuesta, respuesta ilegible o
/// incoherente), se guarda como `transport_error` («sin confirmar»), nunca como
/// aceptado ni rechazado. Un `transport_error` previo no bloquea: se reintenta a mano.
/// Si el XML era una anulación, la respuesta decide el estado de la factura
/// (`db::record_verifactu_submission`).
#[tauri::command]
pub fn verifactu_submit(
    app: AppHandle,
    state: State<'_, AppState>,
    sidecar: State<'_, SidecarManager>,
    mut input: SubmitInput,
) -> Result<VerifactuSubmission, String> {
    let (xml, endpoint_name) = checked_submission(&state, &mut input)?;
    {
        let conn = state.lock()?;
        verifactu_submit::check_wait_time(&conn, &input.invoice_id, &endpoint_name, Utc::now())?;
    }
    let client = sidecar.client(|| LaunchConfig::resolve(&app))?;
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
    Ok(VerifactuSubmission {
        invoice_id: input.invoice_id,
        export_id: input.export_id,
        submission_id,
        aeat,
    })
}

/// Paquete de envío de una anulación pendiente (mismos campos que el de la interfaz).
#[derive(Debug, Clone, Serialize)]
pub struct PendingAnulacion {
    pub invoice_id: String,
    pub export_id: String,
    pub xml_path: String,
    pub xml_sha256: String,
}

/// XML de la anulación pendiente de una factura, listo para enviar o reintentar
/// (también tras reiniciar la app). `None` si la factura no tiene anulación pendiente.
#[tauri::command]
pub fn verifactu_pending_anulacion(
    state: State<'_, AppState>,
    invoice_id: String,
) -> Result<Option<PendingAnulacion>, String> {
    require("invoice_id", &invoice_id)?;
    let conn = state.lock()?;
    Ok(db::pending_anulacion_export(&conn, &invoice_id)?.map(
        |(export_id, xml_path, xml_sha256)| PendingAnulacion {
            invoice_id,
            export_id,
            xml_path,
            xml_sha256,
        },
    ))
}

/// Rechazo de la última anulación de la factura (códigos de la AEAT y si se propone
/// `SinRegistroPrevio=S`). `None` si la última anulación no fue rechazada.
#[tauri::command]
pub fn invoice_anulacion_rejection(
    state: State<'_, AppState>,
    invoice_id: String,
) -> Result<Option<db::AnulacionRejection>, String> {
    require("invoice_id", &invoice_id)?;
    let conn = state.lock()?;
    db::latest_anulacion_rejection(&conn, &invoice_id)
}

/// Desistir de una anulación rechazada: la factura vuelve a «Emitida» (decisión 12.1).
#[tauri::command]
pub fn invoice_void_desist(state: State<'_, AppState>, invoice_id: String) -> Result<(), String> {
    require("invoice_id", &invoice_id)?;
    let mut conn = state.lock()?;
    db::desist_rejected_anulacion(&mut conn, &invoice_id)
}

/// Respuestas de la AEAT guardadas, de la más reciente a la más antigua.
#[tauri::command]
pub fn verifactu_submission_list(
    state: State<'_, AppState>,
    invoice_id: Option<String>,
) -> Result<Vec<VerifactuSubmissionSummary>, String> {
    let conn = state.lock()?;
    db::list_verifactu_submissions(&conn, invoice_id.as_deref())
}

/// Comprobaciones comunes a preflight y envío. Devuelve el XML y el endpoint configurado.
/// En modo `env` descarta la contraseña que llegue de la interfaz: manda el entorno del sidecar.
fn checked_submission(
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
    Ok((xml, settings.verifactu_endpoint_name))
}

fn resolve_verifactu_xsd_assets(app: &AppHandle) -> Result<verifactu::VerifactuXsdAssets, String> {
    let mut errors = Vec::new();

    if let Ok(resource_dir) = app.path().resource_dir() {
        let candidates = [
            (
                resource_dir
                    .join("tools")
                    .join("validate-verifactu-xsd.ps1"),
                resource_dir.join("xsd").join("verifactu"),
            ),
            (
                resource_dir.join("validate-verifactu-xsd.ps1"),
                resource_dir.join("resources").join("xsd").join("verifactu"),
            ),
        ];

        for (script_path, schema_dir) in candidates {
            match verifactu::VerifactuXsdAssets::new(script_path, schema_dir) {
                Ok(assets) => return Ok(assets),
                Err(err) => errors.push(err),
            }
        }
    }

    match verifactu::dev_verifactu_xsd_assets() {
        Ok(assets) => Ok(assets),
        Err(err) => {
            errors.push(err);
            Err(format!(
                "cannot resolve VERI*FACTU XSD assets: {}",
                errors.join(" | ")
            ))
        }
    }
}

/// Copia el XML de anulación ya validado a su ruta de archivo y la devuelve.
fn archive_anulacion_xml(
    app: &AppHandle,
    conn: &rusqlite::Connection,
    invoice: &db::InvoicePdfData,
    exported_path: &str,
) -> Result<std::path::PathBuf, String> {
    let num_serie = invoice
        .num_serie
        .as_deref()
        .ok_or_else(|| "issued invoice missing num_serie".to_string())?;
    let app_data = crate::db::app_data_dir(app)?;
    let archive = verifactu::archive_xml_path(
        &app_data,
        invoice.fiscal_year,
        &invoice.company_tax_id,
        num_serie,
        "Anulacion",
    );
    db::ensure_archive_path_free(conn, &archive)?;
    let xml = fs::read_to_string(exported_path).map_err(|err| format!("XML read error: {err}"))?;
    verifactu::write_archive_xml(&archive, &xml)?;
    Ok(archive)
}

fn invoice_self_link(invoice: &db::InvoicePdfData) -> Result<PreviousInvoiceLink, String> {
    let number = invoice
        .number
        .ok_or_else(|| "issued invoice missing number".to_string())?;
    let num_serie = invoice
        .num_serie
        .clone()
        .ok_or_else(|| "issued invoice missing num_serie".to_string())?;
    let issued_at = invoice
        .issued_at
        .clone()
        .ok_or_else(|| "issued invoice missing issued_at".to_string())?;
    let fiscal_hash = invoice
        .fiscal_hash
        .clone()
        .ok_or_else(|| "issued invoice missing fiscal_hash".to_string())?;

    Ok(PreviousInvoiceLink {
        company_tax_id: invoice.company_tax_id.clone(),
        series: invoice.series.clone(),
        number,
        num_serie,
        issued_at,
        fiscal_hash,
    })
}

/// Evento de restauración de copia (TipoEvento 07 de EventosSIF) en la base activa.
fn record_restore_event(
    conn: &rusqlite::Connection,
    source_sha256: &str,
    action: &str,
    payload: &serde_json::Value,
) -> Result<(), String> {
    let tx = db::write_tx(conn)?;
    db::audit_change(&tx, "backup", source_sha256, action, payload)?;
    tx.commit().map_err(|err| err.to_string())
}

/// SHA-256 (hex) del fichero en `path`, sin cargarlo entero en memoria.
fn file_sha256(path: &str) -> Result<String, String> {
    use sha2::{Digest, Sha256};
    let mut file = fs::File::open(path).map_err(|err| format!("file read error: {err}"))?;
    let mut hasher = Sha256::new();
    std::io::copy(&mut file, &mut hasher).map_err(|err| format!("file read error: {err}"))?;
    Ok(fiscal_contract::to_hex(&hasher.finalize()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backup_events_use_file_sha256_not_the_path() {
        let path = std::env::temp_dir().join(format!("cf-copia-{}.sqlite3", uuid::Uuid::new_v4()));
        fs::write(&path, b"copia").expect("write");
        let id = file_sha256(path.to_str().expect("utf8")).expect("sha");
        let _ = fs::remove_file(&path);
        assert_eq!(id, fiscal_contract::sha256_hex(b"copia"));
        assert!(!id.contains("cf-copia"));
    }

    #[test]
    fn restore_event_failure_is_returned_not_swallowed() {
        let conn = db::test_conn();
        let payload = serde_json::json!({ "chain_ok": true });
        record_restore_event(&conn, "ab12", "backup_restored", &payload).expect("recorded");
        conn.execute_batch(
            "CREATE TRIGGER test_block_audit BEFORE INSERT ON audit_events
             BEGIN SELECT RAISE(ABORT, 'audit blocked'); END;",
        )
        .expect("block audit");
        let err = record_restore_event(&conn, "ab12", "backup_restored", &payload).unwrap_err();
        assert!(err.contains("audit blocked"), "{err}");
    }
}
