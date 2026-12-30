//! Página Folder Tabs (extensão: o coss ui não tem abas em forma de pasta).

use coss_gpui::kit::{
    AnyElement, App, Edges, IntoElement, ParentElement as _, Styled as _, div, px,
};
use coss_gpui::{ActiveTheme as _, FolderTabs, IconName, Separator, TabsPanel, TabsSize, TabsTab};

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
    Block::H2("Behavior"),
    Block::Text(
        "The fade and the arrows follow the scroll position. An arrow moves the rail by the part you can read in full. At the end it goes away and the tab below answers right away; only a click that continues a quick series on the arrow is ignored.",
    ),
    Block::Text(
        "The arrow keys open the next tab, and Home and End go to the ends; the tab always stops clear of the fade. With `activate_on_focus(false)`, the keys only move the focus and Enter opens the tab.",
    ),
];
