# `tools/` — Gates y validadores

Scripts invocados por `package.json` y por `npm run validate:regulatory` (Windows/PowerShell).
La salida va a `tests/regulatory/evidence/`. Ningún script guarda secretos.
Cada script explica en su cabecera qué comprueba, cómo se ejecuta y qué variables de entorno lee.
El detalle de cada paso del gate está en [`docs/ARQUITECTURA_APP.md`](../docs/ARQUITECTURA_APP.md).

El gate **no** ejecuta `npm test` ni `cargo clippy`: eso lo hace el CI (`.github/workflows/ci.yml`),
que a su vez solo ejecuta del gate el build web, el contrato de UI, el escaneo de secretos, fmt y los tests de Rust
(nada de sidecar en release, escritorio, navegador, matriz ni ledger).

| Script | Rol | En el gate | Plataforma |
|---|---|---|---|
| `lib.mjs` | Utilidades comunes: rutas, hashes, JSON, matriz y sus reglas, búsqueda de ejecutables, arranque del sidecar, evidencia y cierre OK/FAILED | — | todas |
| `run-regulatory-gate.ps1` | Orquesta el gate completo (`-SkipTauriBuild` omite build y E2E de escritorio) | — | Windows |
| `validate-verifactu-xsd.ps1` | XML ↔ XSD local (.NET); también lo usa la app | sí | Windows |
| `verify-core-e2e.ps1` | E2E de dominio Rust con SQLite real | sí | Windows |
| `verify-ui-contract.mjs` | `invoke()` de la UI ↔ comandos registrados en `lib.rs`, etiquetas, guardas y límites visibles | sí (y CI) | todas |
| `verify-browser-smoke.mjs` | Recorrido completo en Chromium con Tauri simulado (`CUMPLEFACTURA_CHROMIUM_PATH` opcional) | sí | todas |
| `verify-sidecar-smoke.mjs` | Arranca el sidecar real: handshake, HMAC, bloqueo sin `--allow-aeat`, salida al cerrar stdin | sí | todas |
| `verify-secret-scan.mjs` | Escaneo de secretos | sí (y CI) | todas |
| `verify-tauri-desktop-e2e.mjs` | E2E de escritorio (preflight por defecto, real con `CUMPLEFACTURA_TAURI_DESKTOP_E2E_REAL=1`) | sí | Windows (WebView2 + msedgedriver); en Linux con WebKitWebDriver, fuera del gate |
| `verify-regulatory-evidence.mjs` | Matriz de evidencias | sí | todas |
| `verify-external-acceptance-evidence.mjs` | Manifiesto redactado de aceptación externa | sí | todas |
| `verify-external-readiness.mjs` | Qué falta para enviar de verdad (suele dar `blocked`); los requisitos de escritorio los toma de la evidencia de `verify-tauri-desktop-e2e` | sí | todas (el gate solo corre en Windows) |
| `verify-evidence-ledger.mjs` | Hashea fuentes normativas (rutas fijas de `C:\03 LEGISLACION`), artefactos, evidencias y logs | sí | Windows (esta máquina) |
| `build-sidecar.mjs` | Copia el sidecar a `src-tauri/binaries/` para el instalador (`npm run tauri:bundle`) | no | todas |
| `homolog-verifactu.mjs` | Envío manual a la AEAT de **pruebas** con certificado real (`--enviar`) | no | todas |
| `verify-modes-visual.mjs` | Capturas de las pantallas en los 4 modos de `design.md` (salida en `docs/ux/f2/`, no versionada) | no | todas |
| `browser-tauri-mock.mjs` | Mock de `invoke()` y servidor Vite para el smoke y las capturas | — | todas |
