# Fontes, medições no Chrome e capturas do app

Conteúdo: onde está cada arquivo do coss; medir o original no Chrome; capturar e medir a documentação; critérios de aceite.

## Ler a fonte original (nunca de memória)

Cópia local do `cosscom/ui` em `target/coss-src`, no commit do
`tools/parity/coss-manifest.txt` (o mesmo das travas de classes):
`tools/dev.ps1 coss -Fetch` busca uma vez; `tools/dev.ps1 coss NOME` lista o
que portar (`.tsx`, imports, dependências do registro, exemplos do `.mdx` na
ordem) e `--source` imprime o código. Nada de clone temporário nem `gh api`
por arquivo. Para buscar em tudo: `rg` em `target/coss-src`.

| O quê | Caminho |
|---|---|
| Componente | `apps/ui/registry/default/ui/<nome>.tsx` |
| Página da documentação (ordem das seções, textos, tabela de API) | `apps/ui/content/docs/components/<nome>.mdx` |
| Exemplos `p-<nome>-N` citados no `.mdx` | `apps/ui/registry/default/particles/p-<nome>-N.tsx` (ou `apps/ui/public/r/p-<nome>-N.json`, campo `files[].content`) |
| Peças do chat (sem página de docs; vitrine em coss.com/ui/chat) | `apps/ui/registry/default/chat/*.tsx`, `apps/ui/app/chat/*` |
| Keyframes (`animate-skeleton`, …) | `packages/ui/src/styles/globals.css` |
| Tema (cores, raios) | `packages/ui/src/styles/globals.css` |
| Layout das páginas de docs | `apps/ui/app/docs/layout.tsx`, `apps/ui/components/docs-*.tsx`, `component-preview-tabs.tsx` |

Converta as classes do Tailwind usando os valores de **desktop** (prefixo
`sm:` aplicado): `--spacing` = 4 px; `--radius` = 10 px (`radius-md` 8,
`radius-lg` 10, `radius-xl` 14); `px-[calc(--spacing(3)-1px)]` = 11 px (o −1 px
desconta a borda). Comportamento (foco, teclado, desabilitado, acessibilidade)
vem das primitivas sem estilo de `gpui-base` (equivalente ao Base UI); o
coss-gpui só põe o visual por cima.

## Medir o original no Chrome

Abra `https://coss.com/ui/docs/components/<nome>` numa aba nova do Chrome do
usuário (Claude in Chrome) e execute `tools/parity/chrome-probe.js` com a
ferramenta de JavaScript. Ele só lê a página e devolve:

- `tokens`: todas as variáveis de cor do tema em sRGB (±1 por canal é o
  arredondamento da conversão de `lab()`/`oklch()`);
- `examples`: caixa, caixa do texto, padding, gap, raio, borda, fundo, cor,
  fonte, opacidade, sombra e ícone de cada exemplo dos previews;
- `fonts`/`files`: famílias e arquivos de fonte carregados (o site usa Cal Sans
  `calsans-cossui`; o preset `@coss/style` para apps usa Inter).

Para componentes compostos (Input Group, Menu, Scroll Area), use
`tools/parity/chrome-probe-tree.js`: descreve cada elemento com `data-slot`,
`input`, `textarea`, `svg` e `kbd` de cada preview, com caixas relativas à raiz
do exemplo (defina `window.__probeOnly = [índices]` para limitar). A
ferramenta de JavaScript trunca respostas longas: guarde o resultado numa
variável da página e leia em fatias de ~900 caracteres.

A largura de cada exemplo vem do registro do coss (`meta.className` em
`apps/ui/registry/__index__.tsx`, por exemplo `**:data-[slot=preview]:max-w-64`);
na documentação ela vira `Preview::width`.

Rode nos temas claro e escuro (o site alterna pelo botão do cabeçalho). Feche a
aba ao terminar. Não clique em nada além do necessário para trocar de tema.

## Conferir no app (sem tocar no desktop do usuário)

Compile `cargo build -p coss-gpui-docs`. Os scripts abrem **instâncias próprias**
da documentação, capturam só a janela delas (`PrintWindow`) e as fecham. Nunca
capture a tela inteira, mova o mouse ou feche janelas que não foram abertas
pelos scripts. Saída em `target/parity/`. As janelas abrem **fora da tela, sem
foco e sem botão na barra de tarefas** (`COSS_DOCS_OFFSCREEN=1`, definido pelos
scripts): a pessoa continua usando o computador enquanto os testes rodam. Não
minimize (o Windows para de desenhar) nem abra a documentação sem esses
scripts durante testes.

