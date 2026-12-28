# coss-gpui

Port **não oficial** do [coss ui](https://coss.com/ui) para [GPUI](https://gpui.rs),
sobre o [GPUI Kit](https://gpui-kit.com).

O coss ui é o design system da Cal.com, em React + Base UI + Tailwind. Aqui os
componentes são recriados em Rust, seguindo o código-fonte original
([cosscom/ui](https://github.com/cosscom/ui), `apps/ui/registry/default/ui/`):
mesmos nomes, variantes e tamanhos pré-definidos (por exemplo, o botão com
`xs`, `sm`, `default`, `lg` e `xl`), para que todo componente igual tenha a
mesma medida em qualquer tela. O comportamento (foco, teclado,
acessibilidade) vem das primitivas sem estilo do `gpui-base`, o equivalente
ao Base UI.

Este projeto não tem vínculo com a Cal.com nem com o coss.com.

> **English:** unofficial port of [coss ui](https://coss.com/ui) to
> [GPUI](https://gpui.rs), written in Rust. Developed and tested on Windows. The
> project is pre-1.0 and its docs are in Brazilian Portuguese.

## Documentação

O app `docs/` mostra cada componente ao vivo, no formato de
coss.com/ui/docs: navegação à esquerda, exemplos com abas Preview/Code no
meio e "On This Page" à direita.

```sh
cargo run -p coss-gpui-docs
```

Para conferência visual sem interação: `COSS_DOCS_PAGE=Button`,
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

## Fonte

Cal Sans, versão `calsans-cossui` v2.010 de
[calcom/sans](https://github.com/calcom/sans) (OFL-1.1), a mesma do site do
coss ui. Embutida em `assets/fonts/` e registrada por `coss_gpui::init`; use
`coss_gpui::FONT_SANS` e `coss_gpui::font_variations()` na raiz da janela.

## GPUI modificado

Para a Cal Sans sair igual ao navegador, o GPUI precisa aplicar eixos de
fontes variáveis, o que a versão oficial não faz. O coss-gpui usa o GPUI do
fork [adeuan-anjos/gpui-anjos](https://github.com/adeuan-anjos/gpui-anjos):
branch `upstream` com o `gpui-pre`/`gpui-pre-windows` exatamente como
publicados e branch `main` com as nossas correções, uma por commit (eixos
variáveis, `opsz` em pixels, `kern` por padrão, largura de texto sem
arredondar, rolagem aninhada como no navegador, anéis de foco com o raio do
CSS, espera configurável do substituto do `img`). O mesmo fork traz o
`gpui-base` (as primitivas do GPUI Kit) com o cursor de texto da altura da
fonte, campos desabilitados como no navegador e margem configurável dos
popups. O `Cargo.toml` aponta para ele
com `[patch.crates-io]` (`gpui-pre`, `gpui-pre-windows`, `gpui-pre-apple`,
`gpui-pre-wgpu` e `gpui-base`) e o
Cargo baixa sozinho; não há cópia fixa no computador.

As correções no GPUI ficam só nesse fork, sem PR para o Zed (decisão de
28/11/2026). Correções novas e atualizações do GPUI (por merge) seguem a skill
`.claude/skills/gpui-anjos`.

O Cargo só aplica `[patch]` no projeto que está sendo compilado: um app que usa
o coss-gpui como dependência precisa copiar o mesmo bloco `[patch.crates-io]`
para o próprio `Cargo.toml`. Sem ele, a compilação falha em
`coss_gpui::font_variations` (o GPUI oficial não tem `FontVariations`) e em
`set_caret_height` (o `gpui-base` oficial não tem).

## Uso

```toml
[dependencies]
coss-gpui = { git = "https://github.com/adeuan-anjos/coss-gpui", tag = "v0.14.1" }
```

A busca de conversas (`chat-search`, sem GPUI: consulta, filtros, ordem,
destaque, cancelamento e lotes; a página "Search Results") vem do mesmo
repositório e na mesma tag:

```toml
chat-search = { git = "https://github.com/adeuan-anjos/coss-gpui", tag = "v0.14.1" }
```

Fixe sempre uma tag: cada uma é uma versão testada (ver `CHANGELOG.md`).
Para atualizar, troque a tag e compile; o `Cargo.lock` grava o commit exato.

```rust
use coss_gpui::kit::*;
use coss_gpui::{Button, ButtonVariant, IconName};

coss_gpui::init(cx);
// ...
Button::new("download")
    .variant(ButtonVariant::Outline)
    .icon(IconName::Download)
    .label("Download")
```

Use sempre o GPUI re-exportado em `coss_gpui::kit`: assim o app e os
componentes compartilham a mesma versão do GPUI.

## Componentes

| Componente | Origem no coss | Estado |
|---|---|---|
| Autocomplete | `ui/autocomplete.tsx` | feito: filtro do Base UI (sem caixa e sem acentos), `autoHighlight`, `mode="both"`, `limit` com aviso, grupos com separadores, gatilho e limpar, tamanhos, ícone no início, busca assíncrona; falta o exemplo com formulário |
| Avatar, AvatarGroup | `ui/avatar.tsx` | feito: tamanhos, raio, imagem com fallback, grupo com `topmost` (folga como anel da superfície) |
| Badge | `ui/badge.tsx` | feito: 8 variantes, 3 tamanhos, ícone, link |
| Button | `ui/button.tsx` | feito: 7 variantes, 10 tamanhos, `loading`, `disabled`, `href`, raio e `gap` |
| Card, CardFrame | `ui/card.tsx` | feito: cabeçalho com ação, painel, rodapé, regras de contexto, moldura com cartões recortados, contorno externo (extensão); exemplos com Field/Select/Empty pendentes |
| Chat UI | `chat/*.tsx` | feito: conversa com rolagem que segue o fim, mensagem (grupo e direta), balões, texto com menções, mensagem longa, citação, barra de ações, seletor e chips de reação, data, não lidas, entrega, digitando, membros, informações da mensagem, estados (vazio, carregando, barra de status), resposta em foco (`ChatReplyPreview`), data que gruda no alto, o demo completo na gaveta (cenários, membros e informações da mensagem aninhados) e a seção de layouts; faltam as confirmações (AlertDialog) e o desfoque do fundo (o GPUI não tem) |
| ChatReplyState | não existe no coss (extensão) | feito: o estado da resposta da demonstração do chat do coss numa peça só, para a documentação e os aplicativos: a mensagem levantada acima do compositor (`ChatReplyPreview` do coss) com o corpo inteiro, inclusive o anexo (`ChatReplyPreview::attachment`/`bare`), sem a coluna do avatar onde a conversa não tem avatares, e de volta exatamente ao lugar ao cancelar; página Chat Reply |
| ChatMessageText (seleção, links), ChatTextTarget, ChatLinkPreview | não existe no coss (extensão; a seleção é o comportamento do navegador sobre o `<p>`) | feito: texto selecionável opcional (arraste, duplo clique na palavra, triplo no parágrafo, Shift+clique, Ctrl+C), limites de grafema e palavra do Unicode, links http(s) com o estilo de link do coss (sublinhado, `text-primary` no hover, mão), clique sem arraste abre, alvo do clique direito para o menu de contexto, cartão de prévia de link (miniatura, título, descrição, domínio) feito das peças do ChatLocation; página Chat Text |
| ChatHistory, ChatSlice, ChatHistorySource | não existe no coss (extensão) | feito: conversa em lista virtual de alturas variáveis (`ChatConversation::rows`, `ScrollArea::variable_list`), páginas antigas e novas sem a tela pular, salto à citação com janela em volta dela, teto de 1500 mensagens carregadas; medido com 100 000 mensagens (`tools/parity/chat-bench.ps1`) |
| ChatImage, ChatVideo, ChatSticker, ChatVoice, ChatDocument, ChatLocation, MediaImageCache, `ChatMessage::attachment` | não existe no coss (extensão) | feito: anexo encostado no balão (`p-1`, cantos concêntricos, legenda com o recuo do texto), tamanho final antes de carregar, download (botão, Spinner, Progress), áudio com forma de onda (o Slider com `waveform`) e velocidade 1×/1,5×/2×, documento com quadrado colorido do tipo, páginas, tamanho e prévia da primeira página, cache de fotos com teto e decodificação no tamanho de exibição, textos fixos traduzíveis (`ChatMediaText`); sem álbuns |
| Collapsible | `ui/collapsible.tsx` | feito: gatilho, painel com altura animada (200 ms), controlado ou não |
| Command | `ui/command.tsx` | feito: paleta no alto da janela (Dialog), campo de busca, painel com grupos e atalhos, rodapé com dicas, ⌘J/Ctrl+J no exemplo; a escala de abrir não (só a opacidade, como no Dialog) |
| Composer | `ui/composer.tsx` | feito: layouts empilhado e adaptativo, linhas mín./máx., envio por Enter, `ComposerSubmit`, desabilitado/somente leitura, menções e ações (tokens, chips), filtro, emoji, resultados assíncronos; falta o exemplo de pessoas e tags e o do Drawer |
| ContextMenu | `ui/context-menu.tsx` | feito: as mesmas peças do Menu (as classes do `context-menu.tsx` são as do `menu.tsx`), abre no ponto do clique direito, embaixo e centrado (`sideOffset` 4), fundo modal, teclado; sem o toque longo nem a tecla de menu |
| Dialog | `ui/dialog.tsx` | em porte |
| Drawer | `ui/drawer.tsx` | feito: quatro lados, variantes default/straight/inset, cabeçalho, painel rolável, rodapé, alça, botão de fechar, modal com foco preso, Escape e clique fora, entrada e saída animadas, gavetas aninhadas (altura, deslocamento e escurecimento); gesto de arrastar, pontos de parada, escala das de trás e DrawerMenu pendentes |
| Empty | `ui/empty.tsx` | feito: cabeçalho, mídia com cartões inclinados, título, descrição, conteúdo |
| Group, GroupText, GroupSeparator | `ui/group.tsx` | feito: horizontal/vertical, grupos aninhados, campos com largura de conteúdo |
| Input | `ui/input.tsx` | feito: 3 tamanhos, desabilitado, inválido, foco (sem `type="file"`) |
| Input Group | `ui/input-group.tsx` | feito: complementos nos 4 lados, texto, botão, badge, tecla, label, textarea |
| Kbd, KbdGroup | `ui/kbd.tsx` | feito |
| Label | `ui/label.tsx` | feito |
| Menu | `ui/menu.tsx` | feito: itens, ícones, atalhos, checkbox, switch, radio, rótulos, separadores, submenus, links, teclado, hover |
| Popover | `ui/popover.tsx` | feito: clique ou hover, `tooltipStyle`, título, descrição, fechar |
| Progress, ProgressLabel, ProgressTrack, ProgressIndicator, ProgressValue | `ui/progress.tsx` | feito: indeterminado, `min`/`max`, largura animada (500 ms), valor em porcentagem ou formatado |
| Scroll Area | `ui/scroll-area.tsx` | feito: barras do Base UI, arrasto, clique na trilha, fade, gutter, dois eixos |
| Sidebar | `ui/sidebar.tsx` | em porte: `SidebarGroup`, `SidebarGroupLabel`, `SidebarMenu`, `SidebarMenuButton` (variante `default`, 3 tamanhos, `isActive`), `SidebarMenuAction`; extensão `DialogPopup::sidebar` (coluna da Sidebar no Dialog, para telas de configurações) |
| Separator | `ui/separator.tsx` | feito |
| Skeleton | `ui/skeleton.tsx` | feito: brilho de 120° fixo na janela, ciclo de 2 s |
| Slider, SliderValue | `ui/slider.tsx` | feito: um polegar horizontal, `thumbAlignment="edge"`, controlado ou não, arrasto, teclado, `step`/`largeStep`; sem faixa nem vertical; extensão `waveform` (forma de onda do áudio do chat) |
| Spinner | `ui/spinner.tsx` | feito |
| Switch | `ui/switch.tsx` | feito: estado próprio ou controlado, tamanho do polegar |
| Tabs, TabsList, TabsTab, TabsPanel | `ui/tabs.tsx` | feito: 2 variantes, 3 tamanhos, horizontal/vertical, indicador deslizante, teclado, ícones, badges, tooltips |
| Textarea | `ui/textarea.tsx` | feito: 3 tamanhos, cresce com o texto |
| Toggle | `ui/toggle.tsx` | feito: 2 variantes, 3 tamanhos, estado próprio ou controlado |
| Toolbar, ToolbarGroup, ToolbarSeparator | `ui/toolbar.tsx` | feito: navegação pelas setas; exemplo sem o Select (não portado) |
| Toast, ToastManager, ToastViewport | `ui/toast.tsx` | feito: canto inferior direito, pilha que expande no hover, 5 s pausando no hover, limite de 3, tipos com ícone, ação; sem arrastar e sem os avisos ancorados |
| Tooltip | `ui/tooltip.tsx` | feito: atraso de 600 ms, 4 lados, vira quando não cabe; abre com o foco do teclado |

Cada página da documentação termina com "Not ported" quando algo do original
ficou de fora. Ainda não portados: Sheet, Select, Checkbox e Number Field.

Ícones: [Lucide](https://lucide.dev) (ISC), os mesmos do coss, embutidos em
`src/icons/`.

## Tema

`Theme` traduz as variáveis de `packages/ui/src/styles/globals.css` do coss
(claro e escuro, cores do Tailwind CSS v4). `coss_gpui::init` escolhe pelo
tema do sistema; `Theme::apply` troca quando a aparência da janela muda e
`Theme::set_dark` força um dos dois.

## Licença

MIT. Inclui o aviso de copyright do coss ui (coss.com e Origin UI); veja
`LICENSE`. Ícones Lucide sob licença ISC. Cal Sans sob OFL-1.1
(`assets/fonts/OFL.txt`). Lista completa em `THIRD_PARTY_NOTICES.md`.

Para contribuir, veja `CONTRIBUTING.md`; para relatar uma falha de segurança,
`SECURITY.md`.
