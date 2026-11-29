//! Tests de persistencia SQLite (migraciones reales en memoria).

use super::*;
use crate::domain::company::{Company, CompanyInput, CompanyUpdateInput, InvoiceSeriesConfigInput};
use crate::domain::customer::{Customer, CustomerInput, CustomerKind};
use crate::domain::invoice::{
    Invoice, InvoiceDraftInput, InvoiceIssueInput, InvoiceKind, InvoiceLineInput, InvoiceStatus,
    RectificationMethod, RectificationReasonCode,
};
use crate::domain::settings::AppSettingsInput;
use crate::domain::tax::TerritoryFlag;

fn memory_conn() -> Connection {
    super::test_conn()
}

fn company() -> Company {
    Company::from_input(CompanyInput {
        legal_name: "Demo SL".to_string(),
        tax_id: "B00000000".to_string(),
        address: "Calle Demo 1".to_string(),
        postal_code: "28001".to_string(),
        municipality: "Madrid".to_string(),
        province: "Madrid".to_string(),
        country_code: "ES".to_string(),
        default_series: Some("A".to_string()),
    })
}

fn customer() -> Customer {
    Customer::from_input(CustomerInput {
        id: None,
        display_name: "Cliente Demo".to_string(),
        tax_id: "00000000T".to_string(),
        kind: CustomerKind::Business,
        address: "Calle Cliente 1".to_string(),
        postal_code: "28002".to_string(),
        municipality: "Madrid".to_string(),
        province: "Madrid".to_string(),
        country_code: "ES".to_string(),
        id_type: None,
    })
}

fn invoice(company_id: String, customer_id: String) -> Invoice {
    Invoice::draft(InvoiceDraftInput {
        company_id,
        customer_id,
        fiscal_year: 2026,
        series: "A".to_string(),
        number: None,
        kind: InvoiceKind::Complete,
        territory_flags: vec![TerritoryFlag::CommonTerritory, TerritoryFlag::VeriFactu],
        lines: vec![InvoiceLineInput {
            description: "Servicio".to_string(),
            quantity: 1,
            unit_price_cents: 10_000,
            discount_rate_basis_points: None,
            tax_rate_basis_points: 2_100,
            withholding_rate_basis_points: None,
            price_pending: None,
            vat_treatment: Default::default(),
            surcharge_rate_basis_points: None,
        }],
        rectifies_invoice_id: None,
        rectification_reason_code: None,
        rectification_method: None,
        notes: String::new(),
    })
    .expect("draft")
}

#[test]
fn persists_company_customer_and_invoice_draft() {
    let mut conn = memory_conn();
    let company = company();
    let customer = customer();
    insert_company(&conn, &company).expect("company insert");
    upsert_customer(&conn, &customer).expect("customer upsert");
    let invoice = invoice(company.id.clone(), customer.id.clone());
    insert_invoice_draft(&mut conn, &invoice).expect("invoice draft insert");

    let count: i64 = conn
        .query_row("SELECT COUNT(*) FROM invoices", [], |row| row.get(0))
        .expect("invoice count");
    assert_eq!(count, 1);
}

#[test]
fn audit_events_are_append_only() {
    let conn = memory_conn();
    conn.execute(
        "INSERT INTO audit_events (id, entity_type, entity_id, action, actor, occurred_at, payload_hash, previous_hash, hash)
         VALUES ('a1', 'invoice', 'i1', 'invoice_issued', 'tester', '2026-05-28T00:00:00Z', 'payload', NULL, 'hash')",
        [],
    )
    .expect("audit insert");

    let update = conn.execute(
        "UPDATE audit_events SET actor = 'other' WHERE id = 'a1'",
        [],
    );
    let delete = conn.execute("DELETE FROM audit_events WHERE id = 'a1'", []);

    assert!(update.is_err());
    assert!(delete.is_err());
}
#[test]
fn lists_persisted_records() {
    let mut conn = memory_conn();
    let company = company();
    let customer = customer();
    insert_company(&conn, &company).expect("company insert");
    upsert_customer(&conn, &customer).expect("customer upsert");
    let invoice = invoice(company.id.clone(), customer.id.clone());
    insert_invoice_draft(&mut conn, &invoice).expect("invoice draft insert");

    assert_eq!(list_companies(&conn).expect("companies").len(), 1);
    assert_eq!(list_customers(&conn).expect("customers").len(), 1);
    assert_eq!(list_invoices(&conn).expect("invoices").len(), 1);
}

#[test]
fn filters_invoices_by_series_kind_status_and_search() {
    let mut conn = memory_conn();
    let company = company();
    let customer = customer();
    let other_customer = Customer::from_input(CustomerInput {
        id: None,
        display_name: "Alquileres Norte".to_string(),
        tax_id: "11111111H".to_string(),
        kind: CustomerKind::Business,
        address: "Calle Norte 2".to_string(),
        postal_code: "28003".to_string(),
        municipality: "Madrid".to_string(),
        province: "Madrid".to_string(),
        country_code: "ES".to_string(),
        id_type: None,
    });
    insert_company(&conn, &company).expect("company insert");
    upsert_customer(&conn, &customer).expect("customer upsert");
    upsert_customer(&conn, &other_customer).expect("other customer upsert");

    let complete = invoice(company.id.clone(), customer.id.clone());
    let simplified = Invoice::draft(InvoiceDraftInput {
        company_id: company.id.clone(),
        customer_id: other_customer.id.clone(),
        fiscal_year: 2026,
        series: "AL".to_string(),
        number: None,
        kind: InvoiceKind::Simplified,
        territory_flags: vec![TerritoryFlag::CommonTerritory, TerritoryFlag::VeriFactu],
        lines: vec![InvoiceLineInput {
            description: "Alquiler mensual".to_string(),
            quantity: 1,
            unit_price_cents: 20_000,
            discount_rate_basis_points: None,
            tax_rate_basis_points: 2_100,
            withholding_rate_basis_points: None,
            price_pending: None,
            vat_treatment: Default::default(),
            surcharge_rate_basis_points: None,
        }],
        rectifies_invoice_id: None,
        rectification_reason_code: None,
        rectification_method: None,
        notes: String::new(),
    })
    .expect("simplified draft");
    insert_invoice_draft(&mut conn, &complete).expect("complete insert");
    insert_invoice_draft(&mut conn, &simplified).expect("simplified insert");

    let by_series = list_invoices_filtered(
        &conn,
        InvoiceListFilters {
            series: Some("AL".to_string()),
            ..InvoiceListFilters::default()
        },
    )
    .expect("series filter");
    assert_eq!(by_series.len(), 1);
    assert_eq!(by_series[0].customer_id, other_customer.id.clone());

    let by_kind = list_invoices_filtered(
        &conn,
        InvoiceListFilters {
            kind: Some("Simplified".to_string()),
            ..InvoiceListFilters::default()
        },
    )
    .expect("kind filter");
    assert_eq!(by_kind.len(), 1);
    assert_eq!(by_kind[0].series, "AL");

    let by_status = list_invoices_filtered(
        &conn,
        InvoiceListFilters {
            status: Some("Draft".to_string()),
            ..InvoiceListFilters::default()
        },
    )
    .expect("status filter");
    assert_eq!(by_status.len(), 2);

    let by_search = list_invoices_filtered(
        &conn,
        InvoiceListFilters {
            search: Some("alquileres".to_string()),
            ..InvoiceListFilters::default()
        },
    )
    .expect("search filter");
    assert_eq!(by_search.len(), 1);
    assert_eq!(by_search[0].customer_id, other_customer.id);
}

