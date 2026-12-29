---
name: gpui-anjos
description: Corrigir algo no próprio GPUI ou atualizar o GPUI usado pelo coss-gpui e pelo Zapzap. O GPUI vem do fork público github.com/adeuan-anjos/gpui-anjos (gpui-pre, gpui-pre-windows e gpui-base, as primitivas do GPUI Kit, com as nossas correções), ligado por [patch.crates-io]. Use quando um bug ou limitação estiver no GPUI e não no coss-gpui, quando o GPUI Kit pedir outra versão do gpui-pre, ou quando o Cargo reclamar do patch.
---

# gpui-anjos: o nosso GPUI

O coss-gpui e o frontend do Zapzap compilam com o GPUI do repositório público
[adeuan-anjos/gpui-anjos](https://github.com/adeuan-anjos/gpui-anjos), não com
o do crates.io. Decisão do usuário (28/11/2026): correções no GPUI ficam **só
nesse fork**. Não abra PR, issue nem discussão no Zed.

## O que existe

- Branch `upstream`: cópias exatas de `gpui-pre` e `gpui-pre-windows` como
  publicados no crates.io, um commit por versão, sem mudanças.
- Branch `main`: `upstream` + as nossas correções, um commit por correção, e os
  merges de cada versão nova. A lista atual de correções está no README do fork.
- Nos projetos (`coss-gpui/Cargo.toml` e `zapzap/frontend/Cargo.toml`):

  ```toml
  [patch.crates-io]
  gpui = { git = "https://github.com/adeuan-anjos/gpui-anjos", rev = "<commit>" }
  gpui_platform_windows = { git = "https://github.com/adeuan-anjos/gpui-anjos", rev = "<commit>" }
  gpui_renderer_d3d11 = { git = "https://github.com/adeuan-anjos/gpui-anjos", rev = "<commit>" }
  gpui_platform_apple = { git = "https://github.com/adeuan-anjos/gpui-anjos", rev = "<commit>" }
  gpui_renderer_wgpu = { git = "https://github.com/adeuan-anjos/gpui-anjos", rev = "<commit>" }
  gpui-base = { git = "https://github.com/adeuan-anjos/gpui-anjos", rev = "<commit>" }
  ```

  O commit é o do branch `gpui-0.3` (o mesmo do `Cargo.toml` e do README do
  coss-gpui). Os apps na v0.14.x ainda usam o bloco antigo (`gpui-pre*`, `main`). Repositório público: o Cargo baixa sem credenciais.
  O histórico até 28/12/2026, com os commits de antes da abertura, está em
  `gpui-anjos-arquivo` (privado).
- Não existe cópia fixa no computador. Clone numa pasta temporária quando
  precisar e apague ao terminar.
- **Compilação de cópia temporária vai para o disco D** (decisão do usuário
  de 29/11/2026): o Cargo cria o `target` dentro da pasta do projeto, e o
  `%TEMP%` fica no C (cada cópia compilando o GPUI ocupava 2 a 6 GB; foram
  22 GB). Antes de compilar um clone ou worktree temporário (do fork ou do
  coss-gpui), defina `$env:CARGO_TARGET_DIR = 'D:\cargo-temp\<nome da
  cópia>'` só naquele processo (nunca com `setx`). Ao terminar, apague o
  clone **e** essa pasta.

Regra de ouro: **nunca reescreva a `main`** (nada de rebase, amend ou
force-push nela). Os `Cargo.lock` dos projetos apontam para commits dela; se
um commit sumir, quem tiver o lock antigo não compila mais.

## Antes de mexer: é mesmo do GPUI?

Primeiro confirme que o problema não se resolve no coss-gpui (cor, opacidade,
medidas, composição ficam lá). Vai para o fork o que for comportamento do
próprio GPUI: texto, fontes, layout, renderização, plataforma. Exemplos que já
foram para lá: o raio dos anéis de `box-shadow`, a rolagem aninhada, a espera
do `img`. Quando o GPUI desenha diferente do CSS em todos os componentes, a
correção é no fork, não um contorno repetido em cada componente; consulte a
lista do README do fork antes de compensar algo no coss-gpui. Meça antes e
depois (skill `coss-parity`: probe no Chrome, `COSS_DOCS_MEASURE`,
`tools/dev.ps1 shot`/`measure`).

## Fazer uma correção nova

1. `git clone https://github.com/adeuan-anjos/gpui-anjos <pasta temporária>`.
2. No projeto onde vai testar, troque temporariamente o `[patch]` por
   `path = "<pasta>/gpui-pre"` e `path = "<pasta>/gpui-pre-windows"` e compile.
3. Corrija na `main`, **um commit por correção**, mensagem em português:
   qual era o problema, a causa e como foi medido.
4. Acrescente a correção à lista "Como o histórico está organizado" do README
   do fork e, se mudar o que se vê na tela, à página "Browser vs GPUI" do
   coss-gpui (`docs/src/pages/rendering.rs`).
5. `cargo clippy --workspace -- -D warnings` e as medições do coss-gpui.
6. `git push origin main`, volte o `[patch]` para `git = ...`, rode
   `cargo update -p gpui-pre -p gpui-pre-windows -p gpui-base` em **cada** projeto que usa o
   fork (coss-gpui e `zapzap/frontend`) e apague o clone.

## Atualizar o GPUI (merge de uma versão nova)

Desde 28/12/2026 a base é o GPUI oficial 0.3.0, no branch `gpui-0.3` (pastas
`gpui`, `gpui_platform_windows`, `gpui_renderer_d3d11`, `gpui_platform_apple`,
`gpui_renderer_wgpu` e `gpui-base`), e o coss-gpui fixa o commit por `rev`. A
`main` ficou no `gpui-pre` 0.3.14 e não muda: atende até a v0.14.1. Os passos
abaixo valem para o branch novo, com esses nomes no lugar de `gpui-pre*`.

Quando o GPUI Kit pedir outra versão do `gpui-pre` ou do `gpui-base` (o Cargo
acusa que o patch não serve mais):

1. Clone o fork numa pasta temporária.
2. Num projeto, suba a versão do `gpui-kit` e rode `cargo fetch` para baixar os
   pacotes novos em `~/.cargo/registry/src/*/gpui-pre-<versão>`,
   `gpui-pre-windows-<versão>` e `gpui-base-<versão>` (o erro do patch é
   esperado até o passo 5).
3. `git checkout upstream`. Apague o conteúdo de `gpui-pre/`,
   `gpui-pre-windows/` e `gpui-base/`, copie os pacotes novos para lá, remova
   `.cargo_vcs_info.json` e `.cargo-ok`, e faça o commit
   `Base: <pacotes> <versão>`. Nenhuma alteração nossa aqui.
4. `git checkout main` e `git merge upstream`.
5. Conflitos: resolva mantendo a intenção de cada correção nossa (README do
   fork). Se o GPUI oficial passou a resolver um dos problemas, fique com a
   versão oficial naquele trecho e tire a correção da lista do README.
6. Compile os projetos apontando o `[patch]` para a pasta clonada (`path`),
   rode Clippy, testes e as medições da skill `coss-parity`. Larguras de
   referência dos botões a 200%: 140/112/132/148/168 px físicos; rótulos do
   Button a no máximo ~0,3 px do Chrome com `COSS_DOCS_MEASURE=1`.
7. `git push origin main upstream`, volte o `[patch]` para `git = ...`, rode
   `cargo update -p gpui-pre -p gpui-pre-windows -p gpui-base` em cada projeto e apague o
   clone.

## Problemas comuns

- **Cargo não consegue baixar o fork**: confira `gh auth status` e
  `git ls-remote https://github.com/adeuan-anjos/gpui-anjos`; se o git funciona
  e o Cargo não, acrescente `[net] git-fetch-with-cli = true` ao
  `.cargo/config.toml` do projeto.
- **"patch was not used"**: a versão no fork não bate com a que o `gpui-kit`
  exige; siga "Atualizar o GPUI".
- **Projeto novo usando o coss-gpui**: copie o mesmo bloco `[patch.crates-io]`
  para o `Cargo.toml` dele; o Cargo ignora `[patch]` de dependências e a
  compilação falha em `coss_gpui::font_variations`.
- Testes internos do `gpui-pre` não rodam a partir do pacote publicado (faltam
  dependências de teste do repositório do Zed); a cobertura fica nos testes e
  medições do coss-gpui.
