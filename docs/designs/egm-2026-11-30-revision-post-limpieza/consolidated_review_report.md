<!-- revisor: consolidated -->
# Informe consolidado de la revisión EGM: `docs/designs/2026-11-30-cumplefactura-revision-post-limpieza.md`

**Base:** worktree `r0` @ `7764f52`. El consolidador comprobó en el código las afirmaciones en las que los revisores se contradicen. Las referencias `doc:N` son líneas del documento de diseño; el resto de rutas son relativas a la raíz del repositorio.

## Contradicciones resueltas

| Tema | Postura de los revisores | Resolución y evidencia |
|---|---|---|
| Rechazo atribuido a Ricardo (doc:87) | design y structural: 🔴. intermediate: no bloquea. | Se queda en 🔴. La regla lo prohíbe de forma literal (`_externos/elephant-goldfish-2026-11/google__elephant-goldfish-model/resources/document_standards/feature-spec-standard.md:19-21`). Se arregla con una línea. |
| Falta de alternativas para R5 | structural: 🔴. design: 🟢. | Baja a 🟡. La regla pide que el documento evalúe alternativas en conjunto y lo hace en cinco de los seis lotes. |
| Ejemplo de R4 (doc:33) | comprehension y styleF: 🟡. intermediate: 🟢. | Se queda en 🟡, pero el arreglo es solo de texto. El helper `line` lleva un 10 % de descuento, un 21 % de IVA y un 15 % de IRPF (`src-tauri/src/db/commercial_documents.rs:1014-1030`), así que el test sí cuadra. Lo que es falso tal como está escrito es el texto de doc:33. |
| Milisegundos en la marca de tiempo | design: la causa no es la resolución. intermediate: siguen haciendo falta. | Las dos cosas son ciertas. El doble clic se debe a que la ruta vive en el estado de React (`src/lib/action.ts:29-46`). Aun así, dos tomas en el mismo segundo repiten nombre, porque `timestamp()` usa `.slice(0, 14)` (`src/lib/format.ts:355-357`). Los milisegundos se mantienen y se corrige la causa que da doc:19. |
| Atomicidad de `new_target` | zoom, catalyst y design: usar `create_new`. intermediate: dejarlo fuera de alcance. | Fuera de alcance, con una línea en el documento. `state.lock()` ya serializa las llamadas dentro de la app (`src-tauri/src/commands/fiscal.rs:199`). |
| Altitud del plan | zoom: demasiado código literal. readiness y styleD: hace falta más literal. | Se mantiene literal lo que elimina decisiones (SQL, filas esperadas y textos de error). Los números de línea se sustituyen por nombres de función. |
| `MASTER_LOG.md` en R5 | readiness: 🔴. codebase y styleD: 🟡. | 🟡. El fichero está en el repositorio del workspace, fuera de cualquier PR de lote, así que no bloquea ninguno. |
| `ORDER BY` de R2 | readiness: 🟡. codebase: 🔴. | 🔴. El test escrito en doc:192 falla con el SQL de doc:183, así que el implementador tendría que decidir qué cambiar. |
| «8 comandos» (doc:78) | comprehension: no cuadra. | Cuadra. Son 8 sitios de llamada y 7 claves, porque `pdf` lo comparten la factura y el documento comercial. El libro abre el diálogo en cada exportación (`src/useExports.ts:70-86`). |
| `golden.rs:29-39` | comprehension: sería un tercer cambio del golden. | Es un comentario `//!`, no la salida fijada del golden. |
| «Modo real» (doc:330) | comprehension: ¿envía a la AEAT? | No envía nada. Es WebDriver real sin `--allow-aeat` (`tools/run-regulatory-gate.ps1:11,98-114,149`; `tools/verify-tauri-desktop-e2e.mjs:1-10`). |

---

## 1. Tareas priorizadas

### 🔴 Blocker

**B1. Alternativas: rechazo atribuido a una persona (R6)**
- **Dónde:** doc:87.
- **Acción:**
  - Cambiar el motivo por uno técnico, por ejemplo: «Coherencia con `stored_enum` (`src-tauri/src/db/invoices.rs:915-920`): un valor desconocido es un error de lectura, no un valor por defecto silencioso. Hoy una base dañada queda oculta (`src-tauri/src/db/products.rs:66-70`).»
  - Añadir una fila «R6 | Decodificar fila a fila y avisar de las rechazadas | Cambia la respuesta de `list_products` (`Vec<Product>` → struct), rompe el criterio todo-o-nada de `stored_enum` y un catálogo parcial puede ocultar un producto».
  - Opcional: enlazar el acta de la decisión del golden que citan doc:7 y doc:101.
