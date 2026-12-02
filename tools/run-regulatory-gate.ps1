# Gate regulatorio de CumpleFactura: ejecuta en orden todos los validadores y deja la evidencia.
#
# Qué comprueba: formato y tests de Rust, build y smoke del sidecar, build web, contrato de UI,
#   E2E de dominio, smoke de navegador, secretos, aceptación externa, matriz, XSD de VERI*FACTU,
#   build y E2E de escritorio Tauri, readiness externa y ledger de evidencias. No ejecuta
#   `npm test` ni `cargo clippy` (eso lo hace el CI). Falla (exit 1) si falla cualquier paso.
# Cómo se ejecuta: `npm run validate:regulatory` (Windows/PowerShell 5.1), desde la raíz del repo.
#   `-SkipTauriBuild` omite tauri_build y tauri_desktop_e2e.
#   Escribe un log por paso, latest-regulatory-gate.json y .md en tests/regulatory/evidence/.
# Variables de entorno: fija CUMPLEFACTURA_GATE_RUN_ID y, solo durante tauri_desktop_e2e,
#   CUMPLEFACTURA_TAURI_DESKTOP_E2E_REAL=1 (modo WebDriver real con el exe de release).
param(
    [switch]$SkipTauriBuild
)

$ErrorActionPreference = "Stop"
Set-StrictMode -Version Latest
[Console]::OutputEncoding = [System.Text.UTF8Encoding]::new()
$OutputEncoding = [System.Text.UTF8Encoding]::new()

$Root = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
$EvidenceDir = Join-Path $Root "tests\regulatory\evidence"
$Timestamp = Get-Date -Format "yyyyMMdd-HHmmss"
$Results = @()
$Failed = $false

New-Item -ItemType Directory -Force -Path $EvidenceDir | Out-Null
# El ledger lo usa para hashear solo los logs de esta ejecución.
$env:CUMPLEFACTURA_GATE_RUN_ID = $Timestamp

function Get-CommandPath {
    param([string]$Name)
    $command = Get-Command $Name -ErrorAction SilentlyContinue
    if (-not $command) {
        throw "Command not found: $Name"
    }
    return $command.Source
}

function Invoke-GateStep {
    param(
        [string]$Name,
        [string]$Command,
        [string[]]$Arguments
    )

    $started = Get-Date
    $logPath = Join-Path $EvidenceDir "$Timestamp-$Name.log"
    $exitCode = 0

    Push-Location $Root
    try {
        Write-Host "==> $Name"
        $previousErrorActionPreference = $ErrorActionPreference
        # PS 5.1 convierte el stderr de un ejecutable nativo en error: con Stop, cargo/npm abortarían el gate.
        $ErrorActionPreference = "Continue"
        $output = & $Command @Arguments 2>&1 | ForEach-Object { $_.ToString() }
        $exitCode = $LASTEXITCODE
        $ErrorActionPreference = $previousErrorActionPreference
        if ($null -eq $exitCode) {
            $exitCode = 0
        }
        $output | Tee-Object -FilePath $logPath
    }
    catch {
        $ErrorActionPreference = "Stop"
        $_ | Out-File -FilePath $logPath -Append -Encoding utf8
        $exitCode = 1
    }
    finally {
        Pop-Location
    }

    $ended = Get-Date
    $status = if ($exitCode -eq 0) { "passed" } else { "failed" }
    if ($exitCode -ne 0) {
        $script:Failed = $true
    }

    $script:Results += [pscustomobject]@{
        name = $Name
        status = $status
        exit_code = $exitCode
        started_at = $started.ToString("o")
        ended_at = $ended.ToString("o")
        duration_seconds = [math]::Round(($ended - $started).TotalSeconds, 3)
        working_directory = $Root
        command = "$Command $($Arguments -join ' ')"
        log_path = $logPath
    }
}

# Primero el rustup del usuario: el PATH heredado (npm, PowerShell sin perfil) puede no incluirlo o traer otro cargo.
$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
$Cargo = Get-CommandPath "cargo.exe"
$Npm = Get-CommandPath "npm.cmd"

# Pasos en orden. Tauri: se omite con -SkipTauriBuild. RealDesktop: activa el modo WebDriver real solo en ese paso.
# Workspace Cargo: app (src-tauri), sidecar y crates/fiscal-contract.
$Steps = @(
    @{ Name = "cargo_fmt_check"; Command = $Cargo; Arguments = @("fmt", "--all", "--check") }
    @{ Name = "cargo_test"; Command = $Cargo; Arguments = @("test", "--workspace") }
    @{ Name = "sidecar_build"; Command = $Cargo; Arguments = @("build", "-p", "cumplefactura-sidecar", "--release") }
    @{ Name = "sidecar_smoke"; Command = $Npm; Arguments = @("run", "validate:sidecar-smoke") }
    @{ Name = "npm_build"; Command = $Npm; Arguments = @("run", "build") }
    @{ Name = "ui_contract"; Command = $Npm; Arguments = @("run", "validate:ui-contract") }
    @{ Name = "core_e2e"; Command = $Npm; Arguments = @("run", "validate:core-e2e") }
    @{ Name = "browser_smoke"; Command = $Npm; Arguments = @("run", "validate:browser-smoke") }
    @{ Name = "secret_scan"; Command = $Npm; Arguments = @("run", "validate:secret-scan") }
    @{ Name = "external_acceptance"; Command = $Npm; Arguments = @("run", "validate:external-acceptance") }
    @{ Name = "evidence_matrix"; Command = $Npm; Arguments = @("run", "validate:evidence-matrix") }
    @{ Name = "verifactu_xsd_fixture"; Command = $Npm; Arguments = @("run", "validate:verifactu:xsd") }
    @{ Name = "tauri_build"; Command = $Npm; Arguments = @("run", "tauri:build"); Tauri = $true }
    @{ Name = "tauri_desktop_e2e"; Command = $Npm; Arguments = @("run", "validate:tauri-desktop-e2e"); Tauri = $true; RealDesktop = $true }
    @{ Name = "external_readiness"; Command = $Npm; Arguments = @("run", "validate:external-readiness") }
    @{ Name = "evidence_ledger"; Command = $Npm; Arguments = @("run", "validate:evidence-ledger") }
)

