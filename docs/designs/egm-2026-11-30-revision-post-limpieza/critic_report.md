<!-- revisor: design -->
# Revisión del Design Critic (etapa 7): `2026-11-30-cumplefactura-revision-post-limpieza.md`, líneas 1-110

**Veredicto:** el documento está bien fundado. Comprobé contra el código las citas principales y casi todas son exactas: `format.ts:390-403`, `export.rs:119-123`, `libro_registro.rs:105-111`, `tax.rs:151-156`, `fiscal.rs:87-90/209/255`, `libros.rs:58`, `pdf.rs:243-255`, `commercial_documents.rs:926-937`, `products.rs:67-70`, `invoices.rs:915-920`, `audit.rs:127-141`, `golden.rs:754-780`, `es.ts:1042` y `import.ts:20, 179-193`.

Hay un incumplimiento formal del estándar y dos fallos de diseño: R1 no cumple su propio objetivo en el doble clic, y R2 rompe el uso principal del CSV.

---

### 🔴 Blocker

**B1. La regla de alternativas del estándar no se cumple.**
- **Dónde:** documento:87 (R6, «Dejar el comodín | Ricardo lo descartó»). También documento:7-9 y :101 («con aprobación de Ricardo»).
- **Qué falla:** el estándar (`feature-spec-standard.md:19-21`) prohíbe atribuir un rechazo a una persona sin enlazar su issue, discusión o PR. La fila de R6 no da ninguna razón técnica, solo la preferencia de una persona. Por la letra del estándar, el documento falla.
- **Recomendación:** el arreglo es trivial. Basta con enlazar la decisión (acta, issue o PR) o añadir el motivo técnico, por ejemplo: «consistencia con `vat_treatment_column` (`invoices.rs:1117`): un valor desconocido es un error de lectura, no un valor por defecto silencioso». Lo mismo vale para el cambio del golden en R3.

### 🟡 Major

**M1. R1 no evita el fallo del doble clic. El diagnóstico de los milisegundos es erróneo.**
- **Dónde:** documento:19, :44 y :64. Código: `useCumpleFactura.ts:154/187`, `useExports.ts:46-91`, `lib/action.ts:29-46`.
- **Por qué falla:** la ruta no se calcula al pulsar. Vive en el estado de React (`paths`) y la acción la captura al renderizar. Si se pulsa dos veces antes de que vuelva la primera llamada, salen dos `invoke` con la misma ruta, sea cual sea la resolución de la marca de tiempo.
  - Rust serializa las dos llamadas por el bloqueo de la conexión (`state.lock()`), así que la segunda siempre da `target_file_exists`.
  - Renovar la ruta tras el éxito llega tarde, y los milisegundos no cambian nada.
  - El objetivo de :44, «nunca falle», no se cumple.
- **Recomendación:**
  - Desactivar el botón mientras la acción está en curso; `action` no tiene ninguna protección de «ocupado».
  - O calcular la marca de tiempo en el momento del `invoke` cuando la ruta es la de por defecto.
  - Quitar de :19 la frase «la marca solo tiene segundos» como causa.
  - Añadir esta alternativa a la tabla: «calcular la ruta al pulsar, en el frontend» no se evaluó, y es distinta de «calcular la ruta en Rust».

**M2. R2 rompe el uso principal del CSV del libro y la elección frente a las alternativas está mal justificada.**
- **Dónde:** documento:65, :79-80 y :95-97. Código: `libro_registro.rs:4-6`, `es.ts:189` y `:191`, `contapro/.../import.ts:20, 186-188`.
- **El CSV se diseñó para ContaPro:** el módulo dice que su formato está «pensado para el importador de ContaPro», y la interfaz promete «Se puede importar en ContaPro». Con R2, las filas E5 y E2 dejan de importarse. Sin embargo, ContaPro sí tiene `venta_intra`, `exportacion` y `venta_exenta_int`.
- **La columna mezcla dos vocabularios:** `tipo_operacion` llevaría a la vez el vocabulario de ContaPro (`venta_nacional`) y códigos de la AEAT.
- **El rechazo de la alternativa de :79 es débil:**
  - «Cambia el formato y el golden»: añadir una columna al final no rompe ContaPro, que ignora las columnas que no conoce (`libro_registro.rs:6`).
  - «S2, N1 y N2 no tienen equivalente»: le pasa igual a la opción elegida.
  - «Solo compensa si es libro oficial»: no es un argumento técnico.
