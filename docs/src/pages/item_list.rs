//! Item List — extensão do coss-gpui: a lista rolável de linhas, dona do
//! espaço entre linhas, das margens e do espaço livre da barra.

use coss_gpui::kit::{
    AnyElement, App, ClickEvent, Entity, IntoElement, ListAlignment, ListState, ParentElement as _,
    SharedString, Styled as _, Window, div, px,
};
use coss_gpui::{
    ActiveTheme as _, Avatar, ConversationRow, ConversationStatus, HighlightedText, ItemList,
    SidebarGroupLabel,
};

use crate::page::{Block, Preview};

const NAMES: &[&str] = &[
    "Studio",
    "Design team",
    "Mobile",
    "Release notes",
    "Support",
    "Backend",
    "Marketing",
    "Infra",
    "Research",
    "Product",
    "Weekly sync",
    "Hiring",
    "Docs",
    "Billing",
    "QA",
];

/// A linha selecionada de uma lista do exemplo (o clique escolhe outra).
fn selection(id: &'static str, window: &mut Window, cx: &mut App) -> Entity<usize> {
    window.use_keyed_state(id, cx, |_, _| 0usize)
}

/// Clicar escolhe a linha.
fn select(
    selected: &Entity<usize>,
    i: usize,
) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
    let selected = selected.clone();
    move |_, _, cx| {
        selected.update(cx, |value, cx| {
            *value = i;
            cx.notify();
        })
    }
}

/// Uma linha de conversa da lista (a mesma da lista do Zapzap).
fn row(i: usize, selected: &Entity<usize>, cx: &App) -> AnyElement {
    let name = NAMES[i % NAMES.len()];
    let muted = cx.theme().muted_foreground;
    ConversationRow::new(
        SharedString::from(format!("item-list-row-{i}")),
        SharedString::from(name),
    )
    .time(SharedString::from(format!(
        "{:02}:{:02}",
        9 + i % 12,
        (i * 7) % 60
    )))
    .preview(SharedString::from(format!("Message {i} in {name}")))
    .status(
        SharedString::from(format!("item-list-unread-{i}")),
        ConversationStatus {
            unread: (i % 4 == 1).then_some(i as u32 % 9 + 1),
            pinned: i < 2,
            ..Default::default()
        },
    )
    .item(
        Avatar::new().size(40.).fallback(Avatar::initials(name)),
        muted,
    )
    .selected(*selected.read(cx) == i)
    .on_click(select(selected, i))
    .into_any_element()
}

/// As linhas da Item (borda de 1 px, `py-2.5`, foto de 40 px).
const ITEM: f32 = 1. + 10. + 40. + 10. + 1.;

const UNIFORM_CODE: &str = r#"ItemList::uniform("chats", 500, 62., |range, _, cx| {
    range.map(|i| ConversationRow::new(format!("chat-{i}"), name(i))
        .time(time(i))
        .preview(preview(i))
        .item(avatar(i), cx.theme().muted_foreground)).collect()
})"#;

const VARIABLE_CODE: &str = r#"let state = ListState::new(rows, ListAlignment::Top, px(200.));
ItemList::variable("sections", &state, |ix, _, cx| match row(ix) {
    Row::Header(title) => SidebarGroupLabel::new(title).into_any_element(),
    Row::Chat(i) => ConversationRow::new(id(i), HighlightedText::new(name(i), hit(i)).title())
        .preview(preview(i))
        .item(avatar(i), cx.theme().muted_foreground)
        .into_any_element(),
})"#;

/// Seções com título e linhas: a forma dos resultados de busca.
fn sections(window: &mut Window, cx: &mut App) -> AnyElement {
    const ROWS: usize = 24;
    let state = window.use_keyed_state("item-list-sections-state", cx, |_, _| {
        ListState::new(ROWS, ListAlignment::Top, px(200.))
    });
    let state = state.read(cx).clone();
    let selected = selection("item-list-sections-selected", window, cx);
    div()
        .h(px(320.))
        .w_full()
        .child(ItemList::variable(
            "item-list-sections",
            &state,
            move |ix, _, cx| {
                if ix % 8 == 0 {
                    return SidebarGroupLabel::new(if ix == 0 { "Channels" } else { "Messages" })
                        .into_any_element();
                }
                let name = NAMES[ix % NAMES.len()];
                let muted = cx.theme().muted_foreground;
                let found = 0..name.len().min(3);
                ConversationRow::new(
                    SharedString::from(format!("item-list-hit-{ix}")),
                    HighlightedText::new(name, vec![found]).title(),
                )
                .preview(SharedString::from(format!("Result {ix}")))
                .item(
                    Avatar::new().size(40.).fallback(Avatar::initials(name)),
                    muted,
                )
                .selected(*selected.read(cx) == ix)
                .on_click(select(&selected, ix))
                .into_any_element()
            },
        ))
        .into_any_element()
}

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Item List",
        description: "Not part of coss ui. A scrolling list of Item rows built from Scroll Area and Item, with the spacing of the coss Sidebar group and menu.",
    },
    Block::Preview(Preview {
        id: "item_list-uniform",
        width: Some(360.),
        code: UNIFORM_CODE,
        render: |_, window, cx| {
            let selected = selection("item-list-uniform-selected", window, cx);
            div()
                .h(px(320.))
                .w_full()
                .child(ItemList::uniform(
                    "item-list-uniform",
                    500,
                    ITEM,
                    move |range, _, cx| range.map(|i| row(i, &selected, cx)).collect::<Vec<_>>(),
                ))
                .into_any_element()
        },
    }),
    Block::H2("Layout rules"),
    Block::Text(
        "8 px above the first row and below the last (`p-2` of the Sidebar group), 4 px between rows (`gap-1` of the Sidebar menu) and 14 px on both sides: the scrollbar space (4 px margin and the 6 px track) plus the 4 px gap. Hover, selection and focus stay out of the scrollbar space.",
    ),
    Block::H2("Examples"),
    Block::H3("Rows of different heights"),
    Block::Preview(Preview {
        id: "item_list-variable",
        width: Some(360.),
        code: VARIABLE_CODE,
        render: |_, window, cx| sections(window, cx),
    }),
    Block::H2("Known heights"),
    Block::Bullets(&[
        "`ItemList::variable` measures the rows outside the screen while the window is still, so the scrollbar settles on its own. Past 2,000 rows, the ones not seen yet take the average height. When every row's height is already known (`reset_with_uniform_height` with `ItemList::row_height`), add `known_heights()`: only the rows on screen are built.",
    ]),
    Block::H2("Not ported"),
    Block::Bullets(&[
        "The rest of the coss Sidebar (provider, collapsible panel, menu buttons): the list takes the spacing of `SidebarGroup` and `SidebarMenu` only.",
    ]),
];