#[test]
fn paginates_invoice_audit_and_fiscal_lists() {
    let mut conn = memory_conn();
    let company = company();
    let customer = customer();
    insert_company(&conn, &company).expect("company insert");
    upsert_customer(&conn, &customer).expect("customer upsert");

    for index in 0..3 {
        let mut item = invoice(company.id.clone(), customer.id.clone());
        item.id = format!("invoice-{index}");
        item.series = format!("S{index}");
        insert_invoice_draft(&mut conn, &item).expect("invoice insert");
        conn.execute(
            "INSERT INTO audit_events (id, entity_type, entity_id, action, actor, occurred_at, payload_hash, previous_hash, hash)
             VALUES (?1, 'invoice', ?2, 'test', 'tester', ?3, ?4, NULL, ?5)",
            params![
                format!("audit-{index}"),
                item.id,
                format!("2026-06-04T00:00:0{index}Z"),
                format!("payload-{index}"),
                format!("hash-{index}"),
            ],
        )
        .expect("audit insert");
        conn.execute(
            "INSERT INTO fiscal_records (id, company_id, invoice_id, record_type, generated_at, fiscal_hash, previous_fiscal_hash, xml_path, status, created_at)
             VALUES (?1, ?2, ?3, 'Alta', ?4, ?5, NULL, NULL, 'created', ?4)",
            params![
                format!("fiscal-{index}"),
                company.id.clone(),
                format!("invoice-{index}"),
                format!("2026-06-04T00:00:0{index}Z"),
                format!("fiscal-hash-{index}"),
            ],
        )
        .expect("fiscal insert");
    }

    let page = ListPagination {
        limit: Some(2),
        offset: Some(1),
    };
    assert_eq!(
        list_invoices_filtered_paginated(&conn, InvoiceListFilters::default(), page.clone())
            .expect("invoice page")
            .len(),
        2
    );
    assert_eq!(
        list_audit_events_paginated(&conn, page.clone())
            .expect("audit page")
            .len(),
        2
    );
    assert_eq!(
        list_fiscal_records_paginated(&conn, page)
            .expect("fiscal page")
            .len(),
        2
    );
}

#[test]
fn updates_company_without_recreating_it() {
    let conn = memory_conn();
    let company = company();
    insert_company(&conn, &company).expect("company insert");

    let updated = update_company(
        &conn,
        &CompanyUpdateInput {
            id: company.id.clone(),
            legal_name: "Demo Actualizada SL".to_string(),
            tax_id: "B11111119".to_string(),
            address: "Calle Nueva 9".to_string(),
            postal_code: "50001".to_string(),
            municipality: "Zaragoza".to_string(),
            province: "Zaragoza".to_string(),
            country_code: "ES".to_string(),
            default_series: Some("VENDI2026".to_string()),
        },
    )
    .expect("company update");

    let rows = list_companies(&conn).expect("companies");
    assert_eq!(rows.len(), 1);
    assert_eq!(updated.id, company.id);
    assert_eq!(rows[0].legal_name, "Demo Actualizada SL");
    assert_eq!(rows[0].municipality, "Zaragoza");
    assert_eq!(rows[0].default_series, "VENDI2026");
}

#[test]
fn persists_app_settings_for_onboarding() {
    let conn = memory_conn();

    let defaults = get_app_settings(&conn).expect("default settings");
    assert!(!defaults.onboarding_completed);
    assert_eq!(defaults.verifactu_endpoint_name, "SistemaVerifactuPruebas");
    assert_eq!(
        defaults.default_territory_flags,
        vec!["CommonTerritory", "VeriFactu"]
    );

    let saved = update_app_settings(
        &conn,
        AppSettingsInput {
            export_dir: Some("C:\\CumpleFactura\\Exports".to_string()),
            default_territory_flags: vec!["CommonTerritory".to_string(), "VeriFactu".to_string()],
            onboarding_completed: true,
            verifactu_endpoint_name: "SistemaVerifactuSelloPruebas".to_string(),
            certificate_password_mode: "env".to_string(),
            qr_environment: "production".to_string(),
        },
    )
    .expect("save settings");
    let loaded = get_app_settings(&conn).expect("loaded settings");

    assert!(saved.onboarding_completed);
    assert_eq!(
        loaded.export_dir.as_deref(),
        Some("C:\\CumpleFactura\\Exports")
    );
    assert_eq!(
        loaded.default_territory_flags,
        saved.default_territory_flags
    );
    assert_eq!(
        loaded.verifactu_endpoint_name,
        "SistemaVerifactuSelloPruebas"
    );
    assert_eq!(loaded.certificate_password_mode, "env");
    assert_eq!(loaded.qr_environment, "production");
    assert_eq!(defaults.qr_environment, "test");
    assert!(!loaded.sends_certificate_password());
    assert_eq!(defaults.certificate_password_mode, "session");
    assert!(defaults.sends_certificate_password());

    let legacy: AppSettings = serde_json::from_str(
        r#"{"export_dir":null,"default_territory_flags":["VeriFactu"],"onboarding_completed":true,"updated_at":"x"}"#,
    )
    .expect("settings saved before the endpoint field still load");
    assert_eq!(legacy.verifactu_endpoint_name, "SistemaVerifactuPruebas");
    assert_eq!(legacy.certificate_password_mode, "session");
    assert_eq!(legacy.qr_environment, "test");
    let old_input: AppSettingsInput = serde_json::from_str(
        r#"{"export_dir":null,"default_territory_flags":["VeriFactu"],"onboarding_completed":true}"#,
    )
    .expect("old UI input without the new fields still deserializes");
    assert_eq!(old_input.certificate_password_mode, "session");
    assert_eq!(old_input.qr_environment, "test");
    let keychain = AppSettingsInput {
        certificate_password_mode: "keychain".to_string(),
        ..old_input.clone()
    };
    let saved = update_app_settings(&conn, keychain).expect("keychain accepted");
    assert_eq!(saved.certificate_password_mode, "keychain");
    assert!(
        saved.sends_certificate_password(),
        "keychain behaves as session"
    );
    let invalid = AppSettingsInput {
        verifactu_endpoint_name: "https://otro.example".to_string(),
        ..old_input.clone()
    };
    assert!(update_app_settings(&conn, invalid).is_err());
    let invalid_mode = AppSettingsInput {
        certificate_password_mode: "disk".to_string(),
        ..old_input.clone()
    };
    assert!(update_app_settings(&conn, invalid_mode).is_err());
    let invalid_qr = AppSettingsInput {
        qr_environment: "prod".to_string(),
        ..old_input
    };
    assert!(update_app_settings(&conn, invalid_qr).is_err());
}

#[test]
fn upserts_and_lists_company_products() {
    let conn = memory_conn();
    let company = company();
    insert_company(&conn, &company).expect("company insert");

    let product =
        crate::domain::product::Product::from_input(crate::domain::product::ProductInput {
            id: None,
            company_id: company.id.clone(),
            sku: "svc-consultoria".to_string(),
            name: "Consultoria".to_string(),
            description: "Servicio profesional".to_string(),
            kind: crate::domain::product::ProductKind::Service,
            unit_price_cents: 12500,
            tax_rate_basis_points: 2100,
            withholding_rate_basis_points: Some(1500),
            discount_rate_basis_points: Some(500),
            active: true,
        });
    upsert_product(&conn, &product).expect("product insert");

    let mut edited = product.clone();
    edited.name = "Consultoria senior".to_string();
    edited.unit_price_cents = 15000;
    upsert_product(&conn, &edited).expect("product update");

    let rows = list_products(&conn, &company.id).expect("products");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].sku, "SVC-CONSULTORIA");
    assert_eq!(rows[0].name, "Consultoria senior");
    assert_eq!(rows[0].unit_price_cents, 15000);
    assert_eq!(rows[0].tax_rate_basis_points, 2100);
    assert_eq!(rows[0].withholding_rate_basis_points, Some(1500));
    assert_eq!(rows[0].discount_rate_basis_points, Some(500));
}

