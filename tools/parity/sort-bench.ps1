# Mede o arraste na SortableList (docs/src/bench_sort.rs) ou, com -Table, a
# DataTable (docs/src/bench_table.rs) e a memória do processo, numa janela
# camuflada: nunca aparece na tela, não toca no mouse nem em outras janelas.
# Uso: tools/parity/sort-bench.ps1 [-Rows 10000] [-Table [-Full]] [-Tabs] [-Debug]
# Com -Table -Columns 2000, uma tabela cruzada com tons e tantas colunas.
# Com -Ai, os componentes de agentes de IA (docs/src/bench_ai.rs), -Rows quadros
# por cena; -Only TRECHO, só as cenas com esse nome.
# Com -Table -Bars, células com barras, em -Columns colunas; com -Plain também, os
# mesmos textos sem elas, para comparar. Com -Full, mede a rolagem para os lados.
# Com -Chart, os gráficos (docs/src/bench_chart.rs) com o ponteiro passando.
# Com -Tree, a TreeGrid (docs/src/bench_tree.rs) com -Rows folhas em três ramos.
# Com -List, a lista de alturas variáveis (docs/src/bench_list.rs) com -Rows linhas.
# Com -Command, o Command (docs/src/bench_command.rs) com -Rows itens.
# Com -Wheel, a RadialMenu e o menu de grupo (docs/src/bench_wheel.rs).
# Com -Tabs, a FolderTabs (docs/src/bench_tabs.rs) com -Rows abas.
#
# A bancada roda em prioridade Normal, como o app aberto pela pessoa. Quem a
# chama pelos scripts de compilação herda BelowNormal, e aí qualquer outro
# trabalho na máquina (um build, um teste) a deixa sem CPU: em 29/11/2026 isso
# deu "quadros lentos" de 200 ms a 2,3 s que não eram do código. A carga da CPU
# durante a medida sai no relatório; acima de 50% o número não vale.
param(
    [int]$Rows = 10000,
    [switch]$Table,
    [switch]$Tabs,
    [switch]$Ai,
    [string]$Only = '',
    [switch]$Chart,
    [switch]$Wheel,
    [switch]$Tree,
    [switch]$List,
    [switch]$Command,
    [switch]$Full,
    [int]$Columns,
    [switch]$Bars,
    [switch]$Plain,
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
$log = Join-Path $out ($Ai ? 'ai-bench.txt' : $Tree ? 'tree-bench.txt' : $List ? 'list-bench.txt' : $Command ? 'command-bench.txt' : $Wheel ? 'wheel-bench.txt' : $Chart ? 'chart-bench.txt' : $Tabs ? 'tabs-bench.txt' : $Table ? 'table-bench.txt' : 'sort-bench.txt')
$rowsVar = $Ai ? 'COSS_DOCS_BENCH_AI' : $Tree ? 'COSS_DOCS_BENCH_TREE' : $List ? 'COSS_DOCS_BENCH_LIST' : $Command ? 'COSS_DOCS_BENCH_COMMAND' : $Wheel ? 'COSS_DOCS_BENCH_WHEEL' : $Chart ? 'COSS_DOCS_BENCH_CHART' : $Tabs ? 'COSS_DOCS_BENCH_TABS' : $Table ? 'COSS_DOCS_BENCH_TABLE' : 'COSS_DOCS_BENCH_SORT'
$env:COSS_DOCS_OFFSCREEN = '1'
# Os quadros reais dos componentes de IA precisam de uma janela que o sistema
# apresente: fora da tela, mas não camuflada.
if (-not $Ai) { $env:GPUI_WINDOWS_CLOAKED = '1' }
if ($Only) { $env:COSS_DOCS_BENCH_ONLY = $Only }
Set-Item "Env:$rowsVar" "$Rows"
$env:COSS_DOCS_BENCH_OUT = $log
if ($Full) { $env:COSS_DOCS_BENCH_FULL = '1' }
if ($Bars) { $env:COSS_DOCS_BENCH_BARS = $Plain ? 'plain' : 'bars' }
if ($Columns) { $env:COSS_DOCS_BENCH_COLUMNS = "$Columns" }
Remove-Item $log -ErrorAction SilentlyContinue
try {
    $cpu = New-Object System.Diagnostics.PerformanceCounter('Processor Information', '% Processor Utility', '_Total')
    [void]$cpu.NextValue()
    $p = Start-Process -FilePath $exe -WorkingDirectory $root -PassThru -WindowStyle Hidden
    try { $p.PriorityClass = 'Normal' } catch { Write-Warning "prioridade: $_" }
    $load = @()
    while (-not $p.WaitForExit(1000)) {
        $load += $cpu.NextValue()
        if ($Table -and (Test-Path $log)) {
            # Medida pronta: a janela fica parada uns segundos para isto.
            $p.Refresh()
            $ram = $p.PrivateMemorySize64
            $gpu = (Get-Counter "\GPU Process Memory(pid_$($p.Id)_*)\Dedicated Usage" -ErrorAction SilentlyContinue).CounterSamples | Measure-Object CookedValue -Sum
            $vram = $gpu.Sum
        }
        if ($load.Count -ge ($Table ? 90 : 300)) { Stop-Process -Id $p.Id -Force; Write-Warning 'não terminou no prazo'; break }
    }
    if (Test-Path $log) { Get-Content $log } else { Write-Warning "sem relatório (código $($p.ExitCode))" }
    if ($ram) { Write-Output ('memória do processo: {0:N1} MB; memória de vídeo: {1:N1} MB' -f ($ram / 1MB), ($vram / 1MB)) }
    if ($load.Count -gt 0) {
        # A bancada sozinha usa um núcleo; o resto é de outros processos.
        $mean = ($load | Measure-Object -Average).Average
        Write-Output ("carga da CPU durante a medida: média {0:N0}%, máx {1:N0}%" -f $mean, ($load | Measure-Object -Maximum).Maximum)
        if ($mean -gt 50) { Write-Warning 'CPU ocupada por outros processos: os tempos desta medida não valem; repita com a máquina livre' }
    }
} finally {
    Remove-Item Env:COSS_DOCS_OFFSCREEN, Env:GPUI_WINDOWS_CLOAKED, "Env:$rowsVar", Env:COSS_DOCS_BENCH_FULL, Env:COSS_DOCS_BENCH_ONLY, Env:COSS_DOCS_BENCH_COLUMNS, Env:COSS_DOCS_BENCH_BARS, Env:COSS_DOCS_BENCH_OUT -ErrorAction SilentlyContinue
}
