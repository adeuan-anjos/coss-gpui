# Portão de comportamento da documentação: os roteiros de `docs/src/gate.rs`
# (geometria, gestos, hover, resposta, animações, contratos, cobertura) e os
# pixels contra o site das páginas mudadas. Use pelo ponto de entrada: `tools/dev.ps1`
# (`quick`, `full`, `release`); este script é a peça de baixo.
#
# Duas pistas: sem janela (`coss_gpui::headless`, relógio simulado, todos os
# roteiros) e janela real camuflada (só os roteiros com `ink` e o
# `inkdiff.mjs` das páginas cuja impressão mudou contra `pixels-baseline.json`,
# no completo; `-PixelsAll` compara todas).
#
# Uso: tools/gate/gate.ps1 -Changed | -Full | -Release | -Only NOME [-Window] [-Script 'passos']
#   -Changed   rápido: só sem janela, só o que o diff afeta (map.json)
#   -Full      completo: sem janela, janela e pixels das páginas mudadas; grava o carimbo
#   -Release   reaproveita o carimbo se o código não mudou; senão, -Full
#              (com jogo aberto os pixels ficam pendentes e o -Release reprova,
#              salvo -AllowPending, usado pela entrega da documentação)
#   -Only NOME um roteiro (curinga) sem janela; -Window também na janela
#   -Script    troca os passos do roteiro de -Only (investigar sem janela)
# Saída por roteiro: target/gate/headless-docs/NOME.out.txt.
param([string]$Only = '', [switch]$Changed, [switch]$Full, [string[]]$ChangedFiles = @(), [switch]$Window, [switch]$Release, [string]$Script = '', [switch]$AllowPending, [switch]$PixelsAll, [switch]$NumbersAll, [int]$Jobs = 0, [string]$Exe = '', [string]$TestExe = '')
if (-not ($Only -or $Changed -or $Full -or $Release)) {
    foreach ($l in Get-Content $PSCommandPath) { if ($l -notmatch '^#') { break }; $l -replace '^# ?', '' }
    exit 2
}
if ($Script -and -not $Only) { Write-Output 'FALHA -Script precisa de -Only NOME (a página do roteiro onde os passos rodam)'; exit 2 }
$ErrorActionPreference = 'Stop'
$root = Split-Path (Split-Path $PSScriptRoot -Parent) -Parent
$targetDir = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $root 'target' }
. (Join-Path $PSScriptRoot 'lib.ps1')
. (Join-Path $PSScriptRoot 'compare-result.ps1')
$started = Get-Date
if ($Jobs -le 0) {
    $Jobs = if ($env:CARGO_BUILD_JOBS -match '^[1-9]\d*$') { [int]$env:CARGO_BUILD_JOBS } else { [Environment]::ProcessorCount }
    $Jobs = [Math]::Clamp([int]$Jobs, 1, 16)
}
$stampFile = Join-Path $root 'target\gate\extension-pass.json'
$hashArgs = @{ Root = $root; Exclude = @('\.md$', '^\.agents/', '^\.claude/') }
if ($Release) {
    $inputs = Get-GateInputsHash @hashArgs
    $stamp = Test-GatePass $stampFile $inputs
    if ($stamp) {
        Write-Output ("portão da documentação: reaproveitado (rodada completa de {0}, {1} roteiros, mesmo código {2})" -f $stamp.at, $stamp.scenarios, $inputs.Substring(0, 12))
        exit 0
    }
    Write-Output 'portão da documentação: nenhuma rodada completa aprovada para este código; rodando tudo'
}
$partial = [bool]$Only -or $Changed
$full = -not $partial
if ($full -and (Test-Path $stampFile)) { Remove-Item -LiteralPath $stampFile }
$inputsAtStart = if ($full) { Get-GateInputsHash @hashArgs } else { '' }

