//! Página Page Tabs (extensão: o coss ui não tem abas de páginas abertas).

use coss_gpui::kit::{
    AnyElement, App, Entity, IntoElement, ParentElement as _, SharedString, Styled as _, Window,
    div, prelude::FluentBuilder as _, px,
};
use coss_gpui::{
    ActiveTheme as _, IconName, PageTab, PageTabs, Separator, SidebarInset, SidebarMenu,
    SidebarMenuButton,
};

use crate::page::{Block, Preview};

/// Uma partida aberta: o id, o nome e se tem mudanças por salvar.
type Game = (SharedString, SharedString, bool);

struct Open {
    games: Vec<Game>,
    shown: SharedString,
    created: usize,
}

const GAMES: [(&str, bool); 9] = [
    ("New board", false),
    ("Carlsen x Nakamura", false),
    ("Sicilian Najdorf", true),
    ("Endgame study with rooks and pawns", false),
    ("Tal x Botvinnik, 1960", false),
    ("Queen's Gambit", false),
    ("Caro-Kann", true),
    ("Blitz of Tuesday", false),
    ("Puzzle 48", false),
];

fn open(id: &'static str, count: usize, window: &mut Window, cx: &mut App) -> Entity<Open> {
    window.use_keyed_state(id, cx, move |_, _| Open {
        games: GAMES[..count]
            .iter()
            .enumerate()
            .map(|(ix, (name, unsaved))| (format!("game-{ix}").into(), (*name).into(), *unsaved))
            .collect(),
        shown: "game-0".into(),
        created: count,
    })
}

fn tabs(id: &'static str, state: &Entity<Open>, cx: &App) -> PageTabs {
    let open = state.read(cx);
    let (show, close, add, reorder) = (state.clone(), state.clone(), state.clone(), state.clone());
    PageTabs::new(id)
        .top_line(false)
        .value(open.shown.clone())
        .tabs(open.games.iter().map(|(id, name, unsaved)| {
            PageTab::new(id.clone())
                .icon(IconName::LayoutGrid)
                .label(name.clone())
                .unsaved(*unsaved)
        }))
        .on_value_change(move |id, _, cx| {
            show.update(cx, |open, cx| {
                open.shown = id;
                cx.notify();
            })
        })
        .on_close(move |id, _, cx| {
            close.update(cx, |open, cx| {
                let Some(ix) = open.games.iter().position(|(game, ..)| *game == id) else {
                    return;
                };
                open.games.remove(ix);
                if open.shown == id
                    && let Some((next, ..)) = open.games.get(ix).or(open.games.last())
                {
                    open.shown = next.clone();
                }
                cx.notify();
            })
        })
        .on_reorder(move |from, to, _, cx| {
            reorder.update(cx, |open, cx| {
                coss_gpui::dnd::array_move(&mut open.games, from, to);
                cx.notify();
            })
        })
        .on_add(move |_, cx| {
            add.update(cx, |open, cx| {
                let id: SharedString = format!("game-{}", open.created).into();
                open.created += 1;
                open.games.push((id.clone(), "New board".into(), false));
                open.shown = id;
                cx.notify();
            })
        })
}

/// Um app em volta: a barra lateral reta à esquerda e a página embaixo, cada uma
/// na cor do coss (`bg-sidebar` e o `bg-background` do SidebarInset).
fn app(id: &'static str, count: usize, window: &mut Window, cx: &mut App) -> AnyElement {
    let state = open(id, count, window, cx);
    let tabs = tabs(id, &state, cx);
    let theme = *cx.theme();
    let shown = {
        let open = state.read(cx);
        let game = open.games.iter().find(|(game, ..)| *game == open.shown);
        game.map(|(_, name, _)| name.clone())
    };
    let side = [
        ("Boards", IconName::LayoutGrid),
        ("Players", IconName::Users),
        ("Matches", IconName::Swords),
    ];
    let side =
        SidebarMenu::new().children(side.into_iter().enumerate().map(|(ix, (name, icon))| {
            SidebarMenuButton::new(SharedString::from(format!("{id}-side-{ix}")), name)
                .icon(icon)
                .active(ix == 0)
        }));
    div()
        .w_full()
        .h(px(220.))
        .flex()
        .border_1()
        .border_color(theme.border)
        .child(div().w(px(132.)).p(px(8.)).bg(theme.sidebar).child(side))
        .child(Separator::vertical())
        .child(
            SidebarInset::new().child(tabs).child(
                div()
                    .flex_1()
                    .p(px(16.))
                    .text_size(px(14.))
                    .line_height(px(20.))
                    .when_some(shown, |this, name| this.child(name)),
            ),
        )
        .into_any_element()
}

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Page Tabs",
        description: "The open pages of an app: tabs you close, add and drag, joined to the page below.",
    },
    Block::Preview(Preview {
        id: "page-tabs-demo",
        width: None,
        code: r#"PageTabs::new("games")
    .value(self.shown.clone())
    .tabs(self.games.iter().map(|game| {
        PageTab::new(game.id.clone())
            .icon(IconName::LayoutGrid)
            .label(game.name.clone())
            .unsaved(game.changed)
    }))
    .on_value_change(/* open the page */)
    .on_close(/* take the tab out */)
    .on_reorder(|from, to, window, cx| { /* array_move(&mut games, from, to) */ })
    .on_add(/* a new page */)"#,
        render: |_, window, cx| app("page-tabs", 3, window, cx),
    }),
    Block::Text(
        "Not part of coss ui: a coss-gpui extension, made of Folder Tabs and the ported Button.",
    ),
    Block::H2("Installation"),
    Block::Text("Part of `coss-gpui`; see the Button page for the dependency."),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::{PageTab, PageTabs};"),
    Block::Text(
        "The component is only the strip. Draw the page right below it, in the background color (a `SidebarInset` already is), and the open tab joins it. The sides are straight, to meet a sidebar or the window.",
    ),
    Block::H2("Examples"),
    Block::H3("Many pages"),
    Block::Text(
        "The tabs shrink together down to `min_width`; then the strip scrolls, with the arrows and the fade of Folder Tabs. The add button stays in view.",
    ),
    Block::Preview(Preview {
        id: "page-tabs-many-example",
        width: None,
        code: r#"PageTabs::new("games").min_width(140.).max_width(200.)"#,
        render: |_, window, cx| app("page-tabs-many", GAMES.len(), window, cx),
    }),
    Block::H2("Behavior"),
    Block::Text(
        "After you close a tab with the mouse, the others keep their width until the pointer leaves the strip, so the next close button is already under it. The middle button closes too. A dot marks a page with unsaved changes; the close button takes its place under the pointer.",
    ),
    Block::Text(
        "Drag a tab to move it; Escape puts it back. With the focus on a tab, Delete closes it and Ctrl+Shift+Page Up or Page Down moves it. Shortcuts such as Ctrl+T and Ctrl+W belong to the app.",
    ),
];