foreach ($step in $Steps) {
    # Con StrictMode, $step.Clave falla si la clave no existe; el índice devuelve $null.
    if ($step["Tauri"] -and $SkipTauriBuild) {
        continue
    }
    if (-not $step["RealDesktop"]) {
        Invoke-GateStep -Name $step.Name -Command $step.Command -Arguments $step.Arguments
        continue
    }
    $previousDesktopE2EReal = $env:CUMPLEFACTURA_TAURI_DESKTOP_E2E_REAL
    $env:CUMPLEFACTURA_TAURI_DESKTOP_E2E_REAL = "1"
    try {
        Invoke-GateStep -Name $step.Name -Command $step.Command -Arguments $step.Arguments
    }
    finally {
        $env:CUMPLEFACTURA_TAURI_DESKTOP_E2E_REAL = $previousDesktopE2EReal
    }
}

# Ruta fija a las fuentes normativas locales (como en el ledger): solo existe en esta máquina.
$summary = [pscustomobject]@{
    app = "CumpleFactura"
    generated_at = (Get-Date).ToString("o")
    source_workspace = "C:\03 LEGISLACION"
    app_workspace = $Root
    gate_status = if ($Failed) { "failed" } else { "passed" }
    steps = $Results
    live_limits = @(
        "VERI*FACTU records are sent unsigned by design (RD 1007/2023 art. 16.3; Orden HAC/1177/2024 arts. 3-5): AEAT authenticates the TLS client certificate.",
        "Only the local Rust sidecar (cumplefactura-sidecar) opens the certificate and connects to AEAT; the app talks to it over 127.0.0.1 with a per-session HMAC secret.",
        "No AEAT network transmission is performed by the gate: the sidecar smoke runs without --allow-aeat; production endpoints need --allow-production, which the app passes only when real sending and production are confirmed in Ajustes.",
        "Sidecar smoke proves handshake, HMAC rejection, fail-closed submit, production block and exit on stdin close; real mTLS submission is verified manually with tools/homolog-verifactu.mjs.",
        "Core E2E gate exercises real Rust domain/db/services with in-memory SQLite, XSD-valid XML, PDF and an xml_exported record; it does not start the sidecar, use certificates or call AEAT.",
        "Evidence matrix gate checks that each product promise has source, executable evidence and a live limit; it does not prove legal sufficiency.",
        "Evidence ledger hashes local normative sources, repo artifacts, generated evidence and gate logs; it is traceability evidence, not certification.",
        "Secret scan runs locally before ledger and records only redacted rule/path findings.",
        "External acceptance evidence intake validates a supplied redacted manifest and hashes referenced artifacts; by default it records not_provided.",
        "External readiness audit reports blockers for missing sidecar build, vault certificate, CUMPLEFACTURA_SIDECAR_ALLOW_AEAT and acceptance evidence; blocked is safe and expected until supplied.",
        "Browser smoke gate uses a local Tauri invoke mock; it proves rendered workflow and visible limits, not Rust command execution or AEAT acceptance.",
        "Tauri desktop E2E verifier records preflight mode by default; the regulatory gate enables real WebDriver mode, which also launches the real sidecar through the app.",
        "R1-R5/I-S assistant maps declared scenarios only; it is not legal advice."
    )
}

$jsonPath = Join-Path $EvidenceDir "latest-regulatory-gate.json"
$mdPath = Join-Path $EvidenceDir "latest-regulatory-gate.md"
$utf8NoBom = [System.Text.UTF8Encoding]::new($false)
[System.IO.File]::WriteAllText($jsonPath, ($summary | ConvertTo-Json -Depth 6), $utf8NoBom)

$md = @()
$md += "# CumpleFactura regulatory gate"
$md += ""
$md += "- Generated: $($summary.generated_at)"
$md += "- Status: $($summary.gate_status)"
$md += "- App: ``$Root``"
$md += "- Source workspace: ``C:\03 LEGISLACION``"
$md += ""
$md += "## Steps"
$md += ""
$md += "| Step | Status | Seconds | Log |"
$md += "|---|---:|---:|---|"
foreach ($step in $Results) {
    $stepName = $step.name
    $stepLog = $step.log_path
    $md += "| ``$stepName`` | $($step.status) | $($step.duration_seconds) | ``$stepLog`` |"
}
$md += ""
$md += "## Live limits"
$md += ""
foreach ($limit in $summary.live_limits) {
    $md += "- $limit"
}
[System.IO.File]::WriteAllText($mdPath, ($md -join [Environment]::NewLine), $utf8NoBom)

# Solo se versiona la última ejecución: el gate y el ledger no leen registros de ejecuciones anteriores.
Get-ChildItem -Path $EvidenceDir -File |
    Where-Object { $_.Name -match '^\d{8}-\d{6}-' -and -not $_.Name.StartsWith("$Timestamp-") } |
    Remove-Item -Force

Write-Host "Regulatory gate evidence:"
Write-Host $jsonPath
Write-Host $mdPath

if ($Failed) {
    exit 1
}