- **La alternativa de :80 se descarta por perder la distinción E1 frente a E3/E4/E6,** pero la columna nueva de :79 conserva esa distinción. La combinación de las dos alternativas (vocabulario de ContaPro en `tipo_operacion` y código AEAT en una columna nueva) resuelve ambas cosas.
- **Faltan textos por actualizar:** el plan no menciona cambiar `es.ts:189/191` ni la nota de `libros.rs:76` («una por tipo impositivo»), que pasarían a ser falsos.
- **Recomendación:** reevaluar con esta combinación. Si se mantiene R2, añadir a la lista de cambios los textos de la interfaz y la regresión de importación en ContaPro de E5 y E2.

### 🟢 Nit

1. **R1, alcance incompleto.**
   - **Dónde:** documento:64; `useDocuments.ts:117`, `useVerifactu.ts:170/189`, `useExports.ts`.
   - **Qué falta:** `paths.pdf` lo comparten la factura y el PDF comercial, y hay 8 sitios de llamada repartidos en tres hooks. Hay que listarlos. Si solo se renueva en `useExports`, el PDF comercial sigue fallando.
2. **R1 pisa las rutas elegidas a mano.**
   - **Dónde:** documento:92, frente a `useCumpleFactura.ts:198-204`.
   - **Qué falla:** una ruta elegida con el diálogo de Ajustes se sustituye por el nombre por defecto. La mitigación «mismo prefijo» es falsa para nombres personalizados.
3. **R1, error con el diálogo nativo.**
   - **Dónde:** `useExports.ts:74-81`, `useCumpleFactura.ts:198`.
   - **Qué falla:** con el diálogo nativo (libro y `pickSavePath`), el sistema pregunta «¿reemplazar?», el usuario acepta y Rust responde igualmente `target_file_exists`. El texto en español debería pedir otro nombre.
4. **R1, comprobación y escritura no atómicas.**
   - **Dónde:** `export.rs:121-125`.
   - **Qué falla:** se comprueba `exists()` y luego `fs::write`, que trunca. Es barato pasar a `create_new`, como ya hace `verifactu.rs:96-107`, y que esa sea la fuente del código `target_file_exists`.
5. **R1, marca de tiempo en UTC.**
   - **Dónde:** `format.ts:355-357`.
   - **Qué falla:** usa `toISOString()`, así que el nombre del fichero lleva la hora UTC, no la local. Es un fallo previo, pero R1 toca esta función.
6. **R2, orden de las filas.**
   - **Dónde:** `libro_registro.rs:111`.
   - **Qué falta:** si se añade la calificación al `GROUP BY`, el `ORDER BY` debe incluirla para que el orden de filas sea determinista en los tests exactos que anuncia :98.
7. **R2, cita ambigua.**
   - **Dónde:** documento:24.
   - **Qué falla:** «(:157)» parece referirse a `domain/tax.rs`, pero la línea correcta es `libro_registro.rs:157`.
8. **R3, hash de la ruta en el payload.**
   - **Dónde:** documento:66.
   - **Qué ocurre:** el payload sigue llevando `target_path`, y su `payload_hash` es un SHA-256 sin sal de un texto predecible (carpeta por defecto más marca de tiempo). Se puede confirmar por fuerza bruta.
   - **Recomendación:** es un riesgo bajo, pero conviene decirlo, sobre todo porque :82 rechaza el «hash de la ruta» como alternativa.
9. **R4, ejemplo incompleto.**
   - **Dónde:** documento:33.
   - **Qué falta:** el ejemplo solo se reproduce con dos líneas de 1 × 15,00 € y un 15 % de IRPF: 27,00 + 5,67 − 4,06 = 28,61. Con una sola línea de cantidad 2, el resultado es idéntico en el PDF y en lo guardado (`invoice.rs:333-338`). Hay que indicar las líneas y el IRPF.
   - **Observación fuera de alcance:** `build_lines` (`invoice.rs:394-412`) cuadra el IVA y el recargo por grupo, pero no la retención. Con agregado, la retención sería 4,05; se guarda 4,06.
