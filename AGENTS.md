# Instruções do projeto

coss-gpui é um port não oficial do coss ui (coss.com/ui) para GPUI, sobre o
GPUI Kit. O objetivo é paridade pixel perfect com o site do coss. O Zapzap
(`..\zapzap`, crate `frontend/`) usa este crate por tag.

## Comandos

`tools/dev.ps1` é o ponto de entrada (sem argumentos mostra a ajuda; em falha, diz
o que fazer):

| Momento | Comando |
|---|---|
| Ver o que portar | `tools/dev.ps1 coss NOME` (fonte local do coss: `.tsx`, dependências, exemplos na ordem; `--source` com o código) |
| Começar um componente | `tools/dev.ps1 new NOME` (esqueleto e registros) |
| Achar uma API do GPUI/Kit | `tools/dev.ps1 kit NOME` |
| Durante o trabalho | `tools/dev.ps1 quick` (fmt, clippy, portão sem janela do que o diff afeta) |
| Verificar reutilização sem compilar | `tools/dev.ps1 reuse` (também no início de quick e full) |
| Testar um componente (< 1 min, compilação aquecida) | `tools/dev.ps1 component NOME` (página do coss, tipo ou módulo: `menu`, `ChatVoice`; só a página dele contra o coss, ou os contratos numa extensão, os roteiros e testes dele; cada diferença com a causa candidata e o comando que a repete; avisa se uma peça compartilhada mudou) |
| Fechar cada componente | `cargo test --test classes --test origin`, `tools/dev.ps1 numbers extract PÁGINA` (uma vez, lê o site local) e `numbers compare PÁGINA` |
| Auditar igualdade exata, sem reutilizar aprovações | `tools/dev.ps1 exact` (todas as páginas) ou `tools/dev.ps1 exact button` (uma página), nos dois temas |
| Antes de commitar ou entregar | `tools/dev.ps1 quick` (ou `component NOME`); **não** o `full` |
| No push ou PR (o gancho `.githooks/pre-push` chama sozinho) | `tools/dev.ps1 push`: o portão completo (`full`: fmt --check, clippy, `cargo test`, GPUI oficial, comparação com o site) e a resposta do chat na janela real |
| Entregar a documentação | `tools/dev.ps1 deliver` |
| Lançar uma versão | `tools/dev.ps1 release` (skill `coss-release`) |

As janelas de teste abrem fora da tela e camufladas: rode mesmo com o usuário
no PC. Com jogo aberto a CPU fica limitada, mas tudo roda igual, inclusive a
comparação de pixels e o `release` (decisão do usuário de 03/12/2026: o desenho
é o mesmo com outros programas abertos, só demora mais).
Página sem base em `tools/gate/pixels-baseline.json` reprova no `full` com o
relatório em `target/gate/pixels-<página>.txt`.
**O portão completo só roda no push, no PR e no lançamento** (decisão do usuário de
29/12/2026), nunca a cada mudança, commit ou entrega. PR de fora: baixe a branch
e rode `tools/dev.ps1 push` antes de aceitar.
**O `full` roda em ~30 s** (pedido do usuário de 29/12/2026: no máximo 30 s sem
perder qualidade). `tools/gate/full.mjs` roda juntas as etapas independentes;
não edite o código enquanto ele roda (a rodada reprova). Saídas em
`target/gate/full/`. O que não pode se perder ao mexer nele:
- só ele grava o carimbo que `deliver` e `release` reaproveitam; o `release`
  exige um `full -Recheck`, que não reaproveita nada;
- o que mede tempo real (vídeo, busca, `reply-check` na janela) tem prioridade e,
  se falhar com o computador ocupado, vale a repetição sozinho. O teste de vídeo
  só roda quando muda algo do que ele usa (`media-key.mjs`) ou com `-Recheck`;
- a resposta do chat na janela real (~17 s) só roda antes do push e no lançamento
  (decisão do usuário de 29/12/2026); no `full`, os mesmos passos sem janela. Num
  checkout novo: `git config core.hooksPath .githooks`;
