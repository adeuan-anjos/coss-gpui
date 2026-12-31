//! Página Radio Group — mesmo roteiro de coss.com/ui/docs/components/radio-group.

use std::time::Duration;

use coss_gpui::kit::{
    AnyElement, App, FontWeight, IntoElement, ParentElement as _, PromptLevel, SharedString,
    Styled as _, Window, div, px,
};
use coss_gpui::{Button, Fieldset, FieldsetLegend, Form, Label, Radio, RadioGroup};

use crate::page::{Block, Preview};

fn form(window: &mut Window, cx: &mut App) -> AnyElement {
    let value = window.use_keyed_state("radio-form-value", cx, |_, _| SharedString::from("next"));
    let loading = window.use_keyed_state("radio-form-loading", cx, |_, _| false);
    let is_loading = *loading.read(cx);
    let (submitted, chosen) = (value.clone(), value.clone());
    Form::new("radio-form")
        .flex()
        .flex_col()
        .w_full()
        .max_w(px(160.))
        .gap(px(16.))
        .on_submit(move |window, cx| {
            let value = submitted.read(cx).clone();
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
                    cx.update(|window, cx| {
                        loading.update(cx, |loading, cx| {
                            *loading = false;
                            cx.notify();
                        });
                        // `alert(…)`.
                        drop(window.prompt(
                            PromptLevel::Info,
                            &format!("Selected: {value}"),
                            None,
                            &["OK"],
                            cx,
                        ));
                    })
                    .ok();
                })
                .detach();
        })
        .child(
            Fieldset::new("radio-form-fieldset")
                .flex()
                .flex_col()
                .items_start()
                .gap(px(8.))
                .legend(
                    FieldsetLegend::new("Frameworks")
                        .font_weight(FontWeight::MEDIUM)
                        .text_size(px(14.))
                        .line_height(px(20.)),
                )
                .child(
                    RadioGroup::new("radio-form-group")
                        .value(Some(value.read(cx).clone()))
                        .radio(Radio::new("next", Label::new("Next.js")))
                        .radio(Radio::new("vite", Label::new("Vite")))
                        .radio(Radio::new("astro", Label::new("Astro")))
                        .on_change(move |value, _, cx| {
                            chosen.update(cx, |own, cx| {
                                *own = value.clone();
                                cx.notify();
                            })
                        }),
                ),
        )
        .submit(
            Button::new("radio-form-submit")
                .full_width()
                .loading(is_loading)
                .label("Submit"),
        )
        .into_any_element()
}

