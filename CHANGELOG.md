# Changelog

Versões em tags do Git (`vMAJOR.MINOR.PATCH`, semver). Enquanto for 0.x, uma
mudança que quebra a API sobe o número do meio (0.2 → 0.3); componente novo,
correção ou ajuste visual sobe o último (0.2.0 → 0.2.1). Cada versão também
fixa o commit do fork do GPUI (`gpui-anjos`) no `Cargo.lock`.

## v0.2.5 — 2026-11-28

### Scroll Area

- Correção: rolando, cada quadro criava um despertador novo para esconder a
  barra, e meio segundo depois todos redesenhavam a janela. Agora há um por
  vez; se a rolagem continuou, o quadro dele marca o próximo. A barra aparece
  e some como antes.

Auditoria: Astra e Neon (lista de conversas do Zapzap). Sem quebra de API.
O fork do GPUI continua em `e704cf5`.

## v0.2.4 — 2026-11-28

### Scroll Area

- `virtualized(count, render)`: lista virtual (**não existe no coss ui**,
  extensão do coss-gpui). A viewport vira o `uniform_list` do GPUI e só monta
  as linhas visíveis, todas da mesma altura, com as mesmas barras, roda suave,
  teclado e anel de foco da área comum. Rola só na vertical.
  `track_list_scroll(&UniformListScrollHandle)` lê a posição ou leva uma linha
  à vista. Exemplo "Virtualized list" com 10 000 linhas na documentação.
- Com `max_height`, a lista virtual acompanha a altura das linhas até o
  limite.
- Correção (toda área): ao passar a ter rolagem, a área pede o próximo quadro
  com `request_animation_frame`; o `refresh` durante a pintura não fazia nada
  e a área demorava a entrar no Tab e no teclado.

### GPUI

- Fork em `e704cf5` (correção 11 do README do fork): o `uniform_list` monta a
  linha que passa sob o espaço interno de baixo, arredonda o espaço interno
  como o `div`, mede o item no layout só no tamanho `Infer` e não monta a
  lista inteira com um item de altura zero.

Auditoria: Neon e Astra. Sem quebra de API.

## v0.2.3 — 2026-11-28

### Componentes novos

- Frame (`Frame`, `FramePanel`, `FrameHeader`, `FrameTitle`,
  `FrameDescription`, `FrameFooter`), portado do `frame.tsx`.
- Sidebar: por enquanto só o `SidebarMenuAction` (botão de ação de 20 px de
  uma linha de menu), com `show_on_hover` (o `showOnHover` do coss) e
  `slide_in` (extensão: abre o próprio espaço em 150 ms).
- Item (`Item`, `ItemContent`, `ItemMedia`, `ItemGroup`): **não existe no
  coss ui**. Linha com mídia, título, descrição e ações, montada só com peças
  portadas (superfície do FramePanel, fundo do Frame, textos do Frame,
  destaque do Menu, anel do Button). `title_end`/`description_end` para o
  horário e os indicadores, `title_action` para a ação revelada no hover,
  `action_control`, `selected`.
- `HoverGroup`: o `group/<nome>` do Tailwind (hover, foco do teclado e menu
  aberto de uma linha), para os filhos reagirem ao estado dela.
- Página do Spinner na documentação.
- Ícones: BadgeCheck, BellOff, ExternalLink, Inbox,
  MessageSquareDot, ShieldAlert.

### Correções (auditorias Astra e Neon)

- Peças copiadas à mão passaram a usar os componentes portados: separadores
  do ToggleGroup e do Menu (Separator), rótulo do Switch e cartão do exemplo
  "Card Style" (Label), anel de foco de Badge, Switch, ScrollArea e Toggle
  (uma função só em `style.rs`).
- Opacidade aplicada duas vezes (`with_alpha(x, x.a * f)`) no ToggleGroup,
  na Toggle e no Segmented Control.
- Texto sozinho centralizado ~0,5 px à esquerda (o GPUI arredonda a largura
  medida): Badge, Kbd e iniciais do Avatar agora centram por `text_center`.
