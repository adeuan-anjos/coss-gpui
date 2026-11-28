---
name: coss-parity
description: Portar um componente do coss ui (coss.com/ui) para o coss-gpui e provar que ficou pixel perfect contra o site, medindo no Chrome e nas capturas do app de documentação. Use ao criar ou alterar qualquer componente, token de tema, fonte ou página da documentação do coss-gpui, e sempre que alguém notar diferença visual entre o coss-gpui e o coss ui.
---

# Paridade com o coss ui

O coss-gpui é uma conversão, não uma reinterpretação: medidas, cores e
comportamento vêm do código-fonte do coss ui. "Parece igual" não basta; cada
valor é conferido com o que o Chrome calcula e com os pixels que o GPUI pinta.
Caminhos relativos à raiz do repositório coss-gpui.

## 1. Ler a fonte original (nunca de memória)

Repositório `cosscom/ui`, via `gh api repos/cosscom/ui/contents/<caminho>`:

| O quê | Caminho |
|---|---|
| Componente | `apps/ui/registry/default/ui/<nome>.tsx` |
| Página da documentação (ordem das seções, textos, tabela de API) | `apps/ui/content/docs/components/<nome>.mdx` |
| Exemplos `p-<nome>-N` citados no `.mdx` | `apps/ui/public/r/p-<nome>-N.json` (campo `files[].content`) |
| Tema (cores, raios) | `packages/ui/src/styles/globals.css` |
| Layout das páginas de docs | `apps/ui/app/docs/layout.tsx`, `apps/ui/components/docs-*.tsx`, `component-preview-tabs.tsx` |

Converta as classes do Tailwind usando os valores de **desktop** (prefixo
`sm:` aplicado): `--spacing` = 4 px; `--radius` = 10 px (`radius-md` 8,
`radius-lg` 10, `radius-xl` 14); `px-[calc(--spacing(3)-1px)]` = 11 px (o −1 px
desconta a borda). Comportamento (foco, teclado, desabilitado, acessibilidade)
vem das primitivas sem estilo de `gpui-base` (equivalente ao Base UI); o
coss-gpui só põe o visual por cima.

## 2. Medir o original no Chrome

Abra `https://coss.com/ui/docs/components/<nome>` numa aba nova do Chrome do
usuário (Claude in Chrome) e execute `tools/parity/chrome-probe.js` com a
ferramenta de JavaScript. Ele só lê a página e devolve:

- `tokens`: todas as variáveis de cor do tema em sRGB (±1 por canal é o
  arredondamento da conversão de `lab()`/`oklch()`);
- `examples`: caixa, caixa do texto, padding, gap, raio, borda, fundo, cor,
  fonte, opacidade, sombra e ícone de cada exemplo dos previews;
- `fonts`/`files`: famílias e arquivos de fonte carregados (o site usa Cal Sans
  `calsans-cossui`; o preset `@coss/style` para apps usa Inter).

Rode nos temas claro e escuro (o site alterna pelo botão do cabeçalho). Feche a
aba ao terminar. Não clique em nada além do necessário para trocar de tema.

## 3. Implementar

- Medidas em `const fn metrics()` por tamanho, cores em `Theme` (`src/theme.rs`),
  um campo por variável CSS, com o nome da variável no comentário.
- Componente em `src/<nome>.rs`, com o caminho do `.tsx` original no topo.
- Página em `docs/src/pages/<nome>.rs`, na mesma ordem do `.mdx`: título,
  preview, Installation, Usage, API Reference e **todos** os exemplos, cada um
  com o código Rust na aba Code. Registre em `docs/src/page.rs` (`PageId`, `NAV`).
- Atualize a tabela de componentes do `README.md`.

## 4. Conferir no app (sem tocar no desktop do usuário)

Compile `cargo build -p coss-gpui-docs`. Os scripts abrem **instâncias próprias**
da documentação, capturam só a janela delas (`PrintWindow`) e as fecham. Nunca
capture a tela inteira, mova o mouse ou feche janelas que não foram abertas
pelos scripts. Saída em `target/parity/`.