#[test]
fn upserts_customer_by_id_without_replace_delete() {
    let conn = memory_conn();
    let first = customer();
    upsert_customer(&conn, &first).expect("customer insert");

    let updated = Customer::from_input(CustomerInput {
        id: Some(first.id.clone()),
        display_name: "Cliente Editado".to_string(),
        tax_id: "11111111H".to_string(),
        kind: CustomerKind::Individual,
        address: "Calle Editada 2".to_string(),
        postal_code: "28003".to_string(),
        municipality: "Madrid".to_string(),
        province: "Madrid".to_string(),
        country_code: "ES".to_string(),
        id_type: None,
    });
    upsert_customer(&conn, &updated).expect("customer update");

    let rows = list_customers(&conn).expect("customers");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].id, first.id);
    assert_eq!(rows[0].display_name, "Cliente Editado");
    assert_eq!(rows[0].kind, "Individual");
}

/// Reserva suelta (la app solo reserva dentro de `issue_invoice`).
fn reserve_invoice_number(
    conn: &mut Connection,
    company_id: &str,
    fiscal_year: i32,
    series: &str,
) -> Result<i64, String> {
    let tx = conn.transaction().map_err(db_error)?;
    let next = super::invoices::reserve_invoice_number_tx(&tx, company_id, fiscal_year, series)?;
    tx.commit().map_err(db_error)?;
    Ok(next)
}

#[test]
fn reserves_invoice_numbers_by_company_year_and_series() {
    let mut conn = memory_conn();
    let company = company();
    insert_company(&conn, &company).expect("company insert");

    assert_eq!(
        next_invoice_number_preview(&conn, &company.id, 2026, "A").expect("preview"),
        1
    );
    assert_eq!(
        reserve_invoice_number(&mut conn, &company.id, 2026, "A").expect("first"),
        1
    );
    assert_eq!(
        reserve_invoice_number(&mut conn, &company.id, 2026, "A").expect("second"),
        2
    );
    assert_eq!(
        next_invoice_number_preview(&conn, &company.id, 2026, "A").expect("preview"),
        3
    );
    assert_eq!(
        reserve_invoice_number(&mut conn, &company.id, 2026, "B").expect("other series"),
        1
    );
}

#[test]
fn configures_invoice_series_and_initial_sequence() {
    let mut conn = memory_conn();
    let company = company();
    insert_company(&conn, &company).expect("company insert");

    let config = upsert_invoice_series_config(
        &mut conn,
        InvoiceSeriesConfigInput {
            company_id: company.id.clone(),
            label: "Vending Saiz Aragon".to_string(),
            series_code: "vendi".to_string(),
            fiscal_year: 2026,
            include_year: true,
            separator: "".to_string(),
            padding: 2,
            next_number: 7,
            is_default: true,
        },
    )
    .expect("series config");

    assert_eq!(config.series_code, "VENDI");
    assert_eq!(config.resolved_series, "VENDI2026");
    assert_eq!(config.preview, "VENDI202607");
    assert_eq!(
        next_invoice_number_preview(&conn, &company.id, 2026, "VENDI2026").expect("preview"),
        7
    );
    assert_eq!(
        list_companies(&conn).expect("companies")[0].default_series,
        "VENDI2026"
    );
}

#[test]
fn rejects_series_next_number_not_after_existing_invoice() {
    let mut conn = memory_conn();
    let company = company();
    let customer = customer();
    insert_company(&conn, &company).expect("company insert");
    upsert_customer(&conn, &customer).expect("customer upsert");

    let mut issued = invoice(company.id.clone(), customer.id.clone());
    issued.series = "AL".to_string();
    issued.number = Some(10);
    issued.status = InvoiceStatus::Issued;
    issued.issued_at = Some("2026-06-03T10:00:00Z".to_string());
    insert_invoice_draft(&mut conn, &issued).expect("issued insert");

    let result = upsert_invoice_series_config(
        &mut conn,
        InvoiceSeriesConfigInput {
            company_id: company.id.clone(),
            label: "Alquiler".to_string(),
            series_code: "AL".to_string(),
            fiscal_year: 2026,
            include_year: false,
            separator: "-".to_string(),
            padding: 3,
            next_number: 10,
            is_default: true,
        },
    );

    assert!(result
        .expect_err("must reject duplicate-prone sequence")
        .contains("greater than existing max invoice number 10"));
}

#[test]
fn series_format_is_locked_once_invoices_are_issued() {
    let mut conn = memory_conn();
    let company = company();
    let customer = customer();
    insert_company(&conn, &company).expect("company insert");
    upsert_customer(&conn, &customer).expect("customer upsert");
    let series_input = |separator: &str, padding: i32, next_number: i64| InvoiceSeriesConfigInput {
        company_id: company.id.clone(),
        label: "Alquiler".to_string(),
        series_code: "AL".to_string(),
        fiscal_year: 2026,
        include_year: false,
        separator: separator.to_string(),
        padding,
        next_number,
        is_default: true,
    };

    // Sin facturas emitidas el formato se puede cambiar.
    upsert_invoice_series_config(&mut conn, series_input("-", 1, 1)).expect("first config");
    upsert_invoice_series_config(&mut conn, series_input("/", 3, 1)).expect("format change");

    let mut issued = invoice(company.id.clone(), customer.id.clone());
    issued.series = "AL".to_string();
    issued.number = Some(1);
    issued.status = InvoiceStatus::Issued;
    issued.issued_at = Some("2026-06-03T10:00:00Z".to_string());
    insert_invoice_draft(&mut conn, &issued).expect("issued insert");

    let error = upsert_invoice_series_config(&mut conn, series_input("-", 3, 2))
        .expect_err("separator change must be rejected");
    assert_eq!(
        error,
        "La serie AL ya tiene facturas emitidas; para cambiar el formato crea una serie nueva"
    );
    upsert_invoice_series_config(&mut conn, series_input("/", 1, 2))
        .expect_err("padding change must be rejected");

    let config = &list_invoice_series_configs(&conn, &company.id, 2026).expect("configs")[0];
    assert_eq!(
        (
            config.separator.as_str(),
            config.padding,
            config.next_number
        ),
        ("/", 3, 1)
    );

    // Mismo formato: se puede seguir ajustando la serie.
    let kept =
        upsert_invoice_series_config(&mut conn, series_input("/", 3, 2)).expect("same format");
    assert_eq!(kept.preview, "AL/002");

    // Activar el año también cambia el formato: se rechaza y no toca la configuración.
    let error = upsert_invoice_series_config(
        &mut conn,
        InvoiceSeriesConfigInput {
            include_year: true,
            ..series_input("/", 3, 2)
        },
    )
    .expect_err("include_year change must be rejected");
    assert_eq!(
        error,
        "La serie AL ya tiene facturas emitidas; para cambiar el formato crea una serie nueva"
    );
    let config = &list_invoice_series_configs(&conn, &company.id, 2026).expect("configs")[0];
    assert_eq!(
        (config.include_year, config.resolved_series.as_str()),
        (false, "AL")
    );
}

#[test]
fn backup_database_creates_sqlite_file() {
    let conn = memory_conn();
    let target = std::env::temp_dir().join(format!(
        "cumplefactura-test-{}.sqlite3",
        uuid::Uuid::new_v4()
    ));
    let target_str = target.to_str().expect("utf8 target").to_string();

    backup_database(&conn, &target_str).expect("backup");

    assert!(target.exists());
    assert!(std::fs::metadata(&target).expect("metadata").len() > 0);
    std::fs::remove_file(target).expect("cleanup");
}