- as cenas dos números rodam em processos separados, uma linha de execução em
  cada: com várias no mesmo processo, o DirectWrite às vezes troca a fonte de
  reserva do `⌘`;
- nas comparações, a documentação monta só o exemplo e o que a foto alcança
  (`DocsApp::hidden_blocks`); os outros blocos viram espaços da mesma altura;
- a comparação de imagens só é reaproveitada com a nossa captura, a do site, as
  regras e o código idênticos (`compare-cache.mjs`).
Otimização nova se prova com defeito plantado e com o mesmo resultado dos dois
lados, nunca tirando estado, tema, amostra ou tolerância.
**Comparação numérica** (decisão do usuário de 01/12/2026): o `quick` e o
`full` comparam, sem navegador, a cena do GPUI com os números do coss
guardados em `tools/parity/numbers/`. O `quick` e o `full` reaproveitam páginas
aprovadas com a mesma impressão, com caches separados por configuração. Para
refazer todas as páginas de números e pixels use `tools/dev.ps1 full -Recheck`.
Relatório em `target/parity/numbers/<página>-<tema>.md`. Diferença
que fica vai para `tools/gate/numbers-baseline.json` **com o motivo**. Página
nova portada com `.mdx` entra sozinha: rode `tools/dev.ps1 numbers extract
PÁGINA` (o site do coss roda localmente, `tools/dev.ps1 site`; nunca o
coss.com). Detalhes: `docs/agents/plano-comparacao-numerica.md`.
A base só guarda dois tipos (decisão do usuário de 01/12/2026), marcados em
`kind`: `"não portado"` (componente que o exemplo usa e ainda não existe) e
`"gpui"` (limitação comprovada, com a prova no motivo); o resto se corrige.
Fora deles, só o que o usuário liberou caso a caso, como o "Show more" das
mensagens longas (`"decisão"`, 31/12/2026).
**Pixels** no `full`: só o que número não pega (forma da tinta, halos de
sombra e desfoque), contra imagens guardadas do site
(`tools/parity/inkdiff.mjs PÁGINA --stored`; regravar: `--store` com o site
local, quando o commit do coss muda); base em `tools/gate/pixels-baseline.json`.
**Reutilização de componentes**. `tools/dev.ps1 reuse` usa os exemplos de
`tools/parity/pages.mjs`, o fonte local fixado pelo manifesto e o parser do
TypeScript 5.9.3 do próprio Coss. Em um checkout novo, rode
`tools/dev.ps1 coss -Fetch` e, em `target/coss-src`, `bun install --frozen-lockfile`.
O teste não instala nada, não abre janelas e não depende da aprovação de pixels.
Se a montagem de um exemplo falhar, confira a linha do TSX e siga o render
Rust até a ação. O diagnóstico aponta para o construtor identificado ou,
quando ele falta, para o início do exemplo. Use o componente compartilhado.

`tools/gate/composition.mjs` conta raízes e partes com construtor próprio
e confere dependências internas por módulo, inclusive as partes do chat.
O teste segue a ligação dos botões ao ComposerSubmit e aos grupos de ações,
a origem dos tipos e a entrega de Input e Textarea ao InputGroup. Os dois
gatilhos de anexo do ChatComposer têm contrato local. O teste também exige
que os fontes Web do registro e da documentação estejam limpos no Git.
Os controles de `tools/gate/reuse-test.mjs` exercitam o analisador a cada rodada.
O exemplo inicial de Card usa o Usage do MDX. A Toolbar não porta o Select de
fonte e o Drawer responsivo usa a versão desktop. Wrappers do DOM sem equivalente
próprio e exemplos sem par não entram na contagem. A análise é estática e
segue auxiliares locais, variáveis e repetições simples. Não resolve macros,
dispatch dinâmico ou todas as combinações de caminhos em execução. Ao portar
um novo slot com construtor próprio, inclua-o no contrato e teste a remoção.
O verificador de papéis também procura botões manuais montados em etapas.

