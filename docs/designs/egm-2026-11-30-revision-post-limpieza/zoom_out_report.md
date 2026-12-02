<!-- revisor: zoom -->
# Revisión Zoom Out (etapa 5): Arquitecto escéptico

**Documento:** `docs/designs/2026-11-30-cumplefactura-revision-post-limpieza.md`
**Base comprobada:** worktree `r0` @ `7764f52`

## Veredicto

**Pasa la comprobación de contexto, pero pide cambios antes de aprobarlo.**

- El objetivo y el motivo se entienden: seis defectos concretos, cada uno con evidencia `archivo:línea`.
- La mayoría de las citas coinciden con el código. Comprobé `format.ts:390-403`, `export.rs:119-123`, `libro_registro.rs:105-125`, `tax.rs:151-156`, `verifactu.rs:575-582`, `fiscal.rs:87-90/209/255/748`, `libros.rs:55-61`, `pdf.rs:243-255`, `commercial_documents.rs:926-937`, `products.rs:59-70`, `invoices.rs:915-920` y `es.ts:1042`.
- El enfoque general es sobrio: seis lotes pequeños, sin migraciones ni dependencias nuevas, y sin tocar las tablas encadenadas.
- Los problemas que encuentro son de dos tipos: parches de síntoma donde hay una causa raíz barata de arreglar, y lógica repetida en varios sitios.

---

## 🟡 Major

### M1. R1: renovar la ruta en 8 sitios a mano repite el patrón y se olvidará en la próxima exportación

- **Dónde:** «Arquitectura propuesta» (R1) y pasos R1.5 a R1.8 (doc:145-155).
- **Qué pasa:** las 8 exportaciones hacen lo mismo:
  - pasan `targetPath: paths[key]`:
    - `src/useExports.ts:47, 59, 64, 66, 89`;
    - `src/useDocuments.ts:117`;
    - `src/useVerifactu.ts:170, 189`;
  - y el plan añade a mano, en cada `onDone`, una llamada a `renewPath(key)`.
- **El riesgo:** la regla «una ruta usada no vale otra vez» queda repartida por tres hooks. Rust la tiene en un solo sitio (`export.rs:118`, «Único sitio que lo comprueba»). La próxima exportación que se añada sin `renewPath` volverá al fallo de partida.
- **Alternativa más simple:** un único ayudante en `useCumpleFactura.ts`, junto a `setPath` (:183). Recibe la `key`, llama a Rust con `paths[key]` y renueva solo si sale bien. Las 8 llamadas lo usan y la regla queda en un sitio.

### M2. R1: el caso especial `raw.startsWith("database error:")` se salta la convención `codigo:detalle` y deja el problema de fondo

- **Dónde:** doc:64, paso R1.3 (doc:141) y el test de doc:162.
- **La convención que ya existe:**
  - Rust devuelve `codigo:detalle` y `splitCode` lo separa (`src/lib/tauri.ts:30-33`).
  - `errorText` traduce cualquier código que esté en `ERRORS` (`es.ts:1041`).
  - El propio R1 la sigue con `target_file_exists`.
- **Por qué sobra el caso especial:** `database error:` nace en una sola función, `db_error` (`src-tauri/src/db/mod.rs:330-332`). Cambiarla a `database_error: {err}` y añadir una entrada a `ERRORS` reutiliza la línea :1041 sin tocar `errorText`. Busqué en todo el repo, sin `node_modules`, y nada más depende del texto `database error`. Habría que ajustar el test de R6 (doc:272).
- **La causa raíz sigue ahí:** la línea `es.ts:1042` deja pasar sin traducir cualquier texto corto sin `_`. Hay otros mensajes de Rust en inglés que seguirán saliendo crudos:
  - `export write error` y `export directory error` (`export.rs:115, 125`);
  - `file read error` (`fiscal.rs:750`);
  - `backup source must use …` (`export.rs:107`).

  El plan arregla un caso y deja el resto. Si queda fuera de alcance, el documento debería decirlo.

### M3. R3: el golden prueba su propia copia de los comandos, no los comandos; CSV y auditoría quedan sin test real

- **Dónde:** R3, pasos 4 y 5 y tests (doc:210-219); Riesgos (doc:101).
- **Qué pasa:**
  - `golden.rs:754-780` repite a mano los closures de `invoice_export_csv` y `fiscal_audit_export`.
  - El único test nuevo que comprueba `entity_id` es el del libro (`libro_export_leaves_an_audit_event`).
  - Para CSV y auditoría, «el golden sigue en verde» solo demuestra que la copia del golden cambió igual que el plan. Si `commands/fiscal.rs:209/255` se quedara con `&target_path`, ningún test fallaría.
