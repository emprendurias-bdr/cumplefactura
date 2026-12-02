//! Persistencia SQLite: migraciones, `AppState` y acceso a entidades fiscales.
//!
//! Esquema versionado en `migrations/*.sql`. Numeración y huellas se escriben en
//! transacciones de emisión; los listados admiten filtros y `ListPagination`.
//!
//! | Módulo      | Tablas                                                         |
//! |-------------|----------------------------------------------------------------|
//! | `settings`  | `app_settings`                                                 |
//! | `companies` | `companies`, `invoice_series_configs`                          |
//! | `customers` | `customers`                                                    |
//! | `products`  | `products`                                                     |
//! | `invoices`  | `invoices`, `invoice_lines`, numeración                        |
//! | `fiscal`    | `fiscal_records`, `audit_events`, `fiscal_exports`, `verifactu_submissions` |
//! | `commercial_documents` | `commercial_documents`, `commercial_document_lines`, `commercial_sequences`, `commercial_series_configs` |
//! | `recurring` | `recurring_invoices`, `recurring_runs`                         |
//! | `payments`  | `invoice_payments`, `invoices.due_date` (cobros de factura o proforma) |
//! | `backup`    | restaurar una copia sobre la base activa (con copia previa y vuelta atrás) |
//!
//! Todo se reexporta aquí: el resto de la app usa `db::<función>` sin conocer el módulo.

use crate::domain::company::{
    format_invoice_number, Company, CompanyUpdateInput, InvoiceSeriesConfig,
    InvoiceSeriesConfigInput,
};
use crate::domain::customer::Customer;
pub use crate::domain::dates::{parse_iso_date, today_iso};
use crate::domain::invoice::{Invoice, InvoiceLine};
use crate::domain::product::Product;
use crate::domain::settings::{AppSettings, AppSettingsInput};
use crate::services::audit::AuditEvent;
use rusqlite::{params, Connection, OptionalExtension, Transaction, TransactionBehavior};
use serde::{Deserialize, Serialize};
use std::error::Error;
use std::fs;
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard};
use tauri::Manager;

mod backup;
mod commercial_documents;
mod companies;
mod customers;
mod fiscal;
mod invoices;
mod payments;
mod products;
mod recurring;
mod settings;

pub use backup::*;
pub use commercial_documents::*;
pub use companies::*;
pub use customers::*;
pub use fiscal::*;
pub use invoices::*;
pub use payments::*;
pub use products::*;
pub use recurring::*;
pub use settings::*;

/// Transacción de escritura `IMMEDIATE`: toma el bloqueo de escritura al empezar, así
/// leer el último hash de auditoría e insertar el evento no se cruza con otra instancia
/// de la app sobre la misma base. El cambio auditado y su evento van siempre en una.
pub fn write_tx(conn: &Connection) -> Result<Transaction<'_>, String> {
    // `new_unchecked`: los comandos solo tienen `&Connection`; si ya hay una abierta, SQLite rechaza el BEGIN.
    Transaction::new_unchecked(conn, TransactionBehavior::Immediate).map_err(db_error)
}

pub struct AppState {
    pub conn: Mutex<Connection>,
    /// S4: un solo envío a la AEAT a la vez (cola de remisión y reintentos).
    pub remision: Mutex<()>,
}

impl AppState {
    /// Conexión SQLite compartida por los comandos Tauri.
    pub fn lock(&self) -> Result<MutexGuard<'_, Connection>, String> {
        self.conn
            .lock()
            .map_err(|_| "database lock poisoned".to_string())
    }
}

pub struct Migration {
    pub version: i64,
    pub name: &'static str,
    pub sql: &'static str,
}

