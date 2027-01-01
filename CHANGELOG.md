# Changelog

Versões em tags do Git (`vMAJOR.MINOR.PATCH`, semver). Enquanto for 0.x, uma
mudança que quebra a API sobe o número do meio (0.2 → 0.3); componente novo,
correção ou ajuste visual sobe o último (0.2.0 → 0.2.1). Cada versão também
fixa o commit do fork do GPUI (`gpui-anjos`) no `Cargo.lock`.

## v0.15.22 — 2027-01-01

GPUI: oficial 0.3.0, GPUI Kit 1.2.0; `gpui-anjos` `c16247f` (**novo**: troque o `rev` do `[patch.crates-io]`). Sem quebra de API, salvo o `AiText` montado campo por campo (abaixo).

- `TextSelection`: a seleção que passa de um `StreamingText` ao outro, também numa lista virtual. `selection.area()` vai em volta dos textos, e cada um entra com `StreamingText::selectable(&selection, ordem)`. Arrastar, duplo e triplo clique, Shift+clique e Ctrl+C; arrastar para fora da lista rola. `text`, `bounds` e `is_selecting` servem à barra do app, `keep` a envolve para apertar nela não desfazer a seleção, e `clear` solta. A linha que sai da tela continua selecionada.
- `StreamingText::link_style`: cada trecho é a etiqueta de sempre ou letras na cor de um link, sublinhadas, que podem quebrar entre duas linhas. `link_tooltip` dá a dica, e `on_context_menu` diz o trecho embaixo do botão direito.
- `matches`, em `StreamingText`, `ChatMessageText`, `CodeBlock` e `Terminal`: marca o que uma busca achou, com o trecho de agora mais forte, sem medir nem quebrar o texto de novo. O código rola até o de agora. `Terminal::visible_text` é a saída sem os códigos de cor, em que se procura.
- `CodeDiff::on_comment` e `CodeDiff::note`: um botão "+" na linha embaixo do ponteiro (ou pelo teclado), e uma peça do app, de altura livre, embaixo de uma linha. Sem eles, nada muda. Quem monta o `AiText` campo por campo ganha `diff_comment`.
- `PopoverHandle`: abre e fecha um popover por código, com `Popover::handle` e `ModelSelector::handle` (com `providers`). O foco vai para dentro e, ao fechar, volta a quem o tinha: um "/modelo" digitado no compositor abre a busca.
- `ModelSelector::anchor`: o popup se alinha a outro elemento, como o compositor inteiro, para não cobrir o texto dele.
- `Combobox::align`: com um botão (`trigger`), a lista pode acompanhar o fim dele.
- `MediaViewer::no_avatar`, e sem `sender` o avatar já não aparece. `MediaViewer::fit_label` e `ZoomControls::fit_label` trocam o "100%" do tamanho que cabe por um texto do app.
- `ChatScroll::release_on_scroll_up`: subir, por pouco que seja, solta do fim. Desligado, vale a regra do coss (64 px).
- `Collapsible`, `TraceCollapsible` e as outras peças que abrem: nascendo abertas, têm a altura do conteúdo já no primeiro quadro. Numa lista virtual, a linha aberta que voltava à tela empurrava o resto.
- Rolar devagar numa lista de centenas de milhares de pixels: o passo curto se perdia, e a animação parava. Corrigido no `gpui-anjos` e, sem ele, na roda da `ScrollArea`.
- `gpui-anjos`, no Windows: o primeiro emoji colorido travava um quadro de 10 a 30 ms. O que ele precisa agora é preparado ao abrir, fora da linha principal.

## v0.15.21 — 2026-12-31

GPUI: oficial 0.3.0, GPUI Kit 1.2.0; `gpui-anjos` `ebdc5f7` (o mesmo da v0.15.19). Sem quebra de API.

- `TreeGrid::single`: uma folha escolhida por vez, com a marca do Radio. Clicar numa, ou Espaço, solta a de antes; os ramos só abrem e fecham, e o cabeçalho não tem "selecionar tudo".
- `TreeGridState::reveal`: abre os ramos em volta de uma linha, faz dela a ativa do teclado e rola até ela, também antes de a árvore aparecer.
- `Button` desabilitado com fundo: a cor certa em qualquer lugar (Dialog, InputGroup, Card, Popover), sem precisar de `surface`. Antes saía pronta para o fundo da página, e ficava mais escura ou mais clara que o que havia em volta.

## v0.15.20 — 2026-12-31

GPUI: oficial 0.3.0, GPUI Kit 1.2.0; `gpui-anjos` `ebdc5f7` (o mesmo da v0.15.19). Sem quebra de API.

- `FolderTabs::start` e `FolderTabs::end`: uma peça parada no começo e no fim da faixa, como a alça que leva o painel inteiro. As abas rolam ao lado dela, e ela não conta nas posições nem recebe o que se solta na faixa. A altura não muda.
- `CodeBlock` e `Terminal`: o desbotado fica só em cima e embaixo; a linha comprida aparece até a borda.
- `ChatCollapsibleMessage`: "Show more" abre a partir da prévia, com o texto parado e o desbotado sumindo junto; ao fechar, o inverso. Diferente do coss de propósito: lá, o texto some e volta crescendo do zero. Parado, continua igual ao site.

## v0.15.19 — 2026-12-31

GPUI: oficial 0.3.0, GPUI Kit 1.2.0; `gpui-anjos` `ebdc5f7` (**novo**: troque o `rev` do `[patch.crates-io]`). Sem quebra de API, salvo o `AiText` montado campo por campo (abaixo).

- `CommandDialogPopup::height`: altura fixa, com o painel no meio e o rodapé no pé, para passos que trocam só as linhas. Numa janela baixa, ela cede.
- `Command::start_addon` troca o ícone do campo, e `Command::start_button` (também no `Autocomplete`) faz dele um botão, como a seta de voltar, sem tirar o foco do campo.
- `CommandFooter` cresce com o que há nele, e a lista cede o espaço. `CommandFooter::action` recebe um botão pequeno sem aumentar o rodapé.
- `Command` e `Autocomplete`: acima de 40 linhas, só as que aparecem são montadas. Com mil itens, andar com as setas custa ~0,5 ms por quadro, onde eram 7,5; o que ainda cresce com o total é a busca. No popup do `Autocomplete`, cada linha é montada uma vez para dar a largura, só ao abrir, e outra busca não a mede de novo. Outra busca começa do alto; com a mesma, linhas que entram ou saem não mexem no que está à vista.
- `Command` e `Autocomplete`: quando a lista muda, o destaque posto pela pessoa segue o item, e um clique só vale se a linha é a mesma em que o botão desceu. Antes, Enter ou o clique podiam escolher o item que tomou o lugar.
- `Command::max_length` e `Autocomplete::max_length`: o limite de letras do campo; do que foi digitado ou colado, entra só o que cabe, e o que já estava não é cortado (GPUI novo; no oficial, cortar recomeça o desfazer). Vale também com uma validação própria do campo e com teclados que compõem o texto (japonês, chinês), mesmo saindo do campo no meio da palavra.
- `Command` e `Autocomplete`: `on_select` e `on_value_change` podem mudar o próprio estado (limpar o campo, por exemplo), o que antes derrubava o app, e guardá-lo não o prende mais na memória.
- `Command` e `Autocomplete`: o leitor de tela ouve a linha destacada enquanto se anda pela lista, como no `Combobox`.
- `MenuItem`, `MenuCheckboxItem` e `MenuRadioItem`: `description`, uma segunda linha menor, lida depois do nome; os dois últimos também ganham `icon`.
- `ModelSelector::providers`: em vez do menu, um popup com os provedores (`ModelProvider`, com o logo do app), busca em todos, `favorites` com estrela, Ctrl/⌘+1 a 9, "mostrar mais" para os modelos `secondary`, o esforço ao lado e a velocidade (`speed`) no pé. Nada se mexe com ele aberto: o que um modelo não tem fica apagado no lugar, e o popup não acompanha a largura do botão. `compact` deixa só o logo no botão. Sem `providers`, tudo continua como era.
- `AiText`: os textos do seletor de modelos (`search_models`, `favorites`, `speed`...). Quem monta o `AiText` campo por campo, sem `..AiText::default()`, precisa dos novos.
- `Toggle`, `ToggleGroup` e `SegmentedControl`: o leitor de tela ouve o texto do item. Antes, sem `accessibility_label`, ouvia só "botão".
- `Radio::note`: um texto menor ao lado do nome, na mesma linha.
- `ToggleGroupItem::child`: outro elemento no item, como um logo.
- `Progress::value_text`: o que o leitor de tela ouve no lugar da porcentagem ("45%, faltam 2 min").
- Medida nova: `tools/dev.ps1 bench-command`.

## v0.15.18 — 2026-12-31

GPUI: oficial 0.3.0, GPUI Kit 1.2.0; `gpui-anjos` `76b4022` (**novo**: troque o `rev` do `[patch.crates-io]`). Sem quebra de API.

- `Alert`: o aviso do coss ui, com as variantes `Default`, `Error`, `Info`, `Success` e `Warning`, ícone, título, texto (`AlertDescription`) e botões. O leitor de tela lê o título e o texto juntos quando ele aparece, sem mudar o foco.
- `Button`: o leitor de tela ouve o texto do botão. Antes, sem `accessibility_label`, ouvia só "botão". Com outro componente dentro, o nome junta o texto do botão e os textos acessíveis dele.
- `Progress::indeterminate_motion`: sem valor, um trecho desliza pelo trilho em vez de só o trilho vazio, e vira a barra quando o valor chega. `indeterminate_text` troca o texto lido sem valor.
- `ScrollArea::variable_list`: as linhas fora da tela são medidas com a janela parada, e não mais disputando com uma resposta chegando ou uma animação. Acima de 2.000 linhas, as que ainda não apareceram ficam com a altura média: com 100 mil, o app parado não desenha mais nada (eram ~240 quadros por segundo).
- Numa lista de alturas variáveis, arrastar a barra até o fim mostra sempre a última linha (GPUI novo), e mudar a largura enquanto as linhas são medidas não interrompe a medição.
- Mudar a largura de uma lista de alturas variáveis não depende mais do total de linhas (GPUI novo). Medida nova: `tools/dev.ps1 bench-list`.

## v0.15.17 — 2026-12-31

GPUI: oficial 0.3.0, GPUI Kit 1.2.0; `gpui-anjos` `73c5185` (**novo**: troque o `rev` do `[patch.crates-io]`). Sem quebra de API.

- Uma barra de título dentro de uma view em cache (`Entity::cached`) continua arrastando a janela, e os botões dela continuam valendo, quando a view é reaproveitada. O GPUI oficial tem o mesmo defeito.
- Uma view em cache dentro de outra: desenhar a de fora sem cache, depois de alguns quadros em que ela foi reaproveitada, não derruba mais o app ("range end index out of range") nem repete pedaços de outra view.

## v0.15.16 — 2026-12-31

GPUI: oficial 0.3.0, GPUI Kit 1.2.0; `gpui-anjos` `a94c10b`, como na v0.15.15. Sem quebra de API.

- `TreeGrid` com muitas linhas: `TreeGridState`, guardado pelo app e passado em `TreeGrid::state`, recebe as linhas só quando elas mudam (`set_rows`, ou `update_row` para os textos de uma). Desenhar, rolar, andar com as setas e marcar uma folha não dependem mais do total: com 100 mil folhas, ~0,6 ms por quadro, onde eram 30 a 48. As mudanças da pessoa saem como `TreeGridEvent`. Medida nova: `tools/dev.ps1 bench-tree`.
- `TreeGrid`: abrir e fechar um ramo anima a altura, a opacidade e um deslize de 8 px, em 350 ms, com a seta girando junto; num ramo enorme só se move o que se vê, e com movimento reduzido nada anima. As linhas que saem ficam fora do foco e do leitor de tela.
- `TreeGrid::branch_bands` (ramos em faixas e linhas de borda a borda), `sticky_branches` (o ramo fica preso no alto enquanto o que há nele rola) e `info_selection` (as linhas escolhidas na cor `--info`).
- `TreeGrid`: das linhas com a mesma chave, só a primeira aparece (`TreeGridState::repeated_keys` diz quais se repetiram). Antes, um clique numa podia agir na outra.
- `TreeGrid`: fechar o ramo em que está a linha com o foco leva o foco ao ramo, e não à primeira linha.
- `Item::flush`: a linha que encosta nas bordas de um `FramePanel`, com o destaque e o anel de foco arredondados só nas pontas da lista.
- `MenuItem::detail`: um texto de apoio à direita que não é atalho, lido depois do nome.
- `ScrollArea` com `scroll_fade` num canto redondo: perto do fim da rolagem, o desbotado não passa mais da curva.

## v0.15.15 — 2026-12-31

GPUI: oficial 0.3.0, GPUI Kit 1.2.0; `gpui-anjos` `a94c10b`, como na v0.15.14. Sem quebra de API.

- `StreamingText::links`: trechos do texto que são botões no meio da frase, com o desenho do `Badge` secundário, e `active_link` para o de agora. Cada um sai inteiro, com a pontuação encostada nele, sem quebrar linha dentro e sem nada andar de lugar; vale também enquanto o texto chega. Tab na ordem do texto, Enter e Espaço. Com um leitor de tela, cada trecho é um botão com nome.
- `StreamingText::strong` (trechos em semibold) e `StreamingText::blocks` com `TextBlock`: títulos e itens de lista com recuo pendurado, com o papel de cada um para o leitor de tela.
- `StreamingText` com essas marcas mede só o parágrafo que cresce, e dele só o fim.
- `AgentQuestionsState` e `AgentQuestions::state`: as opções, o texto dos campos e a pergunta à vista ficam num estado do app. O cartão que sai da tela volta igual, sem animar; `focus_handle` diz à lista virtual que ele tem o foco.
- `Badge` clicável: o leitor de tela agora ouve o nome dele.
- `ScrollArea`: anda até o controle que o Tab alcança, como no navegador. Antes, o foco ia para fora da vista. Precisa do `Root` na raiz da janela, que o `kit::open_window` já põe. Numa lista virtual, só as linhas montadas recebem o foco.
- `StreamingText` em chinês e japonês: a última letra não desce mais de linha quando chega a pontuação dela.

## v0.15.14 — 2026-12-31

GPUI: oficial 0.3.0, GPUI Kit 1.2.0; `gpui-anjos` `a94c10b`, como na v0.15.13. Sem quebra de API.

