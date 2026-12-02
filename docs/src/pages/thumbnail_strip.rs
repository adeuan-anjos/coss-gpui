//! Página Thumbnail Strip — extensão do coss-gpui (não existe no coss ui).

use std::cell::Cell;

use coss_gpui::icon::IconName;
use coss_gpui::kit::{AnyElement, Context, IntoElement, Window};
use coss_gpui::{ThumbnailItem, ThumbnailStrip};

use crate::app::DocsApp;
use crate::mock_chat;
use crate::page::{Block, Preview};

thread_local! {
    static FEW: Cell<usize> = const { Cell::new(1) };
    static MANY: Cell<usize> = const { Cell::new(0) };
    /// O exemplo "Remove and add": quantos itens e o escolhido.
    static EDIT: Cell<(usize, usize)> = const { Cell::new((4, 0)) };
}

/// `count` miniaturas: fotos e, a cada quinta, um documento sem imagem.
fn items(count: usize) -> Vec<ThumbnailItem> {
    (0..count)
        .map(|i| {
            let document = i % 5 == 4;
            ThumbnailItem {
                icon: if document {
                    IconName::FileText
                } else {
                    IconName::Image
                },
                name: format!("Item {}", i + 1).into(),
                thumbnail: (!document)
                    .then(|| mock_chat::file_source(format!("photo-{}.png", i % 12))),
            }
        })
        .collect()
}

fn few(_: &DocsApp, _: &mut Window, _: &mut Context<DocsApp>) -> AnyElement {
    ThumbnailStrip::new("thumbnail-strip-few", items(5), FEW.with(Cell::get))
        .on_select(|i, window, _| {
            FEW.with(|s| s.set(i));
            window.refresh();
        })
        .into_any_element()
}

fn many(_: &DocsApp, _: &mut Window, _: &mut Context<DocsApp>) -> AnyElement {
    ThumbnailStrip::new("thumbnail-strip-many", items(40), MANY.with(Cell::get))
        .on_select(|i, window, _| {
            MANY.with(|s| s.set(i));
            window.refresh();
        })
        .into_any_element()
}

/// Tirar o escolhido e acrescentar no fim, como na prévia de envio.
fn editable(_: &DocsApp, _: &mut Window, _: &mut Context<DocsApp>) -> AnyElement {
    let (count, selected) = EDIT.with(Cell::get);
    ThumbnailStrip::new("thumbnail-strip-edit", items(count), selected)
        .on_select(|i, window, _| {
            EDIT.with(|s| s.set((s.get().0, i)));
            window.refresh();
        })
        .on_remove("Remove", |i, window, _| {
            EDIT.with(|s| {
                let count = s.get().0.saturating_sub(1);
                s.set((count, i.min(count.saturating_sub(1))));
            });
            window.refresh();
        })
        .on_add("Add", |window, _| {
            EDIT.with(|s| {
                let count = (s.get().0 + 1).min(40);
                s.set((count, count - 1));
            });
            window.refresh();
        })
        .into_any_element()
}

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Thumbnail Strip",
        description: "Not part of coss ui. A row of thumbnails with the selected one whole and highlighted.",
    },
    Block::Text(
        "A coss-gpui extension: 56 px `object-cover rounded-lg` images (the Avatar image), and the item's Icon on `bg-secondary` when there is no image. The others are at 50% opacity, 80% on hover. When every thumbnail fits, the row is centered. When it does not, it starts and ends at the 16 px margin and scrolls by itself, in 200 ms with the CSS `ease` curve, until the selected one is whole and as close to the middle as the ends allow; a jump longer than the strip lands at once. The mouse wheel also scrolls it, between the two ends.",
    ),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::{ThumbnailItem, ThumbnailStrip};"),
    Block::Code(
        "ThumbnailStrip::new(\"strip\", items, selected).on_select(|index, window, cx| show(index))",
    ),
    Block::H2("Examples"),
    Block::H3("Fits"),
    Block::Preview(Preview {
        id: "thumbnail-strip-few",
        width: None,
        code: "ThumbnailStrip::new(\"strip\", items, selected).on_select(show)",
        render: few,
    }),
    Block::H3("Scrolls"),
    Block::Preview(Preview {
        id: "thumbnail-strip-many",
        width: None,
        code: "ThumbnailStrip::new(\"strip\", forty_items, selected).on_select(show)",
        render: many,
    }),
    Block::H3("Remove and add"),
    Block::Preview(Preview {
        id: "thumbnail-strip-edit",
        width: None,
        code: "ThumbnailStrip::new(\"strip\", items, selected)
    .on_select(show)
    .on_remove(\"Remove\", remove)
    .on_add(\"Add\", pick_more)",
        render: editable,
    }),
    Block::H2("API Reference"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "new",
                "impl Into<ElementId>, Vec<ThumbnailItem>, usize",
                "-",
                "The items and the selected index",
            ],
            &[
                "on_select",
                "Fn(usize, &mut Window, &mut App)",
                "-",
                "A thumbnail was clicked",
            ],
            &[
                "on_remove",
                "impl Into<SharedString>, Fn(usize, &mut Window, &mut App)",
                "-",
                "A round secondary X button on the selected thumbnail, 4 px from its corner, with the label as Tooltip",
            ],
            &[
                "on_add",
                "impl Into<SharedString>, Fn(&mut Window, &mut App)",
                "-",
                "A 56 px outline icon Button with Plus after the last thumbnail, with the label as Tooltip",
            ],
        ],
    },
];
