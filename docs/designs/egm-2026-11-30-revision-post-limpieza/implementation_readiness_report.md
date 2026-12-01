<!-- revisor: readiness -->
# Implementation Readiness Test: Etapa 9

**Documento revisado:** `docs/designs/2026-11-30-cumplefactura-revision-post-limpieza.md`, líneas 111-333, contrastado con el código de `.worktrees/r0`.

**Veredicto:** el plan **no está listo** según la regla de cero decisiones. R1, R3, R4 y R6 casi se pueden ejecutar tal cual, y sus citas archivo:línea cuadran con el código. Fallan tres cosas:
- **R5:** el contenido de los documentos legales queda sin escribir.
- **R2:** el orden de las filas del test contradice el `ORDER BY` que el propio plan fija.
- **Ramas y paralelismo:** el plan dice que los lotes paralelos tocan ficheros disjuntos, y no es verdad. Tampoco dice desde qué rama sale R6.

---

## 🔴 Blocker

**B1. R5, paso 1: nueva sección de cambios. El contenido de las filas no está escrito** (doc:285-298)
- El plan da el título y el mapa fila → tarea (por ejemplo «3 y 4 → N1»).
- No da las columnas de la tabla ni el texto de cada fila. Tampoco el archivo:línea que «cada fila cita».
- Quien lo implemente tendría que investigar y redactar 11 afirmaciones de cumplimiento sobre un documento legal (`docs/legal/REQUISITOS_SIF.md`). Es una decisión de contenido regulatorio, no de ejecución.
- **Guía:** escribir en el plan la tabla completa: columnas y texto literal de cada fila con su cita.

**B2. R5, paso 6: la matriz se cambia «con el mismo criterio»** (doc:318)
- Las líneas citadas de `REGULATORY_EVIDENCE_MATRIX.md` son la 68 («AEAT mTLS submit boundary»), la 73 («SIF requirements review…») y la 90 («The SIF identification… N2, L2, H2, H5»).
- La línea que habla de la cola S4 es la 89, no la 90. Las citas parecen desfasadas.
- La matriz está en inglés y el plan no da ningún texto, ni en inglés ni en español.
- **Guía:** dar el texto final literal de cada línea y comprobar los números de línea.

**B3. R5: `MASTER_LOG.md` del workspace está en la lista sin paso ni contenido** (doc:281)
- El fichero está fuera del repo de CumpleFactura, así que no entra en un worktree ni en un PR desde `cf/rc`.
- No hay paso que diga qué nota se escribe sobre ContaPro.
- **Guía:** añadir el texto exacto y decir si se commitea en el repo del workspace o se deja fuera del lote.

---

## 🟡 Major

**M1. Lo de «ficheros disjuntos» es falso para R2 y R3** (doc:115)
- R2 toca `src-tauri/src/commands/libros.rs:76` (paso 5) y R3 toca `libros.rs:55-61` y su test (paso 3).
- Los dos salen en paralelo desde `cf/rc` y en PRs distintos.
- Los trozos que cambian no se solapan, así que git probablemente los fusionará solo. Aun así, la premisa del plan está mal.
- **Guía:** sacar `libros.rs` de uno de los dos lotes, o poner R3 detrás de R2.

**M2. No se sabe desde dónde sale R6 ni quién fusiona** (doc:116, 119, 329)
- El plan dice «Cada lote en un worktree propio desde `cf/rc`» y a la vez «R6 después de R1».
- R1 y R6 comparten `useCumpleFactura.ts`, `es.ts` y `db/tests.rs`.
- Si R1 sigue siendo un PR en borrador sin fusionar, R6 sale de `cf/rc` sin R1:
  - habrá conflictos en esos tres ficheros;
  - el `toast(errorText(error))` de R6 mostrará `database error: …` en inglés, porque la regla de R1 paso 3 aún no está.
