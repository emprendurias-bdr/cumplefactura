//! Empresas emisoras, configuración de series de facturación y logo (D1).
//!
//! El logo se copia a `<app data>/logos/<company_id>.<ext>` tras validarlo (`services::logo`);
//! nunca se guarda la ruta original del usuario.

use super::*;

pub fn insert_company(conn: &Connection, company: &Company) -> Result<(), String> {
    conn.execute(
        "INSERT INTO companies (id, legal_name, tax_id, address, postal_code, municipality, province, country_code, default_series, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        params![
            company.id,
            company.legal_name,
            company.tax_id,
            company.address,
            company.postal_code,
            company.municipality,
            company.province,
            company.country_code,
            company.default_series,
            company.created_at,
        ],
    )
    .map(|_| ())
    .map_err(db_error)
}

pub fn update_company(conn: &Connection, input: &CompanyUpdateInput) -> Result<Company, String> {
    input.validate()?;
    let default_series = input.normalized_default_series();
    let created_at: String = conn
        .query_row(
            "SELECT created_at FROM companies WHERE id = ?1",
            params![input.id],
            |row| row.get(0),
        )
        .optional()
        .map_err(db_error)?
        .ok_or_else(|| format!("company not found: {}", input.id))?;

    conn.execute(
        "UPDATE companies
         SET legal_name = ?2, tax_id = ?3, address = ?4, postal_code = ?5,
             municipality = ?6, province = ?7, country_code = ?8, default_series = ?9
         WHERE id = ?1",
        params![
            input.id,
            input.legal_name,
            input.tax_id,
            input.address,
            input.postal_code,
            input.municipality,
            input.province,
            input.country_code,
            default_series,
        ],
    )
    .map_err(db_error)?;

    Ok(Company {
        id: input.id.clone(),
        legal_name: input.legal_name.clone(),
        tax_id: input.tax_id.clone(),
        address: input.address.clone(),
        postal_code: input.postal_code.clone(),
        municipality: input.municipality.clone(),
        province: input.province.clone(),
        country_code: input.country_code.clone(),
        default_series,
        created_at,
    })
}

pub fn upsert_invoice_series_config(
    conn: &mut Connection,
    input: InvoiceSeriesConfigInput,
) -> Result<InvoiceSeriesConfig, String> {
    input.validate()?;
    require_company(conn, &input.company_id)?;

    let series_code = input.normalized_series_code();
    let separator = input.normalized_separator();
    let label = input.normalized_label();
    let resolved_series = input.resolved_series();
    let max_existing =
        max_invoice_number(conn, &input.company_id, input.fiscal_year, &resolved_series)?;
    if input.next_number <= max_existing {
        return Err(format!(
            "next_number must be greater than existing max invoice number {max_existing}"
        ));
    }
    // RD 1619/2012, art. 6.1.a: numeración correlativa dentro de cada serie; con facturas
    // emitidas el formato del número queda fijo (decisión 11.2). Se compara con el formato
    // guardado (sin configuración, el de por defecto: decisión 11.3), no con el de la
    // petición, para que cambiar `include_year` no salte el bloqueo.
    let (stored_include_year, stored_separator, stored_padding): (bool, String, i32) = conn
        .query_row(
            "SELECT include_year, separator, padding FROM invoice_series_configs
             WHERE company_id = ?1 AND fiscal_year = ?2 AND series_code = ?3 AND active = 1",
            params![input.company_id, input.fiscal_year, series_code],
            |row| Ok((row.get::<_, i64>(0)? == 1, row.get(1)?, row.get(2)?)),
        )
        .optional()
        .map_err(db_error)?
        .unwrap_or_else(|| {
            (
                false,
                crate::domain::company::DEFAULT_NUMBER_SEPARATOR.to_string(),
                crate::domain::company::DEFAULT_NUMBER_PADDING,
            )
        });
    let stored_series = crate::domain::company::resolve_series(
        &series_code,
        input.fiscal_year,
        stored_include_year,
    );
    if (stored_include_year != input.include_year
        || stored_separator != separator
        || stored_padding != input.padding)
        && max_invoice_number(conn, &input.company_id, input.fiscal_year, &stored_series)? > 0
    {
        return Err(format!(
            "La serie {stored_series} ya tiene facturas emitidas; para cambiar el formato crea una serie nueva"
        ));
    }
    // La serie de destino también puede tener facturas con su propio formato.
    if max_existing > 0 {
        let (current_separator, current_padding) =
            invoice_number_format(conn, &input.company_id, input.fiscal_year, &resolved_series)?;
        if current_separator != separator || current_padding != input.padding {
            return Err(format!(
                "La serie {resolved_series} ya tiene facturas emitidas; para cambiar el formato crea una serie nueva"
            ));
        }
    }

    let existing_id: Option<String> = conn
        .query_row(
            "SELECT id FROM invoice_series_configs
             WHERE company_id = ?1 AND fiscal_year = ?2 AND series_code = ?3",
            params![input.company_id, input.fiscal_year, series_code],
            |row| row.get(0),
        )
        .optional()
        .map_err(db_error)?;
    let id = existing_id.unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
    let created_at = chrono::Utc::now().to_rfc3339();
    let tx = write_tx(conn)?;

    if input.is_default {
        tx.execute(
            "UPDATE invoice_series_configs SET is_default = 0
             WHERE company_id = ?1 AND fiscal_year = ?2",
            params![input.company_id, input.fiscal_year],
        )
        .map_err(db_error)?;
        tx.execute(
            "UPDATE companies SET default_series = ?2 WHERE id = ?1",
            params![input.company_id, resolved_series],
        )
        .map_err(db_error)?;
    }

    tx.execute(
        "INSERT INTO invoice_series_configs
         (id, company_id, label, series_code, fiscal_year, include_year, separator, padding, is_default, active, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, 1, ?10)
         ON CONFLICT(company_id, fiscal_year, series_code) DO UPDATE SET
           label = excluded.label,
           include_year = excluded.include_year,
           separator = excluded.separator,
           padding = excluded.padding,
           is_default = excluded.is_default,
           active = 1",
        params![
            id,
            input.company_id,
            label,
            series_code,
            input.fiscal_year,
            if input.include_year { 1 } else { 0 },
            separator,
            input.padding,
            if input.is_default { 1 } else { 0 },
            created_at,
        ],
    )
    .map_err(db_error)?;

    tx.execute(
        "INSERT INTO invoice_sequences (company_id, fiscal_year, series, next_number)
         VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT(company_id, fiscal_year, series) DO UPDATE SET next_number = excluded.next_number",
        params![
            input.company_id,
            input.fiscal_year,
            resolved_series,
            input.next_number,
        ],
    )
    .map_err(db_error)?;
    let saved = list_invoice_series_configs(&tx, &input.company_id, input.fiscal_year)?
        .into_iter()
        .find(|config| config.series_code == series_code)
        .ok_or_else(|| "invoice series config not found after save".to_string())?;
    audit_change(&tx, "invoice_series", &saved.id, "series_saved", &saved)?;
    tx.commit().map_err(db_error)?;
    Ok(saved)
}

