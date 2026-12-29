//! Drag and Drop — extensão do coss-gpui: o comportamento do dnd kit para
//! qualquer arranjo (quadro, grade, área de soltar).

use std::cell::RefCell;
use std::rc::Rc;

use coss_gpui::dnd::{CollisionPriority, Modifier, SortableGroups};
use coss_gpui::kit::{
    AnyElement, App, FontWeight, IntoElement, ParentElement as _, SharedString, Styled as _,
    Window, div, prelude::FluentBuilder as _, px,
};
use coss_gpui::{ActiveTheme as _, Dnd, DndArea, DndId, Item, ItemContent, ItemVariant};

use crate::page::{Block, Preview};

#[derive(Clone)]
struct Demo {
    dnd: Dnd,
    groups: Rc<RefCell<SortableGroups>>,
}

fn demo(
    id: &'static str,
    window: &mut Window,
    cx: &mut App,
    build: impl FnOnce() -> SortableGroups,
) -> Demo {
    window
        .use_keyed_state(id, cx, |_, _| Demo {
            dnd: Dnd::new(),
            groups: Rc::new(RefCell::new(build())),
        })
        .read(cx)
        .clone()
}

/// A área com a troca de lugar ligada às listas do exemplo.
fn area(id: &'static str, demo: &Demo) -> DndArea {
    let (over, end) = (demo.groups.clone(), demo.groups.clone());
    DndArea::new(id, &demo.dnd)
        .on_over(move |event, _, _| {
            over.borrow_mut().drag_over(event);
        })
        .on_end(move |event, _, _| {
            if event.canceled {
                end.borrow_mut().cancel(event);
            }
        })
}