- **Evidencia:** `feature-spec-standard.md:19-21`.

**B2. R1: la ruta se renueva tarde, el objetivo «nunca falle» no se cumple y la regla queda repartida en 8 sitios**
- **Problema:**
  - `renewPath` solo corre en `onDone`, que se ejecuta tras un éxito (`src/lib/action.ts:39-44`).
  - Con un doble clic, las dos llamadas salen con la misma `paths[key]`.
  - Si la ruta ya existe, por ejemplo porque se eligió con `pickSavePath` (`src/useCumpleFactura.ts:198-205`), cada reintento vuelve a fallar. El mensaje de doc:140 («se usará un nombre nuevo») resulta falso.
- **Acción en el documento:**
  - **doc:64 y doc:146-155:** sustituir los pasos 5-8 por un único ayudante en `useCumpleFactura.ts`, junto a `setPath` (:183), por ejemplo `takePath(key)`.
    - Devuelve la ruta actual y la renueva antes del `invoke`, en la misma carpeta y con milisegundos.
    - Lee el valor de un `ref` sincronizado con `paths`, no del cierre del render.
    - Las 8 llamadas (`src/useExports.ts:47,59,64,66,89`, `src/useDocuments.ts:117`, `src/useVerifactu.ts:170,189`) pasan a `targetPath: takePath("…")`.
    - Desaparecen los `onDone`, las lambdas y `renewPath` en `Deps`.
    - Decir qué ocurre si `parentDir` devuelve `""`.
  - **doc:19:** la causa es que la ruta se guarda en el estado y se reutiliza. Los milisegundos solo evitan que dos tomas en el mismo segundo repitan nombre.
  - **doc:140:** texto neutro, válido también con el diálogo nativo: «Ya hay un fichero con ese nombre y CumpleFactura nunca lo sobrescribe. Elige otro nombre o vuelve a exportar.»
  - **doc:44:** «que una exportación no falle por reutilizar una ruta ya usada».
  - **doc:92:** quitar «mismo prefijo». Una ruta elegida a mano se sustituye por el nombre por defecto. Es aceptable porque Rust no sobrescribe.
  - **doc:77-78:** añadir la alternativa «tomar y renovar la ruta al invocar, en el frontend» como la elegida.
  - Decir que el libro usa el diálogo en cada exportación y que R1 no le afecta.
  - **Tests (doc:157-167):** test del ayudante con dos tomas seguidas y rutas distintas. Para el test de `exportPaths`, decir cómo se espera entre las dos llamadas.
  - **doc:333:** la prueba manual incluye el doble clic y un reintento tras `target_file_exists`.
- **Requisito:** necesita el OK de Bilel y Dabiz, porque cambia el comportamiento de la interfaz.

**B3. R2: el `ORDER BY` del plan no da el orden que espera el test, y la posición de la columna se describe de dos formas**
- **Problema:**
  - Con `ORDER BY 1 DESC, 2 DESC, 3, 4` sale `venta_nacional (21 %), E1, E5, N2, venta_nacional (0 %), S2`.
  - doc:192 espera `venta_nacional (0 %)` en segundo lugar.
  - doc:182 dice «quinta columna agrupada» y doc:183 dice «cuarta posición».
- **Acción:**
  - doc:182: «cuarta».
  - doc:183: escribir el SELECT completo y el closure con los índices nuevos. `row.get(3)` pasa a ser el `String` y las sumas pasan a 4-7; hoy son 3-6, en `src-tauri/src/services/libro_registro.rs:114-122`.
  - doc:192: corregir el orden esperado al que da el SQL (es lo más simple) o cambiar el SQL de forma explícita.
- **Evidencia:** `src-tauri/src/services/libro_registro.rs:105-125`.

**B4. R5: el contenido legal y la matriz quedan sin redactar, y las líneas citadas de la matriz no están desfasadas**
- **Problema:**
  - doc:285-298 da el mapa fila → tarea, pero no las columnas, el texto ni las citas de las 11 filas.
  - doc:318 dice «mismo criterio» sin texto.
  - `REGULATORY_EVIDENCE_MATRIX.md:68` es la frontera mTLS; el «manual» de esa fila se refiere a `tools/homolog-verifactu.mjs`.
  - La línea :89 ya describe la cola S4.
  - Solo :90 (tareas N2, L2) y quizá :73 (si cambia `REQUISITOS_SIF.md`) pueden estar desfasadas.