- **Reutilizar lo que ya hay:** `commands/libros.rs:33` ya tiene el patrón correcto. El comando es una capa fina sobre `export_libro_expedidas(conn, …)`, que se puede llamar sin `State`. Aplicarlo a CSV y auditoría permite que el golden llame al código real y quita la duplicación que el documento reconoce («hay que cambiar las dos copias»).
- **Mínimo aceptable:** un test por comando que compruebe `entity_id == SHA-256` y que no contenga la ruta.

### M4. R2: `tipo_operacion` mezcla dos vocabularios en una columna y su único consumidor rechaza todo lo que no sea S1

- **Dónde:** «Arquitectura propuesta» (R2), paso R2.4 (doc:186), Alternativas (doc:79-80) y Riesgos (doc:95-97).
- **El contrato resultante:** la columna admite `venta_nacional | S2 | E1..E6 | N1 | N2`. Es la jerga de ContaPro para un caso y los códigos de la AEAT para el resto. Quien lo lea tiene que saber que `venta_nacional` significa S1.
- **El consumidor declarado no lo acepta:**
  - El libro se diseñó para el importador de ContaPro (`libro_registro.rs:3-6`).
  - Ese importador solo admite `venta_nacional | venta_intra | exportacion | venta_exenta_int` (`apps/contapro/src/lib/contabilidad/import.ts:20, 186-189`).
  - Por tanto rechazará incluso E5 y E2, que tienen equivalente directo (`venta_intra` y `exportacion`).
- **El motivo para descartar la columna separada es débil:**
  - «cambia el formato y el golden»: el golden ya cambia con R3, con OK de Ricardo, y aquí solo cambiaría la cabecera más una columna.
  - `libro_registro.rs:6` dice que ContaPro ignora las columnas que no conoce.
- **Más limpio:** una columna `calificacion` con el código de la AEAT, y `tipo_operacion` en el vocabulario de ContaPro donde exista. Se conserva la distinción E1 frente a E3/E4/E6 que preocupa a la alternativa 2.
- Si se mantiene la decisión, que quede como decisión explícita, no como efecto de proteger el golden.

---

## 🟢 Nit

### N1. R4: tras el cambio, `build_line` debería dejar de ser `pub(crate)`

- Después de R4, su único uso es `build_lines` (`domain/invoice.rs:381`). El otro uso es `pdf.rs:248`, el que se quita.
- Hacerla privada es el arreglo de fondo: así nadie vuelve a elegir el cálculo por línea, que descuadra (`invoice.rs:370-374`).
- El paso R4.1 («si este no tiene otro uso») queda resuelto: no lo tiene.

### N2. R1: lista de ficheros con un condicional innecesario

- doc:129 dice `src/types.ts (solo si Model se declara ahí)`.
- `Model` es `ReturnType<typeof useCumpleFactura>` (`src/useCumpleFactura.ts:798`), así que `renewPath` entra en el tipo sola y `types.ts` no se toca. Quitar esa línea.

### N3. R3: el golden añade dos cálculos de SHA hechos a mano más

- El paso R3.1 vuelve `file_sha256` `pub(crate)`.
- El paso R3.4 añade dos `Sha256::digest(std::fs::read(…))` con el hex hecho a mano, igual que `golden.rs:789-790` y :796-799. Puede usar `file_sha256` directamente.

### N4. R1: «Rust nunca sobrescribe» no es atómico

- `new_target` comprueba `target.exists()` y después hace `fs::write` (`export.rs:113-127`). Con dos peticiones casi simultáneas a la misma ruta, la segunda sobrescribe.
- `OpenOptions::create_new(true)` es la forma estándar y atómica de garantizarlo.
- R1 descansa sobre esta propiedad. Es barato dejarla cerrada en el mismo lote, o anotarla fuera de alcance.

### N5. El plan baja a código literal y es frágil ante desplazamientos de línea

- Ejemplos: la línea Rust exacta (doc:139), el texto completo de `ERRORS` (doc:140), la expresión de `errorText` (doc:141), el closure de `renewPath` (doc:147), el `format!` con `if` (doc:186) y el bloque Rust de R4 (doc:232-236).
- Es aceptable en el «Detailed Implementation Plan», pero ata el diseño a números de línea que se moverán en cuanto R1 a R4 se fusionen en paralelo.
- Mejor nombrar función e intención y dejar el código para el PR.

### N6. R6: no hay que ampliar el alcance en el frontend

- Rust (`stored_enum` en `db/mod.rs`) y el `try/catch` de `loadProducts` están justificados: sin él, `selectCompany` (`useCumpleFactura.ts:272`, `void loadProducts`) dejaría a la vista el catálogo de la empresa anterior.
- Solo un aviso: es endurecimiento ante una base editada a mano, y no debe crecer más allá de lo que describe el documento.

---

## Lo que está bien

