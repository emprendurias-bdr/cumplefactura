//! IPC de libros registro: exporta el de facturas expedidas a CSV (ver `services::libro_registro`).

use crate::commands::fiscal::ExportResult;
use crate::db::AppState;
use crate::domain::require;
use crate::services::{export, libro_registro};
use rusqlite::Connection;
use tauri::State;

/// Periodo `from`..`to` en `AAAA-MM-DD` (incluidos). No sobrescribe un fichero existente.
#[tauri::command]
pub fn libro_expedidas_export(
    state: State<'_, AppState>,
    company_id: String,
    from: String,
    to: String,
    target_path: String,
    include_void: Option<bool>,
) -> Result<ExportResult, String> {
    require("company_id", &company_id)?;
    require("target_path", &target_path)?;
    let conn = state.lock()?;
    export_libro_expedidas(
        &conn,
        &company_id,
        &from,
        &to,
        target_path,
        include_void.unwrap_or(false),
    )
}

fn export_libro_expedidas(
    conn: &Connection,
    company_id: &str,
    from: &str,
    to: &str,
    target_path: String,
    include_void: bool,
) -> Result<ExportResult, String> {
    let (csv, resumen) =
        libro_registro::libro_expedidas_csv(conn, company_id, from, to, include_void)?;
    crate::db::audited_file_export(
        conn,
        &target_path,
        // El SHA identifica el fichero en la auditoría sin guardar su ruta (ni en el payload).
        || {
            export::write_new_file(&target_path, &csv)
                .map(|()| fiscal_contract::sha256_hex(csv.as_bytes()))
        },
        |tx, sha256| {
            let payload = serde_json::json!({
                "company_id": company_id,
                "from": from,
                "to": to,
                "invoices": resumen.facturas,
            });
            crate::db::audit_change(tx, "export", &sha256, "libro_expedidas_exported", &payload)
        },
    )?;
    let anuladas = if include_void {
        format!(
            "{} anuladas a cero (columna estado). Borradores no se incluyen.",
            resumen.anuladas
        )
    } else {
        "Anuladas y borradores no se incluyen.".to_string()
    };
    Ok(ExportResult {
        target_path,
        status: "created".to_string(),
        notes: vec![format!(
            "{} facturas, {} filas (una por tipo impositivo y calificación). {anuladas}",
            resumen.facturas, resumen.filas
        )],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn libro_export_leaves_an_audit_event() {
        let conn = crate::db::test_conn();
        let target = std::env::temp_dir().join(format!("cf-libro-{}.csv", uuid::Uuid::new_v4()));
        let target_path = target.to_string_lossy().to_string();
        export_libro_expedidas(
            &conn,
            "c1",
            "2026-01-01",
            "2026-12-31",
            target_path.clone(),
            false,
        )
        .expect("export");
        let sha = fiscal_contract::sha256_hex(&std::fs::read(&target).expect("read"));
        let _ = std::fs::remove_file(&target);
        let entity_id: String = conn
            .query_row(
                "SELECT entity_id FROM audit_events WHERE action = 'libro_expedidas_exported'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(entity_id, sha);
        assert!(!entity_id.contains(&target_path));
    }
}
