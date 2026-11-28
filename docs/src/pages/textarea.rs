//! Página Textarea — mesmo roteiro de coss.com/ui/docs/components/textarea.

use coss_gpui::kit::{Focusable as _, IntoElement, ParentElement as _, Styled as _};
use coss_gpui::{Label, Textarea, TextareaSize};

use crate::page::{Block, Preview};
use crate::pages::util::{col, textarea};

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Textarea",
        description: "A native textarea element.",
    },
    Block::Preview(Preview {
        id: "textarea-hero",
        width: Some(256.),
        code: r#"let message = window.use_keyed_state("message", cx, |window, cx| {
    textarea_state(window, cx).placeholder("Type your message here")
});
Textarea::new(&message)"#,
        render: |_, window, cx| {
            let state = textarea("textarea-hero-state", "Type your message here", window, cx);
            Textarea::new(&state).into_any_element()
        },
    }),
    Block::H2("Installation"),
    Block::Text(
        "Part of `coss-gpui`. The text comes from `TextareaState` in `gpui-base`; create it with `coss_gpui::textarea_state`, which grows with the text from three lines like the original's `field-sizing: content`.",
    ),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::{Textarea, textarea_state};"),
    Block::Code(r#"Textarea::new(&message)"#),
    Block::H2("API Reference"),
    Block::H3("Textarea"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "size",
                "TextareaSize",
                "Default",
                "Sm, Default or Lg: minimum height and padding",
            ],
            &[
                "disabled",
                "bool",
                "false",
                "Disables editing; the frame drops to 64% opacity",
            ],
            &[
                "invalid",
                "bool",
                "false",
                "aria-invalid: red border and red focus ring",
            ],
            &[
                "accessibility_label",
                "SharedString",
                "placeholder",
                "Name read by screen readers",
            ],
        ],
    },
    Block::H2("Examples"),
    Block::H3("Small Size"),
    Block::Preview(Preview {
        id: "textarea-sm",
        width: Some(256.),
        code: r#"Textarea::new(&message).size(TextareaSize::Sm)"#,
        render: |_, window, cx| {
            let state = textarea("textarea-sm-state", "Type your message here", window, cx);
            Textarea::new(&state)
                .size(TextareaSize::Sm)
                .into_any_element()
        },
    }),
    Block::H3("Large Size"),
    Block::Preview(Preview {
        id: "textarea-lg",
        width: Some(256.),
        code: r#"Textarea::new(&message).size(TextareaSize::Lg)"#,
        render: |_, window, cx| {
            let state = textarea("textarea-lg-state", "Type your message here", window, cx);
            Textarea::new(&state)
                .size(TextareaSize::Lg)
                .into_any_element()
        },
    }),
    Block::H3("Disabled"),
    Block::Preview(Preview {
        id: "textarea-disabled",
        width: Some(256.),
        code: r#"Textarea::new(&message).disabled(true)"#,
        render: |_, window, cx| {
            let state = textarea("textarea-disabled-state", "Can't type here", window, cx);
            Textarea::new(&state).disabled(true).into_any_element()
        },
    }),
    Block::H3("With Label"),
    Block::Preview(Preview {
        id: "textarea-label",
        width: Some(256.),
        code: r#"div()
    .flex()
    .flex_col()
    .items_start()
    .gap(px(8.))
    .child(Label::new("Message").id("label").html_for(message.read(cx).focus_handle(cx)))
    .child(Textarea::new(&message))"#,
        render: |_, window, cx| {
            let state = textarea("textarea-label-state", "Type your message here", window, cx);
            col(8.)
                .items_start()
                .child(
                    Label::new("Message")
                        .id("textarea-label-label")
                        .html_for(state.read(cx).focus_handle(cx)),
                )
                .child(Textarea::new(&state).accessibility_label("Message"))
                .into_any_element()
        },
    }),
    Block::H2("Not ported"),
    Block::Bullets(&["\"Form Integration\" (p-textarea-6): Form and Field are not ported yet."]),
];