#[test]
fn fiscal_records_track_issued_and_voided_chain() {
    let mut conn = memory_conn();
    let company = company();
    let customer = customer();
    insert_company(&conn, &company).expect("company insert");
    upsert_customer(&conn, &customer).expect("customer upsert");

    let mut issued = invoice(company.id.clone(), customer.id.clone());
    issued.number = Some(1);
    issued.status = InvoiceStatus::Issued;
    issued.issued_at = Some("2026-05-28T10:00:00Z".to_string());

    let alta_hash = "A".repeat(64);
    let audit_event = AuditEvent::invoice_issued(
        issued.id.clone(),
        "tester".to_string(),
        alta_hash.clone(),
        None,
    );
    let audit_hash = audit_event.chain_hash();
    insert_issued_invoice(&mut conn, &issued, &alta_hash, None, &audit_event)
        .expect("issued invoice");

    let records = list_fiscal_records(&conn).expect("fiscal records");
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].record_type, "Alta");
    assert_eq!(
        latest_fiscal_record_hash_for_company(&conn, &company.id).expect("latest hash"),
        Some(alta_hash.clone())
    );

    let anulacion_hash = "B".repeat(64);
    let anulacion_event = AuditEvent::invoice_voided(
        issued.id.clone(),
        "tester".to_string(),
        anulacion_hash.clone(),
        Some(audit_hash),
    );
    insert_anulacion_record(
        &mut conn,
        &issued.id,
        &anulacion_hash,
        Some(&alta_hash),
        "2026-05-28T10:05:00Z",
        "C:\\tmp\\anulacion.xml",
        &anulacion_event,
        "Error en el importe",
    )
    .expect("anulacion record");

    let (status, reason): (String, String) = conn
        .query_row(
            "SELECT status, void_reason FROM invoices WHERE id = ?1",
            params![&issued.id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .expect("invoice status");
    assert_eq!(
        (status.as_str(), reason.as_str()),
        ("Void", "Error en el importe")
    );
    // El motivo queda en un evento propio detrás de `invoice_voided`, que no cambia.
    let actions: Vec<(String, String)> = conn
        .prepare(
            "SELECT action, payload_hash FROM audit_events WHERE entity_id = ?1 ORDER BY rowid",
        )
        .expect("stmt")
        .query_map(params![&issued.id], |row| Ok((row.get(0)?, row.get(1)?)))
        .expect("rows")
        .collect::<Result<_, _>>()
        .expect("actions");
    let names: Vec<&str> = actions.iter().map(|(action, _)| action.as_str()).collect();
    assert_eq!(
        names,
        ["invoice_issued", "invoice_voided", "invoice_void_reason"]
    );
    assert_eq!(actions[1].1, anulacion_hash);
    assert_eq!(
        actions[2].1,
        fiscal_contract::sha256_hex(br#"{"reason":"Error en el importe"}"#)
    );

    let records = list_fiscal_records(&conn).expect("fiscal records after anulacion");
    assert_eq!(records.len(), 2);
    assert_eq!(records[0].record_type, "Anulacion");
    assert_eq!(records[0].previous_fiscal_hash, Some(alta_hash.clone()));
    assert_eq!(
        latest_fiscal_record_hash_for_company(&conn, &company.id).expect("latest hash"),
        Some(anulacion_hash)
    );

    let previous = previous_fiscal_record_link_for_invoice(&conn, &issued.id, "Anulacion")
        .expect("previous fiscal link")
        .expect("link");
    assert_eq!(previous.fiscal_hash, alta_hash);
}

#[test]
fn fiscal_records_are_append_only() {
    let mut conn = memory_conn();
    let company = company();
    let customer = customer();
    insert_company(&conn, &company).expect("company insert");
    upsert_customer(&conn, &customer).expect("customer upsert");

    let mut issued = invoice(company.id.clone(), customer.id.clone());
    issued.number = Some(1);
    issued.status = InvoiceStatus::Issued;
    issued.issued_at = Some("2026-05-28T10:00:00Z".to_string());

    let alta_hash = "C".repeat(64);
    let audit_event = AuditEvent::invoice_issued(
        issued.id.clone(),
        "tester".to_string(),
        alta_hash.clone(),
        None,
    );
    insert_issued_invoice(&mut conn, &issued, &alta_hash, None, &audit_event)
        .expect("issued invoice");

    let update = conn.execute(
        "UPDATE fiscal_records SET status = 'changed' WHERE fiscal_hash = ?1",
        params![alta_hash],
    );
    let delete = conn.execute("DELETE FROM fiscal_records", []);

    assert!(update.is_err());
    assert!(delete.is_err());
}

#[test]
fn rectifying_invoice_marks_source_rectified_and_keeps_link() {
    let mut conn = memory_conn();
    let company = company();
    let customer = customer();
    insert_company(&conn, &company).expect("company insert");
    upsert_customer(&conn, &customer).expect("customer upsert");

    let mut source = invoice(company.id.clone(), customer.id.clone());
    source.number = Some(1);
    source.status = InvoiceStatus::Issued;
    source.issued_at = Some("2026-05-28T10:00:00Z".to_string());
    let source_hash = "D".repeat(64);
    let source_event = AuditEvent::invoice_issued(
        source.id.clone(),
        "tester".to_string(),
        source_hash.clone(),
        None,
    );
    let source_audit_hash = source_event.chain_hash();
    insert_issued_invoice(&mut conn, &source, &source_hash, None, &source_event)
        .expect("source issued");

    let (rectifying, _) = Invoice::issue(InvoiceIssueInput {
        draft: InvoiceDraftInput {
            company_id: company.id.clone(),
            customer_id: customer.id.clone(),
            fiscal_year: 2026,
            series: "A".to_string(),
            number: None,
            kind: InvoiceKind::Rectifying,
            territory_flags: vec![TerritoryFlag::CommonTerritory, TerritoryFlag::VeriFactu],
            lines: vec![InvoiceLineInput {
                description: "Rectificacion parcial".to_string(),
                quantity: 1,
                unit_price_cents: -1_000,
                discount_rate_basis_points: None,
                tax_rate_basis_points: 2_100,
                withholding_rate_basis_points: None,
                price_pending: None,
                vat_treatment: Default::default(),
                surcharge_rate_basis_points: None,
            }],
            rectifies_invoice_id: Some(source.id.clone()),
            rectification_reason_code: Some(RectificationReasonCode::R4),
            rectification_method: Some(RectificationMethod::I),
            notes: String::new(),
        },
        number: 2,
        issued_at: "2026-05-28T10:10:00Z".to_string(),
        actor: "tester".to_string(),
        previous_audit_hash: None,
    })
    .expect("rectifying invoice");
    let rectifying_hash = "E".repeat(64);
    let rectifying_event = AuditEvent::invoice_issued(
        rectifying.id.clone(),
        "tester".to_string(),
        rectifying_hash.clone(),
        Some(source_audit_hash),
    );
    insert_issued_invoice(
        &mut conn,
        &rectifying,
        &rectifying_hash,
        Some(&source_hash),
        &rectifying_event,
    )
    .expect("rectifying insert");

    let source_status: String = conn
        .query_row(
            "SELECT status FROM invoices WHERE id = ?1",
            params![&source.id],
            |row| row.get(0),
        )
        .expect("source status");
    assert_eq!(source_status, "Rectified");

    let data = invoice_pdf_data(&conn, &rectifying.id).expect("rectifying pdf data");
    assert_eq!(data.kind, "Rectifying");
    assert_eq!(data.rectification_reason_code.as_deref(), Some("R4"));
    assert_eq!(data.rectification_method.as_deref(), Some("I"));
    assert_eq!(data.rectified_invoice.expect("rectified link").number, 1);
    assert_eq!(list_fiscal_records(&conn).expect("records").len(), 2);
}

#[test]
fn fiscal_export_and_aeat_submission_are_recorded_once() {
    let mut conn = memory_conn();
    let company = company();
    let customer = customer();
    insert_company(&conn, &company).expect("company insert");
    upsert_customer(&conn, &customer).expect("customer upsert");

    let mut issued = invoice(company.id.clone(), customer.id.clone());
    issued.number = Some(1);
    issued.status = InvoiceStatus::Issued;
    issued.issued_at = Some("2026-05-28T10:00:00Z".to_string());
    let audit_event = AuditEvent::invoice_issued(
        issued.id.clone(),
        "tester".to_string(),
        "F".repeat(64),
        None,
    );
    insert_issued_invoice(&mut conn, &issued, &"F".repeat(64), None, &audit_event).expect("issued");

    let hash = "A".repeat(64);
    let export_id = insert_fiscal_export(
        &conn,
        &issued.id,
        "AEAT-VERIFACTU",
        "local",
        "verifactu-xml-v1",
        &hash,
        "xml_exported",
    )
    .expect("fiscal export");
    assert!(fiscal_export_matches(&conn, &export_id, &issued.id, &hash.to_lowercase()).unwrap());
    assert!(!fiscal_export_matches(&conn, &export_id, &issued.id, &"B".repeat(64)).unwrap());
    assert!(!fiscal_export_matches(&conn, &export_id, "otra", &hash).unwrap());

    let mut response = fiscal_contract::messages::InvokeSubmitResponse {
        xml_sha256: hash.clone(),
        endpoint_name: "SistemaVerifactuPruebas".to_string(),
        operation: "RegFactuSistemaFacturacion".to_string(),
        status: "rejected".to_string(),
        http_status: Some(200),
        csv: None,
        estado_envio: Some("Incorrecto".to_string()),
        estado_registro: Some("Incorrecto".to_string()),
        codigo_error: Some("1100".to_string()),
        descripcion_error: None,
        tiempo_espera_envio_seconds: Some(60),
        soap_fault: None,
        external_call_performed: true,
    };
    fn record<'a>(
        invoice_id: &'a str,
        fiscal_export_id: &'a str,
        response: &'a fiscal_contract::messages::InvokeSubmitResponse,
    ) -> VerifactuSubmissionRecord<'a> {
        VerifactuSubmissionRecord {
            invoice_id,
            fiscal_export_id,
            response,
        }
    }
    insert_verifactu_submission(&conn, record(&issued.id, &export_id, &response))
        .expect("rejected recorded");
    assert!(!verifactu_xml_already_accepted(&conn, &hash).unwrap());

    response.status = "accepted".to_string();
    response.csv = Some("A-CSV".to_string());
    insert_verifactu_submission(&conn, record(&issued.id, &export_id, &response))
        .expect("accepted recorded");
    assert!(verifactu_xml_already_accepted(&conn, &hash.to_lowercase()).unwrap());
    assert!(
        insert_verifactu_submission(&conn, record(&issued.id, &export_id, &response)).is_err(),
        "a second acceptance of the same XML must be refused by the unique index"
    );
}

