# Portão das extensões do coss-gpui (o que não existe no coss.com): regras de
# geometria (`src/contracts.rs`) e roteiros de comportamento conferidos pelas
# medidas das partes (`coss_gpui::probe`), sem usar mouse nem teclado reais.
#
# Duas pistas (decisão do usuário de 30/11/2026):
# - **sem janela** (`coss_gpui::headless`, teste `headless_gate` da
#   documentação): todos os roteiros de `docs/src/gate.rs`, com o relógio
#   simulado e o texto do DirectWrite, vários ao mesmo tempo. Toda a lógica:
#   geometria, gestos, hover, resposta, animações (glide, dwell, polegar,
#   rolagem rápida), contratos e a cobertura;
# - **janela real** (só no portão completo): os roteiros com passos que
#   medem pixels (`script::PIXEL_STEPS`: a tinta centrada, `ink`), numa
#   janela camuflada, e a comparação de pixels do chat com o site
#   (`inkdiff.mjs chat`, achados contra `inkdiff-baseline.json`).
#
# Reprova (código 1) com qualquer `FALHOU` ou pânico, um roteiro que não
# terminou, a cobertura (um tipo de parte com gesto desenhado que nenhum
# roteiro exercitou) e mais achados de pixels que a base.
#
# Uso: tools/parity/extension-gate.ps1 [-Only nome] [-Changed] [-Release] [-Jobs N]
# - sem opção: o portão completo (as duas pistas e os pixels);
# - `-Changed`: o portão rápido, só sem janela e só os roteiros que o diff
#   pode afetar (`gate-map.json`); `-ChangedFiles a,b` no lugar do diff;
# - `-Only nome`: um roteiro (curinga), sem janela; `-Window` também na janela;
# - `-Release`: reaproveita a última rodada completa aprovada se o código
#   (hash do conteúdo, `.md` fora) não mudou; senão roda o completo.
param([string]$Only = '', [switch]$Changed, [string[]]$ChangedFiles = @(), [switch]$Window, [switch]$Release, [int]$Jobs = 6, [string]$Exe = '')
$ErrorActionPreference = 'Stop'
$root = Split-Path (Split-Path $PSScriptRoot -Parent) -Parent
. (Join-Path $PSScriptRoot 'gate-lib.ps1')
$started = Get-Date
$stampFile = Join-Path $root 'target\gate\extension-pass.json'
$hashArgs = @{ Root = $root; Exclude = @('\.md$', '^\.agents/', '^\.claude/') }
if ($Release) {
    $inputs = Get-GateInputsHash @hashArgs
    $stamp = Test-GatePass $stampFile $inputs
    if ($stamp) {
        Write-Output ("portão das extensões: reaproveitado (rodada completa de {0}, {1} roteiros, mesmo código {2})" -f $stamp.at, $stamp.scenarios, $inputs.Substring(0, 12))
        exit 0
    }
    Write-Output 'portão das extensões: o código mudou desde a última rodada completa; rodando tudo'
}
$partial = [bool]$Only -or $Changed
$full = -not $partial
$inputsAtStart = if ($full) { Get-GateInputsHash @hashArgs } else { '' }

