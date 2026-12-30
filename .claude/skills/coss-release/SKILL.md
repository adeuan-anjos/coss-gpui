---
name: coss-release
description: Lançar uma versão do coss-gpui (tag semver vX.Y.Z, CHANGELOG, push) e levar essa versão para o Zapzap (troca da tag no frontend/Cargo.toml). Use quando uma mudança no coss-gpui precisar chegar ao Zapzap, quando pedirem "lançar", "versionar", "taguear" ou "atualizar o coss-gpui no Zapzap", ou para testar no Zapzap uma mudança do coss-gpui ainda sem tag.
---

# coss-release: versões do coss-gpui

Decisão do usuário (28/11/2026): o Zapzap importa o coss-gpui **só por tag**
do Git, nunca por caminho ou branch commitados. Uma mudança no coss-gpui só
chega ao Zapzap depois de lançada aqui e da troca da tag lá. Assim, cada commit
do Zapzap diz com qual coss-gpui foi testado, e o `Cargo.lock` grava o commit
exato.

```toml
# frontend/Cargo.toml do Zapzap
coss-gpui = { git = "https://github.com/adeuan-anjos/coss-gpui", tag = "v0.2.0" }
```

Commit e push são ações do usuário: lance só quando ele pedir ou aprovar o
lançamento. Esta skill não autoriza commitar por conta própria.

## Qual número

Semver em tags `vMAJOR.MINOR.PATCH`. Enquanto for 0.x:

- **Número do meio** (0.2.x → 0.3.0): quebra de API pública (método renomeado
  ou removido, tipo que muda de forma, comportamento padrão diferente que exige
  ajuste em quem usa).
- **Último número** (0.2.0 → 0.2.1): componente novo, correção, ajuste visual,
  documentação, nova versão do fork do GPUI sem quebra.

Na dúvida, procure no Zapzap (`frontend/src`) os usos do
que mudou: se algo deixa de compilar ou muda de comportamento, é quebra.

## Lançar

0. **Jogo aberto não impede o lançamento** (decisão do usuário de
   03/12/2026): a comparação de pixels roda sempre, só mais devagar com a CPU
   limitada. Não pare para esperar o PC ficar ocioso.
1. **Fork do GPUI primeiro**, se a mudança tocar o GPUI: siga a skill
   `gpui-anjos` até o fim (commits, `git push`, `[patch]` de volta para
   `git = ...` e `cargo update -p gpui -p gpui_platform_windows -p gpui_renderer_d3d11 -p gpui-base`).
   Nenhum `[patch]` com `path` pode estar no `Cargo.toml` da tag.
2. **Versão**: `version` no `Cargo.toml` (`cargo update --workspace --offline`
   atualiza o `Cargo.lock`) e uma entrada `## vX.Y.Z` no topo do `CHANGELOG.md` com data, o
   que mudou por componente, quebras de API com o que fazer e o commit do fork do
   GPUI que a versão fixa (`grep -A2 'name = "gpui"$' Cargo.lock`).
3. **Exemplos de instalação** com a tag nova: `README.md` ("Installation") e as páginas
   `docs/src/pages/introduction.rs` e `docs/src/pages/button.rs`
   (`rg 'tag = "v' README.md docs/src` mostra todos). As novidades marcadas na
   documentação (`NEWS` em `docs/src/page.rs`) são só as da
   última versão com peças novas.
4. **Validar**: `tools/dev.ps1 full -Recheck` (o `release` exige a rodada que refez tudo). O carimbo vale para o conteúdo dos
   arquivos, não para o commit: rodar antes ou depois do commit dá no mesmo (depois da troca de versão: o carimbo vale
   para o código exato da tag). Mudança visual ou de comportamento conferida pela
   skill `coss-parity`.
5. **Commits** por assunto na `main` (mensagens em português, com a linha de
   coautoria da conversa) e o commit da versão por último. Não commite `.agents/`
   nem `.claude/skills/consultar-modelos/` (ferramenta pessoal de auditoria).
6. **Conferir**: `tools/dev.ps1 release`. Ele reprova tag já existente, CHANGELOG
   ou exemplos sem a versão, caminhos locais ou dados pessoais em arquivos
   versionados (o repositório é público) e mudança sem commit; reaproveita o
   `full` aprovado se o código não mudou e imprime os comandos de publicação.
7. **Tag e envio**, só com o pedido ou a aprovação do usuário:
   ```bash
   git tag -a vX.Y.Z -m "coss-gpui vX.Y.Z"
   git push origin main vX.Y.Z
   ```
   Nunca mova nem apague uma tag publicada: o `Cargo.lock` do Zapzap aponta
   para ela. Errou? Lance a próxima (vX.Y.Z+1).

## Levar ao Zapzap

**Só quando o usuário pedir** (decisão de 28/11/2026). Lançar uma versão do
coss-gpui não autoriza trocar a tag no Zapzap: lance, avise que a versão está
pronta e espere o pedido.

1. No `frontend/Cargo.toml` do Zapzap, troque a `tag`. O
   `[patch.crates-io]` do GPUI ali deve ser o mesmo do coss-gpui (`git` do
   `gpui-anjos`, branch `main`).
2. `cargo update -p coss-gpui` e, se o fork mudou,
   `cargo update -p gpui -p gpui_platform_windows -p gpui_renderer_d3d11 -p gpui-base`, em `frontend/`.
3. Confira no `frontend/Cargo.lock` que `coss-gpui` está em
   `?tag=vX.Y.Z#<commit da tag>` e o `gpui` no mesmo commit do
   `Cargo.lock` do coss-gpui. Duas versões do GPUI no mesmo app não compilam
   juntas.
4. `cargo check` em `frontend/`, depois `scripts/frontend.ps1 full` e, para
   entregar, `scripts/frontend.ps1 deliver` (skill `zapzap-delivery`). Ajuste o código do Zapzap às quebras listadas no
   CHANGELOG.
5. O commit no Zapzap (`frontend/Cargo.toml` e `frontend/Cargo.lock`) diz a
   versão: "frontend: coss-gpui vX.Y.Z".

## Testar no Zapzap antes da tag

Para iterar nos dois projetos ao mesmo tempo, acrescente **localmente** ao
`frontend/Cargo.toml` e não commite:

```toml
[patch."https://github.com/adeuan-anjos/coss-gpui"]
coss-gpui = { path = "../../coss-gpui" }
```

Antes de commitar no Zapzap, remova o patch e rode `cargo update -p coss-gpui`;
`git diff frontend/Cargo.toml` não pode mostrar `path =`.
