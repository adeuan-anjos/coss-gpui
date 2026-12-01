# Diagnóstico de tokens do port (30/11/2026)

Medição feita nos históricos do Claude Code; propostas em ordem de ganho no fim. Pesquisa: [pesquisa-sol.md](pesquisa-sol.md). Revisão: [revisao-astra.md](revisao-astra.md).


Fonte: históricos do Claude Code (jsonl) das 3 sessões encadeadas do port (bea615b2, 804ff41d, e174ff01),
~3 dias, 6.199 chamadas à API. Números exatos da API: saída 5,43 M tokens (raciocínio 1,75 M = 32% da saída),
leitura de cache 2,52 bilhões (cada chamada relê o contexto inteiro; média 407 k por chamada).
Crescimento real do contexto somado (soma dos aumentos entre chamadas): 11,1 M tokens, em 15 janelas
(14 compactações; pico 966 k). Custo fixo no início de cada janela: ~78 k tokens (prompt do sistema,
ferramentas, AGENTS.md, memória, lista de skills).

## Para onde vai o contexto (11,1 M; texto estimado por caracteres e calibrado com a saída exata)

| Tipo | Tokens | % |
|---|---|---|
| Saída escrita pelo agente (exata, sem raciocínio): arquivos inteiros com Write (425 chamadas, 76 reescritas do mesmo arquivo, 13+ scripts patch_*.py) ~1,5 M; texto dos comandos (scripts Python/heredoc inline, caminhos longos) ~1,7 M; texto ao usuário ~0,25 M | 3,7 M | 32% |
| Raciocínio do agente (exato) | 1,75 M | 15% |
| Leitura de código do projeto (cat/sed/Read em blocos grandes; 147 releituras do mesmo arquivo = 0,26 M) | 1,4 M | 12% |
| Busca/listagem (grep -n com contexto, ls, wc) | 0,7 M | 6% |
| Screenshots e imagens (464; 371 PNG inteiros lidos com Read) | 0,7 M | 6% |
| Fonte do coss (21 clones do cosscom/ui em pastas temporárias + cat dos .tsx/.mdx/particles) | 0,42 M | 4% |
| Código do GPUI Kit no ~/.cargo/registry (descobrir API com sed) | 0,37 M | 3% |
| Saída do portão e do cargo (portão: 213 execuções, média 300 tokens: já filtrado) | 0,56 M | 5% |
| Skills/AGENTS.md (lista de skills por janela, instruções, releituras da coss-parity: 11x) | 0,35 M | 3% |
| Custo fixo por janela, resumos de compactação, mensagens enfileiradas, anexos | 1,2 M | 11% |
| Relatórios de subagentes e do Astra/Neon no contexto principal | 0,04 M | <1% |

Subagentes (fora do contexto principal): 21 subagentes, 1.306 chamadas, 1,1 M tokens de saída.

## Tempo
Ferramentas: portão/scripts de teste ~470 min, cargo ~110 min, resto < 60 min (sessões 804ff41d + e174ff01).

## Exemplos concretos
- Releitura: coss-parity/SKILL.md lida 11 vezes (63 k); src/chat_media.rs 10 vezes (27 k); inkdiff.mjs 11 vezes.
- Leitura grande: `sed -n 470,1121p src/scroll_area.rs` (7 k), `cat docs/src/app.rs` (6 k), `cat src/button.rs` (4,5 k),
  `cat chat-preview.tsx` (7 k), `cat src/lib.rs src/theme.rs src/icon.rs` (3,3 k).
- GPUI Kit: `sed -n 80,400p gpui-base-0.11.0/src/lib.rs`, `cat .../input/mod.rs .../textarea/mod.rs` (3,3 k cada).
- Write de arquivos inteiros: docs/src/pages/chat_demo.rs (15 k), src/script.rs (14 k), frontend conversation.rs (10 k).
- O script `tools/parity/fetch-coss.ps1` (clone parcial em target/coss-src + manifesto de classes) já existe, mas
  AGENTS.md e a SKILL não o citam: as sessões clonaram de novo 21 vezes.

