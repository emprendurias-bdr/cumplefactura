//! Carpetas de la app (datos y exportación) vía APIs Tauri, sin rutas de usuario fijas.
//!
//! La UI deriva de `export_dir` los nombres de cada exportación (`lib/format.ts`,
//! `exportPaths`), así que aquí solo se resuelven las carpetas.

use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager};

#[derive(Debug, Clone, Serialize)]
pub struct AppDefaults {
    pub app_data_dir: String,
    pub export_dir: String,
    pub generated_at: String,
    pub notes: Vec<String>,
}

/// Resuelve y crea la carpeta de exportación por defecto.
#[tauri::command]
pub fn app_defaults_get(app: AppHandle) -> Result<AppDefaults, String> {
    let app_data_dir = crate::db::app_data_dir(&app)?;
    let export_dir = resolve_export_dir(&app, &app_data_dir);
    fs::create_dir_all(&export_dir).map_err(|err| format!("cannot create export dir: {err}"))?;
    Ok(AppDefaults {
        app_data_dir: app_data_dir.to_string_lossy().to_string(),
        export_dir: export_dir.to_string_lossy().to_string(),
        generated_at: chrono::Utc::now().to_rfc3339(),
        notes: vec![
            "Export dir resolved from the local documents or app data directory.".to_string(),
            "No user-specific absolute path is hardcoded in the UI.".to_string(),
        ],
    })
}

/// `Documentos/CumpleFactura`, o `<datos de la app>/exports` si no hay carpeta de documentos o si
/// la carpeta de datos está redirigida (prueba de escritorio: no debe escribir en Documentos).
fn resolve_export_dir(app: &AppHandle, app_data_dir: &Path) -> PathBuf {
    if crate::db::data_dir_override(std::env::var(crate::db::DATA_DIR_ENV).ok()).is_some() {
        return app_data_dir.join("exports");
    }
    app.path()
        .document_dir()
        .map(|dir| dir.join("CumpleFactura"))
        .unwrap_or_else(|_| app_data_dir.join("exports"))
}