- **Acción:**
  - Escribir en el plan la tabla completa: columnas y texto literal de cada fila con su `archivo:línea`.
  - Sustituir «unas veinte filas» (doc:36) por la lista exacta.
  - Reescribir doc:37 y doc:318: tocar solo :90 y, si procede, :73, con el texto en inglés literal. :68 no se toca.
  - Ricardo valida los estados.

### 🟡 Major

**M1. R1: arreglar `database error` en Rust y separarlo como problema propio**
- **Por qué basta Rust:**
  - Si `db_error` (`src-tauri/src/db/mod.rs:330-332`) devuelve `database_error:{err}`, `splitCode` lo reconoce como código (`src/lib/tauri.ts:30-33`).
  - Como no está en `ERRORS`, cae en `src/i18n/es.ts:1043` y se muestra como error genérico con el detalle. Es lo que pide el plan, sin tocar `errorText`.
  - Ningún otro sitio depende del texto `database error`: solo aparece en `db/mod.rs:331` y en este documento.
- **Acción:**
  - Sustituir doc:141 por ese cambio en `db/mod.rs` y quitar el test de doc:162 o adaptarlo.
  - doc:272 pasa a comprobar el prefijo `database_error:`.
  - Sacar el defecto de Problema 1 (doc:20) a un problema y un objetivo propios.
  - doc:94: dar la cifra medida (unas 114 llamadas en 12 ficheros, según styleF) en lugar de «cientos, todos a mejor».
  - Declarar fuera de alcance los demás textos de Rust que siguen saliendo crudos: `export write error` y `export directory error` (`src-tauri/src/services/export.rs:114,125`), y `file read error` (`src-tauri/src/commands/fiscal.rs:750`).
- **Efecto extra:** R6 deja de depender de R1 para su mensaje.

**M2. R1: el PDF comercial no mostrará `target_file_exists`**
- **Problema:** `src-tauri/src/commands/commercial_documents.rs:116` envuelve cualquier error en `format!("io_error:{err}")`. Llegaría `io_error:target_file_exists`, y se vería el texto de `io_error` (`src/i18n/es.ts:966`).
- **Acción:** añadir a R1 un paso para que `target_file_exists` pase sin envolver en esa línea, y un test.

**M3. R2: `tipo_operacion` mezcla dos vocabularios y el consumidor declarado rechaza las filas**
- **Problema:**
  - El CSV se diseñó para ContaPro (`src-tauri/src/services/libro_registro.rs:3-6`).
  - ContaPro solo acepta `venta_nacional | venta_intra | exportacion | venta_exenta_int` (`apps/contapro/src/lib/contabilidad/import.ts:20,186-189`). Rechazaría E5 y E2.
- **Acción:**
  - **Reevaluar en doc:65 y doc:79-80:** `tipo_operacion` con el vocabulario de ContaPro donde la equivalencia sea exacta (S1, E5 → `venta_intra`, E2 → `exportacion`; confirmar las equivalencias) y una columna nueva al final con el código de la AEAT.
  - **Decidir y escribir** qué va en `tipo_operacion` para S2, N1 y N2.
  - **Consecuencia:** la cabecera de `testdata/golden/libro_expedidas.csv` cambia, así que el golden cambia y necesita el OK de Ricardo (contradice doc:65 y doc:195).
  - **Si se mantiene el diseño actual:** dejarlo como decisión explícita con motivo técnico (quitar «solo compensa si…») y añadir la regresión de importación en ContaPro.
  - **Textos que pasan a ser falsos y faltan en el plan:** `src/i18n/es.ts:189,191`, `src-tauri/src/commands/libros.rs:76`, `src-tauri/src/services/libro_registro.rs:3-6` y `MODULE_CONTRACT.md:50`.
  - **Riesgos:** actualizar doc:95-96.

**M4. R3: tomar el SHA de los bytes escritos y probar los comandos reales**
- **El patrón ya existe:** `write_commercial_document_pdf` devuelve `sha256_hex(&pdf)` (`src-tauri/src/services/pdf.rs:58-65`). `audited_file_export` pasa ese valor al closure de registro (`src-tauri/src/db/fiscal.rs:178-183`).
- **Acción, sustituyendo doc:207-212:**
  - `write_invoice_csv` y `write_fiscal_audit_json` (`src-tauri/src/services/export.rs:32,62`) devuelven el SHA de los bytes que ya tienen en memoria.
  - En el libro, el SHA sale de `csv` dentro del closure de escritura (`src-tauri/src/commands/libros.rs:41-46`).
  - Los closures pasan a ser `|tx, sha256|`.
