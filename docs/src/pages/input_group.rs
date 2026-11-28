//! Página Input Group — mesmo roteiro de coss.com/ui/docs/components/input-group.

use coss_gpui::kit::{IntoElement, ParentElement as _, Styled as _, div};
use coss_gpui::{
    Badge, BadgeVariant, Button, ButtonSize, ButtonVariant, IconName, Input, InputGroup,
    InputGroupAddon, InputGroupText, InputSize, InputState, Kbd, Label, Menu, MenuItem, Popover,
    Side, Textarea, Tooltip, theme::ActiveTheme as _,
};

use crate::page::{Block, Preview};
use crate::pages::util::{input, input_with_value, textarea};

fn info_popover(id: &'static str, text: &'static str) -> Popover {
    Popover::new(
        id,
        Button::new((id, 0u32))
            .size(ButtonSize::IconXs)
            .variant(ButtonVariant::Ghost)
            .icon(IconName::Info)
            .accessibility_label("More information"),
    )
    .open_on_hover(true)
    .tooltip_style(true)
    .side(Side::Top)
    .content(move |_, _, _| div().child(text))
}

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Input Group",
        description: "A flexible component for grouping inputs with addons, buttons, and other elements.",
    },
    Block::Preview(Preview {
        id: "ig-hero",
        width: Some(256.),
        code: r#"InputGroup::new("search")
    .input(Input::new(&query).accessibility_label("Search"))
    .addon(InputGroupAddon::new().icon(IconName::Search))"#,
        render: |_, window, cx| {
            let state = input("ig-hero-state", "Search", window, cx);
            InputGroup::new("ig-hero-group")
                .input(Input::new(&state).accessibility_label("Search"))
                .addon(InputGroupAddon::new().icon(IconName::Search))
                .into_any_element()
        },
    }),
    Block::H2("Installation"),
    Block::Text("Part of `coss-gpui`; see the Button page for the dependency."),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::{Input, InputGroup, InputGroupAddon, InputGroupText, IconName};"),
    Block::Code(
        r#"InputGroup::new("email")
    .input(Input::new(&email))
    .addon(InputGroupAddon::new().icon(IconName::Mail))"#,
    ),
    Block::H2("API Reference"),
    Block::H3("InputGroup"),
    Block::Text("The main component that wraps an input or textarea and its addons."),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &["input", "Input", "-", "Single-line field (InputGroupInput)"],
            &[
                "textarea",
                "Textarea",
                "-",
                "Multi-line field (InputGroupTextarea)",
            ],
            &[
                "addon",
                "InputGroupAddon",
                "-",
                "Adds an addon; its position comes from its align",
            ],
            &[
                "accessibility_label",
                "SharedString",
                "-",
                "Name of the group (role=\"group\")",
            ],
        ],
    },
    Block::Text(
        "Size, disabled and invalid state come from the field: `Input::new(&state).size(InputSize::Sm)` makes the whole group small, and the frame follows the field's focus.",
    ),
    Block::H3("InputGroupAddon"),
    Block::Text(
        "A container for addons like icons, text, buttons, and other elements. Can be positioned at the start or end (inline), or top or bottom (block) of the input.",
    ),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "align",
                "AddonAlign",
                "InlineStart",
                "InlineStart, InlineEnd, BlockStart or BlockEnd (also inline_end(), block_start(), block_end())",
            ],
            &[
                "icon / spinner",
                "IconName / -",
                "-",
                "16 px icon at 80% opacity",
            ],
            &["text", "InputGroupText", "-", "Muted helper text"],
            &[
                "button / badge / kbd",
                "Button / Badge / Kbd",
                "-",
                "Controls; the addon moves 8, 6 or 5.6 px towards the edge, as in the original",
            ],
            &[
                "trigger",
                "impl IntoElement",
                "-",
                "Popover, Menu or Tooltip whose trigger is a button",
            ],
            &[
                "child",
                "impl IntoElement",
                "-",
                "Any non-interactive element, such as a Label",
            ],
            &[
                "push_end",
                "-",
                "-",
                "Pushes the next item to the end of the row (ml-auto)",
            ],
        ],
    },
    Block::Text(
        "Clicking an addon outside its controls focuses the field, as the original's `onMouseDown` does.",
    ),
    Block::H3("InputGroupText"),
    Block::Text(
        "A text container component for displaying text content within an `InputGroupAddon`. Automatically styles text with muted foreground color and handles icon sizing.",
    ),
    Block::H2("Examples"),
    Block::H3("With End Icon"),
    Block::Preview(Preview {
        id: "ig-end-icon",
        width: Some(256.),
        code: r#"InputGroup::new("email")
    .input(Input::new(&email).accessibility_label("Email"))
    .addon(InputGroupAddon::inline_end().icon(IconName::Mail))"#,
        render: |_, window, cx| {
            let state = input("ig-end-icon-state", "Email", window, cx);
            InputGroup::new("ig-end-icon-group")
                .input(Input::new(&state).accessibility_label("Email"))
                .addon(InputGroupAddon::inline_end().icon(IconName::Mail))
                .into_any_element()
        },
    }),
    Block::H3("With Start Text"),
    Block::Preview(Preview {
        id: "ig-start-text",
        width: Some(256.),
        code: r#"InputGroup::new("url")
    .input(Input::new(&slug).padding_left(0.))
    .addon(InputGroupAddon::new().text(InputGroupText::new("i.cal.com/")))"#,
        render: |_, window, cx| {
            let state = input("ig-start-text-state", "coss", window, cx);
            InputGroup::new("ig-start-text-group")
                .input(
                    Input::new(&state)
                        .padding_left(0.)
                        .accessibility_label("Set your URL"),
                )
                .addon(InputGroupAddon::new().text(InputGroupText::new("i.cal.com/")))
                .into_any_element()
        },
    }),
    Block::H3("With End Text"),
    Block::Preview(Preview {
        id: "ig-end-text",
        width: Some(256.),
        code: r#"InputGroup::new("username")
    .input(Input::new(&username))
    .addon(InputGroupAddon::inline_end().text(InputGroupText::new("@coss.com")))"#,
        render: |_, window, cx| {
            let state = input("ig-end-text-state", "Choose a username", window, cx);
            InputGroup::new("ig-end-text-group")
                .input(Input::new(&state))
                .addon(InputGroupAddon::inline_end().text(InputGroupText::new("@coss.com")))
                .into_any_element()
        },
    }),
    Block::H3("With Start and End Text"),
    Block::Preview(Preview {
        id: "ig-both-text",
        width: Some(256.),
        code: r#"InputGroup::new("domain")
    .input(Input::new(&domain).padding_left(0.).padding_right(0.))
    .addon(InputGroupAddon::new().text(InputGroupText::new("https://")))
    .addon(InputGroupAddon::inline_end().text(InputGroupText::new(".com")))"#,
        render: |_, window, cx| {
            let state = input("ig-both-text-state", "coss", window, cx);
            InputGroup::new("ig-both-text-group")
                .input(
                    Input::new(&state)
                        .padding_left(0.)
                        .padding_right(0.)
                        .accessibility_label("Enter your domain"),
                )
                .addon(InputGroupAddon::new().text(InputGroupText::new("https://")))
                .addon(InputGroupAddon::inline_end().text(InputGroupText::new(".com")))
                .into_any_element()
        },
    }),
    Block::H3("With Tooltip"),
    Block::Preview(Preview {
        id: "ig-tooltip",
        width: Some(256.),
        code: r#"let password = window.use_keyed_state("password", cx, |window, cx| {
    InputState::new(window, cx).placeholder("Password").masked(true)
});
InputGroup::new("password")
    .input(Input::new(&password))
    .addon(InputGroupAddon::inline_end().trigger(
        Popover::new("requirements", Button::new("info")
            .size(ButtonSize::IconXs)
            .variant(ButtonVariant::Ghost)
            .icon(IconName::Info))
            .open_on_hover(true)
            .tooltip_style(true)
            .side(Side::Top)
            .content(|_, _, _| div().child("Min. 8 characters")),
    ))"#,
        render: |_, window, cx| {
            let state = window.use_keyed_state("ig-tooltip-state", cx, |window, cx| {
                InputState::new(window, cx)
                    .placeholder("Password")
                    .masked(true)
            });
            InputGroup::new("ig-tooltip-group")
                .input(
                    Input::new(&state)
                        .accessibility_label("Password")
                        .sensitive(true),
                )
                .addon(
                    InputGroupAddon::inline_end()
                        .trigger(info_popover("ig-tooltip-popover", "Min. 8 characters")),
                )
                .into_any_element()
        },
    }),
    Block::H3("With Icon Button"),
    Block::Preview(Preview {
        id: "ig-icon-button",
        width: Some(256.),
        code: r#"InputGroup::new("url")
    .input(Input::new(&url))
    .addon(InputGroupAddon::inline_end().trigger(
        Tooltip::new("copy", Button::new("copy")
            .size(ButtonSize::IconXs)
            .variant(ButtonVariant::Ghost)
            .icon(IconName::Copy)
            .on_click(move |_, _, cx| {
                cx.write_to_clipboard(ClipboardItem::new_string(url.read(cx).value().to_string()))
            }))
        .content("Copy to clipboard"),
    ))"#,
        render: |_, window, cx| {
            let state = input_with_value("ig-icon-button-state", "https://coss.com", window, cx);
            let copy_from = state.clone();
            InputGroup::new("ig-icon-button-group")
                .input(Input::new(&state).accessibility_label("Url"))
                .addon(
                    InputGroupAddon::inline_end().trigger(
                        Tooltip::new(
                            "ig-icon-button-tooltip",
                            Button::new("ig-icon-button-copy")
                                .size(ButtonSize::IconXs)
                                .variant(ButtonVariant::Ghost)
                                .icon(IconName::Copy)
                                .accessibility_label("Copy")
                                .on_click(move |_, _, cx| {
                                    let text = copy_from.read(cx).value().to_string();
                                    cx.write_to_clipboard(
                                        coss_gpui::kit::ClipboardItem::new_string(text),
                                    );
                                }),
                        )
                        .content("Copy to clipboard"),
                    ),
                )
                .into_any_element()
        },
    }),
    Block::H3("With Button"),
    Block::Preview(Preview {
        id: "ig-button",
        width: Some(256.),
        code: r#"InputGroup::new("search")
    .input(Input::new(&query))
    .addon(InputGroupAddon::inline_end().button(
        Button::new("search-button")
            .size(ButtonSize::Xs)
            .variant(ButtonVariant::Secondary)
            .label("Search"),
    ))"#,
        render: |_, window, cx| {
            let state = input("ig-button-state", "Type to search…", window, cx);
            InputGroup::new("ig-button-group")
                .input(Input::new(&state))
                .addon(
                    InputGroupAddon::inline_end().button(
                        Button::new("ig-button-search")
                            .size(ButtonSize::Xs)
                            .variant(ButtonVariant::Secondary)
                            .label("Search"),
                    ),
                )
                .into_any_element()
        },
    }),
    Block::H3("With Badge"),
    Block::Preview(Preview {
        id: "ig-badge",
        width: Some(256.),
        code: r#"InputGroup::new("search")
    .input(Input::new(&query))
    .addon(InputGroupAddon::inline_end().badge(
        Badge::new("badge").variant(BadgeVariant::Info).label("Badge"),
    ))"#,
        render: |_, window, cx| {
            let state = input("ig-badge-state", "Type to search…", window, cx);
            InputGroup::new("ig-badge-group")
                .input(Input::new(&state))
                .addon(
                    InputGroupAddon::inline_end().badge(
                        Badge::new("ig-badge-badge")
                            .variant(BadgeVariant::Info)
                            .label("Badge"),
                    ),
                )
                .into_any_element()
        },
    }),
    Block::H3("With Keyboard Shortcut"),
    Block::Preview(Preview {
        id: "ig-kbd",
        width: Some(256.),
        code: r#"InputGroup::new("search")
    .input(Input::new(&query))
    .addon(InputGroupAddon::inline_end().kbd(Kbd::new("⌘K")))"#,
        render: |_, window, cx| {
            let state = input("ig-kbd-state", "Search…", window, cx);
            InputGroup::new("ig-kbd-group")
                .input(Input::new(&state))
                .addon(InputGroupAddon::inline_end().kbd(Kbd::new("⌘K")))
                .into_any_element()
        },
    }),
    Block::H3("With Inner Label"),
    Block::Preview(Preview {
        id: "ig-inner-label",
        width: Some(256.),
        code: r#"InputGroup::new("email")
    .input(Input::new(&email))
    .addon(
        InputGroupAddon::block_start()
            .child(Label::new("Email"))
            .push_end()
            .trigger(div().m(px(-4.)).child(info_popover))
    )"#,
        render: |_, window, cx| {
            let state = input("ig-inner-label-state", "team@coss.com", window, cx);
            let foreground = cx.theme().foreground;
            InputGroup::new("ig-inner-label-group")
                .input(Input::new(&state).accessibility_label("Email"))
                .addon(
                    InputGroupAddon::block_start()
                        .child(Label::new("Email").color(foreground))
                        .push_end()
                        .trigger(div().m(coss_gpui::kit::px(-4.)).child(info_popover(
                            "ig-inner-label-popover",
                            "We'll use this to send you notifications",
                        ))),
                )
                .into_any_element()
        },
    }),
    Block::H3("Small Size"),
    Block::Preview(Preview {
        id: "ig-sm",
        width: Some(256.),
        code: r#"InputGroup::new("search")
    .input(Input::new(&query).size(InputSize::Sm))
    .addon(InputGroupAddon::new().icon(IconName::Search))"#,
        render: |_, window, cx| {
            let state = input("ig-sm-state", "Search", window, cx);
            InputGroup::new("ig-sm-group")
                .input(Input::new(&state).size(InputSize::Sm))
                .addon(InputGroupAddon::new().icon(IconName::Search))
                .into_any_element()
        },
    }),
    Block::H3("Large Size"),
    Block::Preview(Preview {
        id: "ig-lg",
        width: Some(256.),
        code: r#"InputGroup::new("search")
    .input(Input::new(&query).size(InputSize::Lg))
    .addon(InputGroupAddon::new().icon(IconName::Search))"#,
        render: |_, window, cx| {
            let state = input("ig-lg-state", "Search", window, cx);
            InputGroup::new("ig-lg-group")
                .input(Input::new(&state).size(InputSize::Lg))
                .addon(InputGroupAddon::new().icon(IconName::Search))
                .into_any_element()
        },
    }),
    Block::H3("Disabled"),
    Block::Preview(Preview {
        id: "ig-disabled",
        width: Some(256.),
        code: r#"InputGroup::new("newsletter")
    .input(Input::new(&email).disabled(true))
    .addon(InputGroupAddon::inline_end().button(
        Button::new("subscribe")
            .size(ButtonSize::IconXs)
            .variant(ButtonVariant::Ghost)
            .icon(IconName::ArrowRight)
            .disabled(true),
    ))"#,
        render: |_, window, cx| {
            let state = input("ig-disabled-state", "Your best email", window, cx);
            InputGroup::new("ig-disabled-group")
                .input(
                    Input::new(&state)
                        .disabled(true)
                        .accessibility_label("Subscribe to our newsletter"),
                )
                .addon(
                    InputGroupAddon::inline_end().button(
                        Button::new("ig-disabled-subscribe")
                            .size(ButtonSize::IconXs)
                            .variant(ButtonVariant::Ghost)
                            .icon(IconName::ArrowRight)
                            .accessibility_label("Subscribe")
                            .disabled(true),
                    ),
                )
                .into_any_element()
        },
    }),
    Block::H3("Loading"),
    Block::Preview(Preview {
        id: "ig-loading",
        width: Some(256.),
        code: r#"InputGroup::new("search")
    .input(Input::new(&query).disabled(true))
    .addon(InputGroupAddon::inline_end().spinner())"#,
        render: |_, window, cx| {
            let state = input("ig-loading-state", "Searching…", window, cx);
            InputGroup::new("ig-loading-group")
                .input(Input::new(&state).disabled(true))
                .addon(InputGroupAddon::inline_end().spinner())
                .into_any_element()
        },
    }),
    Block::H3("With Number Field"),
    Block::Preview(Preview {
        id: "ig-number",
        width: Some(256.),
        code: r#"let amount = window.use_keyed_state("amount", cx, |window, cx| {
    InputState::new(window, cx)
        .default_value("10")
        .validate(|text, _| text.chars().all(|c| c.is_ascii_digit() || c == '.'))
});
InputGroup::new("amount")
    .input(Input::new(&amount))
    .addon(InputGroupAddon::new().text(InputGroupText::new("€")))
    .addon(InputGroupAddon::inline_end().text(InputGroupText::new("EUR")))"#,
        render: |_, window, cx| {
            let state = window.use_keyed_state("ig-number-state", cx, |window, cx| {
                InputState::new(window, cx)
                    .default_value("10")
                    .validate(|text, _| text.chars().all(|c| c.is_ascii_digit() || c == '.'))
            });
            InputGroup::new("ig-number-group")
                .input(Input::new(&state).accessibility_label("Enter the amount"))
                .addon(InputGroupAddon::new().text(InputGroupText::new("€")))
                .addon(InputGroupAddon::inline_end().text(InputGroupText::new("EUR")))
                .into_any_element()
        },
    }),
    Block::H3("With Textarea"),
    Block::Preview(Preview {
        id: "ig-textarea",
        width: Some(320.),
        code: r#"InputGroup::new("chat")
    .textarea(Textarea::new(&message))
    .addon(
        InputGroupAddon::block_end()
            .trigger(Tooltip::new("add", Menu::new("add-menu", Button::new("plus")
                    .size(ButtonSize::IconSm)
                    .variant(ButtonVariant::Ghost)
                    .radius(f32::INFINITY)
                    .icon(IconName::Plus))
                .align(Align::Start)
                .item(MenuItem::new("Add photos & files"))
                .item(MenuItem::new("Create image"))
                .item(MenuItem::new("Thinking"))
                .item(MenuItem::new("Deep research")))
                .content("Add files and more"))
            .push_end()
            .text(InputGroupText::new("78% used"))
            .trigger(Tooltip::new("send", Button::new("send")
                    .size(ButtonSize::IconSm)
                    .radius(f32::INFINITY)
                    .icon(IconName::ArrowUp))
                .content("Send")),
    )"#,
        render: |_, window, cx| {
            let state = textarea("ig-textarea-state", "Ask, Search or Chat…", window, cx);
            let menu = Menu::new(
                "ig-textarea-menu",
                Button::new("ig-textarea-plus")
                    .size(ButtonSize::IconSm)
                    .variant(ButtonVariant::Ghost)
                    .radius(f32::INFINITY)
                    .icon(IconName::Plus)
                    .accessibility_label("Add files"),
            )
            .align(coss_gpui::Align::Start)
            .item(MenuItem::new("Add photos & files"))
            .item(MenuItem::new("Create image"))
            .item(MenuItem::new("Thinking"))
            .item(MenuItem::new("Deep research"));
            InputGroup::new("ig-textarea-group")
                .textarea(Textarea::new(&state))
                .addon(
                    InputGroupAddon::block_end()
                        .trigger(
                            Tooltip::new("ig-textarea-add-tooltip", menu)
                                .content("Add files and more"),
                        )
                        .push_end()
                        .text(InputGroupText::new("78% used"))
                        .trigger(
                            Tooltip::new(
                                "ig-textarea-send-tooltip",
                                Button::new("ig-textarea-send")
                                    .size(ButtonSize::IconSm)
                                    .radius(f32::INFINITY)
                                    .icon(IconName::ArrowUp)
                                    .accessibility_label("Send"),
                            )
                            .content("Send"),
                        ),
                )
                .into_any_element()
        },
    }),
];
