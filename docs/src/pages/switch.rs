//! Página Switch — mesmo roteiro de coss.com/ui/docs/components/switch.

use coss_gpui::kit::{
    IntoElement, ParentElement as _, Styled as _, div, prelude::FluentBuilder as _, px,
};
use coss_gpui::{Label, Switch, theme::ActiveTheme as _, theme::radius, theme::with_alpha};

use crate::page::{Block, Preview};

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Switch",
        description: "A control that indicates whether a setting is on or off.",
    },
    Block::Preview(Preview {
        id: "switch-hero",
        width: None,
        code: r#"Switch::new("marketing").label("Marketing emails")"#,
        render: |_, _, _| {
            Switch::new("switch-hero-switch")
                .label("Marketing emails")
                .into_any_element()
        },
    }),
    Block::H2("Installation"),
    Block::Text("Part of `coss-gpui`; see the Button page for the dependency."),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::Switch;"),
    Block::Code(r#"Switch::new("airplane").checked(on).on_change(|on, _, cx| { /* … */ })"#),
    Block::Text(
        "Without `checked`, the switch keeps its own state from `default_checked`. Space and Enter toggle it, and clicking a label toggles it and moves focus to it; focus and the disabled state come from the unstyled `Button` in `gpui-base`, announced as a switch.",
    ),
    Block::H2("API Reference"),
    Block::H3("Switch"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &["checked", "bool", "-", "Controlled state"],
            &[
                "default_checked",
                "bool",
                "false",
                "Initial state when the switch keeps its own",
            ],
            &[
                "on_change",
                "Fn(bool, &mut Window, &mut App)",
                "-",
                "Receives the new state",
            ],
            &[
                "thumb_size",
                "f32",
                "16.",
                "--thumb-size; the track is 2 × size − 2 by size + 2",
            ],
            &["disabled", "bool", "false", "64% opacity, no interaction"],
            &[
                "label",
                "impl Into<SharedString>",
                "-",
                "Text beside the switch; clicking it also toggles (<Label><Switch />…</Label>)",
            ],
            &[
                "label_layout",
                "FnOnce(AnyElement, SwitchLabel, bool) -> AnyElement",
                "-",
                "Custom layout; SwitchLabel::wrap marks what toggles when clicked (<Label htmlFor>)",
            ],
            &[
                "surface",
                "Hsla",
                "--background",
                "Color behind the switch, for the disabled group opacity",
            ],
        ],
    },
    Block::H2("Examples"),
    Block::H3("Disabled"),
    Block::Preview(Preview {
        id: "switch-disabled",
        width: None,
        code: r#"Switch::new("marketing").label("Marketing emails").disabled(true)"#,
        render: |_, _, _| {
            Switch::new("switch-disabled-switch")
                .label("Marketing emails")
                .disabled(true)
                .into_any_element()
        },
    }),
    Block::H3("With Description"),
    Block::Preview(Preview {
        id: "switch-description",
        width: None,
        code: r#"Switch::new("marketing")
    .default_checked(true)
    .accessibility_label("Marketing emails")
    .label_layout(move |switch, label, _| {
        div().flex().items_start().gap(px(8.))
            .child(switch)
            .child(div().flex().flex_col().gap(px(4.))
                .child(label.wrap(Label::new("Marketing emails")))
                .child(div().text_size(px(12.)).line_height(px(16.)).text_color(muted)
                    .child("By enabling marketing emails, you agree to receive emails.")))
            .into_any_element()
    })"#,
        render: |_, _, cx| {
            let muted = cx.theme().muted_foreground;
            Switch::new("switch-description-switch")
                .default_checked(true)
                .accessibility_label("Marketing emails")
                .label_layout(move |switch, label, _| {
                    div()
                        .flex()
                        .items_start()
                        .gap(px(8.))
                        .child(switch)
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(4.))
                                .child(label.wrap(Label::new("Marketing emails")))
                                .child(
                                    div()
                                        .text_size(px(12.))
                                        .line_height(px(16.))
                                        .text_color(muted)
                                        .child(
                                            "By enabling marketing emails, you agree to receive emails.",
                                        ),
                                ),
                        )
                        .into_any_element()
                })
                .into_any_element()
        },
    }),
    Block::H3("Customizing Size"),
    Block::Preview(Preview {
        id: "switch-size",
        width: None,
        code: r#"Switch::new("small").thumb_size(12.).accessibility_label("Notifications")"#,
        render: |_, _, _| {
            Switch::new("switch-size-switch")
                .thumb_size(12.)
                .accessibility_label("Notifications")
                .into_any_element()
        },
    }),
    Block::H3("Card Style"),
    Block::Preview(Preview {
        id: "switch-card",
        width: None,
        code: r#"Switch::new("notifications")
    .thumb_size(12.)
    .default_checked(true)
    .accessibility_label("Enable notifications")
    .label_layout(move |switch, label, checked| {
        label.wrap(
            Label::empty().gap(px(24.)).rounded(px(10.)).border_1().p(px(12.))
                // `hover:bg-accent/50 has-data-checked:border-primary/48 has-data-checked:bg-accent/50`
                .border_color(if checked { with_alpha(primary, 0.48) } else { border })
                .when(checked, |this| this.bg(with_alpha(accent, 0.5)))
                .hover(move |s| s.bg(with_alpha(accent, 0.5)))
                .child(div().flex().flex_col().gap(px(4.))
                    .child("Enable notifications")
                    .child(div().text_size(px(12.)).line_height(px(16.))
                        .text_color(muted)
                        .child("You can enable or disable notifications at any time.")))
                .child(switch),
        )
    })"#,
        render: |_, _, cx| {
            let theme = *cx.theme();
            Switch::new("switch-card-switch")
                .thumb_size(12.)
                .default_checked(true)
                .accessibility_label("Enable notifications")
                .label_layout(move |switch, label, checked| {
                    // `<Label className="flex items-center gap-6 rounded-lg border p-3
                    // hover:bg-accent/50 has-data-checked:border-primary/48
                    // has-data-checked:bg-accent/50">`.
                    label.wrap(
                        Label::empty()
                            .id("switch-card-label")
                            .gap(px(24.))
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
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(4.))
                                    .child("Enable notifications")
                                    .child(
                                        // `text-muted-foreground text-xs`: o peso
                                        // é o `font-medium` do Label (herdado).
                                        div()
                                            .text_size(px(12.))
                                            .line_height(px(16.))
                                            .text_color(theme.muted_foreground)
                                            .child(
                                                "You can enable or disable notifications at any time.",
                                            ),
                                    ),
                            )
                            .child(switch),
                    )
                })
                .into_any_element()
        },
    }),
    Block::H2("Not ported"),
    Block::Bullets(&[
        "`<Label htmlFor>`: GPUI has no label association, so `Switch::label` and `Switch::label_layout` build the clickable label together with the switch.",
        "Form Integration: `Form` and `Field` are not ported yet.",
    ]),
];