10. **R6, el aviso no será propio.**
    - **Dónde:** documento:108.
    - **Qué falla:** `stored_enum` produce `FromSqlConversionFailure`, que pasa por `db_error` y, tras R1, llega como error genérico. Si se quiere un mensaje propio, hay que mapearlo en `loadProducts`.
    - **Qué más falta:**
      - Al vaciar el catálogo, resetear también `product` y `productForm` (`useCumpleFactura.ts:450-452`).
      - Decidir si `loadProducts` relanza el error: tras guardar un producto (`:575`), relanzarlo convertiría un guardado correcto en un aviso de error.
    - **Comprobado:** el riesgo histórico es nulo. `as_str` siempre ha escrito «Service» y «Product».
11. **R5 no tiene alternativas en la tabla.** Por ejemplo, marcar la fila como «obsoleta, pendiente de revisión» en lugar de proponer un estado nuevo.

---

No comprobé el contenido de `REQUISITOS_SIF.md`, salvo la fila 11 y la línea 19, ni las líneas de la matriz, ni las líneas 110 en adelante del documento (tests y plan por lote). No ejecuté nada. M1 sale de leer el código, no de probarlo en la app.

---

<!-- revisor: structural -->
# Revisión estructural (Structural Goldfish): `2026-11-30-cumplefactura-revision-post-limpieza.md`, líneas 1-110

**Modo:** REVIEW · **Estándar:** `feature-spec-standard.md` · **Alcance:** líneas 1-110

## Mapa de encabezados

```
H1  Revisión tras la limpieza de código (R1–R6)        :1
    [bloque de metadatos en lista]                      :3-10
H2  Problema                                            :12
H2  Objetivos                                           :42
H2  Fuera de alcance                                    :51
H2  Arquitectura propuesta                              :60
H2  Alternativas consideradas                           :71
H2  Riesgos y mitigaciones                              :89
```

**Comparación con el estándar:**

| Sección del estándar | Sección del documento |
|---|---|
| Problem Statement | Problema |
| Goals & Non-Goals | Objetivos + Fuera de alcance |
| Proposed Architecture | Arquitectura propuesta |
| Alternatives Considered | Alternativas consideradas |
| Risks & Mitigations | Riesgos y mitigaciones |

Todas las secciones obligatorias están. No hay saltos de nivel: solo H1 y H2, en orden lógico.

## Hallazgos

### 🔴 Blocker

**B1. Alternativas: un rechazo se atribuye a una persona sin enlazar dónde lo decidió.**
- **Dónde:** Alternativas consideradas, `:87`, fila R6 «Dejar el comodín», motivo «Ricardo lo descartó: quiere el mismo criterio que los demás enums».
- **Problema:** la Regla de Alternativas (`feature-spec-standard.md:19-21`) prohíbe atribuir un rechazo a un responsable sin enlazar su issue, discusión o PR. El metadato `:8` solo repite la decisión, sin enlace.
- **Qué falta:** un motivo técnico concreto. Por ejemplo: coherencia con `stored_enum` (`src-tauri/src/db/invoices.rs:915-920`) y que hoy una base corrupta queda oculta (`src-tauri/src/db/products.rs:66-70`). O bien el enlace a la decisión.

**B2. Alternativas: falta R5.**
- **Dónde:** tabla `:73-87`. Hay filas para R1, R2, R3, R4 y R6, pero ninguna para R5.
- **Problema:** el estándar exige evaluar alternativas (`feature-spec-standard.md:15-18`). R5 tiene alternativas reales que conviene rechazar con motivo. Por ejemplo: reescribir `REQUISITOS_SIF.md` entera en vez de añadir una sección, dejar las filas en «no», o marcar la fila 11 como «sí» y no como «parcial».
- **Por qué pesa:** el propio riesgo de R5 (`:106`) dice que el cambio de estado puede leerse como afirmación de cumplimiento.

### 🟡 Major