- **Lo que evita:**
  - volver a leer el fichero;
  - hacer `file_sha256` `pub(crate)`;
  - que `libros.rs` importe una función de `commands::fiscal`;
  - los dos SHA hechos a mano en el golden.
- **Tests:**
  - Extraer bajo `invoice_export_csv` y `fiscal_audit_export` una función que reciba `conn`, como `export_libro_expedidas` (`src-tauri/src/commands/libros.rs:33`).
  - El golden llama a esas funciones en lugar de copiar los closures (`src-tauri/src/golden.rs:754-780`).
  - Un test por comando: `entity_id == SHA-256` y que no contenga la ruta.

**M5. R3: el payload sigue llevando `target_path`**
- **Problema:** doc:66 y doc:213 no dicen qué contiene el payload. Se guarda como `payload_hash` (`src-tauri/src/db/fiscal.rs:119-133,153`), y es un SHA-256 sin sal de un texto predecible: carpeta por defecto y marca de tiempo.
- **Acción:**
  - Decir en doc:66 que el payload contiene la ruta y solo se guarda su hash.
  - Quitar `target_path` del payload del libro, que es un evento nuevo y no lo fija el golden.
  - Anotar en Riesgos que en CSV y auditoría se acepta el riesgo de confirmar la ruta por fuerza bruta. Quitarla de esos dos payloads cambiaría hashes del golden.

**M6. Orden de los lotes: «ficheros disjuntos» es falso, y no se dice de dónde sale R6**
- **Problema:**
  - R2 (`src-tauri/src/commands/libros.rs:76`) y R3 (`src-tauri/src/commands/libros.rs:55-61`) tocan el mismo fichero.
  - R1 y R6 comparten `src/useCumpleFactura.ts`, `src/i18n/es.ts` y `src-tauri/src/db/tests.rs`.
- **Acción en doc:115-119:**
  - R3 detrás de R2.
  - R6 desde `cf/rc` después de fusionar R1, con la lista completa de ficheros compartidos.
  - Decir quién fusiona cada PR antes de doc:329.

**M7. R6: detalles sin resolver**
- **Acción:**
  - Quitar `src/i18n/es.ts` de doc:259, porque ningún paso lo toca.
  - doc:108: el aviso no es propio; es el genérico de `errorText`.
  - Explicar en Problema 6 (doc:38-40) el riesgo de dejar a la vista el catálogo de la empresa anterior (`src/useCumpleFactura.ts:272`).
  - Decir qué pasa tras guardar (`src/useCumpleFactura.ts:573-575`): el `catch` pondría `product = null` justo después de `setProduct(saved)`. Decidir también si se resetea `productForm` (:450-452).
  - doc:273: la ruta completa `crate::domain::product::ProductKind`, porque `src-tauri/src/db/tests.rs` no la importa (:528).
  - Dejar dicho que el `try/catch` no se amplía más allá de lo descrito.
  - doc:109: dar el número de tipos que existen hoy (dos: `Service` y `Product`).

**M8. R5: citas erróneas y `MASTER_LOG.md` fuera del repositorio**
- **Acción:**
  - **doc:312:** `src/shell/RemisionChip.tsx:30` es el aviso de más de una hora. El número de pendientes está en :38 (detalle del chip) y en :51 (`remision.avisoTitulo` con `{n}`).
  - **doc:317:** `</content>` está en `docs/legal/REQUISITOS_SIF.md:112`, no al final del fichero; detrás vienen «## Huso horario» (:114-116). Decir si la sección nueva va antes o después de esa.
  - **doc:281:** sacar `MASTER_LOG.md` de los ficheros del lote. Añadir un paso aparte, fuera del PR, con el texto literal de la nota, o quitarlo.

**M9. R5 sin alternativas en la tabla (doc:73-87)**
- **Acción:** añadir dos o tres filas con motivo técnico. Por ejemplo:
  - reescribir `REQUISITOS_SIF.md` entera;
  - marcar las filas como «obsoleta, pendiente de revisión»;
  - dejar la fila 11 en «no».

**M10. Verificación con órdenes ambiguas o más débiles que el CI**
- **Acción:**
  - **doc:326:** copiar las órdenes del CI (`cargo clippy --workspace --all-targets -- -D warnings`, según styleD en `.github/workflows/ci.yml`) y decir que se lanzan desde la raíz. Hay un `Cargo.toml` en la raíz y otro en `src-tauri/`.
  - **doc:321:** sustituir «el ledger» por `npm run validate:evidence-ledger` (`package.json:15`).
  - **doc:330:** «`tauri_desktop_e2e` en modo WebDriver real (sin `-SkipTauriBuild`); no envía nada a la AEAT».

