# Plano da sessão de 01/12/2026 (coss-gpui 0.7.0 + telas do Zapzap + dívida da base)

Pedido do usuário (aprovado): lançar o coss-gpui e trocar a tag no Zapzap;
corrigir o design das telas do Zapzap; zerar a dívida da base numérica (só
"não portado" e "gpui" comprovado); fechar os achados abertos do Astra.

## Ordem e grupos

Cada grupo: portão rápido da página afetada durante o trabalho, `full` uma vez
por grupo antes do commit, revisão do Astra, commit e push.

### G0 — Lançar 0.7.0 e trocar a tag (sequencial, eu)
- `main` em `a2a2d1d` já tem `full` aprovado. Versão 0.7.0 (quebra:
  `script::suite_listing` sai; o Zapzap não usa). CHANGELOG, README e páginas
  com a tag; `tools/dev.ps1 release`; tag e push.
- Zapzap: `tag = "v0.7.0"` nas duas linhas, `cargo update -p coss-gpui`,
  `scripts/frontend.ps1 full` (as regras de design passam a rodar nas telas
  com `painted`). Spinner 24 px: o frontend não usa `Spinner::new()`.

### G1 — Design das telas do Zapzap (um agente, só `frontend/`)
- Exceção aprovada pelo usuário (registrar, não corrigir): vermelho do fechar
  `#C42B1C` com glifo branco e botões de 46 px (padrão Windows 11),
  `frontend/design/lint-baseline.json` com motivo "exceção aprovada".
- Corrigir na escala e no tema do coss: recuos de 13 e 18 px (lista, selo
  45×24, ícones de 16), raio 12 do avatar quadrado e 17 do compositor
  (raio do tema), fundo preto 20/32% da resposta (cor do tema), simetria 6/4
  da tela de resposta. Sai de `rules-baseline.json` o que for corrigido.
- Validação: `scripts/frontend.ps1 quick`, depois `full`.

### G2 — Dívida da base numérica (coss-gpui; agentes em paralelo, cada um
em worktree próprio em `D:\cargo-temp\wt-<nome>`, arquivos disjuntos)
- **A. Reflexo de 1 px** (`style::edge_highlight` e quem chama): portar o
  `before:` como no coss — caixa `inset-0` com raio `r-1` cuja sombra de 1 px
  (sem desfoque) aparece só fora dela. No GPUI a sombra pinta também por
  baixo de caixa transparente, então a faixa visível (caixa deslocada menos a
  caixa) se desenha como uma borda de 1 px só no lado do deslocamento com o
  raio `r-1` (a borda de um lado só afina nos cantos, como a lua da sombra).
  Se a prova mostrar que não dá a mesma faixa, vira `kind: "gpui"` com a
  medida. Dono: `src/style.rs` e as chamadas nos componentes; ~40 entradas.
- **B. Composer**: placeholder (largura da tinta 82 × 100 no exemplo de emoji,
  texto `? 14` só aqui). Dono: `src/composer.rs` e página.
- **C. Drawer**: animação (x fora em 11/31 e 19/31 amostras), borda/raio do
  popup no site (1/0/0/0, 16/16/0/0), sombra só no site, quads só aqui
  (cortina 1440×900), menu responsivo. Dono: `src/drawer.rs` e página.
- **D. Menu**: ⌘/⇧⌘ dos atalhos (fonte e posição da tinta), altura do popup
  (475 × 427), `h` da sombra na animação; **achado Astra**: arrastar do
  gatilho até o item e soltar não seleciona (Base UI seleciona no mouseup).
  Dono: `src/menu.rs`, `src/kbd.rs` se preciso.
- **E. Chat**: centralização em y ~1 px nos balões (`chat-message-bubble`),
  fonte 10×9 das iniciais do avatar, cor do arrow-up e dos gatilhos de
  tooltip, `chat-states` (barra de estados com drawer-trigger que falta).
  Dono: `src/chat*.rs` e página do Chat.
- **F. Popover** (achado Astra): `default_open(true)` não leva o foco ao
  primeiro focável (`initialFocus` só no abrir por gesto); deslocamento x
  das animações de entrada; anel do textarea no foco. Dono: `src/popover.rs`.
