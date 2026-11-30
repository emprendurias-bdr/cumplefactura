//! Clientes y terceros (`customers`): alta o edición por `id` (`ON CONFLICT`) y listado.
//!
//! Las facturas emitidas no leen de aquí sus datos: guardan una instantánea del destinatario al
//! emitir (N4). Borradores y documentos comerciales (también su PDF) lo leen en vivo.

use super::*;

pub fn upsert_customer(conn: &Connection, customer: &Customer) -> Result<(), String> {
    conn.execute(
        "INSERT INTO customers (id, display_name, tax_id, kind, address, postal_code, municipality, province, country_code, updated_at, id_type)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
         ON CONFLICT(id) DO UPDATE SET
           display_name = excluded.display_name,
           tax_id = excluded.tax_id,
           kind = excluded.kind,
           address = excluded.address,
           postal_code = excluded.postal_code,
           municipality = excluded.municipality,
           province = excluded.province,
           country_code = excluded.country_code,
           updated_at = excluded.updated_at,
           id_type = excluded.id_type",
        params![
            customer.id,
            customer.display_name,
            customer.tax_id,
            format!("{:?}", customer.kind),
            customer.address,
            customer.postal_code,
            customer.municipality,
            customer.province,
            customer.country_code,
            customer.updated_at,
            customer.id_type,
        ],
    )
    .map(|_| ())
    .map_err(db_error)
}

#[derive(Debug, Clone, Serialize)]
pub struct CustomerSummary {
    pub id: String,
    pub display_name: String,
    pub tax_id: String,
    pub kind: String,
    pub address: String,
    pub postal_code: String,
    pub municipality: String,
    pub province: String,
    pub country_code: String,
    pub id_type: Option<String>,
    pub updated_at: String,
}

pub fn list_customers(conn: &Connection) -> Result<Vec<CustomerSummary>, String> {
    query_all(
        conn,
        "SELECT id, display_name, tax_id, kind, address, postal_code, municipality, province, country_code, updated_at, id_type
         FROM customers ORDER BY updated_at DESC",
        [],
        |row| {
            Ok(CustomerSummary {
                id: row.get(0)?,
                display_name: row.get(1)?,
                tax_id: row.get(2)?,
                kind: row.get(3)?,
                address: row.get(4)?,
                postal_code: row.get(5)?,
                municipality: row.get(6)?,
                province: row.get(7)?,
                country_code: row.get(8)?,
                updated_at: row.get(9)?,
                id_type: row.get(10)?,
            })
        },
    )
}