- `Select` (novo): a lista abre por cima do gatilho, com a opção escolhida no lugar do texto, ou embaixo; grupos, ícones, descrição e várias escolhas. O teclado é o do padrão Select-Only Combobox do APG, com busca por digitação; o Esc fecha só a lista, não o `Dialog` em volta.
- `RadioGroup` e `Radio` (novos): uma parada só do Tab, com setas que escolhem e dão a volta. `cards(true)` põe cada opção num cartão, `columns` em grade e `Radio::figure` uma figura em cima do nome.
- `TreeGrid`, `TreeColumn` e `TreeRow` (novos, extensão): árvore com colunas alinhadas, caixa de três estados, escolha com Shift, "expandir tudo", "selecionar tudo" e um menu por linha. Uma parada só do Tab, com o teclado do padrão Treegrid do APG. Os textos se trocam em `TreeLabels`.
- `Fieldset` e `FieldsetLegend` (novos).
- Documentação: os exemplos de Card (`p-card-1`) e Toolbar usam o `Select` de verdade.
- Ícones novos: `Layers`, `Zap`, `Cable`, `CodeXml`, `ListTree` e `ListCollapse`.
- `NumberField` (novo): campo numérico com botões de menos e de mais, limites, passo, rótulo que muda o valor ao ser arrastado e formato do número (`NumberFormat`, com `pt_br()`). Setas, Page Up/Down, Home e End pelo padrão Spinbutton do APG; o texto digitado vale no Enter e ao sair.
- Campos desabilitados (`Input`, `Textarea`, `Combobox`, `Composer`) com o GPUI oficial, sem o `gpui-anjos`: o texto não fica mais apagado duas vezes.
- `Dialog`, `AlertDialog` e `Drawer`: um clique numa parte vazia do popup dá o foco ao popup. Com um campo de texto focado, o clique deixava a janela sem foco, e o Esc não fechava mais.
- `DialogPopup::close_label`, `DrawerPopup::close_label` e `DialogPage::close_label`: o nome do botão de fechar para o leitor de tela (padrão "Close").

## v0.15.13 — 2026-12-30

GPUI: oficial 0.3.0, GPUI Kit 1.2.0; `gpui-anjos` `a94c10b` (**novo**: troque o `rev` do `[patch.crates-io]`). Sem quebra de API.

- Um botão, ou outro elemento com destaque, desenhado já embaixo do ponteiro parado não fica mais aceso depois que o ponteiro sai; e um que saiu de baixo dele volta a acender quando ele o alcança. O defeito é antigo no GPUI e ficou à vista na v0.15.12.
- **Componentes para agentes de IA, extensão nova** (módulo `ai`, grupo "AI Agents" na documentação): 33 páginas de componente e uma conversa inteira de exemplo, a página "AI Agent". Tudo montado com as peças que já existem; o app entrega o texto e o estado, e os componentes cuidam do desenho e do movimento.
  - Espera: `StatusSpinner` (o giro que se fecha num ✓ ou num ✕), `MatrixLoader` (grade de pontos com 7 padrões, ou um próprio), `Shimmer` (o brilho que corre no texto) e `ThinkingStates` (o que o agente faz agora, com o tempo).
  - Pensar e trabalhar: `Reasoning` (abre enquanto o modelo pensa e fecha sozinho), `ChainOfThought`, `Trace` (a linha de cada passo, base das outras), `ToolCall`, `AgentPlan`, `AgentQueue`, `Subagent` e `Terminal` (com as cores da saída).
  - Responder: `StreamingText` (as palavras entram num passo constante), `Sources`, `InlineCitation`, `CodeBlock`, `Confirmation`, `Checkpoint`, `FileTree`, `TestResults` e `StackTrace`.
  - Perguntas: `AgentQuestions`. Uma ou várias, uma por vez, com setas entre elas, opções de escolha única ou múltipla e um campo para a resposta própria em cada uma. Nada é enviado antes do fim; respondidas, viram uma linha.
  - Resultado: `AnswerVersions` (gerar de novo sem perder a anterior, com setas entre as versões), `CodeDiff` (o que mudou num arquivo: a conta é da peça, com as linhas iguais dobradas, o pedaço trocado mais forte, aceitar ou rejeitar) e `ArtifactCard`, `ArtifactPanel` e `ArtifactSplit` (o documento que o agente criou, num painel ao lado da conversa).
  - Escrever ao agente: `Suggestions`, `ModelSelector` e `ContextUsage`, junto do `Composer`.
  - Voz no `Composer`: `ComposerVoice` põe na linha dos botões o ditado e a chamada com a conversa (não só com um bot). A onda se abre a partir do microfone, vira a espera e volta, e pode ser interrompida no meio. `LiveTranscript` escreve enquanto se fala: o palpite do modelo é mais claro, e numa correção só as palavras que mudaram entram de novo. `Composer::speech` mostra esse texto no próprio campo, e `ComposerState::insert_spoken` o põe no rascunho.
  - Legenda de uma chamada: `VoiceCaption`, em cima do `Composer`. Mostra uma frase do agente por vez, que se acende no passo da fala, sobre ondas que se mexem com a voz (coloridas na vez dele, neutras na da pessoa). Abre-se com a chamada e fecha-se com ela.
  - Voz fora dele: `DictationButton`, `VoiceCall` e `VoiceCallBar` (a chamada numa tela ou numa linha), `VoiceOrb`, `VoiceWave`, `VoiceSelector` (ouvir antes de escolher), `MicSelector` e `Transcript` (as palavras se acendem com o áudio). `VoiceLevel` leva o volume da thread do áudio para o desenho; gravar, tocar e transcrever é do app.
  - Rosto: `AgentBot`, um bot animado desenhado em código, com 10 humores, 9 formas (ou uma própria), olhos que seguem o ponteiro e uma volta quando se pede (`poke`).
  - Fluidez: linha nova, passo novo e pedido respondido deslizam em vez de saltar (`Appear`, `Trace::growing`); o movimento segue o relógio do monitor. Uma conversa com raciocínio, ferramentas, terminal e resposta ao mesmo tempo leva ~0,6 ms por quadro, e um terminal de 5 mil linhas, ~0,2 ms.
- `Collapsible`: a abertura segue o relógio do monitor (`frame_time`); pela hora de início do quadro, os passos saíam desiguais.
- `tools/dev.ps1 bench-ai` mede esses componentes (quadro inteiro, só CPU, atrasos e consumo no ritmo do monitor), e o passo `smooth` dos roteiros reprova trancos em qualquer quadro.
- `AiText`: os textos fixos das peças de agentes, os que aparecem e os que o leitor de tela ouve, trocados pelo app de uma vez com `cx.set_global(AiText { .. })`. O padrão é em inglês; os textos com número ou nome são funções, para o plural de cada língua.
- `Item::checked`: a opção escolhida entre várias, com a borda e o fundo do cartão de rádio do coss.
- `Item`: um texto comprido no `header` ou no `footer` quebra a linha; antes saía do cartão e levava os botões junto.
- Ícones novos: `Bookmark`, `Bot`, `Brain`, `Circle`, `CircleX`, `File`, `FlaskConical`, `Folder`, `Globe`, `ListChecks`, `ListTodo`, `Terminal`, `Wrench`, `MicOff`, `PhoneOff`, `Captions`, `AudioLines` e `Code`.
- `ComposerActionGroup::fill`: o grupo ocupa a largura que sobra (é onde o ditado troca de lugar com os botões).

## v0.15.12 — 2026-12-30

GPUI: oficial 0.3.0, GPUI Kit 1.2.0; `gpui-anjos` `76e2f43` (**novo**: troque o `rev` do `[patch.crates-io]`). Sem quebra de API.

- Clicar, focar e passar o mouse não refazem mais a janela inteira, só a view em que a peça está; as outras views em cache (`Entity::cached`) são reaproveitadas. Abrir a `RadialMenu`, escolher uma opção ou remover perdia um quadro a 240 Hz.
  - No GPUI: a troca de foco refaz só as views que mostram o foco, inclusive as que só perguntam por ele (`is_focused`, `contains_focused`, `focused`); o aperto e o soltar refazem a view do elemento, e nada se ele não tem estilo `active` nem clique; as dicas, a view do gatilho.
  - Nos componentes: `Button`, `RadialMenu`, `Menu`, `ContextMenu`, `SegmentedControl`, `ScrollArea`, `Tabs`, `FolderTabs`, `Switch`, `Slider`, `Textarea`, `Collapsible`, `HoverGroup`, `ThumbnailStrip`, o palco de mídia e o editor de fotos.
  - **Atenção em views em cache**: um clique ou uma troca de foco não esconde mais a falta de um `cx.notify()`. Uma view que lê uma entidade de outra precisa observá-la (`cx.observe`). Os componentes que recebem um estado do app (`DataTable`, `SortableList`, `Composer`, `Combobox`, `Autocomplete`, `Resizable`, `PhotoEditor`, `ChatHistoryView`) já o observam sozinhos.
  - Continuam refazendo a janela inteira: a troca entre teclado e mouse, um arraste com `on_drag` e abrir ou fechar a `Sidebar`.
- Leitor de tela: uma view em cache reaproveitada não some mais da árvore dele.

## v0.15.11 — 2026-12-30

GPUI: oficial 0.3.0, GPUI Kit 1.2.0; `gpui-anjos` `6e23cba`, como na v0.15.10. Sem quebra de API.

- `ActivityCalendar`: um ano de atividade, um quadradinho por dia, como o calendário de contribuições do GitHub. Recebe o ano e a lista de (`ChartDate`, quantidade); os nomes dos meses e dias, a legenda e a dica vêm do app. Cinco níveis de uma cor (`color`), por quartos do maior dia ou pelos cortes do app (`cuts`); semana a partir de domingo ou de segunda (`monday_first`); clique, teclado e leitor de tela. Enche a largura e, com menos de 8 px por dia, rola para os lados. O ano inteiro é um elemento só.
- `SplitBar`: a barra dividida de `RowCells::push_split` fora da tabela, com as mesmas `BarPart`, para um cartão. Altura ajustável (`height`).
- `DataTable::row_menu`: menu do botão direito na linha, que recebe o número dela e um `ContextMenu` vazio. Com o `multi_select`, a linha é selecionada antes de abrir, e se já estava entre as selecionadas todas continuam, também em cima da caixa. Abre com a tecla Menu e Shift+F10 na linha ativa; no cabeçalho, não. Se os dados mudam com ele aberto (`reload`, `set_len`), ele fecha. Exemplo "Row menu".
- Ícone `ClipboardPaste`.
- Documentação: um ponto e "New" no que chegou na versão, na lista de páginas e nas seções, e uma busca no alto da lista.

## v0.15.10 — 2026-12-30

GPUI: oficial 0.3.0, GPUI Kit 1.2.0; `gpui-anjos` `6e23cba`, como na v0.15.9. Sem quebra de API.

- `RadialMenu` customizável, sem mudar quem não pede nada:
  - `hole` (raio do vão do meio), `center_on` (onde fica o centro, também pelo teclado) e `show_caption` (tira o nome da opção apontada, menos do leitor de tela);
  - `remove_icon` e `remove_variant`: outro ícone e outras cores no botão do meio;
  - `style(RadialMenuStyle { .. })`: cantos, vãos, recuo, posição do conteúdo, ângulo inicial, tema só da roda, cores, borda, opacidade e desfoque do `translucent`, duração da entrada e distância da borda da janela. Um valor que não cabe vira o mais próximo que cabe.
- `RadialMenu` mais rápido e com o tempo de quadro mais constante: os contornos das fatias ficam guardados, e os ícones são preparados um por quadro antes da primeira abertura, que caiu de cerca de 3 ms para 0,7 ms. Medida nova: `tools/dev.ps1 bench-wheel`.
- `RadialMenu`: segurando perto da borda da janela, puxar para fora da roda também escolhe a opção daquele lado.
- `SortableList::group_menu`: menu do clique direito no título de um grupo, também pela tecla Menu e Shift+F10.
- `MenuRadioItem::swatch`: uma bolinha de cor antes do texto.
- Ícones `Palette`, `FolderInput`, `FolderOpen`, `FileDown`, `BookMarked`, `CopyCheck`, `Trash2` e `HardDrive`.
- `RadialMenu` com muitas opções: elas se afastam do centro, onde cada fatia é mais larga, até o conteúdo caber ou chegar à borda. Com 12, os ícones têm mais folga e menos nomes saem cortados. Rodas com até 6 nomes ou 8 ícones, no tamanho padrão, não mudam.
- `RadialMenu` só com ícones e com o botão de remover: o nome da opção apontada, que não cabia no meio, aparece num balão em cima da roda (embaixo ou ao lado, perto da borda da janela).

## v0.15.9 — 2026-12-30

GPUI: oficial 0.3.0, GPUI Kit 1.2.0; `gpui-anjos` `6e23cba`, como na v0.15.8. Sem quebra de API.

- `DataTable`, células com desenho: `RowCells::push_split` enche a célula com uma barra dividida em partes (`BarPart`: valor, cor e texto), e `push_share` põe uma barra fina de proporção embaixo de um número. O texto de cada parte fica claro ou escuro conforme a cor e some quando não cabe. O leitor de tela ouve o texto dado à barra dividida, e o número com a porcentagem na de proporção. Pintadas direto, só nas linhas à vista. Exemplo "Cell bars", com 100 mil linhas e ordenação.
- `DataTable`: rolando para os lados por milhares de colunas, os textos das que saíram da vista são descartados; antes, a memória só crescia. Outra cor no tema refaz as linhas à vista.

## v0.15.8 — 2026-12-30

GPUI: oficial 0.3.0, GPUI Kit 1.2.0; `gpui-anjos` `6e23cba`, como na v0.15.7. Só quebra quem monta um `Theme` campo a campo: preencha `series`.

- **`FanMenu`**: um botão redondo ("+") que se divide num leque de ações, como um líquido. As bolas saem uma depois da outra, presas por um pescoço que se rompe, e voltam juntas ao fechar; o "+" gira e vira "×". Usa os mesmos `RadialMenuItem` do `RadialMenu`. `side` diz para onde abrir, e perto da borda ele vira para onde cabe. Nome de cada ação no Tooltip, teclado e leitor de tela completos, movimento reduzido. Página "Fan Menu".
- **`LineChart`, `BarChart` e `PieChart`**: gráficos de linha, de barras e de pizza (ou rosca), com os mesmos eixos, grade, legenda, dica, teclado e leitor de tela. Na linha, o eixo X é de datas com o espaço proporcional ao tempo e cada série tem as próprias datas; o Y tem marcas redondas, com começo e fim que o app pode fixar; reta, curva ou degraus, com área e pontos opcionais. Barras lado a lado, empilhadas com o total na dica, deitadas, com valores negativos e com `on_click`. A legenda liga e desliga cada série, os rótulos nunca se encostam, e o app escreve os números e as datas (`format_value`, `format_date`). Funciona sem dado nenhum, com um ponto só e com valores iguais. A linha apontada, os pontos e a dica deslizam de um dado ao outro. Uma linha com milhares de pontos desenha só o que a tela mostra, e o ponteiro não refaz o traço: 4 × 5.000 pontos levam 0,3 ms por quadro (`tools/dev.ps1 bench-chart`); parado, não pede quadro. Página "Chart".
- `Theme::series`: seis cores para as séries de um gráfico, com o mesmo matiz no claro e no escuro. Quem monta um `Theme` campo a campo precisa preencher este também.

