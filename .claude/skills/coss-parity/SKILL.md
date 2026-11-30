---
name: coss-parity
description: Portar um componente do coss ui (coss.com/ui) para o coss-gpui convertendo o código-fonte (.tsx, particles dos exemplos, comportamento do Base UI) classe por classe, montar os exemplos da documentação só com componentes já portados e provar que ficou pixel perfect contra o site, medindo no Chrome e nas capturas do app de documentação. Use ao criar ou alterar qualquer componente, exemplo, token de tema, fonte ou página da documentação do coss-gpui, e sempre que alguém notar diferença visual ou de comportamento entre o coss-gpui e o coss ui.
---

# Paridade com o coss ui

O coss-gpui é uma conversão, não uma reinterpretação: medidas, cores e
comportamento vêm do código-fonte do coss ui. "Parece igual" não basta; cada
valor é conferido com o que o Chrome calcula e com os pixels que o GPUI pinta.
Caminhos relativos à raiz do repositório coss-gpui.

## 0. Regras do porte (não negociáveis)

Decisão do usuário (28/11/2026), depois de uma rodada de bugs que vieram de
recriar componentes olhando o site em vez de converter o código:

1. **Converta o `.tsx`, não o que aparece na tela.** Antes de escrever, abra o
   componente e o particle do exemplo (passo 1) e converta **classe por
   classe**, inclusive as que só valem num estado: `hover:`, `active:`,
   `data-pressed:`, `data-checked:`, `has-*`, `in-*`, `focus-visible:`,
   `dark:`, `before:`/`after:`, `not-*`, `sm:`. Nenhuma classe some sem virar
   código ou item de "Not ported".
2. **Transições e animações fazem parte do porte.** Converta propriedade,
   duração, atraso e curva: `transition-*` do Tailwind = 150 ms com
   `cubic-bezier(.4,0,.2,1)` (`style::ease`); `[transition:translate_.15s,…]`
   sem curva = `ease` do CSS (`style::css_ease`). Use `style::Transition`
   (volta do valor atual se o alvo muda no meio, pede quadros só enquanto anda).
   Sem `transition` no original, nada anima (o `MenuPopup` não tem fade).
3. **Exemplos da documentação são portes dos particles**
   (`registry/default/particles/p-<nome>-N.tsx`): mesmos componentes, props,
   textos, ícones, larguras (`max-w-*`, `w-64`) e comportamento (o
   `p-skeleton-1` troca o skeleton pelo cartão depois de 3 s).
4. **Monte com os componentes já portados.** Onde o original usa `<Button>`,
   `<Separator>`, `<Badge>`, `<Switch>`, `ScrollArea`, use os do coss-gpui;
   nunca uma `div` desenhada à mão, rolagem própria ou indicador próprio. Se o
   componente portado não aceita o que o exemplo precisa (o `<Badge>` dentro
   do `<Button>`), **amplie o componente**, não contorne no exemplo. Peças
   repetidas entre componentes ficam num lugar só (o trilho do Switch em
   `switch::switch_parts`, usado também pelo `MenuCheckboxItem variant="switch"`).
5. **Ícones e SVGs vêm do fonte.** O coss tem traços próprios (o "✓" de
   Menu/Checkbox/Select é `M5.252 12.7 10.2 18.63 18.748 5.37`, não o `check`
   da Lucide); ícones Lucide novos vêm do `lucide-static` da mesma versão.
6. **`className` segue o `tailwind-merge`.** Uma classe passada pelo exemplo
   substitui a do componente *e* as que conflitam com ela: `text-base` no
   `PopoverTitle` troca o `text-lg` e também derruba o `leading-none` (linha
   de 24 px).
7. **Comportamento padrão do Base UI conta**, mesmo sem classe: Menu é modal
   (clique fora só fecha; nada por baixo reage nem rola), `sideOffset` 4,
   `collisionPadding` 5, `data-pressed` no gatilho aberto, abrir pelo teclado
   destaca o primeiro item (↑: o último), foco acompanha o hover entre níveis,
   Esc fecha só o submenu mais fundo, atrasos de hover. Confira na
   documentação do Base UI quando o `.tsx` não disser.
8. **O navegador também é fonte.** O que o CSS não declara mas o Chrome faz
   precisa existir: a alça de redimensionar do `<textarea>` (`resize: vertical`
   do preflight), a barra de rolagem nativa de `overflow-y-auto` (aqui:
   `ScrollArea` com `.vertical(true)`/`.scrollbar_gutter(true)`, ao lado do
   conteúdo), `<label>` que foca o campo, texto que quebra na largura.
9. **"Not ported" sempre em dia.** Toda página tem a seção; tudo o que não foi
   convertido está lá, e o que passou a ser convertido sai de lá na mesma
   mudança.
10. **Prove com o mesmo gesto nos dois lados.** Cada exemplo interativo: o
    mesmo roteiro em `run-script.ps1` e no Chrome (passo 4), e comparação de
    pixels com zoom (`computer` `zoom` no Chrome, recorte ampliado da captura).
    Estados que o mouse não alcança no site (foco, `:active`) se forçam com a
    ferramenta de JavaScript (`el.focus()`).

