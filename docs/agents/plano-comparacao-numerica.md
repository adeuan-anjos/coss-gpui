# Comparação numérica coss × coss-gpui — plano (01/12/2026)

Pedido do usuário: comparação determinística e matemática, componente contra
componente, entre o site do coss (rodando localmente) e o nosso port; pixels só
no que número não pega. Sem portar nada novo.

## Pesquisa (Sol, GPT-6.2 xhigh, 01/12/2026) — o que mudou no plano

- Precedentes mais próximos: Yoga (fixtures HTML no Chrome geram as
  expectativas da árvore nativa) e Taffy (caixas por nó gravadas, versionadas).
  Regressão visual (Chromatic, Percy, Playwright) só congela no fim: não
  amostra quadro a quadro; aqui a amostragem é nossa.
- Extração: CSSOM + `Range.getClientRects` num `Runtime.evaluate` por estado
  (lê em lote, sem escrever no meio: sem reflow forçado). `DOMSnapshot` só
  para diagnóstico. Cores: o CSSOM pode devolver `oklch()`/`color-mix()`;
  converter num canvas sRGB 1×1 (quantização 8 bits, comparar com ±2/255).
- Texto: nenhuma API dá tinta nem linha de base; a tinta vem de
  `measureText` (`actualBoundingBox*`) e a linha de base da linha do DOM.
  Comparar o **resíduo de centralização** (centro da tinta − centro da área de
  alinhamento) e não a caixa do texto, que muda com a fonte.
- Relógio: transições e animações CSS são Web Animations; pausadas, o
  `currentTime` dá o estilo interpolado no instante exato. Base UI muda estado
  por quadros e às vezes espera `animation.finished`: a amostra começa depois
  de o estado mudar (o elemento já com a transição criada). Animação em
  JavaScript puro (rAF) fica "sem controle" e vai para os pixels.
- Chave do cache: commit do coss, hash do `bun.lock`, versão do extrator,
  viewport e DPR, versão do Edge.

## Revisão do Astra (GPT-6.2 high, 01/12/2026) — ajustes aceitos

Conferidos no código antes de aceitar:

1. Erro de passo hoje só imprime `script: …` (sem `FALHOU`): passa a reprovar
   o roteiro; amostra que falta reprova a comparação.
2. O host sem janela da documentação ignora o `reveal`, não liga
   `enable_bounds` nem o foco por ponto: corrigido (a cena corta o que está
   fora da tela, então o exemplo precisa estar à vista).
3. `TARGETS` não inclui a raiz (o Button simples é a raiz) e o Switch não é
   apertado: a raiz entra e `role=switch|checkbox|radio` aperta.
4. Identidade: o atlas nosso diz de cada sprite se é glifo (com o tamanho da
   fonte e a fonte) ou ícone (com o caminho do SVG); do lado do site, o nome do
   ícone vem da classe `lucide-*`. Casamento por tipo e geometria; casamento
   ambíguo aparece no relatório.
5. Texto: tinta por linha (caracteres agrupados pelo topo do retângulo), linha
   de base pela métrica da fonte; a regra é o resíduo de centralização da
   tinta na caixa pintada que a contém, não a caixa do texto.
6. Cores comparadas compostas sobre o fundo da página (o Switch pré-compõe a
   opacidade do grupo); sombras como lista ordenada, anel (sem desfoque nem
   deslocamento) vira o quad de borda que o GPUI desenha; deslocamento e
   espalhamento a partir de `shape_bounds` e da caixa do elemento.
7. Posição do exemplo dentro do contêiner do preview também é comparada (um
   exemplo inteiro deslocado não pode sumir ao recentrar).
8. Tempo exato: o laço sem janela conhece os prazos das amostras e avança até
   eles (não passa de 16 em 16 ms por cima); cada amostra diz o tempo pedido e o
   observado. No navegador, zero = o instante do gesto; cada animação é posta
   no tempo dela (`currentTime = t − (início dela − gesto)`), amostrada a cada
   8 ms; a comparação aceita a diferença de um quadro (o valor nosso tem de
   estar entre os do site em t ± 16 ms), o que ainda pega uma duração errada.
9. Imagens externas (Avatar) e o `Math.random` do Progress: números não
   dependem dos bytes da imagem (caixa e raios); o Progress mantém o `settle`.
10. Chave do cache: commit, `bun.lock`, Edge, viewport/DPR, tema, movimento,
    hash do extrator e da lista de trechos e gestos.
11. Página portada com `.mdx` e nenhum par, ou trecho sem números guardados,
    reprova com o nome.
12. Um roteiro por trecho (não por página), para não estourar o prazo
    simulado e para rodar em paralelo.

Fica para depois do piloto o cache de capturas do site para os pixels (o
`full` passa a usar o site local, sem o limite de 6 páginas nem as pausas).

## O que já existe (e fica)