- `splitCode` no reconoce `database error:` como código (`src/lib/tauri.ts:31`) y `errorText` devuelve el texto tal cual (`es.ts:1042`).
- **Guía:** fijar R6 desde la rama de R1 o desde `cf/rc` tras fusionar R1, y decir quién fusiona («Tras fusionar todo en `cf/rc`», doc:329).

**M3. R2, test 1: el orden esperado contradice el `ORDER BY` del plan** (doc:183 frente a doc:192)
- Con `ORDER BY 1 DESC, 2 DESC, 3, 4`, y `vat_treatment` como cuarta columna en orden ascendente, salen primero la S1 al 21 % y luego, entre las de 0 %: E1, E5, N2, S1 (0 %), S2.
- El plan espera la S1 al 0 % en segunda posición y además dice «comparan las filas exactas». El test, tal como está escrito, fallará.
- **Guía:** corregir el orden esperado, o el `ORDER BY` (por ejemplo, ordenar por `vat_treatment = 'S1' DESC`).

**M4. R2, paso 2: la posición de `vat_treatment` se describe de dos formas** (doc:182-183)
- Dice «quinta columna agrupada» y a la vez «cuarta posición del SELECT» con `GROUP BY 1, 2, 3, 4`.
- Tampoco da el nuevo mapeo de la fila (`row.get(3)` es el texto y las sumas pasan a los índices 4 a 7; hoy son 3 a 6, en `libro_registro.rs:114-122`).
- **Guía:** escribir el SELECT y el closure completos.

**M5. R6: `src/i18n/es.ts` está en la lista sin ningún paso** (doc:259)
- La sección de riesgos dice que «el aviso es propio» (doc:108). Pero el paso 3 usa `toast(errorText(error))`, que solo da el texto genérico más el detalle técnico.
- No queda claro si hay que crear un código propio (por ejemplo `product_kind_unknown`) con su texto, o si `es.ts` está en la lista por error.
- **Guía:** dar el código y el texto, o quitar `es.ts` de la lista de R6.

**M6. R3: los cambios en los comandos reales no tienen test** (doc:207-208, 216-219)
- `invoice_export_csv` y `fiscal_audit_export` (`commands/fiscal.rs:209` y `:252-258`) cambian su `entity_id`.
- Ningún test llama a esos comandos. El golden reproduce la lógica a mano (`golden.rs:757-780`), pero no la ejecuta.
- Solo se prueba `libros.rs`. Si en `fiscal.rs` se pasa mal la ruta o el SHA, nada lo detecta.
- **Guía:** sacar la parte de registro a una función que se pueda probar, o añadir un test con `audited_file_export` y el mismo closure.

---

## 🟢 Nit