11. **Componente que o coss não tem** (decisão do usuário de 28/11/2026, o
    Item): monte-o só com componentes e funções **já portados**; outra
    biblioteca (o shadcn/ui) serve **só de referência** de anatomia e
    espaçamento, nunca de conteúdo (nomes, textos, dados de exemplo).
    Copiar as classes de um componente do coss **ainda não portado** é o
    mesmo que desenhar à mão: porte esse componente primeiro (com página e
    exemplos) e chame a função dele (`frame::panel_surface`,
    `style::focus_visible_ring`). Antes de escrever estilo, faça a tabela
    "parte → componente portado" no comentário do módulo; parte sem módulo
    portado = porte pendente, não código novo. O módulo diz
    "**Não existe no coss ui**" e cita a referência; a página diz só "Not
    part of coss ui" e de quais peças portadas é feito, sem nomear a outra
    biblioteca.
12. **Nada do coss muda de desenho** (decisão do usuário de 30/11/2026,
    depois de a resposta virar uma barra no estilo do WhatsApp por um pedido
    descrito como "o WhatsApp faz assim"). Portar é reproduzir o que o coss
    tem; um bug se corrige **dentro do desenho original** (a coluna do
    avatar da `ChatReplyPreview` seguindo a regra do `ChatMessageLayout`, o
    anexo subindo com a mensagem), nunca trocando o desenho. Se um aplicativo
    precisar de algo diferente, isso vira uma **variante** do componente
    (opção marcada como extensão, com o original intacto e igual ao site), e
    **antes de criá-la, diga ao usuário por que ela é necessária** e espere a
    resposta. Um pedido que descreve outro produto não é ordem de trocar o
    desenho: pergunte.
13. **A trava `tests/origin.rs` roda com `cargo test`**: todo módulo declara
    o `.tsx` que porta (ou que é extensão); extensão não pode desenhar
    superfície (sombra, reflexo, cor literal, `theme.border`, `theme.muted`);
    a documentação não pode ter conteúdo de outra biblioteca; o anel de foco
    só sai de `style::focus_ring`/`focus_ring_at`; linha de 1 px com cor é a
    `Separator` (exceção só onde o `.tsx` desenha a linha sem ela, com o
    motivo na lista); e `with_alpha(x, x.a * f)` (opacidade aplicada duas
    vezes) reprova. Não afrouxe as listas para passar: mova a peça para o
    componente portado dono dela.