/// Uma figura de exemplo: um tabuleiro de quatro casas.
fn board(light: u32, dark: u32) -> impl IntoElement {
    let square = |color| div().flex_1().h_full().bg(coss_gpui::kit::rgb(color));
    let row = |a, b| div().flex().flex_1().child(square(a)).child(square(b));
    div()
        .flex()
        .flex_col()
        .w_full()
        .h(px(72.)) // gpui: figura de exemplo
        .rounded(px(6.)) // gpui: figura de exemplo
        .overflow_hidden()
        .child(row(light, dark))
        .child(row(dark, light))
}

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Radio Group",
        description: "A set of checkable buttons where no more than one of the buttons can be checked at a time.",
    },
    Block::Preview(Preview {
        id: "radio-group-hero",
        width: None,
        code: r#"// p-radio-group-1
RadioGroup::new("group")
    .accessibility_label("Framework")
    .default_value("next")
    .radio(Radio::new("next", Label::new("Next.js")))
    .radio(Radio::new("vite", Label::new("Vite")))
    .radio(Radio::new("astro", Label::new("Astro")))"#,
        render: |_, _, _| {
            RadioGroup::new("radio-group-hero-group")
                .accessibility_label("Framework")
                .default_value("next")
                .radio(Radio::new("next", Label::new("Next.js")))
                .radio(Radio::new("vite", Label::new("Vite")))
                .radio(Radio::new("astro", Label::new("Astro")))
                .into_any_element()
        },
    }),
    Block::H2("Installation"),
    Block::Text("Part of `coss-gpui`; see the Button page for the dependency."),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::{Label, Radio, RadioGroup};"),
    Block::Code(
        r#"// Controlled: the application owns the choice.
RadioGroup::new("pieces")
    .value(Some(pieces))
    .cards(true)
    .columns(3)
    .accessibility_label("Pieces")
    .radio(Radio::new("merida", Label::new("Merida")).figure(board))
    .on_change(|value, _, cx| { /* … */ })"#,
    ),
    Block::H2("API Reference"),
    Block::H3("RadioGroup"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "value",
                "Option<impl Into<SharedString>>",
                "-",
                "Controlled choice",
            ],
            &[
                "default_value",
                "impl Into<SharedString>",
                "-",
                "First choice of a group that keeps its own",
            ],
            &["radio / radios", "Radio", "-", "The options, in order"],
            &[
                "cards",
                "bool",
                "false",
                "Each option in a card, clickable as a whole",
            ],
            &["columns", "u16", "1", "Columns of the same width"],
            &["disabled", "bool", "false", "Disables every option"],
            &["invalid", "bool", "false", "Error border and ring"],
            &[
                "accessibility_label",
                "impl Into<SharedString>",
                "-",
                "Name of the group",
            ],
            &["on_change", "Fn(&SharedString, …)", "-", "The new choice"],
        ],
    },
    Block::H3("Radio"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "new",
                "impl Into<SharedString>, Label",
                "-",
                "The value and the text",
            ],
            &[
                "description",
                "impl Into<SharedString>",
                "-",
                "A smaller text below",
            ],
            &[
                "figure",
                "impl IntoElement",
                "-",
                "Not part of coss ui: a drawing above the name, in a card",
            ],
            &["disabled", "bool", "false", "Shown, but cannot be chosen"],
        ],
    },
    Block::H2("Accessibility"),
    Block::Text(
        "Follows the Radio Group pattern of the WAI-ARIA APG: the whole group is one tab stop, on the chosen option. The circle stays visible in a card, so the choice does not depend on the color of the border alone.",
    ),
    Block::Table {
        head: &["Key", "Action"],
        rows: &[
            &[
                "Tab",
                "Enters on the chosen option, or on the first one; the next Tab leaves",
            ],
            &[
                "Down / Right, Up / Left",
                "Chooses the next / previous option in reading order, also in a grid, and wraps around",
            ],
            &["Space", "Chooses the focused option"],
        ],
    },
    Block::H2("Examples"),
    Block::H3("Disabled"),
    Block::Preview(Preview {
        id: "radio-group-disabled",
        width: None,
        code: r#"// p-radio-group-2
RadioGroup::new("group")
    .accessibility_label("Framework")
    .default_value("next")
    .radio(Radio::new("next", Label::new("Next.js")))
    .radio(Radio::new("vite", Label::new("Vite (disabled)")).disabled(true))
    .radio(Radio::new("astro", Label::new("Astro")))"#,
        render: |_, _, _| {
            RadioGroup::new("radio-group-disabled-group")
                .accessibility_label("Framework")
                .default_value("next")
                .radio(Radio::new("next", Label::new("Next.js")))
                .radio(Radio::new("vite", Label::new("Vite (disabled)")).disabled(true))
                .radio(Radio::new("astro", Label::new("Astro")))
                .into_any_element()
        },
    }),
    Block::H3("With Description"),
    Block::Preview(Preview {
        id: "radio-group-with-description",
        width: None,
        code: r#"// p-radio-group-3
RadioGroup::new("group")
    .accessibility_label("Subscription plan")
    .default_value("r-1")
    .radio(
        Radio::new("r-1", Label::new("Free")).description("Basic features for personal use."),
    )
    .radio(
        Radio::new("r-2", Label::new("Pro")).description("Advanced tools for professionals."),
    )"#,
        render: |_, _, _| {
            RadioGroup::new("radio-group-with-description-group")
                .accessibility_label("Subscription plan")
                .default_value("r-1")
                .radio(
                    Radio::new("r-1", Label::new("Free"))
                        .description("Basic features for personal use."),
                )
                .radio(
                    Radio::new("r-2", Label::new("Pro"))
                        .description("Advanced tools for professionals."),
                )
                .into_any_element()
        },
    }),
    Block::H3("Card Style"),
    Block::Preview(Preview {
        id: "radio-group-card-style",
        width: None,
        code: r#"// p-radio-group-4
RadioGroup::new("group")
    .accessibility_label("Notification method")
    .default_value("r-1")
    .cards(true)
    .radio(
        Radio::new("r-1", Label::new("Email")).description("Receive notifications via email."),
    )
    .radio(
        Radio::new("r-2", Label::new("SMS"))
            .description("Receive notifications via text message."),
    )"#,
        render: |_, _, _| {
            RadioGroup::new("radio-group-card-style-group")
                .accessibility_label("Notification method")
                .default_value("r-1")
                .cards(true)
                .radio(
                    Radio::new("r-1", Label::new("Email"))
                        .description("Receive notifications via email."),
                )
                .radio(
                    Radio::new("r-2", Label::new("SMS"))
                        .description("Receive notifications via text message."),
                )
                .into_any_element()
        },
    }),
    Block::H3("Form Integration"),
    Block::Preview(Preview {
        id: "radio-group-form-integration",
        width: None,
        code: r#"// p-radio-group-5
Form::new("form")
    .flex()
    .flex_col()
    .w_full()
    .max_w(px(160.))
    .gap(px(16.))
    .on_submit(move |window, cx| submit(window, cx))
    .child(
        Fieldset::new("frameworks")
            .flex()
            .flex_col()
            .items_start()
            .gap(px(8.))
            .legend(FieldsetLegend::new("Frameworks"))
            .child(
                RadioGroup::new("group")
                    .value(Some(value))
                    .radio(Radio::new("next", Label::new("Next.js")))
                    .radio(Radio::new("vite", Label::new("Vite")))
                    .radio(Radio::new("astro", Label::new("Astro")))
                    .on_change(choose),
            ),
    )
    .submit(Button::new("submit").full_width().loading(loading).label("Submit"))"#,
        render: |_, window, cx| form(window, cx),
    }),
    Block::H2("Extensions"),
    Block::H3("Cards with a figure"),
    Block::Text(
        "Not part of coss ui. `Radio::figure` puts any drawing above the name, and `columns` lays the cards in a grid. The arrows follow the reading order.",
    ),
    Block::Preview(Preview {
        id: "radio-group-figure",
        width: Some(420.),
        code: r#"RadioGroup::new("board")
    .accessibility_label("Board")
    .default_value("wood")
    .cards(true)
    .columns(3)
    .radio(Radio::new("wood", Label::new("Wood")).figure(board(0xe8cfa8, 0xa87848)))
    .radio(Radio::new("green", Label::new("Green")).figure(board(0xebecd0, 0x739552)))
    .radio(Radio::new("blue", Label::new("Blue")).figure(board(0xdee3e6, 0x8ca2ad)))"#,
        render: |_, _, _| {
            RadioGroup::new("radio-group-figure-group")
                .accessibility_label("Board")
                .default_value("wood")
                .cards(true)
                .columns(3)
                .radio(Radio::new("wood", Label::new("Wood")).figure(board(0xe8cfa8, 0xa87848)))
                .radio(Radio::new("green", Label::new("Green")).figure(board(0xebecd0, 0x739552)))
                .radio(Radio::new("blue", Label::new("Blue")).figure(board(0xdee3e6, 0x8ca2ad)))
                .into_any_element()
        },
    }),
    Block::H2("Not ported"),
    Block::Bullets(&["`readOnly`, `required` and the value in a native form."]),
];