# A documentação compilada (a lista de roteiros e a pista de janela).
$build = & cargo build --manifest-path (Join-Path $root 'Cargo.toml') -p coss-gpui-docs 2>&1 | ForEach-Object { "$_" }
if ($LASTEXITCODE -ne 0) {
    $build | Where-Object { $_ -match '^(error|warning: unused)|-->' } | Select-Object -First 30 | ForEach-Object { Write-Output $_ }
    Write-Output 'FALHA a documentação não compila: corrija o erro acima e rode de novo'
    exit 1
}
if (-not $Exe) { $Exe = Join-Path $targetDir 'debug\coss-gpui-docs.exe' }
$copy = Copy-GateExe $Exe (Join-Path $root 'target\gate-exe')
$scenarios = Get-GateScenarioList $copy.Path 'COSS_DOCS_LIST_SCENARIOS' @('Name', 'Page', 'Theme', 'Anchor', 'Coverage', 'Suite', 'Timed', 'Window', 'Script')
$map = Get-Content (Join-Path $PSScriptRoot 'map.json') -Raw | ConvertFrom-Json
if ($Only) {
    $scenarios = @($scenarios | Where-Object { $_.Name -like $Only })
    if ($scenarios.Count -eq 0) { Write-Output "FALHA nenhum roteiro com o nome '$Only'"; exit 1 }
}
# Comparação numérica com o site do coss (`tools/parity/numbers.mjs`, sem
# navegador: os números do coss estão guardados em tools/parity/numbers). No
# rápido e no completo, só as páginas cuja impressão mudou desde a última
# aprovação. -NumbersAll ignora o cache para uma auditoria integral.
$numbersFailures = 0
$numbersSeconds = 0
if (-not $Only) {
    & node (Join-Path $root 'tools/parity/selftest.mjs')
    if ($LASTEXITCODE -ne 0) { throw 'Falha nos controles positivos do comparador' }
    $numPages = @(& node (Join-Path $PSScriptRoot 'pixel-pages.mjs') $root numbers | ConvertFrom-Json)
    if ($LASTEXITCODE -ne 0 -or !$numPages.Count) { throw 'Inventário numérico incompleto' }
    $numPassFile = if ($TestExe) { Join-Path $root 'target\gate\numbers-engines-pass.json' }
                   else { Join-Path $root 'target\gate\numbers-pass.json' }
    $numPass = @{}
    if (Test-Path $numPassFile) { (Get-Content $numPassFile -Raw | ConvertFrom-Json).PSObject.Properties | ForEach-Object { $numPass[$_.Name] = $_.Value } }
    $numTodo = @($numPages | Where-Object { $NumbersAll -or $numPass[$_.page] -ne $_.hash })
    Write-Output ("números: {0} página(s) com original, {1} a comparar: {2}" -f $numPages.Count, @($numTodo).Count, ((@($numTodo) | ForEach-Object page) -join ', '))
    if (@($numTodo).Count) {
        $t0 = Get-Date
        foreach ($p in @($numTodo)) { $numPass.Remove($p.page) }
        $oldExe = $env:NUMBERS_TEST_EXE
        try {
            $env:NUMBERS_TEST_EXE = $TestExe
            $numOut = @(& node (Join-Path $root 'tools/parity/numbers.mjs') compare @($numTodo | ForEach-Object page) --jobs $Jobs 2>&1 | ForEach-Object { "$_" })
            $numExit = $LASTEXITCODE
        } finally { $env:NUMBERS_TEST_EXE = $oldExe }
        $numbersSeconds = [math]::Round(((Get-Date) - $t0).TotalSeconds, 0)
        $numOut | Where-Object { $_ -match '^(FALHA|aviso|resolvida:|números:)' } | ForEach-Object { Write-Output $_ }
        foreach ($p in @($numTodo)) {
            $bad = $numOut | Where-Object { $_ -match ('^FALHA números ' + [regex]::Escape($p.page) + ' \(') }
            if ($bad) { continue }
            if (Test-NumberOutput $numExit $numOut $p.page) {
                $numPass[$p.page] = $p.hash
            } elseif ($numExit -eq 0) {
                $numbersFailures++
                Write-Output "FALHA números $($p.page): saída incompleta, duplicada ou comparador reprovado (código $numExit)"
            }
        }
        if ($numExit -ne 0) {
            $numbersFailures++
            Write-Output "FALHA comparador numérico terminou com código $numExit"
            if (!($numOut -match '^números:')) { $numOut | Select-Object -Last 10 | Write-Output }
        }
        $numbersFailures += @($numOut | Where-Object { $_ -match '^FALHA' }).Count
        New-Item -ItemType Directory -Force (Split-Path $numPassFile) | Out-Null
        ($numPass | ConvertTo-Json) | Set-Content $numPassFile -Encoding utf8
    }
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
    if ($scenarios.Count -eq 0) {
        if ($numbersFailures) { Write-Output "FALHA números: $numbersFailures página(s)/falha(s); relatórios em target/parity/numbers"; exit 1 }
        Write-Output 'portão da documentação: nenhum roteiro a rodar'; exit 0
    }
}