## v0.15.7 — 2026-12-30

GPUI: oficial 0.3.0, GPUI Kit 1.2.0; `gpui-anjos` `6e23cba`, como na v0.15.6. Sem quebra de API.

- **`RadialMenu`**: uma roda de opções em volta do ponteiro, como o seletor de armas de um jogo. Clicar abre e outro clique escolhe; ou segurar, apontar para o lado da opção e soltar. `on_remove` põe um botão de remover no meio (também pelo Delete). Perto da borda da janela a roda vai para dentro. Aceita ícone ou outro desenho (`child`), opção em uso (`selected`), só ícones, com o nome no meio (`show_labels(false)`), cada opção numa fatia solta (`separated`), fundo translúcido com desfoque (`translucent`), outro diâmetro (`size`) e o botão direito (`mouse_button`). Teclado e leitor de tela completos. Página "Radial Menu".
- `ContextMenu`: um gatilho fechado não pede mais um quadro a cada rolagem; numa lista com um menu por linha, eram muitos.

## v0.15.6 — 2026-12-30

GPUI: oficial 0.3.0, GPUI Kit 1.2.0; `gpui-anjos` `6e23cba`, como na v0.15.5. Sem quebra de API.

- **`FolderTabs` que se arrasta**: com `on_reorder`, as abas mudam de lugar com o mouse ou com Ctrl+Shift+Page Up/Down, como na `PageTabs`, também com larguras diferentes. Com `dnd`, a aba sai da faixa como um cartão e é solta em qualquer alvo do mesmo `Dnd` (`DraggedTab` diz qual é; `drag_item` muda o cartão, o dado e o id). Com `on_receive`, a faixa abre espaço para uma aba de outra `FolderTabs`, ou para outro item, e avisa a posição; `accept_with` escolhe o que entra. Nenhuma parada do Tab a mais. Com `on_reorder` ou `dnd`, a aba abre ao apertar; sem eles, nada muda. Remover ou desabilitar a aba no meio do arraste o cancela.
- `FolderTabs` e `PageTabs`: soltar uma aba arrastada não conta como clique em quem está em volta da faixa, e o Esc de outra janela não interfere.
- **`Combobox`**: porte completo do `ui/combobox.tsx`, com os 15 exemplos do site. O campo com a lista embaixo; várias escolhas em etiquetas (`multiple`); ou um botão que abre a lista com a busca dentro do popup, já no foco (`trigger`, com um `Button`, também num `Group` pelo `segment`, ou com o `SelectButton`). Grupos com título, item escolhido marcado, ícone, limpar, tamanhos, destaque automático e todo o teclado do Base UI. O leitor de tela ouve se a lista está aberta, o item destacado e os desabilitados. Página "Combobox".
- `Combobox`, extensões: `ComboboxItem::detail` põe um texto à direita do item (uma quantidade), e `footer` deixa uma faixa de botões fixa no fim do popup. `ComboboxState::cancel` fecha e desfaz o que mudou desde que abriu; `close` mantém.
- `SelectButton`: o botão com a aparência do gatilho de um Select (parte do `ui/select.tsx`).
- `Form`: porte do `ui/form.tsx`. Enviar confere os campos `required`, leva o foco ao primeiro vazio e só então chama `on_submit`. Por enquanto, confere o `Combobox`. Com um campo só, Enter envia mesmo sem botão.
- `Button`: `full_width`, `justify_between`, `font_weight` e `icon_end_margin`. `Input`: `radius`.
- `Autocomplete`: o Tab não para mais nos botões de dentro do campo (setas e limpar), como no Base UI; a seta do teclado não perde mais o destaque com o ponteiro parado sobre a lista, e a lista cede o espaço de um `AutocompleteStatus` (os últimos itens ficavam cortados numa lista comprida).
- `DataTable`, tom por célula: `RowCells::push_toned(texto, CellTone)` pinta a célula inteira com `Success`, `Neutral` ou `Destructive`, ou com a hachura de `Void`, para a que não se aplica (o texto dela só vai para o leitor de tela). Hover, seleção, linha ativa, divisórias e desbotado continuam visíveis. Exemplo "Cell tones", uma tabela cruzada de 2.000 jogadores.
- `DataTable`: `TableColumn::text_center` centraliza o texto e o título, e `columns` põe várias colunas de uma vez.
- `DataTable` com milhares de colunas: o cabeçalho com gestos (ordenar, redimensionar, mover) monta só os títulos perto da vista, e uma linha nova ocupa muito menos memória. Antes, uma coluna ordenável bastava para montar todos a cada quadro. O Tab passa por todos os títulos e a tabela rola até cada um.
- `ScrollArea`: com o foco num controle dentro da área, as setas, Home, End e Page Up/Down são primeiro dele. Antes a área rolava e, numa `Toolbar`, a seta não ia ao próximo botão. As teclas que o controle não usa continuam rolando a área, pelo atalho que o app definiu.
- `Resizable`: cada divisória tem nome próprio para o leitor de tela, a orientação da linha e a ligação com o painel que ela controla, como no Window Splitter da W3C. O nome é o do painel antes dela, dado por `ResizablePanel::label`; sem ele, "Panel 1", "Panel 2" (antes todas eram "Resize"). O leitor de tela não lê mais o que está num painel recolhido a zero.
- `Menu` e `ContextMenu`: com `default_open(true)`, o menu nasce com o teclado (setas, Enter, Esc) e devolve o foco ao fechar. O leitor de tela lê o item destacado, e o primeiro item habilitado aparece mesmo no fim de uma lista comprida.
- `ContextMenu`: abre com a tecla Menu e com Shift+F10 quando o foco está dentro do gatilho, com o primeiro item destacado.

## v0.15.5 — 2026-12-29

GPUI: oficial 0.3.0, GPUI Kit 1.2.0; `gpui-anjos` `6e23cba`, como na v0.15.4. Sem quebra de API.

- `FolderTabs` e `PageTabs`: na ponta da rolagem, a seta some também sob o ponteiro, e a aba (ou o fechar) debaixo dela responde na hora. Antes ela ficava desligada ali até o ponteiro sair. Só um clique que continua uma série rápida na seta (até 300 ms depois do anterior) não passa para baixo.
- `FolderTabs::attached(Edges<bool>)`: os lados que encostam numa divisória, numa barra ou na janela ficam retos e sem linha, que é da vizinha. Com `Edges::all(true)`, as abas ocupam um painel inteiro, sem esconder bordas nem pintar por cima dos cantos.
- `FolderTabs` e `PageTabs`: em algumas posições, uma coluna de letra de uma aba escondida aparecia depois do fim da faixa.
- `PageTabs`, correções da auditoria: o clique e o hover vão junto com a aba que ainda desliza (antes caíam na vizinha, e o clique do meio fechava a errada); um clique num menu por cima da faixa não fecha mais a aba de baixo; uma aba sem fechar abre com o clique logo depois de a anterior fechar; a 112,5%, a seta não fica mais em cima do fechar no fim da rolagem; a aba nova aparece na hora também quando o app a escolhe um quadro depois de criá-la e quando é a primeira de uma faixa vazia; uma aba com dica tem a largura das outras também na faixa apertada.
- `Avatar::icon`: um ícone no lugar das iniciais, com metade do tamanho do avatar. Com `radius`, é o quadrado de cantos arredondados com ícone de um cartão de lista; as cores são as de `fallback_color` e `fallback_background`. Exemplo na página "Avatar" e nos cartões da "Sortable List".

## v0.15.4 — 2026-12-29

GPUI: oficial 0.3.0, GPUI Kit 1.2.0; `gpui-anjos` `6e23cba`, como na v0.15.3. Sem quebra de API.

- `PageTabs`: a seta de rolagem não aparece mais em cima do fechar da última aba quando não há mais abas à direita. O arredondamento das larguras (visto a 150%) somava até alguns pixels na faixa, e o clique caía na seta em vez de fechar.

## v0.15.3 — 2026-12-29

GPUI: oficial 0.3.0, GPUI Kit 1.2.0; `gpui-anjos` `6e23cba`, como na v0.15.2. Sem quebra de API.

- **`FolderTabs`, extensão nova**: abas em forma de pasta, com a aba ativa e o painel numa peça só. Quando as abas não cabem, a faixa rola para os lados sem barra: a borda desbota e uma seta aparece onde há mais, as duas seguindo a rolagem. Na ponta, a seta fica desligada até o ponteiro sair, para um clique a mais não abrir a aba de baixo. As setas do teclado abrem a aba e a deixam fora do desbotado (`activate_on_focus(false)` só move o foco). Na janela estreita, a aba ativa ou a do foco continua à vista. Três tamanhos, também por aba (`TabsTab::size`), `arrows(false)` para telas de toque, `separators`, `arrow_labels`. Usa as mesmas `TabsTab` e `TabsPanel` da `Tabs`. Página "Folder Tabs".
- **`PageTabs`, extensão nova**: as abas das páginas abertas de um app, como as de um navegador. Só a faixa, reta dos lados para encostar numa barra lateral; a aba ativa se junta à página que o app desenha embaixo. Fechar (o botão, o clique do meio ou Delete), "+" sempre à vista, arrastar para mudar de lugar (ou Ctrl+Shift+Page Up/Down), marca de não salva, nome comprido com reticências e a mesma rolagem da `FolderTabs`. Uma aba nova aparece pronta na hora, sem animação. As abas dividem a largura entre `min_width` e `max_width`, e fechar várias seguidas não tira o fechar de baixo do ponteiro. Página "Page Tabs".
- `Tabs`: o leitor de tela anuncia o texto da aba quando ela não tem `accessibility_label`.

## v0.15.2 — 2026-12-29

GPUI: oficial 0.3.0, GPUI Kit 1.2.0; `gpui-anjos` `6e23cba`. Sem quebra de API. Quem usa o recurso `gpui-anjos` troca o `rev` dos seis pacotes no `[patch.crates-io]` pelo do README.

- **`DataTable`, extensão nova**: a Table para milhões de linhas. Só as linhas à vista existem: o texto de cada uma é pedido quando ela entra na tela e esquecido quando sai. Linha ativa, teclado, caixas de seleção com Shift e Ctrl+A, seleção de várias linhas pelo clique com Ctrl e Shift ou pelas setas (`multi_select`), e avisos só com o número da linha. As colunas podem ordenar, mudar de largura e de lugar, rolar para os lados e ter uma linha entre elas, e as bordas podem desbotar onde ainda há o que rolar (`scroll_fade` em cima e embaixo, `scroll_fade_x` nos lados), cada coisa ligada à parte. A barra de rolagem tem 4 px de folga dos dois lados. O leitor de tela recebe o texto das linhas à vista. Página "Data Table".
- **`Resizable`, extensão nova**: painéis lado a lado ou um sobre o outro com uma divisória que se arrasta. Cada painel tem tamanho em px (que fica quando a janela muda) ou uma parte do que sobra, com mínimo, máximo e recolher (`collapsible`). Esc desfaz o arraste, dois cliques voltam ao começo, e o teclado faz tudo. `on_change` entrega o arranjo para guardar. Grupos podem ficar um dentro do outro. Página "Resizable".
- **Sidebar que abre e recolhe**: porte do `SidebarProvider`, `Sidebar`, `SidebarHeader`, `SidebarContent`, `SidebarFooter`, `SidebarSeparator`, `SidebarTrigger` e `SidebarInset`. Aberta, ícone e texto; recolhida, uma faixa de ícones de 48 px (`SidebarCollapsible::Icon`) ou fora da vista, à esquerda ou à direita, com o botão ou Ctrl+B. O `SidebarHandle` guarda o estado. O `SidebarMenuButton` ganha `tooltip` (o nome ao lado, só recolhida), `leading` e `content` (logo, avatar e duas linhas), e o `SidebarGroup`, os métodos de estilo. `Menu::full_width` para um gatilho na largura da coluna. Ícones `PanelLeft`, `LayoutGrid`, `Database`, `Users`, `Swords` e `Monitor`.
- **Table e Checkbox**: portes do coss ui, com todos os exemplos. `CardFrame::table` põe a tabela na moldura e `Badge::dot`, a bolinha de estado.
- **Arrastar e soltar (`dnd`), extensão nova**: o comportamento do dnd kit convertido para o GPUI. `Dnd` e `DndArea` com itens, alvos, itens de lista (`Dnd::sortable`), alça, cartão flutuante, sete formas de achar o alvo, limites de movimento, rolagem automática perto das bordas, teclado, toque e avisos para leitor de tela. `SortableGroups` faz a conta de mover entre listas, grades e colunas. Funciona com o GPUI oficial. Página "Drag and Drop".
- **`SortableList`, extensão nova**: lista que se reordena arrastando, com ou sem grupos. O item anda dentro do grupo, para outro grupo ou para um vazio; o grupo anda pelo título, e um clique nele o abre ou fecha. Só as linhas à vista são montadas. Página "Sortable List".
- Mão aberta sobre o que se arrasta e fechada durante o arraste. No Windows, as duas vêm do `gpui-anjos`; com o GPUI oficial, aparece a mão de link.
- Ícone `GripVertical`.
- Correções: o Slider com o foco do teclado fica com as setas, Page Up/Down, Home e End também dentro de uma `ScrollArea`, que antes rolava no lugar; a dica (`Tooltip`) aparece e some sem fade com movimento reduzido.
- Ferramentas: o `tools/dev.ps1 full` passa de 4 a 5 minutos para cerca de 30 s, com as mesmas verificações. As etapas independentes rodam juntas, cada comparação monta só o exemplo medido e uma mudança refaz só as páginas que a usam. `deliver` e `release` não aprovam mais um código sem os testes, e editar durante a rodada reprova. Passo `until TIPO` nos roteiros.

## v0.15.1 — 2026-12-28

GPUI: oficial 0.3.0, GPUI Kit 1.2.0; `gpui-anjos` `2082f50`, como na v0.15.0. Sem quebra de API.

- **Rolagem suave da roda também no GPUI oficial.** Sem o recurso `gpui-anjos`, a `ScrollArea` (e as listas, menus e conversas sobre ela) anima cada clique da roda com a curva do Chrome, em vez de pular. O touchpad continua direto, e nada anima com `App::reduce_motion`. Com o recurso, nada muda.
- `SmoothWheel`: a mesma animação para uma área com rolagem do próprio app.

## v0.15.0 — 2026-12-28

GPUI: oficial 0.3.0, GPUI Kit 1.2.0; `gpui-anjos` `2082f50` (branch `gpui-0.3`).