**M1. La sección de riesgos no sigue una sola forma, y algunos riesgos no tienen mitigación.**
- **Dónde:** Riesgos y mitigaciones, `:91-109`.
- **Cómo varía la forma:**
  - R1 (`:91`) pone en negrita solo «R1», sin dos puntos, y sigue con texto.
  - R2 (`:95`) usa «**R2:**» con texto en la misma línea.
  - R3 (`:99`) usa «**R3:**» sin texto, solo con subviñetas.
  - R5 (`:106`) lo dice todo en una línea, con la mitigación dentro.
- **Mitigación etiquetada:** solo R1 (`:92`), R5 (`:106`) y R6 (`:108`) dicen «Mitigación:». R2, R3 y R4 no la etiquetan.
- **R4 (`:103-105`) no tiene mitigación:** solo justifica que el riesgo se acepta.
- **Cambio propuesto:** dar a cada lote el mismo patrón, con sus subviñetas «Riesgo», «Mitigación» y «Riesgo aceptado».

**M2. Las citas de la matriz no respaldan lo que se afirma.**
- **Dónde:** Problema 5, `:37`, «La matriz `REGULATORY_EVIDENCE_MATRIX.md` (:68, :73, :90) arrastra lo mismo».
- **Qué dice cada línea citada:**
  - `REGULATORY_EVIDENCE_MATRIX.md:68` es la frontera mTLS. La palabra «manual» se refiere a `tools/homolog-verifactu.mjs`, no al envío.
  - `:73` es la revisión SIF y la declaración responsable.
  - `:90` trata de la identificación `SistemaInformatico`.
- **Contradicción:** la línea `:89` ya describe la cola automática S4. Ninguna de las tres líneas citadas dice que el envío sea manual.
- **Cambio propuesto:** citar las líneas que de verdad están desfasadas, o reformular la afirmación.

**M3. Las rutas de las citas tienen bases distintas, y un lector nuevo no puede resolverlas.**
- **Rutas Rust sin prefijo:**
  - `services/export.rs` (`:18`), `services/libro_registro.rs` (`:22`), `domain/tax.rs` (`:23`), `commands/fiscal.rs` (`:27`), `db/products.rs` (`:38`) y otras.
  - En el repositorio viven en `src-tauri/src/…`.
- **Rutas TypeScript completas:** `src/lib/format.ts` (`:17`) y `src/i18n/es.ts` (`:20`) llevan la ruta desde la raíz.
- **Otras bases:**
  - `golden.rs:754-780` (`:101`) y `libro_registro.rs:313-324` (`:98`) van sin carpeta.
  - `apps/contapro/src/lib/...` (`:95`) es relativa al workspace, no al repositorio.
- **Cambio propuesto:** una sola base, por ejemplo la raíz del repositorio. Para las rutas de otro proyecto, ruta absoluta o la ruta del workspace marcada como tal.

**M4. Cita ambigua «(:157)».**
- **Dónde:** Problema 2, `:24`.
- **Problema:** la cita anterior es `domain/tax.rs:151-156` (`:23`), así que «:157» parece de `tax.rs`. Allí solo hay un `}`.
- **Qué debería decir:** el `venta_nacional` fijo está en `src-tauri/src/services/libro_registro.rs:157`.
- **Cambio propuesto:** poner el fichero completo.

**M5. La lista de Problema no casa con su introducción ni con los lotes.**
- **Recuento:** `:14` anuncia «tres cambios visibles de texto y cinco preguntas abiertas», de los que salen «seis problemas reales». No se ve qué entrada sale de cada una.
- **Problema 1 mezcla dos defectos (`:16-20`):**
  - la ruta reutilizada;
  - `database error: …` crudo, que la viñeta introduce con «Por otro lado».
- **Consecuencia:** el segundo defecto no tiene objetivo propio en `:44`, aunque la arquitectura sí lo trata (`:64`, `errorText`).
- **Numeración implícita:** los problemas van numerados del 1 al 6 sin decir que corresponden a R1-R6.

### 🟢 Nit

