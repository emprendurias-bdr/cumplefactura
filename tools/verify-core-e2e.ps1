# E2E de dominio (paso core_e2e del gate).
#
# Qué comprueba: ejecuta el test Rust real_sqlite_verifactu_core_workflow_generates_evidence
#   (dominio, base SQLite en memoria, servicios, XML validado contra XSD, PDF y exportaciones) y
#   exige que deje latest-core-e2e.json, -verifactu.xml e -invoice.pdf en tests/regulatory/evidence/.
#   No arranca el sidecar, no usa certificados ni llama a la AEAT.
# Cómo se ejecuta: `npm run validate:core-e2e` (Windows/PowerShell; cargo en el PATH o en ~\.cargo\bin).
# Variables de entorno: pone CUMPLEFACTURA_WRITE_CORE_E2E_EVIDENCE=1 solo mientras corre el test
#   (el test solo escribe evidencia con ella) y la restaura al terminar.
Set-StrictMode -Version Latest
$ErrorActionPreference = "Stop"
[Console]::OutputEncoding = [System.Text.UTF8Encoding]::new()
$OutputEncoding = [System.Text.UTF8Encoding]::new()

$Root = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
$EvidenceDir = Join-Path $Root "tests\regulatory\evidence"
New-Item -ItemType Directory -Force -Path $EvidenceDir | Out-Null

$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
$previous = $env:CUMPLEFACTURA_WRITE_CORE_E2E_EVIDENCE
$env:CUMPLEFACTURA_WRITE_CORE_E2E_EVIDENCE = "1"

$Json = Join-Path $EvidenceDir "latest-core-e2e.json"
$Xml = Join-Path $EvidenceDir "latest-core-e2e-verifactu.xml"
$Pdf = Join-Path $EvidenceDir "latest-core-e2e-invoice.pdf"
# Sin borrarla antes, un filtro que no casa (0 tests) pasaría con la evidencia versionada.
Remove-Item -LiteralPath $Json, $Xml, $Pdf -Force -ErrorAction SilentlyContinue

Push-Location (Join-Path $Root "src-tauri")
try {
    cargo test real_sqlite_verifactu_core_workflow_generates_evidence -- --nocapture
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
}
finally {
    if ($null -eq $previous) {
        Remove-Item Env:\CUMPLEFACTURA_WRITE_CORE_E2E_EVIDENCE -ErrorAction SilentlyContinue
    } else {
        $env:CUMPLEFACTURA_WRITE_CORE_E2E_EVIDENCE = $previous
    }
    Pop-Location
}

foreach ($Path in @($Json, $Xml, $Pdf)) {
    if (-not (Test-Path $Path)) {
        throw "Core E2E evidence missing: $Path"
    }
}

Write-Host "CumpleFactura core E2E OK"
Write-Host $Json
Write-Host $Xml
Write-Host $Pdf
