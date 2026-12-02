# `docs/` — Documentación de proyecto

El código y `tests/regulatory` mandan: si un documento dice otra cosa, se corrige el documento. Empieza por `ARQUITECTURA_APP.md`.

## Vigentes

| Documento | Qué es |
|---|---|
| [`ARQUITECTURA_APP.md`](ARQUITECTURA_APP.md) | Cómo está montada la app: capas, emisión, anulación, cola de remisión, auditoría, migraciones, copias, reloj y gate. |
| [`BACKLOG_GA.md`](BACKLOG_GA.md) | Lista única de lo que falta para vender CumpleFactura antes del 01/01/2027. |
| [`RELEASE.md`](RELEASE.md) | Cómo publicar una versión (instalador NSIS de Windows). |
| [`ESPEC_DOCUMENTOS_Y_RECURRENTES.md`](ESPEC_DOCUMENTOS_Y_RECURRENTES.md) | Especificación de presupuestos, proformas, albaranes y facturas recurrentes. |
| [`CONTRATOS_NUEVOS_2026-11-03.md`](CONTRATOS_NUEVOS_2026-11-03.md) | Contrato de comandos y códigos de error de F3 y F4 (lo citan `src/i18n/es.ts` y `tests/ui`). |
| [`UX_UI.md`](UX_UI.md) | Diseño de pantallas de la app (lo citan las cabeceras de `src/sections/`). |
| [`PLAN_TRABAJO_2026-11-03.md`](PLAN_TRABAJO_2026-11-03.md) | Plan de fases F0–F4 de noviembre de 2026 (lo cita `src/lib/progress.ts`). |

## `legal/`

Los lee la interfaz y la matriz de evidencia: no mover ni renombrar.

| Documento | Qué es |
|---|---|
| [`legal/REQUISITOS_SIF.md`](legal/REQUISITOS_SIF.md) | Requisitos del RRSIF y de la Orden frente a la app, fila a fila; incluye la decisión de huso horario. |
| [`legal/DECLARACION_RESPONSABLE_SIF.md`](legal/DECLARACION_RESPONSABLE_SIF.md) | Borrador de la declaración responsable. No firmar todavía. |
| [`legal/FABRICANTE.md`](legal/FABRICANTE.md) | Datos del fabricante del SIF. |

## `designs/`

| Documento | Qué es |
|---|---|
| [`designs/PROPUESTA_T9_T10_2026-11-29.md`](designs/PROPUESTA_T9_T10_2026-11-29.md) | Propuesta de `Incidencia=S`, envío por lotes y huso horario (T9a, T9b, T10). |

## `plans/`

El ledger de evidencia lo exige: no mover.

| Documento | Qué es |
|---|---|
| [`plans/2026-06-02-cumplefactura-next-mvp.md`](plans/2026-06-02-cumplefactura-next-mvp.md) | Plan del MVP local de junio de 2026. |

## `revisar/`

Documentos sin decidir que nada del código lee (lo explica su `README.md`).

| Documento | Qué es |
|---|---|
| [`revisar/README.md`](revisar/README.md) | Por qué están aquí. |
| [`revisar/PRODUCT_BRIEF_CUMPLEFACTURA.md`](revisar/PRODUCT_BRIEF_CUMPLEFACTURA.md) | Resumen de producto. |
| [`revisar/IDENTITY_ADOPTION.md`](revisar/IDENTITY_ADOPTION.md) | Cómo adoptará la app el login común (v1 sin login). |
| [`revisar/README_DEV.md`](revisar/README_DEV.md) | README de desarrollo antiguo. |
| [`revisar/REPLANTEAMIENTO_ARQUITECTURA.md`](revisar/REPLANTEAMIENTO_ARQUITECTURA.md) | Diagnóstico de arquitectura de junio de 2026. |
| [`revisar/cumplefactura.md`](revisar/cumplefactura.md) | Investigación de mercado de mayo de 2026. |

## Recursos

| Carpeta | Qué es |
|---|---|
| `mockups/` | Maquetas HTML y PNG del rediseño. |
| `ux/pdf/` | Ejemplos del PDF de factura y de presupuesto. |

## `archivo/`

Históricos: pueden citar ficheros que ya no existen ([`archivo/README.md`](archivo/README.md)).

| Documento | Qué es |
|---|---|
| [`archivo/PLAN_UX_UI_2026-10-30.md`](archivo/PLAN_UX_UI_2026-10-30.md) | Plan del rediseño UX por PR. |
| [`archivo/ANALISIS_REPO_UX_UI_2026-10-30.md`](archivo/ANALISIS_REPO_UX_UI_2026-10-30.md) | Análisis del repositorio previo al rediseño. |
| [`archivo/IMPLEMENTACION_UX_UI.md`](archivo/IMPLEMENTACION_UX_UI.md) | Guía de implementación del rediseño en 5 fases. |
| [`archivo/INVENTARIO_FUNCIONAL_Y_ANALISIS_COMPETITIVO_2026-10-21.md`](archivo/INVENTARIO_FUNCIONAL_Y_ANALISIS_COMPETITIVO_2026-10-21.md) | Inventario funcional y comparativa con competidores. |
| [`archivo/PROMPT_SESION_SUITE_BDR.md`](archivo/PROMPT_SESION_SUITE_BDR.md) | Prompt de la sesión transversal de la suite BDR. |
