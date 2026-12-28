# Como contribuir

O coss-gpui busca ficar igual ao [coss ui](https://coss.com/ui). Antes de mudar
um componente, leia o fonte original (`tools/dev.ps1 coss NOME`) e as regras em
`AGENTS.md`.

1. Abra uma issue antes de uma mudança grande.
2. Faça um branch e mantenha cada pull request em um assunto.
3. Durante o trabalho, rode `tools/dev.ps1 quick`; antes de enviar,
   `tools/dev.ps1 full`. As ferramentas usam PowerShell 7 e Windows.
4. Registre no `CHANGELOG.md`, em "Não lançado", o que muda para quem usa.
5. Nunca envie chaves, senhas, conversas reais ou caminhos do seu computador.
   Nos exemplos, use nomes fictícios e endereços `example.com`.

Ao contribuir, você concorda em licenciar a sua contribuição sob a licença MIT.

## Componentes

A situação de cada um está em `docs/components.md`.

## Conferir a documentação sem interação

Use `COSS_DOCS_PAGE=Button`,
`COSS_DOCS_ANCHOR="Icon Small Size"`, `COSS_DOCS_THEME=light|dark` e
`COSS_DOCS_OPEN=<id>` (abre já de início um Menu, Popover ou Tooltip da página;
os ids estão nos arquivos de `docs/src/pages`).

Para testar interações sem mouse nem teclado: `COSS_DOCS_SCRIPT` executa um
roteiro de entrada simulada dentro da janela (`move`, `click`, `drag`, `wheel`,
`key`, `wait`, `shot`, `focus`; ver `docs/src/script.rs`), e
`COSS_DOCS_OFFSCREEN=1` abre a janela fora da área dos monitores, sem foco e
sem botão na barra de tarefas. `tools/parity/run-script.ps1` junta os dois e
captura a janela a cada `shot`:

```powershell
tools/parity/run-script.ps1 -Page Menu -Script 'click 687 472; wait 300; shot menu-open'
```

## Paridade com o coss ui

O processo de conferência está na skill `.claude/skills/coss-parity`: medir o
site no Chrome (`tools/parity/chrome-probe.js` e, para componentes compostos,
`chrome-probe-tree.js`), capturar o app (`tools/parity/shot.ps1`, `sheet.ps1`)
e comparar os pixels (`measure.ps1`, `profile.ps1` para bordas exatas e
`inkbox.ps1` para onde o texto ou ícone começa) e testar o comportamento com
entrada simulada (`run-script.ps1`). Diferenças entre navegador e GPUI ficam na página
"Browser vs GPUI" da documentação.