- **R1, `src/types.ts`** (doc:129): es un fichero condicional, y la condición ya está resuelta: `Model` se declara en `useCumpleFactura.ts:798`. Quitarlo de la lista.
- **R1, paso 6** (doc:151): `useExports.ts:23` no recibe `renewPath`. Hay que añadirlo explícitamente al tipo `Deps` (`:14-21`) y a la desestructuración. Además, `exportPdf`, `exportJson`, `exportCsv`, `exportBackup` y `exportFiscalAudit` pasan hoy `set…Result` directamente: hay que envolverlos en una lambda.
- **R1, paso 7** (doc:152): `savePdf` (`useDocuments.ts:116-118`) no tiene `onDone`. Hay que añadirlo como tercer argumento de `action`. Conviene decirlo así.
- **R1, test de 2 ms** (doc:166): el plan no dice cómo esperar entre las dos llamadas (por ejemplo `await new Promise(r => setTimeout(r, 2))`).
- **R2, test 2** (doc:193): faltan los datos semilla de la factura E5 y de su rectificativa por sustitución, y los importes. Sin ellos no se pueden «comparar las filas exactas».
- **R2, paso 6** (doc:188): `MODULE_CONTRACT.md:50` dice «una fila por tipo impositivo» sin paréntesis. Dar el texto final.
- **R3, test** (doc:218): el test borra el CSV (`libros.rs:93`) antes de comprobar la auditoría. El SHA hay que calcularlo antes de borrarlo. También falta la consulta exacta (`SELECT entity_id FROM audit_events WHERE action = 'libro_expedidas_exported'`).
- **R3, paso 6** (doc:214): cada entrada de la lista de `golden.rs:29-39` explica por qué no se fija esa acción. El plan no da esa explicación para `libro_expedidas_exported` ni para `pdf_exported` de documento comercial.
- **R4, paso 1** (doc:230): es condicional, pero ya está resuelto: `build_line` solo se usa en `pdf.rs:248`. Basta con sustituir el import.
- **R4, test** (doc:241-248): las cifras cuadran. Con el 10 % de descuento y el 15 % de IRPF de `line()` (`commercial_documents.rs:1014-1030`) salen 567 de IVA y 2.861 de total. Pero `(28,61 \200) Tj` ya pasa hoy, porque el total sale de `doc.total_cents` (`pdf.rs:273-276`). Solo `5,67` y `5,68` prueban el cambio. Falta también cómo montar el presupuesto: `input(&f, "quote")` cambiando `lines`, y si hace falta `send`.
- **R5, paso 3** (doc:312): `RemisionChip.tsx:30` es el aviso de «más de una hora», no el número de pendientes. Revisar la cita.
- **Verificación final** (doc:326): no dice desde qué carpeta se lanzan `cargo fmt`, `cargo clippy` y `cargo test`. Hay un `Cargo.toml` en la raíz y otro en `src-tauri/`.

---

## Citas comprobadas y correctas

- **R1:** `export.rs:122`; `useCumpleFactura.ts:183` y `:447-453`; el test de copia en `db/tests.rs:757-770`.
- **R3:** `fiscal.rs:748`, `:206-209` y `:250-258`; `golden.rs:754-800` y `:1160` / `:1167`; golden del libro en `golden.rs:1399-1415`.
- **R4:** `pdf.rs:16` y `:243-255`.
- **R6:** `invoices.rs:915-920` y `products.rs:59-70`. `ProductKind` deriva `Deserialize`.
- **R5:** el `</content>` suelto, el párrafo «Modalidad» de la línea 19 y la columna `vat_treatment` (`NOT NULL DEFAULT 'S1'`, migración 015).
- **errorText:** `database error: …` hoy no se traduce, así que el paso 3 de R1 hace falta.

No comprobé las referencias legales («art. 63.4», RRSIF 16.1) ni si `npm run validate:evidence-matrix` acepta los textos nuevos de R5. Tampoco ejecuté nada.

---

<!-- revisor: codebase -->
# Informe Goldfish: detalles del código (etapa 9, Implementation Readiness)

**Alcance:** `docs/designs/2026-11-30-cumplefactura-revision-post-limpieza.md:111-333`, contrastado con el código de `.worktrees/r0`.

**Veredicto:** el plan **no pasa todavía** el estándar. Casi todas las citas de archivo:línea son exactas. Fallan cuatro puntos:

- en R2, el orden SQL que fija el plan no da el orden de filas que exige su propio test;
- en R1, el texto de error promete un comportamiento que el plan no implementa;
- R2 y R3 no tocan ficheros disjuntos, como dice el plan;
- R5 deja al implementador la redacción y las citas, y una de las citas que da es errónea.

---

## 🔴 Blockers

**1. R2: el `ORDER BY` del plan no produce el orden de filas que exige el test nuevo**

- Afecta a `:183` y `:190-192` del plan, y a `services/libro_registro.rs:105-111`.
- El plan fija `GROUP BY 1, 2, 3, 4 ORDER BY 1 DESC, 2 DESC, 3, 4`, con `vat_treatment` en la posición 4, y dice que los tests "comparan las filas exactas".
- Con seis líneas S1 21 %, S1 0 %, E1, E5, N2 y S2, todas sin recargo ni IRPF salvo la primera, el orden real sale así:
  - primero la de 21 %;
  - después las de 0 % en orden alfabético de calificación: `E1, E5, N2, S1, S2`.
