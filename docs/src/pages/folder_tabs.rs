//! Página Folder Tabs (extensão: o coss ui não tem abas em forma de pasta).

use coss_gpui::kit::{
    AnyElement, App, Edges, Entity, IntoElement, ParentElement as _, SharedString, Styled as _,
    Window, div, px,
};
use coss_gpui::{
    ActiveTheme as _, Dnd, DndArea, DraggedTab, FolderTabs, IconName, Separator, TabsPanel,
    TabsSize, TabsTab,
};

use crate::page::{Block, Preview};

const TABS: [(&str, &str, &str); 9] = [
    ("overview", "Overview", "The redesign ships in June."),
    ("activity", "Activity", "Three changes today."),
    ("members", "Members", "Six people can edit."),
    ("files", "Files", "Twelve files, 48 MB."),
    ("reports", "Reports", "The next report is due on Friday."),
    ("settings", "Settings", "The project is private."),
    ("billing", "Billing", "The next invoice is in May."),
    ("integrations", "Integrations", "Two apps are connected."),
    ("security", "Security", "Two-step sign-in is on."),
];

fn tabs(id: &'static str, count: usize) -> FolderTabs {
    TABS[..count]
        .iter()
        .fold(FolderTabs::new(id), |tabs, (value, label, text)| {
            tabs.tab(TabsTab::new(*value).label(*label))
                .panel(TabsPanel::new(*value).child(*text))
        })
}

fn sized(tabs: FolderTabs, width: f32) -> AnyElement {
    div()
        .w_full()
        .max_w(px(width))
        .child(tabs)
        .into_any_element()
}

fn icons() -> AnyElement {
    let tab = |value: &'static str, icon| TabsTab::new(value).icon(icon).label(value);
    sized(
        FolderTabs::new("folder-tabs-icons")
            .separators(false)
            .default_value("Players")
            .tab(tab("Dashboard", IconName::LayoutGrid))
            .tab(tab("Players", IconName::Users))
            .tab(tab("Matches", IconName::Swords))
            .panel(TabsPanel::new("Dashboard").child("Everything at a glance."))
            .panel(TabsPanel::new("Players").child("Eight players online."))
            .panel(TabsPanel::new("Matches").child("Two matches in progress.")),
        448.,
    )
}

fn sizes() -> AnyElement {
    div()
        .w_full()
        .max_w(px(448.))
        .flex()
        .flex_col()
        .gap(px(16.))
        .child(tabs("folder-tabs-sm", 7).size(TabsSize::Sm))
        .child(tabs("folder-tabs-lg", 7).size(TabsSize::Lg))
        .into_any_element()
}

/// Num painel de app: uma linha em volta, uma coluna ao lado, e as abas no resto.
fn attached(cx: &App) -> AnyElement {
    let theme = *cx.theme();
    div()
        .w_full()
        .h(px(200.))
        .flex()
        .border_1()
        .border_color(theme.border)
        .child(div().w(px(120.)).bg(theme.sidebar))
        .child(Separator::vertical())
        .child(
            div().flex_1().min_w_0().child(
                tabs("folder-tabs-attached", TABS.len())
                    .attached(Edges::all(true))
                    .size_full(),
            ),
        )
        .into_any_element()
}