**M11. Afirmaciones sin evidencia y trazabilidad del Problema**
- **doc:14:** añadir una tabla corta que lleve las entradas (3 cambios de texto y 5 preguntas) a cada Rn, o diga «descartada: motivo». Quitar «reales» y el recuento de investigadores.
- **doc:29:** dar el hecho comprobable, por ejemplo el commit del lote F y que no está en ninguna versión publicada. De esa frase depende doc:83.
- **doc:58:** citar cómo se verificó, por ejemplo con un grep, o quitar la frase.

**M12. R4: el ejemplo de doc:33 no se puede reproducir**
- **Acción en doc:33:** «Dos líneas de 1 × 15,00 € con un 10 % de descuento, un 21 % de IVA y un 15 % de IRPF. El PDF muestra "IVA 21 % 5,68 €" y "Total 28,61 €". El total ya sale de `total_cents` (`src-tauri/src/services/pdf.rs:273-276`); el descuadre está en la fila de IVA, que debería decir 5,67 €.»
- **Test (doc:246-248):** lo que prueba el cambio es `5,67` presente y `5,68` ausente; `(28,61 \200) Tj` ya pasa hoy.
- **Fuera de alcance:** añadir que `build_lines` no ajusta la retención por grupo: con el cálculo agregado saldría 4,05 y se guarda 4,06 (`src-tauri/src/domain/invoice.rs:394-412`).

**M13. Siglas y términos sin definir; los códigos de tarea chocan con las calificaciones de la AEAT**
- **Acción:**
  - Escribir «tarea S1», «tarea N1»… en doc:35-36, doc:285-296 y doc:316. Ahora mismo «7 → S1» se puede leer de dos maneras.
  - Añadir un glosario de una línea por término:
    - golden (qué compara y dónde está su salida esperada);
    - gate 16/16;
    - EGM, y el papel de Bilel y Dabiz;
    - RRSIF;
    - H3 y H5;
    - «huella», que significa la huella VERI*FACTU;
    - los lotes 0/F/A–E;
    - PR #26;
    - «7 confirmaciones», que son commits.
  - Precisar que los números de doc:285-296 son filas de la tabla de `REQUISITOS_SIF.md`.

### 🟢 Nit

- **N1.** Quitar doc:129 (`src/types.ts`). `Model` es `ReturnType<typeof useCumpleFactura>` (`src/useCumpleFactura.ts:798`).
- **N2.** R4:
  - doc:230 deja de ser condicional: `build_line` solo se usa en `src-tauri/src/services/pdf.rs:248`.
  - Tras el cambio, hacerla privada en `src-tauri/src/domain/invoice.rs`; su único uso pasa a ser :381.
  - Explicar el argumento `false` de `build_lines` y la conversión a `InvoicePdfLine` y `Row`.
- **N3.** Altitud: en doc:139-155, doc:183-186 y doc:232-236, nombrar la función y la intención. El número de línea queda como pista, porque se moverá al fusionar R1-R4.
- **N4.** Atomicidad y alternativa «calcular la ruta en Rust»:
  - Añadir a Fuera de alcance: «`new_target` comprueba y escribe en dos pasos (`src-tauri/src/services/export.rs:119-128`). Dentro de la app las llamadas van en serie por `state.lock()`. Dos instancias de la app no están cubiertas; el patrón `create_new` está en `src-tauri/src/services/verifactu.rs:94-105`».
  - En doc:78, el motivo pasa a ser: Ajustes muestra la ruta exacta, y `audited_file_export` (`src-tauri/src/db/fiscal.rs:187-188`) y la copia (`src-tauri/src/db/mod.rs:275`) necesitan conocer la ruta final. `ExportResult` ya devuelve `target_path`.
- **N5.** R2, tests y textos:
  - Decir si los datos se siembran por SQL, como `seed` (`src-tauri/src/services/libro_registro.rs:228-261`). Una línea S1 al 0 % podría no pasar `validate_vat_lines`.
  - Dar la semilla y los importes del test de la rectificativa E5.
  - Dar el texto final de `MODULE_CONTRACT.md:50`, que hoy no lleva paréntesis.
  - Explicar el cambio «art. 63.5 → 63.4» (doc:179).