- Es decir: `venta_nacional (21 %), E1, E5, N2, venta_nacional (0 %), S2`. El plan espera `venta_nacional (21 %), venta_nacional (0 %), E1, E5, N2, S2`.
- O el test falla, o el implementador tiene que decidir qué cambiar (el SQL o lo que se espera).
- Además, `:182` dice «quinta columna agrupada» y `:183` dice «cuarta posición del SELECT». Se contradicen.
- Tampoco se indican los índices nuevos de `row.get` (las sumas pasan de 3–6 a 4–7).

**2. R1: el texto de `target_file_exists` promete algo que el código no hará**

- Afecta a `:140` y `:151-155` del plan.
- El texto dice «Vuelve a exportar: se usará un nombre nuevo». Pero `renewPath` solo se llama en el `onDone`, y `action` solo lo ejecuta si la llamada sale bien (`src/lib/action.ts:39-44`).
- Si la ruta choca, no se renueva, y reintentar da el mismo error. Esto ocurre en dos casos:
  - la persona eligió en el diálogo nativo un fichero que ya existe (`useCumpleFactura.ts:198-206`);
  - el libro de expedidas, que siempre usa diálogo y nunca ruta automática (`useExports.ts:70-86`).
- El plan debe elegir una de dos salidas: renovar la ruta también cuando el error sea `target_file_exists`, o cambiar el texto.

---

## 🟡 Major

**3. "R1, R2, R3 y R4 tocan ficheros disjuntos" es falso**

- Afecta a `:115` del plan.
- R2 (`:174`, paso `:187`) y R3 (`:202`, paso `:209`) modifican los dos `src-tauri/src/commands/libros.rs`: R2 la línea 76 y R3 las líneas 55-61.
- Hay que ordenarlas o aceptar explícitamente un merge sobre el mismo fichero.

**4. R1: el PDF de documento comercial no mostrará el texto nuevo**

- `commands/commercial_documents.rs:116` envuelve el error en `format!("io_error:{err}")`.
- Tras R1 llegará `io_error:target_file_exists`. `splitCode` da el código `io_error` (`lib/tauri.ts:30-33`), así que se ve `ERRORS.io_error` (`es.ts:966`, «Revisa la carpeta de exportación»).
- El plan no lo menciona ni lo trata.

**5. R3: ningún test ejecuta el cambio en `commands/fiscal.rs`**

- Afecta a `:207-208` y `:216-219` del plan.
- El golden (`golden.rs:754-780`) copia a mano los closures de `invoice_export_csv` y `fiscal_audit_export`; no llama a los comandos.
- `core_e2e.rs:168-190` usa `export::write_*` sin auditoría.
- Si el cambio en `fiscal.rs:206-209` o `:250-258` se hace mal, todo sigue en verde. Falta un test que llame a esas funciones (o a un helper extraído).

**6. R1: el arreglo principal no tiene test automático**

- Afecta a `:151-155` y `:167` del plan.
- No hay test de que `renewPath` se llame en los siete `onDone`. La única prueba es manual (`:333`) y `validate:browser-smoke`, que el CI no ejecuta.

**7. R2: el comentario de cabecera queda falso y no se actualiza**

- `libro_registro.rs:3-6` dice «una fila por factura y por tipo impositivo», que el formato es para el importador de ContaPro y que este ignora lo que no conoce.
- Con R2, `tipo_operacion` llevará `E1`, `E5`, `N2`, `S2`… El enum `tax_op` de ContaPro no los admite (`apps/contapro/supabase/migrations/0001_init.sql:15-19`). El propio documento lo reconoce en `:95`, pero el plan solo cambia «63.5→63.4».
- El comentario de `:104` sí se cambia; el de `:3-6` no.

