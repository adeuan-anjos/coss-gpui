# Mede a conversa grande do ChatHistory (docs/src/bench.rs) numa janela
# camuflada: nunca aparece na tela, não toca no mouse nem em outras janelas.
# Uso: tools/parity/chat-bench.ps1 [-Frames 300] [-Messages 100000] [-Debug]
#
# A bancada roda em prioridade Normal, como o app aberto pela pessoa. Quem a
# chama pelos scripts de compilação herda BelowNormal, e aí qualquer outro
# trabalho na máquina (um build, um teste) a deixa sem CPU: em 29/11/2026 isso
# deu "quadros lentos" de 200 ms a 2,3 s que não eram do código. A carga da CPU
# durante a medida sai no relatório; acima de 50% o número não vale.
param(
    [int]$Frames = 300,
    [int]$Messages = 100000,
    [switch]$Debug
)
$ErrorActionPreference = 'Stop'
$root = Split-Path (Split-Path $PSScriptRoot -Parent) -Parent
$targetDir = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $root 'target' }
$profile = if ($Debug) { 'debug' } else { 'release' }
$exe = Join-Path $targetDir "$profile\coss-gpui-docs.exe"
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
    $cpu = New-Object System.Diagnostics.PerformanceCounter('Processor Information', '% Processor Utility', '_Total')
    [void]$cpu.NextValue()
    $p = Start-Process -FilePath $exe -WorkingDirectory $root -PassThru -WindowStyle Hidden
    try { $p.PriorityClass = 'Normal' } catch { Write-Warning "prioridade: $_" }
    $load = @()
    while (-not $p.WaitForExit(1000)) {
        $load += $cpu.NextValue()
        if ($load.Count -ge 300) { Stop-Process -Id $p.Id -Force; Write-Warning 'não terminou no prazo'; break }
    }
    if (Test-Path $log) { Get-Content $log } else { Write-Warning "sem relatório (código $($p.ExitCode))" }
    if ($load.Count -gt 0) {
        # A bancada sozinha usa um núcleo; o resto é de outros processos.
        $mean = ($load | Measure-Object -Average).Average
        Write-Output ("carga da CPU durante a medida: média {0:N0}%, máx {1:N0}%" -f $mean, ($load | Measure-Object -Maximum).Maximum)
        if ($mean -gt 50) { Write-Warning 'CPU ocupada por outros processos: os tempos desta medida não valem; repita com a máquina livre' }
    }
} finally {
    Remove-Item Env:COSS_DOCS_OFFSCREEN, Env:GPUI_WINDOWS_CLOAKED, Env:COSS_DOCS_BENCH_CHAT, Env:COSS_DOCS_BENCH_MESSAGES, Env:COSS_DOCS_BENCH_OUT -ErrorAction SilentlyContinue
}
