# `tests/`

| Carpeta | Qué hay | Cómo se ejecuta |
|---|---|---|
| `ui/` | Tests de los módulos puros de la interfaz (`src/lib/`, `src/i18n/`, `src/legal/`): importes, fechas, rutas, pasos VERI\*FACTU, periodos, textos de estado. | `npm test` (`node --test`; también en CI). `index.js` los carga todos en Node 22. |
| `regulatory/` | Specs de aceptación, fixtures y evidencia del gate. | Ver [`regulatory/README.md`](regulatory/README.md). |

Los tests de Rust viven junto al código (`#[cfg(test)]`, `src-tauri/src/db/tests.rs`, `sidecar/tests/`) y se ejecutan con `cargo test --workspace`.