- **N6.** R3, test del libro (doc:218):
  - calcular el SHA antes del `remove_file` (`src-tauri/src/commands/libros.rs:93`);
  - clonar `target_path`;
  - dar la consulta exacta sobre `audit_events`.
- **N7.** R3:
  - Paso 6 (doc:214): quitar el `pdf_exported` comercial, que usa el id del documento y no tiene que ver con R3. Justificar `libro_expedidas_exported` en el comentario `//!` (`src-tauri/src/golden.rs:29-39`).
  - doc:219: «la salida fijada solo cambia en los dos `entity_id` de `EVENTOS` (`src-tauri/src/golden.rs:1160` y `:1167`)».
- **N8.** Citas:
  - doc:24, «(:157)» → `src-tauri/src/services/libro_registro.rs:157`.
  - Usar una sola base de rutas en todo el documento: `src-tauri/src/…` frente a `services/…`, `golden.rs` sin carpeta y `apps/contapro/…` relativa al workspace.
- **N9.** Riesgos (doc:91-109): el mismo patrón para cada lote (Riesgo, Mitigación, Riesgo aceptado). R4 no tiene mitigación etiquetada. structural lo marcó como Major; se baja a Nit porque es de formato.
- **N10.** Estructura:
  - prefijo R1-R6 en Objetivos (doc:44-49) y en Fuera de alcance (doc:53-58);
  - la fecha (doc:4) frente a «decisiones 01/12» (doc:6);
  - referencias a R3, R5 y R6 antes de definirlos (doc:7-9);
  - decir si R5, que es solo documentación, también lleva PR en borrador (doc:62);
  - citar la fila 11 sin decir antes de qué tabla es (doc:9).
- **N11.** Estilo: cambiar juicios por hechos.
  - doc:18, «sin solución» → «sin indicar qué hacer».
  - doc:69, «no tapa» → «no impide cargar».
  - doc:77, «Sobra» → «Innecesario».
  - doc:83, «no cuesta nada» → «no exige corregir eventos ya escritos».
  - doc:85: «el cliente deja de ver la cuota por tipo».
  - doc:86: «exige reconstruir la tabla».
  - doc:96: la consecuencia en lugar de «peor».
  - doc:109: relacionar la última frase con la anterior o moverla.
  - doc:248: «debe fallar antes del cambio».
  - doc:316, «remite sola» → «remite automáticamente».
  - doc:62: quitar «pequeños».

---

## 2. Matriz de trazabilidad