pub fn list_invoice_series_configs(
    conn: &Connection,
    company_id: &str,
    fiscal_year: i32,
) -> Result<Vec<InvoiceSeriesConfig>, String> {
    require_company(conn, company_id)?;
    let mut stmt = conn
        .prepare(
            "SELECT cfg.id, cfg.company_id, cfg.label, cfg.series_code, cfg.fiscal_year,
                    cfg.include_year, cfg.separator, cfg.padding,
                    COALESCE(seq.next_number, 1) AS next_number,
                    cfg.is_default, cfg.active, cfg.created_at
             FROM invoice_series_configs cfg
             LEFT JOIN invoice_sequences seq
               ON seq.company_id = cfg.company_id
              AND seq.fiscal_year = cfg.fiscal_year
              AND seq.series = CASE
                WHEN cfg.include_year = 1 THEN cfg.series_code || cfg.fiscal_year
                ELSE cfg.series_code
              END
             WHERE cfg.company_id = ?1 AND cfg.fiscal_year = ?2 AND cfg.active = 1
             ORDER BY cfg.is_default DESC, cfg.series_code ASC",
        )
        .map_err(db_error)?;
    let rows = stmt
        .query_map(params![company_id, fiscal_year], |row| {
            let series_code: String = row.get(3)?;
            let fiscal_year: i32 = row.get(4)?;
            let include_year = row.get::<_, i64>(5)? == 1;
            let separator: String = row.get(6)?;
            let padding: i32 = row.get(7)?;
            let next_number: i64 = row.get(8)?;
            let resolved_series =
                crate::domain::company::resolve_series(&series_code, fiscal_year, include_year);
            Ok(InvoiceSeriesConfig {
                id: row.get(0)?,
                company_id: row.get(1)?,
                label: row.get(2)?,
                series_code,
                fiscal_year,
                include_year,
                separator: separator.clone(),
                padding,
                next_number,
                is_default: row.get::<_, i64>(9)? == 1,
                active: row.get::<_, i64>(10)? == 1,
                preview: format_invoice_number(&resolved_series, &separator, padding, next_number),
                resolved_series,
                created_at: row.get(11)?,
            })
        })
        .map_err(db_error)?;
    rows.collect::<Result<Vec<_>, _>>().map_err(db_error)
}

/// Separador y relleno de la serie ya resuelta (`A2026`); sin configuración, el formato por defecto.
pub fn invoice_number_format(
    conn: &Connection,
    company_id: &str,
    fiscal_year: i32,
    resolved_series: &str,
) -> Result<(String, i32), String> {
    conn.query_row(
        "SELECT separator, padding FROM invoice_series_configs
         WHERE company_id = ?1 AND fiscal_year = ?2 AND active = 1
           AND CASE WHEN include_year = 1 THEN series_code || fiscal_year ELSE series_code END = ?3",
        params![company_id, fiscal_year, resolved_series],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )
    .optional()
    .map_err(db_error)
    .map(|found| {
        found.unwrap_or_else(|| {
            (
                crate::domain::company::DEFAULT_NUMBER_SEPARATOR.to_string(),
                crate::domain::company::DEFAULT_NUMBER_PADDING,
            )
        })
    })
}

