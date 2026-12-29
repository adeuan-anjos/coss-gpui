---
name: coss-parity
description: Portar um componente do coss ui (coss.com/ui) para o coss-gpui convertendo o código-fonte (.tsx, particles dos exemplos, comportamento do Base UI) classe por classe, montar os exemplos da documentação só com componentes já portados e provar que ficou pixel perfect contra o site, medindo no Chrome e nas capturas do app de documentação. Use ao criar ou alterar qualquer componente, exemplo, token de tema, fonte ou página da documentação do coss-gpui, e sempre que alguém notar diferença visual ou de comportamento entre o coss-gpui e o coss ui.
---

# Paridade com o coss ui

O coss-gpui é uma conversão, não uma reinterpretação: medidas, cores e
comportamento vêm do código-fonte do coss ui. "Parece igual" não basta; cada
valor é conferido com o que o Chrome calcula e com os pixels que o GPUI pinta.
Caminhos relativos à raiz do repositório coss-gpui.

## Régua congelada durante ports

Uma sessão de port usa a versão fixa da ferramenta, das referências e das exceções. Mudanças no comparador, na cobertura, nos limites ou nas aprovações exigem sessão própria. Pronto exige execução completa e zero ocorrência nova ou agravada. Dívida histórica só vale na peça, exemplo, estado, tema, propriedade e referência aprovados. Uma ocorrência que desaparece é resolvida. Falha de execução ou saída obrigatória ausente reprova.

## Comandos

Tudo por `tools/dev.ps1` (sem argumentos mostra a ajuda):

| Momento | Comando |
|---|---|
| Ver o que portar (fonte local, dependências, exemplos na ordem) | `tools/dev.ps1 coss NOME` (`--source` com o código; `coss -Fetch` busca a cópia uma vez) |
| Começar um componente | `tools/dev.ps1 new NOME` (esqueleto, página com um exemplo pendente por particle, registros) |
| Achar uma API do GPUI/Kit | `tools/dev.ps1 kit NOME` (definição e usos no coss-gpui) |
| Durante o trabalho | `tools/dev.ps1 quick` (fmt, clippy, portão sem janela do que o diff afeta) |
| A cada mudança num componente (< 1 min) | `tools/dev.ps1 component NOME [-Region ID] [-Theme T] [-Known]`: só a página dele contra o coss (um tipo: só os trechos em que a peça aparece), os roteiros e testes dele; extensão roda os contratos. Cada diferença sai com a peça, o valor do coss, o nosso, a diferença, a causa candidata (`arquivo:linha`; a linha que você mudou vem primeiro) e o comando que repete só aquele exemplo; a caixa que cresceu vem antes das peças que ela empurra. Peça compartilhada mudada (tema, estilo, Scroll Area): o aviso diz quais componentes conferir no `full`. Relatório em `target/component/NOME.md` |
| Fechar cada componente, antes do próximo | `cargo test --test classes --test origin`, `tools/dev.ps1 pixels PÁGINA` (roda também com jogo aberto), `crop` dos estados que mudaram |
| Antes de commitar ou entregar | `tools/dev.ps1 quick` (ou `component NOME`) |
| No push ou PR (o gancho do Git chama sozinho) | `tools/dev.ps1 push` (portão completo: fmt --check, clippy, `cargo test`, comparação com o site das páginas que mudaram) |
| Entregar a documentação ao usuário | `tools/dev.ps1 deliver` (troca o `Desktop\coss-gpui-docs.exe`) |
| Lançar uma versão | `tools/dev.ps1 release` (skill `coss-release`) |
| Capturar e medir | `shot`, `sheet`, `run`, `crop`, `measure`, `bench` |

## Regras do porte (não negociáveis)

Decisão do usuário (28/11/2026), depois de uma rodada de bugs que vieram de
recriar componentes olhando o site em vez de converter o código:

1. **Converta o `.tsx`, não o que aparece na tela.** Antes de escrever, abra o
   componente e o particle do exemplo (passo 1) e converta **classe por
   classe**, inclusive as que só valem num estado: `hover:`, `active:`,
   `data-pressed:`, `data-checked:`, `has-*`, `in-*`, `focus-visible:`,
   `dark:`, `before:`/`after:`, `not-*`, `sm:`. Nenhuma classe some sem virar
   código ou item de "Not ported".
2. **Transições e animações fazem parte do porte.** Converta propriedade,
   duração, atraso e curva: `transition-*` do Tailwind = 150 ms com
   `cubic-bezier(.4,0,.2,1)` (`style::ease`); `[transition:translate_.15s,…]`
   sem curva = `ease` do CSS (`style::css_ease`). Use `style::Transition`
   (volta do valor atual se o alvo muda no meio, pede quadros só enquanto anda).
   Sem `transition` no original, nada anima (o `MenuPopup` não tem fade).
3. **Exemplos da documentação são portes dos particles**
   (`registry/default/particles/p-<nome>-N.tsx`): mesmos componentes, props,
   textos, ícones, larguras (`max-w-*`, `w-64`) e comportamento (o
   `p-skeleton-1` troca o skeleton pelo cartão depois de 3 s).
4. **Monte com os componentes já portados.** Onde o original usa `<Button>`,
   `<Separator>`, `<Badge>`, `<Switch>`, `ScrollArea`, use os do coss-gpui;
   nunca uma `div` desenhada à mão, rolagem própria ou indicador próprio. Se o
   componente portado não aceita o que o exemplo precisa (o `<Badge>` dentro
   do `<Button>`), **amplie o componente**, não contorne no exemplo. Peças
   repetidas entre componentes ficam num lugar só (o trilho do Switch em
   `switch::switch_parts`, usado também pelo `MenuCheckboxItem variant="switch"`).
5. **Ícones e SVGs vêm do fonte.** O coss tem traços próprios (o "✓" de
   Menu/Checkbox/Select é `M5.252 12.7 10.2 18.63 18.748 5.37`, não o `check`
   da Lucide); ícones Lucide novos vêm do `lucide-static` da mesma versão.
6. **`className` segue o `tailwind-merge`.** Uma classe passada pelo exemplo
   substitui a do componente *e* as que conflitam com ela: `text-base` no
   `PopoverTitle` troca o `text-lg` e também derruba o `leading-none` (linha
   de 24 px).
7. **Comportamento padrão do Base UI conta**, mesmo sem classe: Menu é modal
   (clique fora só fecha; nada por baixo reage nem rola), `sideOffset` 4,
   `collisionPadding` 5, `data-pressed` no gatilho aberto, abrir pelo teclado
   destaca o primeiro item (↑: o último), foco acompanha o hover entre níveis,
   Esc fecha só o submenu mais fundo, atrasos de hover. Confira na
   documentação do Base UI quando o `.tsx` não disser.
8. **O navegador também é fonte.** O que o CSS não declara mas o Chrome faz
   precisa existir: a alça de redimensionar do `<textarea>` (`resize: vertical`
   do preflight), a barra de rolagem nativa de `overflow-y-auto` (aqui:
   `ScrollArea` com `.vertical(true)`/`.scrollbar_gutter(true)`, ao lado do
   conteúdo), `<label>` que foca o campo, texto que quebra na largura.
9. **"Not ported" sempre em dia.** Toda página tem a seção; tudo o que não foi
   convertido está lá, e o que passou a ser convertido sai de lá na mesma
   mudança.
10. **Prove com o mesmo gesto nos dois lados.** Cada exemplo interativo: o
    mesmo roteiro em `run-script.ps1` e no Chrome (passo 4), e comparação de
    pixels com zoom (`computer` `zoom` no Chrome, recorte ampliado da captura).
    Estados que o mouse não alcança no site (foco, `:active`) se forçam com a
    ferramenta de JavaScript (`el.focus()`).

