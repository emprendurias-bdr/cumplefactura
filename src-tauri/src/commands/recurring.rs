//! IPC facturas recurrentes: plantillas, vista previa y generación de borradores vencidos.
//!
//! Solo crea borradores; nunca emite ni reserva número (la emisión sigue en `invoice_issue`).
//! `today` llega de la UI solo en pruebas; por defecto es la fecha civil del equipo (`Local`).

use crate::db::{
    self, AppState, RecurringGenerateResult, RecurringInvoice, RecurringInvoiceInput,
    RecurringPreviewItem,
};
use chrono::{DateTime, Local, NaiveDate, TimeZone};
use tauri::State;

/// Fecha civil del reloj del equipo, sin zona fija: Orden HAC/1177/2024 art. 7.e («de acuerdo al
/// territorio desde donde se expide») y Diseño de registro (`FechaHoraHusoGenRegistro`: el huso del
/// sistema). Genérica en la zona solo para probarla sin depender de la del equipo.
fn today_or<Tz: TimeZone>(value: Option<String>, now: DateTime<Tz>) -> Result<NaiveDate, String> {
    match value {
        Some(value) => db::parse_iso_date(&value, "today"),
        None => Ok(now.date_naive()),
    }
}

#[tauri::command]
pub fn recurring_list(
    state: State<'_, AppState>,
    company_id: Option<String>,
) -> Result<Vec<RecurringInvoice>, String> {
    let conn = state.lock()?;
    db::list_recurring(&conn, company_id.as_deref())
}

#[tauri::command]
pub fn recurring_save(
    state: State<'_, AppState>,
    input: RecurringInvoiceInput,
) -> Result<RecurringInvoice, String> {
    let mut conn = state.lock()?;
    db::save_recurring(&mut conn, input, today_or(None, Local::now())?)
}

#[tauri::command]
pub fn recurring_set_active(
    state: State<'_, AppState>,
    id: String,
    active: bool,
) -> Result<RecurringInvoice, String> {
    let mut conn = state.lock()?;
    db::set_recurring_active(&mut conn, &id, active, today_or(None, Local::now())?)
}

#[tauri::command]
pub fn recurring_delete(state: State<'_, AppState>, id: String) -> Result<(), String> {
    let mut conn = state.lock()?;
    db::delete_recurring(&mut conn, &id)
}

#[tauri::command]
pub fn recurring_generate_due(
    state: State<'_, AppState>,
    today: Option<String>,
) -> Result<RecurringGenerateResult, String> {
    let today = today_or(today, Local::now())?;
    let mut conn = state.lock()?;
    db::generate_due_recurring(&mut conn, today)
}

/// Con `input` calcula sin guardar (editor de plantilla nueva); si no, usa la plantilla `id`.
#[tauri::command]
pub fn recurring_preview(
    state: State<'_, AppState>,
    id: Option<String>,
    count: u32,
    input: Option<RecurringInvoiceInput>,
) -> Result<Vec<RecurringPreviewItem>, String> {
    let conn = state.lock()?;
    db::preview_recurring(&conn, id.as_deref(), input, count)
}

#[cfg(test)]
mod tests {
    use super::today_or;
    use chrono::{DateTime, NaiveDate};

    fn at(local: &str) -> NaiveDate {
        today_or(None, DateTime::parse_from_rfc3339(local).unwrap()).unwrap()
    }

    fn day(value: &str) -> NaiveDate {
        NaiveDate::parse_from_str(value, "%Y-%m-%d").unwrap()
    }

    #[test]
    fn hoy_es_la_fecha_del_reloj_local_sin_pasar_a_utc_ni_a_madrid() {
        // Canarias (invierno +00:00 y verano +01:00) y Península: 31/12 a las 23:30 sigue siendo 31/12.
        assert_eq!(at("2026-12-31T23:30:00+00:00"), day("2026-12-31"));
        assert_eq!(at("2026-12-31T23:30:00+01:00"), day("2026-12-31"));
        assert_eq!(at("2027-01-01T00:30:00+01:00"), day("2027-01-01"));
    }

    #[test]
    fn la_fecha_de_la_ui_manda_en_pruebas() {
        let now = DateTime::parse_from_rfc3339("2026-12-31T23:30:00+00:00").unwrap();
        assert_eq!(
            today_or(Some("2026-01-05".into()), now).unwrap(),
            day("2026-01-05")
        );
    }
}