- `.hover()`/`.group_hover()` sem id não redesenhavam (Label, separador do
  ToggleGroup).
- Label: `id`, `html_for` (clicar foca o campo, no clique completo), estilos
  e `hover`. Group: `gap`, itens avulsos (`plain`) e estilos. Separator aceita
  filhos.
- Menu: `on_open_change` com vários ouvintes, avisado também pelo hover
  (depois do quadro); largura mínima só sem largura dada; separador dentro
  das margens.
- Segmented Control: movimento reduzido, papéis de rádio e navegação e nome
  do grupo (`accessibility_label`).
- Botão `icon-xs` dentro de Input Group com ícone de 16 px
  (`in_input_group`).
- Exemplos: Tooltip agrupado com ToggleGroup, Input com botão no Group,
  botões de copiar que copiam e mostram o ✓; o "With Number Field" saiu (o
  NumberField não foi portado).
- Seções "Not ported" em todas as páginas, sem itens falsos.

### Trava

- `tests/origin.rs` (no `cargo test`): origem declarada em todo módulo,
  extensões sem superfície própria, sem conteúdo de outra biblioteca na
  documentação, anel de foco só em `style.rs`, linhas de 1 px pela Separator,
  sem opacidade dupla e hover sempre com id.

Sem quebra de API. O fork do GPUI continua em `fd33a08`.

## v0.2.2 — 2026-11-28

### Ícones

- Novo: `IconName::ListFilter` (`list-filter` do Lucide), para botões de
  filtro.

Sem quebra de API. O fork do GPUI continua em `fd33a08`.

## v0.2.1 — 2026-11-28

### Componentes

- Novo: Toggle Group (`ToggleGroup`, `ToggleGroupItem`), com variantes
  `default` e `outline`, separadores, vertical, `multiple`, itens
  desabilitados e dicas. Seleção e teclado do `ToggleGroup` do Base UI: um
  item só na ordem do Tab, setas movem o foco dando a volta, Home e End.
- Novo: Segmented Control (`SegmentedControl`, `SegmentedControlItem`), com
  o indicador que desliza em 200 ms, cores com transição de 150 ms e os três
  comportamentos da tabela do coss (`SegmentedBehavior`: Toggle Group, Radio
  Group e navegação).
- Toggle: anel de foco com `transition-shadow` (150 ms); dentro de grupos, o
  anel fica por cima dos vizinhos.

Sem quebra de API. O fork do GPUI continua em `fd33a08`.

## v0.2.0 — 2026-11-28

Primeira versão com tag.

### Componentes

- Novos: Badge, Chat (mensagens), Group, Input, Input Group, Kbd, Label,
  Menu (submenus, checkbox, radio, switch, abrir no hover), Popover, Scroll
  Area, Skeleton, Switch, Textarea (com alça de redimensionar), Toggle,
  Tooltip.
- Já existentes e revistos: Avatar (fallback sem espera), Button
  (`pressed`, gatilho de menu pressionado), Separator (aceita estilos, como o
  `className`), ícones (traço de check do coss e novos ícones Lucide).
- Anel de foco animado como no CSS (`transition-shadow`), sem invadir os
  vizinhos em grupos.
- Scroll Area: rolagem suave da roda e do teclado como no Chrome; Menu e
  Popover desbotam as bordas ao rolar (divergência intencional, ver as
  páginas de cada um).

### GPUI (fork `gpui-anjos`, commit `fd33a08`)

- Rolagem aninhada sem engolir o evento; rolagem suave
  (`smooth_wheel_scroll`, `ScrollHandle::animate_offset_to`, também na `List`).
- Anéis como no CSS (spread cresce o raio; anel é borda oca).
- `img`: `loading_delay`; `gpui-base`: margem dos popups.

### Documentação

- App `docs/` com uma página por componente, "Browser vs GPUI" e roteiros de
  teste fora da tela (`tools/parity/run-script.ps1`).

## v0.1.0

Button, Avatar, Separator, Spinner e o app de documentação (sem tag).