- Ningún lote añade migraciones, dependencias ni `UPDATE` sobre tablas encadenadas. Las alternativas descartadas por necesitar migración (R4, R6) están bien descartadas.
- R4 reutiliza `build_lines`, la misma función del total guardado (`commercial_documents.rs:927-937`), en lugar de crear otro cálculo.
- R3 sigue el precedente de la copia (`fiscal.rs:87-88`). Confirmé que solo se guarda el hash del payload (`db/fiscal.rs:119-133`), así que no cambiar los payloads es correcto.
- El orden de los lotes y los ficheros que no se pisan están razonados.

No revisé el fondo legal de R5: los estados y el art. 16.1 son decisión de Ricardo. Tampoco ejecuté tests ni compilé, porque la revisión es de solo lectura.
Riesgo principal: M3. Hoy el cambio de `entity_id` en CSV y auditoría podría quedarse a medias sin que falle ningún test.

---

<!-- revisor: catalyst -->
# Inventive Catalyst Goldfish: Etapa 5, revisión inicial de alto nivel

**Documento revisado:** `docs/designs/2026-11-30-cumplefactura-revision-post-limpieza.md`

He comprobado estas afirmaciones contra el código y son correctas:
- `services/export.rs:119-123`: comprueba si el fichero existe y devuelve `"target file already exists"`.
- `src/lib/format.ts:390-403`: calcula la marca de tiempo una sola vez por cada llamada a `exportPaths`.
- `db/products.rs:66-70`: el comodín lee cualquier tipo desconocido como `Service`.
- `db/invoices.rs:915-920`: `stored_enum`.
- `services/libro_registro.rs:105-111` y `:157`.
- `commands/fiscal.rs:209` y `:255`, y `commands/libros.rs:58`: el `entity_id` guarda la ruta.
- Del payload solo se guarda el hash (`db/fiscal.rs:119`, `:132`).
- ContaPro rechaza fila a fila, no el fichero entero (`apps/contapro/src/lib/contabilidad/import.ts:186-188`, con `continue`).

R4 (usar `build_lines`) y R5 (solo documentación) no aceptan ningún falso compromiso.

---

### 1. 🟡 Major: R1 renueva la ruta solo cuando la exportación sale bien, así que el error que se quiere arreglar puede repetirse sin fin
- **Alcance afectado:** R1, pasos 6 a 8 (líneas 151-155 del documento) y texto de `target_file_exists` (línea 140).
- **Falso compromiso:** el plan solo renueva la ruta dentro de `onDone`, es decir, tras un éxito. En cambio, el mensaje nuevo promete «Vuelve a exportar: se usará un nombre nuevo». El documento trata el error como algo que solo se comunica, no como algo que se corrige.
  - Caso concreto: el usuario elige con `pickSavePath` (`src/useCumpleFactura.ts:198-205`) un fichero que ya existe, porque el diálogo de Windows ofrece reemplazarlo.
  - Rust lo rechaza (`export.rs:121-122`) y la ruta no cambia. Cada reintento vuelve a fallar con un mensaje que no es verdad.
  - El paso «R1, a mano» (línea 333) solo prueba el caso que sale bien.
- **Resolución propuesta (*Blessing in Disguise*):** que el propio fallo `target_file_exists` dispare la renovación, en el manejador de error de los mismos 8 sitios o en un único punto común. Así el mensaje sí se cumple. Hace falta un test de interfaz con una ruta que ya exista y dos intentos seguidos.
- **Costes secundarios:**
  - Se pierde el nombre que eligió el usuario y se sustituye por el de por defecto. Mejor conservar su nombre y añadir un sufijo o la marca de tiempo.
  - Hay un camino de error más que mantener.

### 2. 🟢 Nit: «calcular la ruta en Rust» se descarta por un coste que es menor de lo que dice el documento
- **Alcance afectado:** tabla de alternativas, fila R1 «Calcular la ruta en Rust» (línea 78).
- **Falso compromiso:** se descarta porque «cambia el contrato de 8 comandos». Sin embargo:
  - `ExportResult` ya devuelve `target_path` (`commands/fiscal.rs:212-213`). Rust podría escribir en una ruta libre y devolverla sin cambiar los parámetros de entrada.
  - El plan elegido reparte la regla «una ruta usada no vale otra vez» en 8 `onDone` de 3 hooks. Cada exportación nueva tendrá que acordarse de llamar a `renewPath`.
  - Además, `new_target` comprueba y escribe en dos pasos (`export.rs:121`, luego `:115`, con `fs::write`, que trunca). El propio repositorio ya cierra esa carrera con `create_new` (`services/verifactu.rs:96-105`). Dentro de la app el mutex `state.lock()` (`commands/fiscal.rs:199`) serializa las llamadas, pero no protege frente a dos instancias de la app.
