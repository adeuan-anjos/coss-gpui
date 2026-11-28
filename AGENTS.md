# Instruções do projeto

coss-gpui é um port não oficial do coss ui (coss.com/ui) para GPUI, sobre o
GPUI Kit. O objetivo é paridade pixel perfect com o site do coss.

- Todo componente, token, fonte ou página da documentação segue a skill
  `coss-parity` (`.claude/skills/coss-parity/SKILL.md`): ler a fonte original
  em `cosscom/ui`, medir no Chrome com `tools/parity/chrome-probe.js`, conferir
  as capturas com `tools/parity/*.ps1` e registrar diferenças entre navegador
  e GPUI na página "Browser vs GPUI" (`docs/src/pages/rendering.rs`).
- Use sempre o GPUI re-exportado em `coss_gpui::kit`. GPUI Kit fixado com `=`.
- O GPUI vem do fork privado `adeuan-anjos/gpui-anjos` (`[patch.crates-io]`).
  Correções no GPUI e atualizações dele seguem a skill `gpui-anjos`
  (`.claude/skills/gpui-anjos/SKILL.md`); nada de PR para o Zed.
- O app `docs/` (`cargo run -p coss-gpui-docs`) é a vitrine e o banco de testes
  visuais. Cada componente tem página com todos os exemplos do `.mdx` original.
- Não controle o desktop do usuário: capture só janelas abertas pelos scripts.
- Licenças: código do coss ui (MIT, aviso em `LICENSE`), Cal Sans
  (OFL-1.1, `assets/fonts/OFL.txt`), ícones Lucide (ISC).