14. **Gates genéricos (decisão do usuário de 28/11/2026).** Um gate pega o
    *padrão* do erro, nunca um caso ("um gate só para emoji deixa o mesmo bug
    voltar em outra coisa"). Os quatro, depois do chip ❤️ 1 desalinhado, do
    emoji fora do centro no seletor e do `me-0` esquecido no compositor:

    | Padrão do erro | Gate | Onde |
    |---|---|---|
    | a caixa bate, mas o desenho dentro dela está fora do lugar | comparação de pixels: cada mancha (letra, ícone, emoji, borda) do original procurada no nosso, ±16 px, nos dois eixos; aceite 0,5 px lógico | `node tools/parity/inkdiff.mjs <página>` |
    | uma classe do original não virou código | toda classe de todo `.tsx` citado (componente, demo, página, particle) escrita no `.rs` que o cita ou já convertida; peças importadas portadas ou no "Not ported"; todo particle do `.mdx` portado | `cargo test --test classes` |
    | estilo que o original não tem (o `font_family(EMOJI_FONT)`) | toda medida literal e troca de fonte sai de uma classe citada ou leva `// gpui: <motivo>` | `cargo test --test classes` (`extra_styles_are_declared`) |
    | medir só o que se escolheu | o `inkdiff` lista sozinho todos os alvos de interação do trecho (interativos e com `hover:`/`group/`) e compara repouso, hover, foco do teclado e botão apertado de cada um, clique dos que abrem algo ou recebem foco e o hover do que o clique revelou; captura 96 px em volta do trecho (popups que abrem para fora) | `tools/parity/regions.mjs` |

    - As classes vêm de `tools/parity/coss-manifest.txt` (só nomes de classe e
      caminhos), gerado por `tools/parity/fetch-coss.ps1` num commit fixo.
      Atualizar o coss = rodar o script e tratar o que a trava acusar.
    - Classe com conversão mecânica (espaçamento, tamanho, texto, peso, raio,
      opacidade, cor) precisa estar **no código**: o método convertido
      (`.gap(px(4.))`) ou a classe anotada na própria linha do valor
      (`12. // pt-3`, ou o comentário logo acima, onde o rustfmt o põe). Nome
      de classe num comentário solto não conta.
    - Classe com variante (`hover:`, `in-[...]:`) ou valor arbitrário vai escrita
      igual no registro de conversão do módulo. **O registro diz a verdade**: o
      que falta é "**a fazer**" ou "Not ported"/"sem efeito" (escrito no
      trecho que diz isso), nunca uma descrição do que não existe.
    - As listas `PENDING_*` de `tests/classes.rs` guardam a dívida dos
      componentes portados antes da trava, **com a quantidade por arquivo**: a
      trava falha se ela crescer (regressão nova) ou cair (atualize o número).
      Não acrescente entradas para fazer passar.
    - Cada página com exemplos tem os trechos em `regions.mjs` (seletor do
      site e o id de `script::measured` do nosso lado). O site é medido num
      Edge sem janela (`cdp.mjs`), a 1440 × 900, com movimento reduzido; a
      documentação também (`COSS_DOCS_REDUCE_MOTION`). O relatório agrupa
      blocos deslocados juntos e mostra o que está fora do lugar em relação às
      vizinhas; nos estados, só o que é novo em relação ao repouso.
    - Um achado do gate se corrige na peça portada que o causa, nunca
      afrouxando a tolerância.
    - **Superfícies (29/11/2026):** além da tinta, o gate compara a cor média
      de blocos lisos (sem tinta nos dois lados); um skeleton que some contra o
      fundo, uma sombra ou um fundo errado viram "superfície diferente".
    - **Detalhe fraco (29/11/2026):** a tinta só vê saltos de 16 níveis e a
      superfície, médias de blocos de 8×8; uma linha de 1 px ou um canto com
      outro raio, de contraste baixo, passava pelos dois. O gate também
      agrupa pixels lisos que diferem em 4 níveis ou mais (24 px físicos no
      mínimo) e acusa "detalhe fraco".
    - **Animações em loop (29/11/2026):** com movimento reduzido, um quadro
      no meio do ciclo nunca era comparado (o brilho do Skeleton trocava os
      cantos do bloco e o gate não via). Todo trecho com animação CSS infinita
      ganha 8 quadros (`frame-N`) com o movimento ligado: no Edge, a animação
      pausada no instante (`currentTime`); na documentação, `clock MS` congela
      o relógio das animações em loop. Toda animação em loop do coss-gpui lê
      o tempo de `coss_gpui::clock::now()`, nunca de `Instant::now()` nem do
      `with_animation` do GPUI, senão o quadro não bate. Animação feita em
      JavaScript no site (que o Edge não pausa) vira "animação sem controle".
    - **Segundo clique (29/11/2026):** todo alvo que abre algo ganha
      `press-N-again` (dois cliques). O seletor de reação fechava e abria de
      novo no segundo clique, e um clique só por alvo nunca via isso.
    - **Como roda (29/11/2026):** `node tools/parity/inkdiff.mjs chat --jobs 12`
      (`--region`, `--state REGEX`, `--rest-only`). Cada trabalhador é um Edge
      sem janela e uma janela da documentação **camuflada** (`GPUI_WINDOWS_CLOAKED`,
      nunca aparece na tela) que grava as próprias capturas
      (`render_to_image`) e volta ao estado de abertura com `reset` a cada
      estado (`docs-server.mjs`); a comparação roda num `worker_thread` por
      núcleo. O chat inteiro leva ~3 min. Toda volta do `reset` é conferida
      contra o repouso, pixel a pixel (achado "**reset**"). No Edge, o resto da
      página fora do cartão do exemplo fica `visibility: hidden` (vizinhos que
      esticam não viram achado). Foco do teclado: uma tecla e `focus()` no
      Edge; `key shift; focus X Y` (sem clicar) na documentação. Todo estado
      espera 900 ms (o maior atraso de popup, 600 ms). Nada de console visível:
      processos filhos com `windowsHide` e o `powershell.exe` do sistema.

Para revisar vários componentes de uma vez, mande agentes só de leitura
comparar `.tsx` + particles com o `.rs` e a página (achados com arquivo:linha
e a classe original), e confira cada achado antes de corrigir.

## 0.1 Armadilhas do GPUI já vistas (auditorias de 28/11/2026)

Bugs que passaram por portes revisados; confira cada um antes de entregar.

- **Texto centralizado desloca ~0,5 px.** O GPUI arredonda para cima, ao
  pixel físico, a largura medida de um texto e encaixa a caixa centralizada
  no pixel: um "2" num badge caía 0,74 px físico à esquerda do Chrome.
  Texto sozinho dentro de uma caixa (badge, tecla, iniciais) se centraliza
  por `text_center()` numa caixa que ocupa a área, não como caixa
  centralizada (`Badge`, `Kbd`, fallback do `Avatar`). Meça a tinta: folga
  esquerda e direita e o centro de massa contra o mesmo cálculo num canvas
  do Chrome (fonte, peso e escala iguais).
- **`.hover()` e `.group_hover()` exigem `.id()`.** Sem id o GPUI não guarda o
  estado de hover nem redesenha quando ele muda. A trava `hover_needs_id`
  pega o caso comum.
- **Foco por rótulo: no clique completo, não no `mouse_down`.** O campo tira o
  próprio foco no aperto fora dele; focar no aperto é desfeito
  (`Label::html_for` usa `on_click`).
- **Botão dentro de uma linha de texto: altura igual à da linha.** Um botão
  de 24 px numa linha de 20 px encosta na linha de baixo. O coss usa o
  `SidebarMenuAction` (20 px, `w-5`) para ações de linha de menu. Ícones de
  tamanhos diferentes empilhados se alinham pelo centro com margem negativa,
  como o coss faz (`-me-2` nos botões do Input Group; `-me-0.5` na seta do
  Item).
- **Linhas selecionáveis vizinhas: `gap-1`.** Destaque de hover e de
  selecionado não podem se encostar (o `SidebarMenu` do coss tem `gap-1`).
- **Ação revelada no hover:** use as peças, não código no componente da
  linha. A linha cria um `HoverGroup` (o `group/menu-item` do Tailwind) e o
  botão é um `SidebarMenuAction` com `show_on_hover(group)` (o `showOnHover`
  do coss: hover, foco do teclado dentro e menu aberto) e, se for para abrir
  espaço, `slide_in()` (extensão). A linha fica destacada com o menu aberto
  (`group.open()`), o clique na ação não aciona a linha, e o deslize respeita
  `cx.reduce_motion()`.
- **Comportamento novo vira peça no lugar certo.** Se o coss tem a
  propriedade (como o `showOnHover`), ela vai no componente portado dele; o
  que é invenção nossa vira opção marcada como extensão desse mesmo
  componente ou uma peça de infraestrutura compartilhada (`hover_group.rs`),
  nunca código preso dentro de quem usa.
- **Ids de lista vêm da chave do dado, não da posição.** Estado guardado por
  id (`use_keyed_state`, menu aberto, foco) pula para outra linha quando a
  ordem muda.
- **Callbacks: vários ouvintes e nunca durante o desenho.** Um componente
  que registra o próprio `on_open_change` não pode apagar o de quem o usa;
  aviso que nasce no `render` vai por `window.defer`.
- **Fundo translúcido sobre superfície opaca:** o hover de um painel opaco é
  `theme::over(destaque, fundo)`, não o destaque translúcido no lugar.
- **`has-focus-visible:` vale para o foco dentro daquele elemento**, não do
  grupo em volta: a barra de ações da mensagem só aparece com o foco do
  teclado nela, não num chip de reação da mesma mensagem
  (`popup::focus_visible_within` no próprio elemento).
- **Gatilho de Popover aberto por clique tem `data-pressed`** (Base UI,
  `isPressOpenedByTrigger`); aberto por hover, só `data-popup-open`. O
  `Popover` e o `Menu` põem o botão do gatilho pressionado (`PressedScope`).
- **`with_alpha(x, x.a * f)` aplica a opacidade duas vezes** (trava
  `no_double_alpha`).
- **Listas longas são virtuais** (29/11/2026): o navegador aguenta mil filhos
  num `overflow-y-auto`, o GPUI monta e mede todos a cada quadro. Linhas da
  mesma altura: `ScrollArea::virtualized`; de alturas diferentes:
  `ScrollArea::variable_list` (o `list` do GPUI). Nunca chame o `ListState`
  dentro do `render` de uma linha (a lista está emprestada: pânico) e role
  por `scroll_area::scroll_list_by`, não pelo `scroll_by` do GPUI (parte da
  âncora lógica e erra no fim). Toda linha precisa da altura final antes de a
  mídia carregar (`chat_media::media_size`). Prove com
  `tools/parity/chat-bench.ps1`: tempo por quadro, a mensagem do alto não
  pode andar fora do passo quando uma página entra (0 px) e memória com o
  teto do `MediaImageCache`.
- **Anexos do chat vão no `ChatMessage::attachment`** (29/11/2026): o balão
  fica `p-1`, a mídia encosta com 4 px de respiro e cantos concêntricos
  (`AttachmentInset`, lido pelas peças de `chat_media`), e o texto antes
  (citação) e depois (legenda) mantém o recuo do balão de texto. Nunca ponha
  mídia como filho comum do balão (`px-3.5 py-2.5` vira moldura grossa).
  Comportamento novo em componente portado vira opção marcada como extensão
  nele (`Slider::waveform`), não um controle refeito.
- **Acessibilidade de linhas:** nome completo na linha (nome, prévia,
  horário, estado), rótulo do botão de ação dizendo de qual linha é,
  `aria_selected` na linha atual e nome do grupo (`aria-label` dos particles).

## 1. Ler a fonte original (nunca de memória)

Repositório `cosscom/ui`, via `gh api repos/cosscom/ui/contents/<caminho>` ou
um clone raso numa pasta temporária (`git clone --depth 1`; apague ao
terminar), que permite buscar em tudo (`grep`) de uma vez:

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

## 2. Medir o original no Chrome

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

## 3. Implementar

- Medidas em `const fn metrics()` por tamanho, cores em `Theme` (`src/theme.rs`),
  um campo por variável CSS, com o nome da variável no comentário.
- Componente em `src/<nome>.rs`, com o caminho do `.tsx` original no topo.
- Página em `docs/src/pages/<nome>.rs`, na mesma ordem do `.mdx`: título e
  descrição do `.mdx`, preview, Installation, Usage, API Reference, **todos**
  os exemplos (portes dos particles, regras 3 e 4) com o código Rust na aba
  Code igual ao que o exemplo desenha, e "Not ported". Registre em
  `docs/src/page.rs` (`PageId`, `NAV`).
- Atualize a tabela de componentes do `README.md`.

## 4. Conferir no app (sem tocar no desktop do usuário)

Compile `cargo build -p coss-gpui-docs`. Os scripts abrem **instâncias próprias**
da documentação, capturam só a janela delas (`PrintWindow`) e as fecham. Nunca
capture a tela inteira, mova o mouse ou feche janelas que não foram abertas
pelos scripts. Saída em `target/parity/`. As janelas abrem **fora da tela, sem
foco e sem botão na barra de tarefas** (`COSS_DOCS_OFFSCREEN=1`, definido pelos
scripts): a pessoa continua usando o computador enquanto os testes rodam. Não
minimize (o Windows para de desenhar) nem abra a documentação sem esses
scripts durante testes.

Comportamento (hover, clique fora, rolagem, teclado, submenus) se testa com
entrada simulada, nunca com o mouse real: `run-script.ps1` roda um roteiro de
`COSS_DOCS_SCRIPT` (`docs/src/script.rs`) e captura a área cliente a cada
`shot` (pixel da imagem / 2 = pixel lógico a 200%). O passo `focus` imprime se
algum elemento tem o foco. O cursor de texto não aparece nas capturas: a janela
de teste nunca fica ativa.

```powershell
tools/parity/run-script.ps1 -Page Menu -Script 'click 687 472; wait 300; move 640 427; wait 300; shot submenu'
tools/parity/run-script.ps1 -Page 'Scroll Area' -Anchor Examples -Script 'wheel 690 470 -120; shot wheel'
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
tools/parity/shot.ps1 -Name default-dark -Page Button -Anchor 'Default' -Theme dark
tools/parity/sheet.ps1 -Page Button -Anchors 'Default','Outline','Ghost' -Theme light
tools/parity/measure.ps1 span   -Path target/parity/default-dark.png -Y 830 -X 900 -W 1000
tools/parity/measure.ps1 colors -Path target/parity/default-dark.png -X 1330 -Y 815 -W 12 -H 30
tools/parity/measure.ps1 chroma -Path target/parity/default-dark.png -X 1300 -Y 800 -W 200 -H 60
tools/parity/measure.ps1 crop   -Path target/parity/default-dark.png -X 1223 -Y 770 -W 320 -H 140 -Zoom 2 -Out target/parity/zoom.png
```

O app aceita `COSS_DOCS_PAGE`, `COSS_DOCS_ANCHOR` (título do "On This Page";
o último, se repetido), `COSS_DOCS_THEME` e `COSS_DOCS_OPEN` (id de um Menu,
Popover ou Tooltip que abre já de início, para conferir camadas flutuantes sem
mouse); `shot.ps1` usa essas variáveis (`-Open <id>`).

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

## 5. Diferenças entre navegador e GPUI

Quando o CSS usa algo que o GPUI desenha diferente, compense no componente e
**registre na página "Browser vs GPUI"** (`docs/src/pages/rendering.rs`) e no
comentário do código. Já resolvidas:

- **Anéis (`ring-*`, `0 0 0 Npx`)**: o fork desenha uma sombra sem desfoque
  nem deslocamento como borda oca, com o raio crescido pelo `spread` como no
  CSS; use `BoxShadow` normal. Antes da correção o GPUI mantinha o raio do
  elemento (anel apertado) e pintava por dentro de fundos translúcidos.
- **Outras sombras externas sob fundo translúcido** (com desfoque ou
  deslocamento): o GPUI ainda pinta a forma inteira por baixo do elemento. O
  reflexo de 1 px é a borda de um filho absoluto (`style::edge_highlight`).
- **Desfoque de sombra**: o GPUI usava o raio de desfoque como desvio padrão
  (o dobro do CSS); o fork usa metade, como o navegador. Use os valores do
  CSS direto no `blur_radius`.
- **Popups que não cabem**: o posicionador do `gpui-base` só empurra para
  dentro da janela; `popup::Flip` vira o lado e limita a altura como o Base UI
  (`collisionPadding` 5 px, `--available-height`).
- **Opacidade de grupo** (`opacity`, `disabled:opacity-64`): o GPUI aplica a
  cada camada; calcule as cores finais com `theme::group_opacity` e pinte
  opaco (`Button::surface` quando a superfície não é `--background`).
- **Suavização do texto**: o Chrome usa tons de cinza; `coss_gpui::init` liga
  `TextRenderingMode::Grayscale`.
- **Pseudo-elementos `before:`/`after:`**: sem equivalente; aproxime com sombra
  interna de 1 px e documente a diferença.
- **Anel de foco `ring-N ring-offset-M`**: duas sombras externas com `spread`
  (a de `--background` por último, por cima). Nos campos, `transition-shadow`
  faz o anel crescer de 0 a 3 px em 150 ms (`field::focus_progress`).
- **`z-index`**: o GPUI pinta na ordem da árvore. Para "por cima dos vizinhos"
  (`*:has-focus-visible:z-1`, separador `z-2`) use `deferred` com prioridade
  (`field::GROUP_RING_PRIORITY`), abaixo de `base::POPUP_PRIORITY`.
- **Layout de bloco**: num `div` sem `flex`, o filho ocupa a largura toda; um
  `<button>` (`inline-flex`) no navegador fica do tamanho dele. Ponha o botão
  numa linha `flex`.
- **Texto que deve quebrar** num contêiner flex ou rolável: o tamanho mínimo
  de um texto no GPUI é a linha inteira; dê largura definida ao conteúdo
  (`min_w_0`, `ScrollArea::vertical(true)`), senão ele é cortado.
- **Raio maior que a metade do lado** (`rounded-full` = 9999 px) em
  `paint_quad`: não desenha nada. Limite à metade do lado menor, como o CSS.
- **Imagem sem id** (`img(...)` sem `.id`) não guarda o estado de
  carregamento e nunca mostra o `with_loading`; use id estável (a mesma
  `Arc<Image>` a cada quadro) e `.loading_delay(Duration::ZERO)` quando o
  original mostra o substituto de imediato.
- **`transform: scale`** não existe no GPUI: entradas/saídas com `scale-98`
  ficam só na opacidade; o `scale-x-110` do Switch é feito na largura e na
  posição do polegar.
- **Fonte variável**: o GPUI original não aplica eixos e o DirectWrite escolhe
  sozinho uma instância nomeada. O coss-gpui usa um GPUI modificado com
  `FontVariations` (README, "GPUI modificado"); aplique
  `coss_gpui::font_variations()` na raiz. O Chrome usa `opsz` = tamanho em px
  (não pontos), demais eixos no padrão e `wght` do peso; `kern` sempre ligado.
- **Largura do texto**: compare com `COSS_DOCS_MEASURE=1` (imprime GPUI ×
  Chrome por rótulo) e com `measure.ps1 span` no botão renderizado. Diferença
  residual de até ~0,3 px por palavra vem do motor de texto (DirectWrite ×
  HarfBuzz em alguns pares de kerning); após o arredondamento para pixel
  físico, a largura do botão deve ser igual à do Chrome.

## 6. GPUI modificado

Correções no próprio GPUI (não no coss-gpui) vão para o fork
`adeuan-anjos/gpui-anjos`, seguindo a skill `gpui-anjos`. Não abrimos PR para o
Zed. Ao atualizar o GPUI Kit, siga a mesma skill e repita as medições do
passo 4.

## 7. Antes de entregar

`cargo fmt --all`, `cargo clippy --workspace -- -D warnings`, folhas
(`sheet.ps1`) claro e escuro olhadas uma a uma, a página "Browser vs GPUI"
atualizada e o README em dia. **Extensões** (o que não existe no coss.com:
anexos do chat, ChatHistory): `tools/parity/extension-gate.ps1` sem falha,
inclusive a cobertura e a suíte de referência da conversa.

### Portão das extensões (decisão do usuário de 29/11/2026)

O `inkdiff` só compara o que tem original no site; uma extensão passava sem
nenhuma medida (áudio com slider no lugar da forma de onda, documento que
abria em vez de baixar, áudio e documento desalinhados). Antes de escrever
uma extensão:

1. **Regras escritas primeiro**, com números: respiro, raios, tamanhos,
   colunas, estados e o que cada clique faz (a referência de mercado vira
   regra, não impressão). Elas vão para a página da extensão ("Layout
   rules") e para `docs/src/contracts.rs`.
2. **Cada parte marcada** com `coss_gpui::probe::here` (caixa, raios, valor
   do estado); partes que se repetem entre componentes saem de uma função
   só (`chat_media::file_row`), para o alinhamento ser estrutural.
3. **Contratos** (`docs/src/contracts.rs`) conferem as regras em tudo o que
   a página desenha; cada regra nova ganha um teste que **reprova o defeito**
   que ela previne (o verificador também é testado).
4. **Roteiro de comportamento** no portão (`click-part`, `drag-part`,
   `expect`): o gesto que a pessoa faz e o estado que deve resultar.
5. Capturas ampliadas olhadas e as medidas do passo `parts` conferidas antes
   de mostrar. Downloads (fontes, ferramentas) só com
autorização do usuário: informe arquivo, origem e tamanho.

### Portão de comportamento (decisão do usuário de 30/11/2026)

Em 30/11/2026 passaram para o usuário a citação que saltava em vez de rolar
e a conversa do Zapzap sem a barra de ações e sem reações. Causas: a página
de referência (Chat History) foi montada à mão sem as peças que a demonstração
do coss usa, o Zapzap copiou essa página, o comportamento do salto foi
inventado (o coss usa `scrollIntoView` suave e centrado) e o portão só
exercitava os gestos que eu escolhi (áudio e documento) e só conferia o
estado final, nunca o movimento. Regras, genéricas (o padrão do erro, não o
caso):

1. **Comportamento também se porta do fonte.** Cada tratador e efeito do
   `.tsx` citado (`onClick`, `scrollIntoView`, `setTimeout`, foco) vira código
   e entra no comentário do módulo, como as classes. Não inventar a
   interação; na falta de original (extensão), escrever a regra com números
   antes (duração, curva, onde para, o que destaca e quando).
2. **Toda parte com gesto é marcada** com `probe::here_interactive` (ou
   `probe::wrap(.., true)`) junto do tratador. Sem tratador, nada de
   marcação nem de aparência clicável: botão que não faz nada é defeito
   (nada de `on_click(|_, _, _| {})`; na documentação, `probe::note`).
3. **O portão decide o que exercitar**: ele cobra cobertura (todo tipo de
   parte com gesto desenhado numa página tem de ser exercitado por um
   roteiro) e reprova gesto sem efeito (`click-part`/`hover-part` sem mudar
   nada em 600 ms) e rolagem que salta (`glide`/`click-glide`: o último
   trecho do movimento precisa de 3 quadros ou mais).
4. **Uma suíte só para a referência e para quem usa.** O comportamento de
   uma extensão com uso em aplicativo fica numa suíte da biblioteca
   (`script::CONVERSATION_SUITE`), que a página da documentação e o
   aplicativo rodam (`tools/parity/extension-gate.ps1` e, no Zapzap,
   `scripts/frontend-gate.ps1`). Integração nova não copia a página de
   exemplo: passa na suíte.
5. **Controle positivo**: ao criar ou mudar uma regra do portão, reintroduza o
   defeito que ela previne e confira que ela reprova (teste do verificador,
   como `the_glide_check_tells_animation_from_jumps`), depois desfaça.
6. **Auditoria Neon + Astra** (`consultar-modelos`, `--task adversaria`) ao
   terminar uma extensão ou integração, antes de entregar; cada achado
   conferido no código; o que virar regra genérica entra no portão. Sem
   cota de um deles, outro modelo de outra família como segunda revisão
   (`--task pesquisa-codigo -m sol-xhigh`), dito ao usuário.

Em 30/11/2026, de novo: a barra de rolagem quebrada ao arrastar (desde a
v0.3.1, quando a conversa passou a carregar páginas), responder sem botão no
app, PDF sem prévia, citação rápida demais e destaque curto. O portão não via
porque nenhum roteiro arrastava a barra, rolava rápido ou respondia, só
conferia o fim de cada movimento, e o que o app não desenhava não entrava na
cobertura. Regras novas:

7. **Interação de verdade, quadro a quadro.** Arrastar a barra de toda lista
   rolável até o alto, o meio e o fim com o botão apertado (`drag-thumb`:
   o polegar fica a 4 px do ponteiro em todo quadro e chega à ponta), rolar
   rápido (`fling`: sem salto nem recuo) e conferir que soltar não mexe na
   tela. Mudança no que entra ou sai de uma lista (páginas, corte) passa por
   esses roteiros.
8. **Tempo para a pessoa acompanhar.** Animação que leva a algum lugar tem
   duração mínima no trecho animado (`click-glide … MIN`) e destaque tem
   tempo mínimo e máximo à vista (`dwell`). Nada de "rápido demais" passar
   porque chegou ao lugar certo.
9. **Toda peça portada que o app precisa tem roteiro na suíte.** Responder,
   menu, barra, data: a suíte exercita cada uma como obrigatória; o app que
   não a tem reprova. Roteiro pulado só com o motivo anunciado
   (`$pending` do `frontend-gate.ps1`, impresso como PENDENTE).
10. **Dados de exemplo completos.** Cada estado que o componente tem aparece
    nos dados de exemplo (foto por baixar, documento com prévia, mensagem
    enviada com cada estado de entrega) e um contrato cobra o que deve vir
    junto (regra 8: documento com páginas tem prévia).
11. **O binário do portão é o compilado agora.** `cargo clippy` e `cargo
    test` não recompilam o executável da documentação: rode `cargo build -p
    coss-gpui-docs` (e `cargo build` no app) antes de cada portão.

Ainda em 30/11/2026 (terceira rodada): a barra de rolagem encolhia só com o
ponteiro em cima, responder a uma mensagem recebida jogava o balão para o
lado e tirava o anexo, a legenda grudava no alto e o degradê da conversa
virava uma faixa clara acima do compositor. O portão não via porque o
`drag-thumb` passava o ponteiro na barra e esperava antes de medir (a
mudança do hover entrava na conta como ponto de partida), o roteiro de
responder só conferia que a camada existia, nada comparava o conteúdo da
prévia com a mensagem, e só a tinta do original no site era medida. Regras
novas, genéricas:

12. **O ponteiro só não muda caixa nenhuma.** Toda chegada do ponteiro
    (`hover-part`, o hover antes do `click-part`) e o `hover-all` (cada parte
    com gesto e cada trilha de barra de uma área) reprovam qualquer parte que
    já existia e mude de caixa ou suma, quadro a quadro. Medir, carregar ou
    reorganizar "quando o ponteiro chega" é defeito: faça antes, aos poucos.
13. **Abrir e cancelar não desloca nada.** Ações que abrem algo e se
    cancelam (responder, menus de linha) passam por `rigid`/`end-rigid`: as
    mensagens à vista (`message`, `bubble`, mídia, citação) não andam, nem na
    vertical, não mudam de tamanho, não somem, e voltam à caixa do começo.
14. **Cópia tem o conteúdo da origem.** O que mostra a mesma coisa em
    outro lugar (a mensagem levantada da resposta) se confere contra a
    origem, para cada tipo que a origem tem (`reply-check`: a mesma largura,
    altura e coluna, e as mesmas peças dentro), e a volta pousa no lugar no
    último quadro, não só "a camada apareceu". O corpo vem da mesma função
    nos dois lugares (`chat_message::attachment_children`), com ids próprios
    na cópia (as medidas de um não sobrescrevem as do outro).
15. **Centralização medida na tinta.** Botões com ícone e texto (`ink`) e só
    ícone (`ink-center`) têm a tinta a 1 px lógico das bordas opostas, medida
    na captura do próprio quadro (`ScriptConfig::grab`); texto junto de anexo
    centrado no espaço dele (regra 9 dos contratos). Cada regra nova tem
    controle positivo: o defeito reintroduzido reprova. A medida declara a
    forma de verdade da parte (botão redondo com `Corners::all(raio)`): as
    quinas de uma caixa quadrada mostram o que está por trás.

Quarta rodada (30/11/2026): a resposta levantada andava para o lado só na
conversa individual do Zapzap, e o portão não via porque a suíte só rodava no
grupo. Regra nova:

16. **A suíte roda em toda forma do componente que o app desenha.** Grupo e
    conversa individual (com e sem a coluna do avatar), e o que mais mudar o
    layout. O controle positivo de uma regra de layout se faz na forma em
    que o defeito aparece; um controle que passa é sinal de que o portão não
    exercita aquela forma. Temporizadores do app de exemplo que mexem na
    lista (a resposta simulada) ficam desligados nos roteiros, senão o
    roteiro compete com eles.

Fase 1 da otimização do portão (30/11/2026, a pedido do usuário; nenhuma
garantia a menos, cada mudança com controle positivo):

17. **Esperar pela condição, não pelo relógio.** A abertura espera as medidas
    pararem de mudar por 300 ms (no máximo `settle`); `refresh` espera o
    próximo quadro desenhado (`probe::frame`), não 120 ms; `expect` e
    `expect-any` tentam a cada quadro até 500 ms. A observação que é a
    própria garantia (o ponteiro parado por 24 amostras, o `rigid`, a volta
    da resposta) não encolhe.
18. **Como rodar** (`tools/parity/gate-lib.ps1`, usado pelos dois portões):
    o executável é copiado antes (compilar durante a rodada não muda o que é
    testado); até 4 roteiros ao mesmo tempo, os que medem animação
    (`script::TIMED_STEPS`) sozinhos; `-Changed` roda só o que o diff pode
    afetar (`gate-map.json` + o que os arquivos usam, `gate-select.mjs`;
    roteiro novo precisa de entrada no mapa, senão roda tudo); o portão
    completo roda uma vez no fim; `-Release` reaproveita a última rodada
    completa aprovada se o hash do código (sem `.md`) não mudou. Durante o
    trabalho: `-Changed`; antes de entregar: completo; no lançamento:
    `-Release` (faça a troca de versão antes da rodada completa).
19. **Piloto sem janela** (substituído pela regra 20): `hover-still`,
    `reply` e `reply-content` no `TestAppContext` bateram com a janela real
    e pegaram os mesmos bugs; depois disso, toda a lógica foi para lá.

Portão sem janela (30/11/2026, decisão do usuário depois do piloto):

20. **Toda a lógica roda sem janela; a janela real fica com os pixels.**
    Os roteiros (`docs/src/gate.rs`, `frontend/src/gate.rs` no Zapzap)
    rodam no `TestAppContext` do GPUI (`coss_gpui::headless`, recurso
    `headless`): relógio simulado, texto do DirectWrite, vários ao mesmo
    tempo, cada um numa linha de execução nova. A janela real (camuflada)
    só roda os roteiros com passos de pixels (`script::PIXEL_STEPS`: `ink`)
    e a comparação com o site (`inkdiff.mjs chat`, achados contra
    `tools/parity/inkdiff-baseline.json`), no portão completo.
    - **Portão rápido** (`-Changed`): só sem janela, escolhido pelo diff.
    - **Completo** (sem opção): sem janela com tudo, mais a janela e os
      pixels. **Lançamento** (`-Release`): carimbo pelo hash.
    - Animação nova lê a hora por `coss_gpui::clock::instant()`/`since()`,
      nunca `Instant::now()` (senão não anda no relógio simulado).
    - Configuração de página do portão por `coss_gpui::script::var`
      (variáveis por linha de execução), não `std::env::var`.
    - Roteiro novo: na lista de `gate.rs` do app e com entrada no
      `gate-map.json`; o comparador `tools/parity/compare-headless.mjs`
      confere que os dois sistemas batem.
    - Dependências otimizadas (`[profile.dev.package."*"] opt-level = 2`):
      o projeto em debug, o GPUI otimizado.
