//! Fechas de calendario `AAAA-MM-DD`: único sitio con su formato, lectura, «hoy» y versión `dd/mm/aaaa`.

use chrono::{Local, NaiveDate};

/// Formato de las fechas guardadas y recibidas de la UI.
pub const DATE_FORMAT: &str = "%Y-%m-%d";

/// Lee `AAAA-MM-DD` ignorando espacios alrededor; el error es `validation_error:<field>`.
pub fn parse_iso_date(value: &str, field: &str) -> Result<NaiveDate, String> {
    NaiveDate::parse_from_str(value.trim(), DATE_FORMAT)
        .map_err(|_| format!("validation_error:{field}"))
}

/// Hoy en hora local (vencimientos y caducidades se ven con el calendario del usuario).
pub fn today_iso() -> String {
    Local::now().date_naive().format(DATE_FORMAT).to_string()
}

/// ISO o RFC 3339 → `dd/mm/aaaa`; si no se entiende, tal cual.
pub fn spanish_date(value: &str) -> String {
    NaiveDate::parse_from_str(value.get(..10).unwrap_or(value), DATE_FORMAT)
        .map(|date| date.format("%d/%m/%Y").to_string())
        .unwrap_or_else(|_| value.to_string())
}
