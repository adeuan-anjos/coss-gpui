# Portões: detalhes e por que cada regra existe

Conteúdo: gates genéricos de pixels e classes; portão das extensões; portão de comportamento (as rodadas de 30/11/2026 e as regras que cada uma criou).

## Gates genéricos (28/11/2026)

Um gate pega o
    *padrão* do erro, nunca um caso ("um gate só para emoji deixa o mesmo bug
    voltar em outra coisa"). Os quatro, depois do chip ❤️ 1 desalinhado, do
    emoji fora do centro no seletor e do `me-0` esquecido no compositor:

    | Padrão do erro | Gate | Onde |
    |---|---|---|
    | a caixa bate, mas o desenho dentro dela está fora do lugar | comparação de pixels: cada mancha (letra, ícone, emoji, borda) do original procurada no nosso, ±16 px, nos dois eixos; aceite 0,5 px lógico | `tools/dev.ps1 pixels <página>` |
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
    - **Como roda (29/11/2026):** `tools/dev.ps1 pixels chat --jobs 12`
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

## Portão das extensões (decisão do usuário de 29/11/2026)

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

## Portão de comportamento (decisão do usuário de 30/11/2026)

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
   aplicativo rodam (`tools/dev.ps1` e, no Zapzap,
   `scripts/frontend.ps1`). Integração nova não copia a página de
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
   (`$pending` do `scripts/frontend/gate.ps1`, impresso como PENDENTE).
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
18. **Como rodar** (`tools/gate/lib.ps1`, usado pelos dois portões):
    o executável é copiado antes (compilar durante a rodada não muda o que é
    testado); até 4 roteiros de janela ao mesmo tempo, os que medem animação
    (`script::TIMED_STEPS`) sozinhos; o rápido roda só o que o diff pode
    afetar (`tools/gate/map.json` + o que os arquivos usam,
    `tools/gate/select.mjs`; roteiro novo sem entrada no mapa faz rodar tudo);
    o `-Release` reaproveita a última rodada completa aprovada se o hash do
    código (sem `.md`) não mudou.

Portão sem janela (30/11/2026, decisão do usuário depois de um piloto em
que `hover-still`, `reply` e `reply-content` bateram com a janela real):

19. **Toda a lógica roda sem janela; a janela real fica com os pixels.**
    Os roteiros (`docs/src/gate.rs`, `frontend/src/gate.rs` no Zapzap)
    rodam no `TestAppContext` do GPUI (`coss_gpui::headless`, recurso
    `headless`): relógio simulado, texto do DirectWrite, vários ao mesmo
    tempo, cada um numa linha de execução nova. A janela real (camuflada)
    só roda os roteiros com passos de pixels (`script::PIXEL_STEPS`: `ink`)
    e a comparação com o site (`inkdiff.mjs PÁGINA` de cada página portada
    com original cuja impressão mudou, `tools/gate/pixel-pages.mjs`; achados
    contra `tools/gate/pixels-baseline.json`), no portão completo. Na migração os
    dois sistemas bateram em todos os roteiros e os controles positivos
    reprovaram nos dois.
    - Animação nova lê a hora por `coss_gpui::clock::instant()`/`since()`,
      nunca `Instant::now()` (senão não anda no relógio simulado).
    - Configuração de página do portão por `coss_gpui::script::var`
      (variáveis por linha de execução), não `std::env::var`.
    - Roteiro novo: na lista de `gate.rs` do app e com entrada no
      `tools/gate/map.json`.
    - Dependências otimizadas (`[profile.dev.package."*"] opt-level = 2`):
      o projeto em debug, o GPUI otimizado.

## Comparação numérica com o site (decisão do usuário de 01/12/2026)

Plano, pesquisa (Sol) e revisão (Astra): `docs/agents/plano-comparacao-numerica.md`.
O GPUI desenha diferente do navegador (fonte, suavização) e às vezes falta o
que o navegador faz por padrão; capturas não diziam *qual* propriedade
diverge. A comparação agora é por números, item contra item:

- **Site local**: `tools/dev.ps1 site` (`tools/parity/coss-site.mjs`) roda o
  Next.js do coss a partir de `target/coss-src` (commit do manifesto; bun da
  versão do coss em `target/coss-tools`; build uma vez por commit). O coss.com
  não é mais acessado.
- **Números do coss** (`numbers extract`, `numbers-extract.mjs` +
  `numbers-probe.js`): por página, tema, trecho e estado (repouso, hover, foco
  do teclado, apertado, clique; alvos achados sozinhos em `site-lib.mjs`,
  com a raiz, sem o campo escondido do Base UI e sem foco onde o teclado não
  chega). Caixa, fundo, bordas, raios (com o recorte do ancestral), sombras,
  contorno, `::before/::after`, popups em portal, tinta de cada linha de
  texto (desenhada no tamanho real num canvas 4× e varrida: o `measureText`
  arredonda e fonte maior muda o tamanho óptico), ícones (nome `lucide-*`),
  imagens. Guardados em `tools/parity/numbers/` com a chave (commit, lock,
  Edge, viewport, extrator, trechos): extrai de novo só quando ela muda.
- **Nossa cena** (passos `scene`/`sample`, `coss_gpui::painted`): o laço sem
  janela usa o `HeadlessAppContext` com um renderizador que copia a cena
  (`Window::render_to_image` a entrega no modo de teste) e um atlas que diz
  se o sprite é glifo ou ícone. Prazos exatos: o laço não passa de um prazo
  de amostra.
- **Comparação** (`numbers-compare.mjs`): pedaços do mesmo quad juntados,
  fundo+borda juntados, anel e sombra de 1 px viram a borda que o GPUI
  desenha, cores compostas como se veem (opacidade de grupo do lado do
  site). Tolerâncias: tamanho 0,5 px, posição 1 px (o GPUI arredonda cada
  origem), cor 3/255, tinta 1,5 px e 1,5% da largura, centralização 1 px.
  Linha do tempo: o valor nosso em t fica entre os do site em t ± 16 ms.
- Diferença que fica: `tools/gate/numbers-baseline.json`, **com o motivo**;
  o `compare` avisa a entrada que não aparece mais.

## Espaço da barra e anti duplicação (decisão do usuário de 02/12/2026)

O que motivou: no Zapzap, o hover da lista de resultados da busca entrava 2 px
na barra de rolagem. O `SearchResultList` recriava a área de rolagem (padding
8) e a linha de conversa (`SearchResultItem`), em vez de usar as peças da lista
normal; nenhum gate comparava o destaque com a barra.

- **Espaço da barra** (`src/bar_space.rs`, só com `headless`): o `ScrollArea`
  grava os probes `scroll-viewport` e `scrollbar-track`; o espaço da barra vai
  da trilha até a borda direita da área. Depois da abertura e de todo passo de
  todo roteiro, o executor compara a cena com a anterior e reprova (`FALHOU
  barra …`) todo quad ou sombra *novo*, visível, com fundo ou borda, que cruze a
  borda esquerda desse espaço. Fica de fora o que é fundo da área inteira
  (altura da área) e o que está fora do recorte dela (popups). `bar-sweep [SEL]`
  passa o ponteiro por cada linha, no meio e junto da barra, e imprime as
  medidas do destaque (borda, folga até a barra, passo entre linhas).
  Controle positivo: `SIDE = 8` no `ItemList` reprova `bar-chat-list`.
- **Anti duplicação** (`tools/gate/roles.mjs` + `roles.json`): cada papel tem
  um dono e uma assinatura de montagem que só o dono deveria ter, lida no código
  sem comentários e textos, em cadeias de chamadas: lista virtual do GPUI,
  `overflow_*_scroll`, `ScrollArea` virtual; `Item` com `Avatar` (ou mídia
  repassada) e `content`; `div` com clique e hover; `deferred`/`anchored`;
  `InputHandler`; `div` `rounded_full` + `bg` + texto pequeno. Por que assim:
  comparar a cena desenhada não distingue um componente de uma cópia idêntica,
  e o nome do tipo muda à toa; a assinatura de montagem é o que a cópia
  precisa repetir. Exceções com motivo na lista; exceção que deixa de aparecer
  reprova. Controle positivo: as versões antigas de `chats.rs` e
  `search_results.rs` do Zapzap são pegas (lista-rolavel e linha-de-conversa).
