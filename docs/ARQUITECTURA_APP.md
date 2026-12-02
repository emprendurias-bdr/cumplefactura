# Arquitectura de la app CumpleFactura

Cómo está montada la app de escritorio: qué hace cada capa, cómo viaja una factura desde el borrador hasta la AEAT y qué protege la cadena de auditoría. El proceso que habla con la AEAT tiene su propio documento: [`sidecar/ARQUITECTURA.md`](../sidecar/ARQUITECTURA.md).

Las rutas son relativas a la raíz del repositorio. No se citan números de línea: cambian.

## Capas

```
┌──────────────────────────── App CumpleFactura (un proceso Tauri) ────────────────────────────┐
│ src/ (React)          pantallas, estado (useCumpleFactura.ts, useVerifactu.ts)               │
│    │ invoke("comando", …)                                                                    │
│    ▼                                                                                         │
│ src-tauri/src/commands/   frontera IPC: valida la entrada, fija actor y hora, abre el mutex  │
│    │                                                                                         │
│    ├─▶ domain/    reglas puras y DTO: totales, impuestos, NIF, ajustes                       │
│    ├─▶ db/        SQLite: migraciones, una transacción por cambio auditado                    │
│    └─▶ services/  XML y huella VERI*FACTU, cadena, auditoría, PDF, cola, cliente del sidecar │
│           │                                                                                  │
│           ▼                                                                                  │
│   <carpeta de datos>/cumplefactura.sqlite3 + registros/ + remision/ + certs/ + backups/      │
└───────────┬──────────────────────────────────────────────────────────────────────────────────┘
            │ services/sidecar_process.rs lo arranca; services/verifactu_submit.rs le habla
            │ HTTP en 127.0.0.1 + HMAC por sesión
            ▼
   sidecar/ (cumplefactura-sidecar) ── TLS mutuo con el certificado ──▶ AEAT
```

| Capa | Dónde | Regla |
|---|---|---|
| Interfaz | `src/` | Nunca calcula número, huella ni hora fiscal: los pide a Rust. |
| Comandos | `src-tauri/src/commands/` (registro en `src-tauri/src/lib.rs`) | Un fichero por área: `app`, `settings`, `company`, `customers`, `products`, `invoices`, `payments`, `commercial_documents`, `recurring`, `fiscal`, `libros`. El actor de auditoría sale de `services::audit::system_actor`, nunca de la interfaz. |
| Dominio | `src-tauri/src/domain/` | Sin SQLite ni ficheros. |
| Persistencia | `src-tauri/src/db/` | `db/mod.rs` reexporta todo: el resto usa `db::<función>`. Una sola conexión (`AppState::conn`) tras un mutex. |
| Servicios | `src-tauri/src/services/` | `verifactu.rs` genera y valida el XML; `fiscal_chain.rs` verifica; `remision.rs` es la cola; `verifactu_submit.rs` y `sidecar_process.rs` son el lado app del sidecar. |
| Sidecar | `sidecar/`, `crates/fiscal-contract/` | Único proceso con certificado y red. La app nunca sale a internet. |

## Emitir una factura

```
borrador (invoice_draft_create / invoice_draft_update)
   │  sin número, sin huella, editable
   ▼
invoice_issue  (src-tauri/src/commands/invoices.rs)
   │  actor = usuario@equipo; FechaHoraHusoGenRegistro = verifactu::generated_at_now()
   ▼
db::issue_invoice  (src-tauri/src/db/invoices.rs) ── UNA transacción write_tx ──────────────┐
   1. reserva el número en invoice_sequences y forma NumSerieFactura con la serie         │
   2. lee la cabeza de la cadena de la empresa; la hora nueva no puede ser anterior       │
      (verifactu::check_generated_at_after)                                               │
   3. huella RegistroAlta encadenada a la anterior (verifactu::IssuedAlta::hash)          │
   4. inserta la factura y congela emisor y destinatario (migración 016)                  │
   5. evento invoice_issued en audit_events                                               │
   6. consume el borrador: albaranes, periodos recurrentes, cobros, vencimiento           │
   7. genera el XML de alta y lo archiva en <datos>/registros/<año>/<NIF>_<NumSerie>-Alta.xml
   8. registro fiscal Alta en fiscal_records con xml_path RELATIVO a la carpeta de datos  │
   si algo falla: rollback, el número vuelve a la secuencia y se borra el XML archivado ──┘
```