# A documentação compilada (a lista de roteiros e a pista de janela).
& cargo build --manifest-path (Join-Path $root 'Cargo.toml') -p coss-gpui-docs 2>&1 | Where-Object { $_ -match '^error' } | ForEach-Object { Write-Output $_ }
if (-not $Exe) { $Exe = Join-Path $root 'target\debug\coss-gpui-docs.exe' }
$copy = Copy-GateExe $Exe (Join-Path $root 'target\gate-exe')
$scenarios = Get-GateScenarioList $copy.Path 'COSS_DOCS_LIST_SCENARIOS' @('Name', 'Page', 'Theme', 'Anchor', 'Coverage', 'Suite', 'Timed', 'Window', 'Script')
$map = Get-Content (Join-Path $PSScriptRoot 'gate-map.json') -Raw | ConvertFrom-Json
if ($Only) {
    $scenarios = @($scenarios | Where-Object { $_.Name -like $Only })
    if ($scenarios.Count -eq 0) { Write-Output "FALHA nenhum roteiro com o nome '$Only'"; exit 1 }
}
if ($Changed) {
    $files = if ($ChangedFiles.Count) { $ChangedFiles } else { Get-GateChanged $root }
    $list = foreach ($s in $scenarios) {
        $f = if ($s.Suite) { @('docs/src/pages/chat_history.rs', '@shared', "@suite:$($s.Suite)") } else { @($map.docs.($s.Name)) }
        @{ name = $s.Name; files = @($f | Where-Object { $_ }) }
    }
    $picked = Select-GateScenarios $root $files @($list)
    if ($null -ne $picked) { $scenarios = @($scenarios | Where-Object { $picked -contains $_.Name }) }
    Write-Output ("portão rápido: {0} arquivo(s) mudado(s), {1} roteiro(s) sem janela: {2}" -f $files.Count, $scenarios.Count, (($scenarios | ForEach-Object Name) -join ', '))
    if ($scenarios.Count -eq 0) { Write-Output 'portão das extensões: nada a rodar'; exit 0 }
}

# Pista sem janela: todos os escolhidos.
$t0 = Get-Date
$names = if ($full) { @() } else { @($scenarios | ForEach-Object Name) }
$headless = Invoke-GateHeadless (Join-Path $root 'Cargo.toml') 'coss-gpui-docs' (Join-Path $root 'target\gate\headless-docs') $names $Jobs
$headlessSeconds = [math]::Round(((Get-Date) - $t0).TotalSeconds, 0)

# Pista de janela: os roteiros com pixels (no completo, ou com `-Window`).
$windowResults = @{}
$windowSeconds = 0
if ($full -or $Window) {
    $t0 = Get-Date
    $runs = foreach ($s in ($scenarios | Where-Object { $_.Window -eq 'window' })) {
        $envs = @{
            GPUI_WINDOWS_CLOAKED = '1'; COSS_DOCS_PROBE = '1'; COSS_DOCS_OFFSCREEN = '1'
            COSS_DOCS_PAGE = $s.Page; COSS_DOCS_THEME = $s.Theme; COSS_DOCS_SCRIPT = $s.Script
        }
        if ($s.Anchor) { $envs.COSS_DOCS_ANCHOR = $s.Anchor }
        @{ Name = $s.Name; Env = $envs; Serial = ($s.Timed -eq 'timed') }
    }
    if (@($runs).Count) { $windowResults = Invoke-GateRuns @($runs) $copy.Path $root (Join-Path $root 'target\gate\extension') 4 120 }
    $windowSeconds = [math]::Round(((Get-Date) - $t0).TotalSeconds, 0)
}

