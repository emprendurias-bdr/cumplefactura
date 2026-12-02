# Revisión tras la limpieza de código (R1–R6)

- **Estado:** revisada con EGM (informes en `docs/designs/egm-2026-11-30-revision-post-limpieza/`). Falta el OK de Bilel y Dabiz.
- **Escrita:** 30/11/2026. Revisada el 01/12/2026.
- **Base:** `cf/rc` @ `7764f52`.

## Glosario

- **Limpieza:** simplificación de código fusionada el 30/11 en siete lotes (0, F, A, B, C, D y E; PR #31–#37).
- **Golden:** tests de bytes de `src-tauri/src/golden.rs`. Comparan la salida contra valores fijados en el propio fichero (lista `EVENTOS`) y contra los ficheros de `src-tauri/src/testdata/golden/`. Un valor solo cambia por una decisión expresa de Ricardo (`golden.rs:15-23`).
- **Gate:** `npm run validate:regulatory`, con 16 pasos. «16/16» significa que pasan todos.
- **Huella:** hash encadenado del registro VERI*FACTU.
- **Cadena de auditoría:** tabla `audit_events`, de solo inserción. Cada fila guarda el hash de la anterior.
- **EGM:** método de revisión con revisores sin contexto (Elephant-Goldfish).
- **Bilel y Dabiz:** dan el visto bueno a los cambios sustanciales (`C:\07 DESARROLLO\CLAUDE.md`).
- **RRSIF:** Reglamento de sistemas informáticos de facturación (RD 1007/2023).
- **H3:** homologación con la AEAT de pruebas.
- **H5:** firma de la declaración responsable.
- **PR #26:** `cf/rc` → rama candidata. Sigue en borrador.
- **«tarea X»:** tareas del backlog GA, por ejemplo «tarea S4», la cola de remisión. No confundir con las calificaciones de la AEAT (S1, S2, E1–E6, N1, N2), que aquí se escriben siempre como «calificación X».

## Decisiones de Ricardo

| Fecha | Decisión |
|---|---|
| 01/12 | R3: aprobado el cambio de dos `entity_id` en `EVENTOS` |
| 01/12 | R6: un tipo de producto desconocido es un error |
| 01/12 | R5: la fila 11 de `docs/legal/REQUISITOS_SIF.md` se propone como «parcial» |
| 01/12 | R5: el texto legal literal es el entregable del PR de R5, no de esta nota |
| 01/12 | R2: columna nueva `calificacion` y `tipo_operacion` en el vocabulario de ContaPro. Aprobado el cambio de `testdata/golden/libro_expedidas.csv` |
| 01/12 | EGM: se ejecuta su protocolo con revisores sin contexto |

## De dónde sale cada lote

Al cerrar la limpieza quedaron tres cambios de texto y cinco preguntas abiertas. Seis investigadores de solo lectura y cinco verificadores los contrastaron con el código, el historial y `C:\03 LEGISLACION`.

| Entrada | Resultado |
|---|---|
| Prefijo `database error:` en 7 confirmaciones (commits de transacción) | R1 (problema 2) |
| Texto genérico «target file already exists» | R1 (problema 1). La causa real es la ruta reutilizada |
| `homolog-verifactu.mjs --help` | Descartado: verificado sin efectos (`tools/homolog-verifactu.mjs:33-37` sale antes de cualquier E/S) |
| Tipo de producto desconocido → «Servicio» | R6 |
| `REQUISITOS_SIF.md` fila 11 | R5 |
| Libro: exento y no sujeto en una fila | R2 |
| Eventos de copia guardan la ruta | Falso para la copia (guarda el SHA-256). Cierto para CSV, auditoría y libro → R3 |
| Redondeo del PDF comercial | R4 |

## Problemas

1. **Exportar dos veces seguidas falla.**
   - La ruta de cada exportación vive en el estado de React (`src/useCumpleFactura.ts:154`, `:183`). Se calcula al cargar o al cambiar de carpeta (`src/lib/format.ts:390-403`) y se reutiliza.
   - Rust nunca sobrescribe (`src-tauri/src/services/export.rs:119-123`). Por eso el segundo PDF, XML, anulación, JSON, CSV, auditoría o copia choca con `target file already exists`, en inglés y sin indicar qué hacer.
   - Pasa también con una ruta elegida a mano que ya existe. Reintentar no sirve: la ruta no cambia.
   - La marca de tiempo solo tiene segundos (`format.ts:355-357`), así que dos tomas en el mismo segundo repiten nombre.
   - El libro no está afectado: abre el diálogo de guardar en cada exportación (`src/useExports.ts:70-86`).
2. **Los errores de base de datos salen en inglés.**
   - `db_error` (`src-tauri/src/db/mod.rs:330-332`) devuelve `database error: …`. No es un código `codigo:detalle` (`src/lib/tauri.ts:30-33`).
   - `errorText` lo enseña tal cual porque es corto y no lleva guion bajo (`src/i18n/es.ts:1042`).
   - Afecta a las 110 líneas con `map_err(db_error)` de 12 ficheros (`git grep -c "map_err(db_error)" -- src-tauri/src`).
3. **El libro de expedidas mezcla calificaciones.**
   - Agrupa solo por tipo de IVA, recargo e IRPF (`src-tauri/src/services/libro_registro.rs:105-111`).
   - Toda línea con calificación distinta de S1 va al 0 % (`src-tauri/src/domain/tax.rs:151-156`), así que S2, E1–E6, N1, N2 y S1 al 0 % caen en una sola fila.
   - `tipo_operacion` es siempre `venta_nacional` (`libro_registro.rs:157`).
   - El XML VERI*FACTU sí separa por calificación (`src-tauri/src/services/verifactu.rs:575-582`).
   - El consumidor declarado del CSV es el importador de ContaPro (`libro_registro.rs:3-6`). Distingue `venta_nacional`, `venta_intra`, `exportacion` y `venta_exenta_int`, y los lleva a casillas distintas del modelo 303 (`apps/contapro/src/lib/contabilidad/import.ts:20`; `apps/contapro/src/lib/contabilidad/__tests__/mod303-calc-explicit-contract.test.ts:66-69`). Hoy todo le llega como venta nacional.
4. **Rutas en claro en la cadena de auditoría.**
   - `csv_exported`, `fiscal_audit_exported` y `libro_expedidas_exported` guardan la ruta completa como `entity_id` (`src-tauri/src/commands/fiscal.rs:209`, `:255`; `src-tauri/src/commands/libros.rs:58`). La ruta lleva nombres de carpeta y de fichero personales, y queda para siempre en una tabla de solo inserción.
   - La copia ya usa el SHA-256 del fichero (`commands/fiscal.rs:87-90`).
   - El evento del libro lo creó el lote F de la limpieza (commit `8b709db`, 30/11/2026). No está en ninguna versión publicada.
   - En los tres casos el payload también lleva `target_path`. Solo se guarda su SHA-256 (`src-tauri/src/db/fiscal.rs:119-133`), pero es un hash sin sal de un texto predecible.
5. **El PDF de presupuesto, proforma y albarán no cuadra.**
   - La fila «IVA» suma las cuotas de cada línea redondeadas por separado (`src-tauri/src/services/pdf.rs:243-255`, `build_line`).
   - El total guardado calcula la cuota sobre la base de cada grupo (`src-tauri/src/db/commercial_documents.rs:926-937`, `build_lines`).
   - Ejemplo: dos líneas de 1 × 15,00 € con un 10 % de descuento, un 21 % de IVA y un 15 % de IRPF. El PDF muestra «IVA 21 % 5,68 €» y «Total 28,61 €». El total sale bien porque se lee de `total_cents` (`pdf.rs:273-276`), pero la fila de IVA debería decir 5,67 €. El descuadre llega a medio céntimo por línea.
6. **`docs/legal/REQUISITOS_SIF.md` está desfasada.**
   - La fila 11 dice que el envío es manual y cita código que ya no existe (`REQUISITOS_SIF.md:37`). Desde la tarea S4 hay una cola automática (`src-tauri/src/services/remision.rs:1-33`).
   - La fila 12 (`:38`) y el párrafo «Modalidad» (`:19`) dicen lo mismo.
   - Otras filas están superadas por tareas cerradas. Las identifica la lista de R5.
   - En la matriz, solo `REGULATORY_EVIDENCE_MATRIX.md:90` (tareas N2 y L2) puede estar desfasada, y `:73` si cambia la fila 11. La `:68` habla de la frontera mTLS de `tools/homolog-verifactu.mjs`, y la `:89` ya describe la cola.
7. **Un tipo de producto desconocido se lee como «Servicio»** (`src-tauri/src/db/products.rs:66-70`).
   - Los demás enums guardados se leen con `stored_enum`, que da error (`src-tauri/src/db/invoices.rs:915-920`). Hoy hay dos tipos: `Service` y `Product`.
   - El tipo no tiene efecto fiscal, pero una base dañada queda oculta. Si se guarda el producto, se pierde el valor original.

## Objetivos

- **R1:** que una exportación no falle por reutilizar una ruta ya usada, y que «fichero ya existe» salga en español.
- **R1:** que los errores de base de datos salgan en español, con el detalle técnico.
- **R2:** una fila del libro por (tipo de IVA, recargo, IRPF y calificación); `tipo_operacion` en el vocabulario de ContaPro y la calificación de la AEAT en su propia columna.
- **R3:** ningún evento nuevo de exportación guarda la ruta en claro en `entity_id`. El del libro tampoco en el payload.
- **R4:** las filas de IVA del PDF comercial suman lo mismo que el total guardado.
- **R5:** un PR con el texto propuesto para `REQUISITOS_SIF.md` y la matriz. Los estados los valida Ricardo.
- **R6:** un tipo desconocido da error, sin dejar a la vista el catálogo de otra empresa.

## Fuera de alcance

- **R1:**
  - Los otros textos de Rust que salen en inglés: `export write error` y `export directory error` (`src-tauri/src/services/export.rs:115`, `:125`), y `file read error` (`src-tauri/src/commands/fiscal.rs:750`).
  - La comprobación de existencia y la escritura no son atómicas (`export.rs:119-128`). Dentro de la app las llamadas van en serie por `state.lock()` (`commands/fiscal.rs:199`). Dos instancias de la app no están cubiertas. El patrón atómico `create_new` ya existe en `src-tauri/src/services/verifactu.rs:94-105`.
- **R2:** el importador de ContaPro (otro proyecto). Hoy importa solo la primera fila de cada factura, porque el índice único sobre el número trata el resto como «skipped». Además recalcula la cuota. Se anota en `MASTER_LOG.md`.
- **R3:**
  - Eventos ya escritos: no se pueden corregir sin romper la cadena.
  - `actor` (`USUARIO@EQUIPO` en claro), `fiscal_records.xml_path` absoluta y `companies.logo_path`. Se documentan en R5.
  - Quitar `target_path` de los payloads de CSV y auditoría: cambiaría más valores del golden.
- **R4:**
  - Los documentos comerciales guardados antes del 26/11/2026 (truncaban). Solo hay datos de desarrollo.
  - `build_lines` no ajusta la retención por grupo: con el cálculo agregado saldría 4,05 € y se guarda 4,06 € (`src-tauri/src/domain/invoice.rs:394-412`).
- **Otros:**
  - Si `ImporteTotal` del XML debe restar el IRPF. Se contrasta con la AEAT antes de H3.
  - `tools/homolog-verifactu.mjs --help`.

## Arquitectura propuesta

Seis lotes, cada uno con su PR en borrador contra `cf/rc`. R5 también va en un PR en borrador. Ninguno añade migraciones, dependencias, ni UPDATE sobre `fiscal_records` o `audit_events`.

- **R1:**
  - Un único ayudante del frontend, `takePath(key)`, entrega la ruta actual y la sustituye antes de llamar a Rust por una nueva en la misma carpeta, con marca de tiempo en milisegundos. Las 8 llamadas de exportación lo usan. Así un doble clic o un reintento tras un fallo ya llevan otra ruta.
  - Rust devuelve el código `target_file_exists`.
  - `db_error` pasa a devolver el código `database_error:<detalle>`, que el `errorText` actual ya muestra en español (`es.ts:1043`).
- **R2:**
  - `vat_treatment` entra en la agrupación.
  - Una columna nueva, `calificacion`, lleva el código de la AEAT.
  - `tipo_operacion` lleva el valor de ContaPro cuando la equivalencia es exacta, y queda vacío si no hay equivalente.
- **R3:**
  - Los escritores de CSV y auditoría devuelven el SHA-256 de los bytes que escriben, como ya hace el PDF comercial (`pdf.rs:58-65`). Ese SHA es el `entity_id`.
  - El payload del libro deja de llevar la ruta.
  - Los comandos de CSV y auditoría delegan en funciones que reciben `&Connection`, como `export_libro_expedidas` (`commands/libros.rs:33`). El golden las llama en lugar de copiarlas.
- **R4:**
  - El PDF comercial usa `build_lines` sobre todas las líneas, la misma función que el total guardado.
  - `build_line` pasa a ser privada.
- **R5:** sección nueva en `REQUISITOS_SIF.md` con los cambios desde el 20/11, y textos propuestos para las filas 11 y 12 y el párrafo «Modalidad». Los estados nuevos se marcan como «propuesta».
- **R6:**
  - `stored_enum` pasa a `db/mod.rs` y lo usa `list_products`.
  - En el frontend, si `loadProducts` falla, vacía el catálogo y avisa sin impedir la carga de facturas.

## Alternativas consideradas

| Lote | Alternativa | Por qué no |
|---|---|---|
| R1 | Volver a los textos de antes («target PDF/XML/backup …») | El segundo intento sigue fallando |
| R1 | Renovar la ruta en el `onDone` de cada exportación | Llega tarde: un doble clic sale con la misma ruta, y tras un fallo la ruta no cambia. Además reparte la regla por 8 sitios |
| R1 | Calcular la ruta en Rust | Ajustes › Avanzado enseña la ruta exacta, y `audited_file_export` (`src-tauri/src/db/fiscal.rs:187-188`) y la copia (`src-tauri/src/db/mod.rs:275`) necesitan la ruta final antes de escribir. Habría que cambiar 8 comandos |
| R1 | Caso especial `raw.startsWith("database error:")` en `errorText` | Se salta la convención `codigo:detalle` que ya traduce `errorText` |
| R2 | Código de la AEAT dentro de `tipo_operacion` | Mezcla dos vocabularios en una columna, y ContaPro rechazaría también E5 y E2, que tienen equivalente exacto |
| R2 | Vocabulario de ContaPro aproximado (E3, E4 y E6 como `exportacion` o `venta_exenta_int`) | No hay comprobación de que esas casillas del 303 les correspondan. Una fila vacía y rechazada es mejor que una mal contabilizada |
| R3 | Guardar solo el nombre del fichero | Puede contener datos personales, como el nombre del cliente |
| R3 | Volver a leer el fichero para calcular el SHA | Lectura doble. Los escritores ya tienen los bytes en memoria |
| R3 | Dejarlo y documentar | El evento del libro no está publicado. Corregirlo ahora no exige tocar eventos ya escritos |
| R4 | Guardar las cuotas por línea en el documento comercial | Necesita migración |
| R4 | Quitar el desglose de IVA del PDF comercial | El cliente deja de ver la cuota por tipo |
| R5 | Reescribir `REQUISITOS_SIF.md` entera | Se pierde la evaluación fechada del 20/11, que es la referencia de la declaración responsable |
| R5 | Marcar las filas como «obsoleta, pendiente de revisión» | No da a Ricardo nada que validar |
| R5 | Dejar la fila 11 en «no» | Contradice el código (tarea S4) |
| R6 | CHECK en la tabla (migración 018) | Exige reconstruir la tabla en SQLite para un valor sin efecto fiscal |
| R6 | Mantener el valor por defecto silencioso | Oculta una base dañada. Rompe el criterio de `stored_enum`: un valor desconocido es un error de lectura |
| R6 | Leer fila a fila y avisar de las rechazadas | Cambia la respuesta de `list_products` (`Vec<Product>` → struct) y rompe el criterio todo-o-nada de `stored_enum`. Un catálogo parcial puede esconder un producto |

## Riesgos

| Lote | Riesgo | Mitigación | Riesgo aceptado |
|---|---|---|---|
| R1 | Cambia el comportamiento de la interfaz: tras exportar, la ruta de Ajustes › Avanzado es otra | Misma carpeta y mismo patrón de nombre | Una ruta elegida a mano se sustituye por el nombre por defecto tras usarse. Rust no la habría vuelto a aceptar |
| R1 | `database_error:` cambia el texto de unas 110 llamadas | `git grep "database error"` solo lo encuentra en `src-tauri/src/db/mod.rs:331` | — |
| R2 | ContaPro rechaza las filas con `tipo_operacion` vacío (calificaciones S2, E3, E4, E6, N1 y N2) | La calificación va en su columna. Se anota en `MASTER_LOG.md` | Hasta que ContaPro las admita, esas filas no se importan. Hoy se importan mal |
| R2 | Cambia el formato del CSV (columna nueva) | ContaPro ignora las columnas que no conoce (`libro_registro.rs:6`). `estado` sigue la última | Cambio del golden aprobado |
| R3 | El golden cambia | Solo los dos `entity_id` de `EVENTOS` (`golden.rs:1160`, `:1167`) | Aprobado |
| R3 | `auditoria.json` lleva la hora de generación, así que su SHA cambia en cada ejecución | La marca del golden se calcula al ejecutar, como `copia_sha` (`golden.rs:796-800`) | — |
| R3 | CSV y auditoría siguen llevando la ruta en el payload | Solo se guarda su hash | Riesgo de confirmar una ruta por fuerza bruta |
| R4 | El PDF de un documento ya enviado cambia de bytes al volver a exportarlo | El SHA anterior solo queda en un evento de auditoría y no se compara con nada | Documentos anteriores al 26/11 |
| R5 | Un estado nuevo puede leerse como afirmación de cumplimiento | Cada estado lleva «propuesta 30/11, validar Ricardo», y hay una nota «no es asesoramiento jurídico» | — |
| R6 | Una fila dañada vacía todo el catálogo de la empresa | Aviso con el error. El catálogo vacío evita usar el de otra empresa (`selectCompany`, `src/useCumpleFactura.ts:267-273`) | Una versión antigua que abra una base escrita por otra más nueva con un tercer tipo no podrá listar productos. La restauración ya rechaza copias más nuevas |

## Detailed Implementation Plan

### Orden y fusión

1. En paralelo: R1, R2 y R4.
2. R3 sale de `cf/rc` cuando R2 esté fusionado. Los dos tocan `src-tauri/src/commands/libros.rs` y `src-tauri/src/services/libro_registro.rs` (test).
3. R6 sale de `cf/rc` cuando R1 esté fusionado. Los dos tocan `src/useCumpleFactura.ts` y `src-tauri/src/db/tests.rs`.
4. R5, al final.

Cada lote se hace en su propio worktree desde `cf/rc`, con `CARGO_TARGET_DIR` propio y un PR en borrador. Claude fusiona en serie en `cf/rc` solo con el OK de Ricardo en cada PR. Cada lote deja el repositorio compilando y con todos los tests en verde.

Los números de línea son pistas sobre `7764f52`. La referencia es el nombre de la función.

### R1 — Rutas de exportación y errores en español

Ficheros:

- `src-tauri/src/services/export.rs`
- `src-tauri/src/db/mod.rs`
- `src-tauri/src/db/tests.rs`
- `src-tauri/src/commands/commercial_documents.rs`
- `src/lib/format.ts`
- `src/useCumpleFactura.ts`
- `src/useExports.ts`
- `src/useDocuments.ts`
- `src/useVerifactu.ts`
- `src/i18n/es.ts`
- `tests/ui/status-i18n.test.mjs`
- `tests/ui/shared-helpers.test.mjs`

Pasos:

1. `export.rs`, en `new_target`: `return Err("target_file_exists".to_string());`.
2. `commercial_documents.rs`, en `commercial_document_pdf`: el `map_err` del escritor deja pasar ese código sin envolver: `.map_err(|err| if err == "target_file_exists" { err } else { format!("io_error:{err}") })`.
3. `db/mod.rs`, en `db_error`: `format!("database_error:{err}")`. Comentario: «código estable: `errorText` lo enseña como error genérico con detalle».
4. `es.ts`, en `ERRORS`, junto a `archived_xml_exists`:
   `target_file_exists: "Ya hay un fichero con ese nombre y CumpleFactura nunca lo sobrescribe. Elige otro nombre o vuelve a exportar.",`.
   No se añade `database_error`: sin entrada en `ERRORS`, cae en la última línea de `errorText` (genérico + detalle).
5. `format.ts`:
   - `timestamp()` pasa a `.slice(0, 17)`, con milisegundos.
   - Nueva función `export function parentDir(path: string)`: devuelve `path.replace(/[\\/][^\\/]*$/, "")`, o `""` si no hay separador.
   - Nueva función `export function renewedPath(used: string, key: PathKey)`: devuelve `exportPaths(parentDir(used))[key]`. Comentario: «misma carpeta, nombre nuevo; con `used` sin carpeta, igual que antes de elegir carpeta».
6. `useCumpleFactura.ts`, junto a `setPath`:
   - `const pathsRef = useRef(paths); pathsRef.current = paths;`.
   - Función `takePath(key: PathKey)`:
     - lee `used = pathsRef.current[key]`;
     - calcula `next = renewedPath(used, key)`;
     - hace `pathsRef.current = { ...pathsRef.current, [key]: next }` y `setPath(key, next)`;
     - devuelve `used`.
   - Comentario de una línea: «Rust nunca sobrescribe: cada exportación se lleva su ruta y deja otra nueva, también si falla».
   - `takePath` se añade al objeto devuelto y a la llamada a `useExports`.
7. `useExports.ts`:
   - `Deps` gana `takePath: (key: PathKey) => string`.
   - En `exportBackup`, `exportPdf`, `exportJson`, `exportCsv` y `exportFiscalAudit`, `targetPath: paths.X` pasa a `targetPath: takePath("X")`, dentro de la llamada a `invoke`.
8. `useDocuments.ts`, en `savePdf`: `targetPath: m.takePath("pdf")`.
9. `useVerifactu.ts`:
   - `exportXml`: `targetPath: m.takePath("xml")`.
   - `exportCancelXml`: `targetPath: m.takePath("cancelXml")`.

Tests:

- `db/tests.rs`, en el test de copia existente: una segunda `backup_database` a la misma ruta devuelve `Err("target_file_exists".to_string())`.
- `tests/ui/status-i18n.test.mjs`:
  - `errorText("target_file_exists")` devuelve el texto nuevo;
  - `errorText("database_error:database is locked")` empieza por `t("error.generico")` y contiene «database is locked».
- `tests/ui/shared-helpers.test.mjs`:
  - `parentDir("C:\\a\\b.pdf") === "C:\\a"` y `parentDir("b.pdf") === ""`;
  - `renewedPath("C:\\a\\x.pdf", "pdf")` empieza por `"C:\\a\\cumplefactura-factura-"` y termina en `.pdf`;
  - dos llamadas a `exportPaths("C:\\a").pdf` separadas por una espera activa (`const t0 = Date.now(); while (Date.now() === t0) {}`) son distintas.
- En local, porque el CI no lo ejecuta: `npm run validate:browser-smoke`.
- A mano, en la app de escritorio:
  - exportar dos PDF seguidos de la misma factura;
  - hacer doble clic en «PDF»;
  - elegir con «Elegir…» una ruta que ya existe, exportar (debe salir el texto nuevo) y reintentar (debe guardarse).

### R2 — Libro por calificación

Ficheros:

- `src-tauri/src/services/libro_registro.rs`
- `src-tauri/src/commands/libros.rs`
- `src-tauri/src/testdata/golden/libro_expedidas.csv`
- `src/i18n/es.ts`
- `MODULE_CONTRACT.md`

Pasos:

1. Comentario de cabecera (`libro_registro.rs:3-6`). Pasa a decir:
   - «Una fila por factura, tipo impositivo y calificación (art. 63.4 RIVA: varios asientos correlativos si la factura lleva varios tipos; el apartado 5 está suprimido)».
   - «`tipo_operacion` usa el vocabulario de ContaPro solo cuando la equivalencia es exacta; la calificación de la AEAT va en `calificacion`».
2. `HEADER`: añadir `;calificacion` justo después de `tipo_operacion`. `estado` sigue siendo la última columna cuando se pide.
3. Nueva función privada:
   ```rust
   /// Valor de ContaPro solo con equivalencia exacta (casillas distintas del 303); si no, vacío.
   fn tipo_operacion(calificacion: &str) -> &'static str {
       match calificacion {
           "S1" => "venta_nacional",
           "E1" => "venta_exenta_int",
           "E2" => "exportacion",
           "E5" => "venta_intra",
           _ => "",
       }
   }
   ```
4. `group_rows`:
   - Devuelve `Vec<(String, [i64; 7])>`.
   - SQL: `SELECT tax_rate_basis_points, surcharge_rate_basis_points, withholding_rate_basis_points, vat_treatment, SUM(taxable_base_cents), SUM(tax_cents), SUM(surcharge_cents), SUM(withholding_cents) FROM invoice_lines WHERE invoice_id = ?1 GROUP BY 1, 2, 3, 4 ORDER BY 1 DESC, 2 DESC, 3, 4`.
   - Closure: `Ok((row.get::<_, String>(3)?, [row.get(0)?, row.get(1)?, row.get(2)?, sign * row.get::<_, i64>(4)?, sign * row.get::<_, i64>(5)?, sign * row.get::<_, i64>(6)?, sign * row.get::<_, i64>(7)?]))`.
   - El comentario de encima añade «y calificación, como el desglose del XML».
5. Fila de una anulada: `vec![("S1".to_string(), [0; 7])]`.
6. Bucle: `for (calificacion, [iva_bp, recargo_bp, irpf_bp, base, cuota, recargo, retencion]) in lines`. En el `format!`, el literal final `;venta_nacional` pasa a `;{};{}`, con los argumentos `tipo_operacion(&calificacion)` y `calificacion`.
7. `commands/libros.rs`, nota de `ExportResult`: «(una por tipo impositivo y calificación)».
8. `es.ts`, en `libro.ayuda` y `libro.ayudaAnuladas`: «Una fila por factura, tipo de IVA y calificación.» El resto del texto se mantiene.
9. `MODULE_CONTRACT.md:50`: «una fila por tipo impositivo y calificación».
10. Golden `libro_expedidas.csv`: la cabecera gana `;calificacion` y cada fila gana `;S1`. Los importes no cambian. `golden.rs` (test `csv_libro_expedidas_iva_general_y_recargo`) sigue dando `(1, 2, 0)`.

Tests existentes que cambian (solo el texto esperado):

- `libro_expedidas_matches_reference_csv`: cada fila esperada termina en `;venta_nacional;S1`.
- `include_void_lists_voided_invoice_at_zero`:
  - `ends_with(";tipo_operacion;calificacion;estado")`;
  - la fila anulada termina en `;venta_nacional;S1;ANULADA`.
- `period_total`: sin cambios. Parte por `;venta_nacional` y solo se usa con datos S1.

Tests nuevos (comparan las filas exactas, sin `period_total`):

1. `one_row_per_vat_treatment`:
   - Semilla por SQL. Llamar a `seed(&conn)` y añadir la factura `q1` (`'co'`, `'cu'`, 2026, serie `'A'`, número 6, `Complete`, `Issued`, fecha `2026-10-01T10:00:00+02:00`, base 60000, IVA 2100, total 62100).
   - Seis líneas de base 10000, con la columna `vat_treatment`, porque la semilla SQL no pasa por la validación de tipos:
     - S1 al 21 % (IVA 2100);
     - S1 al 0 %;
     - E1, E5, N2 y S2 al 0 %.
   - Periodo de octubre. Filas esperadas, en este orden:
     - S1 al 21 %: `…;100,00;21,00;21,00;…;venta_nacional;S1`;
     - E1: `…;venta_exenta_int;E1`;
     - E5: `…;venta_intra;E5`;
     - N2: `…;;N2`;
     - S1 al 0 %: `…;venta_nacional;S1`;
     - S2: `…;;S2`.
   - `resumen.filas == 6`.
2. `substitution_of_e5_keeps_calificacion`:
   - Sobre `seed`, la factura `e5` (serie `'A'`, número 7, `Issued`, `2026-11-02`, base 10000, IVA 0) con una línea E5 de base 10000.
   - Su rectificativa por sustitución `e5s` (`Rectifying`, `rectifies_invoice_id = 'e5'`, método `'S'`, `2026-11-20`, base 8000) con una línea E5 de base 8000.
   - En el periodo de noviembre, las filas de `e5s` son `…;-100,00;0,00;0,00;…;venta_intra;E5` y `…;80,00;0,00;0,00;…;venta_intra;E5`.

### R3 — SHA-256 en lugar de la ruta

Ficheros:

- `src-tauri/src/services/export.rs`
- `src-tauri/src/commands/fiscal.rs`
- `src-tauri/src/commands/libros.rs`
- `src-tauri/src/golden.rs`

Pasos:

1. `export.rs`:
   - `write_invoice_csv` y `write_fiscal_audit_json` pasan a devolver `Result<String, String>`.
   - Calculan `fiscal_contract::sha256_hex(bytes)` sobre los bytes que escriben y lo devuelven tras `write_new_file`.
   - Comentario: «el SHA identifica el fichero en la auditoría sin guardar su ruta».
2. `commands/fiscal.rs`:
   - Extraer el cuerpo de `invoice_export_csv` a `pub(crate) fn export_invoice_csv(conn: &Connection, filters: Option<InvoiceListFilters>, target_path: String) -> Result<ExportResult, String>`.
   - Extraer el de `fiscal_audit_export` a `pub(crate) fn export_fiscal_audit(conn: &Connection, filters: Option<InvoiceListFilters>, target_path: String) -> Result<ExportResult, String>`.
   - Cada comando queda en `require` + `state.lock()` + la llamada, como `libro_expedidas_export`.
   - En los dos closures de registro, `|tx, sha256|` y `db::audit_change(tx, "export", &sha256, …)`. El payload no cambia.
3. `commands/libros.rs`:
   - El closure de escritura pasa a `|| export::write_new_file(&target_path, &csv).map(|()| fiscal_contract::sha256_hex(csv.as_bytes()))`.
   - El de registro pasa a `|tx, sha256|`, con `audit_change(tx, "export", &sha256, "libro_expedidas_exported", …)`.
   - Se quita `"target_path"` del `json!` del payload.
4. `golden.rs`:
   - Sustituir los dos closures copiados (CSV y auditoría) por `crate::commands::fiscal::export_invoice_csv(&conn, None, path.clone())` y `export_fiscal_audit(&conn, None, path.clone())`.
   - Tras cada uno, `m.add("csv_sha", &fiscal_contract::sha256_hex(&std::fs::read(&path)…))`, y lo mismo con `"auditoria_sha"`.
   - En `EVENTOS`, solo en `entity_id`: `<ruta_csv>` → `<csv_sha>` y `<ruta_auditoria>` → `<auditoria_sha>`.
   - El comentario `//!` de acciones no fijadas (`golden.rs:29-39`) añade `libro_expedidas_exported` (lo cubre su test en `commands/libros.rs`).

Tests:

- `commands/libros.rs`, en `libro_export_leaves_an_audit_event`:
  - clonar `target_path` antes de llamar;
  - calcular `fiscal_contract::sha256_hex(&std::fs::read(&target)?)` antes de `remove_file`;
  - consultar `SELECT entity_id FROM audit_events WHERE action = 'libro_expedidas_exported'`;
  - comprobar que es igual al SHA y que no contiene la ruta.
- `commands/fiscal.rs`, tests nuevos `csv_export_audits_sha_not_path` y `fiscal_audit_export_audits_sha_not_path`. Llaman a las funciones extraídas con `crate::db::test_conn()` y una ruta en `std::env::temp_dir()`, y comprueban lo mismo.
- El golden sigue en verde. La salida fijada solo cambia en esos dos `entity_id`.

### R4 — PDF comercial con `build_lines`

Ficheros:

- `src-tauri/src/services/pdf.rs`
- `src-tauri/src/domain/invoice.rs`
- `src-tauri/src/db/commercial_documents.rs` (solo tests)

Pasos:

1. `pdf.rs`:
   - Importar `build_lines` en lugar de `build_line`.
   - En `commercial_sheet`:
     ```rust
     // Mismo cálculo que el total guardado: IVA sobre la base de cada grupo, no línea a línea.
     let rows = build_lines(data.document.lines.iter().map(|item| item.line.clone()).collect(), false)?
         .into_iter()
         // Un documento comercial nunca sale «pendiente de precio».
         .map(|built| Row::from(InvoicePdfLine { price_pending: false, ..built.into() }))
         .collect::<Vec<_>>();
     ```
   - El `false` es el mismo argumento que se pasaba a `build_line`, y la conversión `built.into()` no cambia.
2. `domain/invoice.rs`: `build_line` pasa de `pub(crate)` a privada. Su único uso es `build_lines`.

Test en `commercial_documents.rs`, junto a `pdfs_say_no_fiscal_value_and_carry_no_qr_or_hash`:

- Presupuesto con `line("A", 1, 1_500)` y `line("B", 1, 1_500)`: 10 % de descuento, 21 % de IVA y 15 % de IRPF.
- `header.tax_cents == 567` y `header.total_cents == 2_861`.
- El PDF contiene `(5,67 \200) Tj` y no contiene `(5,68 \200) Tj`. Debe fallar antes del cambio.

### R6 — Tipo de producto desconocido

Ficheros:

- `src-tauri/src/db/mod.rs`
- `src-tauri/src/db/invoices.rs`
- `src-tauri/src/db/products.rs`
- `src-tauri/src/db/tests.rs`
- `src/useCumpleFactura.ts`

Pasos:

1. Mover `stored_enum` de `invoices.rs` a `db/mod.rs`, junto a `query_all`, como `pub(crate)`. `invoices.rs` la sigue viendo con `use super::*`.
2. `products.rs`, en `list_products`: quitar `let kind: String`, el `match` y su comentario, y usar `kind: stored_enum(row.get(5)?)?,`.
3. `useCumpleFactura.ts`, en `loadProducts`:
   - Envolver el `invoke` en `try/catch`.
   - En el `catch`: `setProducts([])`, `setProduct(null)` y `toast(errorText(error), "err")`. El aviso es el genérico con detalle, porque el error llega como `database_error:…`.
   - No se relanza: así `refreshData` no lo convierte en `loadError`, y `selectCompany` (`void loadProducts`) no deja una promesa rechazada.
   - `productForm` no se toca. Tras `saveProduct`, si la recarga falla, el formulario conserva lo guardado y el catálogo queda vacío.
   - Comentario: «sin catálogo antes que el de otra empresa».
   - El `try/catch` no se amplía a más llamadas.

Tests en `db/tests.rs`:

- Nuevo test `unknown_product_kind_is_a_read_error`:
  - crear empresa y producto;
  - ejecutar `conn.execute("UPDATE products SET kind = 'Bogus'", [])`;
  - comprobar que `list_products` devuelve `Err` que empieza por `database_error:`.
- `upserts_and_lists_company_products`: añadir `assert!(matches!(rows[0].kind, crate::domain::product::ProductKind::Service))`.

### R5 — Documentación legal

Ficheros:

- `docs/legal/REQUISITOS_SIF.md`
- `REGULATORY_EVIDENCE_MATRIX.md`

El texto literal de cada fila es el entregable del PR, y Ricardo lo valida allí. Esta nota fija la estructura y las reglas:

1. Quitar el `</content>` suelto (`REQUISITOS_SIF.md:112`).
2. Nueva sección al final del fichero, después de «## Huso horario»: «## Cambios desde la evaluación del 20/11 (revisión técnica 30/11/2026)».
   - Columnas: `Fila | Estado 20/11 | Estado propuesto | Tarea que lo cambió | Evidencia (archivo:línea)`.
   - Filas, con la tarea que las cerró:
     - 3 y 4 → tarea N1;
     - 5 y 6 → tareas N2 y N3;
     - 7 → tarea S1;
     - 1 y 15 → tarea N4;
     - 11 y 12 → tarea S4;
     - 14 → tarea S3;
     - 17–21 → tarea D9;
     - 25 → tarea L2;
     - 26 → tarea X1;
     - 28 → tarea P2;
     - 29 → tarea G1.

     Los números son filas de la tabla «## Tabla» de `REQUISITOS_SIF.md`.
   - Cada fila de la sección tiene que poder comprobarse en el código. Si una no se puede, se queda sin estado propuesto y con «revisar».
   - Debajo de la tabla: «Estados marcados "propuesta 30/11, validar Ricardo"; no es asesoramiento jurídico».
   - Un párrafo «Datos personales» con: `actor` = `USUARIO@EQUIPO` en todos los eventos; `fiscal_records.xml_path` absoluta en la exportación de auditoría; `companies.logo_path` en claro; y las rutas ya guardadas por eventos anteriores a R3.
3. Fila 11, en la tabla original:
   - Estado: «parcial (propuesta 30/11, validar Ricardo)».
   - Evidencia, con su cita:
     - cola dentro del proceso (`src-tauri/src/services/remision.rs:1-33`);
     - momentos de salida: al abrir, tras emitir o anular, cada hora y al vencer `TiempoEsperaEnvio` (`src/useVerifactu.ts:104-125`);
     - solo con la app abierta;
     - envío real apagado y entorno de pruebas por defecto (`src-tauri/src/domain/settings.rs:13-16`);
     - en modo «session», espera a una comprobación previa en la sesión (`src/useVerifactu.ts:71-78`);
     - un registro por envío.
   - Última columna: «valorar si basta para el art. 16.1 RRSIF».
4. Fila 12:
   - Estado: «parcial (propuesta, validar)».
   - Evidencia:
     - reintento al menos cada hora (`src/useVerifactu.ts:112-114`);
     - número de pendientes (`src/shell/RemisionChip.tsx:38` y `:51`);
     - aviso de más de una hora (`RemisionChip.tsx:30`);
     - remisión en orden de cadena (`src-tauri/src/services/remision.rs:15-18`);
     - `Incidencia=S`;
     - solo con la app abierta.
5. Párrafo «Modalidad» (`:19`): sustituir la frase del envío manual por «Desde la tarea S4 la app remite automáticamente (fila 11), con los límites técnicos de esa fila. Si esa remisión cumple el art. 16.1 RRSIF es una valoración pendiente de Ricardo. Mientras no esté homologada ni declarada (fila 25, H5), la app no debe presentarse como VERI*FACTU».
6. Matriz:
   - `:90` actualiza las tareas N2 y L2 a su estado actual, en inglés, como el resto de la matriz.
   - `:73` se alinea con la fila 11 si su texto la cita.
   - `:68` y `:89` no se tocan.
7. `DECLARACION_RESPONSABLE_SIF.md` no se toca: queda para H5.

Fuera del PR, en el repositorio del workspace: una entrada en `C:\07 DESARROLLO\MASTER_LOG.md` sección 7 con este texto:

> «CumpleFactura → ContaPro: el importador de facturas emitidas (`apps/contapro/src/lib/contabilidad/import.ts`) importa solo la primera fila de cada factura (índice único sobre `numero`; el 23505 cuenta como "skipped") y recalcula la cuota. Desde R2, el libro de CumpleFactura deja `tipo_operacion` vacío para las calificaciones S2, E3, E4, E6, N1 y N2, y ContaPro las rechaza. Pendiente de decisión en ContaPro.»

Verificación de R5, en local porque el CI no la ejecuta: `npm run validate:evidence-matrix` y `npm run validate:evidence-ledger`.

### Verificación

- Por lote, desde la raíz del repositorio, con las mismas órdenes que `.github/workflows/ci.yml`:
  - `cargo fmt --all --check`
  - `cargo clippy --workspace --all-targets -- -D warnings`
  - `cargo test --workspace`
  - `npm run build`
  - `npm test`
  - `npm run validate:ui-contract`
  - `npm run validate:secret-scan`
- Golden: solo cambian los dos `entity_id` de R3 y `libro_expedidas.csv` de R2.
- Tras fusionar todo en `cf/rc`:
  - `npm run validate:regulatory` 16/16, con `tauri_desktop_e2e` en modo WebDriver real (sin `-SkipTauriBuild`). No envía nada a la AEAT.
  - La base real (`%APPDATA%\com.local.cumplefactura`) y `Documentos\CumpleFactura` no cambian.
  - El CI del PR #26 está en verde.