**8. R5: deja al implementador redactar el texto legal y buscar las citas**

- `:285-298` pide «cada fila cita archivo y línea», pero no da ninguna cita para las 11 filas.
- `:318` («Matriz :68, :73, :90: mismo criterio») no da texto. Además, `REGULATORY_EVIDENCE_MATRIX.md:68` es la fila «AEAT mTLS submit boundary», y no se ve qué cambia en ella.
- El estándar exige cero decisiones. Aquí el implementador decide contenido y citas en un documento legal.

**9. R5: una cita errónea en la fila 12**

- `:312` cita `src/shell/RemisionChip.tsx:30` como «aviso con el número de pendientes».
- La línea 30 es `if (remisionOverdue(status)) list.push(t("remision.avisoHora"))`. El número de pendientes sale en `:38`/`:41` (detalle del chip) y en `:51` (`remision.avisoTitulo` con `{n}`).

**10. R5: `</content>` no está al final del fichero**

- `:317` dice «quitar el `</content>` suelto del final del fichero».
- Está en `docs/legal/REQUISITOS_SIF.md:112`, y detrás vienen la sección «## Huso horario» y su texto (`:114-116`).
- Eso también deja ambiguo dónde va la «nueva sección al final» del paso `:285`: ¿antes o después de «Huso horario»?

**11. R5: `MASTER_LOG.md` no puede ir en el PR del lote**

- Afecta a `:281` y `:119` del plan.
- `C:\07 DESARROLLO` es otro repositorio git; el toplevel de r0 es el propio worktree. Ese cambio no entra en «un worktree propio desde `cf/rc`» ni en su PR.
- Además, ningún paso de R5 describe el contenido de esa nota.

---

## 🟢 Nits

12. **R1, fichero condicional.** `:129` lista `src/types.ts` «solo si `Model` se declara ahí». `Model` está en `src/useCumpleFactura.ts:798` (`ReturnType<typeof useCumpleFactura>`). Hay que quitar `types.ts` de la lista.
13. **R1, paso 6 (`:151`).** `exportBackup` usa `setBackup`, no `set…Result` (`useExports.ts:46`). Los cinco `onDone` son setters sueltos que hay que convertir en lambdas. Tampoco se da el tipo de `renewPath` en `Deps` (`useExports.ts:14-21`).
14. **R6, `es.ts` sin paso.** `:259` lista `src/i18n/es.ts`, pero ningún paso de R6 lo toca.
15. **R6, el assert no compila tal cual.** `:273` usa `ProductKind::Service` sin ruta. `db/tests.rs` no lo importa: usa `crate::domain::product::ProductKind` en `:528`, y `db/mod.rs:28` solo importa `Product`.
16. **R6, llamada no mencionada.** `loadProducts` también se llama tras guardar un producto (`useCumpleFactura.ts:575`). Con el `catch` nuevo, un fallo deja `product = null` justo después de `setProduct(saved)` (`:573`).
17. **R3, test de libros.** El test (`libros.rs:86-102`) borra el CSV (`:93`) antes de comprobar, y mueve `target_path` a la función. Hay que calcular el SHA antes del borrado y clonar la ruta.
18. **R2, test nuevo.** No dice si se siembra por SQL (como `seed` en `libro_registro.rs:228-261`) o por la emisión real. Una línea S1 al 0 % probablemente no pasaría `validate_vat_lines` (`domain/invoice.rs:417+`).
19. **R2, `MODULE_CONTRACT.md:50`.** El texto es «una fila por tipo impositivo», sin paréntesis. «El mismo cambio» no encaja literalmente.
20. **R4, import condicional.** «si este no tiene otro uso» (`:230`) ya está resuelto: `build_line` solo se usa en `pdf.rs:248`. Basta con decir que se sustituye.
21. **R5, `:321`.** «el ledger» corresponde a `npm run validate:evidence-ledger` (`package.json:15`). Mejor nombrarlo.