**Auditoria RGBA**. As capturas de `--stored` chegam recortadas por um pipe,
sem PNG intermediário do GPUI. A comparação roda na CPU sobre os buffers
RGBA e as referências Web locais. Em `full` a contagem exata é informativa e
continuam valendo as regras visuais e a base. O relatório localiza também
uma área de alto contraste (8 × 8 pixels físicos com diferença de pelo menos
128 em algum canal RGB em cada pixel). O portão verifica inserção ou remoção
de retângulo uniforme desse porte sobre fundo liso com borda de fundo de
um pixel, mesmo se a busca de manchas o fundir com uma letra próxima.
Na contagem RGBA, a área de popup detectada de qualquer lado entra nos dois,
com a cor original, para não contar como diferença o preto da máscara.
Em `exact` qualquer canal divergente no recorte comum ou diferença de tamanho
físico reprova. Código 4 indica divergência exata sem outra falha, e 1 indica
falha do portão ou execução. A aprovação de `full` fica independente.
Abra `target/parity/exact/index.html` (ou `target/parity/inkdiff/index.html`
para o último lote do portão). Cada pasta de página e tema tem `pixels.json`
e `report.md`. Os PNGs de diagnóstico mostram Web, GPUI, diferença absoluta
e diferença ampliada. O fundo ao redor do exemplo é mascarado, preservando
halos e popups selecionados dentro da margem. Os tamanhos são comparados a
200% e a contagem cobre a área em comum. A auditoria não atesta a janela
inteira, outros DPIs ou estados sem referência. Uma diferença de suavização
também conta. Não aprovar desvios automaticamente a partir desse relatório.
**Telas sem original** (extensões, apps): lei do design do coss em
`tools/parity/design-rules.mjs` (`node tools/parity/design.mjs pages` calibra
nas páginas do coss; o Zapzap usa o mesmo motor).
Mudou duração ou tempo de algo? Procure o roteiro que o mede (`dwell`,
`click-glide` em `src/script.rs`). Toda mudança visível entra em "Não lançado"
no `CHANGELOG.md`.

Investigar: `tools/dev.ps1 gate -Only NOME [-Script 'passos']` (roteiros em
`docs/src/gate.rs`, passos em `src/script.rs`), `shot`/`run`/`crop`/`pixels`.

## Sessão

- **Uma sessão por tarefa** (decisão do usuário de 30/11/2026). Retome pelo
  bloco "Retomar" e pela entrada mais recente de `..\zapzap\docs\session-handoff.md`
  (a passagem de sessão dos dois repositórios) e escreva a sua lá ao terminar.
- **Ler e escrever sem gastar contexto**: `rg` e Read por trecho, sem reler o que
  já está no contexto; Edit no trecho, nunca o arquivo inteiro reescrito; nada de
  `patch_*.py` nem script longo dentro do comando; olhe recortes (`crop`), não
  capturas inteiras; a fonte do coss vem de `tools/dev.ps1 coss`, nunca de clone
  temporário. Detalhes na skill `coss-parity`.

## Regras

- Todo componente, token, fonte ou página da documentação segue a skill
  `coss-parity` (`.claude/skills/coss-parity/SKILL.md`): ler a fonte original
  em `cosscom/ui`, medir no Chrome com `tools/parity/chrome-probe.js`, conferir
  as capturas (`tools/dev.ps1 shot`, `pixels`) e registrar diferenças entre
  navegador e GPUI na página "Browser vs GPUI" (`docs/src/pages/rendering.rs`).
- **Reaproveitar antes de criar** (decisão do usuário de 02/12/2026, depois de
  a lista da busca recriar a rolagem e a linha de conversa): antes de criar
  qualquer peça, procure se já existe uma que sirva, começando pelo dono do
  papel em `tools/gate/roles.json`. **Regra anti duplicação**: cada papel
  (lista rolável → `ItemList`/`ScrollArea`; linha com foto, título e descrição
  → `ConversationRow`; botão; menu/popup; campo; badge) tem um componente dono,
  e montá-lo à mão fora do dono reprova (`tools/gate/roles.mjs`, no `quick` e
  no `full`, aqui e no Zapzap). Duplicação de propósito vira exceção, com o
  motivo, na própria lista; exceção que deixa de aparecer também reprova.