- El XML para el usuario (`verifactu_xml_draft_export`) y el de la cola salen de la misma función, `write_alta_xml` en `src-tauri/src/commands/fiscal.rs`, y se validan contra el XSD (`src-tauri/resources/xsd/verifactu/`, script `tools/validate-verifactu-xsd.ps1`). Cada exportación queda en `fiscal_exports` con su SHA-256 (`verifactu_submit::record_xml_export`) y un evento `xml_exported`.
- `xml_path` se guarda relativo (`db::archived_path_to_store`) para que siga valiendo al restaurar una copia en otro equipo; `db::resolve_archived_path` lo vuelve absoluto. Las filas antiguas con ruta absoluta se leen tal cual.
- Observaciones, cobros, vencimiento, origen recurrente, logo y `price_pending` nunca entran en la huella ni en el XML. Solo `is_recapitulative` cambia el XML (sin `FechaOperacion`).

## Anular

`verifactu_xml_anulacion_draft_export` (en `src-tauri/src/commands/fiscal.rs`) exige motivo y factura `Issued` o `VoidRejected`. Calcula la huella de `RegistroAnulacion` encadenada a la cabeza de la empresa, escribe y valida el XML, lo archiva en `registros/` y, en una transacción, `db::insert_anulacion_record_tx` (`src-tauri/src/db/fiscal.rs`) añade el registro `Anulacion`, deja la factura en `VoidPending` y añade los eventos `invoice_voided` e `invoice_void_reason`.

```
Issued ──anular──▶ VoidPending ──AEAT acepta──▶ Void
                       │   └──sin confirmar (transport_error)──▶ sigue VoidPending
                       └──AEAT rechaza──▶ VoidRejected ──reintentar (RechazoPrevio=S)──▶ VoidPending
                                              └──invoice_void_desist──▶ Issued
```

- La respuesta de la AEAT decide el estado en `db::record_verifactu_submission`. Como `fiscal_records` es inalterable, el resultado de cada anulación va a `anulacion_outcomes` (migración 017), también inalterable.
- Si la AEAT rechaza porque el alta no consta (código 3002), `invoice_anulacion_rejection` lo propone y el reintento puede llevar `SinRegistroPrevio=S`.
- `verifactu_pending_anulacion` devuelve el XML de la anulación pendiente para enviarla también tras reiniciar la app.

## Cola de remisión

`src-tauri/src/services/remision.rs`. Es el único camino de envío: la vuelta automática y «Reintentar ahora» llaman a `remision_run`.

```
remision_run(automatic)
   │  AppState::remision: una vuelta a la vez (si hay otra, devuelve el estado sin enviar)
   │  envío real apagado en Ajustes + automática → no envía nada
   ▼
db::pending_remision: registros sin respuesta definitiva, por empresa y en orden de inserción
   │  para cada uno:
   ├─ package: XML de alta en <datos>/remision/<factura>-alta.xml (se reusa) o la anulación exportada
   │    └─ db::remision_incidencia → copia del XML con Incidencia=S (verifactu::with_incidencia)
   ├─ send: XML igual al exportado, no aceptado antes, TiempoEsperaEnvio cumplido
   │    └─ verifactu_submit::submit ──▶ sidecar ──▶ AEAT
   ├─ guarda la respuesta en verifactu_submissions (también transport_error)
   └─ evento remision_attempted (+ remision_incidencia si falló antes de llegar a la AEAT)
```

