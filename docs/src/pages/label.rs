//! Página Label — mesmo roteiro de coss.com/ui/docs/components/label.

use coss_gpui::kit::{Focusable as _, IntoElement, ParentElement as _, Styled as _};
use coss_gpui::{Input, Label};

use crate::page::{Block, Preview};
use crate::pages::util::{col, input};

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Label",
        description: "Renders an accessible label associated with controls.",
    },
    Block::Preview(Preview {
        id: "label-hero",
        width: Some(256.),
        code: r#"div()
    .flex()
    .flex_col()
    .items_start()
    .gap(px(8.))
    .child(Label::new("Email").id("label").html_for(email.read(cx).focus_handle(cx)))
    .child(Input::new(&email).accessibility_label("Email"))"#,
        render: |_, window, cx| {
            let state = input("label-hero-state", "you@example.com", window, cx);
            col(8.)
                .items_start()
                .child(
                    Label::new("Email")
                        .id("label-hero-label")
                        .html_for(state.read(cx).focus_handle(cx)),
                )
                .child(Input::new(&state).accessibility_label("Email"))
                .into_any_element()
        },
    }),
    Block::H2("Installation"),
    Block::Text("Part of `coss-gpui`; see the Button page for the dependency."),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::Label;"),
    Block::Code(r#"Label::new("Email")"#),
    Block::Text(
        "GPUI has no `htmlFor`: give the control the same text with `accessibility_label` so screen readers announce it.",
    ),
    Block::H2("API Reference"),
    Block::H3("Label"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "new",
                "SharedString",
                "-",
                "Label text (14 px, medium, 16 px line)",
            ],
            &["empty", "-", "-", "Label without text, only children"],
            &["color", "Hsla", "--foreground", "Text color"],
            &[
                "child",
                "impl IntoElement",
                "-",
                "Content before the text, such as a checkbox",
            ],
        ],
    },
    Block::H2("Not ported"),
    Block::Bullets(&[
        "\"With Checkbox\" (checkbox-demo): Checkbox is not ported yet.",
        "`htmlFor` takes the field's focus handle (`html_for`); there is no id-based association.",
    ]),
];