/// Empresa, cliente, factura emitida y exportación XML. Devuelve (factura, exportación).
pub(crate) fn issued_invoice_with_export(conn: &mut Connection) -> (String, String) {
    let company = company();
    let customer = customer();
    insert_company(conn, &company).expect("company insert");
    upsert_customer(conn, &customer).expect("customer upsert");
    let mut issued = invoice(company.id.clone(), customer.id.clone());
    issued.number = Some(1);
    issued.status = InvoiceStatus::Issued;
    issued.issued_at = Some("2026-05-28T10:00:00Z".to_string());
    let audit_event = AuditEvent::invoice_issued(
        issued.id.clone(),
        "tester".to_string(),
        "F".repeat(64),
        None,
    );
    insert_issued_invoice(conn, &issued, &"F".repeat(64), None, &audit_event).expect("issued");
    let export_id = insert_fiscal_export(
        conn,
        &issued.id,
        "AEAT-VERIFACTU",
        "local",
        "verifactu-xml-v1",
        &"A".repeat(64),
        "xml_exported",
    )
    .expect("fiscal export");
    (issued.id, export_id)
}

#[test]
fn transport_errors_are_stored_listed_newest_first_and_allow_retry() {
    let mut conn = memory_conn();
    let (invoice_id, export_id) = issued_invoice_with_export(&mut conn);
    let response = fiscal_contract::messages::InvokeSubmitResponse {
        xml_sha256: "A".repeat(64),
        endpoint_name: "SistemaVerifactuPruebas".to_string(),
        operation: "RegFactuSistemaFacturacion".to_string(),
        status: "transport_error".to_string(),
        http_status: None,
        csv: None,
        estado_envio: None,
        estado_registro: None,
        codigo_error: None,
        descripcion_error: Some("timeout".to_string()),
        tiempo_espera_envio_seconds: None,
        soap_fault: None,
        external_call_performed: true,
    };
    let record = |response| VerifactuSubmissionRecord {
        invoice_id: &invoice_id,
        fiscal_export_id: &export_id,
        response,
    };
    let first = insert_verifactu_submission(&conn, record(&response)).expect("transport_error");
    assert!(!verifactu_xml_already_accepted(&conn, &"A".repeat(64)).unwrap());
    assert_eq!(
        latest_verifactu_wait(&conn, &invoice_id, "SistemaVerifactuPruebas").unwrap(),
        None
    );
    let mut retry = response.clone();
    retry.status = "accepted".to_string();
    retry.csv = Some("CSV-1".to_string());
    retry.tiempo_espera_envio_seconds = Some(60);
    let second = insert_verifactu_submission(&conn, record(&retry)).expect("retry accepted");

    let all = list_verifactu_submissions(&conn, None).unwrap();
    assert_eq!(
        all.iter().map(|row| row.id.as_str()).collect::<Vec<_>>(),
        vec![second.as_str(), first.as_str()]
    );
    assert_eq!(all[0].csv.as_deref(), Some("CSV-1"));
    assert_eq!(all[0].tiempo_espera_envio_seconds, Some(60));
    assert_eq!(all[1].status, "transport_error");
    assert_eq!(all[1].descripcion_error.as_deref(), Some("timeout"));
    assert_eq!(
        list_verifactu_submissions(&conn, Some(&invoice_id))
            .unwrap()
            .len(),
        2
    );
    assert!(list_verifactu_submissions(&conn, Some("otra"))
        .unwrap()
        .is_empty());
    let (submitted_at, seconds) =
        latest_verifactu_wait(&conn, &invoice_id, "SistemaVerifactuPruebas")
            .unwrap()
            .expect("wait");
    assert_eq!((submitted_at, seconds), (all[0].submitted_at.clone(), 60));
}

#[test]
fn loads_invoice_pdf_data() {
    let mut conn = memory_conn();
    let company = company();
    let customer = customer();
    insert_company(&conn, &company).expect("company insert");
    upsert_customer(&conn, &customer).expect("customer upsert");
    let invoice = invoice(company.id.clone(), customer.id.clone());
    insert_invoice_draft(&mut conn, &invoice).expect("invoice draft insert");

    let data = invoice_pdf_data(&conn, &invoice.id).expect("pdf data");

    assert_eq!(data.company_tax_id, company.tax_id);
    assert_eq!(data.customer_tax_id, customer.tax_id);
    assert_eq!(data.lines.len(), 1);
}

#[test]
fn anulacion_requires_a_reason() {
    let mut conn = memory_conn();
    let event = AuditEvent::invoice_voided("x".to_string(), "t".to_string(), "h".to_string(), None);
    let err = insert_anulacion_record(
        &mut conn,
        "x",
        "h",
        None,
        "2026-05-28T10:05:00Z",
        "a.xml",
        &event,
        "  ",
    )
    .expect_err("blank reason");
    assert_eq!(err, "reason_required");
}

