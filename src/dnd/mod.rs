//! Arrastar e soltar — **Não existe no coss ui** (extensão do coss-gpui): o
//! comportamento do dnd kit (dndkit.com, MIT, Claudéric Demers), convertido do
//! código dele (commit `5fb553a`).
//!
//! | dnd kit | Aqui |
//! |---|---|
//! | `DragDropProvider` e o `DragDropManager` | [`DndArea`] e [`Dnd`] |
//! | `useDraggable`, `useDroppable`, `useSortable` | [`Dnd::draggable`], [`Dnd::droppable`], [`Dnd::sortable`] |
//! | `handleRef` | [`Dnd::handle`] |
//! | `DragOverlay`, `feedback` | [`DndItem::overlay`], [`Feedback`] |
//! | `@dnd-kit/collision` | [`CollisionDetector`], [`CollisionPriority`] |
//! | modificadores | [`Modifier`] |
//! | `PointerSensor`, `KeyboardSensor` | [`Activation`]; teclas na alça ou no item |
//! | `AutoScroller` | [`Dnd::scroll_area`], [`AutoScroll`] |
//! | `Accessibility` | [`DndArea::announcements`] |
//! | `move`, `swap` de `@dnd-kit/helpers` | [`SortableGroups`], [`array_move`], [`array_swap`] |
//!
//! O arraste do próprio GPUI (`on_drag`) redesenha a janela inteira, sem
//! cache, a cada movimento do mouse. Este não o usa: avisa só a view da área e
//! as dos itens que mudaram, e procura o alvo uma vez por movimento, com as
//! caixas do último quadro.
//!
//! ```ignore
//! DndArea::new("board", &self.dnd)
//!     .on_over(cx.listener(|this, event, _, cx| {
//!         if this.groups.drag_over(event) { cx.notify() }
//!     }))
//!     .child(items.enumerate().map(|(i, id)| {
//!         self.dnd.sortable(id, "column", i).child(card(id))
//!     }))
//! ```

mod collision;
mod element;
mod sort;
mod state;

pub(crate) use collision::settles;
pub use collision::{
    Collision, CollisionDetector, CollisionInput, CollisionKind, CollisionPriority, Direction,
    Modifier, ModifierInput,
};
pub use element::{DndArea, DndHandle, DndItem, DndScroll};
pub use sort::{SortableGroups, array_move, array_swap};
pub use state::{
    Activation, Announcement, AutoScroll, DEFAULT_ACTIVATION, DROP_DURATION, Dnd, DndEvent, DndId,
    DndInput, DndRef, Feedback, SORT_DURATION,
};
pub(crate) use state::{Node, Take};