---

## Citas verificadas y correctas

- **R1:**
  - `export.rs:122` y `new_target:119-128`; `db/mod.rs:274-279` (`backup_database` usa `new_target`);
  - `db/tests.rs:757-770`;
  - `useCumpleFactura.ts:183` (`setPath`) y `:447-453` (`loadProducts`);
  - `es.ts:975` (`archived_xml_exists`) y `:1042` (`if (!code && raw.length < 140`);
  - con el código actual, `"database error: …"` llega en inglés (`splitCode` da el código vacío), así que el paso 3 hace falta.
- **R2:**
  - `libro_registro.rs:3`, `:104`, `:105-125`, `:139`, `:148`, `:157`;
  - `commands/libros.rs:76`;
  - `vat_treatment TEXT NOT NULL DEFAULT 'S1'` (`migrations/015_desglose_lineas.sql:3`);
  - `golden.rs:1399-1415` y `testdata/golden/libro_expedidas.csv`.
- **R3:**
  - `fiscal.rs:748` (`file_sha256` privada), `:206-209`, `:250-258`;
  - `libros.rs:55-61`;
  - `golden.rs:29-39`, `:754-780`, `:789-790`, `:796-800`, `~1160`/`~1167`.
- **R4:**
  - `pdf.rs:16` y `:243-255`;
  - `build_lines` es `pub(crate)` (`domain/invoice.rs:375`);
  - con el helper `line` (10 % de descuento, 21 % de IVA, 15 % de IRPF, `commercial_documents.rs:1014-1030`), los números del test salen: 567 / 2.861 / 5,68 hoy;
  - `\200` es el euro (`pdf.rs:797`).
- **R6:**
  - `stored_enum` en `invoices.rs:915-920`; `query_all`/`db_error` en `db/mod.rs:330-344`;
  - `products.rs:59-70` y el comentario de `:66`;
  - `ProductKind` deriva `Deserialize` con los nombres `Service`/`Product`.
- **R5:** `services/remision.rs:1-33`, `useVerifactu.ts:71-78` y `:104-125`, `domain/settings.rs:13-16`.

No ejecuté ni compilé nada (solo lectura). Las cifras del test de R4 y el orden SQL de R2 están razonados a mano, sin ejecutarlos. Lo que digo de ContaPro (punto 7) sale solo de su migración `0001_init.sql`; no revisé su importador.

---

<!-- revisor: styleD -->
# Informe Style Goldfish: etapa 9 (Implementation Readiness), líneas 111-333

He comprobado contra el código de `.worktrees/r0` todas las citas archivo:línea del rango. Casi todas son correctas: `export.rs:122`, `useCumpleFactura.ts:183`, `libro_registro.rs:3/104/105-125/139/148/157`, `libros.rs:76`, `MODULE_CONTRACT.md:50`, `fiscal.rs:748`, `golden.rs:29-39/754-800/1160/1167/1399-1415`, `pdf.rs:16/243-255`, `invoices.rs:915-920`, `products.rs:59-70`, `tests.rs:757-765` y las de R5 en `useVerifactu.ts`, `settings.rs` y `RemisionChip.tsx`. También es cierto que el CI no ejecuta `validate:browser-smoke` ni `validate:evidence-matrix` (`.github/workflows/ci.yml`). Abajo van solo los fallos.

---

### 🟡 Major: «ficheros disjuntos» es falso para R2 y R3
- **Ámbito:** línea 115 (`R1, R2, R3 y R4 en paralelo, porque tocan ficheros disjuntos`).
- **Motivo:** R2 edita `src-tauri/src/commands/libros.rs:76` (línea 174, paso 5, línea 187). R3 edita el mismo fichero en `libros.rs:55-61` y su test `libro_export_leaves_an_audit_event` (`libros.rs:87-102`) (líneas 202, 209 y 218). El motivo del orden no se cumple tal como está escrito.
- **Acción:** CALIBRATE. Escribir «tocan ficheros disjuntos salvo `commands/libros.rs`, que R2 y R3 editan en bloques distintos (:76 y :55-61)», o poner R3 después de R2.