- **G. Ferramentas (um só dono; comparador, pista de pixels, `painted.rs`,
  bases json)**: (1) linha do tempo: animação totalmente ausente no GPUI
  (nenhuma amostra muda) tem de reprovar, não passar; (2) pista de pixels com
  estados abertos (menus/popovers via `COSS_DOCS_OPEN`) e halos de sombra
  fora da caixa do exemplo sem máscara; (3) caminhos do Empty: capturar
  `Primitive::bounds()` e a cor do `PathPaint` em `painted.rs` e compará-los;
  (4) classificar cada "a investigar" restante (group, collapsible,
  input-group, slider, switch, tabs, toolbar, card) e a pista de pixels de
  Scroll Area e Skeleton: corrigir no porte quando for erro, `kind: "gpui"`
  com prova quando for limitação, "não portado" quando faltar componente.
  Só este dono edita `tools/gate/*.json` e `tools/parity/*.mjs`; os agentes
  A–F dizem quais entradas sumiram.
- Integração: eu junto as branches dos worktrees na `main` (merge sem
  reescrever histórico), `tools/dev.ps1 full`, Astra, commit, push.

### G3 — Fechamento
- Lançar 0.7.1 (ou 0.8.0 se houver quebra) com as correções, trocar a tag
  no Zapzap, `scripts/frontend.ps1 full`, auditoria adversária de ponta a
  ponta do Astra, correções, `scripts/frontend.ps1 deliver` (EXE),
  passagem de sessão.

## Regras que valem para todos
- Nada do desenho do coss muda; diferença que precise ficar é registrada.
- Sem ação destrutiva no Git; não tocar no repositório nem em processos do
  Xadrez Digital (outra sessão roda ao mesmo tempo; CPU ocupada é esperada).
- Travado >30 min num problema de ambiente: registrar e seguir.
- Decisão sozinho: a opção mais segura e reversível, anotada aqui.

## Revisão do Astra (01/12, astra-high) — ajustes aceitos
- G2-A: o fork já recorta sombras externas e o `edge_highlight` já é a borda
  de um lado (afina diferente nos cantos); o comparador converte a sombra do
  site nessa borda, então o verde não prova nada. Novo A: portar o `::before`
  literal (caixa `inset-0`, raio `r-1`, sombra externa 0 ±1px sem desfoque,
  recortada pelo fork) e o comparador passa a comparar a sombra como sombra.
- Donos refeitos (arquivos disjuntos): **A** reflexo (`style.rs`, todos os
  chamadores, Group e Slider inteiros, incluindo o clique no padding do
  rótulo do Group que não foca); **P** popups (Menu, Popover, Drawer, Kbd);
  **C** Chat e Composer (inclui animações de `chat-hero`/`tile-Reactions` e
  a mancha do Composer na pista de pixels); **T** ferramentas (comparador,
  pista de pixels, `painted.rs`, bases json; inclui `backdrop-filter` sem
  zona, `plainBorders` com recorte parcial, `rebase` × itens `fixed`, linha
  vertical de 2 px; corrige os portes não listados: collapsible,
  input-group, switch, tabs, toolbar, card, scroll-area, skeleton).
  A, P e C não editam `tools/`; dizem a T (por mim) as entradas que sumiram.
- Depois de juntar, todo item da base sem `kind` reprova a revisão final
  (conferido por contagem), não só o `full`.
- G1 regrava `frontend/design/approved/TELA.json` (`--approve TELA`) só das
  telas mudadas de propósito, conferindo a diferença antes.
- G3: auditoria adversária e correções **antes** da segunda tag (Zapzap
  validado com `[patch]` local); depois a tag, a troca e o EXE.

## Decisões tomadas sozinho
- Plano commitado depois do commit da versão (o `release` exige árvore limpa).
- Quatro worktrees no coss-gpui (não seis): 84 GB livres no D e cada
  `target` novo do GPUI ocupa ~10–15 GB.
- Segunda rodada: base2 (comparador na altura do site, extração nova,
  `probe::layout_box`) e comp2 juntados; `full` aprovado (648 s); push de
  `7d0367d`. Worktrees juntados removidos sem `--force` (branches mantidas).
- A linha de `src/chat/chat_bubble.rs` que tiraria o recuo 18 da régua do
  Zapzap (`.children(crate::probe::layout_box([0.; 4]))` em
  `ChatBubbleReactions`) teve a edição negada ao agente base2; fica para o
  usuário decidir (não refeita por outro agente).