fn ids(names: &[&'static str]) -> Vec<DndId> {
    names.iter().map(|name| DndId::from(*name)).collect()
}

/// Id e texto dos cartões do quadro.
const CARDS: &[(&str, &str)] = &[
    ("brief", "Write the brief"),
    ("feedback", "Collect feedback"),
    ("plan", "Plan the week"),
    ("review", "Review the draft"),
];

const BOARD_CODE: &str = r#"DndArea::new("board", &self.dnd)
    .on_over(cx.listener(|this, event, _, cx| {
        if this.columns.drag_over(event) { cx.notify() }
    }))
    .on_end(cx.listener(|this, event, _, cx| {
        if event.canceled { this.columns.cancel(event); cx.notify() }
    }))
    .child(h_flex().children(this.columns.groups().iter().map(|(column, cards)| {
        self.dnd.droppable(column.clone())
            .priority(CollisionPriority::Low)
            .children(cards.iter().enumerate().map(|(i, id)| {
                self.dnd.sortable(id.clone(), column.clone(), i).child(card(id))
            }))
    })))"#;

fn board(window: &mut Window, cx: &mut App) -> AnyElement {
    let demo = demo("dnd-board-state", window, cx, || {
        SortableGroups::new([
            ("To do", ids(&["brief", "feedback", "plan"])),
            ("Doing", ids(&["review"])),
            ("Done", ids(&[])),
        ])
    });
    let theme = cx.theme();
    let columns = demo.groups.borrow().groups().to_vec();
    let columns = columns.into_iter().map(|(column, cards)| {
        let name = SharedString::from(column.to_string());
        demo.dnd
            .droppable(column.clone())
            .priority(CollisionPriority::Low)
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .flex_col()
            .gap(px(8.))
            .p(px(8.))
            .rounded(px(coss_gpui::theme::radius::XL))
            .bg(theme.muted)
            .child(
                div()
                    .px(px(4.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_size(px(14.))
                    .line_height(px(20.))
                    .child(name),
            )
            .children(cards.into_iter().enumerate().map(|(i, id)| {
                let card = CARDS.iter().find(|card| id == card.0.into());
                let title = SharedString::from(card.map_or("", |card| card.1));
                demo.dnd
                    .sortable(id, column.clone(), i)
                    .label(title.clone())
                    .rounded(px(coss_gpui::theme::radius::XL))
                    .child(
                        Item::new("card")
                            .variant(ItemVariant::Outline)
                            .content(ItemContent::new().title(title)),
                    )
            }))
    });
    div()
        .w_full()
        .h(px(280.))
        .child(
            area("dnd-board", &demo).child(div().size_full().flex().gap(px(12.)).children(columns)),
        )
        .into_any_element()
}

const GRID_CODE: &str = r#"DndArea::new("grid", &self.dnd)
    .modifiers([Modifier::Area])
    .on_over(..)
    .child(div().flex().flex_wrap().children(items.iter().enumerate().map(|(i, id)| {
        self.dnd.sortable(id.clone(), "grid", i).child(tile(id))
    })))"#;

fn grid(window: &mut Window, cx: &mut App) -> AnyElement {
    let demo = demo("dnd-grid-state", window, cx, || {
        SortableGroups::new([("grid", (1..=12u64).map(DndId::from).collect::<Vec<_>>())])
    });
    let theme = cx.theme();
    let items = demo.groups.borrow().items(&"grid".into()).to_vec();
    let tiles = items.into_iter().enumerate().map(|(i, id)| {
        let name = SharedString::from(id.to_string());
        demo.dnd
            .sortable(id, "grid", i)
            .size(px(72.))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(coss_gpui::theme::radius::LG))
            .border_1()
            .border_color(theme.border)
            .bg(theme.card)
            .font_weight(FontWeight::MEDIUM)
            .text_size(px(14.))
            .line_height(px(20.))
            .child(name)
    });
    div()
        .w(px(320.))
        .h(px(236.))
        .child(
            area("dnd-grid", &demo)
                .modifiers([Modifier::Area])
                .child(div().flex().flex_wrap().gap(px(10.)).children(tiles)),
        )
        .into_any_element()
}

const DROP_CODE: &str = r#"DndArea::new("files", &self.dnd)
    .on_end(cx.listener(|this, event, _, cx| {
        this.place = event.target.as_ref().map(|target| target.id.clone());
        cx.notify();
    }))
    .child(self.dnd.draggable("file").kind("file").child(file()))
    .child(self.dnd.droppable("folder").accept(["file"]).child("Drop here"))"#;

fn drop_zone(window: &mut Window, cx: &mut App) -> AnyElement {
    let state = window
        .use_keyed_state("dnd-drop-state", cx, |_, _| {
            (Dnd::new(), Rc::new(RefCell::new(false)))
        })
        .read(cx)
        .clone();
    let (dnd, inside) = state;
    let theme = cx.theme();
    let file = || {
        dnd.draggable("file")
            .kind("file")
            .label("Report.pdf")
            .w(px(160.))
            .child(
                Item::new("card")
                    .variant(ItemVariant::Outline)
                    .content(ItemContent::new().title("Report.pdf")),
            )
    };
    let placed = *inside.borrow();
    let over = dnd.is_target(&"folder".into());
    let zone = dnd
        .droppable("folder")
        .accept(["file"])
        .size(px(200.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(coss_gpui::theme::radius::XL))
        .border_1()
        .border_dashed()
        .border_color(if over { theme.ring } else { theme.border })
        .when(over, |this| this.bg(theme.accent))
        .text_size(px(14.))
        .line_height(px(20.))
        .text_color(theme.muted_foreground)
        .map(|this| {
            if placed {
                this.child(file())
            } else {
                this.child("Drop here")
            }
        });
    div()
        .w_full()
        .h(px(200.))
        .child(
            DndArea::new("dnd-drop", &dnd)
                .on_end(move |event, _, _| {
                    if !event.canceled {
                        *inside.borrow_mut() = event.target.is_some();
                    }
                })
                .child(
                    div()
                        .size_full()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(div().w(px(160.)).when(!placed, |this| this.child(file())))
                        .child(zone),
                ),
        )
        .into_any_element()
}

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Drag and Drop",
        description: "Not part of coss ui. Draggable items, drop targets and sortable layouts, converted from dnd kit.",
    },
    Block::Preview(Preview {
        id: "drag_and_drop-board",
        width: Some(560.),
        code: BOARD_CODE,
        render: |_, window, cx| board(window, cx),
    }),
    Block::H2("Usage"),
    Block::Text(
        "Keep one `Dnd` per board, list or window. Wrap everything that takes part in a `DndArea`, and build items and targets from the `Dnd`. For a vertical list with groups, use Sortable List.",
    ),
    Block::Code("use coss_gpui::{Dnd, DndArea, dnd::SortableGroups};"),
    Block::H2("Examples"),
    Block::H3("Grid"),
    Block::Preview(Preview {
        id: "drag_and_drop-grid",
        width: None,
        code: GRID_CODE,
        render: |_, window, cx| grid(window, cx),
    }),
    Block::H3("Drop area"),
    Block::Preview(Preview {
        id: "drag_and_drop-drop",
        width: Some(440.),
        code: DROP_CODE,
        render: |_, window, cx| drop_zone(window, cx),
    }),
    Block::H2("API Reference"),
    Block::Table {
        head: &["dnd kit", "Here"],
        rows: &[
            &[
                "DragDropProvider",
                "DndArea, with on_start, on_move, on_over, on_end and before_start",
            ],
            &[
                "useDraggable, useDroppable, useSortable",
                "Dnd::draggable, Dnd::droppable, Dnd::sortable",
            ],
            &["handleRef", "Dnd::handle"],
            &["DragOverlay, feedback", "DndItem::overlay, Feedback"],
            &[
                "type, accept",
                "DndItem::kind, DndItem::accept, DndItem::accept_with",
            ],
            &[
                "collisionDetector, collisionPriority",
                "CollisionDetector, CollisionPriority",
            ],
            &["activationConstraints", "Activation"],
            &["Restrict to axis, window or element; Snap", "Modifier"],
            &["AutoScroller", "Dnd::scroll_area, AutoScroll"],
            &[
                "move, arrayMove, arraySwap",
                "SortableGroups, array_move, array_swap",
            ],
            &[
                "Accessibility",
                "DndArea::announcements, DndArea::instructions",
            ],
        ],
    },
    Block::H2("Differences from dnd kit"),
    Block::Bullets(&[
        "Two sortable items trade places only once the dragged one would stay under the pointer. dnd kit swaps as soon as the pointer enters a neighbor, and a taller one can flicker.",
        "Only the visible part of a target can be hit, so a row scrolled out of its list does not catch a drop.",
        "Auto-scroll speed is measured in time, not in frames: it is the same at 60 Hz and at 240 Hz.",
        "An item and a target do not share an id: what is both is a `Dnd::sortable`.",
        "Outside a scroll area, auto-scroll keeps the speed of its edge instead of growing with the distance.",
        "Disabling an item, or removing the `DndArea`, while it is being dragged cancels the drag.",
        "A child control does not start a drag when wrapped in `Dnd::no_drag`; dnd kit detects buttons and fields on its own.",
        "What can be dragged shows the open hand, and the drag shows the closed one. Windows has neither: they come with the `gpui-anjos` feature, and the official GPUI shows the link hand there.",
    ]),
    Block::H2("Not ported"),
    Block::Bullets(&[
        "What only exists in a browser: native HTML drag (`DragSensor`), drags across iframes, the style injector and the debug plugin.",
        "Custom plugins and sensors, circular or polygonal shapes, and asynchronous event handlers.",
    ]),
];