**N1. Objetivos no está etiquetado por lote.**
- **Dónde:** Objetivos `:44-49` y Fuera de alcance `:53-58`.
- **Problema:** Arquitectura (`:64-69`) y Riesgos (`:91-109`) llevan prefijo R1-R6; estas dos secciones no. Hay que deducir el orden.

**N2. Los metadatos tienen fechas y referencias que se adelantan.**
- **Fechas:** «Fecha: 30/11/2026» (`:4`) convive con «Decisiones de Ricardo (01/12)» (`:6`), sin decir que el documento se revisó después.
- **Referencias adelantadas:** las decisiones citan R3, R6 y R5 (`:7-9`) antes de que se definan, en `:62-69`.

**N3. «Seis lotes pequeños» sin decir que uno es solo documentación.**
- **Dónde:** `:62`.
- **Problema:** R5 no lleva código. No se dice si también lleva «PR en borrador contra `cf/rc`» como los demás.

**N4. La negrita de los riesgos no es uniforme.**
- **Dónde:** `:91` frente a `:95` y `:99`.
- **Problema:** dentro de la negrita, unas veces hay dos puntos y otras no. Es parte de M1, pero aquí solo se señala el formato.

**N5. Se cita «Problema 4» sin enlace ni ancla a otros documentos.**
- **Dónde:** `:56` y `:57`.
- **Problema:** «H3» (`:56`) y «antes del 26/11/2026» (`:57`) remiten a tareas o hitos que no se definen en el alcance revisado.

## Comprobaciones superadas

- **Citas que apuntan al código descrito:**
  - `src/lib/format.ts:390-403`
  - `src-tauri/src/services/export.rs:119-123`
  - `src/i18n/es.ts:1042`
  - `src-tauri/src/services/libro_registro.rs:105-111` y `:313-324`
  - `src-tauri/src/domain/tax.rs:151-156`
  - `src-tauri/src/services/verifactu.rs:575-582`
  - `src-tauri/src/commands/fiscal.rs:87-90`, `:209` y `:255`
  - `src-tauri/src/commands/libros.rs:58`
  - `src-tauri/src/services/pdf.rs:243-255`
  - `src-tauri/src/db/commercial_documents.rs:926-937`
  - `src-tauri/src/db/products.rs:67-70`
  - `src-tauri/src/db/invoices.rs:915-920`
  - `src-tauri/src/services/audit.rs:127-141`
  - `src-tauri/src/golden.rs:754-780`
  - `docs/legal/REQUISITOS_SIF.md:19` y fila 11 (`:37`)
- **Formato Markdown:**
  - la tabla de alternativas está bien formada (`:73-87`), con cabecera, separador y tres columnas en cada fila;
  - no hay bloques de código sin cerrar;
  - las viñetas son coherentes (`-` en todo el documento, salvo la lista numerada de Problema).

No revisé nada después de la línea 110, por ejemplo si hay plan de pruebas. Tampoco comprobé el contenido legal ni que el código haga lo que el documento describe; solo que las citas existen.

---

<!-- revisor: styleF -->
# Informe Style Goldfish: revisión editorial (modo REVIEW)

**Documento:** `docs/designs/2026-11-30-cumplefactura-revision-post-limpieza.md`, líneas 1-110
**Comprobado contra el código:** `src/lib/format.ts:390-403`, `services/export.rs:119-123`, `src/i18n/es.ts:1042`, `services/libro_registro.rs:104-111` y `:157`, `domain/tax.rs:151-157`, `commands/fiscal.rs:88-90`, `:209`, `:256`, `commands/libros.rs:59`, `db/products.rs:66-70`, `db/invoices.rs:915-920`, `services/pdf.rs:243-255`, `db/commercial_documents.rs:926-937`, `db/fiscal.rs:153`. Las citas coinciden con el código salvo lo que se indica abajo.

No hay Blockers. El documento es directo y casi todo lo que afirma lleva cita. Los problemas son de calibración y de trazabilidad.

---

## 🟡 Major

