# Portão das extensões do coss-gpui (o que não existe no coss.com e por
# isso fica fora da comparação de pixels): regras de geometria
# (`src/contracts.rs`) e roteiros de comportamento conferidos pelas
# medidas das partes (`coss_gpui::probe`), numa janela camuflada (nunca
# aparece na tela; não usa mouse nem teclado reais).
#
# Reprova (código 1) com:
# - qualquer `FALHOU` ou pânico, inclusive gesto sem efeito e rolagem que
#   salta (`coss_gpui::script`);
# - um roteiro que não terminou (sem a linha de cobertura do fim, ou no
#   prazo estourado): o portão não passa por não ver nada;
# - cobertura: numa página, um tipo de parte com gesto
#   (`probe::here_interactive`) desenhado que nenhum roteiro exercitou.
#
# A página Chat History roda a suíte de referência da conversa
# (`coss_gpui::script::CONVERSATION_SUITE`), a mesma que o Zapzap roda.
# Uso: tools/parity/extension-gate.ps1 [-Exe caminho] [-Only nome]
param([string]$Exe = '', [string]$Only = '')
$ErrorActionPreference = 'Stop'
$root = Split-Path (Split-Path $PSScriptRoot -Parent) -Parent
if (-not $Exe) { $Exe = Join-Path $root 'target\debug\coss-gpui-docs.exe' }
if (-not (Test-Path $Exe)) { throw "Compile antes: cargo build -p coss-gpui-docs ($Exe)" }

$voice = 'mock-voice-9000002'
$doc = 'mock-doc-9000004'
$scenarios = @(
    # Geometria de tudo o que as páginas desenham, nos dois temas e na
    # coluna estreita dos blocos da página Chat (com a conversa longa).
    @{ Name = 'chat-media-dark'; Page = 'Chat Media'; Theme = 'dark'; Script = 'wait 1000; contracts'; Coverage = 'Chat Media' },
    @{ Name = 'chat-media-light'; Page = 'Chat Media'; Theme = 'light'; Script = 'wait 1000; contracts'; Coverage = 'Chat Media' },
    @{ Name = 'chat-tiles'; Page = 'Chat'; Anchor = 'Voice and files'; Theme = 'dark'; Script = 'wait 2500; contracts' },
    @{ Name = 'chat-history'; Page = 'Chat History'; Theme = 'dark'; Script = 'wait 2500; contracts'; Coverage = 'Chat History' },
    # Áudio: tocar, a onda se preencher, arrastar, velocidade 1 → 1,5 → 2 → 1, pausar.
    @{ Name = 'voice'; Page = 'Chat Media'; Anchor = 'Voice message'; Theme = 'dark'; Coverage = 'Chat Media'; Script = "wait 800; expect $voice/lead == 0; expect $voice/waveform == 0; click-part $voice/lead; wait 1200; expect $voice/lead == 1; expect $voice/waveform > 0; drag-part $voice/waveform 0.1 0.7; expect $voice/waveform ~ 0.7; click-part $voice/trail; expect $voice/trail == 1.5; click-part $voice/trail; expect $voice/trail == 2; click-part $voice/trail; expect $voice/trail == 1; click-part $voice/lead; expect $voice/lead == 0; contracts" },
    # Áudio pelo teclado, com a página rolável em volta: a onda fica com as teclas.
    @{ Name = 'voice-keys'; Page = 'Chat Media'; Anchor = 'Voice message'; Theme = 'dark'; Coverage = 'Chat Media'; Script = "wait 800; click-part $voice/waveform 0.5 0.5; key home; expect $voice/waveform == 0; key right; expect $voice/waveform > 0; key end; expect $voice/waveform == 1; key home; expect $voice/waveform == 0" },
    # Documento: o botão baixa (não abre); baixando, o mesmo botão gira e a
    # barra aparece; baixado, o botão some e a linha abre.
    @{ Name = 'document'; Page = 'Chat Media'; Anchor = 'Document'; Theme = 'dark'; Coverage = 'Chat Media'; Script = "wait 800; expect $doc/action == 0; click-part $doc/action; wait 300; expect $doc/action == 1; expect $doc/progress present; contracts; wait 2800; expect $doc/action absent; expect $doc/progress absent; expect $doc/trail == 2; contracts; click-part $doc/row" },
    # Foto e vídeo não baixados, a foto, o vídeo e o mapa: cada gesto avisa o app.
    @{ Name = 'media-photo'; Page = 'Chat Media'; Anchor = 'Photo'; Theme = 'dark'; Coverage = 'Chat Media'; Script = 'wait 1000; click-part kind:download:last; click-part kind:media:0' },
    @{ Name = 'media-video'; Page = 'Chat Media'; Anchor = 'Video'; Theme = 'dark'; Coverage = 'Chat Media'; Script = 'wait 1000; click-part kind:download:last; click-part kind:media:0' },
    @{ Name = 'media-more'; Page = 'Chat Media'; Anchor = 'Location'; Theme = 'dark'; Coverage = 'Chat Media'; Script = 'wait 1000; click-part kind:media:last' },
    # Responder na página da extensão (a mesma conversa da Chat History).
    @{ Name = 'chat-reply'; Page = 'Chat Reply'; Theme = 'dark'; Script = 'wait 2500; suite reply' }
)
# A suíte de referência da conversa, um roteiro por janela, com a página
# rolada para a conversa caber inteira na janela.
$env:COSS_DOCS_LIST_SUITE = '1'
try { $suite = @(& $Exe | Where-Object { $_ }) } finally { Remove-Item Env:COSS_DOCS_LIST_SUITE }
if ($suite.Count -eq 0) { throw 'a suíte de referência veio vazia' }
foreach ($name in $suite) {
    $scenarios += @{ Name = "history-$name"; Page = 'Chat History'; Theme = 'dark'; Coverage = 'Chat History'; Script = "wait 2500; wheel 700 200 -300; wait 600; suite $name" }
}
if ($Only) {
    $scenarios = @($scenarios | Where-Object { $_.Name -like $Only })
    # Um filtro que não acha nada não pode passar sem rodar nada.
    if ($scenarios.Count -eq 0) { Write-Output "FALHA nenhum roteiro com o nome '$Only'"; exit 1 }
}