# Pista sem janela: todos os escolhidos.
$t0 = Get-Date
$names = if ($full) { @() } else { @($scenarios | ForEach-Object Name) }
if ($Script) { $env:GATE_SCRIPT = $Script }
try {
    $headless = Invoke-GateHeadless (Join-Path $root 'Cargo.toml') 'coss-gpui-docs' (Join-Path $root 'target\gate\headless-docs') $names $Jobs $TestExe
} finally { Remove-Item Env:GATE_SCRIPT -ErrorAction SilentlyContinue }
$headlessSeconds = [math]::Round(((Get-Date) - $t0).TotalSeconds, 0)

# Pista de janela: os roteiros com pixels (no completo, ou com `-Window`).
$windowResults = @{}
$windowSeconds = 0
if ($full -or $Window) {
    $t0 = Get-Date
    $runs = foreach ($s in ($scenarios | Where-Object { $_.Window -eq 'window' })) {
        $envs = @{
            GPUI_WINDOWS_CLOAKED = '1'; GPUI_WINDOWS_SCALE_FACTOR = '2'; COSS_DOCS_PROBE = '1'; COSS_DOCS_OFFSCREEN = '1'
            COSS_DOCS_PAGE = $s.Page; COSS_DOCS_THEME = $s.Theme; COSS_DOCS_SCRIPT = $s.Script
        }
        if ($s.Anchor) { $envs.COSS_DOCS_ANCHOR = $s.Anchor }
        @{ Name = $s.Name; Env = $envs; Serial = ($s.Timed -eq 'timed') }
    }
    if (@($runs).Count) { $windowResults = Invoke-GateRuns @($runs) $copy.Path $root (Join-Path $root 'target\gate\extension') 4 120 }
    $windowSeconds = [math]::Round(((Get-Date) - $t0).TotalSeconds, 0)
}

