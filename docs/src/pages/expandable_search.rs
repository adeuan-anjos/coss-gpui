//! Expandable Search — extensão do coss-gpui.
use crate::page::{Block, Preview};
use coss_gpui::expandable_search::{
    ExpandableSearch, SearchHost, SearchLabels, search_field, search_toggle,
};
use coss_gpui::kit::IntoElement;
use coss_gpui::kit::{Context, ParentElement, Render, Styled, Window, div, px};
struct Example(ExpandableSearch);
impl SearchHost for Example {
    fn search_mut(&mut self) -> &mut ExpandableSearch {
        &mut self.0
    }
}
impl Render for Example {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let progress = self.0.progress(window);
        let mut bar = div().relative().w(px(320.)).h(px(40.));
        if progress > 0. {
            bar = bar.child(search_field(&self.0, progress, cx));
        }
        bar.child(search_toggle(&self.0, cx))
    }
}
pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Expandable Search",
        description: "Not part of coss ui. A small Input Group and a Menu of checkbox items share the title bar with a fixed toggle. The chosen filters show as Badges in the field.",
    },
    Block::H2("Layout rules"),
    Block::Text(
        "The toggle is 28 px wide. The field expands in 200 ms and Escape clears the query and filters.",
    ),
    Block::Bullets(&[
        "Several filters at once (MenuCheckboxItem: the menu stays open to check more, as in Base UI); with any checked, a separator and \"Clear filters\" (MenuItem). Each filter shows as a secondary Badge with an X up to two, then a \"+N\" Badge; clicking an X removes that filter and Backspace in the empty field removes the last one. Closing the menu returns focus to the field.",
        "Up, Down and Enter in the field go to the host (`SearchHost::search_key`), to move through results.",
        "Closing (Escape or the X) clears the query and the filter and returns focus to where it was before opening.",
        "Controlled: the host observes `query()`, reads `filters()` and runs the search (see Search Results).",
    ]),
    Block::Preview(Preview {
        id: "expandable_search-example",
        width: Some(360.),
        code: "bar.child(search_toggle(&search, cx))",
        render: |_, window, cx| {
            window
                .use_keyed_state("search-demo", cx, |window, cx| {
                    Example(ExpandableSearch::new(
                        "demo-search",
                        SearchLabels {
                            search: "Search".into(),
                            close: "Close".into(),
                            filter: "Filter".into(),
                            options: "Search in".into(),
                            clear: "Clear filters".into(),
                        },
                        vec!["People".into(), "Files".into()],
                        320.,
                        6.,
                        window,
                        cx,
                    ))
                })
                .into_any_element()
        },
    }),
];
