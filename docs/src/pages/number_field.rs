//! Página Number Field — mesmo roteiro de coss.com/ui/docs/components/number-field.

use std::time::Duration;

use coss_gpui::kit::{
    AnyElement, App, IntoElement, ParentElement as _, Styled as _, Window, div, px,
};
use coss_gpui::{Button, Field, Form, InputSize, Label, NumberField, NumberFormat};

use crate::page::{Block, Preview};

/// `p-number-field-10`: o envio espera 800 ms; o campo já limita a 1–100.
fn form(window: &mut Window, cx: &mut App) -> AnyElement {
    let loading = window.use_keyed_state("number-field-form-loading", cx, |_, _| false);
    let is_loading = *loading.read(cx);
    Form::new("number-field-form")
        .flex()
        .flex_col()
        .w_full()
        .max_w(px(256.))
        .gap(px(16.))
        .on_submit(move |window, cx| {
            loading.update(cx, |loading, cx| {
                *loading = true;
                cx.notify();
            });
            let loading = loading.clone();
            window
                .spawn(cx, async move |cx| {
                    cx.background_executor()
                        .timer(Duration::from_millis(800))
                        .await;
                    loading.update(cx, |loading, cx| {
                        *loading = false;
                        cx.notify();
                    });
                })
                .detach();
        })
        .child(
            Field::new().child(
                NumberField::new("number-field-form-quantity")
                    .default_value(1.)
                    .min(1.)
                    .max(100.)
                    .scrub_label("Quantity"),
            ),
        )
        .submit(
            Button::new("number-field-form-submit")
                .full_width()
                .loading(is_loading)
                .label("Submit"),
        )
        .into_any_element()
}

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Number Field",
        description: "A numeric input element with increment and decrement buttons, and a scrub area.",
    },
    Block::Preview(Preview {
        id: "number-field-hero",
        width: Some(256.),
        code: r#"// p-number-field-1
NumberField::new("quantity")
    .default_value(0.)
    .accessibility_label("Quantity")"#,
        render: |_, _, _| {
            NumberField::new("number-field-hero-field")
                .default_value(0.)
                .accessibility_label("Quantity")
                .into_any_element()
        },
    }),
    Block::H2("Installation"),
    Block::Text("Part of `coss-gpui`; see the Button page for the dependency."),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::{NumberField, NumberFormat};"),
    Block::Code(
        r#"// Controlled: the application owns the value.
NumberField::new("hash")
    .value(Some(hash))
    .min(1.)
    .max(16_384.)
    .large_step(256.)
    .format(NumberFormat::pt_br())
    .accessibility_label("Hash")
    .button_labels("Diminuir", "Aumentar")
    .on_change(|value, _, cx| { /* every new value */ })
    .on_commit(|value, _, cx| { /* key, release, Enter, blur */ })"#,
    ),
    Block::H2("API Reference"),
    Block::H3("NumberField"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "value",
                "Option<f64>",
                "-",
                "Controlled value; `None` is an empty field",
            ],
            &[
                "default_value",
                "f64",
                "empty",
                "First value of a field that keeps its own",
            ],
            &[
                "min",
                "f64",
                "-",
                "Lowest value; typed text is brought up to it",
            ],
            &[
                "max",
                "f64",
                "-",
                "Highest value; typed text is brought down to it",
            ],
            &[
                "step",
                "f64",
                "1.",
                "Step of the arrows, the buttons and the scrub label",
            ],
            &[
                "large_step",
                "f64",
                "10.",
                "Step of Page Up, Page Down and Shift",
            ],
            &["size", "InputSize", "Default", "`Sm`, `Default` or `Lg`"],
            &[
                "disabled",
                "bool",
                "false",
                "Ignores the pointer and the keyboard",
            ],
            &["invalid", "bool", "false", "Error border and ring"],
            &[
                "format",
                "NumberFormat",
                "English",
                "How the number becomes text, and back",
            ],
            &[
                "label",
                "Label",
                "-",
                "A label above the field; a click on it focuses the field",
            ],
            &[
                "scrub_label",
                "impl Into<SharedString>",
                "-",
                "A label that changes the value when dragged sideways",
            ],
            &[
                "accessibility_label",
                "impl Into<SharedString>",
                "the label",
                "Name of the field for screen readers",
            ],
            &[
                "button_labels",
                "impl Into<SharedString> × 2",
                "Decrease, Increase",
                "Names of the two buttons",
            ],
            &[
                "on_change",
                "Fn(Option<f64>, …)",
                "-",
                "Every new value, also while a button is held",
            ],
            &[
                "on_commit",
                "Fn(Option<f64>, …)",
                "-",
                "The value when the action ends, if it changed",
            ],
        ],
    },
    Block::H3("NumberFormat"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &["default", "-", "-", "`16,384` and `0.5`, up to 3 decimals"],
            &["pt_br", "-", "-", "`16.384` and `0,5`"],
            &["group", "Option<char>", "Some(',')", "Thousands separator"],
            &[
                "decimals",
                "usize, usize",
                "0, 3",
                "Fewest and most decimals; the value is rounded to them too",
            ],
            &[
                "prefix / suffix",
                "impl Into<SharedString>",
                "-",
                "Text around the number, such as `$` or ` MB`",
            ],
            &[
                "custom",
                "Fn(f64) -> String, Fn(&str) -> Option<f64>",
                "-",
                "Your own text, and how to read it back",
            ],
        ],
    },
    Block::H2("Accessibility"),
    Block::Text(
        "Follows the Spinbutton pattern of the WAI-ARIA APG: one tab stop, on the text; the buttons stay out of the tab order and have names of their own. Screen readers hear the value, the minimum and the maximum.",
    ),
    Block::Table {
        head: &["Key", "Action"],
        rows: &[
            &["Up / Down", "One step"],
            &["Page Up / Page Down, Shift + Up / Down", "One large step"],
            &["Home / End", "The minimum / the maximum, when there is one"],
            &[
                "Enter",
                "The typed text becomes the value; so does leaving the field",
            ],
        ],
    },
    Block::H2("Examples"),
    Block::H3("Small Size"),
    Block::Preview(Preview {
        id: "number-field-small-size",
        width: Some(256.),
        code: r#"// p-number-field-2
NumberField::new("quantity")
    .default_value(0.)
    .size(InputSize::Sm)
    .accessibility_label("Quantity")"#,
        render: |_, _, _| {
            NumberField::new("number-field-small-size-field")
                .default_value(0.)
                .size(InputSize::Sm)
                .accessibility_label("Quantity")
                .into_any_element()
        },
    }),
    Block::H3("Large Size"),
    Block::Preview(Preview {
        id: "number-field-large-size",
        width: Some(256.),
        code: r#"// p-number-field-3
NumberField::new("quantity")
    .default_value(0.)
    .size(InputSize::Lg)
    .accessibility_label("Quantity")"#,
        render: |_, _, _| {
            NumberField::new("number-field-large-size-field")
                .default_value(0.)
                .size(InputSize::Lg)
                .accessibility_label("Quantity")
                .into_any_element()
        },
    }),
    Block::H3("Disabled"),
    Block::Preview(Preview {
        id: "number-field-disabled",
        width: Some(256.),
        code: r#"// p-number-field-4
NumberField::new("quantity")
    .default_value(42.)
    .disabled(true)
    .accessibility_label("Quantity")"#,
        render: |_, _, _| {
            NumberField::new("number-field-disabled-field")
                .default_value(42.)
                .disabled(true)
                .accessibility_label("Quantity")
                .into_any_element()
        },
    }),
    Block::H3("With External Label"),
    Block::Preview(Preview {
        id: "number-field-with-external-label",
        width: Some(256.),
        code: r#"// p-number-field-5
NumberField::new("quantity")
    .default_value(0.)
    .label(Label::new("Quantity"))"#,
        render: |_, _, _| {
            NumberField::new("number-field-with-external-label-field")
                .default_value(0.)
                .label(Label::new("Quantity"))
                .into_any_element()
        },
    }),
    Block::H3("With Scrub"),
    Block::Preview(Preview {
        id: "number-field-with-scrub",
        width: Some(256.),
        code: r#"// p-number-field-6
NumberField::new("quantity")
    .default_value(0.)
    .scrub_label("Quantity")"#,
        render: |_, _, _| {
            NumberField::new("number-field-with-scrub-field")
                .default_value(0.)
                .scrub_label("Quantity")
                .into_any_element()
        },
    }),
    Block::H3("With Range"),
    Block::Preview(Preview {
        id: "number-field-with-range",
        width: Some(256.),
        code: r#"// p-number-field-7
NumberField::new("quantity")
    .default_value(5.)
    .min(0.)
    .max(10.)
    .accessibility_label("Quantity")"#,
        render: |_, _, _| {
            NumberField::new("number-field-with-range-field")
                .default_value(5.)
                .min(0.)
                .max(10.)
                .accessibility_label("Quantity")
                .into_any_element()
        },
    }),
    Block::H3("With Formatted Value"),
    Block::Preview(Preview {
        id: "number-field-with-formatted-value",
        width: Some(256.),
        code: r#"// p-number-field-8
NumberField::new("quantity")
    .default_value(0.)
    .format(NumberFormat::default().prefix("$").decimals(2, 2))
    .accessibility_label("Amount in USD")"#,
        render: |_, _, _| {
            NumberField::new("number-field-with-formatted-value-field")
                .default_value(0.)
                .format(NumberFormat::default().prefix("$").decimals(2, 2))
                .accessibility_label("Amount in USD")
                .into_any_element()
        },
    }),
    Block::H3("With Step"),
    Block::Preview(Preview {
        id: "number-field-with-step",
        width: Some(256.),
        code: r#"// p-number-field-9
div()
    .flex()
    .flex_col()
    .gap(px(24.))
    .child(NumberField::new("step-10").default_value(0.).step(10.).scrub_label("Step 10"))
    .child(NumberField::new("step-01").default_value(0.).step(0.1).scrub_label("Step 0.1"))"#,
        render: |_, _, _| {
            div()
                .w_full()
                .flex()
                .flex_col()
                .gap(px(24.))
                .child(
                    NumberField::new("number-field-step-10")
                        .default_value(0.)
                        .step(10.)
                        .scrub_label("Step 10"),
                )
                .child(
                    NumberField::new("number-field-step-01")
                        .default_value(0.)
                        .step(0.1)
                        .scrub_label("Step 0.1"),
                )
                .into_any_element()
        },
    }),
    Block::H3("Form Integration"),
    Block::Preview(Preview {
        id: "number-field-form-integration",
        width: Some(256.),
        code: r#"// p-number-field-10
Form::new("form")
    .flex()
    .flex_col()
    .w_full()
    .max_w(px(256.))
    .gap(px(16.))
    .on_submit(move |window, cx| submit(window, cx))
    .child(Field::new().child(
        NumberField::new("quantity").default_value(1.).min(1.).max(100.).scrub_label("Quantity"),
    ))
    .submit(Button::new("submit").full_width().loading(loading).label("Submit"))"#,
        render: |_, window, cx| form(window, cx),
    }),
    Block::H2("Not ported"),
    Block::Bullets(&[
        "The cursor of the scrub area: Base UI locks the pointer and draws its own; here the system cursor moves.",
        "`readOnly`: use `disabled`, or keep the value in the app.",
        "`allowWheelScrub`, `snapOnStep`, `smallStep` (Alt) and blocking letters while typing.",
        "The value is announced when the typed text is confirmed, not on each letter.",
        "`alert(…)` after the form is sent, and the error of the schema: the field already keeps the value between 1 and 100.",
    ]),
];
