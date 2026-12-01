# Briefing comum dos agentes da sessão de 01/12/2026

Você trabalha num worktree próprio do coss-gpui (port do coss ui para GPUI):
`D:\cargo-temp\wt-s-<nome>`, branch `sessao/<nome>`. Leia antes:
`AGENTS.md` e `.claude/skills/coss-parity/SKILL.md` do worktree, e o plano
`docs/agents/plano-sessao-2026-12-01.md` no checkout principal
(`D:\Developer\coss-gpui`, versão mais nova, com a revisão do Astra).

Regras:
- Responda e escreva commits em pt-BR. Commits na sua branch com a linha
  `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`. Sem push, sem
  rebase, sem reset, sem apagar branch ou tag; nada destrutivo no Git.
- Compile com `CARGO_TARGET_DIR=D:\cargo-temp\wt-s-<nome>-target` (defina no
  ambiente de cada comando: `$env:CARGO_TARGET_DIR='...'` no PowerShell).
- Fonte do coss: `pwsh -NoProfile -File D:\Developer\coss-gpui\tools\dev.ps1 coss NOME [--source]`
  (rode do checkout principal, só leitura). API do GPUI: `tools/dev.ps1 kit NOME`.
  Nunca clone o coss nem acesse coss.com.
- **Nada do desenho do coss muda**: converta o `.tsx` classe por classe; bug se
  corrige dentro do desenho original. Se algo parecer precisar ficar diferente,
  registre no relatório e siga.
- Validação: `tools/dev.ps1 quick` durante o trabalho e
  `node tools/parity/numbers.mjs compare PÁGINA` (com `--reuse` para iterar no
  comparador sem rodar o GPUI) só nas páginas que você mexeu. Não rode o
  `full` (eu rodo depois de juntar). Pixels: `tools/dev.ps1 pixels PÁGINA` ou
  `node tools/parity/inkdiff.mjs PÁGINA --stored` quando o item for de tinta.
- Só edite os arquivos do seu escopo. `tools/gate/*.json` (bases) e
  `tools/parity/*.mjs` são do agente "ferramentas"; os outros **não** editam;
  diga no relatório quais entradas da base sumiram ou mudaram.
- Toda mudança visível: uma linha em "Não lançado" do `CHANGELOG.md` (só no
  fim, num commit separado, para facilitar a junção).
- Outra sessão (Xadrez Digital) roda neste PC: CPU ocupada é esperada; não
  feche processos que não abriu, não toque em outro repositório. Janelas de
  teste só pelos scripts (fora da tela). Não controle o desktop.
- Travado >30 min num problema de ambiente: registre e siga com o resto.
- Decisão: a opção mais segura e reversível; anote no relatório.
- Ao terminar: tudo commitado na sua branch; apague só a pasta do seu
  `CARGO_TARGET_DIR` (`D:\cargo-temp\wt-s-<nome>-target`), não o worktree.

Relatório final (curto, pt-BR): commits; o que corrigiu por item; entradas da
base (`tools/gate/numbers-baseline.json`, pelo índice ou page/rule/slot) que
sumiram, as que mudaram e as que devem virar `kind: "gpui"` (com a prova) ou
`"não portado"`; o que ficou pendente e por quê; decisões tomadas sozinho.