$failures = $numbersFailures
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
$pixelsPending = $false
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
    # Pixels contra o site, por página (todas as portadas com original no
    # coss; `pixel-pages.mjs`): só as páginas cuja impressão digital (a página,
    # o que ela usa, o .mdx, as ferramentas e a base) mudou desde a última
    # aprovação; `-PixelsAll` compara todas. Não pode haver mais achados que a
    # base da página. Com a CPU limitada (jogo aberto, regra do Zapzap), estados
    # com tempo atrasam e a contagem não vale: fica pendente, sem carimbo.
    $pixelPages = @(& node (Join-Path $PSScriptRoot 'pixel-pages.mjs') $root | ConvertFrom-Json)
    if ($LASTEXITCODE -ne 0 -or !$pixelPages.Count) { throw 'Inventário de pixels incompleto' }
    $passFile = Join-Path $root 'target\gate\pixels-pass.json'
    $pass = @{}
    if ((Test-Path $passFile) -and -not $PixelsAll) { (Get-Content $passFile -Raw | ConvertFrom-Json).PSObject.Properties | ForEach-Object { $pass[$_.Name] = $_.Value } }
    $todo = @($pixelPages | Where-Object { $pass[$_.page] -ne $_.hash })
    foreach ($p in $pixelPages) {
        if ($p.unmatched -and $p.unmatched.site.Count) { Write-Output ("aviso pixels {0}: exemplos do coss sem par na página (confira o 'Not ported'): {1}" -f $p.page, ($p.unmatched.site -join ', ')) }
    }
    Write-Output ("pixels: {0} página(s) com original, {1} mudaram desde a última aprovação: {2}" -f $pixelPages.Count, $todo.Count, (($todo | ForEach-Object page) -join ', '))
    # Pista restrita (decisão do usuário de 01/12/2026): só o que os números
    # não pegam (forma da tinta, halos de sombra e desfoque), contra as
    # imagens guardadas do site (`inkdiff.mjs --stored`, sem navegador), nos
    # dois temas. Sem estados com tempo: vale também com o jogo aberto.
    if ($todo.Count) {
        $t0 = Get-Date
        $batch = @(& node (Join-Path $root 'tools/parity/pixel-batch.mjs') $copy.Path $Jobs @($todo | ForEach-Object page) 2>&1 | ForEach-Object { "$_" })
        if ($LASTEXITCODE -ne 0) { $failures++ }
        $batch | Where-Object { $_ -notmatch '^pixels concluídos ' } | Write-Output
        foreach ($p in $todo) {
            $pass.Remove($p.page)
            $ok = $true
            foreach ($theme in 'dark', 'light') {
                $pattern = '^pixels concluídos ' + [regex]::Escape($p.page) + ' ' + $theme + ' [1-9]\d*$'
                if (@($batch | Where-Object { $_ -match $pattern }).Count -ne 1) {
                    $ok = $false
                    Write-Output "FALHA pixels $($p.page) ($theme). Confira target/gate/pixels-$($p.page)-$theme.txt"
                }
            }
            if ($ok) { $pass[$p.page] = $p.hash } else { $failures++ }
        }
        $pixelSeconds = [math]::Round(((Get-Date) - $t0).TotalSeconds, 0)
        New-Item -ItemType Directory -Force (Split-Path $passFile) | Out-Null
        [pscustomobject]$pass | ConvertTo-Json | Set-Content $passFile -Encoding utf8
    }
}
$seconds = [math]::Round(((Get-Date) - $started).TotalSeconds, 0)
Write-Output ("tempo: números {4} s, sem janela {0} s, janela {1} s, pixels {2} s, total {3} s" -f $headlessSeconds, $windowSeconds, $pixelSeconds, $seconds, $numbersSeconds)
if ($Script) {
    foreach ($s in $scenarios) { Write-Output "---- $($s.Name) com -Script:"; $headless[$s.Name].Lines | ForEach-Object { Write-Output "  $_" } }
}
if ($failures -gt 0) {
    Write-Output "$failures falha(s) em $seconds s. Saída completa de cada roteiro: target/gate/headless-docs/NOME.out.txt (janela: target/gate/extension/NOME.out.txt)."
    exit 1
}
if ($pixelsPending -and $Release -and -not $AllowPending) {
    Write-Output 'FALHA lançamento sem a comparação de pixels (jogo aberto): feche o jogo e rode tools/dev.ps1 release de novo'
    exit 1
}
# Uma rodada completa aprovada vale para o lançamento enquanto o código não mudar.
if ($full -and -not $pixelsPending) { Save-GatePass $stampFile $inputsAtStart $copy.Hash $scenarios.Count $seconds }
if ($pixelsPending) { Write-Output "portão da documentação: aprovado sem os pixels (pendentes) em $seconds s; sem carimbo para o lançamento" }
else { Write-Output "portão da documentação: tudo certo em $seconds s" }
exit 0
