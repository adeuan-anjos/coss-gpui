//! Página Separator.

use coss_gpui::kit::{IntoElement, ParentElement, Styled, div, px};
use coss_gpui::{ActiveTheme as _, Separator};

use crate::page::{Block, Preview};

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Separator",
        description: "Visually or semantically separates content.",
    },
    Block::Preview(Preview {
        id: "separator-hero",
        code: r#"div()
    .child("coss-gpui")
    .child(Separator::horizontal())
    .child(
        div()
            .flex()
            .child("Docs")
            .child(Separator::vertical())
            .child("Components"),
    )"#,
        render: |_, cx| {
            let muted = cx.theme().muted_foreground;
            div()
                .w(px(240.))
                .flex()
                .flex_col()
                .gap(px(12.))
                .child(
                    div()
                        .font_weight(coss_gpui::kit::FontWeight::MEDIUM)
                        .child("coss-gpui"),
                )
                .child(Separator::horizontal())
                .child(
                    div()
                        .h(px(20.))
                        .flex()
                        .gap(px(12.))
                        .text_color(muted)
                        .child("Docs")
                        .child(Separator::vertical())
                        .child("Components")
                        .child(Separator::vertical())
                        .child("Source"),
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
        ],
    },
];
