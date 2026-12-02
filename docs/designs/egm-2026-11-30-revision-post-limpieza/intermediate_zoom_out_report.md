<!-- revisor: intermediate -->
# Revisión Zoom Out intermedia (etapa 8): arquitecto escéptico

**Documento:** `docs/designs/2026-11-30-cumplefactura-revision-post-limpieza.md` (sin cambios respecto a la etapa 5; los números de línea coinciden)
**Base comprobada:** worktree `r0` @ `7764f52`

## Veredicto

**Pasa la comprobación de contexto. Pide cambios antes de aprobarlo.** No hay ningún 🔴 Blocker de diseño. Los Blockers B1 y B2 de las etapas 6 y 7 son de forma del estándar de especificación y se arreglan con una línea cada uno.

Tras cruzar las etapas 5, 6 y 7 con el código, quedan cinco problemas de fondo:

- R1 no resuelve su causa raíz, el doble clic.
- R1 parchea `database error` en el frontend, cuando basta con cambiar una línea en Rust.
- R3 vuelve a leer el fichero, cuando el escritor ya tiene los bytes.
- R2 mezcla dos vocabularios en una columna.
- R5 pide editar líneas de la matriz que no están desfasadas.

---

## 🟡 Major

### M1. R1: la ruta se renueva tarde; hay que tomarla al invocar, en un solo sitio (une la M1 de la etapa 5 y la M1 de la etapa 7)

- **Dónde:** doc:64, doc:146-155. Código: `src/lib/action.ts:29-46`, `src/useExports.ts:46,58,63,66,89`, `src/useDocuments.ts:117`, `src/useVerifactu.ts:170,189`.
- **Lo comprobado:**
  - `action` llama a `call()` de forma síncrona y `onDone` corre después del `await` (`action.ts:40-41`).
  - Si el usuario pulsa dos veces antes de que vuelva Rust, las dos llamadas salen con la misma `paths[key]`. Rust las serializa con `state.lock()` y la segunda recibe `target_file_exists`.
  - Renovar en `onDone` no cumple el objetivo «nunca falle» (doc:44). Además deja la regla repartida en 8 `onDone` de tres hooks.
- **Más simple y en la raíz:** un único ayudante en `useCumpleFactura.ts`, junto a `setPath` (:183), que devuelve la ruta actual y la renueva antes del `invoke`. Las 8 llamadas pasan a `targetPath: m.takePath("pdf")` o similar. Ventajas:
  - desaparecen los 8 `onDone` y el `renewPath` en `Deps`;
  - el doble clic queda cubierto;
  - la regla vive en un solo sitio, como en Rust (`export.rs:118`).
- **Lo que no cambia:** los milisegundos siguen siendo necesarios. Con segundos, dos tomas en el mismo segundo repiten nombre.
- **Prueba:** el test manual de doc:333 debe incluir el doble clic.

### M2. R1: `database error` se arregla cambiando una línea en Rust, sin tocar `errorText` (refuerza la M2 de la etapa 5)

- **Dónde:** doc:64, doc:141, doc:162 y doc:272. Código: `src-tauri/src/db/mod.rs:330-332`, `src/lib/tauri.ts:30-33`, `src/i18n/es.ts:1041-1043`.
- **Por qué basta Rust:**
  - `splitCode` no reconoce `database error: …` por el espacio, así que `code` queda vacío y la línea :1042 lo devuelve crudo.
  - Con `format!("database_error:{err}")` en `db_error`, `code` deja de estar vacío. Como no está en `ERRORS`, cae en la línea :1043: «error genérico + detalle técnico», que es justo lo que pide el plan.
  - No hace falta entrada en `ERRORS`, ni caso especial, ni test de `errorText` para esto.
- **Sin dependencias del texto:** busqué `database error` en el repo, sin `node_modules`, y solo sale en `db/mod.rs:331` y en este documento.
- **Ajustes:** el test de R6 (doc:272) pasa a comprobar el prefijo `database_error:`.
- **Lo que queda fuera:** los textos crudos `export write error`, `export directory error` (`export.rs:114,125`) y `file read error` (`fiscal.rs:750`). Si quedan fuera de alcance, el documento debe decirlo.

