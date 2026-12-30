# Componentes

Situação detalhada de cada componente. A lista resumida está no `README.md`.
`tools/dev.ps1 new NOME` acrescenta a linha de um componente novo na tabela.

| Componente | Origem no coss | Estado |
|---|---|---|
| Autocomplete | `ui/autocomplete.tsx` | feito: filtro do Base UI (sem caixa e sem acentos), `autoHighlight`, `mode="both"`, `limit` com aviso, grupos com separadores, gatilho e limpar, tamanhos, ícone no início, busca assíncrona; falta o exemplo com formulário |
| Avatar, AvatarGroup | `ui/avatar.tsx` | feito: tamanhos, raio, imagem com fallback (iniciais ou ícone), grupo com `topmost` (folga como anel da superfície) |
| Badge | `ui/badge.tsx` | feito: 8 variantes, 3 tamanhos, ícone, link |
| Button | `ui/button.tsx` | feito: 7 variantes, 10 tamanhos, `loading`, `disabled`, `href`, raio e `gap` |
| Card, CardFrame | `ui/card.tsx` | feito: cabeçalho com ação, painel, rodapé, regras de contexto, moldura com cartões recortados, contorno externo (extensão); exemplos com Field/Select/Empty pendentes |
| Chat UI | `chat/*.tsx` | feito: conversa com rolagem que segue o fim, mensagem (grupo e direta), balões, texto com menções, mensagem longa, citação, barra de ações, seletor e chips de reação, data, não lidas, entrega, digitando, membros, informações da mensagem, estados (vazio, carregando, barra de status), resposta em foco (`ChatReplyPreview`), data que gruda no alto, o demo completo na gaveta (cenários, membros e informações da mensagem aninhados) e a seção de layouts; faltam as confirmações (AlertDialog) e o desfoque do fundo (o GPUI não tem) |
| ChatReplyState | não existe no coss (extensão) | feito: o estado da resposta da demonstração do chat do coss numa peça só, para a documentação e os aplicativos: a mensagem levantada acima do compositor (`ChatReplyPreview` do coss) com o corpo inteiro, inclusive o anexo (`ChatReplyPreview::attachment`/`bare`), sem a coluna do avatar onde a conversa não tem avatares, e de volta exatamente ao lugar ao cancelar; página Chat Reply |
| ChatMessageText (seleção, links), ChatTextTarget, ChatLinkPreview | não existe no coss (extensão; a seleção é o comportamento do navegador sobre o `<p>`) | feito: texto selecionável opcional (arraste, duplo clique na palavra, triplo no parágrafo, Shift+clique, Ctrl+C), limites de grafema e palavra do Unicode, links http(s) com o estilo de link do coss (sublinhado, `text-primary` no hover, mão), clique sem arraste abre, alvo do clique direito para o menu de contexto, cartão de prévia de link (miniatura, título, descrição, domínio) feito das peças do ChatLocation; página Chat Text |
| ChatHistory, ChatSlice, ChatHistorySource | não existe no coss (extensão) | feito: conversa em lista virtual de alturas variáveis (`ChatConversation::rows`, `ScrollArea::variable_list`), páginas antigas e novas sem a tela pular, salto à citação com janela em volta dela, teto de 1500 mensagens carregadas; medido com 100 000 mensagens (`tools/parity/chat-bench.ps1`) |
| ChatImage, ChatVideo, ChatSticker, ChatVoice, ChatDocument, ChatLocation, MediaImageCache, `ChatMessage::attachment` | não existe no coss (extensão) | feito: anexo encostado no balão (`p-1`, cantos concêntricos, legenda com o recuo do texto), tamanho final antes de carregar, download (botão, Spinner, Progress), áudio com forma de onda (o Slider com `waveform`) e velocidade 1×/1,5×/2×, documento com quadrado colorido do tipo, páginas, tamanho e prévia da primeira página, cache de fotos com teto e decodificação no tamanho de exibição, textos fixos traduzíveis (`ChatMediaText`); sem álbuns |
| Checkbox | `ui/checkbox.tsx` | feito: marcado, indeterminado, desabilitado, inválido, rótulos clicáveis; `CheckboxMark` pinta a caixa sem elemento |
| Collapsible | `ui/collapsible.tsx` | feito: gatilho, painel com altura animada (200 ms), controlado ou não |
| Combobox | `ui/combobox.tsx` | feito: campo com gatilho e limpar, tamanhos, ícone, `autoHighlight`, grupos, várias escolhas em etiquetas (teclado incluído), botão com a busca dentro do popup (`trigger`, também num Group e com o `SelectButton`), digitar no botão fechado, `required` no Form; extensões: texto à direita do item (`detail`) e rodapé com botões (`footer`); sem `grid`, `readOnly`, `modal`, `inline` nem lista virtual |
| Command | `ui/command.tsx` | feito: paleta no alto da janela (Dialog), campo de busca, painel com grupos e atalhos, rodapé com dicas, ⌘J/Ctrl+J no exemplo; a escala de abrir não (só a opacidade, como no Dialog) |
| Composer | `ui/composer.tsx` | feito: layouts empilhado e adaptativo, linhas mín./máx., envio por Enter, `ComposerSubmit`, desabilitado/somente leitura, menções e ações (tokens, chips), filtro, emoji, resultados assíncronos; falta o exemplo de pessoas e tags e o do Drawer |
| ContextMenu | `ui/context-menu.tsx` | feito: as mesmas peças do Menu (as classes do `context-menu.tsx` são as do `menu.tsx`), abre no ponto do clique direito, embaixo e centrado (`sideOffset` 4), fundo modal, teclado, tecla Menu e Shift+F10; sem o toque longo |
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
| Sidebar | `ui/sidebar.tsx` | em porte: `SidebarProvider`, `Sidebar` (variante `sidebar`, `offcanvas`/`icon`/`none`, dois lados), `SidebarTrigger`, `SidebarInset`, `SidebarHeader`, `SidebarContent`, `SidebarFooter`, `SidebarSeparator`, `SidebarGroup`, `SidebarGroupLabel`, `SidebarMenu`, `SidebarMenuButton` (variante `default`, 3 tamanhos, `isActive`, `tooltip`), `SidebarMenuAction`; extensão `DialogPopup::sidebar` (coluna da Sidebar no Dialog, para telas de configurações) |
| Separator | `ui/separator.tsx` | feito |
| Skeleton | `ui/skeleton.tsx` | feito: brilho de 120° fixo na janela, ciclo de 2 s |
| Slider, SliderValue | `ui/slider.tsx` | feito: um polegar horizontal, `thumbAlignment="edge"`, controlado ou não, arrasto, teclado, `step`/`largeStep`; sem faixa nem vertical; extensão `waveform` (forma de onda do áudio do chat) |
| Spinner | `ui/spinner.tsx` | feito |
| Switch | `ui/switch.tsx` | feito: estado próprio ou controlado, tamanho do polegar |
| DataTable, DataTableState, RowSet | não existe no coss (extensão) | feito: a Table para milhões de linhas; só as visíveis existem, posição em `f64`, linha ativa, teclado, marcas em intervalos, leitor de tela; opções de selecionar várias linhas, ordenar, redimensionar, reorganizar, rolar para os lados, linha entre colunas, bordas desbotadas, tom por célula (`push_toned`), barra dividida (`push_split`) e número com proporção (`push_share`), menu do botão direito na linha (`row_menu`); medido com 10 milhões de linhas (`tools/dev.ps1 bench-table`) |
| LineChart, BarChart, PieChart | não existe no coss (extensão; o tema dele tem só as cores `--chart-N`) | feito: linha no tempo (reta, curva, degraus, área, pontos), barras (lado a lado, empilhadas, deitadas, negativas, clique), pizza e rosca; eixos com marcas redondas e rótulos que não se encostam, legenda que liga e desliga, dica, teclado, leitor de tela, textos do app; 4 × 5.000 pontos; sem radar, zoom nem arrastar |
| ActivityCalendar | não existe no coss (extensão, sobre os gráficos) | feito: um ano num elemento só, uma coluna por semana; cinco níveis de uma cor, cortes automáticos ou do app, semana a partir de domingo ou segunda, legenda, dica, clique, teclado, leitor de tela, textos do app; enche a largura e, estreito, rola |
| SplitBar, BarPart | não existe no coss (extensão) | feito: a barra dividida do `push_split` da DataTable como elemento, com altura ajustável e nome para o leitor de tela |
| RadialMenu, RadialMenuItem | não existe no coss (extensão) | feito: roda de opções em volta do ponteiro; clicar e clicar ou segurar e soltar, a direção escolhe; botão de remover no meio quando há o que remover; opção em uso, ícone ou outro desenho, nomes opcionais, em fatias (`separated`), translúcida (`translucent`), botão direito, teclado, leitor de tela |
| FanMenu | não existe no coss (extensão) | feito: botão redondo que se divide num leque de ações, como um líquido; lado, virada perto da borda, Tooltip, teclado, leitor de tela, movimento reduzido |
| Resizable, ResizablePanel, ResizableState | não existe no coss (extensão) | feito: painéis com divisória que se arrasta; px ou proporção, mínimo, máximo, recolher, teclado, Esc, dois cliques, arranjo para guardar, grupos aninhados; nome, orientação e painel de cada divisória para o leitor de tela |
| FolderTabs | não existe no coss (extensão) | feito: abas em pasta ligadas ao painel; rolagem para os lados com desbotado e setas que seguem a posição, lados retos para encostar noutra peça (`attached`), teclado, 3 tamanhos; reordenar arrastando ou pelo teclado (`on_reorder`), levar abas para fora e receber de fora pelo `Dnd` (`dnd`, `on_receive`); sem direita para a esquerda (RTL) |
| PageTabs, PageTab | não existe no coss (extensão) | feito: a faixa das páginas abertas, sobre a FolderTabs; fechar, "+", arrastar, não salva, largura dividida, rolagem, teclado |
| Table | `ui/table.tsx` | feito: variantes comum e `card`, larguras como no navegador, seleção, rodapé, legenda, no Frame e no CardFrame; sem rolagem horizontal própria |
| Tabs, TabsList, TabsTab, TabsPanel | `ui/tabs.tsx` | feito: 2 variantes, 3 tamanhos, horizontal/vertical, indicador deslizante, teclado, ícones, badges, tooltips |
| Textarea | `ui/textarea.tsx` | feito: 3 tamanhos, cresce com o texto |
| Toggle | `ui/toggle.tsx` | feito: 2 variantes, 3 tamanhos, estado próprio ou controlado |
| Toolbar, ToolbarGroup, ToolbarSeparator | `ui/toolbar.tsx` | feito: navegação pelas setas; exemplo sem o Select (não portado) |
| Toast, ToastManager, ToastViewport | `ui/toast.tsx` | feito: canto inferior direito, pilha que expande no hover, 5 s pausando no hover, limite de 3, tipos com ícone, ação; sem arrastar e sem os avisos ancorados |
| Tooltip | `ui/tooltip.tsx` | feito: atraso de 600 ms, 4 lados, vira quando não cabe; abre com o foco do teclado |

Cada página da documentação termina com "Not ported" quando algo do original
ficou de fora. Ainda não portados: Accordion, Alert, Breadcrumb, Calendar,
Checkbox Group, Fieldset, Meter, Number Field, OTP
Field, Pagination, Preview Card, Radio Group, Select (só o `SelectButton`) e Sheet.

## Tema

`Theme` traduz as variáveis de `packages/ui/src/styles/globals.css` do coss
(claro e escuro, cores do Tailwind CSS v4). `coss_gpui::init` escolhe pelo
tema do sistema; `Theme::apply` troca quando a aparência da janela muda e
`Theme::set_dark` força um dos dois.

## Busca de conversas

O crate `chat-search` (sem GPUI: consulta, filtros, ordem, destaque,
cancelamento e lotes; a página "Search Results") vem do mesmo repositório e na
mesma tag do `coss-gpui`.