### 🟡 Major: R2 se contradice sobre la posición de `vat_treatment`
- **Ámbito:** líneas 182-183.
- **Motivo:** la línea 182 dice «quinta columna agrupada». La 183 dice «cuarta posición del SELECT» y `GROUP BY 1, 2, 3, 4`. Hoy el SELECT agrupa tres columnas (`libro_registro.rs:108-111`), así que la nueva es la cuarta.
- **Hueco:** el plan no dice que los índices de `row.get` se desplazan. Hoy `row.get(3)` es una suma (`libro_registro.rs:118`); con el cambio pasa a ser el `String` y las sumas quedan en 4-7.
- **Acción:** cambiar «quinta» por «cuarta» y añadir una frase sobre el desplazamiento de índices.

### 🟡 Major: R1 supone un `onDone` con cuerpo que no existe
- **Ámbito:** líneas 151-152.
- **Motivo:** «en los `onDone` … después del `set…Result`» supone un cuerpo donde insertar una llamada.
  - En `src/useExports.ts:45,56-60,61-65,66,86-91` el tercer argumento de `action` es el setter sin envolver (`setBackup`, `setPdfResult`, `setJsonResult`, `setCsvResult`, `setAuditExportResult`).
  - `savePdf` (`src/useDocuments.ts:116-118`) no tiene `onDone`.
- **Acción:** escribirlo de forma literal.
  - En `useExports.ts`: «sustituir `setXResult` por `(r) => { setXResult(r); renewPath("x"); }`».
  - En `useDocuments.ts`: «añadir a `savePdf` un tercer argumento `() => m.renewPath("pdf")`».

### 🟡 Major: la verificación por lote es más débil que el CI
- **Ámbito:** línea 119 («todos los tests en verde») y línea 326 (`cargo clippy -- -D warnings`).
- **Motivo:** el CI ejecuta `cargo clippy --workspace --all-targets -- -D warnings` (`ci.yml`, paso clippy). La orden del plan no revisa los targets de test ni todo el workspace. Además no dice desde qué carpeta se ejecuta, y hay dos `Cargo.toml` (raíz y `src-tauri/`).
- **Acción:** CALIBRATE. Copiar las órdenes exactas del CI e indicar la carpeta (la raíz).

### 🟡 Major: «el ledger» no es una orden
- **Ámbito:** línea 321.
- **Motivo:** quien llegue nuevo no puede ejecutar «el ledger». La orden es `npm run validate:evidence-ledger` (`package.json:15`).
- **Acción:** poner la orden completa.

### 🟡 Major: `MASTER_LOG.md` aparece como fichero de R5 sin ningún paso
- **Ámbito:** línea 281 frente a los pasos de las líneas 285-319.
- **Motivo:** ningún paso dice qué escribir en la sección 7 ni con qué texto. El fichero es del workspace y no del repositorio, lo que también afecta al PR del lote.
- **Acción:** añadir un paso con el texto de la nota y dónde va (fuera del PR), o quitar la línea.

### 🟡 Major: «prueba de escritorio en modo real» es ambiguo en un documento fiscal
- **Ámbito:** línea 330.
- **Motivo:** en este dominio, «real» se lee como envío real a la AEAT. En `tools/run-regulatory-gate.ps1:11,98-114` significa WebDriver real con el exe de release (`CUMPLEFACTURA_TAURI_DESKTOP_E2E_REAL=1`), sin red AEAT (:149).
- **Acción:** escribir «con `tauri_desktop_e2e` en modo WebDriver real (sin `-SkipTauriBuild`); el gate no envía nada a la AEAT».

