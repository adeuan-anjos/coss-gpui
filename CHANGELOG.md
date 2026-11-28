# Changelog

Versões em tags do Git (`vMAJOR.MINOR.PATCH`, semver). Enquanto for 0.x, uma
mudança que quebra a API sobe o número do meio (0.2 → 0.3); componente novo,
correção ou ajuste visual sobe o último (0.2.0 → 0.2.1). Cada versão também
fixa o commit do fork do GPUI (`gpui-anjos`) no `Cargo.lock`.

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
