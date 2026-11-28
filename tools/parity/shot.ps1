# Abre uma instância própria da documentação já na página/âncora/tema pedidos,
# captura a janela e fecha essa instância. Não toca em janelas do usuário.
# Pré-requisito: cargo build -p coss-gpui-docs
# Uso: shot.ps1 -Name default-dark -Page Button -Anchor 'Default' -Theme dark
param(
    [Parameter(Mandatory)][string]$Name,
    [string]$Page = 'Button',
    [string]$Anchor = '',
    [ValidateSet('light', 'dark')][string]$Theme = 'dark',
    [string]$OutDir = ''
)
$ErrorActionPreference = 'Stop'
$root = Split-Path (Split-Path $PSScriptRoot -Parent) -Parent
if (-not $OutDir) { $OutDir = Join-Path $root 'target\parity' }
New-Item -ItemType Directory -Force $OutDir | Out-Null
$exe = Join-Path $root 'target\debug\coss-gpui-docs.exe'
if (-not (Test-Path $exe)) { throw "Compile antes: cargo build -p coss-gpui-docs ($exe)" }

$env:COSS_DOCS_PAGE = $Page
$env:COSS_DOCS_THEME = $Theme
if ($Anchor) { $env:COSS_DOCS_ANCHOR = $Anchor } else { Remove-Item Env:COSS_DOCS_ANCHOR -ErrorAction SilentlyContinue }
try {
    $p = Start-Process -FilePath $exe -WorkingDirectory $root -PassThru
    Start-Sleep -Seconds 3
    $p.Refresh()
    & (Join-Path $PSScriptRoot 'capture-window.ps1') -ProcessId $p.Id -Out (Join-Path $OutDir "$Name.png")
    [void]$p.CloseMainWindow()
    $p.WaitForExit(5000) | Out-Null
} finally {
    Remove-Item Env:COSS_DOCS_PAGE, Env:COSS_DOCS_THEME, Env:COSS_DOCS_ANCHOR -ErrorAction SilentlyContinue
}
