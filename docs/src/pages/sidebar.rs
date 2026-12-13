//! Página Sidebar — por enquanto só o `SidebarMenuAction` de
//! `registry/default/ui/sidebar.tsx` (o coss ui não tem página do Sidebar).

use coss_gpui::kit::{
    AnyElement, App, Entity, IntoElement, ParentElement as _, SharedString, Styled as _, Window,
    div, px,
};
use coss_gpui::{
    Align, Button, ButtonVariant, Dialog, DialogClose, DialogFooter, DialogHandle, DialogHeader,
    DialogPanel, DialogPopup, DialogTitle, DialogTrigger, IconName, Item, ItemContent, Menu,
    MenuItem, SidebarGroup, SidebarGroupLabel, SidebarMenu, SidebarMenuAction, SidebarMenuButton,
    Switch,
};

use crate::page::{Block, Preview};

/// Uma linha com um menu de ações no fim do título.
fn row(id: &'static str, title: &'static str, slide: bool) -> Item {
    Item::new(id)
        .on_click(|_, _, _| {})
        .content(
            ItemContent::new()
                .title(title)
                .description("Last edited today"),
        )
        .title_action(move |group| {
            let action = SidebarMenuAction::new(SharedString::from(format!("{id}-action")))
                .icon(IconName::Ellipsis)
                .accessibility_label(format!("Options for {title}"))
                .show_on_hover(group);
            let action = if slide {
                action.slide_in().ml(px(4.))
            } else {
                action
            };
            Menu::new(SharedString::from(format!("{id}-menu")), action)
                .align(Align::End)
                .item(MenuItem::new("Rename").icon(IconName::SquarePen))
                .item(MenuItem::new("Delete").icon(IconName::Trash).destructive())
                .on_open_change(group.on_open_change())
        })
}

const SECTIONS: [(&str, IconName); 3] = [
    ("General", IconName::Settings),
    ("Appearance", IconName::Sun),
    ("Notifications", IconName::Bell),
];

/// O menu de seções; `active` é a seção escolhida.
fn menu(id: &'static str, active: &Entity<usize>, cx: &App) -> SidebarGroup {
    let current = *active.read(cx);
    SidebarGroup::new().child(SidebarMenu::new().children(SECTIONS.iter().enumerate().map(
        |(ix, (label, icon))| {
            let active = active.clone();
            SidebarMenuButton::new(SharedString::from(format!("{id}-{ix}")), *label)
                .icon(*icon)
                .active(ix == current)
                .on_click(move |_, _, cx| {
                    coss_gpui::probe::note(&format!("{id}-section-{ix}"));
                    active.update(cx, |active, cx| {
                        *active = ix;
                        cx.notify();
                    })
                })
        },
    )))
}

fn menu_demo(window: &mut Window, cx: &mut App) -> AnyElement {
    let active = window.use_keyed_state("sidebar-menu-active", cx, |_, _| 0usize);
    div()
        .w(px(256.))
        .child(menu("sidebar-menu", &active, cx))
        .into_any_element()
}