pub fn migrations() -> Vec<Migration> {
    vec![
        Migration {
            version: 1,
            name: "initial",
            sql: include_str!("migrations/001_initial.sql"),
        },
        Migration {
            version: 2,
            name: "fiscal_records",
            sql: include_str!("migrations/002_fiscal_records.sql"),
        },
        Migration {
            version: 3,
            name: "rectification_metadata",
            sql: include_str!("migrations/003_rectification_metadata.sql"),
        },
        Migration {
            version: 4,
            name: "next_mvp_indexes",
            sql: include_str!("migrations/004_next_mvp.sql"),
        },
        Migration {
            version: 5,
            name: "invoice_series_config",
            sql: include_str!("migrations/005_invoice_series_config.sql"),
        },
        Migration {
            version: 6,
            name: "invoice_line_discounts",
            sql: include_str!("migrations/006_invoice_line_discounts.sql"),
        },
        Migration {
            version: 7,
            name: "app_settings",
            sql: include_str!("migrations/007_app_settings.sql"),
        },
        Migration {
            version: 8,
            name: "products_catalog",
            sql: include_str!("migrations/008_products_catalog.sql"),
        },
        Migration {
            version: 9,
            name: "verifactu_submissions",
            sql: include_str!("migrations/009_verifactu_submissions.sql"),
        },
        Migration {
            version: 10,
            name: "commercial_documents",
            sql: include_str!("migrations/010_commercial_documents.sql"),
        },
        Migration {
            version: 11,
            name: "recurring_invoices",
            sql: include_str!("migrations/011_recurring_invoices.sql"),
        },
        Migration {
            version: 12,
            name: "r2_documentos_cobros_logo",
            sql: include_str!("migrations/012_r2_documentos_cobros_logo.sql"),
        },
        Migration {
            version: 13,
            name: "num_serie",
            sql: include_str!("migrations/013_num_serie.sql"),
        },
        Migration {
            version: 14,
            name: "cliente_id_otro",
            sql: include_str!("migrations/014_cliente_id_otro.sql"),
        },
        Migration {
            version: 15,
            name: "desglose_lineas",
            sql: include_str!("migrations/015_desglose_lineas.sql"),
        },
        Migration {
            version: 16,
            name: "instantanea_partes",
            sql: include_str!("migrations/016_instantanea_partes.sql"),
        },
        Migration {
            // Rama S nació con el número 14; renumerada al integrar con N (13-16 ya usados).
            version: 17,
            name: "estado_envio",
            sql: include_str!("migrations/017_estado_envio.sql"),
        },
    ]
}

/// Variable que sustituye la carpeta de datos de la app (base, logos, certificados). La usa la
/// prueba de escritorio para no escribir en la base real del usuario.
pub const DATA_DIR_ENV: &str = "CUMPLEFACTURA_DATA_DIR";

/// Carpeta de datos de la app: `CUMPLEFACTURA_DATA_DIR` si está definida y no vacía, si no la
/// que da Tauri (`%APPDATA%\<identifier de tauri.conf.json>` en Windows). Único sitio que la resuelve.
pub fn app_data_dir<R: tauri::Runtime, M: Manager<R>>(app: &M) -> Result<PathBuf, String> {
    match data_dir_override(std::env::var(DATA_DIR_ENV).ok()) {
        Some(dir) => Ok(dir),
        None => app
            .path()
            .app_data_dir()
            .map_err(|err| format!("cannot resolve app data dir: {err}")),
    }
}

pub(crate) fn data_dir_override(value: Option<String>) -> Option<PathBuf> {
    value
        .filter(|dir| !dir.trim().is_empty())
        .map(PathBuf::from)
}

pub fn init_app_state(app: &tauri::App) -> Result<AppState, Box<dyn Error>> {
    let app_data_dir = app_data_dir(app)?;
    fs::create_dir_all(&app_data_dir)?;
    let conn = open_database(&app_data_dir.join("cumplefactura.sqlite3"))?;
    Ok(AppState {
        conn: Mutex::new(conn),
        remision: Mutex::new(()),
    })
}