### M1. El ejemplo numérico de R4 no permite reproducir el total
**Ubicación:** línea 33.
**Motivo:** con 2 × 15,00 € y un 10 % de descuento la base es 27,00 €. Con IVA de 5,68 € el total sería 32,68 €, no 28,61 €. La cifra 28,61 € solo sale si se resta una retención (por ejemplo, IRPF 15 % calculado línea a línea: 27,00 + 5,67 − 4,06). El texto no menciona ninguna retención. Además, «2 × 15,00» no aclara si son dos líneas o una línea con cantidad 2. Si es una sola línea, el cálculo línea a línea no se diferencia del agrupado y el ejemplo no muestra el defecto.
**Acción:** CALIBRATE. Dar todos los datos de entrada: número de líneas, cantidad, descuento e IRPF. Poner los dos totales, el del PDF y el guardado, para que cualquiera pueda comprobarlos.

### M2. El problema 1 mezcla dos defectos distintos y uno de ellos no tiene objetivo
**Ubicación:** línea 20 (problema 1), línea 44 (Objetivos) y línea 64 (R1).
**Motivo:** el texto sobre `database error: …` empieza con «Por otro lado» y no tiene relación con las rutas de exportación. Aun así va dentro del problema 1 y dentro del lote R1. Ningún objetivo de la línea 44 lo cubre. Según la línea 94, el cambio afecta a todos los `db_error`. Es un alcance mucho mayor que «rutas de exportación» y queda escondido dentro de ese lote.
**Acción:** separarlo como problema y objetivo propios, o como subapartado explícito de R1, y nombrar su alcance.

### M3. «Cientos de sitios, todos a mejor» no está medido y es una opinión
**Ubicación:** línea 94.
**Motivo:** en `src-tauri/src/db/` hay unas 114 apariciones de `db_error` y `map_err(db_err` repartidas en 12 ficheros, no «cientos». «Todos a mejor» es una valoración, no un hecho. Además, `es.ts:1042` ya manda al mensaje genérico los textos largos o con `a_b`, así que «antes salían crudos» solo vale para los mensajes cortos.
**Acción:** CALIBRATE. Sustituir por la cifra medida y por el efecto concreto, por ejemplo: «los mensajes `database error:` de menos de 140 caracteres pasan de mostrarse en crudo a mostrarse como error genérico con detalle».

### M4. «Está verificado que no tiene efectos» no dice cómo se verificó
**Ubicación:** línea 58.
**Motivo:** afirma algo sobre el comportamiento actual sin citar ninguna prueba. No dice quién lo verificó, cómo ni con qué fichero o línea.
**Acción:** CALIBRATE. Citar la evidencia, por ejemplo «el texto de `--help` no lo lee ningún script ni test (grep …)», o eliminar la frase.

### M5. No se puede seguir el paso de «3 + 5» entradas a «6 problemas»
**Ubicación:** línea 14.
**Motivo:** el texto parte de «tres cambios visibles de texto y cinco preguntas abiertas» y termina en «seis problemas reales». No dice qué entradas se convirtieron en cada problema ni cuáles se descartaron, ni por qué. Un lector nuevo no puede comprobar que no falta nada. «Reales» sobra. Contar cuántos investigadores y verificadores hubo es narración del proceso y no ayuda a decidir nada.
**Acción:** añadir una tabla corta (entrada → problema Rn o «descartada: motivo»). Quitar «reales» y la frase de los investigadores, o pasarla a un pie.

### M6. «Todavía no está en ninguna base real» no se puede comprobar
**Ubicación:** línea 29 (y de ella depende la línea 83: «arreglarlo ahora no cuesta nada»).
**Motivo:** el argumento principal de R3 descansa en esta frase y no se aporta ninguna prueba. No dice si se apoya en que `cf/rc` aún no está en `main`, en que no se ha publicado ninguna versión, o en otra cosa.
**Acción:** CALIBRATE. Dar el hecho comprobable, por ejemplo: «el evento entró en el lote F (`<commit>`), que no está en ninguna versión publicada».

### M7. El objetivo de R6 menciona un riesgo que no está en el problema
**Ubicación:** línea 49 («sin dejar a la vista el catálogo de otra empresa»).
**Motivo:** el problema 6 (líneas 38-40) no habla de mostrar el catálogo de otra empresa. El motivo solo se deduce de la línea 69 («`loadProducts` vacía el catálogo si falla»). El lector no sabe si se trata de un defecto que existe hoy o de un riesgo nuevo que introduce R6.
**Acción:** explicar en el problema 6 el mecanismo concreto: al fallar la carga, sigue visible el catálogo de la empresa anterior.