### M3. R3: el escritor ya tiene los bytes; reutilizar el patrón del PDF comercial y que el golden llame al código real (une la M3 y la N3 de la etapa 5)

- **Dónde:** doc:207-214. Código: `commands/fiscal.rs:202-210, 238-259, 748-754`, `commands/libros.rs:43-61`, `golden.rs:754-800`.
- **El patrón ya existe:**
  - `write_commercial_document_pdf` devuelve el SHA de lo que escribe con `fiscal_contract::sha256_hex(&pdf)` (`services/pdf.rs:58-65`).
  - Su comando lo recibe en el closure como `|tx, sha256|` (`commands/commercial_documents.rs:111-124`).
- **Aplicarlo aquí:**
  - `write_invoice_csv` y `write_fiscal_audit_json` (`services/export.rs:32,62`) devuelven `sha256_hex` de los bytes que ya tienen en memoria.
  - En el libro, el SHA sale de `csv` dentro del closure de escritura.
- **Lo que evita:**
  - volver a leer el fichero del disco;
  - hacer `file_sha256` `pub(crate)`;
  - la dependencia de un comando en otro (`libros.rs` importando `crate::commands::fiscal::file_sha256`), que es la capa equivocada;
  - los dos SHA hechos a mano en el golden.
- **Ventaja extra:** los closures del golden (`|tx, ()|`, `golden.rs:762,776`) dejan de compilar hasta que se actualicen.
- **El test real sigue haciendo falta:** el golden sigue siendo una copia, y el test que hay (`fiscal.rs:761`) prueba el ayudante, no el comando. Lo barato es seguir el patrón de `libros.rs:33`: una función que recibe `conn` bajo cada comando, y que el golden llame a esa función.

### M4. R2: un vocabulario por columna; también faltan textos de la interfaz (confirma la M4 de la etapa 5 y la M2 de la etapa 7)

- **Dónde:** doc:65, doc:79-80, doc:171-188.
- **Lo comprobado:**
  - El CSV se diseñó para ContaPro (`libro_registro.rs:3-6`), que ignora las columnas que no conoce.
  - ContaPro solo acepta `venta_nacional | venta_intra | exportacion | venta_exenta_int` (`apps/contapro/src/lib/contabilidad/import.ts:179`). Rechazará incluso E5 y E2, que sí tienen equivalente.
- **Más simple:** `tipo_operacion` en el vocabulario de ContaPro y una columna nueva, al final, con el código de la AEAT. Se conserva la distinción E1 frente a E3/E4/E6.
- **Decisión que falta:** qué va en `tipo_operacion` para S2, N1 y N2. Que quede escrita.
- **Ficheros que faltan en R2:**
  - `src/i18n/es.ts:189` y `:191` («Una fila por factura y tipo de IVA», «Se puede importar en ContaPro»);
  - la nota de `commands/libros.rs:76`.

  Si no se cambian, pasan a ser falsos.

### M5. R5: la matriz no dice que el envío sea manual; el paso R5.6 se apoya en una afirmación falsa (confirma la M2 de la etapa estructural)

- **Dónde:** doc:37 y doc:318. Código: `REGULATORY_EVIDENCE_MATRIX.md:68,73,89,90`.
- **Qué dice cada línea:**
  - :68: «manual» se refiere a `tools/homolog-verifactu.mjs`, no al envío.
  - :89: ya describe la cola S4, con sus límites.
  - :73 y :90: lo que sí puede estar desfasado son referencias a tareas (L2, N2) que el propio doc:36 da por hechas.
- **Recomendación:** reducir R5.6 a corregir esas referencias a tareas. No reescribir el estado de una matriz de evidencias por un problema que no tiene.

---

## 🟢 Nit

