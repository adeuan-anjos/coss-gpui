//! Sortable List — extensão do coss-gpui: lista que se reordena arrastando,
//! com grupos.

use coss_gpui::kit::{
    AnyElement, App, AppContext as _, Entity, IntoElement, ParentElement as _, SharedString,
    Styled as _, Window, div, px,
};
use coss_gpui::{
    ActiveTheme as _, Avatar, ConversationRow, IconName, Item, ItemVariant, MenuItem,
    MenuRadioGroup, MenuRadioItem, MenuSub, SortableGroup, SortableList, SortableListState,
    SortableRow, theme::radius,
};

use crate::page::{Block, Preview};

/// Id, nome, detalhe e ícone de cada linha do exemplo.
const LIBRARIES: &[(&str, &str, &str, IconName)] = &[
    (
        "archive",
        "Reference archive",
        "10,134,466 records · 2 GB",
        IconName::Archive,
    ),
    (
        "articles",
        "Articles",
        "120 records · 17 KB",
        IconName::FileText,
    ),
    ("photos", "Photos", "3,893 records · 2 MB", IconName::Images),
    ("notes", "Loose notes", "1 record · 19 KB", IconName::Inbox),
];

/// O estado de um exemplo, guardado entre os quadros.
fn state(
    id: &'static str,
    window: &mut Window,
    cx: &mut App,
    build: impl FnOnce() -> SortableListState,
) -> Entity<SortableListState> {
    window
        .use_keyed_state(id, cx, |_, cx| cx.new(|_| build()))
        .read(cx)
        .clone()
}

/// O cartão de uma linha: a alça e o ícone na mídia, o texto ao lado.
pub fn card(
    row: &SortableRow,
    title: impl Into<SharedString>,
    detail: impl Into<SharedString>,
    icon: IconName,
    cx: &App,
) -> Item {
    let media = div()
        .flex()
        .items_center()
        .gap(px(10.))
        .child(row.handle())
        .child(Avatar::new().size(40.).radius(radius::LG).icon(icon));
    ConversationRow::new("card", title.into())
        .preview(detail.into())
        .item(media, cx.theme().muted_foreground)
        .variant(ItemVariant::Outline)
}

const GROUPS_CODE: &str = r#"let state = cx.new(|_| SortableListState::new([
    SortableGroup::new("system", "System libraries").items(["archive", "articles", "photos", "notes"]),
    SortableGroup::new("mine", "My libraries"),
]));

SortableList::new("libraries", &state, |row, _, cx| {
    let tile = Avatar::new().size(40.).radius(10.).icon(icon(row.id()));
    ConversationRow::new("card", name(row.id()))
        .preview(detail(row.id()))
        .item(h_flex().gap(px(10.)).child(row.handle()).child(tile), muted)
        .variant(ItemVariant::Outline)
})
.on_reorder(|change, _, cx| save(change, cx))
// The right-click menu of a group title.
.group_menu(|group, menu| {
    menu.item(MenuItem::new("Import").icon(IconName::FolderInput))
        .submenu(MenuSub::new("Color").icon(IconName::Palette).radio_group(
            MenuRadioGroup::new()
                .item(MenuRadioItem::new("blue", "Blue").swatch(blue)),
        ))
})"#;

fn groups(window: &mut Window, cx: &mut App) -> AnyElement {
    let series = cx.theme().series;
    let state = state("sortable-groups-state", window, cx, || {
        SortableListState::new([
            SortableGroup::new("system", "System libraries")
                .items(LIBRARIES.iter().map(|row| row.0)),
            SortableGroup::new("mine", "My libraries"),
        ])
    });
    div()
        .h(px(440.))
        .w_full()
        .child(
            SortableList::new("sortable-groups", &state, |row, _, cx| {
                let id = row.id();
                let found = LIBRARIES.iter().find(|library| *id == library.0.into());
                let (_, title, detail, icon) = *found.expect("uma linha do exemplo");
                card(row, title, detail, icon, cx)
            })
            .group_menu(move |_, menu| {
                let colors = COLORS.iter().zip(series).fold(
                    MenuRadioGroup::new().default_value(COLORS[0]),
                    |group, (name, color)| {
                        group.item(MenuRadioItem::new(*name, *name).swatch(color))
                    },
                );
                menu.item(MenuItem::new("Import").icon(IconName::FolderInput))
                    .item(MenuItem::new("Export").icon(IconName::FileDown))
                    .submenu(
                        MenuSub::new("Color")
                            .icon(IconName::Palette)
                            .radio_group(colors),
                    )
            }),
        )
        .into_any_element()
}