### 🟢 Nit: condicional que ya tiene respuesta (`types.ts`)
- **Ámbito:** línea 129 («`src/types.ts` (solo si `Model` se declara ahí)»).
- **Motivo:** `Model` se declara en `src/useCumpleFactura.ts:798` como `ReturnType<typeof useCumpleFactura>`. `types.ts` no se toca.
- **Acción:** DROP de la línea.

### 🟢 Nit: condicional que ya tiene respuesta (`build_line`)
- **Ámbito:** línea 230 («si este no tiene otro uso»).
- **Motivo:** `build_line` solo se usa en `pdf.rs:248`, que es la línea que se sustituye.
- **Acción:** DROP del condicional. Escribir «sustituir el import de `build_line` por `build_lines`».

### 🟢 Nit: afirmación sobre un test que todavía no se ha ejecutado
- **Ámbito:** línea 248 («Hoy falla; con el cambio pasa.»).
- **Motivo:** describe el comportamiento del test como un hecho comprobado, sin pruebas.
- **Acción:** CALIBRATE. Escribir «Debe fallar antes del cambio (comprobarlo antes de tocar `pdf.rs`) y pasar después».

### 🟢 Nit: el `</content>` no está al final del fichero
- **Ámbito:** línea 305.
- **Motivo:** está en `docs/legal/REQUISITOS_SIF.md:112`, y el fichero tiene 116 líneas.
- **Acción:** citar «`REQUISITOS_SIF.md:112`».

### 🟢 Nit: «esos dos cambios» no dice cuáles
- **Ámbito:** línea 219, frente a las líneas 211-214 y 328.
- **Motivo:** R3 cambia `golden.rs` en cuatro sitios: closures, `m.add`, `EVENTOS` y la lista de no fijadas. La línea 328 aclara «los dos `entity_id`».
- **Acción:** escribir «la salida fijada solo cambia en los dos `entity_id` de `EVENTOS` (`golden.rs:1160` y `:1167`)».

### 🟢 Nit: paso de R3 sin relación con el título
- **Ámbito:** línea 214 (paso 6 de R3).
- **Motivo:** documentar `libro_expedidas_exported` y el `pdf_exported` comercial como acciones no fijadas no tiene que ver con «SHA-256 en lugar de ruta». El dato es correcto: `golden.rs` no fija ninguna de las dos.
- **Acción:** añadir una frase con el motivo, o pasarlo a R5 o a otro lote.

### 🟢 Nit: el test de R3 no avisa del orden de las operaciones
- **Ámbito:** línea 218.
- **Motivo:** el test actual borra el CSV en `libros.rs:93` antes de comprobar nada. Para calcular «el SHA-256 del CSV escrito», hay que leer el fichero antes del `remove_file`.
- **Acción:** decirlo en el paso.

### 🟢 Nit: motivo incompleto en el orden de R6
- **Ámbito:** línea 116.
- **Motivo:** R1 y R6 comparten también `src/i18n/es.ts` y `src-tauri/src/db/tests.rs` (líneas 126/133 y 255/257), no solo `useCumpleFactura.ts`.
- **Acción:** completar la lista.

### 🟢 Nit: códigos y números de fila sin referencia
- **Ámbito:** líneas 285-296.
- **Motivo:** dentro de este rango no se dice qué son los números de fila («3 y 4», «17-21») ni los códigos de tarea (N1, S4, D9, L2…).
- **Acción:** añadir «filas de la tabla de `REQUISITOS_SIF.md`» y enlazar el índice de tareas.

### 🟢 Nit: «remite sola» es impreciso
- **Ámbito:** línea 316.
- **Motivo:** en un texto con efecto normativo, «remite sola» es coloquial.
- **Acción:** escribir «remite automáticamente», que además es el término del art. 16.1 citado en `remision.rs:4-5`.

---

No comprobé las afirmaciones legales («art. 63.5 → 63.4», alcance del art. 16.1) ni los importes del test de R4 (567 / 2.861). Tampoco ejecuté ningún test ni orden de compilación: todo se revisó solo leyendo.