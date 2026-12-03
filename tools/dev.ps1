# Ponto de entrada do coss-gpui (pessoas e agentes). Sem argumentos: esta ajuda.
#
# Qual comando, em cada momento:
#   tools/dev.ps1 quick     durante o trabalho (~30 s): cargo fmt, clippy e o portão
#                           sem janela só do que o diff afeta
#   tools/dev.ps1 component NOME   um componente em < 1 min (compilação aquecida): só a
#                           página dele contra o coss (ou os contratos, numa extensão),
#                           os roteiros e testes dele; relatório com a causa candidata
#                           de cada diferença (-Region ID, -Theme, -Known)
#   tools/dev.ps1 full      antes de entregar ou commitar (~5 min): fmt --check, clippy,
#                           cargo test e o portão completo (sem janela, janela real e
#                           números contra o coss e pixels contra o site local das páginas que mudaram)
#   tools/dev.ps1 deliver   entregar a documentação ao usuário: reaproveita o `full`
#                           aprovado (ou roda), build release e troca o
#                           Desktop\coss-gpui-docs.exe aberto
#   tools/dev.ps1 release   lançamento (skill coss-release): confere versão, CHANGELOG,
#                           README e dados pessoais e reaproveita o `full`; imprime
#                           os comandos de tag e push (não publica nada)
#
# Portar um componente (skill coss-parity):
#   coss NOME [--source]  o que portar, da cópia local do coss: .tsx, imports,
#                         dependências do registro (portadas ou não), exemplos do
#                         .mdx na ordem; --source imprime o código junto.
#                         coss -Fetch busca a cópia (commit do manifesto);
#                         coss -Update traz o main e regenera o manifesto
#   new NOME              esqueleto: src/NOME.rs, página com um exemplo pendente
#                         por particle, registros (lib, page.rs, README, CHANGELOG)
#   kit NOME              definição de um nome do GPUI/GPUI Kit fixados e onde o
#                         coss-gpui já o usa (em vez de ler a biblioteca)
#
# Ferramentas (cada uma sem argumentos mostra a própria ajuda):
#   gate     o portão com opções (-Only NOME, -Script 'passos', -Window, -PixelsAll)
#   numbers  comparação numérica com o site do coss: `numbers compare [PÁGINA…]`
#            (sem navegador: números guardados em tools/parity/numbers) e
#            `numbers extract [PÁGINA…]` (lê o site local; só quando o commit muda)
#   site     o site do coss local (start|stop|status|build), da cópia target/coss-src
#   pixels   comparação de pixels de uma página com o site (sem argumentos: lista)
#   shot     captura uma página da documentação     sheet   folha de várias âncoras
#   run      roteiro de entrada simulada com capturas (janela camuflada)
#   crop     recorte de uma captura na escala original (olhe o recorte, não a tela)
#   measure  medidas numa captura                    bench   bancada da conversa
#   pdfium   baixa o PDFium fixado (SHA-256 conferido) para target/pdfium: a DLL
#            do recurso `pdfium` nos testes, exemplos e no app (-Into PASTA)
#   mode     modo de CPU agora (com jogo aberto: CPU limitada, pixels pendentes,
#            sem lançamento)
#
# Tudo roda sem tocar no desktop: janelas de teste ficam fora da tela.
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot -Parent
$targetDir = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $root 'target' }
$command = if ($args.Count) { "$($args[0])" } else { 'help' }
$rest = @($args | Select-Object -Skip 1)
$clock = [Diagnostics.Stopwatch]::StartNew()

function Show-Help {
    foreach ($l in Get-Content $PSCommandPath) { if ($l -notmatch '^﻿?#') { break }; $l -replace '^﻿?# ?', '' }
}
# Um passo: nome, comando e o que fazer se falhar. Para no primeiro que falha.
function Step([string]$Name, [scriptblock]$Run, [string]$Fix) {
    Write-Output "== $Name"
    $t = [Diagnostics.Stopwatch]::StartNew()
    & $Run
    if ($LASTEXITCODE -ne 0) {
        Write-Output ("FALHOU {0} ({1:N0} s). {2}" -f $Name, $t.Elapsed.TotalSeconds, $Fix)
        exit 1
    }
}
function Tool([string]$Path) {
    & (Join-Path $root $Path) @rest
    exit $LASTEXITCODE
}
function Gate { & (Join-Path $root 'tools/gate/gate.ps1') @args }
# Troca o executável da Área de Trabalho como num hot reload: fecha só ele,
# copia, confere o hash e abre (decisão do usuário de 28/11/2026).
function Publish-Desktop([string]$Exe) {
    $dst = Join-Path ([Environment]::GetFolderPath('Desktop')) (Split-Path $Exe -Leaf)
    $name = [IO.Path]::GetFileNameWithoutExtension($Exe)
    Get-Process -Name $name -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq $dst } | ForEach-Object { $_.Kill(); $_.WaitForExit(10000) | Out-Null }
    Copy-Item $Exe $dst -Force
    $want = (Get-FileHash $Exe -Algorithm SHA256).Hash
    if ((Get-FileHash $dst -Algorithm SHA256).Hash -ne $want) { throw "a cópia em $dst não bate com o build" }
    Start-Process -FilePath $dst -WorkingDirectory (Split-Path $dst)
    Write-Output "EXE: $dst"
    Write-Output "SHA-256: $want"
}

