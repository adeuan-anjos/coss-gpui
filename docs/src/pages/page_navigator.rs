//! Página Page Navigator — extensão do coss-gpui (não existe no coss ui).

use std::cell::Cell;

use coss_gpui::PageNavigator;
use coss_gpui::kit::{AnyElement, Context, IntoElement, Window};

use crate::app::DocsApp;
use crate::page::{Block, Preview};

thread_local! {
    static PAGE: Cell<usize> = const { Cell::new(0) };
}

fn interactive(_: &DocsApp, _: &mut Window, _: &mut Context<DocsApp>) -> AnyElement {
    PageNavigator::new("page-navigator-demo", PAGE.with(Cell::get), 12)
        .on_change(|page, window, _| {
            PAGE.with(|p| p.set(page));
            window.refresh();
        })
        .into_any_element()
}

fn single(_: &DocsApp, _: &mut Window, _: &mut Context<DocsApp>) -> AnyElement {
    PageNavigator::new("page-navigator-single", 0, 1)
        .on_change(|_, _, _| coss_gpui::probe::note("page-single"))
        .into_any_element()
}

fn long(_: &DocsApp, _: &mut Window, _: &mut Context<DocsApp>) -> AnyElement {
    PageNavigator::new("page-navigator-long", 499, 500)
        .on_change(|_, _, _| coss_gpui::probe::note("page-long"))
        .into_any_element()
}

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Page Navigator",
        description: "Not part of coss ui. Previous page, \"Page 3 of 12\" and next page, for a document.",
    },
    Block::Text(
        "A coss-gpui extension made of ported components: ghost icon Buttons with Tooltips and a `text-sm tabular-nums text-muted-foreground` position. The arrows point up and down, the way a document's pages run, so they never read as the left and right arrows that move between attachments in the Media Viewer. The position sits in a fixed 160 px box: going from page 9 to 10 moves nothing.",
    ),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::PageNavigator;"),
    Block::Code(
        "PageNavigator::new(\"pages\", page, count).on_change(|page, window, cx| show(page))",
    ),
    Block::H2("Examples"),
    Block::H3("Default"),
    Block::Preview(Preview {
        id: "page-navigator-demo",
        width: None,
        code: "PageNavigator::new(\"pages\", page, 12).on_change(show)",
        render: interactive,
    }),
    Block::H3("One page"),
    Block::Preview(Preview {
        id: "page-navigator-single",
        width: None,
        code: "PageNavigator::new(\"pages\", 0, 1)",
        render: single,
    }),
    Block::H3("Last of many"),
    Block::Preview(Preview {
        id: "page-navigator-long",
        width: None,
        code: "PageNavigator::new(\"pages\", 499, 500)",
        render: long,
    }),
    Block::H2("API Reference"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "new",
                "impl Into<ElementId>, usize, usize",
                "-",
                "The page (from 0) and the page count",
            ],
            &[
                "labels",
                "PageLabels",
                "English",
                "Previous, next and the position text with {page} and {count}",
            ],
            &[
                "on_change",
                "Fn(usize, &mut Window, &mut App)",
                "-",
                "The new page (from 0)",
            ],
        ],
    },
];
