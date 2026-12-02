# CumpleFactura Tauri desktop E2E

- Generated: 2026-11-30T17:26:04.628Z
- Status: passed
- Mode: real
- Release exe: `C:\07 DESARROLLO\apps\CumpleFactura\.worktrees\_target_f2a\release\cumplefactura.exe`

## Checks

- release_exe_exists: true
- tauri_driver_available: true
- webdriver_available: true
- webdriver_session_created: true
- ui_text_detected: true
- real_rust_commands_executed: true
- verifactu_xml_exported: true
- sidecar_preflight_executed: true

## Limits

- Real mode launches the release executable via tauri-driver and the platform WebDriver (msedgedriver on Windows, WebKitWebDriver on Linux).
- It executes local UI events that call real Rust/Tauri commands for company, customer, draft, issue, VERI*FACTU XML export and a sidecar preflight that launches the real sidecar process.
- It performs no AEAT call and uses no secrets.