## Fluxo de port observado
Rodada "portar outros componentes" (16 componentes: avatar, badge, group, input, input-group, kbd, label, menu,
popover, scroll-area, skeleton, switch, textarea, toggle, tooltip, chat): 89 min, 454 chamadas, 906 k de contexto
(~57 k e ~6 min por componente na primeira passada). Na rodada: GPUI Kit 66 k, fonte do coss 41 k, código do projeto
46 k, busca 20 k, Write 134 k, 40 imagens (~60 k), auditoria 12 k. Botões: 15 min, 123 k. Chat: ~3 h 50, ~1,5 M.
Depois da primeira passada vieram rodadas de correção pedidas pelo usuário (cursor do input 35 min/406 k; animação
do switch 32 min/298 k; disabled do botão 11 min/91 k; skeleton 59 min/319 k): o retrabalho custou mais que o port.

Passos que se repetem a cada port: reler skill e AGENTS; clonar o coss; achar .tsx, .mdx, particles e dependências;
ler o GPUI Kit para achar a API; ler um componente já portado como modelo; escrever componente + página +
registro (page.rs, lib.rs, README, map.json, origin.rs); compilar/clippy em ciclos; medir no Chrome; capturar e
comparar imagens; auditoria Neon/Astra.

## O coss distribui por registro no estilo shadcn
`apps/ui/public/r/<nome>.json` (610 itens, `@coss/<nome>`): conteúdo dos arquivos, `dependencies`,
`registryDependencies` (árvore de dependências, ex.: button -> @coss/spinner), `cssVars` por tema e, nos particles
(`p-button-1.json`), `categories` (a qual componente pertence). Há também `registry.json`, `public/llms.txt`,
docs em Markdown (`coss.com/ui/docs/components/<nome>.md`) e skills de agente (`apps/ui/skills/coss`,
`references/primitives/<nome>.md`, 2-5 KB cada).

## Propostas (ordem de ganho)

| # | Proposta | Ganho estimado | Esforço | Risco |
|---|---|---|---|---|
| 1 | Uma sessão por tarefa, retomando pela passagem de sessão | contexto começa em ~78 k, não ~400 k; custo total -50 a -60% | nenhum | baixo |
| 2 | Validar cada componente antes do próximo: pixels contra o site em todas as páginas portadas | cada correção evitada = 91-406 k; ~20-30% das sessões de port | médio-alto | melhora |
| 3 | Esqueleto gerado (`tools/dev.ps1 new`) + Edit em vez de reescrever | ~0,8 M (7%) | médio | baixo |
| 4 | Fonte do coss local no SHA do manifesto (`tools/dev.ps1 coss`) | ~0,4-0,6 M (4-5%) | baixo | baixo |
| 5 | Regra de escrita: Edit, nada de patch_*.py nem heredoc longo | ~0,5 M (4-5%) | baixo | nenhum |
| 6 | Recortes na escala original em vez de capturas inteiras | ~0,45 M (4%) | baixo | baixo |
| 7 | API do GPUI Kit por símbolo; investigação de API em subagente | ~0,2 M (2%) | baixo-médio | baixo |
| 8 | Ler por trechos, sem releitura; skill enxuta no fluxo comum | 2-3% | baixo | baixo |
| 9 | Plugins sem uso desligados no projeto | ~1% | trivial | nenhum |

Não fazer: baixar o esforço de raciocínio, resumir a fonte do coss, reduzir a resolução para julgar pixels,
afrouxar `PENDING_*`, um subagente por arquivo, filtrar ainda mais a saída de comandos.

## Medição depois das propostas (01/12/2026)

Mesma tarefa ("portar o Alert do coss, com página e exemplos", sem dizer como validar), subagente sem
contexto numa cópia de trabalho, mesmas restrições (site do coss bloqueado, dependências já compiladas).

| | Antes (f5a2b14) | Depois, 1ª | Depois, 2ª (com largura pelo registro) |
|---|---|---|---|
| Tempo | 7,5 min | 10,1 min | 6,2 min |
| Chamadas | 65 | 84 | 52 |
| Contexto final | 206 k | 188 k | 168 k (-18%) |
| Contexto acrescentado | 149 k | 131 k | 112 k (-25%) |
| Saída (raciocínio) | 36 k (14 k) | 50 k (14 k) | 32 k (9 k) |
| Tokens processados | 9,6 M | 11,2 M | 6,5 M (-33%) |
| Largura dos exemplos | errada (`None`, o site usa `w-full`) | certa | certa (gerada) |

Uma amostra por coluna: a variação entre rodadas é grande (a 1ª "depois" gastou 10 min
investigando a largura dos exemplos, o que levou ao `Preview.width` gerado pelo registro).
Pixels pendentes nas três (site bloqueado).