- `tools/parity/pages.mjs`: par de cada exemplo (`Block::Preview` ↔
  `<ComponentPreview>`) pela ordem e pelos títulos, para toda página portada
  com `.mdx` — já inclui sozinho componente novo. `previewWidth` lê a largura do
  registro.
- `tools/parity/regions.mjs`: o seletor do trecho no site (`preview:N`) e
  exceções à mão (chat, progress, slider).
- `tools/parity/cdp.mjs`: Edge sem janela pelo protocolo DevTools.
- `tools/parity/inkdiff.mjs`: pixels contra o site, alvos de interação
  descobertos sozinhos (`TARGETS`), 8 quadros das animações em loop.
- `coss_gpui::headless`: roteiros num `TestAppContext`, relógio simulado,
  DirectWrite; `script::measured` (caixa de cada exemplo), `clock` (congela as
  animações em loop).

## Peças novas

### 1. Site do coss local (`tools/dev.ps1 site`)

- A cópia `target/coss-src` (a mesma das travas, commit do
  `coss-manifest.txt`) ganha no sparse checkout o app `apps/ui`, `packages/` e
  os arquivos da raiz (`fetch-coss.ps1`; nada de clone novo).
- Bun na versão do `packageManager` do coss (1.3.1) instalado em
  `target/coss-tools` (npm, só ali); `bun install` pelo `bun.lock`;
  `next build` uma vez por commit (marca `target/coss-site/<sha>`); `next start`
  em `127.0.0.1:4100`, com `NEXT_TELEMETRY_DISABLED`.
- `pages.mjs`/`regions.mjs` apontam para `http://127.0.0.1:4100/ui/...`
  (base num lugar só). O coss.com não é mais acessado.
- Um navegador por vez no site local, no máximo N abas (padrão 2): o servidor
  local também não é sobrecarregado.

### 2. Números do coss (`tools/parity/numbers.mjs extract`)

Para cada página pareada, tema (claro e escuro), trecho e estado:

- Estados: repouso; para cada alvo de `TARGETS` (os mesmos do inkdiff), hover,
  foco do teclado e botão apertado; clique nos que abrem algo.
- Do navegador, por `Runtime.evaluate` de um script de página
  (`tools/parity/numbers-probe.js`), em coordenadas relativas ao trecho:
  - **caixa pintada** de todo elemento com fundo, borda, sombra ou contorno
    visíveis: retângulo, fundo (rgba resolvido: `oklch`/`color-mix` passam por
    um canvas 1×1), larguras e cor das bordas, raios, sombras (deslocamento,
    desfoque, espalhamento, cor, `inset`), opacidade efetiva (produto dos
    ancestrais);
  - **texto** por linha (`Range.getClientRects` do nó de texto): a caixa da
    linha, a tinta (`measureText` com a fonte computada:
    `actualBoundingBox*`), a linha de base, cor efetiva, família, tamanho e peso;
  - **ícone** (`svg`): a caixa e a tinta dos traços (`getBBox` pelo
    `getScreenCTM`), cor do traço/preenchimento;
  - **imagem**: caixa e raios;
  - os alvos (centro relativo ao trecho) para o nosso lado repetir o gesto.
- Guardado em `tools/parity/numbers/<página>-<tema>.json` (versionado: o
  portão rápido não abre navegador), com a chave: commit do coss, hash do
  `numbers-probe.js`, a lista de trechos da página. `extract` só roda de novo
  quando a chave muda (ou `-Force`).

### 3. Nossos números (passo `scene ID` do roteiro, sem janela)

- Sem mudar o GPUI: o laço sem janela passa a usar o `HeadlessAppContext`
  público do GPUI com um renderizador nosso (`PlatformHeadlessRenderer`) que
  só guarda as primitivas de cada cena desenhada (`TestWindow::draw` o chama a
  cada quadro), mais um atlas mínimo. O relógio continua no `TestDispatcher`
  (`background_executor().dispatcher().as_test()`). O passo `scene ID [nome]`
  imprime, relativas à caixa `script::measured` do exemplo e recortadas pela
  máscara de conteúdo: quads (caixa, fundo, borda, raios), sombras (caixa da
  forma, desfoque, cor, `inset`, espalhamento pela diferença das caixas),
  sprites monocromáticos (glifos e ícones: caixa da tinta e cor), policromáticos
  (imagens, emoji) e caminhos.
- Um roteiro por página e tema, gerado do arquivo de números: `reset`, `origin`,
  o gesto de cada estado nas mesmas coordenadas e `scene`. Roda no
  `headless_gate` (vários ao mesmo tempo).

### 4. Comparação (`tools/parity/numdiff-core.mjs`)

Casa e compara, por trecho e estado, com tolerâncias fixas e escritas:

