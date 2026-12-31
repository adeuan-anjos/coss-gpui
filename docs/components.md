# Componentes

Situação detalhada de cada componente. A lista resumida está no `README.md`.
`tools/dev.ps1 new NOME` acrescenta a linha de um componente novo na tabela.

| Componente | Origem no coss | Estado |
|---|---|---|
| Alert | `ui/alert.tsx` | feito: 5 variantes, ícone, título, texto que quebra linha, botões à direita (embaixo abaixo de 640 px); lido de uma vez pelo leitor de tela ao aparecer |
| Autocomplete | `ui/autocomplete.tsx` | feito: filtro do Base UI (sem caixa e sem acentos), `autoHighlight`, `mode="both"`, `limit` com aviso, grupos com separadores, gatilho e limpar, tamanhos, ícone no início, busca assíncrona; falta o exemplo com formulário |
| Avatar, AvatarGroup | `ui/avatar.tsx` | feito: tamanhos, raio, imagem com fallback (iniciais ou ícone), grupo com `topmost` (folga como anel da superfície) |
| Badge | `ui/badge.tsx` | feito: 8 variantes, 3 tamanhos, ícone, link |
| Button | `ui/button.tsx` | feito: 7 variantes, 10 tamanhos, `loading`, `disabled`, `href`, raio e `gap` |
| Card, CardFrame | `ui/card.tsx` | feito: cabeçalho com ação, painel, rodapé, regras de contexto, moldura com cartões recortados, contorno externo (extensão); o exemplo principal (`p-card-1`) com Field e Select; faltam as variações do mesmo formulário e o Empty dentro do cartão |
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
| NumberField | `ui/number-field.tsx` | portado |
| Popover | `ui/popover.tsx` | feito: clique ou hover, `tooltipStyle`, título, descrição, fechar |
| Progress, ProgressLabel, ProgressTrack, ProgressIndicator, ProgressValue | `ui/progress.tsx` | feito: indeterminado, `min`/`max`, largura animada (500 ms), valor em porcentagem ou formatado |
| RadioGroup | `ui/radio-group.tsx` | portado; extensões: grade (`columns`) e figura no cartão (`Radio::figure`) |
| Fieldset | `ui/fieldset.tsx` | portado, sem página própria |
| Select | `ui/select.tsx` | portado: gatilho, valor, lista alinhada ao gatilho, grupos, várias escolhas, `SelectButton` |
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
| TreeGrid, TreeGridState, TreeColumn, TreeRow | não existe no coss (extensão) | feito: árvore com colunas, caixa de três estados, escolha com Shift, menu da linha, uma parada do Tab; estado do app para muitas linhas, ramos que abrem em movimento, em faixas e presos no alto |
| RadialMenu, RadialMenuItem | não existe no coss (extensão) | feito: roda de opções em volta do ponteiro; clicar e clicar ou segurar e soltar, a direção escolhe; botão de remover no meio quando há o que remover; opção em uso, ícone ou outro desenho, nomes opcionais, em fatias (`separated`), translúcida (`translucent`), botão direito, teclado, leitor de tela |
| FanMenu | não existe no coss (extensão) | feito: botão redondo que se divide num leque de ações, como um líquido; lado, virada perto da borda, Tooltip, teclado, leitor de tela, movimento reduzido |
| StatusSpinner | não existe no coss (extensão) | feito: o giro que se fecha em ✓ ou ✕, num traço só |
| MatrixLoader, MatrixPattern | não existe no coss (extensão) | feito: grade de pontos com 7 padrões ou um próprio, em pixels inteiros da tela |
| Shimmer | não existe no coss (extensão) | feito: brilho que corre no texto, só na cor |
| ThinkingStates | não existe no coss (extensão) | feito: o estado do agente com troca animada, tempo e ✓ no fim |
| StreamingText, TextBlock | não existe no coss (extensão) | feito: palavras em passo constante, com entrada desbotada e cursor; trechos clicáveis no meio da frase, semibold, títulos e listas por intervalos; quem lê o Markdown é o app |
| Appear | não existe no coss (extensão) | feito: um bloco que entra na conversa deslizando |
| Trace, TraceLine, TraceCollapsible | não existe no coss (extensão) | feito: a linha de cada passo do agente, base das outras |
| Reasoning | não existe no coss (extensão) | feito: abre enquanto pensa, segue o fim, fecha 1 s depois; quem clica manda |
| ChainOfThought, ChainStep | não existe no coss (extensão) | feito: passos ligados por uma linha |
| ToolCall | não existe no coss (extensão) | feito: linha ou cartão, 6 estados, entrada, saída e erro |
| AgentPlan, AgentQueue, AgentTask | não existe no coss (extensão) | feito: o plano na ordem, ou a fila em "a fazer" e "feitos" |
| Subagent | não existe no coss (extensão) | feito |
| CodeBlock | não existe no coss (extensão) | feito: título, copiar, quebra, rolagem e cores dadas pelo app; sem números de linha, diff nem seleção |
| Terminal | não existe no coss (extensão) | feito: comando, saída com as cores ANSI no tema, código de saída; sem a paleta de 256 cores |
| AgentQuestions, AgentQuestion, AgentQuestionsState, QuestionAnswer | não existe no coss (extensão) | feito: perguntas do agente, uma por vez, com campo livre, pular, teclado; respondidas, viram uma linha; o rascunho pode ficar num estado do app |
| Confirmation | não existe no coss (extensão) | feito: aprovar, sempre ou negar; respondida, vira uma linha |
| Sources, InlineCitation | não existe no coss (extensão) | feito: lista de fontes e etiqueta com popover; a citação fica ao lado do parágrafo, não no meio da linha |
| Suggestions | não existe no coss (extensão) | feito |
| ContextUsage | não existe no coss (extensão) | feito: anel com a conta no popover, aviso em 80% e 95% |
| AnswerVersions | não existe no coss (extensão) | feito: versões de uma resposta, com setas, copiar e gerar de novo |
| CodeDiff | não existe no coss (extensão) | feito: diferença entre dois textos, numa coluna; dobras, realce dentro da linha, aceitar ou rejeitar o arquivo; sem duas colunas nem aceitar por trecho |
| ArtifactCard, ArtifactPanel, ArtifactSplit | não existe no coss (extensão) | feito: o resultado ao lado da conversa, com vistas e ações; o conteúdo é do app |
| Checkpoint | não existe no coss (extensão) | feito |
| ModelSelector | não existe no coss (extensão) | feito: modelo e esforço num Menu |
| FileTree, FileTreeNode | não existe no coss (extensão) | feito: sem o papel de árvore nem as setas do teclado |
| TestResults | não existe no coss (extensão) | feito |
| StackTrace | não existe no coss (extensão) | feito |
| AgentBot, BotMood, BotShape | não existe no coss (extensão) | feito: rosto animado, 10 humores, 9 formas ou uma própria, olhos que seguem o ponteiro |
| VoiceOrb | não existe no coss (extensão) | feito: disco com ondas que incham com o volume, 6 estados, outro desenho no meio |
| VoiceWave, VoiceLevel | não existe no coss (extensão) | feito: a onda do som ao vivo, andando ou em barras; o volume vem de qualquer thread |
| ComposerVoice, DictationButton | não existe no coss (extensão) | feito: o ditado e a chamada na linha de botões do Composer, com as passagens animadas; gravar e transcrever é do app |
| LiveTranscript | não existe no coss (extensão) | feito: a fala virando texto, com palpite e correção por palavra; no Composer (`speech`, `insert_spoken`), numa mensagem (`hug`) ou solto; sem as etiquetas das menções do rascunho |
| VoiceCall, VoiceCallBar | não existe no coss (extensão) | feito: chamada inteira ou numa linha, legenda, mudo, desligar e ligar de novo |
| VoiceCaption | não existe no coss (extensão) | feito: o que o agente diz, frase por frase, em cima do Composer; precisa de saber até onde a fala chegou |
| VoiceSelector, MicSelector | não existe no coss (extensão) | feito: vozes com amostra, e o microfone num Menu |
| Transcript | não existe no coss (extensão) | feito: falas com a hora, palavras que se acendem com o áudio; clicar na hora leva até ela |
| AiText | não existe no coss (extensão) | feito: os textos fixos das peças de agentes, trocados pelo app de uma vez |
| Resizable, ResizablePanel, ResizableState | não existe no coss (extensão) | feito: painéis com divisória que se arrasta; px ou proporção, mínimo, máximo, recolher, teclado, Esc, dois cliques, arranjo para guardar, grupos aninhados; nome, orientação e painel de cada divisória para o leitor de tela |
| FolderTabs | não existe no coss (extensão) | feito: abas em pasta ligadas ao painel; rolagem para os lados com desbotado e setas que seguem a posição, lados retos para encostar noutra peça (`attached`), teclado, 3 tamanhos; reordenar arrastando ou pelo teclado (`on_reorder`), levar abas para fora e receber de fora pelo `Dnd` (`dnd`, `on_receive`); sem direita para a esquerda (RTL) |
| PageTabs, PageTab | não existe no coss (extensão) | feito: a faixa das páginas abertas, sobre a FolderTabs; fechar, "+", arrastar, não salva, largura dividida, rolagem, teclado |
| Table | `ui/table.tsx` | feito: variantes comum e `card`, larguras como no navegador, seleção, rodapé, legenda, no Frame e no CardFrame; sem rolagem horizontal própria |
| Tabs, TabsList, TabsTab, TabsPanel | `ui/tabs.tsx` | feito: 2 variantes, 3 tamanhos, horizontal/vertical, indicador deslizante, teclado, ícones, badges, tooltips |
| Textarea | `ui/textarea.tsx` | feito: 3 tamanhos, cresce com o texto |
| Toggle | `ui/toggle.tsx` | feito: 2 variantes, 3 tamanhos, estado próprio ou controlado |
| Toolbar, ToolbarGroup, ToolbarSeparator | `ui/toolbar.tsx` | feito: navegação pelas setas; o exemplo com o Select de fonte |
| Toast, ToastManager, ToastViewport | `ui/toast.tsx` | feito: canto inferior direito, pilha que expande no hover, 5 s pausando no hover, limite de 3, tipos com ícone, ação; sem arrastar e sem os avisos ancorados |
| Tooltip | `ui/tooltip.tsx` | feito: atraso de 600 ms, 4 lados, vira quando não cabe; abre com o foco do teclado |

Cada página da documentação termina com "Not ported" quando algo do original
ficou de fora. Ainda não portados: Accordion, Alert, Breadcrumb, Calendar,
Checkbox Group, Meter, OTP Field, Pagination, Preview Card e Sheet.

## Tema

`Theme` traduz as variáveis de `packages/ui/src/styles/globals.css` do coss
(claro e escuro, cores do Tailwind CSS v4). `coss_gpui::init` escolhe pelo
tema do sistema; `Theme::apply` troca quando a aparência da janela muda e
`Theme::set_dark` força um dos dois.

## Busca de conversas

O crate `chat-search` (sem GPUI: consulta, filtros, ordem, destaque,
cancelamento e lotes; a página "Search Results") vem do mesmo repositório e na
mesma tag do `coss-gpui`.