```powershell
tools/parity/shot.ps1 -Name default-dark -Page Button -Anchor 'Default' -Theme dark
tools/parity/sheet.ps1 -Page Button -Anchors 'Default','Outline','Ghost' -Theme light
tools/parity/measure.ps1 span   -Path target/parity/default-dark.png -Y 830 -X 900 -W 1000
tools/parity/measure.ps1 colors -Path target/parity/default-dark.png -X 1330 -Y 815 -W 12 -H 30
tools/parity/measure.ps1 chroma -Path target/parity/default-dark.png -X 1300 -Y 800 -W 200 -H 60
tools/parity/measure.ps1 crop   -Path target/parity/default-dark.png -X 1223 -Y 770 -W 320 -H 140 -Zoom 2 -Out target/parity/zoom.png
```

O app aceita `COSS_DOCS_PAGE`, `COSS_DOCS_ANCHOR` (título do "On This Page";
o último, se repetido) e `COSS_DOCS_THEME`; `shot.ps1` usa essas variáveis.
Capturas estão em pixels físicos (janela 1440 × 900 a 200%: divida por 2 para
px lógicos). Uma âncora no fim da página não sobe até o topo; capture a página
inteira e recorte.

Critérios de aceite, para cada exemplo e tema:

| Medida | Como | Aceite |
|---|---|---|
| Altura, padding, raio, ícone | `metrics()` contra `examples` do probe | igual |
| Largura total | `measure.ps1 span` contra `box` do probe | igual a ±0,5 px lógico |
| Cores de fundo/borda/texto | `measure.ps1 colors` contra `tokens`/`examples` | ±1 por canal |
| Franjas coloridas no texto | `measure.ps1 chroma` | 0 pixels (o Chrome não usa ClearType) |
| Bordas e cantos | `measure.ps1 crop` ampliado | sem anel claro ou escuro extra |

Prints enviados pelo usuário costumam estar redimensionados (aparecem pixels
mais escuros que qualquer cor possível); use-os para apontar a diferença, não
como medida.

## 5. Diferenças entre navegador e GPUI

Quando o CSS usa algo que o GPUI desenha diferente, compense no componente e
**registre na página "Browser vs GPUI"** (`docs/src/pages/rendering.rs`) e no
comentário do código. Já resolvidas:

- **Opacidade de grupo** (`opacity`, `disabled:opacity-64`): o GPUI aplica a
  cada camada; calcule as cores finais com `theme::group_opacity` e pinte
  opaco (`Button::surface` quando a superfície não é `--background`).
- **Suavização do texto**: o Chrome usa tons de cinza; `coss_gpui::init` liga
  `TextRenderingMode::Grayscale`.
- **Pseudo-elementos `before:`/`after:`**: sem equivalente; aproxime com sombra
  interna de 1 px e documente a diferença.
- **Anel de foco `ring-N ring-offset-M`**: duas sombras externas com `spread`.
- **Fonte variável**: o GPUI original não aplica eixos e o DirectWrite escolhe
  sozinho uma instância nomeada. O coss-gpui usa um GPUI modificado com
  `FontVariations` (README, "GPUI modificado"); aplique
  `coss_gpui::font_variations()` na raiz. O Chrome usa `opsz` = tamanho em px
  (não pontos), demais eixos no padrão e `wght` do peso; `kern` sempre ligado.
- **Largura do texto**: compare com `COSS_DOCS_MEASURE=1` (imprime GPUI ×
  Chrome por rótulo) e com `measure.ps1 span` no botão renderizado. Diferença
  residual de até ~0,3 px por palavra vem do motor de texto (DirectWrite ×
  HarfBuzz em alguns pares de kerning); após o arredondamento para pixel
  físico, a largura do botão deve ser igual à do Chrome.

## 6. GPUI modificado

Correções no próprio GPUI (não no coss-gpui) vão para o fork
`adeuan-anjos/gpui-anjos`, seguindo a skill `gpui-anjos`. Não abrimos PR para o
Zed. Ao atualizar o GPUI Kit, siga a mesma skill e repita as medições do
passo 4.

## 7. Antes de entregar

`cargo fmt --all`, `cargo clippy --workspace -- -D warnings`, folhas
(`sheet.ps1`) claro e escuro olhadas uma a uma, a página "Browser vs GPUI"
atualizada e o README em dia. Downloads (fontes, ferramentas) só com
autorização do usuário: informe arquivo, origem e tamanho.
