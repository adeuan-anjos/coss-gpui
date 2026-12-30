//! Página Context Menu — mesmo roteiro de coss.com/ui/docs/components/context-menu.

use coss_gpui::kit::{AnyElement, App, IntoElement, ParentElement as _, Styled as _, div, px};
use coss_gpui::theme::radius;
use coss_gpui::{
    ActiveTheme as _, ContextMenu, IconName, MenuCheckboxItem, MenuCheckboxVariant, MenuItem,
    MenuRadioGroup, MenuRadioItem, MenuSub,
};

use crate::page::{Block, Preview};
use crate::pages::util::opened;

/// O gatilho dos particles: `flex h-32 w-full max-w-sm items-center
/// justify-center rounded-lg border border-dashed text-muted-foreground
/// text-sm` com "Right click here".
fn area(cx: &App) -> AnyElement {
    let theme = cx.theme();
    div()
        .flex()
        .h(px(128.))
        .w_full()
        .max_w(px(384.))
        .items_center()
        .justify_center()
        .rounded(px(radius::LG))
        .border_1()
        .border_dashed() // border-dashed
        .border_color(theme.border)
        .text_color(theme.muted_foreground)
        .text_size(px(14.))
        .line_height(px(20.))
        .child("Right click here")
        .into_any_element()
}

fn menu(id: &'static str, cx: &App) -> ContextMenu {
    ContextMenu::new(id, area(cx)).default_open(opened(id))
}