- **GPUI 0.3.0 e GPUI Kit 1.2.0.** Quebra para quem usa: `coss_gpui::kit::open_window` devolve uma `Task` (acrescente `.detach_and_log_err(cx)`, com `use coss_gpui::kit::*`), e o bloco do `gpui-anjos` tem pacotes e nomes novos, com o commit fixado (veja o README). O branch `main` do fork continua servindo até a v0.14.1.
- **O `gpui-anjos` passa a ser opcional.** O crate compila com o GPUI oficial, sem `[patch.crates-io]`. Quem quer o desfoque, a rolagem suave, o vídeo direto na placa e a paridade com o site liga o recurso `gpui-anjos` e mantém o bloco do README. Quebra para quem já usa: acrescente `features = ["gpui-anjos"]` na dependência; sem isso, `font_variations()` e `VideoFrame::Gpu` não existem.
- Quebra de API: o `PopupReference` passa a ser o do coss-gpui. Troque `coss_gpui::kit::base::PopupReference` por `coss_gpui::PopupReference`.
- Popover, Menu e Tooltip usam um popup próprio (`src/base_popup.rs`), nos dois casos: a margem de 5 px, o posicionamento contra outro elemento, a roda que passa pela dica e o gatilho no clique não dependem mais do fork.

## v0.14.1 — 2026-12-28

GPUI: `gpui-anjos` `be67f29` (as mesmas correções da v0.14.0, com avisos de licença nos arquivos). Sem quebra de API.

- O coss-gpui e o `gpui-anjos` passam a ser públicos. O histórico foi regravado para trocar o e-mail de autoria: os commits têm códigos novos, e quem fixava uma versão antiga precisa de `cargo update -p coss-gpui -p gpui-pre -p gpui-pre-windows -p gpui-base`.
- Avisos de terceiros (`THIRD_PARTY_NOTICES.md`), `CONTRIBUTING.md` e `SECURITY.md`. Os componentes não mudam.

## v0.14.0 — 2026-12-24

GPUI: `gpui-anjos` `a374983` (correção 47: quadro novo de vídeo sem redesenhar a janela; correção 48: foto no aviso do Windows).

- Quebra de API (do GPUI): `SystemNotification` ganha `image: Option<PathBuf>`, uma imagem local mostrada redonda ao lado do texto do aviso. Migração: acrescente `image: None` nos literais. Os componentes não mudam.

## v0.13.13 — 2026-12-24

GPUI: `gpui-anjos` `f09debd` (o mesmo da v0.13.12). Sem quebra de API; os endereços sem `https://` passam a ser links para quem já usa `on_link_click`.

- `ChatMessageText::on_link_click`: endereços sem esquema também são links (`www.exemplo.com`, `exemplo.com.br/x`, `youtu.be/x`); e-mails, nomes de arquivo e palavras coladas a um ponto não. O clique e o menu de contexto recebem sempre a URL com esquema (`link_url`, pública).
- `ChatMessage::surface`, `ChatHistory::over_image` e `ChatConversation::over_image` (extensões, desligadas por padrão): uma conversa sobre um papel de parede, com os balões opacos na mesma cor que têm sobre a superfície e as bordas sem desbotado.

## v0.13.12 — 2026-12-23

GPUI: `gpui-anjos` `f09debd` (correções 43 a 46: relógio do monitor na rolagem suave, a animação da roda que continua com linhas entrando acima, a linha cortada pelo alto que guarda o fim, `rows_at` e `rewrap` no campo de texto). Sem quebra de API.

- `Composer` (e `ChatComposer`): perto da largura em que o texto passa para a segunda linha, cada tecla trocava a forma do campo e a trocava de volta, e a conversa pulava 28 px por um quadro. A decisão agora conta as linhas como o campo as quebra, e a altura já sai certa no quadro da troca.
- `ChatHistory`: o primeiro giro da roda depois de abrir a conversa não é mais desfeito quando a página anterior chega, e as páginas seguintes não interrompem a rolagem em curso. `ChatScroll::rows_changed_above` avisa que as linhas entraram ou saíram acima, para quem monta a própria lista.
- `ChatHistory`: a linha cortada pelo alto que muda de altura (uma prévia que chega) cresce para fora da tela, sem empurrar o que se lê.
- Rolagem suave, ida ao fim e ida à citação andam no relógio do monitor: os passos variavam até 31% de um quadro para o outro a 240 Hz (o texto tremia) e agora 0,3%.
- Roteiros: `type-steady` e `roll-steady` conferem todo quadro desenhado (`probe::record_frames`), e o `roll-steady` cobra os 100 px de cada giro. Com `GATE_TRACE_FRAMES=1`, cada quadro sai no log.
- Testes `list_scroll` e `composer_wrap`.

## v0.13.11 — 2026-12-22

GPUI: `gpui-anjos` `16150e5` (correções 37 a 42: cache de layout entre quadros, imagens em texturas próprias, cadência do monitor, alturas que a lista não esquece). Sem quebra de API no coss-gpui; no fork, `ListState::measure_unmeasured_some` leva também um teto de tempo.

- `ItemList::known_heights` e `ScrollArea::known_heights`: quem já deu ao `ListState` a altura final das linhas (`reset_with_uniform_height`) diz isso à lista, e as linhas fora da tela não são mais montadas em segundo plano só para acertar a barra. Na lista de conversas do Zapzap isso ocupava 40% de cada quadro enquanto a conversa ao lado rolava, e pedia a foto de todas as conversas da conta.
- `ScrollArea` e `ChatHistory`: medir as linhas que faltam tem também um teto de tempo por quadro (0,8 ms), além das 8 linhas.
- `MediaImageCache`: cada foto é decodificada no tamanho da caixa em que ela aparece (`media_pixels`, até 25% de folga), e no máximo quatro de cada vez; antes, todas ficavam no maior lado possível. `media_pixels` é pública, para o app reduzir as imagens dele à mesma medida.
- `ScrollArea` nos dois eixos: a largura mínima de um texto solto é a da palavra mais larga, como no navegador.
- `ChatReplyPreview`: cancelar a resposta durante a entrada parte da opacidade daquele instante; antes ela ainda subia durante a saída (0,118 para 0,298 aos 80 ms).
- A vitrine e a bancada de conversa acompanham a cadência do monitor ao rolar sem foco. O relatório da bancada também conta os quadros acima de 4,17 ms (240 Hz).
- Comparação de pixels: depois de um clique, espera o mesmo tempo do hover que a captura de referência (a lista de reações só começa a abrir aos 300 ms).
- `Menu` com `open_on_hover`: apertar o gatilho antes de o hover abrir abre na hora, e segurar e soltar sobre um item o ativa. Um aperto até 500 ms depois de o hover abrir só fixa o menu; depois disso, fecha (`stickIfOpen` do Base UI). O fundo modal só existe com o menu aberto pelo aperto ou pelo teclado, e deixa o gatilho de fora.
- `Popover` com `open_on_hover`: aberto de início, pelo aperto ou fixado, o foco entra no popup e volta ao gatilho ao fechar; aberto pelo hover, o foco não muda. Vale a mesma regra dos 500 ms.
- Roteiros `popover-hover-default-open-focus`, `menu-hover-drag` e `menu-hover-press`.
- Lei do design (`design-rules.mjs`): uma caixa de layout sem fundo sobre um só de dois vizinhos não esconde mais o vão entre eles (13 px passavam). A caixa só é vizinha do que está na mesma camada, sem comparar a lista de trás com o painel de um modal. Nenhum achado novo nas páginas do coss; controles no `selftest.mjs`.

## v0.13.10 — 2026-12-21

GPUI: `gpui-anjos` `01dac43` (o mesmo da v0.13.9). Sem quebra de API.

- `ChatComposer`: menções. `triggers`, `popup`, `on_query_change` e `submit_on_empty_suggestions` repassam ao `Composer` os gatilhos, a lista de sugestões e o aviso da busca do `ChatDemoComposer`; sem eles, nada muda. Página Chat Composer com o exemplo Mentions.
- `ComposerState::query`: a busca ativa depois do gatilho (o `suggestions.query` do coss), para o app filtrar no próprio quadro. `ComposerState::dismiss_suggestions`: fecha a lista (o `dismissSuggestions`), para quem recebe o Esc antes do campo, como o `on_cancel` do `MediaComposer`.
- `ChatMessageText::mention_ranges` (extensão): o app diz onde as menções estão (faixas em bytes), para nomes com espaço; o mesmo peso médio de `mentions`, que não muda. Página Chat Text com o exemplo Mention ranges.
- Roteiros: o `ComposerItem` é medido (`composer-item`, valor 1 no destacado) e as menções do texto também (`chat-mention`); `chat-composer-mentions`, `chat-composer-mentions-click`, `chat-text-mentions` e `bar-composer-mentions`.
- `Item::context_menu`: o menu do clique direito na linha inteira (o `ContextMenu` portado em volta dela, sem mudar o desenho); aberto, a linha fica destacada, e o clique direito não a aciona. Página Item (a lista de conversas) e roteiro `item-context-menu`.
- `window_controls`: minimizar, maximizar e fechar voltam a responder dentro de uma barra de título que arrasta a janela (`WindowControlArea::Drag`): cada botão tampa (`occlude`) a área da barra atrás dele, que respondia ao Windows no lugar do botão.
- `Composer`: a lista de sugestões fica na largura da moldura inteira (o `w-(--anchor-width)` do coss); era 2 px mais estreita, medida por dentro da borda. Nova regra 12 dos contratos (`coss_gpui::contracts`) e a medida `composer-popup`.
- Portão sem janela (`headless`): um temporizador de horas criado pelo app não conta mais como "estourou o prazo" quando o roteiro acabou e a janela já fechou.
- `MediaComposer::controls`: área opcional de 56 px entre o palco e a legenda para os controles do item grande (o `ZoomControls`); sem a chamada, nada muda. O item deixa de encostar no campo.
- `media_stage::pan_zoom_natural`: como o `pan_zoom_wheel`, com o tamanho da mídia: menor que o palco, ela aparece no tamanho dela em vez de ampliada (`natural_scale`).
- `ThumbnailStrip`: a miniatura mostra o centro da imagem (uma foto em pé mostrava o alto).
- Contratos: regra 11, a mídia desenhada no palco (`id/picture`) tem a caixa que o `pan_zoom` deu e, no ajuste, fica a 16 px ou mais das bordas. O exemplo de uso do Media Stage, sem `aspect_ratio` no `img`, cortava a foto em pé; corrigido.

## v0.13.9 — 2026-12-14

