# coss-gpui

Port **não oficial** do [coss ui](https://coss.com/ui) para [GPUI](https://gpui.rs),
sobre o [GPUI Kit](https://gpui-kit.com).

O coss ui é o design system da Cal.com, em React + Base UI + Tailwind. Aqui os
componentes são recriados em Rust, seguindo o código-fonte original
([cosscom/ui](https://github.com/cosscom/ui), `apps/ui/registry/default/ui/`):
mesmos nomes, variantes e tamanhos pré-definidos (por exemplo, o botão com
`xs`, `sm`, `default`, `lg` e `xl`), para que todo componente igual tenha a
mesma medida em qualquer tela. O comportamento (foco, teclado,
acessibilidade) vem das primitivas sem estilo do `gpui-base`, o equivalente
ao Base UI.

Este projeto não tem vínculo com a Cal.com nem com o coss.com.

## Documentação

O app `docs/` mostra cada componente ao vivo, no formato de
coss.com/ui/docs: navegação à esquerda, exemplos com abas Preview/Code no
meio e "On This Page" à direita.

```sh
cargo run -p coss-gpui-docs
```

Para conferência visual sem interação: `COSS_DOCS_PAGE=Button`,
`COSS_DOCS_ANCHOR="Icon Small Size"` e `COSS_DOCS_THEME=light|dark`.

## Paridade com o coss ui

O processo de conferência está na skill `.claude/skills/coss-parity`: medir o
site no Chrome (`tools/parity/chrome-probe.js`), capturar o app
(`tools/parity/shot.ps1`, `sheet.ps1`) e comparar os pixels
(`tools/parity/measure.ps1`). Diferenças entre navegador e GPUI ficam na página
"Browser vs GPUI" da documentação.

## Fonte

Cal Sans, versão `calsans-cossui` v2.020 de
[calcom/sans](https://github.com/calcom/sans) (OFL-1.1), a mesma do site do
coss ui. Embutida em `assets/fonts/` e registrada por `coss_gpui::init`; use
`coss_gpui::FONT_SANS` e `coss_gpui::font_variations()` na raiz da janela.

## GPUI modificado

Para a Cal Sans sair igual ao navegador, o GPUI precisa aplicar eixos de
fontes variáveis, o que a versão oficial não faz. O coss-gpui usa o GPUI do
fork privado [adeuan-anjos/gpui-anjos](https://github.com/adeuan-anjos/gpui-anjos):
branch `upstream` com o `gpui-pre`/`gpui-pre-windows` exatamente como
publicados e branch `main` com as nossas correções, uma por commit (eixos
variáveis, `opsz` em pixels, `kern` por padrão, largura de texto sem
arredondar). O `Cargo.toml` aponta para ele com `[patch.crates-io]` e o Cargo
baixa sozinho; não há cópia fixa no computador.

As correções no GPUI ficam só nesse fork, sem PR para o Zed (decisão de
28/11/2026). Correções novas e atualizações do GPUI (por merge) seguem a skill
`.claude/skills/gpui-anjos`.

O Cargo só aplica `[patch]` no projeto que está sendo compilado: um app que usa
o coss-gpui como dependência precisa copiar o mesmo bloco `[patch.crates-io]`
para o próprio `Cargo.toml`. Sem ele, a compilação falha em
`coss_gpui::font_variations` (o GPUI oficial não tem `FontVariations`).

## Uso

```toml
[dependencies]
coss-gpui = { git = "https://github.com/adeuan-anjos/coss-gpui" }
```

```rust
use coss_gpui::kit::*;
use coss_gpui::{Button, ButtonVariant, IconName};

coss_gpui::init(cx);
// ...
Button::new("download")
    .variant(ButtonVariant::Outline)
    .icon(IconName::Download)
    .label("Download")
```

Use sempre o GPUI re-exportado em `coss_gpui::kit`: assim o app e os
componentes compartilham a mesma versão do GPUI.

## Componentes

| Componente | Origem no coss | Estado |
|---|---|---|
| Avatar | `ui/avatar.tsx` | feito (sem `AvatarGroup`) |
| Button | `ui/button.tsx` | feito: 7 variantes, 10 tamanhos, `loading`, `disabled`, `href` |
| Separator | `ui/separator.tsx` | feito |
| Spinner | `ui/spinner.tsx` | feito |

Ícones: [Lucide](https://lucide.dev) (ISC), os mesmos do coss, embutidos em
`src/icons/`.

## Tema

`Theme` traduz as variáveis de `packages/ui/src/styles/globals.css` do coss
(claro e escuro, cores do Tailwind CSS v4). `coss_gpui::init` escolhe pelo
tema do sistema; `Theme::apply` troca quando a aparência da janela muda e
`Theme::set_dark` força um dos dois.

## Licença

MIT. Inclui o aviso de copyright do coss ui (coss.com e Origin UI); veja
`LICENSE`. Ícones Lucide sob licença ISC. Cal Sans sob OFL-1.1
(`assets/fonts/OFL.txt`).