/// As abas de cada faixa dos exemplos de arrastar, e o que se soltou no alvo.
struct Board {
    dnd: Dnd,
    strips: [Vec<&'static str>; 2],
    dropped: Option<SharedString>,
    /// A ordem dos painéis que se arrastam inteiros.
    panes: [usize; 2],
}

fn board(id: &'static str, window: &mut Window, cx: &mut App) -> Entity<Board> {
    window.use_keyed_state(SharedString::from(format!("{id}-board")), cx, |_, _| {
        Board {
            dnd: Dnd::new(),
            strips: [
                vec!["overview", "integrations", "files", "activity"],
                vec!["members", "billing"],
            ],
            dropped: None,
            panes: [0, 1],
        }
    })
}

/// A faixa `ix`, que muda de ordem e guarda a aba aberta.
fn movable(id: &'static str, ix: usize, state: &Entity<Board>, cx: &App) -> FolderTabs {
    let values = state.read(cx).strips[ix].clone();
    let moving = state.clone();
    values
        .into_iter()
        .filter_map(|value| TABS.iter().find(|tab| tab.0 == value))
        .fold(FolderTabs::new(id), |tabs, (value, label, text)| {
            tabs.tab(TabsTab::new(*value).label(*label))
                .panel(TabsPanel::new(*value).child(*text))
        })
        .on_reorder(move |from, to, _, cx| {
            moving.update(cx, |board, _| {
                let value = board.strips[ix].remove(from);
                board.strips[ix].insert(to, value);
            })
        })
}

fn reorder(window: &mut Window, cx: &mut App) -> AnyElement {
    let state = board("folder-tabs-reorder", window, cx);
    sized(movable("folder-tabs-reorder", 0, &state, cx), 448.)
}

fn between(window: &mut Window, cx: &mut App) -> AnyElement {
    let state = board("folder-tabs-between", window, cx);
    let dnd = state.read(cx).dnd.clone();
    let strip = |id: &'static str, ix: usize| {
        let receiving = state.clone();
        movable(id, ix, &state, cx)
            .dnd(&dnd)
            .accept_with(|source| source.data::<DraggedTab>().is_some())
            .on_receive(move |event, at, _, cx| {
                let Some(tab) = event.source.data::<DraggedTab>() else {
                    return;
                };
                receiving.update(cx, |board, _| {
                    let from = &mut board.strips[1 - ix];
                    if let Some(old) = from.iter().position(|value| tab.value == *value) {
                        let value = from.remove(old);
                        board.strips[ix].insert(at, value);
                    }
                })
            })
            .min_h(px(96.))
    };
    let theme = *cx.theme();
    let over = dnd.is_target(&"folder-tabs-place".into());
    let text = state.read(cx).dropped.clone();
    let place = dnd
        .droppable("folder-tabs-place")
        .label("the drop area")
        .h(px(56.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(coss_gpui::theme::radius::LG))
        .border_1()
        .border_dashed()
        .border_color(if over { theme.ring } else { theme.border })
        .text_size(px(14.))
        .text_color(theme.muted_foreground)
        .child(text.map_or("Drop a tab here".into(), |name| {
            SharedString::from(format!("Dropped: {name}"))
        }));
    let content = div()
        .flex()
        .flex_col()
        .gap(px(16.))
        .child(strip("folder-tabs-first", 0))
        .child(strip("folder-tabs-second", 1))
        .child(place);
    let dropped = state.clone();
    div()
        .w_full()
        .max_w(px(448.))
        .child(
            DndArea::new("folder-tabs-area", &dnd)
                .on_end(move |event, _, cx| {
                    let place = event.target.as_ref().map(|target| &target.id);
                    if !event.canceled && place == Some(&"folder-tabs-place".into()) {
                        let name = event.source.label.clone();
                        dropped.update(cx, |board, _| board.dropped = name);
                    }
                })
                .child(content),
        )
        .into_any_element()
}

/// Dois painéis lado a lado, cada um com a alça no começo da faixa.
fn panes(window: &mut Window, cx: &mut App) -> AnyElement {
    const IDS: [&str; 2] = ["folder-tabs-pane-a", "folder-tabs-pane-b"];
    let state = board("folder-tabs-panes", window, cx);
    let (dnd, order) = (state.read(cx).dnd.clone(), state.read(cx).panes);
    let theme = *cx.theme();
    let row = [0, 1].map(|at| {
        let pane = order[at];
        let id = IDS[pane];
        let tabs = movable(id, pane, &state, cx)
            .dnd(&dnd)
            .accept_with(|source| source.data::<DraggedTab>().is_some())
            .start(dnd.handle(SharedString::from(format!("{id}-pane"))))
            .attached(Edges::all(true))
            .size_full();
        dnd.sortable(
            SharedString::from(format!("{id}-pane")),
            "folder-tabs-panes",
            at,
        )
        .accept_with(|source| source.data::<DraggedTab>().is_none())
        .label(if pane == 0 {
            "First panel"
        } else {
            "Second panel"
        })
        .overlay(move |_, cx| {
            let theme = *cx.theme();
            div()
                .px(px(12.))
                .py(px(6.))
                .rounded(px(coss_gpui::theme::radius::LG))
                .border_1()
                .border_color(theme.border)
                .bg(theme.popover)
                .text_size(px(14.))
                .text_color(theme.popover_foreground)
                .child(if pane == 0 { "4 tabs" } else { "2 tabs" })
                .into_any_element()
        })
        .flex_1()
        .min_w_0()
        .child(tabs)
    });
    let [first, second] = row;
    let swapping = state.clone();
    div()
        .w_full()
        .child(
            DndArea::new("folder-tabs-panes-area", &dnd)
                .on_end(move |event, _, cx| {
                    let tab = event.source.data::<DraggedTab>().is_some();
                    let other =
                        (event.target.as_ref()).is_some_and(|target| target.id != event.source.id);
                    if !event.canceled && !tab && other {
                        swapping.update(cx, |board, _| board.panes.reverse());
                    }
                })
                .child(
                    div()
                        .w_full()
                        .h(px(160.))
                        .flex()
                        .border_1()
                        .border_color(theme.border)
                        .child(first)
                        .child(Separator::vertical())
                        .child(second),
                ),
        )
        .into_any_element()
}

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Folder Tabs",
        description: "Tabs joined to their panel, in a rail that scrolls when they don't fit.",
    },
    Block::Preview(Preview {
        id: "folder-tabs-demo",
        width: None,
        code: r#"FolderTabs::new("project")
    .default_value("overview")
    .tab(TabsTab::new("overview").label("Overview"))
    .tab(TabsTab::new("activity").label("Activity"))
    // ...
    .panel(TabsPanel::new("overview").child("The redesign ships in June."))
    .panel(TabsPanel::new("activity").child("Three changes today."))"#,
        render: |_, _, _| sized(tabs("folder-tabs", TABS.len()), 448.),
    }),
    Block::Text(
        "Not part of coss ui: a coss-gpui extension, made of the ported Tabs, Frame, Button and Separator.",
    ),
    Block::H2("Installation"),
    Block::Text("Part of `coss-gpui`; see the Button page for the dependency."),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::{FolderTabs, TabsPanel, TabsTab};"),
    Block::Code(
        r#"FolderTabs::new("project")
    .tab(TabsTab::new("overview").label("Overview"))
    .tab(TabsTab::new("files").label("Files"))
    .panel(TabsPanel::new("overview").child(overview))
    .panel(TabsPanel::new("files").child(files))
    .on_value_change(|value, window, cx| { /* ... */ })"#,
    ),
    Block::H2("Examples"),
    Block::H3("With icons"),
    Block::Preview(Preview {
        id: "folder-tabs-icons-example",
        width: None,
        code: r#"FolderTabs::new("game")
    .separators(false)
    .tab(TabsTab::new("players").icon(IconName::Users).label("Players"))"#,
        render: |_, _, _| icons(),
    }),
    Block::H3("Sizes"),
    Block::Preview(Preview {
        id: "folder-tabs-sizes",
        width: None,
        code: r#"FolderTabs::new("small").size(TabsSize::Sm)
FolderTabs::new("large").size(TabsSize::Lg)"#,
        render: |_, _, _| sizes(),
    }),
    Block::H3("Without arrows"),
    Block::Text("For touch screens: only the fade shows that there is more."),
    Block::Preview(Preview {
        id: "folder-tabs-touch-example",
        width: None,
        code: r#"FolderTabs::new("touch").arrows(false)"#,
        render: |_, _, _| sized(tabs("folder-tabs-touch", 7).arrows(false), 320.),
    }),
    Block::H3("Attached"),
    Block::Text(
        "For tabs that fill a pane, next to a divider, a toolbar or the window: the sides given to `attached` have no line, which belongs to the neighbor, and their corners are straight.",
    ),
    Block::Preview(Preview {
        id: "folder-tabs-attached-example",
        width: None,
        code: r#"FolderTabs::new("panels")
    .attached(Edges::all(true))
    .size_full()"#,
        render: |_, _, cx| attached(cx),
    }),
    Block::H3("Reorder"),
    Block::Text(
        "Drag a tab, or press Ctrl+Shift+Page Up and Page Down on it. The neighbors open the space, the rail scrolls near its ends and Esc undoes the drag. Your list changes in `on_reorder`. With it, a tab opens when you press it, as in Page Tabs.",
    ),
    Block::Preview(Preview {
        id: "folder-tabs-reorder-example",
        width: None,
        code: r#"FolderTabs::new("project")
    .tab(TabsTab::new("overview").label("Overview"))
    .tab(TabsTab::new("files").label("Files"))
    .on_reorder(|from, to, window, cx| {
        // Move the tab in your list.
    })"#,
        render: |_, window, cx| reorder(window, cx),
    }),
    Block::H3("Drag out and between tabs"),
    Block::Text(
        "With `dnd`, a tab leaves the rail as a card that any target of the same `Dnd` can take. With `on_receive`, the rail opens a space for what comes from outside and tells you the position. The tabs keep a single Tab stop.",
    ),
    Block::Preview(Preview {
        id: "folder-tabs-between-example",
        width: None,
        code: r#"DndArea::new("panels", &self.dnd)
    .on_end(on_drop_elsewhere)
    .child(
        FolderTabs::new("left")
            .dnd(&self.dnd)
            .on_reorder(on_reorder)
            .on_receive(|event, index, window, cx| {
                let tab = event.source.data::<DraggedTab>();
                // Take it out of tab.strip and put it at index.
            }),
    )"#,
        render: |_, window, cx| between(window, cx),
    }),
    Block::H3("A grip for the whole panel"),
    Block::Text(
        "`start` puts a piece before the first tab, and `end` one after the last. They stay in place while the tabs scroll beside them, have their own Tab stops, and are not tabs: they don't count in `on_reorder` and `on_receive`, and a drop on them is not a drop on the rail. Here, drag the dots to swap the panels.",
    ),
    Block::Preview(Preview {
        id: "folder-tabs-panes-example",
        width: None,
        code: r#"self.dnd
    .draggable("panel")
    .label("Panel")
    .child(
        FolderTabs::new("tabs")
            .dnd(&self.dnd)
            .start(self.dnd.handle("panel"))
            .attached(Edges::all(true))
            .size_full(),
    )"#,
        render: |_, window, cx| panes(window, cx),
    }),
    Block::H2("Behavior"),
    Block::Text(
        "The fade and the arrows follow the scroll position. An arrow moves the rail by the part you can read in full. At the end it goes away and the tab below answers right away; only a click that continues a quick series on the arrow is ignored.",
    ),
    Block::Text(
        "The arrow keys open the next tab, and Home and End go to the ends; the tab always stops clear of the fade. With `activate_on_focus(false)`, the keys only move the focus and Enter opens the tab.",
    ),
];