/// Abre (o crea) la base en `path` con claves foráneas y todas las migraciones.
pub fn open_database(path: &std::path::Path) -> Result<Connection, rusqlite::Error> {
    let conn = Connection::open(path)?;
    conn.pragma_update(None, "foreign_keys", "ON")?;
    apply_migrations(&conn)?;
    Ok(conn)
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ListPagination {
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

impl ListPagination {
    pub fn normalized(self) -> Result<Self, String> {
        let limit = self.limit.unwrap_or(50);
        let offset = self.offset.unwrap_or(0);
        if !(1..=500).contains(&limit) {
            return Err("pagination limit must be between 1 and 500".to_string());
        }
        if offset < 0 {
            return Err("pagination offset cannot be negative".to_string());
        }
        Ok(Self {
            limit: Some(limit),
            offset: Some(offset),
        })
    }

    fn limit(&self) -> i64 {
        self.limit.unwrap_or(50)
    }

    fn offset(&self) -> i64 {
        self.offset.unwrap_or(0)
    }
}

/// Página máxima de los listados.
const MAX_PAGE: i64 = 500;

/// Recorre todas las páginas de un listado. Las exportaciones lo usan para no
/// quedarse en las 50 filas de la página por defecto.
pub fn collect_all_pages<T>(
    mut page: impl FnMut(ListPagination) -> Result<Vec<T>, String>,
) -> Result<Vec<T>, String> {
    let mut all = Vec::new();
    loop {
        let rows = page(ListPagination {
            limit: Some(MAX_PAGE),
            offset: Some(all.len() as i64),
        })?;
        let last = (rows.len() as i64) < MAX_PAGE;
        all.extend(rows);
        if last {
            return Ok(all);
        }
    }
}

pub fn backup_database(conn: &Connection, target_path: &str) -> Result<(), String> {
    crate::services::export::new_target(target_path)?;
    conn.execute("VACUUM INTO ?1", params![target_path])
        .map(|_| ())
        .map_err(db_error)
}

pub(crate) fn apply_migrations(conn: &Connection) -> Result<(), rusqlite::Error> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS schema_migrations (
            version INTEGER PRIMARY KEY,
            name TEXT NOT NULL,
            applied_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
        );",
    )?;
    // Bases creadas con builds de la rama S antes de integrarla: `estado_envio` quedó registrada
    // como 14, el número que en cf/rc es `cliente_id_otro`. Se mueve a 17 (su número actual) para
    // que el bucle aplique la 14 real; sin esto la 14 de N no se aplicaría nunca.
    conn.execute(
        "UPDATE schema_migrations SET version = 17
         WHERE version = 14 AND name = 'estado_envio'
           AND NOT EXISTS (SELECT 1 FROM schema_migrations WHERE version = 17)",
        [],
    )?;

    for migration in migrations() {
        let applied = conn
            .query_row(
                "SELECT 1 FROM schema_migrations WHERE version = ?1",
                params![migration.version],
                |_| Ok(()),
            )
            .optional()?;
        if applied.is_none() {
            // Sin transacción alrededor: la 013 trae su propio BEGIN/COMMIT y SQLite no anida.
            conn.execute_batch(migration.sql)?;
            conn.execute(
                "INSERT INTO schema_migrations (version, name) VALUES (?1, ?2)",
                params![migration.version, migration.name],
            )?;
        }
    }

    Ok(())
}

/// SQLite en memoria con claves foráneas y todas las migraciones. Solo tests.
#[cfg(test)]
pub fn test_conn() -> Connection {
    let conn = Connection::open_in_memory().expect("memory db");
    conn.pragma_update(None, "foreign_keys", "ON")
        .expect("foreign keys");
    apply_migrations(&conn).expect("migrations");
    conn
}

pub(crate) fn db_error(err: rusqlite::Error) -> String {
    // Código estable: `errorText` lo enseña como error genérico con detalle.
    format!("database_error:{err}")
}

/// Todas las filas de `sql` mapeadas con `f`; cualquier fallo sale como `db_error`.
pub(crate) fn query_all<T, P: rusqlite::Params>(
    conn: &Connection,
    sql: &str,
    params: P,
    f: impl FnMut(&rusqlite::Row<'_>) -> rusqlite::Result<T>,
) -> Result<Vec<T>, String> {
    let mut stmt = conn.prepare(sql).map_err(db_error)?;
    let rows = stmt.query_map(params, f).map_err(db_error)?;
    rows.collect::<Result<Vec<_>, _>>().map_err(db_error)
}

/// La primera fila de `sql` o `None` si no hay ninguna; cualquier fallo sale como `db_error`.
pub(crate) fn query_opt<T, P: rusqlite::Params>(
    conn: &Connection,
    sql: &str,
    params: P,
    f: impl FnOnce(&rusqlite::Row<'_>) -> rusqlite::Result<T>,
) -> Result<Option<T>, String> {
    conn.query_row(sql, params, f).optional().map_err(db_error)
}

/// Abre `write_tx`, ejecuta `f` (el cambio y sus eventos de auditoría) y confirma.
pub fn audited<T>(
    conn: &Connection,
    f: impl FnOnce(&Transaction<'_>) -> Result<T, String>,
) -> Result<T, String> {
    let tx = write_tx(conn)?;
    let value = f(&tx)?;
    tx.commit().map_err(db_error)?;
    Ok(value)
}

fn clean_optional(value: Option<String>) -> Option<String> {
    value
        .map(|item| item.trim().to_string())
        .filter(|item| !item.is_empty())
}
#[cfg(test)]
pub(crate) mod tests;