11. **Componente que o coss não tem** (decisão do usuário de 28/11/2026, o
    Item): monte-o só com componentes e funções **já portados**; outra
    biblioteca (o shadcn/ui) serve **só de referência** de anatomia e
    espaçamento, nunca de conteúdo (nomes, textos, dados de exemplo).
    Copiar as classes de um componente do coss **ainda não portado** é o
    mesmo que desenhar à mão: porte esse componente primeiro (com página e
    exemplos) e chame a função dele (`frame::panel_surface`,
    `style::focus_visible_ring`). Antes de escrever estilo, faça a tabela
    "parte → componente portado" no comentário do módulo; parte sem módulo
    portado = porte pendente, não código novo. O módulo diz
    "**Não existe no coss ui**" e cita a referência; a página diz só "Not
    part of coss ui" e de quais peças portadas é feito, sem nomear a outra
    biblioteca.
12. **Nada do coss muda de desenho** (decisão do usuário de 30/11/2026,
    depois de a resposta virar uma barra no estilo do WhatsApp por um pedido
    descrito como "o WhatsApp faz assim"). Portar é reproduzir o que o coss
    tem; um bug se corrige **dentro do desenho original** (a coluna do
    avatar da `ChatReplyPreview` seguindo a regra do `ChatMessageLayout`, o
    anexo subindo com a mensagem), nunca trocando o desenho. Se um aplicativo
    precisar de algo diferente, isso vira uma **variante** do componente
    (opção marcada como extensão, com o original intacto e igual ao site), e
    **antes de criá-la, diga ao usuário por que ela é necessária** e espere a
    resposta. Um pedido que descreve outro produto não é ordem de trocar o
    desenho: pergunte.
13. **A trava `tests/origin.rs` roda com `cargo test`**: todo módulo declara
    o `.tsx` que porta (ou que é extensão); extensão não pode desenhar
    superfície (sombra, reflexo, cor literal, `theme.border`, `theme.muted`);
    a documentação não pode ter conteúdo de outra biblioteca; o anel de foco
    só sai de `style::focus_ring`/`focus_ring_at`; linha de 1 px com cor é a
    `Separator` (exceção só onde o `.tsx` desenha a linha sem ela, com o
    motivo na lista); e `with_alpha(x, x.a * f)` (opacidade aplicada duas
    vezes) reprova. Não afrouxe as listas para passar: mova a peça para o
    componente portado dono dela.

14. **Gates genéricos** (28/11/2026): um gate pega o *padrão* do erro, nunca
    um caso. Achado se corrige na peça portada que o causa, nunca afrouxando a
    tolerância ou as listas `PENDING_*` de `tests/classes.rs`.

    | Padrão do erro | Gate |
    |---|---|
    | caixa, cor, raio, borda, sombra, tinta do texto, centralização ou animação diferente do site, em qualquer estado | `tools/dev.ps1 numbers compare PÁGINA` (números do coss guardados; sem navegador; no `quick`) |
    | a caixa bate, mas o desenho dentro dela está fora do lugar | `tools/dev.ps1 pixels PÁGINA` (tinta, superfícies, detalhe fraco, estados, animações em loop) |
    | uma classe do original não virou código | `cargo test --test classes` |
    | estilo que o original não tem | `cargo test --test classes` (`extra_styles_are_declared`) |
    | medir só o que se escolheu | `tools/parity/regions.mjs` lista sozinho todos os alvos de interação |
    | hover, seleção ou foco de uma linha entra no espaço da barra de rolagem | `coss_gpui::bar_space` depois de todo passo de todo roteiro sem janela, e `bar-sweep` (roteiros `bar-*`) |
    | papel montado à mão fora do componente dono (lista, linha de conversa, botão, menu, campo, badge) | `node tools/gate/roles.mjs` (registro e exceções com motivo em `tools/gate/roles.json`; no `quick`, no `full` e no Zapzap) |

    Como cada um funciona e o que já pegou: [references/gates.md](references/gates.md).

Para revisar vários componentes de uma vez, mande agentes só de leitura
comparar `.tsx` + particles com o `.rs` e a página (achados com arquivo:linha
e a classe original), e confira cada achado antes de corrigir.

## Ler e escrever sem gastar contexto

Medido em 30/11/2026: o que mais enche o
contexto é o que o agente escreve e relê, não a saída dos comandos.

