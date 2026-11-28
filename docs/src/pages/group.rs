//! Página Group — mesmo roteiro de coss.com/ui/docs/components/group.

use coss_gpui::kit::{Focusable as _, IntoElement, ParentElement as _, Styled as _, div};
use coss_gpui::{
    Align, Badge, BadgeVariant, Button, ButtonSize, ButtonVariant, Group, GroupText, IconName,
    Input, InputGroup, InputGroupAddon, Label, Menu, MenuItem, Orientation, Popover,
    PopoverDescription, PopoverTitle, Tooltip, theme::ActiveTheme as _, theme::with_alpha,
};

use crate::page::{Block, Preview};
use crate::pages::util::{CopyToClipboard, input, input_with_value, opened};

/// Os três botões do exemplo principal, no tamanho pedido.
fn file_actions(
    id: &'static str,
    text: ButtonSize,
    icon: ButtonSize,
    media_disabled: bool,
) -> Group {
    Group::new(id)
        .accessibility_label("File actions")
        .button(
            Button::new((id, 0u32))
                .variant(ButtonVariant::Outline)
                .size(text)
                .icon(IconName::Files)
                .label("Files"),
        )
        .separator()
        .button(
            Button::new((id, 1u32))
                .variant(ButtonVariant::Outline)
                .size(text)
                .icon(IconName::Film)
                .label("Media")
                .disabled(media_disabled),
        )
        .separator()
        .custom(move |segment| {
            file_menu(
                (id, 2),
                Button::new((id, 3u32))
                    .variant(ButtonVariant::Outline)
                    .size(icon)
                    .icon(IconName::Ellipsis)
                    .accessibility_label("Menu")
                    .segment(segment),
            )
        })
}

