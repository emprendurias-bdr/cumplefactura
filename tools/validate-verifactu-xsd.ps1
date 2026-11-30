# Validación XSD de VERI*FACTU (paso verifactu_xsd_fixture del gate).
#
# Qué comprueba: que un XML cumple los XSD oficiales copiados en
#   src-tauri/resources/xsd/verifactu (raíz SuministroLR.xsd), con System.Xml.Schema de .NET.
#   Sin DTD. Imprime cada error con línea y posición y sale con exit 1 si hay alguno.
# Cómo se ejecuta: `npm run validate:verifactu:xsd` (valida el fixture
#   tests/regulatory/fixtures/verifactu-registro-alta-basic.xml) o
#   `powershell -File tools/validate-verifactu-xsd.ps1 -XmlPath <xml> [-SchemaDir <dir>] [-RootSchema <xsd>]`.
#   La app también lo invoca (services/verifactu.rs, commands/fiscal.rs) para validar el XML que
#   genera: cualquier cambio aquí cambia la app, no solo el gate.
# Variables de entorno: ninguna.
param(
    [Parameter(Mandatory = $true)]
    [string]$XmlPath,

    [string]$SchemaDir = "",

    [string]$RootSchema = "SuministroLR.xsd"
)

Set-StrictMode -Version Latest
$ErrorActionPreference = "Stop"

$scriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
if ([string]::IsNullOrWhiteSpace($SchemaDir)) {
    $SchemaDir = Join-Path $scriptDir "..\src-tauri\resources\xsd\verifactu"
}

function Resolve-RequiredPath([string]$Path, [string]$Label) {
    $item = Get-Item -LiteralPath $Path -ErrorAction SilentlyContinue
    if (-not $item) {
        throw "$Label not found: $Path"
    }
    $fullPath = if ([string]::IsNullOrWhiteSpace($item.FullName)) { $Path } else { $item.FullName }
    if ($fullPath.StartsWith("\\?\")) {
        $fullPath = $fullPath.Substring(4)
    }
    return $fullPath
}

$xmlFullPath = Resolve-RequiredPath $XmlPath "XML"
$schemaDirFullPath = Resolve-RequiredPath $SchemaDir "Schema directory"
$schemaFullPath = Resolve-RequiredPath (Join-Path $schemaDirFullPath $RootSchema) "Root schema"

$messages = [System.Collections.Generic.List[string]]::new()
$handler = [System.Xml.Schema.ValidationEventHandler]{
    param($sender, $eventArgs)
    $ex = $eventArgs.Exception
    $messages.Add(("{0}: line {1}, pos {2}: {3}" -f $eventArgs.Severity, $ex.LineNumber, $ex.LinePosition, $eventArgs.Message))
}

$schemaReaderSettings = [System.Xml.XmlReaderSettings]::new()
$schemaReaderSettings.DtdProcessing = [System.Xml.DtdProcessing]::Prohibit
$schemaReaderSettings.XmlResolver = [System.Xml.XmlUrlResolver]::new()

$schemas = [System.Xml.Schema.XmlSchemaSet]::new()
$schemas.XmlResolver = [System.Xml.XmlUrlResolver]::new()
$schemas.Add("https://www2.agenciatributaria.gob.es/static_files/common/internet/dep/aplicaciones/es/aeat/tike/cont/ws/SuministroLR.xsd", [System.Xml.XmlReader]::Create($schemaFullPath, $schemaReaderSettings)) | Out-Null
$schemas.add_ValidationEventHandler($handler)
$schemas.Compile()

$readerSettings = [System.Xml.XmlReaderSettings]::new()
$readerSettings.ValidationType = [System.Xml.ValidationType]::Schema
$readerSettings.Schemas = $schemas
$readerSettings.DtdProcessing = [System.Xml.DtdProcessing]::Prohibit
$readerSettings.ValidationFlags = [System.Xml.Schema.XmlSchemaValidationFlags]::ReportValidationWarnings
$readerSettings.add_ValidationEventHandler($handler)

$reader = $null
try {
    $reader = [System.Xml.XmlReader]::Create($xmlFullPath, $readerSettings)
    while ($reader.Read()) { }
}
finally {
    if ($reader) {
        $reader.Close()
    }
}

if ($messages.Count -gt 0) {
    Write-Host "VERIFACTU XSD validation failed" -ForegroundColor Red
    foreach ($message in $messages) {
        Write-Host "- $message" -ForegroundColor Red
    }
    exit 1
}

Write-Host "VERIFACTU XSD validation OK: $xmlFullPath"




