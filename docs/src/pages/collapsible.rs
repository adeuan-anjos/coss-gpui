//! Página Collapsible — mesmo roteiro de coss.com/ui/docs/components/collapsible.

use coss_gpui::kit::{
    FontWeight, IntoElement, ParentElement as _, Pixels, Styled as _, TextRun, Transformation,
    Window, black, div, font, px, radians,
};
use coss_gpui::{ActiveTheme as _, Collapsible, Icon, IconName, theme::radius};

use crate::page::{Block, Preview};

/// O gatilho é `inline-flex` dentro do `div` da raiz: fica numa caixa de
/// linha do corpo da página (`text-base`, 16 px em linha de 24), alinhado
/// pela linha de base com o "strut" dela. Devolve a altura dessa linha e o
/// recuo do topo do gatilho (texto de 14 px em linha de 20), medidos pelo
/// próprio GPUI com as métricas da fonte (como `style::emoji`).
fn trigger_line(window: &Window) -> (Pixels, Pixels) {
    let above = |size: f32, line: f32| {
        let sample = "0";
        let run = TextRun {
            len: sample.len(),
            font: font(coss_gpui::FONT_SANS),
            color: black(),
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let layout = window
            .text_system()
            .layout_line(sample, px(size), &[run], None);
        (px(line) - layout.ascent - layout.descent) / 2. + layout.ascent
    };
    // Acima da linha de base: o strut (16/24) e o gatilho (14/20).
    let (strut, button) = (above(16., 24.), above(14., 20.));
    let top = strut.max(button);
    let bottom = (px(24.) - strut).max(px(20.) - button);
    (top + bottom, top - button)
}

// O exemplo principal: porte de `p-collapsible-1` (o particle do `.mdx`).
const HERO_CODE: &str = r#"Collapsible::new("recovery").content(|state, _, cx| {
    let theme = cx.theme();
    let open = state.is_open();
    div()
        .child(
            // `inline-flex items-center gap-2 font-medium text-sm
            // data-panel-open:[&_svg]:rotate-180`
            state
                .trigger("trigger")
                .gap(px(8.))
                .font_weight(FontWeight::MEDIUM)
                .text_size(px(14.))
                .line_height(px(20.))
                .child("Show recovery keys")
                .child(Icon::new(IconName::ChevronDown).size(16.).when(open, |icon| {
                    icon.with_transformation(Transformation::rotate(radians(PI)))
                })),
        )
        .child(state.panel().child(
            // `flex flex-col gap-1 py-2 text-muted-foreground text-sm`
            div().flex().flex_col().gap(px(4.)).py(px(8.)).children(
                ["4829-1735-6621", "9182-6407-5532", "3051-7924-9018"].map(|key| {
                    // `rounded-sm bg-muted px-2 py-1 font-mono`
                    div().rounded(px(6.)).bg(theme.muted).px(px(8.)).py(px(4.)).child(key)
                }),
            ),
        ))
})"#;

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Collapsible",
        description: "A collapsible panel controlled by a button trigger.",
    },
    Block::Preview(Preview {
        id: "collapsible-hero",
        width: None,
        code: HERO_CODE,
        render: |_, _, _| {
            Collapsible::new("collapsible-hero")
                .content(|state, window, cx| {
                    let theme = cx.theme();
                    let open = state.is_open();
                    let (line, offset) = trigger_line(window);
                    let mut chevron = Icon::new(IconName::ChevronDown).size(16.);
                    if open {
                        chevron = chevron.with_transformation(Transformation::rotate(radians(
                            std::f32::consts::PI,
                        )));
                    }
                    div()
                        .child(
                            // A caixa de linha em volta do gatilho `inline-flex`.
                            div().flex().items_start().h(line).child(
                                state
                                    .trigger("trigger")
                                    .mt(offset)
                                    .gap(px(8.))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_size(px(14.))
                                    .line_height(px(20.))
                                    .child("Show recovery keys")
                                    .child(chevron),
                            ),
                        )
                        .child(
                            state.panel().child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(4.))
                                    .py(px(8.))
                                    .text_size(px(14.))
                                    .line_height(px(20.))
                                    .text_color(theme.muted_foreground)
                                    .children(
                                        ["4829-1735-6621", "9182-6407-5532", "3051-7924-9018"].map(
                                            |key| {
                                                div()
                                                    .rounded(px(radius::SM))
                                                    .bg(theme.muted)
                                                    .px(px(8.))
                                                    .py(px(4.))
                                                    .font_family(crate::pages::util::MONO)
                                                    .child(key)
                                            },
                                        ),
                                    ),
                            ),
                        )
                })
                .into_any_element()
        },
    }),
    Block::H2("Installation"),
    Block::Text("Part of `coss-gpui`; see the Button page for the dependency."),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::{Collapsible, CollapsibleState};"),
    Block::Code(
        r#"Collapsible::new("faq").content(|state, _, _| {
    div()
        .child(state.trigger("trigger").child("Can I access the file in the cloud?"))
        .child(state.panel().child("Yes, you can access the file in the cloud."))
})"#,
    ),
    Block::H2("API Reference"),
    Block::H3("Collapsible"),
    Block::Text(
        "Root component, like `Collapsible.Root` from Base UI. It keeps the open state and hands a `CollapsibleState` to its content, so the trigger and the panel can sit anywhere inside it.",
    ),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &["new", "ElementId", "-", "Keeps the state between frames"],
            &["open", "bool", "-", "Controlled open state"],
            &[
                "default_open",
                "bool",
                "false",
                "Initial state when uncontrolled",
            ],
            &[
                "on_open_change",
                "Fn(bool, &mut Window, &mut App)",
                "-",
                "Called when the trigger asks to open or close",
            ],
            &[
                "content",
                "FnOnce(&CollapsibleState, &mut Window, &mut App) -> impl IntoElement",
                "-",
                "Builds the root's content",
            ],
        ],
    },
    Block::H3("CollapsibleTrigger"),
    Block::Text(
        "Trigger button that toggles the collapsible panel, from `CollapsibleState::trigger`. Unstyled like the original: style it with the usual style methods. Reports `aria-expanded`.",
    ),
    Block::H3("CollapsiblePanel"),
    Block::Text(
        "Collapsible content panel, from `CollapsibleState::panel`, with the height animated over 200 ms. Closed and at rest, it renders nothing (Base UI's `hidden`).",
    ),
    Block::H2("Not ported"),
    Block::Bullets(&[
        "`keepMounted` and `hiddenUntilFound`: a closed panel is always removed, and the browser's find-in-page does not exist in GPUI.",
        "`CollapsibleContent`, the alias of `CollapsiblePanel`: there is a single name.",
        "`disabled` on the root and the trigger, and the `aria-controls` link from the trigger to the panel.",
        "The browser's default focus outline on the trigger button (`outline: auto` on `:focus-visible`): the trigger has no focus style of its own.",
        "`font-mono`: coss ui ships Paper Mono, which is not embedded yet; the example uses the docs' monospace font.",
    ]),
];
