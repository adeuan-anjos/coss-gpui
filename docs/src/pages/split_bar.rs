//! Página Split Bar (extensão: o coss ui não tem barra dividida).

use coss_gpui::kit::{AnyElement, App, IntoElement, ParentElement as _, Styled as _, div, px};
use coss_gpui::{ActiveTheme as _, BarPart, Card, CardHeader, CardPanel, SplitBar};

use crate::page::{Block, Preview};

/// Vitórias, empates e derrotas.
fn results(id: &'static str, [won, drew, lost]: [u32; 3], cx: &App) -> SplitBar {
    let theme = cx.theme();
    let part = |value: u32, color: coss_gpui::kit::Hsla| {
        BarPart::new(value as f32, color.opacity(0.64)).text(format!("{value}%"))
    };
    SplitBar::new(
        id,
        [
            part(won, theme.success),
            part(drew, theme.muted_foreground),
            part(lost, theme.destructive),
        ],
    )
    .accessibility_label(format!("Won {won}%, drew {drew}%, lost {lost}%"))
}

fn card(cx: &App) -> AnyElement {
    Card::new()
        .header(
            CardHeader::new()
                .title("Results")
                .description("128 games this year"),
        )
        .panel(
            CardPanel::new().child(
                results("split-card", [52, 17, 31], cx)
                    .height(28.)
                    .surface(cx.theme().card),
            ),
        )
        .into_any_element()
}

fn heights(cx: &App) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap(px(16.))
        .w_full()
        .child(results("split-8", [52, 17, 31], cx).height(8.))
        .child(results("split-20", [52, 17, 31], cx))
        .child(results("split-40", [52, 17, 31], cx).height(40.))
        .into_any_element()
}

fn narrow(cx: &App) -> AnyElement {
    results("split-narrow", [88, 9, 3], cx).into_any_element()
}

const WIDE: Option<f32> = Some(420.);

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Split Bar",
        description: "One bar divided into parts, each as long as its share of the whole.",
    },
    Block::Preview(Preview {
        id: "split-card",
        width: WIDE,
        code: r#"SplitBar::new("results", [
    BarPart::new(52., green).text("52%"),
    BarPart::new(17., gray).text("17%"),
    BarPart::new(31., red).text("31%"),
])
.accessibility_label("Won 52%, drew 17%, lost 31%")
.height(28.)"#,
        render: |_, _, cx| card(cx),
    }),
    Block::Text(
        "Not part of coss ui: a coss-gpui extension. It is the bar of `push_split` in Data Table, painted by the same code, as an element of its own.",
    ),
    Block::H2("Installation"),
    Block::Text("Part of `coss-gpui`; see the Button page for the dependency."),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::{BarPart, SplitBar};"),
    Block::Bullets(&[
        "The values count against their sum: percentages or amounts give the same bar. A negative one or `NaN` is zero.",
        "The text of a part is optional. It turns dark or light with the color under it, and disappears when it does not fit.",
        "`accessibility_label` is what a screen reader hears: say what each part is. Without it, only the texts of the parts are heard.",
        "A translucent color shows what is behind: `surface` says its color when that is not the background.",
    ]),
    Block::H2("Layout rules"),
    Block::Text(
        "It takes the width of its parent and is 20 px tall, or what `height` says. Texts are 12 px, with 4 px to each side of the part, and need a bar of 12 px or more.",
    ),
    Block::H2("Examples"),
    Block::H3("Heights"),
    Block::Preview(Preview {
        id: "split-heights",
        width: WIDE,
        code: r#"SplitBar::new("thin", parts).height(8.)
SplitBar::new("default", parts)
SplitBar::new("tall", parts).height(40.)"#,
        render: |_, _, cx| heights(cx),
    }),
    Block::H3("Parts too narrow for their text"),
    Block::Preview(Preview {
        id: "split-narrow",
        width: WIDE,
        code: r#"SplitBar::new("results", [
    BarPart::new(88., green).text("88%"),
    BarPart::new(9., gray).text("9%"),
    BarPart::new(3., red).text("3%"),
])"#,
        render: |_, _, cx| narrow(cx),
    }),
    Block::H3("Nothing yet"),
    Block::Preview(Preview {
        id: "split-empty",
        width: WIDE,
        code: r#"SplitBar::new("results", [])
    .accessibility_label("No games yet")"#,
        render: |_, _, _| {
            SplitBar::new("split-empty", [])
                .accessibility_label("No games yet")
                .into_any_element()
        },
    }),
];