Comportamento (hover, clique fora, rolagem, teclado, submenus) se testa com
entrada simulada, nunca com o mouse real: `tools/dev.ps1 run` roda um roteiro de
`COSS_DOCS_SCRIPT` (`docs/src/script.rs`) e captura a área cliente a cada
`shot` (pixel da imagem / 2 = pixel lógico a 200%). O passo `focus` imprime se
algum elemento tem o foco. O cursor de texto não aparece nas capturas: a janela
de teste nunca fica ativa.

```powershell
tools/dev.ps1 run -Page Menu -Script 'click 687 472; wait 300; move 640 427; wait 300; shot submenu'
tools/dev.ps1 run -Page 'Scroll Area' -Anchor Examples -Script 'wheel 690 470 -120; shot wheel'
```

`wheel` manda deltas em pixels (touchpad, sem animação); `notch X Y N` manda
N cliques de roda de mouse (negativo desce), que animam. Com
`COSS_DOCS_TRACE_SCROLL=1` a coluna principal imprime `scroll ms offset` a cada
quadro, a primeira área da página Scroll Area imprime `area ms offset` e o
roteiro imprime `notch ms N`; com `ZED_MEASUREMENTS=1` o GPUI
imprime no stderr o tempo de cada quadro. A janela fora da tela é limitada a
~30 quadros/s pelo Windows; o que importa é o tempo por quadro (cabe em 6,9 ms
para 144 Hz).

Para cada componente interativo, compare o comportamento com o site no Chrome
(o mesmo gesto em coss.com/ui): abrir, hover, clique fora, Esc, roda do mouse
dentro e fora, foco e Tab.

```powershell
tools/dev.ps1 shot -Name default-dark -Page Button -Anchor 'Default' -Theme dark
tools/dev.ps1 sheet -Page Button -Anchors 'Default','Outline','Ghost' -Theme light
tools/dev.ps1 measure span   -Path target/parity/default-dark.png -Y 830 -X 900 -W 1000
tools/dev.ps1 measure colors -Path target/parity/default-dark.png -X 1330 -Y 815 -W 12 -H 30
tools/dev.ps1 measure chroma -Path target/parity/default-dark.png -X 1300 -Y 800 -W 200 -H 60
tools/dev.ps1 measure crop   -Path target/parity/default-dark.png -X 1223 -Y 770 -W 320 -H 140 -Zoom 2 -Out target/parity/zoom.png
```

O app aceita `COSS_DOCS_PAGE`, `COSS_DOCS_ANCHOR` (título do "On This Page";
o último, se repetido), `COSS_DOCS_THEME` e `COSS_DOCS_OPEN` (id de um Menu,
Popover ou Tooltip que abre já de início, para conferir camadas flutuantes sem
mouse); `tools/dev.ps1 shot` usa essas variáveis (`-Open <id>`).

Para medidas exatas, `tools/parity/profile.ps1` lista cada trecho de cor de uma
linha ou coluna (bordas, alturas, sombras) e `tools/parity/inkbox.ps1` dá a
caixa da tinta numa região. Meça onde um texto começa com `inkbox.ps1`, nunca
com uma linha só: no meio de um "S" a tinta começa bem depois da borda da letra.
A posição esperada é a origem do texto mais o recuo esquerdo da letra
(`hmtx` da fonte, por exemplo com fontTools).
Capturas estão em pixels físicos (janela 1440 × 900 a 200%: divida por 2 para
px lógicos). Uma âncora no fim da página não sobe até o topo; capture a página
inteira e recorte.

Critérios de aceite, para cada exemplo e tema:

| Medida | Como | Aceite |
|---|---|---|
| Altura, padding, raio, ícone | `metrics()` contra `examples` do probe | igual |
| Largura total | `measure.ps1 span` contra `box` do probe | igual a ±0,5 px lógico |
| Cores de fundo/borda/texto | `measure.ps1 colors` contra `tokens`/`examples` | ±1 por canal |
| Franjas coloridas no texto | `measure.ps1 chroma` | 0 pixels (o Chrome não usa ClearType) |
| Bordas e cantos | `measure.ps1 crop` ampliado | sem anel claro ou escuro extra |

Prints enviados pelo usuário costumam estar redimensionados (aparecem pixels
mais escuros que qualquer cor possível); use-os para apontar a diferença, não
como medida.

