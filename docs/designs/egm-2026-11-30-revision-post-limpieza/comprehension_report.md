<!-- revisor: comprehension -->
# Informe Comprehension Goldfish: etapa 6, `docs/designs/2026-11-30-cumplefactura-revision-post-limpieza.md`

## Rango FeatureRange (líneas 1-110)

### What this proposes

Propone seis lotes pequeños (R1–R6), cada uno con su PR en borrador contra `cf/rc`, para corregir seis problemas encontrados después de una limpieza de código:

- **R1:** renovar la ruta de exportación tras cada exportación correcta y traducir el error de «fichero ya existe».
- **R2:** separar el libro de facturas expedidas por calificación fiscal (S1, S2, E1–E6, N1, N2).
- **R3:** guardar en la cadena de auditoría el SHA-256 del fichero exportado, no su ruta.
- **R4:** que el PDF comercial calcule el IVA con la misma función que el total guardado.
- **R5:** actualizar la documentación legal, con estados «propuesta» que valida Ricardo.
- **R6:** que un tipo de producto desconocido dé error en lugar de leerse como «Servicio».

Ningún lote añade migraciones, dependencias ni UPDATE sobre tablas fiscales o de auditoría.

### How the existing system works, per this document

- **Exportaciones:** el frontend calcula una ruta por defecto con marca de tiempo al segundo. La calcula al cargar o al cambiar de carpeta y no la renueva. Rust se niega a sobrescribir, así que la segunda exportación falla con un error en inglés.
- **Libro de expedidas:** agrupa solo por IVA, recargo e IRPF, y etiqueta todo como `venta_nacional`. El XML VERI*FACTU sí separa por calificación.
- **Auditoría:** la tabla es de solo inserción y está encadenada por hash. Tres eventos de exportación guardan la ruta completa como `entity_id`; la copia de seguridad ya guarda un SHA.
- **PDF comercial:** calcula el IVA línea a línea, mientras que el total guardado se calcula sobre la base agrupada. Por eso hay descuadres de céntimos.
- **Documentación legal:** dice que el envío a la AEAT es manual, pero existe una cola automática (S4).
- **Productos:** un tipo desconocido se lee como «Servicio» sin avisar.

## Rango DetailedRange (líneas 111-333)

### What this proposes

Fija el orden: R1–R4 en paralelo, R6 después de R1 y R5 al final. Cada lote va en su propio worktree, con su `CARGO_TARGET_DIR` y su PR.

Para cada lote enumera ficheros, cambios concretos con su línea y tests:

- **R1:** código de error `target_file_exists`, `parentDir`, `renewPath` en cada `onDone` y marca de tiempo con milisegundos.
- **R2:** `vat_treatment` en el GROUP BY y en la columna `tipo_operacion`.
- **R3:** `file_sha256` como `entity_id` y ajuste del golden.
- **R4:** `build_lines` en `pdf.rs`.
- **R6:** `stored_enum` en `db/mod.rs` y un `try/catch` en `loadProducts`.
- **R5:** sección de cambios en `REQUISITOS_SIF.md`, filas 11 y 12, párrafo «Modalidad» y matriz.

Termina con una verificación por lote (cargo, npm) y otra global (gate regulatorio 16/16, CI y una prueba manual de doble exportación).

### How the existing system works, per this document

- Las rutas viven en un estado `paths` indexado por `PathKey` dentro de `useCumpleFactura.ts`. `exportPaths(dir)` genera las rutas por defecto.
- Los hooks `useExports`, `useDocuments` y `useVerifactu` exportan con callbacks `onDone`.
- `errorText` traduce códigos de error mediante la tabla `ERRORS` de `es.ts`.
- `group_rows` devuelve arrays de 7 sumas.
- El golden es un escenario de integración que repite a mano los comandos de exportación y compara eventos con marcadores como `<ruta_csv>`.
- `stored_enum` existe en `invoices.rs`.
- `loadProducts` lo llaman `refreshData` y `selectCompany`.

## Hallazgos

### 🟡 Major

**1. El orden dice «ficheros disjuntos», pero R2 y R3 tocan el mismo fichero** (líneas 115, 174, 202, 209, 218)
- La línea 115 justifica ejecutar R1–R4 en paralelo «porque tocan ficheros disjuntos».
- R2 edita `commands/libros.rs:76` (líneas 174 y 187) y R3 edita `commands/libros.rs:55-61` y su test (líneas 202, 209 y 218).
- Un lector que siga el plan al pie de la letra no sabe si debe esperar un conflicto de fusión ni quién va primero.

**2. Los mismos códigos nombran dos cosas distintas: tareas y calificaciones fiscales** (líneas 23, 35-36, 65, 285-296, 301)
- S1, S2, N1 y N2 son calificaciones de la AEAT (líneas 23 y 65).
- N1–N4 y S1–S4 son también identificadores de tareas ya hechas (línea 36; «desde S4», línea 35; «cola S4», línea 301; «3 y 4 → N1», línea 286).
- Ninguna de las dos familias se define en el documento: no dice qué significa S1 como calificación ni qué fue la tarea N1.
- Las tareas D9, L2, X1, P2 y G1 tampoco se definen.
- Una frase como «7 → S1» (línea 288) se puede leer de las dos maneras.

**3. R3: no queda claro si la ruta sigue en claro dentro del payload** (líneas 66, 213)
- El objetivo (línea 46) es que ningún evento nuevo guarde la ruta en claro.
- La línea 66 dice «Los payloads no cambian: de ellos solo se guarda el hash», y la línea 213, «Los payloads no se tocan».
- El documento no dice qué contiene hoy el payload de `csv_exported`, `fiscal_audit_exported` ni `libro_expedidas_exported`.
- Tampoco dice si la tabla guarda el payload completo o solo su hash.
- Sin eso, el lector no puede comprobar que R3 cumple su objetivo.