/// As cores de um grupo no exemplo, com os nomes de [`coss_gpui::Theme::series`].
const COLORS: [&str; 6] = ["First", "Second", "Third", "Fourth", "Fifth", "Sixth"];

const LONG_CODE: &str = r#"let state = cx.new(|_| SortableListState::flat(0..10_000u64));

SortableList::new("tasks", &state, |row, _, _| task_card(row))
    .modifiers([Modifier::VerticalAxis])"#;

fn long(window: &mut Window, cx: &mut App) -> AnyElement {
    let state = state("sortable-long-state", window, cx, || {
        SortableListState::flat(0..10_000u64)
    });
    div()
        .h(px(360.))
        .w_full()
        .child(
            SortableList::new("sortable-long", &state, |row, _, cx| {
                card(
                    row,
                    format!("Task {}", row.id()),
                    "Hold the handle near an edge to scroll",
                    IconName::FileText,
                    cx,
                )
            })
            .modifiers([coss_gpui::dnd::Modifier::VerticalAxis]),
        )
        .into_any_element()
}

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Sortable List",
        description: "Not part of coss ui. A list whose rows and groups are reordered by dragging, with the behavior of dnd kit.",
    },
    Block::Preview(Preview {
        id: "sortable_list-groups",
        width: Some(420.),
        code: GROUPS_CODE,
        render: |_, window, cx| groups(window, cx),
    }),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::{SortableGroup, SortableList, SortableListState};"),
    Block::Text(
        "`SortableListState` keeps the order; `on_reorder` reports each drop with where the row came from and where it went. The same function draws a row and the card under the pointer (`row.is_overlay()` tells them apart).",
    ),
    Block::H2("Behavior"),
    Block::Bullets(&[
        "Drag a row by its handle, within a group, to another group or into an empty one. Drag a group by its title; a click on the title opens or closes it.",
        "With `group_menu`, a right click on a group title opens its menu; with the focus on the title, so do the Menu key and Shift+F10.",
        "Holding a row over a closed group for half a second opens it.",
        "Keyboard: Space or Enter on a handle picks the row up, the arrows move it, Space or Enter drops it and Escape puts it back.",
        "Two rows trade places only once the dragged row would stay under the pointer. Rows of different heights do not flicker back and forth.",
        "The list scrolls when the pointer is near its top or bottom, after moving toward that edge.",
    ]),
    Block::H2("Layout rules"),
    Block::Text(
        "The spacing of Item List, with 6 px between rows. A group title is 32 px tall (Sidebar group label) and an empty group shows a 56 px drop area. Neighbors take 250 ms to open space and the dropped card 250 ms to land. With reduced motion, both are immediate.",
    ),
    Block::H2("Examples"),
    Block::H3("Ten thousand rows"),
    Block::Preview(Preview {
        id: "sortable_list-long",
        width: Some(420.),
        code: LONG_CODE,
        render: |_, window, cx| long(window, cx),
    }),
    Block::H2("API Reference"),
    Block::H3("SortableList"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "new",
                "ElementId, &Entity<SortableListState>, Fn(&SortableRow, ..)",
                "-",
                "The list and how a row is drawn",
            ],
            &[
                "on_reorder",
                "Fn(&SortableChange, ..)",
                "-",
                "A row or group was dropped in a new place",
            ],
            &[
                "group_menu",
                "Fn(&DndId, ContextMenu) -> ContextMenu",
                "-",
                "The right-click menu of a group title: gets the group and the empty menu, returns it filled",
            ],
            &["gap", "f32", "6", "Space between rows"],
            &[
                "empty_text",
                "SharedString",
                "Drop here",
                "Text of an empty group",
            ],
            &[
                "modifiers",
                "[Modifier]",
                "-",
                "Limits the path of the floating card",
            ],
            &[
                "disabled",
                "bool",
                "false",
                "Shows the list without dragging",
            ],
        ],
    },
    Block::H3("SortableListState"),
    Block::Table {
        head: &["Method", "Description"],
        rows: &[
            &[
                "new, flat",
                "A list with groups, or a single list without titles",
            ],
            &["groups, items", "The current order"],
            &[
                "set_groups, set_items",
                "Replaces the data and keeps the scroll position",
            ],
            &["set_collapsed", "Opens or closes a group"],
        ],
    },
    Block::H2("Not ported"),
    Block::Bullets(&["Selecting and dragging several rows at once."]),
];
