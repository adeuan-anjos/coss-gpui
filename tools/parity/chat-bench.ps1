# Mede a conversa grande do ChatHistory (docs/src/bench.rs) numa janela
# camuflada: nunca aparece na tela, não toca no mouse nem em outras janelas.
# Uso: tools/parity/chat-bench.ps1 [-Frames 300] [-Messages 100000] [-Debug]
param(
    [int]$Frames = 300,
    [int]$Messages = 100000,
    [switch]$Debug
)
$ErrorActionPreference = 'Stop'
$root = Split-Path (Split-Path $PSScriptRoot -Parent) -Parent
$profile = if ($Debug) { 'debug' } else { 'release' }
$exe = Join-Path $root "target\$profile\coss-gpui-docs.exe"
if (-not (Test-Path $exe)) { throw "Compile antes: cargo build -p coss-gpui-docs --$profile ($exe)" }
$out = Join-Path $root 'target\parity'
New-Item -ItemType Directory -Force $out | Out-Null
$log = Join-Path $out 'chat-bench.txt'
$env:COSS_DOCS_OFFSCREEN = '1'
$env:GPUI_WINDOWS_CLOAKED = '1'
$env:COSS_DOCS_BENCH_CHAT = "$Frames"
$env:COSS_DOCS_BENCH_MESSAGES = "$Messages"
$env:COSS_DOCS_BENCH_OUT = $log
Remove-Item $log -ErrorAction SilentlyContinue
try {
    $p = Start-Process -FilePath $exe -WorkingDirectory $root -PassThru -WindowStyle Hidden
    if (-not $p.WaitForExit(300000)) { Stop-Process -Id $p.Id -Force; Write-Warning 'não terminou no prazo' }
    if (Test-Path $log) { Get-Content $log } else { Write-Warning "sem relatório (código $($p.ExitCode))" }
} finally {
    Remove-Item Env:COSS_DOCS_OFFSCREEN, Env:GPUI_WINDOWS_CLOAKED, Env:COSS_DOCS_BENCH_CHAT, Env:COSS_DOCS_BENCH_MESSAGES, Env:COSS_DOCS_BENCH_OUT -ErrorAction SilentlyContinue
}