## Revisão do Astra da segunda rodada (astra-high; Neon falhou no modo leitura)
- Bloqueia: 110 entradas sem `kind`; classificações largas demais
  (escala `gpui` encobrindo cor; foco do Collapsible como `não portado`);
  animação ausente que passa quando faltam pares no início; escala de SVG
  perdida na linha do tempo.
- Corrigir: Tooltip (600 ms) fora da coleta; captura do Menu aberto cortada;
  `layout_box` apagando espaçamento real; arrastar no Menu com hover;
  foco inicial do Popover com hover; cancelar a resposta aumentando a
  opacidade; atraso do Collapsible fixo em 16,667 ms.
- Terceira rodada (worktrees `wt-s-ferr3`, `wt-s-comp3`, `wt-s-chat3`):
  ferramentas e base; Menu/Popover/Tooltip/Drawer/Collapsible/Group;
  Chat/Composer.
- Decisão: o `full` passa a imprimir a contagem sem `kind`, sem reprovar
  ainda (a dívida está sendo reduzida nesta rodada); vira reprovação quando
  zerar.
- Terceira rodada cancelada pelo usuário (estimativa de ~2 h). Trabalho
  parcial não validado commitado nas branches `sessao/ferr3` (`dac3916`),
  `sessao/comp3` (`0f494db`) e `sessao/chat3` (`0c504e0`), sem push e fora
  da `main`.
- 21/12/2026: `chat3` validada e juntada à `main`; worktrees removidos. Restam
  `sessao/comp3` (Collapsible com atraso de um quadro real, aperto no Menu com
  `openOnHover`, foco inicial do Popover aberto de início) e `sessao/ferr3`
  (comparador: escala de SVG, animação ausente, vão entre contêineres, coleta do
  Tooltip). As duas conflitam com a `main` (`docs/src/gate.rs`;
  `tools/parity/numbers*.mjs`, `selftest.mjs`) e seguem sem validação.
- 21/12/2026, `sessao/comp3` encerrada e apagada:
  - Entrou: Menu e Popover com `openOnHover` (aperto, regra dos 500 ms, gesto
    de segurar e soltar, fundo modal com o gatilho de fora, foco). Os três
    roteiros novos reprovam no código anterior.
  - Descartado: o atraso do Collapsible em um quadro real. O defeito existe
    (16,667 ms fixos; numa tela de 240 Hz seriam 4,17 ms), mas o laço sem
    janela não vê o quadro pedido por `on_next_frame` e o entrega tarde
    (20 diferenças novas em Collapsible e Chat). Com um aviso ao laço sobram
    3 por tema, todas no "Show more" de `tile-Long messages`, dívida já
    registrada, e a altura fica mais perto da do site (aos 112 ms, 380,5 px em
    vez de 367; o site tem 400,3). Mudar o laço e subir esses limites é
    trabalho de uma sessão da régua, não de um porte.
- 21/12/2026, `sessao/ferr3` encerrada e apagada:
  - Entrou: o vão entre vizinhos quando uma caixa de layout cobre só um deles
    (`design-rules.mjs`), com os controles no `selftest.mjs`. Como estava na
    branch, a regra comparava a lista de conversas com o painel de um modal
    aberto por cima (2 alarmes falsos por tema nas telas do Zapzap); agora a
    caixa de layout só é vizinha do que está na mesma camada.
  - Já estava na `main`: escala do ícone SVG, animação ausente e a contagem da
    base por tipo.
  - Descartado: esperar 900 ms para coletar a entrada do Tooltip. O defeito
    existe: com `LATE_MS` de 450 ms e o Tooltip abrindo aos 600 ms, os 18
    estados com Tooltip de tooltip, toolbar, group, input-group e toggle-group
    não têm a animação dele nos números guardados. Mas a mudança no
    `numbers-extract.mjs` invalida a chave de todas as páginas, e refazer tudo
    agora leria o Edge 159 no lugar do 158. Fazer junto da próxima extração
    completa: `late: 900` por página em `regions.mjs`, passado ao `TIMELINE` e
    posto na chave só quando pedido.
  - Os `.json.gz` da branch (extração parcial) não foram aproveitados.