$failures = 0
$drawn = @{}
$exercised = @{}
function Test-Result($s, $r, [string]$lane) {
    $out = $r.Lines
    $bad = @($out | Where-Object { $_ -match 'FALHOU|panicked|passo desconhecido' })
    if ($r.TimedOut) { $bad += 'FALHOU o roteiro estourou o prazo' }
    $cover = @($out | Where-Object { $_ -match 'script: cobertura' })
    if ($cover.Count -eq 0) { $bad += 'FALHOU o roteiro não terminou (sem a linha de cobertura)' }
    if ($lane -eq 'sem janela') {
        foreach ($line in $cover) {
            $m = [regex]::Match($line, 'desenhados=(\S*) exercitados=(\S*)')
            if ($s.Coverage) {
                if (-not $drawn[$s.Coverage]) { $drawn[$s.Coverage] = @{}; $exercised[$s.Coverage] = @{} }
                foreach ($k in ($m.Groups[1].Value -split ',' | Where-Object { $_ })) { $drawn[$s.Coverage][$k] = $s.Name }
                foreach ($k in ($m.Groups[2].Value -split ',' | Where-Object { $_ })) { $exercised[$s.Coverage][$k] = $s.Name }
            }
        }
    }
    $measured = @($out | Where-Object { $_ -match 'contratos: (\d+) partes' } | ForEach-Object { [int]([regex]::Match($_, 'contratos: (\d+)').Groups[1].Value) })
    if ($measured.Count -gt 0 -and ($measured | Measure-Object -Minimum).Minimum -eq 0) {
        $bad += 'FALHOU nenhuma parte medida (anexos fora da página)'
    }
    # A página de referência tem tudo o que a suíte exercita: pular é falha.
    if (@($out | Where-Object { $_ -match 'script: pulado' }).Count) { $bad += 'FALHOU pulado: a página não tem o que ele exercita' }
    $note = if ($measured.Count) { " ($($measured -join ', ') partes)" } else { '' }
    if ($bad.Count -eq 0) {
        Write-Output ("ok    {0}{1} - {2} s {3}" -f $s.Name, $note, $r.Seconds, $lane)
        return
    }
    $script:failures += $bad.Count
    Write-Output ("FALHA {0} - {1} s {2}" -f $s.Name, $r.Seconds, $lane)
    $bad | Select-Object -Unique | ForEach-Object { Write-Output "      $_" }
}
foreach ($s in $scenarios) {
    $r = $headless[$s.Name]
    if (-not $r) { $failures++; Write-Output "FALHA $($s.Name) sem janela: sem resultado"; continue }
    Test-Result $s $r 'sem janela'
}
foreach ($s in ($scenarios | Where-Object { $windowResults.ContainsKey($_.Name) })) {
    Test-Result $s $windowResults[$s.Name] 'janela'
}
$pixelSeconds = 0
if ($full) {
    # Cobertura: só com a lista completa.
    foreach ($page in $drawn.Keys) {
        $missing = @($drawn[$page].Keys | Where-Object { -not $exercised[$page].ContainsKey($_) } | Sort-Object)
        if ($missing.Count) {
            $failures += $missing.Count
            Write-Output ("FALHA cobertura {0}: partes com gesto que nenhum roteiro exercitou: {1}" -f $page, ($missing -join ', '))
        } else {
            Write-Output ("ok    cobertura {0}: {1}" -f $page, (($drawn[$page].Keys | Sort-Object) -join ', '))
        }
    }
    # Pixels contra o site: não pode haver mais achados que a base.
    $t0 = Get-Date
    $base = (Get-Content (Join-Path $PSScriptRoot 'inkdiff-baseline.json') -Raw | ConvertFrom-Json).chat
    $ink = & node (Join-Path $PSScriptRoot 'inkdiff.mjs') chat --jobs 12 2>&1 | ForEach-Object { "$_" }
    $found = [regex]::Match(($ink -join "`n"), '(\d+) achado').Groups[1].Value
    $pixelSeconds = [math]::Round(((Get-Date) - $t0).TotalSeconds, 0)
    if (-not $found) { $failures++; Write-Output 'FALHA pixels do chat: a comparação não terminou' }
    elseif ([int]$found -gt $base) { $failures++; Write-Output "FALHA pixels do chat: $found achados (base $base) - $pixelSeconds s" }
    else { Write-Output "ok    pixels do chat: $found achados (base $base) - $pixelSeconds s janela" }
}
$seconds = [math]::Round(((Get-Date) - $started).TotalSeconds, 0)
Write-Output ("tempo: sem janela {0} s, janela {1} s, pixels {2} s, total {3} s" -f $headlessSeconds, $windowSeconds, $pixelSeconds, $seconds)
if ($failures -gt 0) { Write-Output "$failures falha(s) em $seconds s"; exit 1 }
# Uma rodada completa aprovada vale para o lançamento enquanto o código não mudar.
if ($full) { Save-GatePass $stampFile $inputsAtStart $copy.Hash $scenarios.Count $seconds }
Write-Output "portão das extensões: tudo certo em $seconds s"
