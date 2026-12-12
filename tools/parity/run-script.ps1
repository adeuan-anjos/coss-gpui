# Abre uma instância própria da documentação, executa um roteiro de entrada
# simulada (COSS_DOCS_SCRIPT, ver docs/src/script.rs) e captura a área
# cliente a cada passo `shot NOME`. Não usa o mouse nem o teclado reais.
# Uso: run-script.ps1 -Page Menu -Script 'click 720 413; shot menu-open'
param(
    [string]$Page = 'Button',
    [string]$Anchor = '',
    [ValidateSet('light', 'dark')][string]$Theme = 'dark',
    [string]$Script,
    [string]$Exe = '',
    [int]$TimeoutSeconds = 60
)
if (-not $Script) {
    foreach ($l in Get-Content $PSCommandPath) { if ($l -notmatch '^﻿?#') { break }; $l -replace '^﻿?# ?', '' }
    exit 2
}
$ErrorActionPreference = 'Stop'
$root = Split-Path (Split-Path $PSScriptRoot -Parent) -Parent
$targetDir = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $root 'target' }
$out = Join-Path $root 'target\parity'
New-Item -ItemType Directory -Force $out | Out-Null
. (Join-Path $PSScriptRoot 'capture-lib.ps1')
if (-not $Exe) { $Exe = Join-Path $targetDir 'debug\coss-gpui-docs.exe' }
if (-not (Test-Path $Exe)) { throw "Compile antes: cargo build -p coss-gpui-docs ($Exe)" }
Get-ChildItem $out -Filter '.shot-*' -Force -ErrorAction SilentlyContinue | Remove-Item -Force

$env:COSS_DOCS_PAGE = $Page
$env:COSS_DOCS_THEME = $Theme
$env:COSS_DOCS_SCRIPT = $Script
$env:COSS_DOCS_OFFSCREEN = "1"
$env:GPUI_WINDOWS_SCALE_FACTOR = "2"
if ($Anchor) { $env:COSS_DOCS_ANCHOR = $Anchor } else { Remove-Item Env:COSS_DOCS_ANCHOR -ErrorAction SilentlyContinue }
try {
    $log = Join-Path $out 'script-stdout.txt'
    $p = Start-Process -FilePath $Exe -WorkingDirectory $root -PassThru -RedirectStandardOutput $log -RedirectStandardError (Join-Path $out 'script-stderr.txt')
    $deadline = (Get-Date).AddSeconds($TimeoutSeconds)
    while (-not $p.HasExited -and (Get-Date) -lt $deadline) {
        foreach ($m in Get-ChildItem $out -Filter '.shot-*' -Force -ErrorAction SilentlyContinue) {
            $name = $m.Name.Substring(6)
            $p.Refresh()
            [void](Save-CossWindowCapture -ProcessId $p.Id -Out (Join-Path $out "$name.png") -Client)
            Remove-Item $m.FullName -Force
        }
        Start-Sleep -Milliseconds 50
    }
    if (-not $p.HasExited) { [void]$p.CloseMainWindow(); $p.WaitForExit(5000) | Out-Null; Write-Warning 'roteiro não terminou no prazo'; $timedOut = $true }
    Get-Content $log -ErrorAction SilentlyContinue
    $err = Get-Content (Join-Path $out 'script-stderr.txt') -ErrorAction SilentlyContinue | Where-Object { $_ -match 'panicked|script:' }
    if ($err) { $err }
} finally {
    Remove-Item Env:COSS_DOCS_PAGE, Env:COSS_DOCS_THEME, Env:COSS_DOCS_SCRIPT, Env:COSS_DOCS_ANCHOR, Env:COSS_DOCS_OFFSCREEN, Env:GPUI_WINDOWS_SCALE_FACTOR -ErrorAction SilentlyContinue
}
# Código de saída para quem chama (a mensagem pode chegar com outra codificação).
if ($timedOut) { exit 3 }