| Revisor | Hallazgo bruto | Tarea |
|---|---|---|
| zoom | M1: `renewPath` en 8 sitios | B2 |
| zoom | M2: caso especial `database error:`; otros textos crudos | M1 |
| zoom | M3: el golden prueba su copia; CSV y auditoría sin test | M4 |
| zoom | M4: `tipo_operacion` con dos vocabularios | M3 |
| zoom | N1: `build_line` privada | N2 |
| zoom | N2: `types.ts` condicional | N1 |
| zoom | N3: SHA a mano en el golden | M4 |
| zoom | N4: comprobación y escritura no atómicas | N4 |
| zoom | N5: código literal y números de línea | N3 |
| zoom | N6: no ampliar el alcance de R6 en el frontend | M7 (restricción anotada) |
| catalyst | 1: la ruta no se renueva tras un fallo; mensaje falso | B2 |
| catalyst | 2: calcular la ruta en Rust y `create_new` | N4 |
| catalyst | 3a: doble lectura del fichero | M4 |
| catalyst | 3b: hash débil de la ruta en el payload | M5 |
| catalyst | 4: segmentar `list_products` por fila | B1 (fila de alternativa). El diseño se descarta: contradice la decisión todo-o-nada y cambia el contrato de `list_products`. |
| catalyst | 5: correspondencia parcial con ContaPro | M3 |
| comprehension | M1: R2 y R3 tocan `libros.rs` | M6 |
| comprehension | M2: S1/N1 como tarea y como calificación | M13 |
| comprehension | M3: no se sabe qué contiene el payload | M5 |
| comprehension | M4: «acciones no fijadas» | N7 |
| comprehension | M5: ejemplo de R4 no reproducible | M12 |
| comprehension | M6: «8 comandos» frente a 7 claves; el libro | B2 (aclarar el libro). La cifra en sí es correcta. |
| comprehension | M7: «modo real» | M10 |
| comprehension | M8: golden y gate sin definir | M13 |
| comprehension | Nits 1, 2, 4, 5, 6, 7 y 16 (EGM, lotes, huella, confirmaciones, H3/H5, RRSIF, PR #26) | M13 |
| comprehension | Nit 3: fila 11 citada antes de su tabla | N10 |
| comprehension | Nit 8: «un tercer tipo» | M7 |
| comprehension | Nits 9, 10 y 11: formato del timestamp, `parentDir("")`, `PathKey`/`exportPaths` | B2 |
| comprehension | Nit 12: art. 63.5 → 63.4 | N5 |
| comprehension | Nits 13 y 14: condicional de `build_line`, argumento `false` y `From`/`Into` | N2 |
| comprehension | Nit 15: «el ledger» | M10 |
| comprehension | Nit 17: catálogo de otra empresa | M7 |
| design | B1: rechazo atribuido a una persona | B1 |
| design | M1: doble clic; milisegundos | B2 |
| design | M2: R2 rompe la importación en ContaPro; faltan textos | M3 |
| design | Nits 1, 2 y 3: 8 sitios, rutas elegidas a mano, diálogo nativo | B2 |
| design | Nit 4: atomicidad | N4 |
| design | Nit 5: marca de tiempo en UTC | Descartado: fallo previo, fuera del alcance de R1. |
| design | Nit 6: `ORDER BY` debe incluir la calificación | B3 (ya la incluye; el fallo está en el orden esperado) |
| design | Nit 7: cita «(:157)» | N8 |
| design | Nit 8: hash de la ruta en el payload | M5 |
| design | Nit 9: ejemplo de R4; retención 4,05 frente a 4,06 | M12 |
| design | Nit 10: aviso de R6 no propio; reset del formulario; relanzar el error | M7 |
| design | Nit 11: R5 sin alternativas | M9 |
| structural | B1: rechazo atribuido a una persona | B1 |
| structural | B2: R5 sin alternativas | M9 (baja de 🔴) |
| structural | M1: forma de los riesgos; R4 sin mitigación | N9 (baja de 🟡) |
| structural | M2: las citas de la matriz no respaldan la afirmación | B4 |
| structural | M3: bases de ruta distintas | N8 |
| structural | M4: cita «(:157)» | N8 |
| structural | M5: problema 1 mezcla defectos; 3+5 → 6 | M1 y M11 |
| structural | N1, N2 y N3: objetivos sin etiqueta, metadatos, «seis lotes» | N10 |
| structural | N4: negrita de los riesgos | N9 |
| structural | N5: H3 y fecha sin definir | M13 |
| styleF | M1: ejemplo de R4 | M12 |
| styleF | M2: problema 1 mezcla defectos | M1 |
| styleF | M3: «cientos de sitios» | M1 |
| styleF | M4: doc:58 sin evidencia | M11 |
| styleF | M5: 3+5 → 6 | M11 |
| styleF | M6: doc:29 sin evidencia | M11 |
| styleF | M7: riesgo del catálogo de otra empresa | M7 |
| styleF | M8: «unas veinte filas» | B4 |
| styleF | N1 y N2: «huella», «confirmaciones» | M13 |
| styleF | N3: cita «(:157)» | N8 |
| styleF | N5: «nunca falle» | B2 |
| styleF | N7: el payload solo se guarda como hash | M5 |
| styleF | N4, N6 y N8-N14: juicios y coloquialismos | N11 |
| intermediate | M1: tomar la ruta al invocar | B2 |
| intermediate | M2: `database_error` en Rust | M1 |
| intermediate | M3: SHA del escritor; golden con el código real | M4 |
| intermediate | M4: un vocabulario por columna; textos de la interfaz | M3 |
| intermediate | M5: la matriz no dice «manual» | B4 |
| intermediate | Nit 1a: ejemplo de R4 | M12 |
| intermediate | Nit 1b: «8 comandos» | B2 |
| intermediate | Nit 1c: «modo real» | M10 |
| intermediate | Nit 1d: golden.rs:29-39 es un comentario | N7 |
| intermediate | Nit 2: texto de `target_file_exists` | B2 |
| intermediate | Nit 3: atomicidad fuera de alcance | N4 |
| intermediate | Nit 4: rutas elegidas a mano; UTC | B2 (UTC descartado) |
| intermediate | Nit 5: `build_line` privada | N2 |
| intermediate | Nit 6: «aviso propio» | M7 |
| intermediate | Nit 7: orden de los lotes | M6 |
| intermediate | Nit 8: altitud | N3 |
| intermediate | Nit 9: siglas | M13 |
| intermediate | Nit 10: B1 con motivo técnico | B1 |
| readiness | B1: contenido de la sección de R5 sin escribir | B4 |
| readiness | B2: matriz «mismo criterio», línea 89/90 | B4 |
| readiness | B3: `MASTER_LOG.md` sin paso | M8 (baja de 🔴) |
| readiness | M1: ficheros no disjuntos | M6 |
| readiness | M2: rama de origen de R6; quién fusiona | M6 |
| readiness | M3: orden del test frente al `ORDER BY` | B3 |
| readiness | M4: quinta o cuarta columna; índices | B3 |
| readiness | M5: `es.ts` en R6 sin paso | M7 |
| readiness | M6: sin test de los comandos de `fiscal.rs` | M4 |
| readiness | Nit: `types.ts` | N1 |
| readiness | Nits: `Deps` y lambdas en `onDone`, `savePdf` sin `onDone`, espera de 2 ms | B2 (sin objeto con `takePath`, salvo la espera) |
| readiness | Nits: test 2 de R2, `MODULE_CONTRACT.md` | N5 |
| readiness | Nit: test de R3 borra el CSV | N6 |
| readiness | Nit: paso 6 de R3 | N7 |
| readiness | Nit: condicional de R4 | N2 |
| readiness | Nit: el test de R4 (28,61 ya pasa) | M12 |
| readiness | Nit: RemisionChip:30 | M8 |
| readiness | Nit: carpeta de cargo | M10 |
| codebase | 1: `ORDER BY` y columnas | B3 |
| codebase | 2: texto de `target_file_exists` frente a `onDone` | B2 |
| codebase | 3: ficheros no disjuntos | M6 |
| codebase | 4: `io_error` en el PDF comercial | M2 |
| codebase | 5: `fiscal.rs` sin test | M4 |
| codebase | 6: R1 sin test automático | B2 |
| codebase | 7: comentario de `libro_registro.rs:3-6` | M3 |
| codebase | 8: R5 deja la redacción al implementador | B4 |
| codebase | 9: cita RemisionChip:30 | M8 |
| codebase | 10: `</content>` en :112 | M8 |
| codebase | 11: `MASTER_LOG.md` fuera del repositorio | M8 |
| codebase | 12: `types.ts` | N1 |
| codebase | 13: setters sin envolver; tipo en `Deps` | B2 (sin objeto) |
| codebase | 14, 15 y 16: `es.ts`, import de `ProductKind`, `loadProducts` tras guardar | M7 |
| codebase | 17: test del libro | N6 |
| codebase | 18 y 19: semilla del test, `MODULE_CONTRACT.md:50` | N5 |
| codebase | 20: import condicional | N2 |
| codebase | 21: «el ledger» | M10 |
| styleD | Ficheros disjuntos | M6 |
| styleD | Quinta o cuarta columna | B3 |
| styleD | `onDone` sin cuerpo | B2 (sin objeto) |
| styleD | Clippy más débil que el CI | M10 |
| styleD | «El ledger» | M10 |
| styleD | `MASTER_LOG.md` | M8 |
| styleD | «Modo real» | M10 |
| styleD | `types.ts` | N1 |
| styleD | Condicional de `build_line` | N2 |
| styleD | «Hoy falla» | N11 |
| styleD | `</content>` | M8 |
| styleD | «Esos dos cambios» | N7 |
| styleD | Paso 6 de R3 | N7 |
| styleD | Orden de las operaciones en el test de R3 | N6 |
| styleD | Motivo incompleto del orden de R6 | M6 |
| styleD | Códigos y números de fila | M13 |
| styleD | «Remite sola» | N11 |

## 3. Revisores fallidos

Ninguno. Los diez informes (zoom, catalyst, comprehension, design, structural, styleF, intermediate, readiness, codebase, styleD) llegaron con contenido.

Faltan comprobaciones, según dicen los propios revisores:
- comprehension no abrió el código;
- catalyst no leyó `golden.rs`, `pdf.rs` ni `commercial_documents.rs`;
- nadie comprobó el fondo legal de R5 (art. 16.1 RRSIF, art. 63.4) ni ejecutó ningún test.

---

No ejecuté nada. No comprobé el comando de clippy en `ci.yml` (lo cito de styleD), ni las equivalencias exactas de ContaPro para E5 y E2, ni si una línea S1 al 0 % pasa la validación.

Riesgo: B2 y M3 cambian el diseño. B2 necesita el OK de Bilel y Dabiz, y M3 cambia el golden, así que necesita el OK de Ricardo. B4 es contenido legal que debe validar Ricardo.