- **Escrever**: arquivo novo com Write; arquivo existente com Edit no trecho,
  nunca reescrito inteiro. Nada de `patch_*.py`, `sed -i` em massa ou script
  longo dentro do comando: o que se repete vira subcomando de `tools/dev.ps1`.
- **Ler**: `rg -n` para achar, depois Read com `offset`/`limit` no trecho. Não
  releia o que já está no contexto (só depois de mudar ou de uma compactação).
  A fonte do coss se lê inteira e original (`coss NOME --source`): nunca resumo.
- **API do GPUI/Kit**: `tools/dev.ps1 kit NOME`; dúvida maior (como o Kit faz
  X) vai para um subagente só de leitura, com briefing curto e resposta em
  `arquivo:linha`.
- **Imagens**: olhe recortes (`tools/dev.ps1 crop -Id ID` ou `-Rect`), na
  escala original; captura inteira só para a folha final, uma vez por tema.
- **Saída**: os scripts já resumem e gravam o log completo; leia o log por
  trecho (`rg` no arquivo) só quando o resumo não basta.

## Fluxo

0. **Antes de criar qualquer peça, procure se já existe uma que sirva**
   (02/12/2026): o dono do papel em `tools/gate/roles.json`, depois `rg` em
   `src/`. Peça nova só quando nada serve, com o motivo; lista de linhas usa o
   `ItemList`, linha com foto e título usa a `ConversationRow`.
1. **Ler a fonte original** (nunca de memória): `tools/dev.ps1 coss NOME`
   (componente, dependências do registro portadas ou não, exemplos do `.mdx` na
   ordem) e `--source` para o código. Dependência não portada: porte antes
   (regra 11). Tema e keyframes: [references/measuring.md](references/measuring.md).
2. **Medir o original no Chrome** com `tools/parity/chrome-probe.js` (ou
   `chrome-probe-tree.js` para compostos), nos dois temas.
3. **Esqueleto e conversão**: `tools/dev.ps1 new NOME` cria `src/<nome>.rs`, a
   página com um exemplo pendente por particle (na ordem e sob os títulos do
   site: os pares de pixels saem sozinhos) e os registros. Converta: medidas em
   `const fn metrics()`, cores em `Theme` (`src/theme.rs`), cada particle no
   lugar do seu `pending` (aba Code igual ao desenho), tirando-o de "Not
   ported". `cargo test --test classes` lista as classes que faltam.
4. **Fechar o componente antes do próximo** (as correções depois da entrega
   custaram mais que o porte): travas de classes e origem, `tools/dev.ps1
   pixels PÁGINA` nos dois temas (roda também com jogo aberto, só mais devagar), recortes dos estados e gestos, critérios de aceite de
   [references/measuring.md](references/measuring.md).
5. **Diferenças entre navegador e GPUI**: compense no componente e registre na
   página "Browser vs GPUI" (`docs/src/pages/rendering.rs`). Armadilhas já vistas:
   [references/gpui-pitfalls.md](references/gpui-pitfalls.md); leia antes de entregar.
6. **GPUI modificado**: correções no próprio GPUI vão para o fork
   `adeuan-anjos/gpui-anjos` (skill `gpui-anjos`); nada de PR para o Zed.
7. **Antes de entregar**: `tools/dev.ps1 quick` sem falha (o portão completo, com os
   pixels contra `tools/gate/pixels-baseline.json`, roda no push), folhas claro e
   escuro, "Browser vs GPUI", `docs/components.md` e README em dia.

## Extensões e portão de comportamento

O `pixels` só compara o que tem original no site. Extensão (o que não existe no
coss.com: anexos do chat, `ChatHistory`) e comportamento passam pelo portão
(`docs/src/gate.rs`): antes de escrever uma, leia as 16 regras em
[references/extensions.md](references/extensions.md) (regras com números,
`probe::here`, contrato que reprova o defeito, roteiro, auditoria Neon + Astra).
Downloads (fontes, ferramentas) só com autorização do usuário.
