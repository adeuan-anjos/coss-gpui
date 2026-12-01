# Armadilhas do GPUI e diferenças para o navegador

Bugs que passaram por portes revisados e compensações já resolvidas. Confira cada uma antes de entregar.

## Armadilhas já vistas (auditorias de 28/11/2026)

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
  `tools/dev.ps1 bench`: tempo por quadro, a mensagem do alto não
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

## Diferenças entre navegador e GPUI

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