# Nesta máquina, a regra de CPU do Zapzap (com jogo aberto, metade do CCD sem
# V-Cache) vale também aqui: usa o script dele se estiver ao lado. Só nos
# comandos pesados (os de leitura não compilam nem abrem janela).
$affinity = Join-Path (Split-Path $root -Parent) 'zapzap/scripts/compute-affinity.ps1'
if ($command -notin 'help', '-h', '--help', '-?', '/?', 'coss', 'new', 'kit', 'crop', 'measure' -and (Test-Path $affinity)) {
    . $affinity
    $null = Set-ZapzapComputeAffinity
    Set-ZapzapBuildTools
}
# Motores opcionais (recursos do crate): o portão compila e testa com e sem eles.
$engines = 'coss-gpui/media-foundation,coss-gpui/pdfium,coss-gpui/wic,coss-gpui/shell'
Push-Location $root
try {
    switch ($command) {
        { $_ -in 'help', '-h', '--help', '-?', '/?' } { Show-Help; exit 0 }
        'quick' {
            Step 'cargo fmt' { cargo fmt --all } 'Erro de sintaxe: corrija e rode de novo.'
            Step 'clippy' { cargo clippy --workspace --all-targets -q -- -D warnings } 'Corrija os avisos acima (sem #[allow] para calar).'
            Step 'clippy com os motores' { cargo clippy --workspace --all-targets -q --features $engines -- -D warnings } 'Corrija os avisos acima (sem #[allow] para calar).'
            Step 'papéis (anti duplicação)' { node (Join-Path $root 'tools/gate/roles.mjs') } 'Monte o papel com o componente dono (tools/gate/roles.json); duplicação de propósito vira exceção lá, com o motivo.'
            Step 'portão rápido' { Gate -Changed } 'Leia o FALHOU de cada roteiro; a saída completa está no caminho impresso.'
        }
        'full' {
            Step 'cargo fmt --check' { cargo fmt --all --check } 'Rode tools/dev.ps1 quick (aplica o fmt).'
            Step 'clippy' { cargo clippy --workspace --all-targets -q -- -D warnings } 'Corrija os avisos acima.'
            Step 'clippy com os motores' { cargo clippy --workspace --all-targets -q --features $engines -- -D warnings } 'Corrija os avisos acima.'
            Step 'papéis (anti duplicação)' { node (Join-Path $root 'tools/gate/roles.mjs') } 'Monte o papel com o componente dono (tools/gate/roles.json); duplicação de propósito vira exceção lá, com o motivo.'
            Step 'pdfium (DLL fixada dos testes)' { & (Join-Path $root 'tools/media/fetch-pdfium.ps1') } 'Sem rede: copie a pdfium.dll fixada para target/pdfium ou defina COSS_PDFIUM.'
            Step 'cargo test' { cargo test --workspace -q --features $engines 2>&1 | Where-Object { "$_" -cmatch 'FAILED|panicked|^error|^failures:|^---- ' } } 'Corrija o teste; as travas (tests/classes.rs, tests/origin.rs) dizem o que mover para onde.'
            Step 'portão completo' { Gate -Full } 'Corrija e rode tools/dev.ps1 full de novo.'
        }
        'deliver' {
            Step 'portão (reaproveita o full aprovado)' { Gate -Release -AllowPending } 'Corrija e rode tools/dev.ps1 full.'
            Step 'build release' { cargo build --release -p coss-gpui-docs -q } 'Corrija o erro de compilação.'
            Publish-Desktop (Join-Path $targetDir 'release/coss-gpui-docs.exe')
        }
        'release' {
            $version = [regex]::Match((Get-Content Cargo.toml -Raw), '(?m)^version = "([^"]+)"').Groups[1].Value
            $tag = "v$version"
            $problems = @()
            if (git tag -l $tag) { $problems += "a tag $tag já existe: troque a versão em Cargo.toml (nunca mova uma tag publicada)" }
            if (-not (Select-String -Path CHANGELOG.md -Pattern ([regex]::Escape("## $tag")) -Quiet)) { $problems += "CHANGELOG.md sem a entrada '## $tag' no topo" }
            foreach ($f in 'README.md', 'docs/src/pages/introduction.rs', 'docs/src/pages/button.rs') {
                if (-not (Select-String -Path $f -Pattern ([regex]::Escape("tag = `"$tag`"")) -Quiet)) { $problems += "$f ainda não mostra tag = `"$tag`"" }
            }
            $private = git grep -n -i -E 'AppData|scratchpad|[A-Z]:[\\/]Developer|@gmail' -- . ':!CHANGELOG.md' ':!.claude/skills/coss-release' ':!tools/dev.ps1'
            if ($private) { $problems += "caminhos locais ou dados pessoais em arquivos versionados:`n$($private -join "`n")" }
            $dirty = @(git status --porcelain | Where-Object { $_ -notmatch '^\?\? \.(agents|claude)/' })
            if ($dirty.Count) { $problems += "há mudanças sem commit (commite antes de lançar):`n$($dirty -join "`n")" }
            if ($problems.Count) { $problems | ForEach-Object { Write-Output "FALHA $_" }; Write-Output 'Siga a skill coss-release (.claude/skills/coss-release/SKILL.md).'; exit 1 }
            if ($global:ZapzapCpuMode -and $global:ZapzapCpuMode -notin 'full', 'auto-full', 'hosted') {
                Write-Output 'FALHA jogo aberto: o lançamento exige a comparação de pixels com a CPU livre. O commit está pronto; feche o jogo e rode tools/dev.ps1 release de novo (não force ZAPZAP_CPU_MODE).'
                exit 1
            }
            Step 'portão (reaproveita o full aprovado)' { Gate -Release } 'Leia o FALHA acima; corrija, commite e rode tools/dev.ps1 release de novo.'
            Write-Output "pronto para lançar $tag. Publicar só com o pedido do usuário:"
            Write-Output "  git tag -a $tag -m `"coss-gpui $tag`""
            Write-Output "  git push origin main $tag"
        }
        'mode' {
            if (-not $global:ZapzapCpuMode) { Write-Output 'modo: sem regra de CPU (scripts do Zapzap não estão ao lado)'; exit 0 }
            $limited = $global:ZapzapCpuMode -notin 'full', 'auto-full', 'hosted'
            Write-Output ("modo: {0}{1}" -f $global:ZapzapCpuMode, $(if ($limited) { " ($global:ZapzapGameReason): CPU limitada; o full deixa os pixels pendentes e o release não sai" } else { ': CPU livre' }))
            exit 0
        }
        'gate' { Gate @rest; exit $LASTEXITCODE }
        'pixels' {
            if ($rest.Count -eq 0) {
                Write-Output 'Uso: tools/dev.ps1 pixels PÁGINA [--theme dark|light] [--region ID] [--state REGEX] [--rest-only] [--jobs N]'
                $pages = node -e "import('./tools/parity/regions.mjs').then(m => console.log(Object.keys(m.PAGES).join(', ')))"
                Write-Output "Páginas: $pages"
                exit 2
            }
            node tools/parity/inkdiff.mjs @rest; exit $LASTEXITCODE
        }
        'numbers' { node tools/parity/numbers.mjs @rest; exit $LASTEXITCODE }
        'component' { node tools/gate/component.mjs @rest; exit $LASTEXITCODE }
        'site' { node tools/parity/coss-site.mjs @rest; exit $LASTEXITCODE }
        'coss' {
            if ($rest -contains '-Fetch') { & (Join-Path $root 'tools/parity/fetch-coss.ps1'); exit $LASTEXITCODE }
            if ($rest -contains '-Update') { & (Join-Path $root 'tools/parity/fetch-coss.ps1') -Update; exit $LASTEXITCODE }
            node tools/parity/coss.mjs @rest; exit $LASTEXITCODE
        }
        'new' { node tools/parity/new-component.mjs @rest; exit $LASTEXITCODE }
        'kit' { node tools/parity/kit.mjs @rest; exit $LASTEXITCODE }
        'pdfium' { Tool 'tools/media/fetch-pdfium.ps1' }
        'crop' { Tool 'tools/parity/crop.ps1' }
        'shot' { Tool 'tools/parity/shot.ps1' }
        'sheet' { Tool 'tools/parity/sheet.ps1' }
        'run' { Tool 'tools/parity/run-script.ps1' }
        'measure' { Tool 'tools/parity/measure.ps1' }
        'bench' { Tool 'tools/parity/chat-bench.ps1' }
        default {
            Write-Output "FALHA comando desconhecido: '$command'. Comandos: quick, component, full, deliver, release, coss, new, kit, mode, pdfium, gate, numbers, site, pixels, shot, sheet, run, crop, measure, bench."
            Write-Output 'Rode tools/dev.ps1 sem argumentos para a ajuda.'
            exit 2
        }
    }
} finally { Pop-Location }
$pending = $command -in 'full', 'deliver' -and $global:ZapzapCpuMode -and $global:ZapzapCpuMode -notin 'full', 'auto-full', 'hosted'
if ($pending) { Write-Output ("tools/dev.ps1 {0}: aprovado em {1:N0} s, com os pixels pendentes (jogo aberto); o release exige rodar sem o jogo" -f $command, $clock.Elapsed.TotalSeconds) }
else { Write-Output ("tools/dev.ps1 {0}: tudo certo em {1:N0} s" -f $command, $clock.Elapsed.TotalSeconds) }