| Situación | Qué pasa |
|---|---|
| Aceptado, con errores o rechazado | Respuesta definitiva: el registro sale de la cola. |
| `transport_error` («sin confirmar») | La empresa se para en ese registro; se reintenta en la siguiente vuelta. |
| La AEAT pidió esperar (`TiempoEsperaEnvio`) | No cuenta como intento; `next_attempt_at` dice cuándo. |
| Falla el sidecar o el certificado | Se para toda la vuelta; queda la prueba `remision_incidencia` del registro y de las empresas que no se pudieron intentar. |
| Rechazo por configuración (`aeat_calls_disabled`, producción sin permiso) | No es incidencia. |

- Quién la mueve: la interfaz (`src/useVerifactu.ts`) al abrir la app, al emitir o anular, cada hora (`RETRY_MS`) y al acabar la espera de la AEAT. Solo mientras la app está abierta. En modo de contraseña `session` (el de por defecto), las vueltas automáticas solo envían tras una comprobación previa correcta en la sesión actual (`confirmedPassword`); hasta entonces solo actualizan el estado. En modo `env` envían siempre.
- `Incidencia=S` (Orden HAC/1177/2024, art. 16.4): solo cuando hay prueba de un fallo técnico propio o de la cola parada de esa empresa. La copia cambia la Cabecera, no el registro ni su huella. Detalle de la decisión en [`designs/PROPUESTA_T9_T10_2026-11-29.md`](designs/PROPUESTA_T9_T10_2026-11-29.md).
- Un XML ya aceptado no se reenvía (`xml_already_accepted_by_aeat` e índice único en `verifactu_submissions`).

## Cadena de auditoría

Dos cadenas, las dos solo-añadir:

| Cadena | Tabla | Eslabón |
|---|---|---|
| Fiscal, por empresa | `fiscal_records` | `fiscal_hash` y `previous_fiscal_hash` (huella oficial AEAT). |
| Auditoría, global | `audit_events` | `hash = chain_hash()` del evento (`services/audit.rs`) con `previous_hash` del último, en orden de `rowid`. |

- `db::write_tx` (`src-tauri/src/db/mod.rs`) abre la transacción `IMMEDIATE`: toma el bloqueo de escritura al empezar, así leer el último hash e insertar no se cruza con otra instancia de la app.
- `insert_audit_event` y `operational_audit` (`src-tauri/src/db/payments.rs`) exigen transacción abierta y rechazan el evento si su `previous_hash` ya no es el último: `audit_chain_moved`. Lo mismo hace `insert_anulacion_record_tx` con la cadena fiscal: `fiscal_chain_moved`. El cambio auditado y su evento se confirman juntos o ninguno.
- `db::audited_file_export` escribe el fichero y registra su evento en una transacción; si no se confirma, borra el fichero.
- Triggers que abortan `UPDATE` y `DELETE`: `audit_events` (migración 001), `fiscal_records` (002) y `anulacion_outcomes` (017).
- `fiscal_chain_verify` (`src-tauri/src/services/fiscal_chain.rs`) recalcula huellas y enlaces de las dos cadenas y avisa si falta el XML de una anulación.

## Migraciones

Ficheros en `src-tauri/src/db/migrations/`, listados en `migrations()` de `src-tauri/src/db/mod.rs`.

