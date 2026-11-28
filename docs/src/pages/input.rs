//! Página Input — mesmo roteiro de coss.com/ui/docs/components/input.

use coss_gpui::kit::{Focusable as _, IntoElement, ParentElement as _, Styled as _, div, px};
use coss_gpui::{Button, ButtonVariant, Group, Input, InputSize, Label};

use crate::page::{Block, Preview};
use crate::pages::util::{col, input};

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Input",
        description: "A native input element.",
    },
    Block::Preview(Preview {
        id: "input-hero",
        width: Some(256.),
        code: r#"let state = window.use_keyed_state("text", cx, |window, cx| {
    InputState::new(window, cx).placeholder("Enter text")
});
Input::new(&state).accessibility_label("Enter text")"#,
        render: |_, window, cx| {
            let state = input("input-hero-state", "Enter text", window, cx);
            Input::new(&state)
                .accessibility_label("Enter text")
                .into_any_element()
        },
    }),
    Block::H2("Installation"),
    Block::Text(
        "Part of `coss-gpui`; see the Button page for the dependency. The text, caret, selection, keyboard and clipboard come from `InputState` in `gpui-base` (Base UI's `Input`); `coss-gpui` adds the coss ui frame, sizes and states.",
    ),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::{Input, InputState};"),
    Block::Code(
        r#"let email = window.use_keyed_state("email", cx, |window, cx| {
    InputState::new(window, cx).placeholder("Email")
});
Input::new(&email)"#,
    ),
    Block::Text(
        "Read the text with `email.read(cx).value()` and listen for changes with `cx.subscribe(&email, |_, _, event: &InputEvent, _| ...)`.",
    ),
    Block::H2("API Reference"),
    Block::H3("Input"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "size",
                "InputSize",
                "Default",
                "Sm (28 px), Default (32 px) or Lg (36 px), border included",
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
            &[
                "sensitive",
                "bool",
                "false",
                "Never expose the value to screen readers (passwords, codes)",
            ],
            &[
                "fit_content",
                "bool",
                "false",
                "Width of a browser input with no width (172 px of text), as inside a Group",
            ],
            &[
                "padding_left / padding_right",
                "f32",
                "11 (9 in Sm)",
                "Overrides the horizontal padding of the text",
            ],
        ],
    },
    Block::Text(
        "Placeholder, value, masking (passwords), validation, number steps and submit on Enter are set on `InputState` (`placeholder`, `default_value`, `masked`, `pattern`, `validate`, `step`, `submit_on_enter`).",
    ),
    Block::H2("Examples"),
    Block::H3("Small Size"),
    Block::Preview(Preview {
        id: "input-sm",
        width: Some(256.),
        code: r#"Input::new(&state).size(InputSize::Sm)"#,
        render: |_, window, cx| {
            let state = input("input-sm-state", "Enter text", window, cx);
            Input::new(&state).size(InputSize::Sm).into_any_element()
        },
    }),
    Block::H3("Large Size"),
    Block::Preview(Preview {
        id: "input-lg",
        width: Some(256.),
        code: r#"Input::new(&state).size(InputSize::Lg)"#,
        render: |_, window, cx| {
            let state = input("input-lg-state", "Enter text", window, cx);
            Input::new(&state).size(InputSize::Lg).into_any_element()
        },
    }),
    Block::H3("Disabled"),
    Block::Preview(Preview {
        id: "input-disabled",
        width: Some(256.),
        code: r#"Input::new(&state).disabled(true)"#,
        render: |_, window, cx| {
            let state = input("input-disabled-state", "Disabled", window, cx);
            Input::new(&state).disabled(true).into_any_element()
        },
    }),
    Block::H3("Invalid"),
    Block::Preview(Preview {
        id: "input-invalid",
        width: Some(256.),
        code: r#"Input::new(&state).invalid(true)"#,
        render: |_, window, cx| {
            let state = input("input-invalid-state", "you@example.com", window, cx);
            Input::new(&state).invalid(true).into_any_element()
        },
    }),
    Block::H3("With Label"),
    Block::Preview(Preview {
        id: "input-label",
        width: Some(256.),
        code: r#"div()
    .flex()
    .flex_col()
    .items_start()
    .gap(px(8.))
    .child(Label::new("Email").id("label").html_for(email.read(cx).focus_handle(cx)))
    .child(Input::new(&email))"#,
        render: |_, window, cx| {
            let state = input("input-label-state", "you@example.com", window, cx);
            col(8.)
                .items_start()
                .child(
                    Label::new("Email")
                        .id("input-label-label")
                        .html_for(state.read(cx).focus_handle(cx)),
                )
                .child(Input::new(&state).accessibility_label("Email"))
                .into_any_element()
        },
    }),
    Block::H3("With Button"),
    Block::Preview(Preview {
        id: "input-button",
        width: Some(256.),
        code: r#"Group::new("subscribe")
    .accessibility_label("Email subscription")
    .gap(px(8.))
    .custom(move |segment| div().flex_1().child(Input::new(&email).segment(segment)))
    .plain(div().child(Button::new("send").variant(ButtonVariant::Outline).label("Send")))"#,
        render: |_, window, cx| {
            let state = input("input-button-state", "you@example.com", window, cx);
            Group::new("input-button-group")
                .accessibility_label("Email subscription")
                .w_full()
                .gap(px(8.))
                .custom(move |segment| {
                    div().flex_1().child(
                        Input::new(&state)
                            .segment(segment)
                            .accessibility_label("Email"),
                    )
                })
                .plain(
                    div().child(
                        Button::new("input-button-send")
                            .variant(ButtonVariant::Outline)
                            .label("Send"),
                    ),
                )
                .into_any_element()
        },
    }),
    Block::H2("Not ported"),
    Block::Bullets(&[
        "`type=\"file\"`: GPUI has no native file input; open a file dialog from a Button with `cx.prompt_for_paths` instead.",
        "Form Integration: the `Form` and `Field` components are not ported yet.",
        "`aria-invalid`: GPUI has no accessibility property for it, so `invalid(true)` changes only the look. Describe the error in text next to the field.",
    ]),
];