fn settings_demo(window: &mut Window, cx: &mut App) -> AnyElement {
    let dialog = DialogHandle::new("sidebar-dialog", window, cx);
    let active = window.use_keyed_state("sidebar-dialog-active", cx, |_, _| 1usize);
    Dialog::new(&dialog)
        .child(coss_gpui::probe::wrap(
            DialogTrigger::new(
                &dialog,
                Button::new("sidebar-dialog-open")
                    .variant(ButtonVariant::Outline)
                    .label("Open settings"),
            ),
            || "sidebar-dialog-open".into(),
            "dialog-trigger",
            None,
            true,
        ))
        .popup(move |dialog, _, cx| {
            let current = *active.read(cx);
            DialogPopup::new()
                .max_w(px(768.))
                .h(px(480.))
                .sidebar(menu("sidebar-dialog-section", &active, cx))
                .header(DialogHeader::new().child(DialogTitle::new(SECTIONS[current].0)))
                .panel(
                    DialogPanel::new("sidebar-dialog-panel")
                        .flex()
                        .flex_col()
                        .gap(px(16.))
                        .child(Switch::new(("sidebar-dialog-a", current)).label("Show previews"))
                        .child(Switch::new(("sidebar-dialog-b", current)).label("Play sounds")),
                )
                .footer(DialogFooter::new().child(DialogClose::new(
                    dialog,
                    Button::new("sidebar-dialog-done").label("Done"),
                )))
        })
        .into_any_element()
}

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Sidebar",
        description: "Ported so far: SidebarGroup, SidebarGroupLabel, SidebarMenu, SidebarMenuButton and SidebarMenuAction.",
    },
    Block::Preview(Preview {
        id: "sidebar-action",
        width: None,
        code: r#"Menu::new("project-menu", SidebarMenuAction::new("project-action")
    .icon(IconName::Ellipsis)
    .accessibility_label("Project options"))
    .item(MenuItem::new("Rename").icon(IconName::SquarePen))"#,
        render: |_, _, _| {
            Menu::new(
                "sidebar-action-menu",
                SidebarMenuAction::new("sidebar-action-button")
                    .icon(IconName::Ellipsis)
                    .accessibility_label("Project options"),
            )
            .item(MenuItem::new("Rename").icon(IconName::SquarePen))
            .item(MenuItem::new("Delete").icon(IconName::Trash).destructive())
            .into_any_element()
        },
    }),
    Block::H2("Installation"),
    Block::Text("Part of `coss-gpui`; see the Button page for the dependency."),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::{HoverGroup, SidebarMenuAction};"),
    Block::Code(
        r#"// Inside a row that owns a HoverGroup (Item::title_action hands it over):
SidebarMenuAction::new("action")
    .icon(IconName::Ellipsis)
    .accessibility_label("Options")
    .show_on_hover(group)"#,
    ),
    Block::H2("Examples"),
    Block::H3("Show on hover"),
    Block::Text(
        "`show_on_hover(group)` is coss's `showOnHover`: the button shows while its row is hovered, while the row has keyboard focus, or while its menu is open (`group.on_open_change()`), with no transition, like the original.",
    ),
    Block::Preview(Preview {
        id: "sidebar-show-on-hover",
        width: Some(384.),
        code: r#"Item::new("project")
    .on_click(|_, _, _| {})
    .content(ItemContent::new().title("Website redesign").description("Last edited today"))
    .title_action(|group| {
        Menu::new("project-menu", SidebarMenuAction::new("project-action")
            .icon(IconName::Ellipsis)
            .accessibility_label("Options for Website redesign")
            .show_on_hover(group))
        .on_open_change(group.on_open_change()) /* … */
    })"#,
        render: |_, _, _| row("sidebar-hover-row", "Website redesign", false).into_any_element(),
    }),
    Block::H3("Slide in"),
    Block::Text(
        "Not part of coss ui: a coss-gpui extension. With `slide_in()`, the hidden button takes no space and opens its own room in 150 ms, pushing what sits before it (a conversation's time, for example). Its margins count as part of that room (`ml(px(4.))` here); with reduced motion it appears without sliding.",
    ),
    Block::Preview(Preview {
        id: "sidebar-slide-in",
        width: Some(384.),
        code: r#"SidebarMenuAction::new("project-action")
    .icon(IconName::Ellipsis)
    .show_on_hover(group)
    .slide_in()
    .ml(px(4.))"#,
        render: |_, _, _| row("sidebar-slide-row", "Website redesign", true).into_any_element(),
    }),
    Block::H3("Group label"),
    Block::Text(
        "SidebarGroupLabel: the title of a group of rows (`flex h-8 shrink-0 items-center rounded-lg px-2 font-medium text-sidebar-foreground text-xs`). The Search Results list uses it for its sections.",
    ),
    Block::Preview(Preview {
        id: "sidebar-group-label",
        width: Some(256.),
        code: r#"SidebarGroupLabel::new("Projects")"#,
        render: |_, _, _| SidebarGroupLabel::new("Projects").into_any_element(),
    }),
    Block::H2("API Reference"),
    Block::H3("SidebarMenuAction"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "icon",
                "IconName",
                "Ellipsis",
                "16 px icon in a 20 px button",
            ],
            &[
                "accessibility_label",
                "SharedString",
                "-",
                "Required: the button has no text",
            ],
            &[
                "on_click",
                "Fn",
                "-",
                "Click handler (as a Menu trigger, the Menu handles it)",
            ],
            &[
                "show_on_hover",
                "&HoverGroup",
                "-",
                "Coss's `showOnHover`, tied to a row's group",
            ],
            &[
                "slide_in",
                "-",
                "-",
                "coss-gpui extension: slide instead of appearing in place",
            ],
            &[
                "ml / mr / …",
                "Styled",
                "-",
                "Style methods play the role of `className`",
            ],
        ],
    },
    Block::H3("Menu"),
    Block::Text(
        "SidebarGroup, SidebarMenu and SidebarMenuButton (variant `default`): rows of 32 px with an icon and a label; `active` marks the chosen one with `bg-sidebar-accent` and `font-medium`.",
    ),
    Block::Preview(Preview {
        id: "sidebar-menu",
        width: Some(256.),
        code: r#"SidebarGroup::new().child(SidebarMenu::new()
    .child(SidebarMenuButton::new("general", "General").icon(IconName::Settings).active(true))
    .child(SidebarMenuButton::new("appearance", "Appearance").icon(IconName::Sun)))"#,
        render: |_, window, cx| menu_demo(window, cx),
    }),
    Block::H3("In a Dialog"),
    Block::Text(
        "Not part of coss ui: a coss-gpui extension. `DialogPopup::sidebar` puts a Sidebar column (`bg-sidebar`, 256 px, `border-r`) on the left of the popup, the header and panel on the right, over the popup background, and the footer below both columns; `sidebar_width` sets the column width (the `--sidebar-width` of coss, 256 px by default). Made of the ported Dialog and Sidebar pieces.",
    ),
    Block::Preview(Preview {
        id: "sidebar-dialog",
        width: None,
        code: r#"DialogPopup::new()
    .max_w(px(768.))
    .h(px(480.))
    .sidebar(SidebarGroup::new().child(SidebarMenu::new() /* SidebarMenuButton… */))
    .header(DialogHeader::new().child(DialogTitle::new("Appearance")))
    .panel(DialogPanel::new("panel") /* settings */)
    .footer(DialogFooter::new().child(DialogClose::new(dialog, Button::new("done").label("Done"))))"#,
        render: |_, window, cx| settings_demo(window, cx),
    }),
    Block::H3("HoverGroup"),
    Block::Text(
        "Tailwind's `group/<name>` for GPUI: a row creates it (`HoverGroup::new(id, window, cx)`), wires `on_hover()` and `focus_handle()` to its element and hands it to its children, which read `active()` (hover, keyboard focus within, or an open menu). `on_open_change()` plugs into `Menu::on_open_change`. Item creates one for each row and passes it to `title_action`.",
    ),
    Block::H2("Not ported"),
    Block::Bullets(&[
        "The rest of the Sidebar: SidebarProvider, Sidebar (collapsible panel), SidebarTrigger, SidebarRail, SidebarInset, SidebarHeader/Footer/Content, SidebarGroupAction, SidebarGroupContent, SidebarMenuBadge, SidebarMenuSkeleton and SidebarMenuSub.",
        "The menu action's `absolute top-1.5 right-1` placement inside SidebarMenuItem: the caller places it.",
        "SidebarGroupLabel: `group-data-[collapsible=icon]:-mt-8 opacity-0` (no collapsible Sidebar), the focus ring and `[&>svg]:size-4` (the text comes from outside, without `render`).",
        "The mobile hit area (`after:-inset-2 md:after:hidden`) and `group-data-[collapsible=icon]:hidden`.",
        "`peer-hover/menu-button:` and `peer-data-[active=true]/menu-button:` text colors of the menu action.",
        "SidebarMenuButton: the `outline` variant, `tooltip` (only shown with a collapsed Sidebar), `group-data-[collapsible=icon]:`, `group-has-data-[sidebar=menu-action]/menu-item:pe-8` and `transition-[width,height,padding]`.",
    ]),
];
