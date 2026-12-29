//! Página Checkbox — mesmo roteiro de coss.com/ui/docs/components/checkbox.
//!
//! Exemplos: `p-checkbox-1`, `p-checkbox-2`, `p-checkbox-3`, `p-checkbox-4` e
//! `p-checkbox-5`.

use std::time::Duration;

use coss_gpui::kit::{
    IntoElement, ParentElement as _, Styled as _, div, prelude::FluentBuilder as _, px,
};
use coss_gpui::{
    Button, Checkbox, Field, Label, theme::ActiveTheme as _, theme::radius, theme::with_alpha,
};

use crate::page::{Block, Preview};

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Checkbox",
        description: "A control allowing the user to toggle between checked and not checked.",
    },
    Block::Preview(Preview {
        id: "checkbox-hero",
        width: None,
        code: r#"Checkbox::new("terms").label("Accept terms and conditions")"#,
        render: |_, _, _| {
            Checkbox::new("checkbox-hero-box")
                .label("Accept terms and conditions")
                .into_any_element()
        },
    }),
    Block::H2("Installation"),
    Block::Text("Part of `coss-gpui`; see the Button page for the dependency."),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::Checkbox;"),
    Block::Code(r#"Checkbox::new("terms").checked(on).on_change(|on, _, cx| { /* … */ })"#),
    Block::Text(
        "Without `checked`, the checkbox keeps its own state from `default_checked`. Space toggles it and Enter does not, as in Base UI. `indeterminate` draws a dash: only part of what it stands for is checked.",
    ),
    Block::H2("API Reference"),
    Block::H3("Checkbox"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &["checked", "bool", "-", "Controlled state"],
            &[
                "default_checked",
                "bool",
                "false",
                "Initial state when it keeps its own",
            ],
            &[
                "indeterminate",
                "bool",
                "false",
                "Draws a dash instead of the check",
            ],
            &[
                "on_change",
                "Fn(bool, &mut Window, &mut App)",
                "-",
                "Receives the new state",
            ],
            &["disabled", "bool", "false", "64% opacity, no interaction"],
            &["invalid", "bool", "false", "aria-invalid colors"],
            &[
                "label",
                "impl Into<SharedString>",
                "-",
                "Text beside it; clicking it also toggles",
            ],
            &[
                "label_layout",
                "FnOnce(AnyElement, CheckboxLabel, bool) -> AnyElement",
                "-",
                "Custom layout; CheckboxLabel::wrap marks what toggles when clicked",
            ],
            &[
                "surface",
                "Hsla",
                "--background",
                "Color behind it, for the disabled group opacity",
            ],
        ],
    },
    Block::H2("Examples"),
    Block::H3("Disabled"),
    Block::Preview(Preview {
        id: "checkbox-disabled",
        width: None,
        code: r#"Checkbox::new("terms")
    .default_checked(true)
    .disabled(true)
    .label("Accept terms and conditions")"#,
        render: |_, _, _| {
            Checkbox::new("checkbox-disabled-box")
                .default_checked(true)
                .disabled(true)
                .label("Accept terms and conditions")
                .into_any_element()
        },
    }),
    Block::H3("With Description"),
    Block::Preview(Preview {
        id: "checkbox-with-description",
        width: None,
        code: r#"Checkbox::new("terms")
    .default_checked(true)
    .accessibility_label("Accept terms and conditions")
    .label_layout(move |checkbox, label, _| {
        div().flex().items_start().gap(px(8.))
            .child(checkbox)
            .child(div().flex().flex_col().gap(px(4.))
                .child(label.wrap(Label::new("Accept terms and conditions")))
                .child(div().text_size(px(12.)).line_height(px(16.)).text_color(muted)
                    .child("By clicking this checkbox, you agree to the terms and conditions.")))
            .into_any_element()
    })"#,
        render: |_, _, cx| {
            let muted = cx.theme().muted_foreground;
            Checkbox::new("checkbox-description-box")
                .default_checked(true)
                .accessibility_label("Accept terms and conditions")
                .label_layout(move |checkbox, label, _| {
                    div()
                        .flex()
                        .items_start()
                        .gap(px(8.))
                        .child(checkbox)
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(4.))
                                .child(label.wrap(Label::new("Accept terms and conditions")))
                                .child(div().text_size(px(12.)).line_height(px(16.)).text_color(muted).child(
                                    "By clicking this checkbox, you agree to the terms and conditions.",
                                )),
                        )
                        .into_any_element()
                })
                .into_any_element()
        },
    }),
    Block::H3("Card Style"),
    Block::Preview(Preview {
        id: "checkbox-card-style",
        width: None,
        code: r#"Checkbox::new("notifications")
    .default_checked(true)
    .accessibility_label("Enable notifications")
    .label_layout(move |checkbox, label, checked| {
        label.wrap(
            Label::empty().items_start().gap(px(8.)).rounded(px(10.)).border_1().p(px(12.))
                // `hover:bg-accent/50 has-data-checked:border-primary/48 has-data-checked:bg-accent/50`
                .border_color(if checked { with_alpha(primary, 0.48) } else { border })
                .when(checked, |this| this.bg(with_alpha(accent, 0.5)))
                .hover(move |s| s.bg(with_alpha(accent, 0.5)))
                .child(checkbox)
                .child(div().flex().flex_col().gap(px(4.))
                    .child("Enable notifications")
                    .child(div().text_size(px(12.)).line_height(px(16.)).text_color(muted)
                        .child("You can enable or disable notifications at any time."))),
        )
    })"#,
        render: |_, _, cx| {
            let theme = *cx.theme();
            Checkbox::new("checkbox-card-box")
                .default_checked(true)
                .accessibility_label("Enable notifications")
                .label_layout(move |checkbox, label, checked| {
                    label.wrap(
                        Label::empty()
                            .id("checkbox-card-label")
                            .items_start()
                            .gap(px(8.))
                            .rounded(px(radius::LG))
                            .border_1()
                            .border_color(if checked {
                                with_alpha(theme.primary, 0.48)
                            } else {
                                theme.border
                            })
                            .when(checked, |this| this.bg(with_alpha(theme.accent, 0.5)))
                            .hover(move |s| s.bg(with_alpha(theme.accent, 0.5)))
                            .p(px(12.))
                            .child(checkbox)
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(4.))
                                    .child("Enable notifications")
                                    .child(
                                        div()
                                            .text_size(px(12.))
                                            .line_height(px(16.))
                                            .text_color(theme.muted_foreground)
                                            .child("You can enable or disable notifications at any time."),
                                    ),
                            ),
                    )
                })
                .into_any_element()
        },
    }),
    Block::H3("Form Integration"),
    Block::Preview(Preview {
        id: "checkbox-form-integration",
        width: None,
        code: r#"div().flex().flex_col().gap(px(16.))
    .child(Field::new().child(
        Checkbox::new("terms").default_checked(true).label("Accept terms and conditions"),
    ))
    .child(Button::new("submit").label("Submit").loading(loading).on_click(submit))"#,
        render: |_, window, cx| {
            let loading = window.use_keyed_state("checkbox-form-loading", cx, |_, _| false);
            let busy = *loading.read(cx);
            div()
                .flex()
                .flex_col()
                .gap(px(16.))
                .child(
                    Field::new().child(
                        Checkbox::new("checkbox-form-box")
                            .default_checked(true)
                            .label("Accept terms and conditions"),
                    ),
                )
                .child(
                    Button::new("checkbox-form-submit")
                        .label("Submit")
                        .loading(busy)
                        .on_click(move |_, _, cx| {
                            loading.update(cx, |loading, cx| {
                                *loading = true;
                                cx.notify();
                            });
                            let loading = loading.clone();
                            cx.spawn(async move |cx| {
                                cx.background_executor()
                                    .timer(Duration::from_millis(800))
                                    .await;
                                loading.update(cx, |loading, cx| {
                                    *loading = false;
                                    cx.notify();
                                });
                            })
                            .detach();
                        }),
                )
                .into_any_element()
        },
    }),
    Block::H2("Not ported"),
    Block::Bullets(&[
        "`Form` (`w-auto`): submitting reads the state you keep; the `alert` of the example is not shown.",
        "Checkbox Group: not ported yet.",
    ]),
];
