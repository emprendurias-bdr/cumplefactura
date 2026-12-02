//! Crate library CumpleFactura: arranque Tauri + registro de comandos IPC.
//!
//! Capas: `commands` (IPC) → `domain` / `db` / `services` (fiscal local + sidecar).

use tauri::Manager;

mod commands;
#[cfg(test)]
mod core_e2e;
mod db;
mod domain;
#[cfg(test)]
mod golden;
mod services;

/// Inicializa SQLite, plugin dialog, el gestor del sidecar y el `invoke_handler`.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let state = db::init_app_state(app)?;
            app.manage(state);
            app.manage(services::sidecar_process::SidecarManager::default());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::app::app_defaults_get,
            commands::settings::app_settings_get,
            commands::settings::app_settings_update,
            commands::company::company_create,
            commands::company::company_update,
            commands::company::company_list,
            commands::company::company_series_configure,
            commands::company::company_series_list,
            commands::customers::customer_upsert,
            commands::customers::customer_list,
            commands::products::product_upsert,
            commands::products::product_list,
            commands::invoices::invoice_draft_create,
            commands::invoices::invoice_issue,
            commands::invoices::invoice_next_number_preview,
            commands::invoices::invoice_list,
            commands::invoices::invoice_export_pdf,
            commands::invoices::invoice_draft_update,
            commands::invoices::invoice_get,
            commands::payments::payment_register,
            commands::payments::payment_list,
            commands::payments::payment_delete,
            commands::payments::invoice_due_date_set,
            commands::commercial_documents::commercial_series_list,
            commands::commercial_documents::commercial_series_configure,
            commands::company::company_logo_set,
            commands::company::company_logo_clear,
            commands::commercial_documents::commercial_document_list,
            commands::commercial_documents::commercial_document_get,
            commands::commercial_documents::commercial_document_save_draft,
            commands::commercial_documents::commercial_document_delete_draft,
            commands::commercial_documents::commercial_document_send,
            commands::commercial_documents::commercial_document_set_status,
            commands::commercial_documents::commercial_document_derive,
            commands::commercial_documents::commercial_document_to_invoice_draft,
            commands::commercial_documents::commercial_document_pdf,
            commands::fiscal::rectification_advice,
            commands::fiscal::backup_export,
            commands::fiscal::backup_restore,
            commands::fiscal::invoice_export_json,
            commands::fiscal::invoice_export_csv,
            commands::libros::libro_expedidas_export,
            commands::fiscal::fiscal_audit_export,
            commands::fiscal::verifactu_xml_draft_export,
            commands::fiscal::verifactu_xml_anulacion_draft_export,
            commands::fiscal::audit_list,
            commands::fiscal::fiscal_record_list,
            commands::fiscal::fiscal_chain_verify,
            commands::fiscal::verifactu_submit_preflight,
            commands::fiscal::remision_run,
            commands::fiscal::remision_status,
            commands::recurring::recurring_list,
            commands::recurring::recurring_save,
            commands::recurring::recurring_set_active,
            commands::recurring::recurring_delete,
            commands::recurring::recurring_generate_due,
            commands::recurring::recurring_preview,
            commands::fiscal::verifactu_submission_list,
            commands::fiscal::verifactu_pending_anulacion,
            commands::fiscal::invoice_anulacion_rejection,
            commands::fiscal::invoice_void_desist,
        ])
        .build(tauri::generate_context!())
        .expect("error while building CumpleFactura")
        .run(|app, event| {
            if let tauri::RunEvent::Exit = event {
                app.state::<services::sidecar_process::SidecarManager>()
                    .shutdown();
            }
        });
}