- **Resolución propuesta (*Extraction / Self-Service*):** que `new_target` abra el fichero con `create_new(true)` y, si ya existe, pruebe con un sufijo (`-2`, `-3`…). La interfaz muestra `ExportResult.target_path`.
- **Costes secundarios:**
  - `audited_file_export` borra `target_path` si falla el registro (`db/fiscal.rs:187-188`). Tendría que conocer la ruta final.
  - La copia de seguridad usa `new_target` por separado (`db/mod.rs:275`).
  - Ajustes › Avanzado deja de enseñar exactamente la ruta que se escribe.
  - Para cerrar R1 basta con el hallazgo 1. Esto queda como endurecimiento opcional.

### 3. 🟢 Nit: R3 vuelve a leer del disco un fichero cuyo contenido ya tenía en memoria, y el payload sigue llevando la ruta
- **Alcance afectado:** R3, pasos 2 y 3 (líneas 208-209) y «Los payloads no cambian» (línea 66).
- **Falso compromiso:**
  - **Doble lectura:** `file_sha256(&target_path)` lee el fichero después de escribirlo. Pero `audited_file_export` ya pasa el resultado `W` de la escritura al registro (`db/fiscal.rs:178-183`). En el libro, `csv` ya está en memoria (`commands/libros.rs:41-46`).
  - **Hash débil:** el payload `{"target_path": …}` se guarda como hash, pero la entrada tiene poca entropía. Con el nombre de usuario y la marca de tiempo, que se deduce de `occurred_at`, alguien con la base puede adivinar la ruta y confirmarla.
- **Resolución propuesta (*Preliminary Action*):**
  - Que la función de escritura devuelva el SHA-256 de los bytes que escribe. Así no hay segunda lectura ni ventana entre escribir y leer.
  - Quitar `target_path` del payload, al menos en el evento del libro, que todavía no está en ninguna base (línea 29).
- **Costes secundarios:**
  - Cambia la firma de `export::write_*`.
  - La copia SQLite (`VACUUM`/backup) no está en memoria y seguiría necesitando leer el fichero.
  - Cambiar el payload altera hashes del golden y necesitaría otra aprobación de Ricardo.

### 4. 🟢 Nit: R6 acepta como inevitable que un producto dañado deje sin catálogo a toda la empresa
- **Alcance afectado:** Riesgos R6 (líneas 107-109) y paso 2 de R6 (línea 264).
- **Falso compromiso:** se da por hecho que la estrictez obliga a perder el catálogo entero. Dos casos lo muestran:
  - una fila corrupta;
  - una versión antigua abriendo una base que escribió otra más nueva.

  La decisión de Ricardo («debe dar error») se cumple igual con un error visible fila a fila.
- **Resolución propuesta (*Segmentation*):** decodificar cada fila por separado, devolver las válidas más el número de filas rechazadas y avisar con un toast.
- **Costes secundarios:**
  - Cambia la forma de la respuesta de `list_products` (`Vec<Product>` → struct) o hace falta otro canal para el aviso.
  - Un catálogo parcial puede esconder un producto.
  - Se aparta del criterio de todo o nada de `stored_enum` en facturas.

### 5. 🟢 Nit: R2 mezcla dos vocabularios en `tipo_operacion` y descarta la correspondencia parcial con un argumento demasiado amplio
- **Alcance afectado:** R2 (línea 65), fila de alternativas «Vocabulario de ContaPro donde exista» (línea 80) y Riesgos R2 (línea 95).
- **Falso compromiso:**
  - La columna ya es mixta: `venta_nacional` para S1 y códigos de la AEAT para el resto.
  - ContaPro acepta `venta_intra` y `exportacion` (`import.ts:20`).
  - Si solo E5 → `venta_intra` y E2 → `exportacion`, que son equivalencias uno a uno, y E1, E3, E4 y E6 conservan su código, no se pierde la distinción que importa para la prorrata. Así E5 y E2 se importarían en lugar de rechazarse.
  - El argumento «pierde la distinción entre E1 y E3/E4/E6» solo vale si todas las exentas se agrupan en un único valor de ContaPro.
- **Resolución propuesta (*Intermediary*):** una tabla de correspondencia por código: equivalente de ContaPro donde sea exacto y código de la AEAT en el resto.
- **Costes secundarios:**
  - La columna sigue siendo híbrida.
  - Quien lea el libro necesita conocer la tabla para ver E2 y E5.
  - Hay que confirmar que `venta_intra` en ContaPro equivale exactamente a E5.

---

No he leído `golden.rs`, `pdf.rs`, `commercial_documents.rs` ni la documentación legal de R5, así que no he comprobado esas citas. No he ejecutado nada.

El hallazgo 1 es el único que contradice directamente un objetivo del documento («que una exportación nunca falle por reutilizar una ruta»).