- **Regra do espaço da barra** (02/12/2026): em toda área com rolagem, o
  destaque de hover, a seleção e o foco de uma linha não entram no espaço da
  barra (da trilha até a borda, 10 px). `coss_gpui::bar_space` confere a cena
  depois de todo passo de todo roteiro sem janela, e o passo `bar-sweep` passa
  o ponteiro por cada linha (roteiros `bar-*` em `docs/src/gate.rs`). Lista
  nova de linhas usa o `ItemList`, que já deixa o espaço livre.
- **Porte é conversão do código-fonte** (regras na seção "Regras do porte"
  da skill `coss-parity`): converter o `.tsx` e o particle classe por classe, com
  estados, transições e o comportamento do Base UI; exemplos montados só com
  componentes já portados (amplie o componente em vez de desenhar à mão);
  "Not ported" de cada página sempre em dia. Nunca recriar olhando o site.
- Use sempre o GPUI re-exportado em `coss_gpui::kit`. GPUI Kit fixado com `=`.
- **O gpui-anjos é opcional** (decisão do usuário de 28/12/2026): sem o recurso
  `gpui-anjos`, o crate compila com o GPUI oficial. Tudo o que só existe no fork
  passa por `src/engine.rs`, com um caminho comum ao lado; nenhum outro módulo
  chama o fork direto. O `full` compila e abre `tools/gate/no-fork`, um app sem
  o patch. A documentação e os portões rodam com o recurso ligado.
- O GPUI deles vem do fork público `adeuan-anjos/gpui-anjos`, branch `gpui-0.3`, com o commit
  fixado por `rev` no `[patch.crates-io]` e no README (os dois mudam juntos).
  Correções no GPUI e atualizações dele seguem a skill `gpui-anjos`
  (`.claude/skills/gpui-anjos/SKILL.md`); nada de PR para o Zed.
- Cópias temporárias (clone do fork, worktree de agente) compilam com
  `CARGO_TARGET_DIR` em `D:\cargo-temp\<nome>`, nunca no `%TEMP%` (disco C),
  e são apagadas com a pasta do `target` ao terminar (skill `gpui-anjos`).
- **Versões por tag** (decisão do usuário de 28/11/2026): o Zapzap importa o
  coss-gpui por `git` + `tag = "vX.Y.Z"`, nunca por caminho ou branch.
  Lançar uma versão, levá-la ao Zapzap ou testar lá antes da tag segue a skill
  `coss-release` (`.claude/skills/coss-release/SKILL.md`).
- Entrega da documentação ao usuário: `tools/dev.ps1 deliver` troca o
  `Desktop\coss-gpui-docs.exe` como num hot reload (fecha só esse processo,
  copia, confere o hash, abre; decisão do usuário de 28/11/2026).
- O app `docs/` (crate `coss-gpui-docs`) é a vitrine e o banco de testes
  visuais. Cada componente tem página com todos os exemplos do `.mdx` original.
  Não o abra com `cargo run` durante o trabalho (a janela aparece na frente do
  usuário): `tools/dev.ps1 shot` e `run` abrem fora da tela.
- Não controle o desktop do usuário: capture só janelas abertas pelos scripts.
  Para conferir Menu, Popover e Tooltip abertos, use `COSS_DOCS_OPEN`
  (`tools/dev.ps1 shot -Open <id>`), não cliques simulados.
- Auditorias independentes (Neon e Astra) seguem a skill `consultar-modelos`
  (`.agents/skills/consultar-modelos/SKILL.md`), sempre com
  `--orquestrador claude`; confira cada achado no código antes de agir.
- Licenças: código do coss ui (MIT, aviso em `LICENSE`), Cal Sans
  (OFL-1.1, `assets/fonts/OFL.txt`), ícones Lucide (ISC).
