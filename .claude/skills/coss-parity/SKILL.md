---
name: coss-parity
description: Portar um componente do coss ui (coss.com/ui) para o coss-gpui convertendo o código-fonte (.tsx, particles dos exemplos, comportamento do Base UI) classe por classe, montar os exemplos da documentação só com componentes já portados e provar que ficou pixel perfect contra o site, medindo no Chrome e nas capturas do app de documentação. Use ao criar ou alterar qualquer componente, exemplo, token de tema, fonte ou página da documentação do coss-gpui, e sempre que alguém notar diferença visual ou de comportamento entre o coss-gpui e o coss ui.
---

# Paridade com o coss ui

O coss-gpui é uma conversão, não uma reinterpretação: medidas, cores e
comportamento vêm do código-fonte do coss ui. "Parece igual" não basta; cada
valor é conferido com o que o Chrome calcula e com os pixels que o GPUI pinta.
Caminhos relativos à raiz do repositório coss-gpui.

## Comandos

Tudo por `tools/dev.ps1` (sem argumentos mostra a ajuda):

| Momento | Comando |
|---|---|
| Durante o trabalho | `tools/dev.ps1 quick` (fmt, clippy, portão sem janela do que o diff afeta) |
| Antes de entregar ou commitar | `tools/dev.ps1 full` (fmt --check, clippy, `cargo test` com as travas de classes e origem, portão completo com pixels do chat contra o site) |
| Entregar a documentação ao usuário | `tools/dev.ps1 deliver` (troca o `Desktop\coss-gpui-docs.exe`) |
| Lançar uma versão | `tools/dev.ps1 release` (skill `coss-release`) |
| Medir e capturar | `tools/dev.ps1 pixels PÁGINA`, `shot`, `sheet`, `run`, `measure`, `bench` |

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
    | a caixa bate, mas o desenho dentro dela está fora do lugar | `tools/dev.ps1 pixels PÁGINA` (tinta, superfícies, detalhe fraco, estados, animações em loop) |
    | uma classe do original não virou código | `cargo test --test classes` |
    | estilo que o original não tem | `cargo test --test classes` (`extra_styles_are_declared`) |
    | medir só o que se escolheu | `tools/parity/regions.mjs` lista sozinho todos os alvos de interação |

    Como cada um funciona e o que já pegou: [references/gates.md](references/gates.md).

Para revisar vários componentes de uma vez, mande agentes só de leitura
comparar `.tsx` + particles com o `.rs` e a página (achados com arquivo:linha
e a classe original), e confira cada achado antes de corrigir.

## Fluxo

1. **Ler a fonte original** em `cosscom/ui` (nunca de memória): componente,
   `.mdx`, particles, keyframes e tema. Caminhos e conversão do Tailwind:
   [references/measuring.md](references/measuring.md).
2. **Medir o original no Chrome** com `tools/parity/chrome-probe.js` (ou
   `chrome-probe-tree.js` para compostos), nos dois temas.
3. **Implementar**: medidas em `const fn metrics()`, cores em `Theme`
   (`src/theme.rs`), componente em `src/<nome>.rs` com o `.tsx` no topo,
   página em `docs/src/pages/<nome>.rs` na ordem do `.mdx` (todos os exemplos,
   aba Code igual ao desenho, "Not ported"), registro em `docs/src/page.rs`,
   tabela do `README.md`.
4. **Conferir no app** sem tocar no desktop: `tools/dev.ps1 quick` a cada
   mudança, capturas e medidas (`shot`, `sheet`, `run`, `measure`) conforme
   [references/measuring.md](references/measuring.md), com os critérios de aceite de lá.
5. **Diferenças entre navegador e GPUI**: compense no componente e registre na
   página "Browser vs GPUI" (`docs/src/pages/rendering.rs`). Armadilhas já vistas:
   [references/gpui-pitfalls.md](references/gpui-pitfalls.md); leia antes de entregar.
6. **GPUI modificado**: correções no próprio GPUI vão para o fork
   `adeuan-anjos/gpui-anjos` (skill `gpui-anjos`); nada de PR para o Zed.
7. **Antes de entregar**: `tools/dev.ps1 full` sem falha, folhas claro e escuro
   olhadas uma a uma, "Browser vs GPUI" e README em dia.

## Extensões e portão de comportamento

O `pixels` só compara o que tem original no site. Extensão (o que não existe no
coss.com: anexos do chat, `ChatHistory`) e comportamento passam pelo portão
(`docs/src/gate.rs`, `tools/dev.ps1 quick`/`full`). Antes de escrever uma extensão:
regras com números na página ("Layout rules") e em `docs/src/contracts.rs`, cada
parte marcada com `coss_gpui::probe::here`, contrato que reprova o defeito, roteiro
com o gesto e o estado esperado. Downloads (fontes, ferramentas) só com
autorização do usuário: informe arquivo, origem e tamanho.

Regras do portão (decisões de 29 e 30/11/2026; por que cada uma existe em
[references/gates.md](references/gates.md)):

1. **Comportamento também se porta do fonte**: cada tratador e efeito do `.tsx`
   (`onClick`, `scrollIntoView`, `setTimeout`, foco) vira código; sem original,
   a regra com números vem antes.
2. **Toda parte com gesto é marcada** (`probe::here_interactive`) junto do
   tratador; sem tratador, nada de aparência clicável (nada de `on_click(|_, _, _| {})`).
3. **O portão decide o que exercitar**: cobertura de todo tipo de parte com gesto,
   gesto sem efeito reprova, rolagem que salta reprova.
4. **Uma suíte só** (`script::CONVERSATION_SUITE`) para a página de referência e
   para o app (`scripts/frontend.ps1` no Zapzap). Integração nova passa na suíte,
   não copia a página de exemplo. Toda peça que o app precisa tem roteiro.
5. **Controle positivo**: ao criar ou mudar uma regra do portão, reintroduza o
   defeito, confira que ela reprova, desfaça.
6. **Auditoria Neon + Astra** (`consultar-modelos`, `--task adversaria`) ao
   terminar uma extensão ou integração; cada achado conferido no código. Sem cota de
   um deles, outro modelo de outra família, dito ao usuário.
7. **Interação de verdade, quadro a quadro**: arrastar a barra até o alto, o meio
   e o fim (`drag-thumb`), rolar rápido (`fling`), soltar sem mexer na tela.
8. **Tempo para a pessoa acompanhar**: duração mínima de animação (`click-glide … MIN`)
   e tempo de destaque (`dwell`).
9. **Dados de exemplo completos**: cada estado do componente aparece neles.
10. **O ponteiro só não muda caixa nenhuma** (`hover-part`, `hover-all`).
11. **Abrir e cancelar não desloca nada** (`rigid`/`end-rigid`).
12. **Cópia tem o conteúdo da origem** (`reply-check`); o corpo vem da mesma função
    nos dois lugares, com ids próprios.
13. **Centralização medida na tinta** (`ink`, `ink-center`), na janela real.
14. **A suíte roda em toda forma** que o app desenha (grupo e conversa individual);
    temporizadores do app de exemplo ficam desligados nos roteiros.
15. **Esperar pela condição, não pelo relógio**; a observação que é a garantia não encolhe.
16. **Toda a lógica roda sem janela** (`coss_gpui::headless`); a janela real fica
    com a tinta e os pixels contra o site. Animação lê a hora por
    `coss_gpui::clock::instant()`/`since()`, nunca `Instant::now()`; configuração
    de página por `coss_gpui::script::var`. Roteiro novo: na lista de `gate.rs` e
    com entrada em `tools/gate/map.json`.