const TRIGGER: &str = "let area = div()\n    .flex().h(px(128.)).w_full().max_w(px(384.)).items_center().justify_center()\n    .rounded(px(radius::LG)).border_1().border_dashed().border_color(theme.border)\n    .text_color(theme.muted_foreground).text_size(px(14.)).line_height(px(20.))\n    .child(\"Right click here\");";

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Context Menu",
        description: "A menu that appears at the pointer on right click or long press.",
    },
    // p-context-menu-1
    Block::Preview(Preview {
        id: "context-menu-hero",
        width: Some(384.),
        code: "ContextMenu::new(\"menu\", area)\n    .item(MenuItem::new(\"Back\"))\n    .item(MenuItem::new(\"Forward\"))\n    .separator()\n    .item(MenuItem::new(\"Reload\"))",
        render: |_, _, cx| {
            menu("context-menu-hero-menu", cx)
                .item(MenuItem::new("Back"))
                .item(MenuItem::new("Forward"))
                .separator()
                .item(MenuItem::new("Reload"))
                .into_any_element()
        },
    }),
    Block::H2("Installation"),
    Block::Text("Part of `coss-gpui`; see the Button page for the dependency."),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::{ContextMenu, MenuItem};"),
    Block::Code(TRIGGER),
    Block::Text(
        "The popup, items, checkboxes, radios, labels, separators, shortcuts and submenus are the Menu's (the classes of `context-menu.tsx` are the same as `menu.tsx`): build them with `MenuItem`, `MenuCheckboxItem`, `MenuRadioGroup` and `MenuSub`. The trigger is a block around its content; a right click opens the menu at the pointer, centered on it and 4 px below.",
    ),
    Block::Text(
        "The Menu key and Shift+F10 open it too, with the first item highlighted, when the focus is on something inside the trigger. The menu then opens at the center of the visible part of the trigger: the browser uses the focused element, whose box GPUI does not tell. In a list, one ContextMenu per row puts the menu on the row.",
    ),
    Block::H2("API Reference"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "new",
                "impl Into<ElementId>, impl IntoElement",
                "-",
                "The id and the content that opens the menu on right click",
            ],
            &[
                "item / checkbox / radio_group / submenu",
                "MenuItem / MenuCheckboxItem / MenuRadioGroup / MenuSub",
                "-",
                "ContextMenuItem, ContextMenuCheckboxItem, ContextMenuRadioGroup, ContextMenuSub",
            ],
            &[
                "label / inset_label / separator",
                "-",
                "-",
                "ContextMenuGroupLabel and ContextMenuSeparator",
            ],
            &[
                "on_open_change",
                "Fn(bool, &mut Window, &mut App)",
                "-",
                "onOpenChange of ContextMenu.Root",
            ],
            &[
                "default_open",
                "bool",
                "false",
                "Starts open, at the center of the content",
            ],
            &[
                "width",
                "f32",
                "content",
                "Fixed popup width (at least 128 px)",
            ],
        ],
    },
    Block::H2("Examples"),
    Block::H3("With Link"),
    // p-context-menu-2
    Block::Preview(Preview {
        id: "context-menu-with-link",
        width: Some(384.),
        code: "ContextMenu::new(\"menu\", area)\n    .item(MenuItem::new(\"Docs\").href(\"https://coss.com/ui/docs\"))\n    .item(MenuItem::new(\"Particles\").href(\"https://coss.com/ui/particles\"))",
        render: |_, _, cx| {
            menu("context-menu-with-link-menu", cx)
                .item(MenuItem::new("Docs").href("https://coss.com/ui/docs"))
                .item(MenuItem::new("Particles").href("https://coss.com/ui/particles"))
                .into_any_element()
        },
    }),
    Block::H3("Nested Menu"),
    // p-context-menu-3
    Block::Preview(Preview {
        id: "context-menu-nested-menu",
        width: Some(384.),
        code: "ContextMenu::new(\"menu\", area)\n    .item(MenuItem::new(\"Cut\"))\n    .item(MenuItem::new(\"Copy\"))\n    .item(MenuItem::new(\"Paste\"))\n    .submenu(MenuSub::new(\"Share\")\n        .item(MenuItem::new(\"Email link\"))\n        .item(MenuItem::new(\"Messages\"))\n        .item(MenuItem::new(\"Notes\")))",
        render: |_, _, cx| {
            menu("context-menu-nested-menu-menu", cx)
                .item(MenuItem::new("Cut"))
                .item(MenuItem::new("Copy"))
                .item(MenuItem::new("Paste"))
                .submenu(
                    MenuSub::new("Share")
                        .item(MenuItem::new("Email link"))
                        .item(MenuItem::new("Messages"))
                        .item(MenuItem::new("Notes")),
                )
                .into_any_element()
        },
    }),
    Block::H3("With Checkbox"),
    // p-context-menu-4
    Block::Preview(Preview {
        id: "context-menu-with-checkbox",
        width: Some(384.),
        code: "ContextMenu::new(\"menu\", area)\n    .checkbox(MenuCheckboxItem::new(\"Show hidden files\").default_checked(true))\n    .checkbox(MenuCheckboxItem::new(\"Compact view\"))",
        render: |_, _, cx| {
            menu("context-menu-with-checkbox-menu", cx)
                .checkbox(MenuCheckboxItem::new("Show hidden files").default_checked(true))
                .checkbox(MenuCheckboxItem::new("Compact view"))
                .into_any_element()
        },
    }),
    Block::H3("With Group Label"),
    // p-context-menu-5
    Block::Preview(Preview {
        id: "context-menu-with-group-label",
        width: Some(384.),
        code: "ContextMenu::new(\"menu\", area)\n    .label(\"File\")\n    .item(MenuItem::new(\"Rename\"))\n    .item(MenuItem::new(\"Duplicate\"))\n    .separator()\n    .label(\"Share\")\n    .item(MenuItem::new(\"Send copy\"))\n    .item(MenuItem::new(\"Export\"))",
        render: |_, _, cx| {
            menu("context-menu-with-group-label-menu", cx)
                .label("File")
                .item(MenuItem::new("Rename"))
                .item(MenuItem::new("Duplicate"))
                .separator()
                .label("Share")
                .item(MenuItem::new("Send copy"))
                .item(MenuItem::new("Export"))
                .into_any_element()
        },
    }),
    Block::H3("With Icons"),
    // p-context-menu-6
    Block::Preview(Preview {
        id: "context-menu-with-icons",
        width: Some(384.),
        code: "ContextMenu::new(\"menu\", area)\n    .item(MenuItem::new(\"Edit\").icon(IconName::Pencil).shortcut(\"⌘E\"))\n    .item(MenuItem::new(\"Copy\").icon(IconName::Copy).shortcut(\"⌘C\"))\n    .item(MenuItem::new(\"Share\").icon(IconName::Share))\n    .separator()\n    .item(MenuItem::new(\"Delete\").icon(IconName::Trash).shortcut(\"⌘⌫\").destructive())",
        render: |_, _, cx| {
            menu("context-menu-with-icons-menu", cx)
                .item(MenuItem::new("Edit").icon(IconName::Pencil).shortcut("⌘E"))
                .item(MenuItem::new("Copy").icon(IconName::Copy).shortcut("⌘C"))
                .item(MenuItem::new("Share").icon(IconName::Share))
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
    Block::H3("With Radio Group"),
    // p-context-menu-7
    Block::Preview(Preview {
        id: "context-menu-with-radio-group",
        width: Some(384.),
        code: "ContextMenu::new(\"menu\", area)\n    .radio_group(MenuRadioGroup::new()\n        .default_value(\"system\")\n        .item(MenuRadioItem::new(\"light\", \"Light\"))\n        .item(MenuRadioItem::new(\"dark\", \"Dark\"))\n        .item(MenuRadioItem::new(\"system\", \"System\")))",
        render: |_, _, cx| {
            menu("context-menu-with-radio-group-menu", cx)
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
    Block::H3("With Switch"),
    // p-context-menu-8
    Block::Preview(Preview {
        id: "context-menu-with-switch",
        width: Some(384.),
        code: "ContextMenu::new(\"menu\", area)\n    .checkbox(MenuCheckboxItem::new(\"Auto save\").default_checked(true).variant(MenuCheckboxVariant::Switch))\n    .checkbox(MenuCheckboxItem::new(\"Show preview\").variant(MenuCheckboxVariant::Switch))",
        render: |_, _, cx| {
            menu("context-menu-with-switch-menu", cx)
                .checkbox(
                    MenuCheckboxItem::new("Auto save")
                        .default_checked(true)
                        .variant(MenuCheckboxVariant::Switch),
                )
                .checkbox(
                    MenuCheckboxItem::new("Show preview").variant(MenuCheckboxVariant::Switch),
                )
                .into_any_element()
        },
    }),
    Block::H2("Not ported"),
    Block::Bullets(&[
        "Long press (`LONG_PRESS_DELAY` of 500 ms in Base UI's ContextMenuTrigger) and releasing over an item after it: GPUI on Windows has no touch input.",
        "Everything listed under \"Not ported\" on the Menu page (type-ahead, right-to-left, `tracking-widest`, disabled and group semantics for assistive technology), since the popup and the items are the Menu's.",
    ]),
];