- `MediaViewer::wheel_zoom(true)` e `media_stage::pan_zoom_wheel`: a roda do mouse (com ou sem Ctrl), a rolagem precisa com Ctrl e a pinça do trackpad ampliam a foto, a página e o vídeo ancoradas no cursor (um entalhe ou 60 px = um degrau de 1,25×, de 1× a 8×, os mesmos do `ZoomControls`) e emitem `ViewerIntent::Zoom`; ampliada, a mídia anda pelo arraste e pela rolagem precisa sem Ctrl. Sem a opção, nada muda. Funções `zoom_by` e `anchored_offset`.
- `MediaViewer`: o vídeo (placa de vídeo e CPU) respeita o zoom (antes fixo em 1×), pela roda e pelo teclado (`+`, `-`, `0`).
- Media Foundation: o `MFShutdown` (~200 ms medidos) saiu do `close` do player; roda numa thread própria 30 s depois do último player fechar (`PLATFORM_LINGER`). Fechar um vídeo tocando segura a interface ~2 ms (era ~200 ms). `media::mf::last_close` mede o fechamento.
- `media_stage::pan_zoom_fit` e o `aspect` do `pan_zoom_wheel`: com a proporção da mídia, a caixa é a da mídia encaixada e o arraste para na borda dela (antes, uma foto estreita ampliada saía do palco); o `MediaViewer` passa a proporção da foto carregada, da página e do quadro do vídeo. Frações de degrau (trackpad, pinça) se acumulam; o entalhe usa as linhas da roda do sistema (`wheel_lines_per_notch`); a âncora parte do deslocamento desenhado depois de o palco mudar de tamanho. `media::mf::shutdown_platform` desliga o Media Foundation na saída.
- Roteiros: `drag-part … y`, `anchor SEL PARTE FX FY`, `expect-anchor x|y`; `notch-part`, `pixels-part` e `pinch-part` ignoram as sondas que já mudavam sozinhas (um vídeo tocando).
- Roteiros: passos `notch-part`, `pixels-part`, `pinch-part`, `anchor`/`expect-anchor`; roteiros `viewer-wheel-zoom` e `viewer-video-zoom`.
- ContextMenu: porte de `apps/ui/registry/default/ui/context-menu.tsx` (as classes são as do `menu.tsx`; reusa o Menu) com o comportamento do `ContextMenu` do Base UI: abre no ponto do clique direito, embaixo e centrado com 4 px, fundo modal, teclado; página Context Menu com os 8 exemplos. Sem o toque longo e a tecla de menu.
- `ChatMessageText::selectable` (o comportamento do navegador sobre o `<p>` do `chat-message-text.tsx`, opcional): arraste, duplo clique na palavra, triplo no parágrafo, Shift+clique e Ctrl+C (Cmd+C), sempre em limites de grafema (emoji com ZWJ inteiro), pintada atrás das letras com a cor de seleção dos campos; nada muda de tamanho. O padrão não muda.
- `ChatMessageText::on_link_click` e `on_context_menu` (extensão): URLs http(s) viram links com o estilo de link do coss (sublinhado, `text-primary` no hover, a mão); clique sem arraste abre, arraste seleciona; `ChatTextTarget` diz o link e a seleção sob o ponteiro no clique direito.
- `ChatLinkPreview` (extensão, não existe no coss ui): cartão de prévia de link dentro do balão (miniatura 280 × 140, título, descrição, domínio), feito do `MediaFrame` e do bloco de texto do `ChatLocation`; `link_domain`.
- Roteiros: `right-click-part`, `double-click-part`, `triple-click-part` e `expect-clipboard` (só sem janela); o Menu mede o item destacado (`menu-highlight`). Página Chat Text.
- Revisão adversarial: a seleção recomeça quando o mesmo id recebe outro texto (linha reaproveitada da lista virtual); o link só abre num clique (o ponteiro não passou de 4 px, o limiar do Chrome), mesmo que o arraste volte ao ponto de partida ou a seleção esteja desligada; arrastar além do fim pega o último grafema; o duplo clique pega a palavra da letra apertada (não a vírgula depois dela); `on_context_menu` recebe um alvo vazio a cada clique direito fora do texto; a seleção é pintada por trás das letras sem cortar as corridas de fonte (o kerning mudava a largura em até 1,5 px); `link_domain` usa o analisador WHATWG (`url`): `\` e `usuário@` não enganam, IPv6 e punycode certos; `expect-clipboard` recusa a janela real e nunca imprime o conteúdo.
- `ChatHistory::jump_to`/`reveal`: uma janela de `around` sem a mensagem pedida (apagada depois de citada) não troca mais a lista nem a leva para longe do fim; roteiro `history-jump-deleted`.
- Roteiros: `expect-near` (distância do ponteiro) e `expect-inside` (dentro da janela); `context-menu-edge` (o menu vira para cima na borda da janela).
- Dependências diretas de `unicode-segmentation` e `url` (as mesmas que o GPUI já usa).
- `ContextMenu`: Enter e Espaço com o foco dentro do gatilho não abrem mais o menu (o gatilho do Base UI só abre pelo clique direito); o filho focado (uma foto, um botão) recebe a tecla. Roteiro `chat-text-menu`.
- Sem quebra de API (só acréscimos; o padrão de cada componente não muda).
- GPUI: fork `gpui-anjos` no commit `01dac43` (o mesmo da v0.13.8).

## v0.13.8 — 2026-12-12

- `DialogPage::action`: com o X, o cabeçalho começa a 8 px (era 10); medido na tela, a ação de 32 px fica no centro do ícone do X.
- Sem quebra de API.

## v0.13.7 — 2026-12-12

- `DialogPage::action`: com o X, a linha do título e da ação fica no centro dele (o cabeçalho começa a 10 px em vez de 24); antes, a ação ficava 16 px abaixo do X.
- GPUI `gpui-anjos` em `01dac43` (sem mudança). Sem quebra de API.

## v0.13.6 — 2026-12-12

- `DialogPopup::sidebar_width`: a largura da coluna do `DialogPopup::sidebar` (o `--sidebar-width` do coss; padrão 256 px). O padrão não muda.
- GPUI `gpui-anjos` em `01dac43` (sem mudança). Sem quebra de API.

## v0.13.5 — 2026-12-12

- Sidebar: porte do `SidebarGroup`, `SidebarMenu` e `SidebarMenuButton` (variante `default`, tamanhos `default`/`lg`/`sm`, `isActive`) de `apps/ui/registry/default/ui/sidebar.tsx`; exemplo "Menu" na página.
- `DialogPopup::sidebar` (extensão, não existe no coss ui; pedido do usuário para o modal de configurações do Zapzap): coluna da Sidebar (`bg-sidebar`, 256 px, `border-r`) à esquerda do popup, com o cabeçalho e o painel à direita sobre o fundo do popup e o rodapé embaixo das duas colunas; exemplo "In a Dialog" na página da Sidebar. O Dialog sem `sidebar` não muda.
- `DialogPage::action` (extensão `DialogNavigation`): uma peça à direita do título, no mesmo cabeçalho e antes do X (um campo de busca, um botão); exemplo "Header action".
- Ferramentas: `tools/dev.ps1` lê a saída do node como UTF-8 (chamado pelo bash, o "números" chegava com o acento trocado e o portão reprovava páginas aprovadas); teste de reutilização `tools/dev.ps1 reuse` no `quick` e no `full`; comparação RGBA (`tools/dev.ps1 exact`); `full -Recheck`; lote de pixels numa janela (`pixel-batch.mjs`).
- GPUI `gpui-anjos` em `01dac43` (sem mudança). Sem quebra de API.

## v0.13.4 — 2026-12-12

- Autocomplete (novo): porte do `apps/ui/registry/default/ui/autocomplete.tsx` com o comportamento do `Autocomplete` do Base UI 1.9 (filtro sem caixa e sem acentos, `autoHighlight`, `mode="both"`, `limit`, grupos, gatilho e limpar, busca assíncrona); página com os exemplos `p-autocomplete-1` a `p-autocomplete-14` (menos o formulário `p-autocomplete-13`).
- Command (novo): porte do `apps/ui/registry/default/ui/command.tsx`: a paleta de comandos (`CommandDialog`, `CommandDialogPopup` no alto da janela, `Command` com o campo, o painel com a lista e o `CommandFooter`, `CommandShortcut`); página com o `p-command-1` (⌘J/Ctrl+J).
- Ícone `ChevronsUpDown` (lucide 0.555).
- Peças internas para os dois: `Input` sem moldura, `SidePopup` na largura do campo, `DialogPopup` no alto (viewport do Command), `ScrollArea` com o espaço e a margem de cima da barra ajustáveis. Sem mudança de desenho nas peças existentes.
- Portão: a comparação numérica só conta o item preso à janela que entra pelo menos meio pixel na margem da captura (o GPUI arredonda a origem ao pixel).
- GPUI `gpui-anjos` em `01dac43` (sem mudança). Sem quebra de API.

## v0.13.3 — 2026-12-12

- `ItemList`: o foco que chega pelo Tab a uma linha fora da vista rola a lista até ela (`ScrollStrategy::Nearest` na uniforme, `scroll_to_reveal_item` na variável), como o navegador faz com o elemento focado. A lista uniforme sem `track_scroll` guarda a própria alça de rolagem (chave do `id`). Sem mudança de desenho nem de API.
- GPUI `gpui-anjos` em `01dac43` (sem mudança).

## v0.13.2 — 2026-12-12

- Portão sem janela, regra do texto equilibrado: o texto do modal é reconhecido pela ordem de desenho (depois do fundo do popup da camada da linha), não pelo recorte. A v0.13.1 descartava também o texto do próprio modal fora de área rolável (recorte da janela) e podia contar texto de trás com recorte pequeno sob o popup; os dois casos ganharam testes em `text_balance::tests`.
- GPUI `gpui-anjos` em `01dac43` (sem mudança).

## v0.13.1 — 2026-12-12

- Portão sem janela, regra do texto equilibrado (`text_balance`): numa linha dentro de um modal, só conta o texto do próprio modal (o recorte do glifo cabe no popup da camada da linha, `Part::layer`, como na regra do espaço da barra). Antes, com um Dialog ainda aparecendo (meio transparente), o texto da tela de trás que caía atrás de uma linha entrava na tinta dela e a regra reprovava uma linha centrada. Texto desalinhado do próprio modal continua reprovando (testes `text_balance::tests`).
- GPUI `gpui-anjos` em `01dac43` (sem mudança).

## v0.13.0 — 2026-12-12

- Componente novo `ChatPinnedMessage` (porte da barra da mensagem fixada de `chat-demo/chat-demo.tsx` do coss ui): `Button variant="ghost"` largo com o alfinete, o rótulo "Pinned message", o texto truncado e a seta (`h-auto gap-3 rounded-none border-border/60 border-x-0 border-y bg-muted/72 px-5 py-2.5`). API: `ChatPinnedMessage::new(id, texto)`, `.label(..)` (padrão "Pinned message"), `.accessibility_label(..)` (padrão "Jump to pinned message"), `.on_click(|window, cx| ..)`. Mede-se na sonda como parte interativa com a chave do `id` (tipo `pinned-message`), para `click-part <id>`. Na gaveta do demo do chat (cenário "Pinned message"), o clique destaca a mensagem fixada; roteiro `chat-demo-pinned-jump` (`COSS_DOCS_OPEN=chat-demo-pinned`).
- Componente novo `ChatForwardedLabel` (porte do "Forwarded" de `chat-demo/chat-demo-message.tsx`): `text-xs italic opacity-65`, no conteúdo do balão acima da citação. API: `ChatForwardedLabel::new(texto)` (o do coss é "Forwarded"; `Default` usa ele).
- `Button`: opções novas para o `className` dos portes, sem mudar o desenho padrão: `h_auto()`, `padding_x(..)`, `padding_y(..)`, `border_x_0()`, `border_color(..)`, `bg(..)` e `icon_color(..)`. Com `justify_start()`, o conteúdo ocupa a largura do botão (um filho `flex-1 min-w-0` trunca).
- `Drawer`: `not-dark:bg-clip-padding` portado como no Dialog (no claro, o fundo num filho dentro da borda, com o raio de dentro de cada canto; no escuro, no próprio popup). A borda translúcida mostra o véu por baixo, não o fundo da gaveta.
- Trava de origem (`tests/origin.rs`): um módulo de `src/chat/` pode portar uma peça de `registry/default/chat-demo/` citando o arquivo dela (que precisa existir no manifesto do coss).
- Página Chat: seção "Pinned and forwarded messages" e as duas peças no mapa de componentes; a barra fixada saiu do "Not ported".
- GPUI `gpui-anjos` em `01dac43` (sem mudança).

## v0.12.0 — 2026-12-12

A v0.12.0 preparada em 02/12 não chegou a ganhar tag; esta versão a inclui (as linhas depois da primeira lista).

- Componente novo `Dialog` (porte do `dialog.tsx` do coss ui): `DialogTrigger`, `DialogPopup`, `DialogHeader`, `DialogTitle`, `DialogDescription`, `DialogPanel` (rolagem com o degradê do `scrollFade`, cantos de baixo do popup quando é a última parte), `DialogFooter` (`default` e `bare`), `DialogClose`, `DialogHandle` (abrir e fechar por código, `DialogOpenChange` com o motivo), Dialogs aninhados. Estado e tempos compartilhados com o `Drawer`. `not-dark:bg-clip-padding` portado (no claro, o fundo num filho dentro da borda). Página "Dialog" com os exemplos do coss; números e pixels conferidos contra o site (a escala `scale-98` e a cor do botão durante a abertura ficam na base como `gpui`: o GPUI não escala elementos e esmaece por camada).
- Componente novo `AlertDialog` (porte do `alert-dialog.tsx`): as classes do Dialog; o clique fora não fecha e não há o X.
- Componente novo `Field` com `FieldLabel`, `FieldDescription` e `FieldError` (porte do `field.tsx`; módulo `form_field`).
- Extensão nova `DialogNavigation` com `DialogPage` (não existe no coss ui): páginas com voltar dentro do mesmo popup (dados da conversa → mídia; nova conversa → novo grupo), feita das peças do Dialog; o foco volta depois de a página nova ser desenhada. O botão de voltar (`icon-sm`, 28 px) alinhado ao título.
- Quebra de API: `probe::Part` ganha `layer` (a camada modal em que a parte foi desenhada: quantos popups modais vieram antes no quadro). Migração: em literais de `Part`, acrescente `layer: 0`.
- Regra do espaço da barra (`bar_space`): um quad desenhado em pedaços (miolo e tiras, com cantos ou borda) conta pela união dos recortes dos pedaços (a tira do popup de um Dialog sobre uma lista não é destaque de linha); com um modal aberto, só contam as áreas da camada do modal de cima ou acima dela (um menu aberto do Dialog continua conferido, mesmo fora do popup). O probe novo `modal-popup` marca o popup do Dialog e do Drawer.
- Regra nova do começo (`scroll_start`, com `script`): uma área com rolagem descansa no começo; conteúdo que chega não a leva para baixo sem um gesto. `ScrollArea::follows_content` marca as que acompanham o conteúdo (fim de conversa, cursor de campo).
- Regra nova do texto equilibrado (`text_balance`, com `headless`): reprova a coluna de texto cuja tinta fica colada em cima com um vazio embaixo (linha vazia ocupando lugar).
- Lei do design (`tools/parity/design-rules.mjs`): o contêiner de um item é o da mesma camada (não abriga o que foi pintado antes dele nem o que está numa superfície pintada depois, como um modal ou um menu); a caixa de layout (`painted::layout_box`) grava a camada modal (`m`).
- Comparador numérico: borda sem fundo com o fundo exatamente dentro dela (`bg-clip-padding`) conta como um elemento; glifo fora da margem da amostra entra se está numa linha que toca a amostra (resolveu achados antigos do Group e do Chat).
- Pixels: `inkdiff` espera a posição do exemplo no site antes de reposicionar a documentação e grava também o x (`COSS_DOCS_PLACE`); capturas em escala 2 fixa pelo `GPUI_WINDOWS_SCALE_FACTOR` (correção 36 do `gpui-anjos`), com qualquer escala de tela.
- `ScrollArea`: o degradê da rolagem segue o raio de cada canto.
- `ExpandableSearch` e `chat-search`: "Procurar em" com várias escolhas (`Filter::combine`, `Filter::Where`: tipos de mensagem somam entre si, marcas de conversa também, e os dois grupos se cruzam).
- GPUI `gpui-anjos` em `01dac43` (correção 36: escala fixa das janelas por `GPUI_WINDOWS_SCALE_FACTOR`).

- Extensão nova `ItemList` (não existe no coss ui; no coss a barra de rolagem fica por cima das linhas): a lista de linhas de um app de conversas numa `ScrollArea` virtual, com o espaçamento do `Sidebar` do coss (`p-2`, `gap-1`) e os lados deixando livre o espaço da barra (14 px = margem 4 + barra 6 + 4). `ItemList::uniform` (linhas da mesma altura, `track_scroll`) e `ItemList::variable` (`ListState`, alturas diferentes). Página "Item List".
- Quebra de API: `ConversationRow` vira builder (`ConversationRow::new(id, título).time(..).preview(..).status(..).item(avatar, muted)`), com título e descrição como qualquer elemento (texto destacado, por exemplo). Migração: troque a chamada antiga pelo builder.
- Quebra de API: `SearchResultList` usa o `ItemList` (o hover não entra mais 2 px na barra) e a `ConversationRow`; saem `SearchResultItem`, `.padding()` e `.gap()`; `SearchResultRow::result(item, selected)` recebe o `Item` da `ConversationRow`. Migração: monte a linha com `ConversationRow::new(id, HighlightedText::new(..))`.
- Regra do espaço da barra (`bar_space`, com `headless`): o executor de roteiros reprova, depois de todo passo, destaque, seleção ou foco que entre no espaço da barra de qualquer `ScrollArea` (o `ScrollArea` grava o probe `scroll-viewport`). Passo novo `bar-sweep [SEL]` (o ponteiro em cada linha, com as medidas). Roteiros `bar-*`.
- Regra anti duplicação de componente (`tools/gate/roles.mjs`, `tools/gate/roles.json`): cada papel tem um componente dono; montar à mão fora dele reprova, aqui e nos apps (`--app DIR --exceptions ARQ`). No `quick` e no `full`.
- A lista de canais da página "Search Results" usa a `ConversationRow`.
- `ScrollArea::variable_list` respeita o `content_padding` (no próprio `list` do GPUI, que o soma à altura do conteúdo).

## v0.11.0 — 2026-12-02

- Crate novo `chat-search` (no mesmo repositório e tag, sem GPUI): a busca de um app de conversas. Consulta por palavras com começo de palavra, sem acento e sem maiúsculas; filtros `Filter::Chats` (marcas, como não lidas), `Filter::Messages` (tipos: foto, vídeo, link, GIF, áudio, documento, figurinha, enquete, evento) e `Filter::Users` (nome de usuário exato, numa thread própria); seções Conversas, Contatos, Usuários e Mensagens; mensagens da mais nova para a mais antiga com teto (top-K) e poda por conversa; destaque e trecho; cancelamento por geração e lotes a cada 16 ms (`Searcher`, numa thread). `SearchResults` guarda o estado da tela sem interface: linhas achatadas para a lista virtual, seleção por alvo (um lote novo não troca o que Enter abre), ↑ ↓ Enter e tempos medidos. `SearchResults::apply` devolve o trecho de linhas que mudou (`RowsChange`, para `ListState::splice` sem a lista pular para o topo) e `select_target` seleciona pelo alvo (o clique). Os dados vêm pelo trait `SearchSource`: o padrão varre; uma fonte com índice responde `scan_matching` direto e confere o cancelamento enquanto varre; `username` diz a regra do nome de usuário (padrão: a do WhatsApp). Palavras sem acento casam também com acentos decompostos (letra + marca combinante); palavra da consulta que é começo de outra não pede nada a mais ("joão j" ainda acha "João Silva").
- Extensão nova `SearchResultList` com `SearchResultItem`, `HighlightedText` e `SearchResultRow` (não existe no coss ui: o `Command` do coss é um popup de Autocomplete com itens de uma linha e filtro próprio): os resultados numa `ScrollArea` virtual de altura variável, feitos de `SidebarGroupLabel`, `Item`, `Spinner` e `Empty`; `busy(bool)` expõe a medida `search-list` (1 enquanto a consulta roda) para os roteiros. Página "Search Results" (a mesma busca com outros dados) e três roteiros no portão.
- Quebra de API: `ExpandableSearch` troca a seleção múltipla do menu "Procurar em" (`selected_filters`) por um filtro só (`filter()`, `set_filter`), mostrado como ficha (`Badge` com X) dentro do campo; Backspace no campo vazio tira o filtro. `SearchHost::search_key` recebe ↑, ↓ e Enter do campo (`SearchKey`); Esc fecha e limpa; fechar devolve o foco a quem o tinha ao abrir. Migração: leia `filter()` no lugar de `selected_filters()`.
- `ChatHistory::new_at(fonte, chave)`: abre a conversa já numa mensagem (mesmo milhares acima do fim), centrada e destacada, sem carregar o fim antes; `reveal(chave)`: o mesmo salto sem animação numa conversa aberta; `highlighted()`.
- `SidebarGroupLabel` (o `SidebarGroupLabel` do coss).
- Mantém o GPUI `gpui-anjos` em `872c9db`.

## v0.10.0 — 2026-12-02

- Quebra de API (do GPUI): `PathPromptOptions` ganha `filters: Vec<PathPromptFilter>` (correção 35 do `gpui-anjos`: o seletor de arquivos do Windows com tipos, como "Fotos e vídeos"). Migração: acrescente `filters: Vec::new()` nos literais.
- Extensão nova `ChatAlbum` (não existe no coss ui): fotos e vídeos enviados juntos numa grade dentro do balão (duas lado a lado, três com a primeira em cima, quatro ou mais em 2 × 2 com "+N"), feita de `ChatImage` e `ChatVideo` com o véu do `Drawer` e um `Badge`. Página "Chat Album" e roteiro no portão; a regra 10 dos contratos trata a grade como uma mídia só.
- Extensão nova `PhotoEditor` com `PhotoEditorState` (não existe no coss ui): girar de 90 em 90 graus, cortar livre ou em proporções prontas (Original, 1:1, 4:3, 3:4, 16:9, 9:16), desfazer e restaurar, com teclado (R, Shift+R, setas, Ctrl+Z, Enter, Esc). Devolve a edição; `media::edit::apply` gera a imagem nova sem tocar no original. Página "Photo Editor" e roteiro que confere o giro e o corte pelo tamanho gerado.
- Extensão nova `MediaComposer` (não existe no coss ui): a prévia antes de enviar fotos e vídeos, com `MediaViewerHeader` sem avatar, `MediaStage`, `ChatComposer` da legenda e `ThumbnailStrip`; Esc, Alt+←/→ e Ctrl+E. Página "Media Composer" e roteiro.
- `ChatComposer::attach_menu(rótulo, itens)`: o mesmo clipe abrindo um `Menu` para cima com as escolhas.
- `ThumbnailStrip`: `on_remove` (botão X na miniatura escolhida) e `on_add` (botão com + depois da última).
- `ChatImage::frame` e `ChatVideo::frame` (caixa fixa) e `MediaCorners::Custom`; `MediaViewerHeader::no_avatar`; `drawer::backdrop_color`.
- `media::edit` (girar, cortar, proporções; sempre compilado) e `media::shell::video_info` (duração e tamanho de um vídeo pelo Shell do Windows).
- Ícones novos: Crop, RotateCcw, RotateCw, Undo2 e Images (lucide 0.555.0).
- Roteiros: passo `drop-part SEL A|B` (solta arquivos sobre uma parte).
- Fixa o GPUI `gpui-anjos` em `872c9db`.

## v0.9.0 — 2026-12-02

- Quebra de API: `ChatComposer` vira builder (`ChatComposer::new(id).input_label(..).placeholder(..).submit_label(..)`) e `render` passa a receber `(state, surface, window, cx, on_submit)`. Migração: troque o literal da struct pelo builder com os mesmos textos.
- `ChatComposer`: botão de anexo à esquerda (`attach(rótulo, ação)`, o `startAction` do ChatDemoComposer do coss, com dica), ação inicial própria (`start_action`), conteúdo acima do campo (`above`), aviso embaixo (`notice`), `disabled` e `allow_empty` (enviar só anexos). O campo é o `Composer` adaptativo do coss: 48 px com uma linha, cresce até 6 linhas (176 px) e depois rola.
- Extensão nova `ChatAttachmentTray` (não existe no coss ui): a bandeja dos documentos a enviar sobre `Frame`, `Item`, `Button`, `Tooltip` e `ScrollArea`, com título, descrição, remover um, cancelar todos e rolagem acima de 3 linhas. Página "Chat Attachments" e roteiro no portão.
- `chat_media::document_badge` e `document_kind`: o selo do tipo do documento (PDF, XLSX, ARQ...) usado pela bolha e pela bandeja.
- `FrameHeader::row()`: cabeçalho em linha com ação à direita, como o `p-frame-2` do coss.
- Roteiros: passo `expect-height SEL OP VALOR` (a altura da caixa de uma parte); o `reply-check` também afasta da borda de cima a mensagem alta cortada (o ponteiro ia ao meio dela, fora da área).
- Mantém o GPUI `gpui-anjos` em `4d66f2a`.

## v0.8.0 — 2026-12-02

- Quebra de API: `ViewerContent::Pdf { page }` passa a ser `Option<Arc<RenderImage>>` (`None` mostra o carregando enquanto a página desenha, sem esvaziar o palco). Migração: `page: Some(imagem)`.
- O `MediaViewer` vira composição de seis extensões novas, cada uma com página, estados e roteiro no portão: `MediaViewerHeader` (quem enviou, data, posição na galeria, ações e fechar; `height` ocupa a barra de título do app e `drag_region` arrasta a janela), `MediaStage` (palco e setas de anexo, com `media_stage::pan_zoom`), `MediaPlayerControls` (tocar, busca, mudo e volume), `ZoomControls` (−, porcentagem fixa em 64 px, +), `PageNavigator` (página anterior e próxima com "Página 3 de 120") e `ThumbnailStrip` (faixa que começa e termina na margem, rola em 200 ms com a curva `ease` e mantém a selecionada inteira).
- `MediaViewer`: layout estável. Cabeçalho, palco, setas, fechar, área de controles (sempre 56 px) e faixa ficam no mesmo lugar e tamanho para foto, vídeo, PDF, documento e música; o zoom saiu do cabeçalho para a área de controles. Novos `position(índice, total)` e `header_height`; textos novos `zoom_reset`, `position` e `page`; setas laterais trocam de anexo ("Anexo anterior"), ↑/↓ e Page Up/Down trocam de página.
- `Slider::hit_slop(px)`: variante de extensão (o controle do coss tem só os 4 px da trilha) que amplia a área de clique e arrasto acima e abaixo sem mudar o desenho; o player do visualizador usa 12 px.
- Roteiros: passos `pin SEL…`/`expect-pinned` (posição e tamanho iguais em ±0,5 px depois de trocas) e `origin-part SEL` (cliques relativos ao canto de uma parte, fora dela também).
- Fixa o GPUI `gpui-anjos` em `4d66f2a` (o mesmo da v0.7.4).

## v0.7.4 — 2026-12-02

- Componente novo `MediaViewer` (visualizador de mídia): foto, vídeo, PDF, música e outros arquivos, com zoom, faixa de miniaturas que acompanha a selecionada, teclado, download com progresso e erro com nova tentativa. Página e roteiros no portão.
- Motores de mídia opcionais em `coss_gpui::media`, cada um atrás de um recurso: `media-foundation` (vídeo e áudio do Windows desenhados direto na GPU pela textura externa do fork), `pdfium` (PDF pela DLL do PDFium carregada em tempo de execução; `tools/dev.ps1 pdfium` baixa a versão fixada), `wic` (HEIC/AVIF e fotos grandes reduzidas, orientação EXIF) e `shell` (miniatura do Windows e abrir no programa padrão com lista de extensões). Desligados, nada disso entra no binário.
- Sem quebra de API. Fixa o GPUI `gpui-anjos` em `4d66f2a`, com as correções 33 (textura externa no Windows) e 34 (vídeo não limitado em janela inativa).

## v0.7.3 — 2026-12-02

- O Menu mantém a rolagem com barra sobreposta e respeita a altura do conteúdo e a âncora do gatilho quando a janela limita o popup.
- O histórico virtual mede 256 px além da área visível ao montar as linhas. A medição incremental continua até estabilizar a barra.
- Sem quebra de API. Mantém o GPUI `1bc8141`.

## v0.7.2 — 2026-12-02

- Extensões reutilizáveis para clientes de conversa: busca expansível com filtros configuráveis, controles nativos de janela do Windows, linha de conversa sobre Item e barra de composição sobre Composer. O aplicativo fornece textos, dados e a ação de envio. Cada extensão tem exemplo e roteiro no portão por componente.
- Sem quebra de API. Mantém o GPUI `1bc8141`.

## v0.7.1 — 2026-12-02

Correções de porte acumuladas depois da 0.7.0, o teste de um componente
em menos de 1 minuto e a régua por ocorrência. Sem quebra de API. Fixa o
GPUI `gpui-anjos` em `1bc8141` (correção 32: o emoji COLRv1 não derruba
mais o app ao fechar).

- Ferramentas: `tools/dev.ps1 component NOME` testa um componente em
  segundos (Menu 2,5 s, ChatVoice 3,1 s, uma peça do Chat 37 s, com a
  compilação aquecida): compila uma vez, compara só a página dele (um tipo:
  só os trechos em que a peça aparece no site), roda os roteiros e testes
  dele (extensão: os contratos) e mostra cada diferença com a causa
  candidata no código e o comando que repete o exemplo. A régua (comparador,
  referências, base) não mudou; o comparador só aceita vários trechos
  (`--region A,B`), o binário já compilado e grava os achados em JSON.
- GPUI (`gpui-anjos` 7f2b95e, correção 32): o app que desenhou um emoji
  COLRv1 não termina mais com 0xC000000D (-1073741811) ao fechar a janela;
  o pintor Direct2D do emoji não é mais destruído depois que o Windows
  desmontou o pool de threads. Portão: a falha de foco de um gesto da
  referência vira ocorrência da base (`foco`), não falha de execução.
- Ferramentas: `probe::layout_box` (`painted::layout_box`) marca na cena a
  borda transparente e o contêiner de layout sem fundo (o Item declara a
  borda de 1 px); a lei do design mede o recuo contra eles. Comparação
  numérica: o exemplo fica na mesma altura da janela que no site e o resto da
  página não pinta; a sonda mede o `::before` pela largura calculada, a caixa
  depois do gesto e as animações que nascem depois (atraso de hover), com as
  amostras lidas numa avaliação só; cor de grupo de opacidade, degradê com
  parada sólida e caixas giradas.
- Button desabilitado sem fundo (ghost, link): sem o quad opaco da borda
  transparente e com o ícone na alfa certa sobre o que estiver atrás (o
  InputGroup desabilitado). ScrollArea: a barra só aparece na rolagem do
  usuário (roda, ponteiro, teclado, arrasto), não quando o programa rola ou o
  conteúdo troca, como no Base UI. ChatReplyPreview: o desbotado de trás é
  uma caixa só com o degradê nos 4rem de cima.
- Collapsible (e o "Show more" do ChatCollapsibleMessage): a altura do painel
  começa a animar um quadro depois do clique, ao abrir e ao fechar, como o
  `data-starting-style`/`data-ending-style` do Base UI.
- Reflexo de 1 px (`before:shadow-[0_±1px_…]`) portado literalmente
  (`style::reflection`: caixa `inset-0` sem fundo, raio `r − 1`, sombra
  externa sem desfoque recortada pelo GPUI) em Button, Toggle, campos,
  GroupText, Empty, Drawer, popups e polegar do Slider: a lua afina nos
  cantos como no Chrome. No Group, o `::before` vai meio pixel além do lado
  encostado; grupo vertical sem reflexo no escuro, como no site.
  GroupText com `label`: clicar em qualquer ponto (padding incluído) foca o
  campo, como o `<label>`.
- Menu: os atalhos (⌘, ⇧, ⌫) na Cambria Math, como no Kbd; apertar no
  gatilho, arrastar até um item e soltar (depois de 200 ms) o ativa, e soltar
  fora fecha o menu. Popover: aberto de início (`default_open`), o foco vai ao
  primeiro focável. Drawer: ícone Pencil no item Edit do menu responsivo.
  Campos: a `shadow-xs` some no foco com deslocamento e desfoque caindo
  junto da opacidade.
- Chat: o texto das mensagens (`leading-[1.55]`) com a linha de base onde
  o Chrome a põe (~1 px acima); as mensagens do hero focáveis
  (`tabIndex={-1}`) com o anel de foco; iniciais dos avatares do cabeçalho
  do grupo em 10 px. ChatReplyPreview: as opacidades de entrada e saída em
  `ease-out`, como no site. Empty: o título na linha de base do Chrome.
- Ferramentas: `painted::Prim::Path` passa a ter caixa, máscara e cor (a
  cena grava os caminhos; antes só contava); comparação numérica reprova
  animação ausente, compara os caminhos do Empty e todas as peças de um
  quad que entra na amostra; pista de pixels compara menus, popovers,
  tooltips e gavetas abertos, halos de sombra fora do exemplo e zonas de
  `backdrop-filter` (imagens do site regravadas); lei do design aceita o
  raio do anel e o raio concêntrico ao pai.

## v0.7.0 — 2026-12-01

Comparação numérica com o site do coss no portão, pista de pixels restrita,
lei do design para telas próprias e as correções de porte que elas acharam.
**Quebra**: sai `script::suite_listing` (ver abaixo), por isso 0.7. Fixa o
GPUI `gpui-anjos` em `a1766ce`.

- Button: `transition-shadow` ao apertar (`:active` e `data-pressed`, as
  listas de sombra interpoladas em 150 ms); reflexo white/2% no escuro
  enquanto apertado (Outline e DestructiveOutline); `Button::min_w`;
  desabilitado sem fundo não pinta quad.
- Group: separador em duas camadas (`::before` input/32 → input/64 ao lado
  de um botão com hover ou apertado); `GroupText::label`. Toggle: `:active`
  com `transition-shadow`, `shadow-xs` sob o anel de foco e nos itens de
  grupo vertical, anel do item na caixa da borda. Toggle Group: o hover do
  vizinho acende o separador.
- Input, Input Group, Textarea, Composer: o anel de foco entra com a
  opacidade crescendo junto da largura, como o `transition-shadow`.
- Kbd: ⌘ ⌃ ⇧ caem na Cambria Math, como no Chrome no Windows (antes, Segoe
  UI Symbol, mais estreita). Switch: trilho desabilitado translúcido, certo
  sobre qualquer fundo.
- Menu: o gatilho abre ao apertar o botão do mouse (`Menu.Trigger`).
  Popover: ao abrir, o foco vai ao primeiro elemento focável (`initialFocus`).
- Segmented Control: contorno de foco com o `outline-offset` do navegador
  (1 px afastado nos links da navegação) e raio crescido junto.
  ChatReplyPreview: canto do lado da mensagem com 8 px (`rounded-*-md`).
- Documentação: Scroll Area "Both Scrollbars" em 16/24; gatilho do
  Collapsible na caixa de linha do corpo; aviso do exemplo de emoji do
  Composer sem `min-h-5`; botão "Finish loading preview" na largura da coluna.
- Ferramentas: comparação numérica fatiada (o maior roteiro do Chat caiu de
  ~138 s para ~13 s) e várias correções de medida (linha pela faixa, fundo
  translúcido composto sobre a caixa de trás, emoji, ícones e glifos de alfa
  0, recorte por `overflow`, `FocusGuard` do Base UI, itens `fixed`);
  `kind` na base (não portado ou gpui); pista de pixels restrita ao que os
  números não pegam, contra imagens guardadas do site (`tools/parity/pixels`,
  `inkdiff.mjs --store/--stored`); lei do design do coss para telas próprias
  (`tools/parity/design-rules.mjs`, `tools/parity/design.mjs`); passo de
  roteiro `scene NOME janela`.
- Button: o foco do teclado mantém as sombras do botão (`inset-shadow` e
  `shadow-xs`) junto do anel, como a `box-shadow` do CSS; antes o anel as
  trocava. Variante `destructive-outline` no tema escuro: hover e apertado
  ficam com o fundo `input/32` (o `dark:` vence o `hover:bg-destructive/4`).
- Spinner: 24 px por padrão, o tamanho do `Loader2Icon` do coss sem classe
  (era 16); o `size-4` vem do contexto (Button e InputGroup já passam o
  tamanho; os spinners do ChatHistory e da mídia do chat ficam em 16).
- Documentação: Frame (exemplos `w-full` com a largura do conteúdo, 686 px,
  não 276) e Switch "Card Style" (descrição com o peso do Label, 500).
- Ferramentas: comparação numérica com o site do coss, componente contra
  componente (`tools/dev.ps1 numbers`, `tools/parity/numbers*.mjs`): caixas,
  cores, raios, bordas, sombras, tinta e centralização do texto e linha do
  tempo das animações com o relógio controlado nos dois lados; a cena do GPUI
  lida sem janela (`coss_gpui::painted`, laço sem janela sobre o
  `HeadlessAppContext`). Site do coss local (`tools/dev.ps1 site`), sem o
  coss.com. Erro de passo de roteiro passa a reprovar (`FALHOU`).
- Ferramentas: pixels contra o site em todas as páginas portadas com original
  (par de cada exemplo pelo `.mdx`, `tools/parity/pages.mjs`), no `full` só nas
  páginas que mudaram (`tools/gate/pixel-pages.mjs`; `-PixelsAll` compara
  todas; página sem base reprova); `tools/dev.ps1 coss` (fonte local do coss no
  commit do manifesto, com o registro), `new` (esqueleto de componente), `kit`
  (API do GPUI/Kit) e `crop` (recorte de captura).
- **Quebra**: sai `script::suite_listing` (e a variável `COSS_DOCS_LIST_SUITE`
  da documentação); os portões listam os roteiros pelo `gate.rs` de cada app.
  A próxima versão é 0.7.0.
- Ferramentas: ponto de entrada `tools/dev.ps1` (`quick`, `full`, `deliver`,
  `release`, com ajuda sem argumentos); o portão foi para `tools/gate/`
  (`gate.ps1`, `lib.ps1`, `select.mjs`, `map.json`, `pixels-baseline.json`);
  `tools/parity/extension-gate.ps1` só aponta o comando novo. Sai
  `tools/parity/compare-headless.mjs` (piloto da migração para sem janela).
- Skill `coss-parity` em 199 linhas, com os detalhes em `references/`.

## v0.6.0 — 2026-11-30

O portão de comportamento passa a rodar sem janela, com o relógio
simulado; a janela real fica só com os pixels. **Quebra a API do
`ScriptConfig`** (campo novo `headless`; quem monta com `..Default::default()`
não muda), por isso 0.6.

### Novo

- **`coss_gpui::headless`** (recurso `headless`): os roteiros num
  `TestAppContext` do GPUI, com o relógio simulado e o texto do DirectWrite,
  cada um numa linha de execução nova e vários ao mesmo tempo (`run`,
  `run_all`, `Host`, `Scenario`, `selection`, `write`).
- **`script::var`/`has_var`/`set_vars`**: a configuração de página do
  portão por linha de execução; **`script::PIXEL_STEPS`/`needs_window`**:
  os passos que só a janela real faz.
- **Portões** (`extension-gate.ps1`): sem janela para toda a lógica (o
  rápido, `-Changed`, só isso), janela para a tinta e a comparação de
  pixels com o site no completo (`inkdiff-baseline.json`);
  `compare-headless.mjs` compara os dois sistemas.
- Dependências otimizadas no perfil de desenvolvimento e de teste
  (`[profile.dev.package."*"] opt-level = 2`).

### Portão mais rápido, com as mesmas garantias

- **Esperas por condição**: a abertura espera a página parar de mudar (300
  ms sem mudança, não 1,5 s fixos); `refresh` espera o próximo quadro, não
  120 ms; `expect`/`expect-any` tentam a cada quadro até 500 ms; o
  `hover-all` espera a tela parar em vez de 250 ms por alvo.
- **`tools/parity/gate-lib.ps1`**: o executável copiado antes de rodar,
  roteiros em paralelo (até 4; os que medem animação sozinhos,
  `script::TIMED_STEPS`), o hash do código e o carimbo da última rodada.
  `extension-gate.ps1 -Changed` (só o que o diff afeta, mapa em
  `gate-map.json`, `gate-select.mjs`) e `-Release` (reaproveita a rodada
  completa se o código não mudou).
- **`clock::instant()` / `clock::since()`**: as animações e transições leem
  a hora daqui (na produção, `Instant::now()`; nada muda na tela); um teste
  sem janela põe o relógio simulado do GPUI (`clock::set_source`).
- `script::take_log`, `script::suite_listing`, `ScriptConfig::headless`,
  `probe::frame`.

## v0.5.0 — 2026-11-30

Responder volta ao desenho do coss: a mensagem levantada acima do
compositor, com a conversa desfocada atrás, o rótulo "Reply to" e o botão de
fechar, como na demonstração do site. Os dois bugs da camada foram
corrigidos dentro desse desenho. **Quebra a API** (por isso 0.5): sai a barra
no estilo do WhatsApp da v0.4.0, que mudava o desenho de uma peça do coss.

### Mudou (quebra)

- **`ChatReplyState`** levanta a mensagem de novo, como na v0.3.4:
  `bubble(&key)`, `start(key, first_in_group, cx) -> bool`, `cancel`,
  `sent`, `replying`, `focused`, `is_focused`, `is_lifted` e
  `ChatReplyState::preview(..)`, que devolve a `ChatReplyPreview`. Novo:
  `removed(&key, cx)` (a levantada apagada desce e some).
- Saíram **`ChatReplyBar`**, **`ChatQuote`** e
  **`ChatReplyReference::quote`**: a citação volta a ser a do coss (autor e
  texto), sem ícone nem miniatura.

### Novo

- **`ChatReplyPreview::attachment` e `::bare`** (extensão, como os do
  `ChatMessage`): a mensagem levantada desenha o mesmo corpo do balão do
  lugar, com o anexo (foto, vídeo, áudio, documento, localização) ou a
  figurinha solta. O corpo com anexo sai de uma função só
  (`chat_message::attachment_children`), usada pelos dois.
- **`ChatReplyPreview::source`**: a caixa do balão de origem, medida de novo
  ao sair (o `useLayoutEffect(…, [isPresent, target])` do original, que não
  estava portado): ao cancelar, a mensagem pousa exatamente no lugar.
- **`ChatHistory::cancel_jump`**: para a rolagem até uma citação e tira o
  destaque (o `cancelJumpRef.current?.()` do `onReply` do coss).
- Medidas: `reply-bubble` (a levantada), `bare` (o conteúdo solto) e o valor
  do `bubble` (1 levantado).
- **Portão**: `reply-check` compara a levantada com a do lugar (largura,
  altura, coluna e cada peça de dentro na mesma caixa relativa e com os
  mesmos cantos), confere que ela está de fato acima do compositor (16 px da
  borda de baixo, como no coss), acompanha a volta quadro a quadro (ela só
  se aproxima do lugar, e precisa ser vista voltando)
  (no último quadro ela está no lugar, e o balão do lugar aparece no mesmo
  quadro em que ela sai) e, com `send`, confere que a enviada cita. A suíte
  `reply-content` passa também pela figurinha solta.

### Corrigidos

- **Na conversa sem avatares, a mensagem levantada andava 36 px para a
  direita** e, ao cancelar, voltava para a esquerda: o `.tsx` reserva a
  coluna do avatar em toda recebida, mas o `ChatMessageLayout` só a tem com
  avatar. A camada segue a regra do layout.
- **O anexo não subia com a mensagem**: só o texto ia para a camada.
- **A volta ao cancelar usava a origem da entrada**: o balão que se mexeu
  enquanto ela estava levantada fazia a mensagem pousar fora do lugar.
- **Ao sair da pausa, a conversa não ia até a resposta enviada** (só ia ao
  fim se já estivesse colada nele; a enviada a afastava): desce depois, num
  momento qualquer. Agora como o `useLayoutEffect(…, [paused])` do coss: com
  `atBottom` vai ao fim; senão recalcula a posição (`updatePosition`).
- **Cancelar no meio da entrada** continuava subindo antes de voltar: a
  saída parte de onde a mensagem está.
- **Clicar dentro do balão levantado cancelava** (o clique passava para o
  fundo); o balão segura o ponteiro, como o `pointer-events-auto`.
- **A citação dentro da levantada continuava clicável**: desabilitada, como
  no coss (`disabled={!replyMessage || !onJump}`).
- **A figurinha solta ganhava fundo** enquanto levantada.
- **Apagar a levantada deixava a conversa inativa** para sempre;
  `start` com uma levantada ainda saindo começava com o estado da saída.
- **O botão de cancelar medido como quadrado**: as quinas da caixa mostravam
  o balão por trás e o `ink-center` acusava tinta fora do centro; a medida
  declara o botão redondo.
- GPUI do fork sem mudança (`gpui-anjos` em `a1766ce`, correção 31).

## v0.4.0 — 2026-11-30

Responder como o WhatsApp, a barra de rolagem que não muda com o ponteiro e
um portão que mede o que a pessoa vê com o ponteiro, ao responder e dentro
dos botões. **Quebra a API do `ChatReplyState`** (por isso 0.4).

### Mudou (quebra)

- **`ChatReplyState`** não levanta mais a mensagem: `start(key, cx)` (sem
  `first_in_group` nem retorno), `cancel`, `sent`, `replying` e
  `ChatReplyState::bar(..)`, que devolve a **`ChatReplyBar`** para pôr acima
  do compositor. Saíram `bubble`, `is_lifted`, `focused`, `is_focused` e
  `preview`. A `ChatReplyPreview` (a camada do coss) continua portada e usada
  nas páginas Chat Demo e Chat Drawer.

### Novo

- **`ChatQuote`**: o que uma citação mostra (autor, texto, ícone do tipo do
  anexo, miniatura); `ChatReplyReference::quote(id, &quote)` cita com ícone
  e miniatura, e a `ChatReplyBar` mostra o mesmo.
- **`ChatConversation::surface` / `ChatHistoryView::surface`**: a cor sobre a
  qual a conversa fica (degradês das bordas e botão de ir ao fim).
  `ChatConversation::scroll_fade`: as bordas pelo `scrollFade` do
  `ScrollArea`; a `ChatHistory` usa este.
- **Portão** (`script`): o ponteiro chegando (`hover-part`, `click-part`) e
  `hover-all` reprovam qualquer parte que mude de caixa ou suma só com o
  ponteiro; `rigid`/`end-rigid` reprovam mensagem que ande ou mude de
  tamanho; `reply-check [send]` confere a barra e a citação enviada contra o
  conteúdo da mensagem; `ink`/`ink-center` medem a tinta na captura do
  quadro (`ScriptConfig::grab`); regra 9 dos contratos (texto junto do anexo
  centrado). Suíte: `reply-content`, `hover-still`, `ink`.
- GPUI do fork na correção 31 (`ListState::measure_unmeasured_some`).

### Corrigidos

- **A barra de rolagem encolhia só com o ponteiro em cima**: as linhas sem
  medida eram medidas todas quando o ponteiro chegava na barra (v0.3.4).
  Agora são medidas 8 por quadro depois de cada página entrar; o ponteiro
  não muda nada. Agarrar o polegar logo depois de uma página entrar recomeça
  o arrasto da caixa nova, sem salto.
- **Responder a uma mensagem recebida jogava o balão para o lado** e o anexo
  sumia da camada: a mensagem fica parada e a barra mostra o conteúdo.
  Respondendo parada no fim, a lista fica presa pelo alto: nenhuma mensagem
  sobe quando a barra ocupa espaço.
- **Legenda e citação junto de anexo grudadas no alto** (4 px acima e 10
  embaixo): agora 10 e 10, como num balão de texto.
- **Degradê das bordas da conversa em `--popover` sobre outra cor** (uma
  faixa clara cortada acima do compositor): na cor da superfície.
- **Data flutuante** aparecia com linhas fora da tela sendo medidas: agora
  só quando a linha do alto muda.
- Bancada: média 1,6 ms por quadro com e sem a medição aos poucos.

## v0.3.4 — 2026-11-30

Desempenho da lista de mensagens de volta ao da v0.3.2, sem perder as
correções da v0.3.3. Nada muda na API.

### Corrigidos

- **Quadro de 15 ms a cada página antiga** (v0.3.3): a página nova era
  medida inteira de uma vez. Agora o layout do quadro em que ela entra mede
  só as linhas perto da tela (a sobra de 1000 px), o que já impede o salto
  da rolagem rápida; a janela em volta de uma citação distante continua
  medida de uma vez (a rolagem até ela precisa da distância).
- **Medir antes do arrasto só com o ponteiro na barra**: na área toda, cada
  página que entrasse rolando com o ponteiro na conversa pagava a medida.
- Medido (`scripts/frontend-bench.ps1 -Conversation`, release, 1 500
  quadros): trabalho médio 3,05 ms (v0.3.2: 3,02; v0.3.3: 3,8), máximo
  18,2 ms (v0.3.2: 17,8; v0.3.3: 30,6), 3 quadros lentos (v0.3.2: 4).

## v0.3.3 — 2026-11-30

A lista de mensagens completa para usar: responder, o menu da mensagem, a
data flutuante, a barra de rolagem que acompanha o ponteiro e a citação que
dá para acompanhar, com o portão cobrando cada um. Nada quebra para quem usa
a v0.3.2 (`ChatHistoryView` e `ChatMessage` só ganham opções). O fork do GPUI
vai para `95e859e` (correção 30).

### Corrigidos

- **Arrastar a barra de rolagem da conversa** (`ChatHistory`, desde a
  v0.3.1): perto do alto o polegar piscava, corria, pulava entre a posição
  dele e a do ponteiro e parava antes do topo. Causas: as páginas antigas
  entravam no meio do arrasto, a conversa voltava ao fim (`at_bottom` e a
  lista crescendo), o arrasto partia da posição de rolagem do começo, e as
  linhas acima da tela medidas no meio do arrasto mudavam a posição debaixo
  do ponteiro. Agora nada entra nem sai da janela com o polegar na mão, a
  conversa não segue o fim enquanto ele é arrastado, o arrasto parte de onde
  o polegar estava na trilha e as linhas sem medida são medidas quando o
  ponteiro entra na lista (fork, correção 30). Medido com o passo novo
  `drag-thumb`: de 355 px longe do ponteiro para 0.
- **Páginas em cascata**: a janela contava como "à vista" as linhas que a
  lista só mede (a sobra de 1000 px), e pedia a página anterior sem parar.
  Agora são as linhas na tela.
- **Rolagem rápida que saltava uma página**: a página antiga entrava com as
  linhas sem medida (altura zero) e um giro da roda antes do quadro seguinte
  ia direto para a primeira delas. Agora a página entra no quadro em que a
  lista é desenhada e é medida nele.
- **A tela andava ao chegar a página vizinha**: cada página vem com uma
  mensagem a mais de cada lado, que não é desenhada; a primeira e a última
  linha sabem se a vizinha é do mesmo dia e autor.
- **Citação**: a rolagem dura 450 ms mais 150 ms por tela, até 900 ms (era
  300 ms), e o destaque fica 2 s (entra em 200 ms, sai nos últimos 500 ms;
  era o pulso de 420 ms do coss), decisão do usuário. Ir ao fim cancela a
  busca de uma citação em curso; mensagens que esperavam uma janela
  cancelada ou que não veio entram.
- **Vídeo sem `on_play`**: sem o botão de tocar que não fazia nada.
- **Medidas**: a marca de gesto (`probe::here_interactive`) vale só no
  quadro em que foi feita.

### Novos

- **`ChatReplyState`** (página Chat Reply): o estado da resposta da
  demonstração do chat do coss numa peça só (caixa do balão, mensagem
  levantada, saída, `ChatReplyPreview` ligado). `ChatReplyPreview::surface`
  (extensão): a cor de quem usa no lugar do `popover`.
- **`ChatHistoryView`**: `overlay`, `inactive`, `paused`, `empty` e
  `sticky_date` (a data do dia flutuando no alto enquanto a conversa rola);
  `ChatHistory::source`.
- **Destaque que fica** (`ChatMessage::highlight_hold`, extensão), que a
  `ChatHistory` passa às linhas sozinha.
- **Portão**: os passos `drag-thumb` (o polegar arrastado como uma pessoa,
  quadro a quadro: reprova se ele sai de baixo do ponteiro, recua, não chega
  à ponta ou se a tela anda ao soltar), `fling` (giros a cada quadro:
  reprova o salto e o recuo), `dwell` (quanto um estado fica: o destaque),
  duração mínima do trecho animado no `glide`/`click-glide`, e gesto que só
  "passa" por causa de outra coisa animando não conta mais. A suíte da
  conversa ganhou `reply`, `menu`, `scrollbar` e `fling`, e a citação cobra
  400 ms de rolagem e 1,2 s de destaque. Regra 8 dos contratos: documento
  com páginas sem a prévia da primeira página reprova. Roteiro pulado
  reprova na documentação; `-Only` sem roteiro reprova.
- Medidas da barra de rolagem (`scrollbar`), dos itens de menu
  (`menu-item`), da resposta (`reply-preview`, `reply-cancel`) e da data
  flutuante (`sticky-date`).
- Página Chat History: responder, menu "More" (copiar e apagar para mim) e
  compositor; fotos recebidas por baixar; o cartão de embarque com prévia.

## v0.3.2 — 2026-11-30

Correções da lista de mensagens achadas por uso, pelas auditorias Neon e
Astra e pelo portão novo, e o portão de comportamento. Nada quebra para quem
usa a v0.3.1. O fork do GPUI vai para `ef5270b` (correções 28 e 29).

### Corrigidos

- **Citação** (`ChatHistory::jump_to`): rola suave até a mensagem citada e a
  centraliza (o `scrollIntoView({ block: "center", behavior: "smooth" })` do
  coss), em vez de saltar; de longe, a lista salta para perto dela e anima o
  último trecho. O destaque vem quando a rolagem termina, por 420 ms como no
  coss, e aparece também com movimento reduzido. O último pedido vale: uma
  busca de página ou outra citação em curso é cancelada; perto das pontas,
  rola só o que dá.
- **Ir ao fim** (`ChatScroll::scroll_to_latest`): de longe, anima o último
  trecho em vez de saltar; a roda do mouse ou uma citação no meio param a
  animação onde estiver (antes ela puxava de volta para o fim).
- **ChatHistory**: uma mensagem que chega enquanto a janela nova vem não se
  perde; o teto de 1 500 mensagens solta o lado longe do que está à vista
  (antes, uma mensagem nova podia tirar da tela as linhas sendo lidas); as
  linhas da borda são medidas de novo depois do corte; a mesma chave não
  duplica.
- **Figurinha sem barra de ações nem destaque**: `ChatMessage::bare(true)`
  (extensão) deixa a mensagem sem balão, mas na linha dele, com a barra de
  ações e o anel do destaque. `bubble(false)` segue o coss (o conteúdo solto,
  sem barra); passar a barra para ele agora reprova no portão (regra 7 dos
  contratos: peça passada e não desenhada).
- **Teclado na forma de onda**: dentro de uma área rolável, setas, Page Up/Down,
  Home e End movem o áudio e não rolam a conversa.
- **Dica (Tooltip)**: deixa a roda do mouse passar para o que cobre; uma dica
  aberta embaixo do ponteiro parava a rolagem da conversa.
- **Foto não baixada** sem miniatura: mostra o fundo do Skeleton parado, não a
  foto inteira antes de baixar. **Vídeo**: o botão de tocar do meio toca; a
  caixa não é mais uma parada extra do Tab. **Localização**: o nome e o
  endereço abrem o mesmo que o mapa. **Figurinha**: sem fundo cinza enquanto
  carrega.
- **MediaImageCache**: conta a memória quando a decodificação termina (antes,
  as que terminavam fora da tela não contavam), todos os quadros das
  animadas, solta acima do teto a cada pedido, tenta de novo 2 s depois de
  uma leitura que falhou e deixa o SVG com o carregador do GPUI.
- **Slider** e **Progress**: com movimento reduzido, chegam ao estado sem
  animar.

### Novos

- **Portão de comportamento** (recurso `script`): `coss_gpui::script`, os
  roteiros de interação que a documentação usava, agora na biblioteca para
  os aplicativos rodarem os mesmos; `coss_gpui::contracts`, as regras de
  geometria das extensões; e `script::CONVERSATION_SUITE`, a suíte de
  referência de uma conversa (hover mostra a barra de ações, reagir, chip de
  reação, citação que rola e destaca, áudio pelo mouse e pelo teclado,
  documento, download de mídia, páginas antigas e ir ao fim). Um gesto sem
  efeito reprova, uma rolagem que salta reprova (`glide`), e o portão cobra
  cobertura: toda parte com gesto desenhada (`probe::here_interactive`) tem
  de ser exercitada por algum roteiro.
- `probe::here_interactive`, `probe::wrap`, `probe::visible`, `probe::note`;
  barra de ações, seletor, chips, citação, botão de ir ao fim e a conversa
  medidos.
- Página Chat History: a demonstração ganhou a barra de ações com o seletor
  de reação e os chips, como a demonstração do chat do coss.

## v0.3.1 — 2026-11-29

Só acréscimos e correções: nada quebra para quem usa a v0.3.0. O fork do GPUI
continua em `5f84fc8`.

### Novos (extensões, não existem no coss ui)

- **ChatHistory** (`ChatHistory`, `ChatHistorySource`, `ChatSlice`,
  `ChatRow`): a conversa em lista virtual de alturas variáveis sobre o
  `ScrollArea` (`ChatConversation::rows`, `ScrollArea::variable_list`), com
  páginas antigas e novas entrando sem a tela pular, salto à citação
  (`jump_to`) com uma janela em volta dela, botão de ir ao fim e teto de
  mensagens carregadas. Medido com 100 000 mensagens
  (`tools/parity/chat-bench.ps1`).
- **Anexos** (`ChatImage`, `ChatVideo`, `ChatSticker`, `ChatVoice`,
  `ChatDocument`, `ChatLocation`, `ChatMessage::attachment`): respiro único
  de 4 px dentro do balão e cantos concêntricos (16 − 4 = 12), tamanho final
  antes de carregar, download com botão, Spinner e Progress, áudio com forma
  de onda e velocidade 1×/1,5×/2×, documento com o quadrado colorido do
  tipo, páginas, tamanho e prévia da primeira página.
- **MediaImageCache**: fotos decodificadas fora da thread da interface, no
  tamanho de exibição, com teto de memória (64 MB) e saída das menos usadas.
- **ChatMediaText**: os textos fixos dos anexos (nomes acessíveis,
  "páginas", vírgula decimal da velocidade) trocáveis pelo app com
  `cx.set_global(ChatMediaText { .. })`; o padrão continua em inglês.
- **Slider** (`ui/slider.tsx`, com a extensão `waveform`), **Progress**
  (`ui/progress.tsx`), `Button::corners` e `Button::loading` usado pelo
  download.
- Medidas das partes (`coss_gpui::probe`, ligadas só com
  `COSS_DOCS_PROBE`) e o portão das extensões
  (`tools/parity/extension-gate.ps1`): regras de geometria e roteiros de
  comportamento dos anexos, nos dois temas.

### Correções

- **ChatDocument**: `downloaded(true)` ignora um `progress` ainda enviado
  pelo app (antes aparecia a barra sem o botão ao lado). O portão ganhou a
  regra "barra só com o botão girando".
- **Bancada do chat**: roda em prioridade Normal e mede o intervalo entre
  quadros e a carga da CPU. Os "quadros lentos" de 200 ms a 2,3 s vistos ao
  subir na conversa longa vinham da bancada sem CPU (herdava BelowNormal com
  outro trabalho rodando), não do código; com a máquina livre, nenhum
  intervalo passou de 1,5 × a mediana.

## v0.3.0 — 2026-11-29

Quebra de API no chat e no Skeleton (o Zapzap não usa nenhum dos dois). O fork
do GPUI passa para `5f84fc8` (correções 18 a 27) e o `[patch.crates-io]` de
quem usa o coss-gpui ganha `gpui-pre-apple` e `gpui-pre-wgpu` (Metal e WGSL
com a sombra recortada; sem eles, o macOS e o Linux usam os shaders
originais).

### Quebras de API

- **Chat**: o antigo `src/chat.rs` virou o módulo `chat/`, convertido do
  `registry/default/chat/*.tsx` do coss. `ChatMessage::new(align)` passou a
  `ChatMessage::new(id, side)` (`ChatSide::Incoming`/`Outgoing`);
  `ChatBubble`, `ChatBubbleVariant`, `chat_bubble_reactions` e
  `ChatMessage::bubble/footer` deram lugar a `ChatMessageBubble`,
  `ChatReactionChip` e `ChatMessageLayout`/`Header`/`Content`/`Avatar`;
  `ChatDeliveryIndicator`, `ChatJumpToLatestButton`, `ChatTypingIndicator`,
  `ChatDatePill` e `ChatUnreadDivider` mudaram de construtor. Veja a página
  Chat da documentação.
- **Skeleton**: `surface(Hsla)` saiu. O brilho é desenhado em duas camadas
  recortadas, sem cobrir o bloco com uma cor opaca, então não depende mais do
  fundo. Novos: `animate(bool)` (`animate-none`), `highlight(Hsla)`
  (`--skeleton-highlight`) e filhos (`ParentElement`).

### Novos

- **Drawer** (`drawer.tsx`): modal com foco preso, quatro lados, variantes
  default/straight/inset, gavetas aninhadas, fundo desfocado; página com todos
  os exemplos. O ChatDemo completo abre numa gaveta pelos botões da página
  Chat.
- **Toast** (`ToastManager`, `ToastViewport`, `ToastOptions`): canto inferior
  direito, pilha que expande no hover, 5 s pausando no hover, limite de 3.
- **Chat**: conversa, mensagens, reações e seletor, resposta em foco
  (`ChatReplyPreview`), datas grudadas (`Sticky`), estados (vazio,
  carregando, barra de status), membros, compositor com menções.
- `Sticky` (o `position: sticky`), `clock` (relógio das animações em loop,
  congelável pelas ferramentas de teste).

### Correções

- Barra de ações da mensagem só com o foco do teclado dentro dela
  (`has-focus-visible`).
- Popover: `data-pressed` no gatilho aberto por clique; com `open_on_hover`,
  apertar o gatilho não fecha e o clique só fixa (`stickIfOpen`); o gatilho de
  um popover aberto por clique fecha sem reabrir (fork).
- Tooltip e lista de quem reagiu abrem com o foco do teclado; Badge `sm` herda
  a altura de linha; anel `ring-inset` na conversa (`ScrollArea::focus_ring`).
- Cal Sans 2.010 (a do coss.com).
- GPUI (fork): sombras com o desvio padrão do CSS e recortadas para fora da
  caixa; emojis COLRv1 (Windows 11); `backdrop-filter: blur()` (só Windows);
  largura de texto exata e espaço do fim da linha fora do alinhamento.

Comparação de pixels contra coss.com/ui/chat (`tools/parity/inkdiff.mjs`,
agora paralela, com quadros de animação, detalhe fraco e segundo clique):
203 achados no escuro e 321 no claro, de 732 na noite anterior. Restam o
Toast preso ao canto da janela, 1 px no fim da rolagem da aba Reconnecting e
o crescimento da mensagem longa na máscara da comparação.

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