**4. R3, paso 6: «acciones no fijadas» sin definir y sin motivo** (línea 214)
- No se explica qué es la «lista de acciones no fijadas» de `golden.rs:29-39`.
- Tampoco por qué hay que añadir `libro_expedidas_exported` y el `pdf_exported` de documento comercial.
- Además, choca con la línea 219 («el golden debe seguir en verde con solo esos dos cambios») y la línea 328 («golden intacto salvo los dos `entity_id`»): el paso 6 es un tercer cambio del golden.

**5. El ejemplo de R4 no se puede reproducir y no coincide con su test** (líneas 33, 243-245)
- Con 2 × 15,00 €, un 10 % de descuento y un 21 % de IVA, la base es 27,00 € y el IVA 5,67 €. El total debería ser 32,67 €, no 28,61 €.
- Falta algún dato, por ejemplo un IRPF o un recargo, que el documento no menciona.
- El test usa `line("A", 1, 1_500)` y `line("B", 1, 1_500)` sin ningún descuento visible, y aun así espera 567 y 2 861.
- El lector no puede validar el caso de prueba ni saber qué hace el helper `line`.
- Además, la línea 33 da 28,61 € como total del PDF, el mismo valor que la línea 245 da como total guardado correcto. No queda claro si el descuadre está en el total o solo en la fila de IVA.

**6. R1: «8 comandos» no cuadra con las rutas que se renuevan** (líneas 18, 78, 151-155)
- La línea 78 habla de 8 comandos. Los pasos 6-8 renuevan 7 claves: backup, pdf, json, csv, audit, xml y cancelXml.
- La línea 18 enumera 7 exportaciones (PDF, XML, anulación, JSON, CSV, auditoría y copia).
- La exportación del libro de expedidas (`commands/libros.rs`) no aparece en R1. No se dice si usa una ruta por defecto ni si sufre el mismo fallo al exportar dos veces.

**7. Verificación final: «prueba de escritorio en modo real» sin definir** (línea 330)
- La línea 304 dice que el envío real está apagado y que el entorno de pruebas es el valor por defecto.
- «Modo real» no se define. El lector no sabe si esa verificación envía algo a la AEAT o solo usa la base real local.
- Para una app fiscal, esta ambigüedad importa.

**8. «Golden» y «gate 16/16» se usan como conceptos centrales sin definirse** (líneas 5, 7, 65, 101, 195, 212-214, 328, 330)
- El golden aparece en R2, R3 y la verificación, y el gate aparece en la base y en la verificación final.
- Del golden solo se deduce (líneas 101 y 212) que es un escenario que copia comandos. No se dice qué compara ni dónde está su salida esperada; `libro_expedidas.csv` aparece de pasada en la línea 195.
- Del gate no se dice qué son las 16 comprobaciones.

### 🟢 Nit

1. **Línea 3 y línea 10, «EGM»:** acrónimo sin definir. Tampoco se dice qué papel tienen Bilel y Dabiz (líneas 3 y 93).
2. **Línea 5, «lotes 0, F, A, B, C, D, E» de la limpieza:** no se explican. El lote F se cita en la línea 29 sin contexto.
3. **Línea 9, «la fila 11»:** se cita antes de decir de qué tabla es. Se aclara en las líneas 34-35.
4. **Línea 14, «la huella»:** término del dominio (¿hash del registro VERI*FACTU?) sin definir. Tampoco se dice qué contiene `C:\03 LEGISLACION`.
5. **Línea 20, «en 7 confirmaciones»:** es vago. ¿Commits? ¿Sitios del código?
6. **Líneas 56, 316 y 319, «H3» y «H5»:** hitos de homologación sin definir.
7. **Línea 106 y línea 307, «art. 16.1 RRSIF»:** el acrónimo RRSIF no se expande.
8. **Línea 109, «un tercer tipo»:** supone que el lector sabe que hoy hay dos tipos de producto. Solo se nombra «Servicio».
9. **Línea 143, `timestamp()` pasa a `.slice(0, 17)`:** no se muestra el formato actual, así que el lector no puede comprobar que 17 caracteres incluyan los milisegundos.
10. **Líneas 144 y 147, `parentDir` puede devolver la cadena vacía:** no se dice qué hace `exportPaths("")` ni dónde acabaría la ruta renovada en ese caso.
11. **Líneas 141 y 147, `error.generico`, `error.detalle`, `PathKey` y `exportPaths`:** se dan por existentes sin decirlo.
12. **Línea 179, «art. 63.5» → «art. 63.4»:** no se explica el motivo ni a qué norma se refiere. Ninguna parte del FeatureRange anuncia este cambio.
13. **Línea 230, «si este no tiene otro uso»:** la decisión queda abierta.
14. **Línea 233, segundo argumento `false` de `build_lines`:** no se explica qué significa. El paso supone que existen `From`/`Into` entre `built`, `InvoicePdfLine` y `Row`.
15. **Línea 321, «el ledger»:** sin definir.
16. **Línea 332, «PR #26»:** no se identifica. El plan habla de seis PRs en borrador, y no se dice cuál es el #26.
17. **Línea 49, «sin dejar a la vista el catálogo de otra empresa»:** el riesgo de mostrar datos de otra empresa al cambiar de empresa solo se entiende al llegar a la línea 268.

---

Solo he revisado el documento, en los dos rangos indicados. No he abierto el código ni comprobado ninguna cita de archivo y línea contra el repositorio.

Riesgo: los hallazgos Major 1 (conflicto en `libros.rs`) y Major 7 («modo real» frente a la AEAT) conviene aclararlos antes de lanzar los lotes.