| Nº | Fichero | Qué añade |
|---|---|---|
| 001 | `001_initial.sql` | Empresas, clientes, facturas, líneas, secuencias, `audit_events` con triggers. |
| 002 | `002_fiscal_records.sql` | `fiscal_records` con triggers. |
| 003 | `003_rectification_metadata.sql` | Causa y método de rectificación. |
| 004 | `004_next_mvp.sql` | Índices de listados. |
| 005 | `005_invoice_series_config.sql` | Series configurables. |
| 006 | `006_invoice_line_discounts.sql` | Descuento por línea. |
| 007 | `007_app_settings.sql` | Ajustes. |
| 008 | `008_products_catalog.sql` | Catálogo de productos. |
| 009 | `009_verifactu_submissions.sql` | Respuestas de la AEAT. |
| 010 | `010_commercial_documents.sql` | Presupuestos, proformas y albaranes. |
| 011 | `011_recurring_invoices.sql` | Plantillas recurrentes y periodos. |
| 012 | `012_r2_documentos_cobros_logo.sql` | Observaciones, recapitulativas, precio pendiente, cobros, vencimiento, series comerciales, logo. |
| 013 | `013_num_serie.sql` | `NumSerieFactura` guardado al emitir. |
| 014 | `014_cliente_id_otro.sql` | Cliente extranjero (`IDOtro`). |
| 015 | `015_desglose_lineas.sql` | Calificación por línea y recargo de equivalencia. |
| 016 | `016_instantanea_partes.sql` | Emisor y destinatario congelados en la factura. |
| 017 | `017_estado_envio.sql` | Detalle de cada envío y `anulacion_outcomes`. |

- Cómo se aplican: al abrir la base (`db::open_database`), `apply_migrations` crea `schema_migrations` y ejecuta en orden las que no constan.
- Remapeo 14 → 17: `estado_envio` nació como 14 en otra rama. Una base que la tenga registrada como 14 se renumera a 17 antes del bucle, para que se aplique la 14 real (`cliente_id_otro`).
- Regla: **nunca editar una migración publicada**. Las bases de los usuarios ya la tienen aplicada y no se volvería a ejecutar.
- Añadir una: fichero `NNN_nombre.sql` con el número siguiente, solo cambios aditivos (`ALTER TABLE … ADD COLUMN`, `CREATE … IF NOT EXISTS`); entrada al final de `migrations()`; test en `src-tauri/src/db/tests.rs`. Un test exige números crecientes sin repetir. Una copia con una versión mayor que la última conocida no se restaura (`backup_newer_than_app`).

## Carpeta de datos

`db::app_data_dir` es el único sitio que la resuelve: `CUMPLEFACTURA_DATA_DIR` si está definida y no vacía; si no, la de Tauri (`%APPDATA%\es.saizaragon.cumplefactura` en Windows, el `identifier` de `src-tauri/tauri.conf.json`). La prueba de escritorio la usa para no tocar la base real.

| Dentro | Qué es |
|---|---|
| `cumplefactura.sqlite3` | La base. |
| `registros/<año>/` | XML archivados de cada registro, tal como se generaron (RD 1007/2023 art. 8.2.c). Nunca se sobrescriben: un reintento usa `-2`, `-3`… |
| `remision/` | XML que genera la cola y sus copias con `Incidencia=S`. |
| `certs/` | Vault de certificados del sidecar (o `CUMPLEFACTURA_CERT_VAULT_DIR`). |
| `logos/` | Logos de empresa para el PDF. |
| `backups/` | Copias previas a cada restauración. |
| `exports/` | Exportaciones por defecto solo si la carpeta de datos está redirigida o no hay carpeta de documentos. |

## Copia y restauración

- `backup_export`: `VACUUM INTO` a un fichero nuevo y copia de `registros/` en `<copia>-registros/` (`db::backup_xml_archive`). Evento `backup_exported`, identificado por el SHA-256 de la copia.
- `backup_restore` sin `confirm`: solo valida (SQLite íntegra, de CumpleFactura y no más nueva que la app).
- `backup_restore` con `confirm` (`db::restore_database`, `src-tauri/src/db/backup.rs`), en este orden:
  1. copia previa de la base actual en `backups/antes-de-restaurar-<fecha>.sqlite3`, con sus XML;
  2. trae los XML archivados de la copia que falten aquí, sin pisar ninguno;
  3. cierra la conexión, sustituye el fichero, lo reabre y migra;
  4. verifica la cadena fiscal y la de auditoría;
  5. si 3 o 4 fallan, vuelve a la copia previa (`rolled_back`).
- Después se registra `backup_restored` o `backup_restore_rolled_back` en la base que queda activa. Si ese evento falla, el error dice el estado y dónde está la copia previa.

## Reloj único local (T10)