pub fn company_tax_id(conn: &Connection, company_id: &str) -> Result<String, String> {
    conn.query_row(
        "SELECT tax_id FROM companies WHERE id = ?1",
        params![company_id],
        |row| row.get(0),
    )
    .optional()
    .map_err(db_error)?
    .ok_or_else(|| format!("company not found: {company_id}"))
}

pub(super) fn require_company(conn: &Connection, company_id: &str) -> Result<(), String> {
    conn.query_row(
        "SELECT 1 FROM companies WHERE id = ?1",
        params![company_id],
        |_| Ok(()),
    )
    .optional()
    .map_err(db_error)?
    .ok_or_else(|| format!("company not found: {company_id}"))
}

#[derive(Debug, Clone, Serialize)]
pub struct CompanySummary {
    pub id: String,
    pub legal_name: String,
    pub tax_id: String,
    pub address: String,
    pub postal_code: String,
    pub municipality: String,
    pub province: String,
    pub country_code: String,
    pub default_series: String,
    pub created_at: String,
    pub logo_path: Option<String>,
}

pub fn list_companies(conn: &Connection) -> Result<Vec<CompanySummary>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT id, legal_name, tax_id, address, postal_code, municipality, province, country_code, default_series, created_at, logo_path
             FROM companies ORDER BY created_at DESC",
        )
        .map_err(db_error)?;
    let rows = stmt
        .query_map([], |row| {
            Ok(CompanySummary {
                id: row.get(0)?,
                legal_name: row.get(1)?,
                tax_id: row.get(2)?,
                address: row.get(3)?,
                postal_code: row.get(4)?,
                municipality: row.get(5)?,
                province: row.get(6)?,
                country_code: row.get(7)?,
                default_series: row.get(8)?,
                created_at: row.get(9)?,
                logo_path: row.get(10)?,
            })
        })
        .map_err(db_error)?;
    rows.collect::<Result<Vec<_>, _>>().map_err(db_error)
}

/// Valida el logo, lo copia en `logos_dir/<company_id>.<ext>` y guarda esa ruta.
pub fn set_company_logo(
    conn: &mut Connection,
    company_id: &str,
    source_path: &std::path::Path,
    logos_dir: &std::path::Path,
) -> Result<String, String> {
    require_company(conn, company_id)?;
    let size = fs::metadata(source_path)
        .map_err(|err| format!("logo_read_error:{err}"))?
        .len();
    if size > crate::services::logo::MAX_LOGO_BYTES as u64 {
        return Err("logo_too_large:1MB".to_string());
    }
    let bytes = fs::read(source_path).map_err(|err| format!("logo_read_error:{err}"))?;
    let logo = crate::services::logo::parse_logo(&bytes)?;
    fs::create_dir_all(logos_dir).map_err(|err| format!("logo_write_error:{err}"))?;
    let target = logos_dir.join(format!("{company_id}.{}", logo.extension));
    fs::write(&target, &bytes).map_err(|err| format!("logo_write_error:{err}"))?;
    let target = target.to_string_lossy().into_owned();
    let tx = write_tx(conn)?;
    let previous: Option<String> = tx
        .query_row(
            "SELECT logo_path FROM companies WHERE id = ?1",
            params![company_id],
            |row| row.get(0),
        )
        .map_err(db_error)?;
    tx.execute(
        "UPDATE companies SET logo_path = ?2 WHERE id = ?1",
        params![company_id, target],
    )
    .map_err(db_error)?;
    operational_audit(&tx, "company", company_id, "company_logo_set", &target)?;
    tx.commit().map_err(db_error)?;
    // Logo anterior con otra extensión: ya no lo usa nadie.
    if let Some(previous) = previous.filter(|path| *path != target) {
        let _ = fs::remove_file(previous);
    }
    Ok(target)
}

/// Quita el logo y borra su copia.
pub fn clear_company_logo(conn: &mut Connection, company_id: &str) -> Result<(), String> {
    require_company(conn, company_id)?;
    let tx = write_tx(conn)?;
    let previous: Option<String> = tx
        .query_row(
            "SELECT logo_path FROM companies WHERE id = ?1",
            params![company_id],
            |row| row.get(0),
        )
        .map_err(db_error)?;
    tx.execute(
        "UPDATE companies SET logo_path = NULL WHERE id = ?1",
        params![company_id],
    )
    .map_err(db_error)?;
    operational_audit(
        &tx,
        "company",
        company_id,
        "company_logo_cleared",
        company_id,
    )?;
    tx.commit().map_err(db_error)?;
    if let Some(previous) = previous {
        let _ = fs::remove_file(previous);
    }
    Ok(())
}
