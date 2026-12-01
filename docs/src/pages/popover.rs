//! Página Popover — mesmo roteiro de coss.com/ui/docs/components/popover.

use coss_gpui::kit::{IntoElement, ParentElement as _, Styled as _, div, px};
use coss_gpui::{
    Button, ButtonSize, ButtonVariant, IconName, Input, InputGroup, InputGroupAddon, InputState,
    Popover, PopoverDescription, PopoverTitle, Side, Textarea,
};

use crate::page::{Block, Preview};
use crate::pages::util::{col, opened, textarea};

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Popover",
        description: "An accessible popup anchored to a button.",
    },
    Block::Preview(Preview {
        id: "popover-hero",
        width: None,
        code: r#"Popover::new("feedback", Button::new("open").variant(ButtonVariant::Outline).label("Open Popover"))
    .width(320.)
    .content(move |popover, _, _| {
        let popover = popover.clone();
        div()
            .flex()
            .flex_col()
            .child(div().mb(px(16.))
                .child(PopoverTitle::new("Send us feedback").size(16.))
                .child(PopoverDescription::new("Let us know how we can improve.")))
            .child(div().flex().flex_col().gap(px(16.))
                .child(Textarea::new(&feedback).accessibility_label("Send feedback"))
                .child(Button::new("send")
                    .label("Send feedback")
                    .on_click(move |_, window, cx| popover.close(window, cx))))
    })"#,
        render: |_, window, cx| {
            let feedback = textarea("popover-hero-feedback", "How can we improve?", window, cx);
            Popover::new(
                "popover-hero-popover",
                Button::new("popover-hero-trigger")
                    .variant(ButtonVariant::Outline)
                    .label("Open Popover"),
            )
            .width(320.)
            .default_open(opened("popover-hero-popover"))
            .content(move |control, _, _| {
                let control = control.clone();
                col(0.)
                    .child(
                        div()
                            .mb(px(16.))
                            .child(PopoverTitle::new("Send us feedback").size(16.))
                            .child(PopoverDescription::new("Let us know how we can improve.")),
                    )
                    .child(
                        col(16.)
                            .child(Textarea::new(&feedback).accessibility_label("Send feedback"))
                            .child(
                                Button::new("popover-hero-send")
                                    .label("Send feedback")
                                    .on_click(move |_, window, cx| control.close(window, cx)),
                            ),
                    )
            })
            .into_any_element()
        },
    }),
    Block::H2("Installation"),
    Block::Text("Part of `coss-gpui`; see the Button page for the dependency."),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::{Popover, PopoverTitle, PopoverDescription};"),
    Block::Code(
        r#"Popover::new("popover", trigger)
    .content(|popover, _, _| div()
        .child(PopoverTitle::new("Title"))
        .child(PopoverDescription::new("Description")))"#,
    ),
    Block::Text(
        "The popover opens on click, moves focus to the first focusable element inside it (the popup itself when there is none), and closes with Escape, a click outside, or `popover.close(window, cx)` (PopoverClose). Focus returns to where it was. Open state, dismissal and focus handling come from `Popover` in `gpui-base`.",
    ),
    Block::H2("API Reference"),
    Block::H3("Popover"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "new",
                "id, impl IntoElement",
                "-",
                "The trigger (PopoverTrigger)",
            ],
            &[
                "content",
                "Fn(&PopoverControl, &mut Window, &mut App) -> impl IntoElement",
                "-",
                "The popup content (PopoverPopup), built when it opens",
            ],
            &[
                "side / align / side_offset",
                "Side / Align / f32",
                "Bottom / Center / 4.",
                "Placement",
            ],
            &["width", "f32", "content", "Fixed popup width"],
            &[
                "open_on_hover",
                "bool",
                "false",
                "Opens on hover after `delay` (300 ms) without moving focus",
            ],
            &[
                "tooltip_style",
                "bool",
                "false",
                "Small text, rounded-md, px-2 py-1",
            ],
        ],
    },
    Block::H3("PopoverTitle"),
    Block::Text("`font-semibold text-lg leading-none`; `size(16.)` for `text-base`."),
    Block::H3("PopoverDescription"),
    Block::Text("`text-muted-foreground text-sm`."),
    Block::H2("Examples"),
    Block::H3("With Close Button"),
    Block::Preview(Preview {
        id: "popover-close",
        width: None,
        code: r#"Popover::new("notifications", Button::new("open").variant(ButtonVariant::Outline).label("Open Popover"))
    .width(320.)
    .content(|popover, _, _| {
        let (x, close) = (popover.clone(), popover.clone());
        div().relative()
            // `absolute end-2 top-2`: o padding do popup é 16 px.
            .child(div().absolute().top(px(-8.)).right(px(-8.)).child(
                Button::new("x").size(ButtonSize::Icon).variant(ButtonVariant::Ghost)
                    .icon(IconName::X).accessibility_label("Close")
                    .on_click(move |_, window, cx| x.close(window, cx)),
            ))
            .child(div().mb(px(8.))
                .child(PopoverTitle::new("Notifications").size(16.))
                .child(PopoverDescription::new("You are all caught up. Good job!")))
            .child(Button::new("close").variant(ButtonVariant::Outline).label("Close")
                .on_click(move |_, window, cx| close.close(window, cx)))
    })"#,
        render: |_, _, _| {
            Popover::new(
                "popover-close-popover",
                Button::new("popover-close-trigger")
                    .variant(ButtonVariant::Outline)
                    .label("Open Popover"),
            )
            .width(320.)
            .content(|control, _, _| {
                let (x, close) = (control.clone(), control.clone());
                div()
                    .relative()
                    .child(
                        div().absolute().top(px(-8.)).right(px(-8.)).child(
                            Button::new("popover-close-x")
                                .size(ButtonSize::Icon)
                                .variant(ButtonVariant::Ghost)
                                .icon(IconName::X)
                                .accessibility_label("Close")
                                .on_click(move |_, window, cx| x.close(window, cx)),
                        ),
                    )
                    .child(
                        div()
                            .mb(px(8.))
                            .child(PopoverTitle::new("Notifications").size(16.))
                            .child(PopoverDescription::new("You are all caught up. Good job!")),
                    )
                    // O botão é `inline-flex`: fica do tamanho dele.
                    .child(
                        div().flex().child(
                            Button::new("popover-close-button")
                                .variant(ButtonVariant::Outline)
                                .label("Close")
                                .on_click(move |_, window, cx| close.close(window, cx)),
                        ),
                    )
            })
            .into_any_element()
        },
    }),
    Block::H3("Tooltip Style"),
    Block::Preview(Preview {
        id: "popover-tooltip-style",
        width: Some(256.),
        code: r#"let password = window.use_keyed_state("password", cx, |window, cx| {
    InputState::new(window, cx).placeholder("Password").masked(true)
});
InputGroup::new("password-group")
    .input(Input::new(&password).accessibility_label("Password").sensitive(true))
    .addon(InputGroupAddon::inline_end().trigger(
        Popover::new("requirements", Button::new("info")
                .size(ButtonSize::IconXs)
                .in_input_group()
                .variant(ButtonVariant::Ghost)
                .icon(IconName::Info)
                .accessibility_label("Password requirements"))
            .open_on_hover(true)
            .tooltip_style(true)
            .side(Side::Top)
            .content(|_, _, _| div().child("Min. 8 characters")),
    ))"#,
        render: |_, window, cx| {
            let state = window.use_keyed_state("popover-tooltip-style-state", cx, |window, cx| {
                InputState::new(window, cx)
                    .placeholder("Password")
                    .masked(true)
            });
            InputGroup::new("popover-tooltip-style-group")
                .input(
                    Input::new(&state)
                        .accessibility_label("Password")
                        .sensitive(true),
                )
                .addon(
                    InputGroupAddon::inline_end().trigger(
                        Popover::new(
                            "popover-tooltip-style-popover",
                            Button::new("popover-tooltip-style-info")
                                .size(ButtonSize::IconXs)
                                .in_input_group()
                                .variant(ButtonVariant::Ghost)
                                .icon(IconName::Info)
                                .accessibility_label("Password requirements"),
                        )
                        .open_on_hover(true)
                        .tooltip_style(true)
                        .side(Side::Top)
                        .default_open(opened("popover-tooltip-style-popover"))
                        .content(|_, _, _| div().child("Min. 8 characters")),
                    ),
                )
                .into_any_element()
        },
    }),
    Block::H2("Differences from coss ui"),
    Block::Text(
        "When the content does not fit, coss ui scrolls the popup with plain `overflow-y-auto`: the system scrollbar and no fade at the edges. Dialog and Drawer in coss ui use Scroll Area with `scrollFade`, so coss-gpui does the same here on purpose: thin Base UI scrollbars and a 24 px fade at the edge that still has content.",
    ),
    Block::H2("Not ported"),
    Block::Bullets(&[
        "`PopoverCreateHandle` (one popup shared by several triggers, the \"Animated Popovers\" example).",
        "The entry animation fades opacity only; GPUI cannot scale elements.",
        "The hero's `Form` and `Field`: they are not ported yet, so the textarea and the button sit in a plain column. In the original, \"Send feedback\" submits the form (`preventDefault`) and the popup stays open; here the button closes the popup.",
    ]),
];