fn file_menu(id: (&'static str, u32), trigger: Button) -> Menu {
    Menu::new(id, trigger)
        .default_open(opened(id.0))
        .align(Align::End)
        .item(MenuItem::new("Edit").icon(IconName::SquarePen))
        .item(MenuItem::new("Archive").icon(IconName::Archive))
        .item(MenuItem::new("Share").icon(IconName::Share))
        .item(MenuItem::new("Delete").icon(IconName::Trash).destructive())
}

const FILE_ACTIONS_CODE: &str = r#"Group::new("file-actions")
    .button(Button::new("files").variant(ButtonVariant::Outline).icon(IconName::Files).label("Files"))
    .separator()
    .button(Button::new("media").variant(ButtonVariant::Outline).icon(IconName::Film).label("Media"))
    .separator()
    .custom(|segment| {
        Menu::new("more", Button::new("more")
                .variant(ButtonVariant::Outline)
                .size(ButtonSize::Icon)
                .icon(IconName::Ellipsis)
                .segment(segment))
            .align(Align::End)
            .item(MenuItem::new("Edit").icon(IconName::SquarePen))
            .item(MenuItem::new("Archive").icon(IconName::Archive))
            .item(MenuItem::new("Share").icon(IconName::Share))
            .item(MenuItem::new("Delete").icon(IconName::Trash).destructive())
    })"#;

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Group",
        description: "A container that groups related buttons together with consistent styling.",
    },
    Block::Preview(Preview {
        id: "group-hero",
        width: None,
        code: FILE_ACTIONS_CODE,
        render: |_, _, _| {
            file_actions("group-hero", ButtonSize::Default, ButtonSize::Icon, false)
                .into_any_element()
        },
    }),
    Block::H2("Installation"),
    Block::Text("Part of `coss-gpui`; see the Button page for the dependency."),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::{Group, GroupText};"),
    Block::Code(
        r#"Group::new("group")
    .button(Button::new("one").variant(ButtonVariant::Outline).label("Button"))
    .separator()
    .button(Button::new("two").variant(ButtonVariant::Outline).label("Button"))"#,
    ),
    Block::H2("Accessibility"),
    Block::Text(
        "The group is announced with `role=\"group\"`; give it a name with `accessibility_label`, and give icon-only buttons their own label.",
    ),
    Block::H3("Group vs ToggleGroup"),
    Block::Text(
        "Use Group for buttons that run actions. Use toggles when each button keeps an on/off state.",
    ),
    Block::H2("API Reference"),
    Block::H3("Group"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "orientation / vertical",
                "Orientation",
                "Horizontal",
                "Direction of the items",
            ],
            &[
                "button / text / input / input_group",
                "-",
                "-",
                "Adds an item; neighbours lose the shared corner and border",
            ],
            &[
                "custom",
                "FnOnce(Segment) -> impl IntoElement",
                "-",
                "Item built from its position, such as a Menu whose trigger is a group button",
            ],
            &["group", "Group", "-", "Nested group (8 px apart)"],
            &[
                "separator / separator_with",
                "- / Hsla",
                "--input",
                "GroupSeparator",
            ],
            &[
                "accessibility_label",
                "SharedString",
                "-",
                "Name of the group",
            ],
        ],
    },
    Block::H3("GroupSeparator"),
    Block::Text(
        "A 1 px line between items (`bg-input`, darkened by `before:bg-input/32` in the dark theme).",
    ),
    Block::H3("GroupText"),
    Block::Text(
        "A fixed label inside the group: `rounded-lg border-input bg-muted text-muted-foreground`, with a 16 px icon.",
    ),
    Block::H2("Examples"),
    Block::H3("With Input"),
    Block::Preview(Preview {
        id: "group-input",
        width: None,
        code: r#"Group::new("url")
    .input(Input::new(&url))
    .separator()
    .custom(|segment| Tooltip::new("copy", Button::new("copy")
            .size(ButtonSize::Icon)
            .variant(ButtonVariant::Outline)
            .icon(IconName::Copy)
            .segment(segment))
        .content("Copy to clipboard"))"#,
        render: |_, window, cx| {
            let state = input_with_value("group-input-state", "https://coss.com", window, cx);
            let copy = CopyToClipboard::new("group-input-copy", window, cx);
            let icon = if copy.is_copied() {
                IconName::Check
            } else {
                IconName::Copy
            };
            let on_copy = copy.handler(state.clone());
            Group::new("group-input-group")
                .accessibility_label("Url input")
                .input(Input::new(&state).accessibility_label("Url"))
                .separator()
                .custom(move |segment| {
                    Tooltip::new(
                        "group-input-tooltip",
                        Button::new("group-input-copy")
                            .size(ButtonSize::Icon)
                            .variant(ButtonVariant::Outline)
                            .icon(icon)
                            .accessibility_label("Copy")
                            .on_click(on_copy)
                            .segment(segment),
                    )
                    .content("Copy to clipboard")
                })
                .into_any_element()
        },
    }),
    Block::H3("Small Size"),
    Block::Preview(Preview {
        id: "group-sm",
        width: None,
        code: "// The same group with ButtonSize::Sm and ButtonSize::IconSm.",
        render: |_, _, _| {
            file_actions("group-sm", ButtonSize::Sm, ButtonSize::IconSm, false).into_any_element()
        },
    }),
    Block::H3("Large Size"),
    Block::Preview(Preview {
        id: "group-lg",
        width: None,
        code: "// The same group with ButtonSize::Lg and ButtonSize::IconLg.",
        render: |_, _, _| {
            file_actions("group-lg", ButtonSize::Lg, ButtonSize::IconLg, false).into_any_element()
        },
    }),
    Block::H3("With Disabled Button"),
    Block::Preview(Preview {
        id: "group-disabled",
        width: None,
        code: r#"// The "Media" button with .disabled(true)."#,
        render: |_, _, _| {
            file_actions(
                "group-disabled",
                ButtonSize::Default,
                ButtonSize::Icon,
                true,
            )
            .into_any_element()
        },
    }),
    Block::H3("With Default Buttons"),
    Block::Preview(Preview {
        id: "group-default",
        width: None,
        code: r#"let line = with_alpha(cx.theme().primary, 0.72);
Group::new("file-actions")
    .button(Button::new("files").icon(IconName::Files).label("Files"))
    .separator_with(line)
    .button(Button::new("media").icon(IconName::Film).label("Media"))
    .separator_with(line)
    .custom(|segment| Menu::new("more", Button::new("more")
        .size(ButtonSize::Icon).icon(IconName::Ellipsis).segment(segment)) /* … */)"#,
        render: |_, _, cx| {
            let line = with_alpha(cx.theme().primary, 0.72);
            Group::new("group-default-group")
                .accessibility_label("File actions")
                .button(
                    Button::new("group-default-files")
                        .icon(IconName::Files)
                        .label("Files"),
                )
                .separator_with(line)
                .button(
                    Button::new("group-default-media")
                        .icon(IconName::Film)
                        .label("Media"),
                )
                .separator_with(line)
                .custom(|segment| {
                    file_menu(
                        ("group-default-menu", 0),
                        Button::new("group-default-more")
                            .size(ButtonSize::Icon)
                            .icon(IconName::Ellipsis)
                            .accessibility_label("Menu")
                            .segment(segment),
                    )
                })
                .into_any_element()
        },
    }),
    Block::H3("With Start Labeled Text"),
    Block::Preview(Preview {
        id: "group-start-text",
        width: None,
        code: r#"Group::new("domain")
    .text(GroupText::empty().child(Label::new("https://").id("label").html_for(domain.read(cx).focus_handle(cx))))
    .separator()
    .input(Input::new(&domain))"#,
        render: |_, window, cx| {
            let state = input_with_value("group-start-text-state", "coss.com", window, cx);
            Group::new("group-start-text-group")
                .accessibility_label("Domain input")
                .text(
                    GroupText::empty().child(
                        Label::new("https://")
                            .id("group-start-text-label")
                            .html_for(state.read(cx).focus_handle(cx)),
                    ),
                )
                .separator()
                .input(Input::new(&state).accessibility_label("Domain"))
                .into_any_element()
        },
    }),
    Block::H3("With End Text"),
    Block::Preview(Preview {
        id: "group-end-text",
        width: None,
        code: r#"Group::new("domain")
    .input(Input::new(&domain))
    .separator()
    .text(GroupText::empty().child(Label::new(".com").id("label").html_for(domain.read(cx).focus_handle(cx))))"#,
        render: |_, window, cx| {
            let state = input_with_value("group-end-text-state", "coss", window, cx);
            Group::new("group-end-text-group")
                .accessibility_label("Domain input")
                .input(Input::new(&state).accessibility_label("Domain"))
                .separator()
                .text(
                    GroupText::empty().child(
                        Label::new(".com")
                            .id("group-end-text-label")
                            .html_for(state.read(cx).focus_handle(cx)),
                    ),
                )
                .into_any_element()
        },
    }),
    Block::H3("Vertical"),
    Block::Preview(Preview {
        id: "group-vertical",
        width: None,
        code: r#"Group::new("zoom")
    .vertical()
    .button(Button::new("in").size(ButtonSize::Icon).variant(ButtonVariant::Outline).icon(IconName::ZoomIn))
    .separator()
    .button(Button::new("out").size(ButtonSize::Icon).variant(ButtonVariant::Outline).icon(IconName::ZoomOut))"#,
        render: |_, _, _| {
            Group::new("group-vertical-group")
                .accessibility_label("Zoom controls")
                .orientation(Orientation::Vertical)
                .button(
                    Button::new("group-vertical-in")
                        .size(ButtonSize::Icon)
                        .variant(ButtonVariant::Outline)
                        .icon(IconName::ZoomIn)
                        .accessibility_label("Zoom in"),
                )
                .separator()
                .button(
                    Button::new("group-vertical-out")
                        .size(ButtonSize::Icon)
                        .variant(ButtonVariant::Outline)
                        .icon(IconName::ZoomOut)
                        .accessibility_label("Zoom out"),
                )
                .into_any_element()
        },
    }),
    Block::H3("Nested Groups"),
    Block::Preview(Preview {
        id: "group-nested",
        width: None,
        code: r#"Group::new("pagination")
    .group(Group::new("pages")
        .button(Button::new("p1").variant(ButtonVariant::Outline).label("1"))
        .separator()
        .button(Button::new("p2").variant(ButtonVariant::Outline).label("2")) /* … */)
    .group(Group::new("navigation")
        .button(Button::new("prev").size(ButtonSize::Icon).variant(ButtonVariant::Outline).icon(IconName::ArrowLeft))
        .separator()
        .button(Button::new("next").size(ButtonSize::Icon).variant(ButtonVariant::Outline).icon(IconName::ArrowRight)))"#,
        render: |_, _, _| {
            let mut pages = Group::new("group-nested-pages").accessibility_label("Page numbers");
            for (ix, label) in ["1", "2", "3", "4", "5"].into_iter().enumerate() {
                if ix > 0 {
                    pages = pages.separator();
                }
                pages = pages.button(
                    Button::new(("group-nested-page", ix as u32))
                        .variant(ButtonVariant::Outline)
                        .label(label),
                );
            }
            Group::new("group-nested-group")
                .accessibility_label("Pagination")
                .group(pages)
                .group(
                    Group::new("group-nested-nav")
                        .accessibility_label("Navigation")
                        .button(
                            Button::new("group-nested-prev")
                                .size(ButtonSize::Icon)
                                .variant(ButtonVariant::Outline)
                                .icon(IconName::ArrowLeft)
                                .accessibility_label("Previous"),
                        )
                        .separator()
                        .button(
                            Button::new("group-nested-next")
                                .size(ButtonSize::Icon)
                                .variant(ButtonVariant::Outline)
                                .icon(IconName::ArrowRight)
                                .accessibility_label("Next"),
                        ),
                )
                .into_any_element()
        },
    }),
    Block::H3("With Popup"),
    Block::Preview(Preview {
        id: "group-popup",
        width: None,
        code: r#"Group::new("repository")
    .custom(|segment| Button::new("fork")
        .variant(ButtonVariant::Outline)
        .icon(IconName::GitFork)
        .label("Fork")
        .child(Badge::new("forks").variant(BadgeVariant::Secondary).label("48"))
        .segment(segment))
    .separator()
    .custom(|segment| Popover::new("forks", Button::new("options")
            .size(ButtonSize::Icon)
            .variant(ButtonVariant::Outline)
            .icon(IconName::ChevronDown)
            .segment(segment))
        .align(Align::End)
        .width(256.)
        .content(|_, _, _| div()
            .child(PopoverTitle::new("Existing forks").size(16.))
            .child(PopoverDescription::new("You don't have any forks of this repository."))))"#,
        render: |_, _, _| {
            Group::new("group-popup-group")
                .accessibility_label("Repository actions")
                .custom(|segment| {
                    div().flex().child(
                        Button::new("group-popup-fork")
                            .variant(ButtonVariant::Outline)
                            .icon(IconName::GitFork)
                            .label("Fork")
                            .child(
                                Badge::new("group-popup-forks")
                                    .variant(BadgeVariant::Secondary)
                                    .label("48"),
                            )
                            .segment(segment),
                    )
                })
                .separator()
                .custom(|segment| {
                    Popover::new(
                        "group-popup-popover",
                        Button::new("group-popup-options")
                            .size(ButtonSize::Icon)
                            .variant(ButtonVariant::Outline)
                            .icon(IconName::ChevronDown)
                            .accessibility_label("Send options")
                            .segment(segment),
                    )
                    .align(Align::End)
                    .width(256.)
                    .content(|_, _, _| {
                        div()
                            .child(PopoverTitle::new("Existing forks").size(16.))
                            .child(PopoverDescription::new(
                                "You don't have any forks of this repository.",
                            ))
                    })
                })
                .into_any_element()
        },
    }),
    Block::H3("With Input Group"),
    Block::Preview(Preview {
        id: "group-input-group",
        width: None,
        code: r#"Group::new("composer")
    .group(Group::new("attachments")
        .button(Button::new("attach")
            .size(ButtonSize::Icon)
            .variant(ButtonVariant::Outline)
            .radius(f32::INFINITY)
            .icon(IconName::Paperclip)))
    .group(Group::new("message")
        .input_group(InputGroup::new("message-input")
            .radius(f32::INFINITY)
            .input(Input::new(&message))
            .addon(InputGroupAddon::inline_end().trigger(
                Tooltip::new("voice", Button::new("mic")
                        .size(ButtonSize::IconXs)
                        .in_input_group()
                        .variant(ButtonVariant::Ghost)
                        .radius(f32::INFINITY)
                        .icon(IconName::Mic))
                    .content("Voice Mode")))))"#,
        render: |_, window, cx| {
            let state = input("group-input-group-state", "Send a message", window, cx);
            Group::new("group-input-group-group")
                .accessibility_label("Message composer")
                .group(
                    Group::new("group-input-group-attachments")
                        .accessibility_label("Attachments")
                        .button(
                            Button::new("group-input-group-attach")
                                .size(ButtonSize::Icon)
                                .variant(ButtonVariant::Outline)
                                .radius(f32::INFINITY)
                                .icon(IconName::Paperclip)
                                .accessibility_label("Attach file"),
                        ),
                )
                .group(
                    Group::new("group-input-group-message")
                        .accessibility_label("Message input")
                        .input_group(
                            InputGroup::new("group-input-group-input")
                                .radius(f32::INFINITY)
                                .input(Input::new(&state))
                                .addon(
                                    InputGroupAddon::inline_end().trigger(
                                        Tooltip::new(
                                            "group-input-group-voice",
                                            Button::new("group-input-group-mic")
                                                .size(ButtonSize::IconXs)
                                                .in_input_group()
                                                .variant(ButtonVariant::Ghost)
                                                .radius(f32::INFINITY)
                                                .icon(IconName::Mic)
                                                .accessibility_label("Voice Mode"),
                                        )
                                        .content("Voice Mode"),
                                    ),
                                ),
                        ),
                )
                .into_any_element()
        },
    }),
    Block::H3("With Menu"),
    Block::Preview(Preview {
        id: "group-menu",
        width: None,
        code: r#"let line = with_alpha(cx.theme().primary, 0.72);
Group::new("subscription")
    .button(Button::new("subscribe").label("Subscribe"))
    .separator_with(line)
    .custom(|segment| Menu::new("options", Button::new("options")
            .size(ButtonSize::Icon)
            .icon(IconName::ChevronDown)
            .segment(segment))
        .align(Align::End)
        .item(MenuItem::new("Share link").icon(IconName::Share))
        .item(MenuItem::new("Download").icon(IconName::Download))
        .item(MenuItem::new("Duplicate").icon(IconName::SquarePen)))"#,
        render: |_, _, cx| {
            let line = with_alpha(cx.theme().primary, 0.72);
            Group::new("group-menu-group")
                .accessibility_label("Subscription actions")
                .button(Button::new("group-menu-subscribe").label("Subscribe"))
                .separator_with(line)
                .custom(|segment| {
                    Menu::new(
                        "group-menu-menu",
                        Button::new("group-menu-options")
                            .size(ButtonSize::Icon)
                            .icon(IconName::ChevronDown)
                            .accessibility_label("Copy options")
                            .segment(segment),
                    )
                    .align(Align::End)
                    .item(MenuItem::new("Share link").icon(IconName::Share))
                    .item(MenuItem::new("Download").icon(IconName::Download))
                    .item(MenuItem::new("Duplicate").icon(IconName::SquarePen))
                })
                .into_any_element()
        },
    }),
    Block::H2("Not ported"),
    Block::Bullets(&[
        "With Select: the Select component is not ported yet.",
        "In dark mode, the separator next to a hovered or pressed button (or a trigger whose menu is open) does not strengthen its overlay from `input/32` to `input/64`.",
    ]),
];