| Regra | O que pega |
|---|---|
| tamanho do trecho (±0,5 px) | largura errada do exemplo |
| caixa pintada ↔ quad (IoU, depois ±0,5 px por borda) | caixa, posição, raios (±0,5), larguras de borda (exato), fundo e cor da borda (±2/255 por canal, alfa ±0,02) |
| sombra ↔ sombra | deslocamento, desfoque, espalhamento (±0,5), cor |
| tinta de texto ↔ glifos (união dos sprites dentro da linha) | cor; tamanho da tinta (±1 px); posição relativa à caixa pintada que a contém |
| centralização (regra) | em toda caixa pintada com tinta dentro: (esquerda − direita) e (cima − baixo) da tinta, nos dois lados, diferença ≤ 1 px; pega texto descentralizado mesmo com a fonte medindo diferente |
| ícone ↔ sprite | caixa (±0,5), cor |
| sobra / falta | elemento pintado sem par em um dos lados |

### 5. Animações (relógio controlado nos dois lados)

- Navegador: depois do gesto, `document.getAnimations()` (transições e
  animações CSS são Web Animations) pausadas e postas em `currentTime = t` para
  t = 0, 25, 50, 75, 100 % da maior duração (mais 1 quadro depois do fim);
  extrai os números em cada t. Animação feita em JavaScript (sem Web Animation)
  fica marcada "sem controle" e vai para os pixels.
- Nosso lado: passo `at MS` que leva o relógio simulado a exatamente MS depois
  do gesto e desenha um quadro (o `TestDispatcher::advance_clock`); `scene` em
  cada t. Compara quadro a quadro com as mesmas regras (duração errada muda a
  cor/posição no meio).

### 6. Portões

- **Rápido** (`tools/dev.ps1 quick`): só as páginas afetadas pelo diff
  (`tools/gate/select.mjs` + o mapa), roteiros `numbers-<página>-<tema>` sem
  janela e a comparação contra os números guardados; sem navegador.
- **Completo**: todas as páginas pelos números; pixels só no que número não
  pega (sombras com desfoque, imagens, suavização), contra capturas do site
  local guardadas em `target/coss-cache/<sha>/` (tiradas uma vez por commit).
- Base de diferenças conhecidas `tools/gate/numbers-baseline.json`, cada uma
  com o motivo (não um número por página).

### 7. Controles positivos

Reintroduzir e mostrar qual regra pega: largura do exemplo errada (Frame
`width`), texto descentralizado no Button, cor errada (Badge), duração errada
de transição (Switch/Button 150 ms → 300 ms). Confirmar que o defeito aparece
na comparação e que nada o esconde.

### 8. Rodada completa

Todas as páginas portadas com original; corrigir os erros de port (Avatar,
Frame primeiro), registrar o resto como diferença conhecida explicada;
reavaliar os 175 achados do chat com os números. Medir tempo antes (inkdiff
de todas as páginas) e depois (números), com a máquina livre e sem compilar
no meio.

## Resultado (01/12/2026)

- **Tempo**: antes, pixels de todas as páginas (inkdiff, só tema escuro,
  contra o site local, sem as pausas do coss.com): 1 208 s, com 8 páginas
  quebrando no meio. Depois, números de todas as páginas nos dois temas:
  192 s (a cena sem janela, 189 s; o Chat sozinho, ~169 s), sem navegador.
  O portão rápido compara só as páginas cuja impressão mudou. Extração do
  coss (uma vez por commit, 4 navegadores): 2 589 s.
- **Controles positivos** (cada um reprovou pela regra esperada): largura do
  exemplo do Frame (tamanho do exemplo, 686 × 276), texto do Button 2 px fora
  (centralização em x, 0,07 × 2,25), cor do Badge (fundo, 245 × 27), polegar
  do Switch em 300 ms (animação, x em 96 ms: 11–12,5 × 7,5). Só o quadro a
  quadro pegou o Switch (o estado final é igual).
- **Erros de porte corrigidos**: Frame (largura `w-full`), Spinner (24 px),
  Switch "Card Style" (peso herdado do Label), Button (foco mantém as
  sombras; `destructive-outline` no escuro). Avatar: nenhum erro de porte (as
  61 diferenças de pixels eram as fotos e a máscara do grupo).
- **Comparador ajustado no caminho** (cada ajuste com o caso que o mostrou):
  tinta do texto varrida em canvas 4× (o `measureText` arredonda; fonte maior
  muda o tamanho óptico da Cal Sans), quads do GPUI em pedaços juntados,
  fundo+borda juntados, linha de 1 px equivalente nos dois lados, raio do
  recorte por canto, opacidade de grupo do site, ids únicos entre irmãos,
  placeholder dos campos, alvos sem o campo escondido do Base UI e sem foco
  onde o teclado não chega, `reveal` dos trechos do Chat, ids com espaço.
- **O que sobrou**: `tools/gate/numbers-baseline.json`, cada entrada com a
  causa (`tools/gate/numbers-causes.json`); as marcadas "a investigar" são a
  próxima tarefa.
