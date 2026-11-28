//! Página Avatar.

use coss_gpui::Avatar;
use coss_gpui::kit::{IntoElement, ParentElement as _, Styled as _};

use crate::page::{Block, Preview};

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Avatar",
        description: "An image element with a fallback for representing the user.",
    },
    Block::Preview(Preview {
        id: "avatar-hero",
        code: r#"Avatar::new().fallback("MC")"#,
        render: |_, _| Avatar::new().fallback("MC").into_any_element(),
    }),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::Avatar;"),
    Block::Code(
        r#"Avatar::new()
    .image("https://example.com/photo.jpg")
    .fallback(Avatar::initials("Maya Chen"))"#,
    ),
    Block::H2("API Reference"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &["size", "f32", "32.", "Diameter in pixels (--avatar-size)"],
            &[
                "image",
                "ImageSource",
                "-",
                "Photo; covers the fallback once loaded",
            ],
            &[
                "fallback",
                "SharedString",
                "-",
                "Text shown without a photo",
            ],
        ],
    },
    Block::H2("Examples"),
    Block::H3("Sizes"),
    Block::Preview(Preview {
        id: "avatar-sizes",
        code: r#"Avatar::new().size(24.).fallback("MC")
Avatar::new().fallback("MC")
Avatar::new().size(40.).fallback("MC")"#,
        render: |_, _| {
            coss_gpui::kit::div()
                .flex()
                .items_center()
                .gap(coss_gpui::kit::px(12.))
                .child(Avatar::new().size(24.).fallback("MC"))
                .child(Avatar::new().fallback("MC"))
                .child(Avatar::new().size(40.).fallback("MC"))
                .into_any_element()
        },
    }),
];