$failures = 0
$drawn = @{}
$exercised = @{}
foreach ($s in $scenarios) {
    $env:GPUI_WINDOWS_CLOAKED = '1'
    $env:COSS_DOCS_PROBE = '1'
    $args2 = @{ Page = $s.Page; Theme = $s.Theme; Script = $s.Script; Exe = $Exe; TimeoutSeconds = 90 }
    if ($s.Anchor) { $args2.Anchor = $s.Anchor }
    try {
        $out = & (Join-Path $PSScriptRoot 'run-script.ps1') @args2 2>&1 | ForEach-Object { "$_" }
        $code = $LASTEXITCODE
    } finally {
        Remove-Item Env:GPUI_WINDOWS_CLOAKED, Env:COSS_DOCS_PROBE -ErrorAction SilentlyContinue
    }
    $bad = @($out | Where-Object { $_ -match 'FALHOU|panicked|passo desconhecido' })
    if ($code -eq 3) { $bad += 'FALHOU o roteiro estourou o prazo' }
    $cover = @($out | Where-Object { $_ -match 'script: cobertura' })
    if ($cover.Count -eq 0) { $bad += 'FALHOU o roteiro não terminou (sem a linha de cobertura)' }
    foreach ($line in $cover) {
        $m = [regex]::Match($line, 'desenhados=(\S*) exercitados=(\S*)')
        if ($s.Coverage) {
            if (-not $drawn[$s.Coverage]) { $drawn[$s.Coverage] = @{}; $exercised[$s.Coverage] = @{} }
            foreach ($k in ($m.Groups[1].Value -split ',' | Where-Object { $_ })) { $drawn[$s.Coverage][$k] = $s.Name }
            foreach ($k in ($m.Groups[2].Value -split ',' | Where-Object { $_ })) { $exercised[$s.Coverage][$k] = $s.Name }
        }
    }
    $measured = @($out | Where-Object { $_ -match 'contratos: (\d+) partes' } | ForEach-Object { [int]([regex]::Match($_, 'contratos: (\d+)').Groups[1].Value) })
    # Uma página sem nada medido é falha: o portão não pode passar por não ver nada.
    if ($measured.Count -gt 0 -and ($measured | Measure-Object -Minimum).Minimum -eq 0) {
        $bad += 'FALHOU nenhuma parte medida (COSS_DOCS_PROBE ou anexos fora da página)'
    }
    $skipped = @($out | Where-Object { $_ -match 'script: pulado' })
    # A página de referência tem tudo o que a suíte exercita: pular é falha.
    if ($skipped.Count) { $bad += 'FALHOU pulado: a página não tem o que ele exercita' }
    if ($bad.Count -eq 0) {
        $note = if ($skipped.Count) { ' (pulado: a página não tem o que ele exercita)' } elseif ($measured.Count) { " ($($measured -join ', ') partes)" } else { '' }
        Write-Output ("ok    {0}{1}" -f $s.Name, $note)
    } else {
        $failures += $bad.Count
        Write-Output ("FALHA {0}" -f $s.Name)
        $bad | ForEach-Object { Write-Output "      $_" }
    }
}
# Cobertura: só com a lista completa (um `-Only` não exercita tudo).
if (-not $Only) {
    foreach ($page in $drawn.Keys) {
        $missing = @($drawn[$page].Keys | Where-Object { -not $exercised[$page].ContainsKey($_) } | Sort-Object)
        if ($missing.Count) {
            $failures += $missing.Count
            Write-Output ("FALHA cobertura {0}: partes com gesto que nenhum roteiro exercitou: {1}" -f $page, ($missing -join ', '))
        } else {
            Write-Output ("ok    cobertura {0}: {1}" -f $page, (($drawn[$page].Keys | Sort-Object) -join ', '))
        }
    }
}
if ($failures -gt 0) { Write-Output "$failures falha(s)"; exit 1 }
Write-Output 'portão das extensões: tudo certo'
