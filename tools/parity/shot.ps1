# Abre uma instância própria da documentação já na página/âncora/tema pedidos,
# captura a janela e fecha essa instância. Não toca em janelas do usuário.
# Pré-requisito: cargo build -p coss-gpui-docs
# Uso: shot.ps1 -Name default-dark -Page Button -Anchor 'Default' -Theme dark
#      -Open <id> abre já de início o Menu/Popover/Tooltip com esse id;
#      -Focus <id> foca o campo cujo estado tem esse id.
param(
    [string]$Name,
    [string]$Page = 'Button',
    [string]$Anchor = '',
    [ValidateSet('light', 'dark')][string]$Theme = 'dark',
    [string]$Open = '',
    [string]$Focus = '',
    [string]$OutDir = ''
)
if (-not $Name) {
    foreach ($l in Get-Content $PSCommandPath) { if ($l -notmatch '^﻿?#') { break }; $l -replace '^﻿?# ?', '' }
    exit 2
}
$ErrorActionPreference = 'Stop'
$root = Split-Path (Split-Path $PSScriptRoot -Parent) -Parent
$targetDir = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $root 'target' }
if (-not $OutDir) { $OutDir = Join-Path $root 'target\parity' }
New-Item -ItemType Directory -Force $OutDir | Out-Null
$exe = Join-Path $targetDir 'debug\coss-gpui-docs.exe'
if (-not (Test-Path $exe)) { throw "Compile antes: cargo build -p coss-gpui-docs ($exe)" }

$env:COSS_DOCS_PAGE = $Page
$env:COSS_DOCS_THEME = $Theme
$env:COSS_DOCS_OFFSCREEN = "1"
$env:GPUI_WINDOWS_SCALE_FACTOR = "2"
if ($Anchor) { $env:COSS_DOCS_ANCHOR = $Anchor } else { Remove-Item Env:COSS_DOCS_ANCHOR -ErrorAction SilentlyContinue }
if ($Open) { $env:COSS_DOCS_OPEN = $Open } else { Remove-Item Env:COSS_DOCS_OPEN -ErrorAction SilentlyContinue }
if ($Focus) { $env:COSS_DOCS_FOCUS = $Focus } else { Remove-Item Env:COSS_DOCS_FOCUS -ErrorAction SilentlyContinue }
try {
    $p = Start-Process -FilePath $exe -WorkingDirectory $root -PassThru
    Start-Sleep -Seconds 3
    $p.Refresh()
    & (Join-Path $PSScriptRoot 'capture-window.ps1') -ProcessId $p.Id -Out (Join-Path $OutDir "$Name.png")
    [void]$p.CloseMainWindow()
    $p.WaitForExit(5000) | Out-Null
} finally {
    Remove-Item Env:COSS_DOCS_PAGE, Env:COSS_DOCS_THEME, Env:COSS_DOCS_ANCHOR, Env:COSS_DOCS_OPEN, Env:COSS_DOCS_FOCUS, Env:COSS_DOCS_OFFSCREEN, Env:GPUI_WINDOWS_SCALE_FACTOR -ErrorAction SilentlyContinue
}