#[test]
fn company_logo_is_copied_validated_and_cleared() {
    let mut conn = memory_conn();
    let company = company();
    insert_company(&conn, &company).expect("company");
    let dir = std::env::temp_dir().join(format!("cumplefactura-logo-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).expect("dir");
    let logos = dir.join("logos");
    let source = dir.join("mi logo.png");
    std::fs::write(
        &source,
        crate::services::logo::tests::png(4, 4, 2, &[1, 2, 3]),
    )
    .expect("png");

    let stored = set_company_logo(&mut conn, &company.id, &source, &logos).expect("set");
    assert_eq!(
        stored,
        logos.join(format!("{}.png", company.id)).to_string_lossy()
    );
    assert_eq!(
        std::fs::read(&stored).expect("copy"),
        std::fs::read(&source).expect("src")
    );
    let listed = list_companies(&conn).expect("list").remove(0);
    assert_eq!(listed.logo_path.as_deref(), Some(stored.as_str()));

    let alpha = dir.join("alpha.png");
    std::fs::write(
        &alpha,
        crate::services::logo::tests::png(2, 2, 6, &[0, 0, 0, 0]),
    )
    .expect("png");
    let err = set_company_logo(&mut conn, &company.id, &alpha, &logos).expect_err("alpha");
    assert!(err.starts_with("logo_format_not_supported:"), "{err}");
    let big = dir.join("big.jpg");
    std::fs::write(&big, vec![0xFF; crate::services::logo::MAX_LOGO_BYTES + 1]).expect("big");
    assert_eq!(
        set_company_logo(&mut conn, &company.id, &big, &logos).expect_err("big"),
        "logo_too_large:1MB"
    );
    assert_eq!(
        list_companies(&conn).expect("list")[0].logo_path.as_deref(),
        Some(stored.as_str())
    );

    clear_company_logo(&mut conn, &company.id).expect("clear");
    assert!(list_companies(&conn).expect("list")[0].logo_path.is_none());
    assert!(!std::path::Path::new(&stored).exists());
    std::fs::remove_dir_all(dir).expect("cleanup");
}

#[test]
fn data_dir_override_ignores_unset_or_blank_values() {
    assert_eq!(data_dir_override(None), None);
    assert_eq!(data_dir_override(Some("  ".to_string())), None);
    assert_eq!(
        data_dir_override(Some("C:/tmp/cf-e2e".to_string())),
        Some(PathBuf::from("C:/tmp/cf-e2e"))
    );
}

// --- N1: emisión en una transacción, hora de generación y formato único del número ---

fn n1_issue_input(company_id: &str, customer_id: &str, series: &str) -> InvoiceIssueInput {
    InvoiceIssueInput {
        draft: InvoiceDraftInput {
            company_id: company_id.to_string(),
            customer_id: customer_id.to_string(),
            fiscal_year: 2026,
            series: series.to_string(),
            number: None,
            kind: InvoiceKind::Complete,
            territory_flags: vec![TerritoryFlag::CommonTerritory, TerritoryFlag::VeriFactu],
            lines: vec![InvoiceLineInput {
                description: "Servicio".to_string(),
                quantity: 1,
                unit_price_cents: 10_000,
                discount_rate_basis_points: None,
                tax_rate_basis_points: 2_100,
                withholding_rate_basis_points: None,
                price_pending: None,
                vat_treatment: Default::default(),
                surcharge_rate_basis_points: None,
            }],
            rectifies_invoice_id: None,
            rectification_reason_code: None,
            rectification_method: None,
            notes: String::new(),
        },
        number: 0,
        issued_at: "2026-05-28T00:00:00Z".to_string(),
        actor: "tester".to_string(),
        previous_audit_hash: None,
    }
}

fn n1_count(conn: &Connection, table: &str) -> i64 {
    conn.query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |row| {
        row.get(0)
    })
    .expect("count")
}

#[test]
fn failed_issue_after_reserving_leaves_no_gap_nor_orphans() {
    let mut conn = memory_conn();
    let company = company();
    let customer = customer();
    insert_company(&conn, &company).expect("company");
    upsert_customer(&conn, &customer).expect("customer");

    // Falla después de reservar y de insertar alta, registro y auditoría: el borrador no existe.
    let error = issue_invoice(
        &mut conn,
        n1_issue_input(&company.id, &customer.id, "A"),
        Some("missing-draft"),
        "2026-05-28T10:00:00+02:00",
        None,
    )
    .expect_err("must fail");
    assert_eq!(error, "not_draft");
    assert_eq!(
        next_invoice_number_preview(&conn, &company.id, 2026, "A").expect("preview"),
        1
    );
    for table in [
        "invoices",
        "invoice_lines",
        "fiscal_records",
        "audit_events",
    ] {
        assert_eq!(n1_count(&conn, table), 0, "{table}");
    }

    let issued = issue_invoice(
        &mut conn,
        n1_issue_input(&company.id, &customer.id, "A"),
        None,
        "2026-05-28T10:00:00+02:00",
        None,
    )
    .expect("issue");
    assert_eq!(issued.invoice.number, Some(1));
}

#[test]
fn generation_time_comes_from_backend_and_cannot_go_back() {
    let mut conn = memory_conn();
    let company = company();
    let customer = customer();
    insert_company(&conn, &company).expect("company");
    upsert_customer(&conn, &customer).expect("customer");

    let first = issue_invoice(
        &mut conn,
        n1_issue_input(&company.id, &customer.id, "A"),
        None,
        "2026-05-28T10:00:00+02:00",
        None,
    )
    .expect("first");
    let generated_at: String = conn
        .query_row(
            "SELECT generated_at FROM fiscal_records WHERE invoice_id = ?1",
            params![first.invoice.id],
            |row| row.get(0),
        )
        .expect("record");
    assert_eq!(generated_at, "2026-05-28T10:00:00+02:00");
    assert_eq!(
        first.invoice.issued_at.as_deref(),
        Some("2026-05-28T00:00:00Z")
    );

    let error = issue_invoice(
        &mut conn,
        n1_issue_input(&company.id, &customer.id, "A"),
        None,
        "2026-05-28T09:59:59+02:00",
        None,
    )
    .expect_err("clock behind");
    assert!(
        error.starts_with("clock_before_previous_record:"),
        "{error}"
    );
    assert_eq!(
        next_invoice_number_preview(&conn, &company.id, 2026, "A").expect("preview"),
        2
    );
    assert_eq!(n1_count(&conn, "fiscal_records"), 1);

    issue_invoice(
        &mut conn,
        n1_issue_input(&company.id, &customer.id, "A"),
        None,
        "2026-05-28T10:00:01+02:00",
        None,
    )
    .expect("second");
    let chain = crate::services::fiscal_chain::verify(&conn).expect("verify");
    assert!(chain.valid, "{:?}", chain.issues);
}

#[test]
fn same_number_in_series_preview_xml_qr_and_pdf() {
    let mut conn = memory_conn();
    let company = company();
    let customer = customer();
    insert_company(&conn, &company).expect("company");
    upsert_customer(&conn, &customer).expect("customer");
    let config = upsert_invoice_series_config(
        &mut conn,
        InvoiceSeriesConfigInput {
            company_id: company.id.clone(),
            label: "Principal".to_string(),
            series_code: "F".to_string(),
            fiscal_year: 2026,
            include_year: true,
            separator: "/".to_string(),
            padding: 4,
            next_number: 12,
            is_default: true,
        },
    )
    .expect("series");
    assert_eq!(config.preview, "F2026/0012");

    let issued = issue_invoice(
        &mut conn,
        n1_issue_input(&company.id, &customer.id, &config.resolved_series),
        None,
        "2026-05-28T10:00:00+02:00",
        None,
    )
    .expect("issue");
    assert_eq!(issued.invoice.num_serie.as_deref(), Some("F2026/0012"));

    let data = invoice_pdf_data(&conn, &issued.invoice.id).expect("pdf data");
    assert_eq!(data.title(), "Factura F2026/0012");
    let xml = crate::services::verifactu::build_verifactu_xml_draft(&data, None).expect("xml");
    assert!(xml.contains("<sf:NumSerieFactura>F2026/0012</sf:NumSerieFactura>"));
    assert!(xml.contains(
        "<sf:FechaHoraHusoGenRegistro>2026-05-28T10:00:00+02:00</sf:FechaHoraHusoGenRegistro>"
    ));
    assert_eq!(
        crate::services::verifactu::calculate_invoice_registro_alta_hash(&data, None)
            .expect("hash"),
        issued.fiscal_hash
    );
    let url =
        crate::services::qr::verifactu_qr_url(&data, crate::services::qr::QrEnvironment::Test)
            .expect("qr");
    assert!(url.contains("numserie=F2026%2F0012"), "{url}");

    // Un solo contador: la vista previa sigue a la reserva.
    let configs = list_invoice_series_configs(&conn, &company.id, 2026).expect("configs");
    assert_eq!(configs[0].preview, "F2026/0013");
}

#[test]
fn migration_keeps_number_of_already_issued_invoices() {
    // Base anterior a N1 (migraciones 1-12) con una emitida y una serie con contador propio.
    let conn = Connection::open_in_memory().expect("memory db");
    for migration in migrations().into_iter().filter(|m| m.version < 13) {
        conn.execute_batch(migration.sql).expect("old migration");
    }
    conn.execute_batch(
        "INSERT INTO companies (id, legal_name, tax_id, address, postal_code, municipality, province, created_at)
         VALUES ('c1', 'Demo SL', 'B00000000', 'Calle 1', '28001', 'Madrid', 'Madrid', '2026-01-01T00:00:00Z');
         INSERT INTO customers (id, display_name, tax_id, kind, address, postal_code, municipality, province, updated_at)
         VALUES ('cu1', 'Cliente', '00000000T', 'Business', 'Calle 2', '28002', 'Madrid', 'Madrid', '2026-01-01T00:00:00Z');
         INSERT INTO invoices (id, company_id, customer_id, fiscal_year, series, number, kind, status,
                               taxable_base_cents, tax_cents, withholding_cents, total_cents, created_at, issued_at)
         VALUES ('i1', 'c1', 'cu1', 2026, 'A', 7, 'Complete', 'Issued', 100, 21, 0, 121,
                 '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z');
         INSERT INTO invoice_series_configs (id, company_id, label, series_code, fiscal_year, include_year,
                                             separator, padding, next_number, created_at)
         VALUES ('s1', 'c1', 'B', 'B', 2026, 0, '', 3, 40, '2026-01-01T00:00:00Z');",
    )
    .expect("legacy rows");

    let n1 = migrations()
        .into_iter()
        .find(|m| m.version == 13)
        .expect("013");
    conn.execute_batch(n1.sql).expect("migration 013");

    let num_serie: Option<String> = conn
        .query_row(
            "SELECT num_serie FROM invoices WHERE id = 'i1'",
            [],
            |row| row.get(0),
        )
        .expect("num_serie");
    assert_eq!(num_serie.as_deref(), Some("A-7"));
    assert_eq!(
        next_invoice_number_preview(&conn, "c1", 2026, "B").expect("preview"),
        40
    );
    let has_old_counter: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM pragma_table_info('invoice_series_configs') WHERE name = 'next_number'",
            [],
            |row| row.get(0),
        )
        .expect("pragma");
    assert_eq!(has_old_counter, 0);
}

