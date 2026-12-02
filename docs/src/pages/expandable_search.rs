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
        description: "Not part of coss ui. A small Input Group and a checkbox Menu share the title bar with a fixed toggle.",
    },
    Block::H2("Layout rules"),
    Block::Text(
        "The toggle is 28 px wide. The field expands in 200 ms and Escape clears the query and filters.",
    ),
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
