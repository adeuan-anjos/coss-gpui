# Instruções do projeto

coss-gpui é um port não oficial do coss ui (coss.com/ui) para GPUI, sobre o
GPUI Kit. O objetivo é paridade pixel perfect com o site do coss.

- Todo componente, token, fonte ou página da documentação segue a skill
  `coss-parity` (`.claude/skills/coss-parity/SKILL.md`): ler a fonte original
  em `cosscom/ui`, medir no Chrome com `tools/parity/chrome-probe.js`, conferir
  as capturas com `tools/parity/*.ps1` e registrar diferenças entre navegador
  e GPUI na página "Browser vs GPUI" (`docs/src/pages/rendering.rs`).
- **Porte é conversão do código-fonte** (regras na seção 0 da skill
  `coss-parity`): converter o `.tsx` e o particle classe por classe, com
  estados, transições e o comportamento do Base UI; exemplos montados só com
  componentes já portados (amplie o componente em vez de desenhar à mão);
  "Not ported" de cada página sempre em dia. Nunca recriar olhando o site.
- Use sempre o GPUI re-exportado em `coss_gpui::kit`. GPUI Kit fixado com `=`.
- O GPUI vem do fork privado `adeuan-anjos/gpui-anjos` (`[patch.crates-io]`).
  Correções no GPUI e atualizações dele seguem a skill `gpui-anjos`
  (`.claude/skills/gpui-anjos/SKILL.md`); nada de PR para o Zed.
- **Versões por tag** (decisão do usuário de 28/11/2026): o Zapzap importa o
  coss-gpui por `git` + `tag = "vX.Y.Z"`, nunca por branch. Para lançar:
  commits na `main`, `version` do `Cargo.toml` e entrada no `CHANGELOG.md`
  (semver; em 0.x, quebra de API sobe o número do meio), atualizar a tag nos
  exemplos de instalação (README, páginas Introduction e Button),
  `git tag -a vX.Y.Z`, `git push origin main vX.Y.Z`. Só depois trocar a tag
  no `frontend/Cargo.toml` do Zapzap. O fork do GPUI vai antes: enviado e com o
  `[patch]` de volta em `git = ...` (nunca `path`) em todos os projetos.
- O app `docs/` (`cargo run -p coss-gpui-docs`) é a vitrine e o banco de testes
  visuais. Cada componente tem página com todos os exemplos do `.mdx` original.
- Não controle o desktop do usuário: capture só janelas abertas pelos scripts.
  Para conferir Menu, Popover e Tooltip abertos, use `COSS_DOCS_OPEN`
  (`shot.ps1 -Open <id>`), não cliques simulados.
- Auditorias independentes (Neon e Astra) seguem a skill `consultar-modelos`
  (`.agents/skills/consultar-modelos/SKILL.md`), sempre com
  `--orquestrador claude`; confira cada achado no código antes de agir.
- Licenças: código do coss ui (MIT, aviso em `LICENSE`), Cal Sans
  (OFL-1.1, `assets/fonts/OFL.txt`), ícones Lucide (ISC).
