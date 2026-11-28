//! Página Separator.

use coss_gpui::kit::{Div, FontWeight, IntoElement, ParentElement, Styled, div, px};
use coss_gpui::{ActiveTheme as _, Separator};

use crate::page::{Block, Preview};

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Separator",
        description: "A 1 px line that visually divides content.",
    },
    Block::Preview(Preview {
        id: "separator-hero",
        width: None,
        code: r#"div().max_w(px(288.))
    .child(div().flex().flex_col().gap(px(4.))
        .child(div().font_weight(FontWeight::MEDIUM).text_size(px(14.)).child("coss ui"))
        .child(div().text_color(muted).text_size(px(14.))
            .child("Unstyled, accessible primitives for fast product UI and design systems.")))
    .child(Separator::horizontal().my(px(16.)))
    .child(div().flex().items_center().gap(px(16.)).text_size(px(14.))
        .child("Blog").child(Separator::vertical())
        .child("Docs").child(Separator::vertical())
        .child("Source").child(Separator::vertical())
        .child("Releases"))"#,
        render: |_, _, cx| {
            let muted = cx.theme().muted_foreground;
            // `text-sm`: 14 px com linha de 20 px.
            let sm = |this: Div| this.text_size(px(14.)).line_height(px(20.));
            div()
                .max_w(px(288.))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(4.))
                        .child(
                            sm(div())
                                .font_weight(FontWeight::MEDIUM)
                                .child("coss ui"),
                        )
                        .child(sm(div()).text_color(muted).child(
                            "Unstyled, accessible primitives for fast product UI and design systems.",
                        )),
                )
                .child(Separator::horizontal().my(px(16.)))
                .child(
                    sm(div())
                        .flex()
                        .items_center()
                        .gap(px(16.))
                        .child("Blog")
                        .child(Separator::vertical())
                        .child("Docs")
                        .child(Separator::vertical())
                        .child("Source")
                        .child(Separator::vertical())
                        .child("Releases"),
                )
                .into_any_element()
        },
    }),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::Separator;"),
    Block::Code("Separator::horizontal()"),
    Block::H2("API Reference"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &["horizontal / vertical", "-", "-", "Orientation of the line"],
            &["color", "Hsla", "--border", "Overrides the line color"],
            &[
                "style methods",
                "-",
                "-",
                "Like `className`: margins (`my-4`), a fixed height (`h-4`, which stops the vertical stretch), a color with `bg`",
            ],
        ],
    },
    Block::H2("Not ported"),
    Block::Bullets(&[
        "Screen-reader semantics: the original is \"a separator element accessible to screen readers\" (`role=\"separator\"` and `aria-orientation`); here the line is a plain element that assistive technology does not announce, since GPUI's accessibility roles have no separator.",
    ]),
];
