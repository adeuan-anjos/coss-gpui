//! Página Menu — mesmo roteiro de coss.com/ui/docs/components/menu.

use coss_gpui::kit::IntoElement;
use coss_gpui::{
    Button, ButtonVariant, IconName, Menu, MenuCheckboxItem, MenuCheckboxVariant, MenuItem,
    MenuRadioGroup, MenuRadioItem, MenuSub,
};

use crate::page::{Block, Preview};
use crate::pages::util::opened;

fn trigger(id: &'static str) -> Button {
    Button::new(id)
        .variant(ButtonVariant::Outline)
        .label("Open menu")
}

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Menu",
        description: "A list of actions in a dropdown, enhanced with keyboard navigation.",
    },
    Block::Preview(Preview {
        id: "menu-hero",
        width: None,
        code: r#"Menu::new("menu", Button::new("open").variant(ButtonVariant::Outline).label("Open menu"))
    .label("Playback")
    .item(MenuItem::new("Play").icon(IconName::Play).shortcut("⌘P"))
    .item(MenuItem::new("Pause").icon(IconName::Pause).shortcut("⇧⌘P").disabled(true))
    .item(MenuItem::new("Previous").icon(IconName::SkipBack).shortcut("⌘["))
    .item(MenuItem::new("Next").icon(IconName::SkipForward).shortcut("⌘]"))
    .separator()
    .checkbox(MenuCheckboxItem::new("Shuffle"))
    .checkbox(MenuCheckboxItem::new("Repeat"))
    .checkbox(MenuCheckboxItem::new("Enhanced Audio").disabled(true))
    .separator()
    .label("Sort by")
    .radio_group(MenuRadioGroup::new()
        .item(MenuRadioItem::new("artist", "Artist"))
        .item(MenuRadioItem::new("album", "Album"))
        .item(MenuRadioItem::new("title", "Title")))
    .separator()
    .checkbox(MenuCheckboxItem::new("Auto save").variant(MenuCheckboxVariant::Switch))
    .separator()
    .submenu(MenuSub::new("Add to Playlist")
        .item(MenuItem::new("Jazz"))
        .submenu(MenuSub::new("Rock")
            .item(MenuItem::new("Hard Rock"))
            .item(MenuItem::new("Soft Rock"))
            .item(MenuItem::new("Classic Rock"))
            .separator()
            .item(MenuItem::new("Metal"))
            .item(MenuItem::new("Punk"))
            .item(MenuItem::new("Grunge"))
            .item(MenuItem::new("Alternative"))
            .item(MenuItem::new("Indie"))
            .item(MenuItem::new("Electronic")))
        .item(MenuItem::new("Pop")))
    .separator()
    .item(MenuItem::new("Delete").icon(IconName::Trash).shortcut("⌘⌫").destructive())"#,
        render: |_, _, _| {
            Menu::new("menu-hero-menu", trigger("menu-hero-trigger"))
                .default_open(opened("menu-hero-menu"))
                .label("Playback")
                .item(MenuItem::new("Play").icon(IconName::Play).shortcut("⌘P"))
                .item(
                    MenuItem::new("Pause")
                        .icon(IconName::Pause)
                        .shortcut("⇧⌘P")
                        .disabled(true),
                )
                .item(
                    MenuItem::new("Previous")
                        .icon(IconName::SkipBack)
                        .shortcut("⌘["),
                )
                .item(
                    MenuItem::new("Next")
                        .icon(IconName::SkipForward)
                        .shortcut("⌘]"),
                )
                .separator()
                .checkbox(MenuCheckboxItem::new("Shuffle"))
                .checkbox(MenuCheckboxItem::new("Repeat"))
                .checkbox(MenuCheckboxItem::new("Enhanced Audio").disabled(true))
                .separator()
                .label("Sort by")
                .radio_group(
                    MenuRadioGroup::new()
                        .item(MenuRadioItem::new("artist", "Artist"))
                        .item(MenuRadioItem::new("album", "Album"))
                        .item(MenuRadioItem::new("title", "Title")),
                )
                .separator()
                .checkbox(MenuCheckboxItem::new("Auto save").variant(MenuCheckboxVariant::Switch))
                .separator()
                .submenu(
                    MenuSub::new("Add to Playlist")
                        .item(MenuItem::new("Jazz"))
                        .submenu(
                            MenuSub::new("Rock")
                                .item(MenuItem::new("Hard Rock"))
                                .item(MenuItem::new("Soft Rock"))
                                .item(MenuItem::new("Classic Rock"))
                                .separator()
                                .item(MenuItem::new("Metal"))
                                .item(MenuItem::new("Punk"))
                                .item(MenuItem::new("Grunge"))
                                .item(MenuItem::new("Alternative"))
                                .item(MenuItem::new("Indie"))
                                .item(MenuItem::new("Electronic")),
                        )
                        .item(MenuItem::new("Pop")),
                )
                .separator()
                .item(
                    MenuItem::new("Delete")
                        .icon(IconName::Trash)
                        .shortcut("⌘⌫")
                        .destructive(),
                )
                .into_any_element()
        },
    }),
    Block::H2("Installation"),
    Block::Text("Part of `coss-gpui`; see the Button page for the dependency."),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::{Menu, MenuItem};"),
    Block::Code(
        r#"Menu::new("menu", trigger)
    .item(MenuItem::new("Profile").on_click(|window, cx| { ... }))
    .item(MenuItem::new("Log out"))"#,
    ),
    Block::Text(
        "Arrow keys, Home and End move through the enabled items, Enter and Space activate, the arrow to the right opens a submenu and Escape closes the deepest open submenu, or the menu when none is open. Focus follows the pointer between levels, as in Base UI, so after hovering a submenu the keys act on it. Opening, dismissal and focus return come from `Popover` in `gpui-base`.",
    ),
    Block::H2("API Reference"),
    Block::H3("Menu"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "new",
                "id, impl IntoElement",
                "-",
                "The trigger (MenuTrigger)",
            ],
            &[
                "side / align / side_offset",
                "Side / Align / f32",
                "Bottom / Center / 4.",
                "Placement of MenuPopup",
            ],
            &["width", "f32", "content (min 128)", "Fixed popup width"],
            &[
                "open_on_hover",
                "bool",
                "false",
                "Opens on hover after 100 ms",
            ],
            &[
                "item / checkbox / radio_group / submenu",
                "-",
                "-",
                "Adds entries in order",
            ],
            &[
                "radio_group: MenuRadioItem::swatch",
                "Hsla",
                "-",
                "Extension: a dot of this color before the text",
            ],
            &["label / inset_label", "SharedString", "-", "MenuGroupLabel"],
            &["separator", "-", "-", "MenuSeparator"],
        ],
    },
    Block::H3("MenuItem"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &["icon", "IconName", "-", "16 px icon before the text"],
            &["shortcut", "SharedString", "-", "MenuShortcut at the end"],
            &[
                "detail",
                "SharedString",
                "-",
                "A text at the end that is not a shortcut, read after the name (extension)",
            ],
            &["destructive", "-", "-", "variant=\"destructive\""],
            &["inset", "-", "-", "32 px start padding"],
            &[
                "disabled",
                "bool",
                "false",
                "Skipped by the keyboard, 64% opacity",
            ],
            &[
                "close_on_click",
                "bool",
                "true",
                "Close the menu when activated",
            ],
            &[
                "href",
                "SharedString",
                "-",
                "MenuLinkItem: opens the address",
            ],
            &[
                "on_click",
                "Fn(&mut Window, &mut App)",
                "-",
                "Activation handler",
            ],
        ],
    },
    Block::H3("MenuCheckboxItem"),
    Block::Text(
        "`MenuCheckboxItem::new(label)` keeps its own state (`default_checked`); `checked(bool)` with `on_change` makes it controlled. `variant(MenuCheckboxVariant::Switch)` shows a switch on the right.",
    ),
    Block::H3("MenuRadioGroup"),
    Block::Text(
        "`MenuRadioGroup::new()` with `MenuRadioItem::new(value, label)` items; `default_value` or controlled `value` + `on_change`.",
    ),
    Block::H3("MenuSub"),
    Block::Text(
        "A row that opens another menu to its side on hover or with the right arrow (`side=\"inline-end\" align=\"start\" alignOffset={-5}`).",
    ),
    Block::H2("Examples"),
    Block::H3("Open on Hover"),
    Block::Preview(Preview {
        id: "menu-hover",
        width: None,
        code: r#"Menu::new("menu", Button::new("hover").variant(ButtonVariant::Outline).label("Hover me"))
    .open_on_hover(true)
    .item(MenuItem::new("Item one"))
    .item(MenuItem::new("Item two"))"#,
        render: |_, _, _| {
            Menu::new(
                "menu-hover-menu",
                Button::new("menu-hover-trigger")
                    .variant(ButtonVariant::Outline)
                    .label("Hover me"),
            )
            .open_on_hover(true)
            .item(MenuItem::new("Item one"))
            .item(MenuItem::new("Item two"))
            .into_any_element()
        },
    }),
    Block::H3("With Checkbox"),
    Block::Preview(Preview {
        id: "menu-checkbox",
        width: None,
        code: r#"Menu::new("menu", trigger)
    .checkbox(MenuCheckboxItem::new("Auto save").default_checked(true))
    .checkbox(MenuCheckboxItem::new("Notifications"))"#,
        render: |_, _, _| {
            Menu::new("menu-checkbox-menu", trigger("menu-checkbox-trigger"))
                .checkbox(MenuCheckboxItem::new("Auto save").default_checked(true))
                .checkbox(MenuCheckboxItem::new("Notifications"))
                .into_any_element()
        },
    }),
    Block::H3("With Switch"),
    Block::Preview(Preview {
        id: "menu-switch",
        width: None,
        code: r#"Menu::new("menu", trigger)
    .checkbox(MenuCheckboxItem::new("Auto save").default_checked(true).variant(MenuCheckboxVariant::Switch))
    .checkbox(MenuCheckboxItem::new("Notifications").variant(MenuCheckboxVariant::Switch))
    .checkbox(MenuCheckboxItem::new("Dark mode").default_checked(true).variant(MenuCheckboxVariant::Switch))"#,
        render: |_, _, _| {
            let switch = |label: &'static str, on: bool| {
                MenuCheckboxItem::new(label)
                    .default_checked(on)
                    .variant(MenuCheckboxVariant::Switch)
            };
            Menu::new("menu-switch-menu", trigger("menu-switch-trigger"))
                .checkbox(switch("Auto save", true))
                .checkbox(switch("Notifications", false))
                .checkbox(switch("Dark mode", true))
                .into_any_element()
        },
    }),
    Block::H3("With Radio Group"),
    Block::Preview(Preview {
        id: "menu-radio",
        width: None,
        code: r#"Menu::new("menu", trigger)
    .radio_group(MenuRadioGroup::new()
        .default_value("system")
        .item(MenuRadioItem::new("light", "Light"))
        .item(MenuRadioItem::new("dark", "Dark"))
        .item(MenuRadioItem::new("system", "System")))"#,
        render: |_, _, _| {
            Menu::new("menu-radio-menu", trigger("menu-radio-trigger"))
                .radio_group(
                    MenuRadioGroup::new()
                        .default_value("system")
                        .item(MenuRadioItem::new("light", "Light"))
                        .item(MenuRadioItem::new("dark", "Dark"))
                        .item(MenuRadioItem::new("system", "System")),
                )
                .into_any_element()
        },
    }),
    Block::H3("With Icon and Description"),
    Block::Text(
        "Not part of coss ui. `MenuItem`, `MenuCheckboxItem` and `MenuRadioItem` take an `icon` and a `description` in a second line. A screen reader hears the name and the description.",
    ),
    Block::Preview(Preview {
        id: "menu-description",
        width: None,
        code: r#"Menu::new("menu", trigger)
    .radio_group(MenuRadioGroup::new()
        .default_value("ask")
        .item(MenuRadioItem::new("ask", "Supervised")
            .icon(IconName::Lock)
            .description("Asks before acting"))
        .item(MenuRadioItem::new("edit", "Edits allowed")
            .icon(IconName::Pencil)
            .description("Changes files, asks before running commands"))
        .item(MenuRadioItem::new("all", "Full access")
            .icon(IconName::ShieldAlert)
            .description("Never asks")))
    .separator()
    .checkbox(MenuCheckboxItem::new("Remember")
        .description("For every new conversation"))
    .item(MenuItem::new("Rules")
        .icon(IconName::Settings)
        .description("What the agent may never do"))"#,
        render: |_, _, _| {
            Menu::new("menu-description-menu", trigger("menu-description-trigger"))
                .default_open(crate::pages::util::opened("menu-description-menu"))
                .radio_group(
                    MenuRadioGroup::new()
                        .default_value("ask")
                        .item(
                            MenuRadioItem::new("ask", "Supervised")
                                .icon(IconName::Lock)
                                .description("Asks before acting"),
                        )
                        .item(
                            MenuRadioItem::new("edit", "Edits allowed")
                                .icon(IconName::Pencil)
                                .description("Changes files, asks before running commands"),
                        )
                        .item(
                            MenuRadioItem::new("all", "Full access")
                                .icon(IconName::ShieldAlert)
                                .description("Never asks"),
                        ),
                )
                .separator()
                .checkbox(
                    MenuCheckboxItem::new("Remember").description("For every new conversation"),
                )
                .item(
                    MenuItem::new("Rules")
                        .icon(IconName::Settings)
                        .description("What the agent may never do"),
                )
                .into_any_element()
        },
    }),
    Block::H3("With Link"),
    Block::Preview(Preview {
        id: "menu-link",
        width: None,
        code: r#"Menu::new("menu", trigger)
    .item(MenuItem::new("Docs").href("https://coss.com/ui/docs"))
    .item(MenuItem::new("Particles").href("https://coss.com/ui/particles"))"#,
        render: |_, _, _| {
            Menu::new("menu-link-menu", trigger("menu-link-trigger"))
                .item(MenuItem::new("Docs").href("https://coss.com/ui/docs"))
                .item(MenuItem::new("Particles").href("https://coss.com/ui/particles"))
                .into_any_element()
        },
    }),
    Block::H3("With Group Label"),
    Block::Preview(Preview {
        id: "menu-group-label",
        width: None,
        code: r#"Menu::new("menu", trigger)
    .label("Account")
    .item(MenuItem::new("Profile"))
    .item(MenuItem::new("Billing"))
    .separator()
    .label("Support")
    .item(MenuItem::new("Docs"))
    .item(MenuItem::new("Contact"))"#,
        render: |_, _, _| {
            Menu::new("menu-group-label-menu", trigger("menu-group-label-trigger"))
                .label("Account")
                .item(MenuItem::new("Profile"))
                .item(MenuItem::new("Billing"))
                .separator()
                .label("Support")
                .item(MenuItem::new("Docs"))
                .item(MenuItem::new("Contact"))
                .into_any_element()
        },
    }),
    Block::H3("Nested Menu"),
    Block::Preview(Preview {
        id: "menu-nested",
        width: None,
        code: r#"Menu::new("menu", trigger)
    .item(MenuItem::new("Item one"))
    .submenu(MenuSub::new("More")
        .item(MenuItem::new("Sub item A"))
        .item(MenuItem::new("Sub item B")))
    .item(MenuItem::new("Item two"))"#,
        render: |_, _, _| {
            Menu::new("menu-nested-menu", trigger("menu-nested-trigger"))
                .item(MenuItem::new("Item one"))
                .submenu(
                    MenuSub::new("More")
                        .item(MenuItem::new("Sub item A"))
                        .item(MenuItem::new("Sub item B")),
                )
                .item(MenuItem::new("Item two"))
                .into_any_element()
        },
    }),
    Block::H3("Close on Click"),
    Block::Preview(Preview {
        id: "menu-close",
        width: None,
        code: r#"Menu::new("menu", trigger)
    .item(MenuItem::new("Profile").close_on_click(true))
    .item(MenuItem::new("Settings").close_on_click(true))
    .item(MenuItem::new("Log out").close_on_click(true))"#,
        render: |_, _, _| {
            Menu::new("menu-close-menu", trigger("menu-close-trigger"))
                .item(MenuItem::new("Profile").close_on_click(true))
                .item(MenuItem::new("Settings").close_on_click(true))
                .item(MenuItem::new("Log out").close_on_click(true))
                .into_any_element()
        },
    }),
    Block::H2("Differences from coss ui"),
    Block::Text(
        "When the items do not fit, coss ui scrolls the popup with plain `overflow-y-auto`: the system scrollbar and no fade at the edges. Similar coss ui popups (Combobox, Autocomplete) use Scroll Area with `scrollFade`, so coss-gpui does the same here on purpose: thin Base UI scrollbars and a 24 px fade at the edge that still has content.",
    ),
    Block::H2("Not ported"),
    Block::Bullets(&[
        "Open a Dialog: the Dialog component is not ported yet.",
        "Type-ahead (jumping to an item by typing its first letter).",
        "More than nine nested submenus: GPUI limits nested floating layers to ten.",
        "Right-to-left layouts: submenus always open to the right (`inline-end` in the original), since the crate has no RTL support yet.",
        "MenuShortcut's `tracking-widest`: GPUI has no letter-spacing, so each character gets a 0.1em margin instead.",
        "The disabled state for assistive technology: disabled items, checkbox items, radio items and submenus are dimmed and ignore the pointer and keyboard, but are not announced as disabled (`aria-disabled` / `data-disabled` in Base UI).",
        "`MenuGroup` and `MenuGroupLabel` semantics: a label is plain text above its items, not associated with them as a labelled group (`role=\"group\"` with `aria-labelledby` in Base UI).",
    ]),
];
