# Portão das extensões do coss-gpui (o que não existe no coss.com e por
# isso fica fora da comparação de pixels): regras de geometria
# (`docs/src/contracts.rs`) e roteiros de comportamento conferidos pelas
# medidas das partes (`coss_gpui::probe`), nos dois temas, numa janela
# camuflada (nunca aparece na tela; não usa mouse nem teclado reais).
# Reprova (código 1) com qualquer `FALHOU` ou pânico.
# Uso: tools/parity/extension-gate.ps1 [-Exe caminho]
param([string]$Exe = '')
$ErrorActionPreference = 'Stop'
$root = Split-Path (Split-Path $PSScriptRoot -Parent) -Parent
if (-not $Exe) { $Exe = Join-Path $root 'target\debug\coss-gpui-docs.exe' }
if (-not (Test-Path $Exe)) { throw "Compile antes: cargo build -p coss-gpui-docs ($Exe)" }

$voice = 'mock-voice-9000002'
$doc = 'mock-doc-9000004'
$scenarios = @(
    # Geometria de tudo o que as páginas desenham, nos dois temas e na
    # coluna estreita dos blocos da página Chat (com a conversa longa).
    @{ Name = 'chat-media-dark'; Page = 'Chat Media'; Theme = 'dark'; Script = 'wait 1000; contracts' },
    @{ Name = 'chat-media-light'; Page = 'Chat Media'; Theme = 'light'; Script = 'wait 1000; contracts' },
    @{ Name = 'chat-tiles'; Page = 'Chat'; Anchor = 'Voice and files'; Theme = 'dark'; Script = 'wait 2500; contracts' },
    @{ Name = 'chat-history'; Page = 'Chat History'; Theme = 'dark'; Script = 'wait 2500; contracts' },
    # Áudio: tocar, a onda se preencher, arrastar, velocidade 1 → 1,5 → 2 → 1, pausar.
    @{ Name = 'voice'; Page = 'Chat Media'; Anchor = 'Voice message'; Theme = 'dark'; Script = "wait 800; expect $voice/lead == 0; expect $voice/waveform == 0; click-part $voice/lead; wait 1200; expect $voice/lead == 1; expect $voice/waveform > 0; drag-part $voice/waveform 0.1 0.7; expect $voice/waveform ~ 0.7; click-part $voice/trail; expect $voice/trail == 1.5; click-part $voice/trail; expect $voice/trail == 2; click-part $voice/trail; expect $voice/trail == 1; click-part $voice/lead; expect $voice/lead == 0; contracts" },
    # Documento: o botão baixa (não abre); baixando, o mesmo botão gira e a
    # barra aparece; baixado, o botão some.
    @{ Name = 'document'; Page = 'Chat Media'; Anchor = 'Document'; Theme = 'dark'; Script = "wait 800; expect $doc/action == 0; click-part $doc/action; wait 300; expect $doc/action == 1; expect $doc/progress present; contracts; wait 2800; expect $doc/action absent; expect $doc/progress absent; expect $doc/trail == 2; contracts" }
)

$failures = 0
foreach ($s in $scenarios) {
    $env:GPUI_WINDOWS_CLOAKED = '1'
    $env:COSS_DOCS_PROBE = '1'
    $args2 = @{ Page = $s.Page; Theme = $s.Theme; Script = $s.Script; Exe = $Exe }
    if ($s.Anchor) { $args2.Anchor = $s.Anchor }
    try {
        $out = & (Join-Path $PSScriptRoot 'run-script.ps1') @args2 2>&1 | ForEach-Object { "$_" }
    } finally {
        Remove-Item Env:GPUI_WINDOWS_CLOAKED, Env:COSS_DOCS_PROBE -ErrorAction SilentlyContinue
    }
    $bad = @($out | Where-Object { $_ -match 'FALHOU|panicked|passo desconhecido' })
    $measured = @($out | Where-Object { $_ -match 'contratos: (\d+) partes' } | ForEach-Object { [int]([regex]::Match($_, 'contratos: (\d+)').Groups[1].Value) })
    # Uma página sem nada medido é falha: o portão não pode passar por não ver nada.
    if ($measured.Count -gt 0 -and ($measured | Measure-Object -Minimum).Minimum -eq 0) {
        $bad += 'FALHOU nenhuma parte medida (COSS_DOCS_PROBE ou anexos fora da página)'
    }
    if ($bad.Count -eq 0) {
        Write-Output ("ok    {0} ({1} partes)" -f $s.Name, (($measured | ForEach-Object { $_ }) -join ', '))
    } else {
        $failures += $bad.Count
        Write-Output ("FALHA {0}" -f $s.Name)
        $bad | ForEach-Object { Write-Output "      $_" }
    }
}
if ($failures -gt 0) { Write-Output "$failures falha(s)"; exit 1 }
Write-Output 'portão das extensões: tudo certo'