### M8. «Unas veinte filas» es impreciso en el lote de documentación legal
**Ubicación:** línea 36.
**Motivo:** R5 trata texto con efecto legal y la cifra es aproximada. La lista de tareas (N1–N4, S1–S4, D9, L2, X1, P2, G1) no se corresponde con números de fila.
**Acción:** CALIBRATE. Dar el número exacto de filas o la lista de filas.

---

## 🟢 Nit

| # | Línea | Texto | Motivo y acción |
|---|---|---|---|
| N1 | 14 | «Ninguno rompe la huella» | «Huella» puede significar la huella VERI*FACTU o el `chain_hash` de auditoría, y el problema 3 trata de la segunda. Decir «la huella VERI*FACTU». |
| N2 | 20 | «(prefijo unificado por la limpieza en 7 confirmaciones)» | «Confirmaciones» como traducción de *commits* no es habitual y el inciso no ayuda a decidir nada. DROP, o poner «7 commits» con su referencia. |
| N3 | 24 | «(:157)» | Va justo después de una cita de `domain/tax.rs`, así que se lee como `tax.rs:157`, que es un `}`. La línea correcta es `services/libro_registro.rs:157`. Poner la ruta completa. |
| N4 | 18 | «El texto sale en inglés y sin solución» | «Sin solución» es ambiguo. Escribir «sin indicar qué hacer». |
| N5 | 44 | «nunca falle» | Es absoluto. Si el usuario escribe a mano una ruta que ya existe, seguirá fallando, y es lo correcto. CALIBRATE: «no falle por reutilizar la ruta por defecto ya usada». |
| N6 | 62 | «Seis lotes pequeños» | «Pequeños» es una valoración. Quitarlo o dar el tamaño (ficheros o líneas por lote). |
| N7 | 66 | «Los payloads no cambian: de ellos solo se guarda el hash.» | Es correcto (`audit_events.payload_hash`, `db/fiscal.rs:153`), pero no dice por qué importa. Mejor: «el payload, que contiene la ruta, solo se guarda como `payload_hash`, así que la ruta no queda en claro». |
| N8 | 69 | «el fallo no tapa la carga de facturas» | Expresión coloquial. Escribir «no impide cargar las facturas». |
| N9 | 77 | «Sobra» | Es tajante. «Innecesario:» basta. |
| N10 | 83 | «no cuesta nada» | Hipérbole. CALIBRATE: «no exige corregir eventos ya escritos». |
| N11 | 85 | «Peor documento para el cliente» | Es una opinión. Decir qué se pierde: «el cliente deja de ver la cuota por tipo de IVA». |
| N12 | 86 | «no compensa» | Es un juicio. La razón concreta ya está en la frase (reconstruir la tabla). Escribir «Exige reconstruir la tabla (SQLite no admite ADD CONSTRAINT) por un valor sin efecto fiscal». |
| N13 | 96 | «que es peor» | Es un juicio. Nombrar la consecuencia: «hoy las clasifica mal sin avisar; con R2 las rechaza de forma explícita». |
| N14 | 109 | «La restauración ya rechaza copias más nuevas.» | No queda claro qué relación tiene con la frase anterior ni qué decisión tiene que tomar el lector. Explicar la relación o mover la frase. Acción: RELOCATE. |

---

**Elementos revisados y conservados (KEEP), sin hallazgo:** línea 62 (sin migraciones ni UPDATE), línea 65 (el golden solo tiene líneas S1; confirmado en `libro_registro.rs:271-275`), línea 95 (cita de ContaPro), línea 100 (el `chain_hash` se recalcula con los campos guardados; confirmado en `services/audit.rs:136-139`) y línea 106 (mitigación de R5).

No comprobé `golden.rs:754-780`, el fichero de `apps/contapro` ni `REQUISITOS_SIF.md`. Tampoco pude reproducir el 28,61 € de M1 sin conocer los datos de entrada exactos.