Una sola fuente de hora: la local del equipo (`chrono::Local` en Rust, hora local en la interfaz), sin zonas fijas. Vale para `FechaHoraHusoGenRegistro` (`verifactu::generated_at_now`, con desfase, p. ej. `+01:00`), la fecha de expedición, los borradores y las recurrentes. Un registro nuevo nunca puede ser anterior a la cabeza de la cadena (`verifactu::check_generated_at_after`): en el cambio de hora de octubre la app pide esperar en lugar de encadenar mal. El equipo debe tener bien la zona y la hora. Decisión y base legal: sección «Huso horario» de [`legal/REQUISITOS_SIF.md`](legal/REQUISITOS_SIF.md).

## Gate regulatorio

`npm run validate:regulatory` ejecuta `tools/run-regulatory-gate.ps1`. Cada paso deja su registro en `tests/regulatory/evidence/` y el resumen en `latest-regulatory-gate.json/md`. Ningún paso llama a la AEAT.

| # | Paso | Qué prueba |
|---|---|---|
| 1 | `cargo_fmt_check` | Formato de los tres crates del workspace. |
| 2 | `cargo_test` | Tests de app, sidecar y contrato: numeración, huellas, cadena, append-only, migraciones, cola, copias, XML byte a byte. |
| 3 | `sidecar_build` | El sidecar compila en release (`target/release/`). |
| 4 | `sidecar_smoke` | El binario real: handshake, HMAC, falla cerrado sin `--allow-aeat`, bloqueo de producción y salida al cerrar stdin (`tools/verify-sidecar-smoke.mjs`). |
| 5 | `npm_build` | TypeScript y build de Vite. |
| 6 | `ui_contract` | Cada `invoke` de la interfaz existe en `src-tauri/src/lib.rs`, y los textos y límites del flujo fiscal están (`tools/verify-ui-contract.mjs`). |
| 7 | `core_e2e` | Núcleo Rust real con SQLite en memoria hasta XML válido contra XSD, PDF y exportación registrada (`tools/verify-core-e2e.ps1`). |
| 8 | `browser_smoke` | El recorrido completo renderizado en Chromium con `invoke` simulado (`tools/verify-browser-smoke.mjs`). |
| 9 | `secret_scan` | Ningún secreto en ficheros versionados; evidencia sin valores (`tools/verify-secret-scan.mjs`). |
| 10 | `external_acceptance` | Manifiesto externo de aceptación con hashes; sin él, `not_provided` (`tools/verify-external-acceptance-evidence.mjs`). |
| 11 | `evidence_matrix` | Cada fila de `REGULATORY_EVIDENCE_MATRIX.md` tiene fuente, evidencia ejecutable con rutas que existen y límite (`tools/verify-regulatory-evidence.mjs`). |
| 12 | `verifactu_xsd_fixture` | El XML de ejemplo de `tests/regulatory/fixtures/` valida contra el XSD local. |
| 13 | `tauri_build` | Ejecutable release de la app con el sidecar. |
| 14 | `tauri_desktop_e2e` | La app real por WebDriver con una carpeta de datos temporal; acaba en una comprobación previa del sidecar (`tools/verify-tauri-desktop-e2e.mjs`). Sola (`npm run validate:tauri-desktop-e2e`) solo comprueba prerequisitos (preflight); el gate la ejecuta real con `CUMPLEFACTURA_TAURI_DESKTOP_E2E_REAL=1`. |
| 15 | `external_readiness` | Qué falta para un envío real (binario, smoke, certificado, permiso, aceptación); `blocked` es lo normal (`tools/verify-external-readiness.mjs`). |
| 16 | `evidence_ledger` | SHA-256 de fuentes normativas, artefactos, evidencias y registros del gate (`tools/verify-evidence-ledger.mjs`). |

Con `-SkipTauriBuild` se saltan los pasos 13 y 14. El gate escribe en `tests/regulatory/evidence/` y la prueba de escritorio arranca la app: no se ejecuta en revisiones de documentación.