1. **Hallazgos de las etapas 6 y 7 que bajan a Nit tras comprobar el código:**
   - **Etapa 6, M5 (ejemplo de R4).** El test es reproducible: el ayudante `line` lleva un 10 % de descuento y un 15 % de IRPF (`db/commercial_documents.rs:1014-1030`). Solo hay que corregir doc:33: son dos líneas de 1 × 15,00 € con IRPF.
   - **Etapa 6, M6 («8 comandos»).** Cuadra: son 8 sitios de llamada y 7 claves, y `pdf` lo comparten la factura y el documento comercial. El libro pide la ruta con el diálogo nativo en cada exportación (`useExports.ts:70-86`), así que R1 no le afecta. Basta con decirlo en el documento.
   - **Etapa 6, M7 («modo real»).** «Modo real» es WebDriver real sin certificado ni `--allow-aeat`: no llama a la AEAT (`tools/verify-tauri-desktop-e2e.mjs:1-10`). Basta con una aclaración entre paréntesis en doc:330.
   - **Etapa 6, M4 (golden).** `golden.rs:29-39` es un comentario `//!`, no un cambio del golden. Además, el `pdf_exported` comercial usa el id del documento y no tiene que ver con R3: sobra en R3.
2. **R1, texto de `target_file_exists` (doc:140).** «Se usará un nombre nuevo» es falso con el diálogo nativo (libro y `pickSavePath`, `useCumpleFactura.ts:198-205`). Hace falta un texto neutro, por ejemplo «elige otro nombre o vuelve a exportar».
3. **R1, atomicidad.** El propio código admite la carrera (`services/verifactu.rs:94-96`: «`create_new` cierra la carrera»). Dentro de una misma app las exportaciones ya van en serie por `state.lock()`. Basta con anotarlo como fuera de alcance; no hace falta añadirlo a R1.
4. **R1, rutas elegidas a mano (etapa 7, Nit 2).** Es aceptable sustituirlas, porque Rust no sobrescribe. Solo hay que corregir la mitigación «mismo prefijo» (doc:92). La hora UTC (etapa 7, Nit 5) es un fallo previo: no ampliar el alcance.
5. **R4.** `build_line` queda con un solo uso (`domain/invoice.rs:381`) y debería ser privada. Así, el paso R4.1 deja de ser condicional.
6. **R6, «el aviso es propio» (doc:108).** El plan usa `errorText` genérico. Hay que cambiar el texto del documento, no añadir un mensaje nuevo.
7. **Orden de los lotes (etapa 6, M1).** R2 (`libros.rs:76`) y R3 (`libros.rs:55-61`) tocan la misma función `export_libro_expedidas`, así que «ficheros disjuntos» (doc:115) es falso. Hay que poner R3 después de R2 o juntarlos.
8. **Altitud (etapa 5, N5).** Se mantiene: doc:139-155, doc:183-186 y doc:232-236 bajan a código y a números de línea que se moverán.
9. **Siglas (etapa 6, M2).** «S1», «N1» y otras nombran a la vez tareas y calificaciones de la AEAT. En R5.1 conviene escribir «tarea S1».
10. **B1 de las etapas 6 y 7 (rechazo atribuido a una persona).** Se arregla con el motivo técnico: la coherencia con `stored_enum` (`db/invoices.rs:915-920`). No bloquea el diseño.

---

## Lo que está bien

- Ningún lote añade migraciones, dependencias ni `UPDATE` sobre tablas encadenadas.
- R4 reutiliza `build_lines`, el mismo cálculo que el total guardado.
- R3 sigue el criterio de la copia de seguridad. Solo se guarda el hash del payload (`db/fiscal.rs:119`), así que no tocar los payloads es correcto.
- R6 en Rust son tres líneas. El `try/catch` de `loadProducts` (`useCumpleFactura.ts:447-453`) también protege ante cualquier fallo de `product_list`, no solo ante una base corrupta.

---

No ejecuté nada ni comprobé el contenido legal de R5. Lo del doble clic sale de leer `action.ts` y el reparto de React, no de probarlo en la app.
Riesgo principal: M1. Con el diseño actual, el objetivo «nunca falle» de R1 no se cumple con el doble clic.