#[test]
fn line_treatment_and_surcharge_round_trip_and_old_lines_read_as_s1() {
    let mut conn = memory_conn();
    let company = company();
    let customer = customer();
    insert_company(&conn, &company).expect("company insert");
    upsert_customer(&conn, &customer).expect("customer upsert");
    let mut invoice = invoice(company.id.clone(), customer.id.clone());
    invoice.lines[0].surcharge_rate_basis_points = 520;
    invoice.lines[0].surcharge_cents = 520;
    let mut exempt = invoice.lines[0].clone();
    exempt.id = "exenta".to_string();
    exempt.vat_treatment = crate::domain::tax::VatTreatment::E1;
    exempt.tax_rate_basis_points = 0;
    exempt.tax_cents = 0;
    exempt.surcharge_rate_basis_points = 0;
    exempt.surcharge_cents = 0;
    invoice.lines.push(exempt);
    insert_invoice_draft(&mut conn, &invoice).expect("invoice draft insert");

    let detail = get_invoice_detail(&conn, &invoice.id).expect("detail");
    assert_eq!(detail.invoice.lines[0].surcharge_cents, 520);
    assert_eq!(
        detail.invoice.lines[1].vat_treatment,
        crate::domain::tax::VatTreatment::E1
    );
    let pdf = invoice_pdf_data(&conn, &invoice.id).expect("pdf data");
    assert_eq!(pdf.lines[0].surcharge_rate_basis_points, 520);

    // Las líneas anteriores a la migración 015 toman S1 y recargo 0 por defecto.
    let stored: (String, i64) = conn
        .query_row(
            "SELECT dflt_value, (SELECT COUNT(*) FROM pragma_table_info('invoice_lines') WHERE name LIKE 'surcharge%')
             FROM pragma_table_info('invoice_lines') WHERE name = 'vat_treatment'",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .expect("schema");
    assert_eq!(stored, ("'S1'".to_string(), 2));

    conn.execute(
        "UPDATE invoice_lines SET vat_treatment = 'E9' WHERE id = 'exenta'",
        [],
    )
    .expect("corrupt");
    assert!(get_invoice_detail(&conn, &invoice.id).is_err());
}

/// N4: carpeta temporal propia de cada test (en Windows puede quedar abierta: no se limpia).
fn n4_temp_dir(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("cf-n4-{name}-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).expect("temp dir");
    dir
}

/// N4: edita empresa (también el NIF) y cliente con datos distintos de los emitidos.
fn n4_edit_parties(conn: &Connection, company: &Company, customer: &Customer) {
    update_company(
        conn,
        &CompanyUpdateInput {
            id: company.id.clone(),
            legal_name: "Empresa Renombrada SL".to_string(),
            tax_id: "B11111119".to_string(),
            address: "Calle Nueva 9".to_string(),
            postal_code: "50001".to_string(),
            municipality: "Zaragoza".to_string(),
            province: "Zaragoza".to_string(),
            country_code: "ES".to_string(),
            default_series: None,
        },
    )
    .expect("company update");
    let mut edited = customer.clone();
    edited.display_name = "Cliente Renombrado".to_string();
    edited.tax_id = "11111111H".to_string();
    edited.address = "Avenida Otra 3".to_string();
    edited.municipality = "Sevilla".to_string();
    edited.province = "Sevilla".to_string();
    upsert_customer(conn, &edited).expect("customer edit");
}

#[test]
fn n4_editing_parties_after_issue_keeps_pdf_and_xml() {
    let mut conn = memory_conn();
    let company = company();
    let customer = customer();
    insert_company(&conn, &company).expect("company");
    upsert_customer(&conn, &customer).expect("customer");
    let issued = issue_invoice(
        &mut conn,
        n1_issue_input(&company.id, &customer.id, "A"),
        None,
        "2026-05-28T10:00:00+02:00",
        None,
    )
    .expect("issue");
    let id = issued.invoice.id.clone();
    let dir = n4_temp_dir("pdf");
    let render = |conn: &Connection, name: &str| {
        let data = invoice_pdf_data(conn, &id).expect("pdf data");
        let path = dir.join(name);
        crate::services::pdf::write_invoice_pdf(
            path.to_str().expect("utf8"),
            &data,
            crate::services::qr::QrEnvironment::Test,
        )
        .expect("pdf");
        let xml = crate::services::verifactu::build_verifactu_xml_draft(&data, None).expect("xml");
        (data, std::fs::read(path).expect("pdf bytes"), xml)
    };
    let (before, pdf_before, xml_before) = render(&conn, "antes.pdf");

    n4_edit_parties(&conn, &company, &customer);
    let (after, pdf_after, xml_after) = render(&conn, "despues.pdf");

    assert_eq!(after.company_legal_name, "Demo SL");
    assert_eq!(after.company_tax_id, "B00000000");
    assert_eq!(after.customer_display_name, "Cliente Demo");
    assert_eq!(after.customer_tax_id, "00000000T");
    assert_eq!(after.company_address, before.company_address);
    assert_eq!(after.customer_address, before.customer_address);
    assert_eq!(xml_after, xml_before);
    assert!(
        pdf_after == pdf_before,
        "el PDF cambió tras editar las partes"
    );
    // La cadena sigue verificando con el NIF congelado aunque la empresa haya cambiado de NIF.
    let chain = crate::services::fiscal_chain::verify(&conn).expect("verify");
    assert!(chain.valid, "{:?}", chain.issues);
}

#[test]
fn n4_drafts_read_parties_live() {
    let mut conn = memory_conn();
    let company = company();
    let customer = customer();
    insert_company(&conn, &company).expect("company");
    upsert_customer(&conn, &customer).expect("customer");
    let draft = invoice(company.id.clone(), customer.id.clone());
    insert_invoice_draft(&mut conn, &draft).expect("draft");
    n4_edit_parties(&conn, &company, &customer);
    let data = invoice_pdf_data(&conn, &draft.id).expect("draft data");
    assert_eq!(data.customer_display_name, "Cliente Renombrado");
    assert_eq!(data.company_tax_id, "B11111119");
}

#[test]
fn n4_issue_archives_alta_xml_with_record_hash() {
    let mut conn = memory_conn();
    let company = company();
    let customer = customer();
    insert_company(&conn, &company).expect("company");
    upsert_customer(&conn, &customer).expect("customer");
    let dir = n4_temp_dir("archivo");
    let mut records = Vec::new();
    for generated_at in ["2026-05-28T10:00:00+02:00", "2026-05-28T10:00:01+02:00"] {
        let issued = issue_invoice(
            &mut conn,
            n1_issue_input(&company.id, &customer.id, "A"),
            None,
            generated_at,
            Some(&dir),
        )
        .expect("issue");
        let (xml_path, fiscal_hash): (Option<String>, String) = conn
            .query_row(
                "SELECT xml_path, fiscal_hash FROM fiscal_records WHERE invoice_id = ?1",
                params![issued.invoice.id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .expect("record");
        records.push((issued, xml_path.expect("xml_path"), fiscal_hash));
    }
    let (second, path, fiscal_hash) = &records[1];
    let expected = dir
        .join("registros")
        .join("2026")
        .join("B00000000_A-2-Alta.xml");
    assert_eq!(std::path::Path::new(path), expected);
    let xml = std::fs::read_to_string(path).expect("archived xml");
    // La huella propia es la última `sf:Huella` del registro y coincide con la del registro.
    let own = xml
        .rsplit("<sf:Huella>")
        .next()
        .and_then(|tail| tail.split("</sf:Huella>").next())
        .expect("huella");
    assert_eq!(own, fiscal_hash);
    assert_eq!(fiscal_hash, &second.fiscal_hash);
    // Encadenado con la primera, como en la exportación.
    assert!(xml.contains(&format!("<sf:Huella>{}</sf:Huella>", records[0].2)));
    // Mismo XML que daría la exportación de esa factura.
    let data = invoice_pdf_data(&conn, &second.invoice.id).expect("data");
    let previous = previous_fiscal_record_link_for_invoice(&conn, &second.invoice.id, "Alta")
        .expect("previous");
    assert_eq!(
        crate::services::verifactu::build_verifactu_xml_draft(&data, previous.as_ref())
            .expect("export xml"),
        xml
    );
    // Una ruta ya registrada no se reutiliza.
    assert!(ensure_archive_path_free(&conn, &expected)
        .expect_err("used")
        .starts_with("archived_xml_exists"));
}

#[test]
fn n4_failed_issue_leaves_no_archived_xml() {
    let mut conn = memory_conn();
    let company = company();
    let customer = customer();
    insert_company(&conn, &company).expect("company");
    upsert_customer(&conn, &customer).expect("customer");
    let dir = n4_temp_dir("rollback");
    issue_invoice(
        &mut conn,
        n1_issue_input(&company.id, &customer.id, "A"),
        Some("missing-draft"),
        "2026-05-28T10:00:00+02:00",
        Some(&dir),
    )
    .expect_err("must fail");
    assert!(!dir
        .join("registros")
        .join("2026")
        .join("B00000000_A-1-Alta.xml")
        .exists());
}

#[test]
fn n4_migration_backfills_issued_invoices_only() {
    let mut conn = memory_conn();
    let company = company();
    let customer = customer();
    insert_company(&conn, &company).expect("company");
    upsert_customer(&conn, &customer).expect("customer");
    let issued = issue_invoice(
        &mut conn,
        n1_issue_input(&company.id, &customer.id, "A"),
        None,
        "2026-05-28T10:00:00+02:00",
        None,
    )
    .expect("issue");
    let draft = invoice(company.id.clone(), customer.id.clone());
    insert_invoice_draft(&mut conn, &draft).expect("draft");
    // Como una base anterior a N4: sin instantánea. Se ejecuta el relleno de la migración 016.
    conn.execute(
        "UPDATE invoices SET issuer_tax_id = NULL, recipient_name = NULL, recipient_address = NULL",
        [],
    )
    .expect("clear");
    let sql = include_str!("migrations/016_instantanea_partes.sql");
    let backfill = &sql[sql.find("UPDATE invoices SET").expect("backfill")..];
    conn.execute_batch(backfill).expect("backfill");
    let row = |id: &str| -> (Option<String>, Option<String>, Option<String>) {
        conn.query_row(
            "SELECT issuer_tax_id, recipient_name, recipient_address FROM invoices WHERE id = ?1",
            params![id],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .expect("row")
    };
    assert_eq!(
        row(&issued.invoice.id),
        (
            Some("B00000000".to_string()),
            Some("Cliente Demo".to_string()),
            Some("Calle Cliente 1".to_string())
        )
    );
    assert_eq!(row(&draft.id), (None, None, None));
}

/// La carpeta de datos se resuelve solo en `db::app_data_dir`: si no, `CUMPLEFACTURA_DATA_DIR`
/// deja de aislar la prueba de escritorio y vuelve a escribir en la base real del usuario.
#[test]
fn app_data_dir_is_resolved_only_in_db_mod() {
    fn visit(dir: &std::path::Path, offenders: &mut Vec<String>) {
        for entry in std::fs::read_dir(dir).expect("read src") {
            let path = entry.expect("entry").path();
            if path.is_dir() {
                visit(&path, offenders);
            } else if path.extension().is_some_and(|ext| ext == "rs")
                && !path.ends_with("db/mod.rs")
                && !path.ends_with("db\\mod.rs")
            {
                let source = std::fs::read_to_string(&path).expect("read file");
                // Partido en dos para que este fichero no se detecte a sí mismo.
                if source.contains(concat!(".app_data", "_dir()")) {
                    offenders.push(path.display().to_string());
                }
            }
        }
    }
    let mut offenders = Vec::new();
    visit(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        &mut offenders,
    );
    assert!(
        offenders.is_empty(),
        "usa db::app_data_dir en: {offenders:?}"
    );
}
