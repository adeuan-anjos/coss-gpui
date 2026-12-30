//! O cabeçalho da [`DataTable`](super::DataTable) — **Não existe no coss ui**
//! (extensão do coss-gpui) — quando ele responde a gestos.
//!
//! | Gesto | Peça |
//! |---|---|
//! | ordenar | o título dos exemplos ordenáveis da Table do coss, um `Button` do `gpui-base` |
//! | mudar de lugar | [`crate::dnd`]; na mão, o título na superfície do Menu |
//! | mudar a largura | 10 px sobre a borda; a linha é a [`Separator`] |
//! | marcar todas | [`Checkbox`] |

use std::collections::HashMap;
use std::ops::Range;

use super::columns::{Align, Place, TableSort};
use super::paint::{Painter, shown};
use super::{Resize, check_all};
use crate::checkbox::Checkbox;
use crate::dnd::{Activation, DndArea, DndId, Feedback, Modifier, SortableGroups};
use crate::icon::{Icon, IconName};
use crate::kit::{
    AnyElement, App, ElementId, FontWeight, InteractiveElement as _, IntoElement, KeyDownEvent,
    MouseButton, MouseDownEvent, ParentElement as _, Pixels, Role, SharedString,
    StatefulInteractiveElement as _, Styled as _, Window, base::StyledExt as _, div,
    prelude::FluentBuilder as _, px,
};
use crate::separator::Separator;
use crate::smooth_wheel::WheelTarget;
use crate::table::{CELL_PADDING, HEAD_HEIGHT, TEXT_SIZE};
use crate::theme::{ActiveTheme, with_alpha};

/// A faixa que pega a borda de uma coluna, metade de cada lado.
const GRIP: f32 = 10.;
/// O passo da largura pelo teclado.
const KEY_STEP: f32 = 10.;
const GROUP: &str = "columns";
/// Quantos títulos fora da vista existem de cada lado, para o Tab chegar a eles.
/// Com milhares de colunas, montar todos em cada quadro a travaria.
const SPARE: usize = 32;

fn dnd_id(column: usize) -> DndId {
    (column as u64).into()
}

impl Painter {
    /// Se o cabeçalho precisa de elementos, ou basta pintar os títulos.
    pub(super) fn has_gestures(&self) -> bool {
        self.options.resizable
            || self.options.reorderable
            || self.columns.iter().any(|column| column.sortable)
    }

    /// Os elementos do cabeçalho: a caixa de todas e, se há gestos, os títulos.
    pub(super) fn header(
        &self,
        places: &[Place],
        left: f32,
        width: Pixels,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<AnyElement> {
        let gestures = self.has_gestures();
        if !gestures && !self.options.selectable {
            return None;
        }
        let titles = gestures.then(|| {
            let seen = shown(places, left, width.into());
            let seen = seen.start.saturating_sub(SPARE)..(seen.end + SPARE).min(places.len());
            // O que está na mão e o que tem o foco existem também longe da vista:
            // sem eles, o gesto e as teclas perderiam o dono.
            let (source, focused) = {
                let state = self.state.read(cx);
                (state.dnd.source(), state.title.take())
            };
            let kept = |place: &Place| {
                focused == Some(place.column)
                    || (source.as_ref()).is_some_and(|source| source.id == dnd_id(place.column))
            };
            let far: Vec<usize> = if source.is_some() || focused.is_some() {
                (0..places.len())
                    .filter(|at| !seen.contains(at) && kept(&places[*at]))
                    .collect()
            } else {
                Vec::new()
            };
            let titles = self.titles(places, seen, &far, left, window, cx);
            self.reveal_title(focused, places, left, window, cx);
            titles
        });
        let head = div()
            .id("head")
            .relative()
            .w(width)
            .h(px(HEAD_HEIGHT))
            .overflow_hidden()
            .children(titles)
            .when(self.options.selectable, |this| {
                this.child(self.check_all_box(left, cx))
            });
        Some(head.into_any_element())
    }

    fn check_all_box(&self, left: f32, cx: &App) -> impl IntoElement + use<> {
        let (len, checked) = {
            let state = self.state.read(cx);
            (state.len, state.checked.len())
        };
        let all = len > 0 && checked == len;
        let (state, handlers) = (self.state.clone(), self.handlers.clone());
        div()
            .absolute()
            .left(px(CELL_PADDING - left))
            // gpui: a do coss, com o texto na linha de base.
            .top(px(11.25))
            .children(crate::probe::here_interactive(
                || format!("{}/all", self.id),
                "data-table-check",
                crate::probe::square(),
                Some(if all { 1. } else { 0. }),
            ))
            .child(
                Checkbox::new("all")
                    .accessibility_label("Select all")
                    .checked(all)
                    .indeterminate(checked > 0 && !all)
                    .disabled(len == 0)
                    .on_change(move |on, window, cx| check_all(&state, &handlers, on, window, cx)),
            )
    }

    /// O Tab chegou a um título: a tabela rola até ele, como o navegador. Os
    /// seguintes passam a existir, e o Tab anda por todos.
    fn reveal_title(
        &self,
        before: Option<usize>,
        places: &[Place],
        left: f32,
        window: &mut Window,
        cx: &App,
    ) {
        let state = self.state.read(cx);
        let now = state.title.get();
        if now == before || !window.last_input_was_keyboard() || state.dnd.is_dragging() {
            return;
        }
        let Some(place) = places.iter().find(|place| Some(place.column) == now) else {
            return;
        };
        let view = f32::from(state.scroll.view().width);
        let to = if place.left < left || place.width > view {
            place.left
        } else if place.right() > left + view {
            place.right() - view
        } else {
            return;
        };
        state.wheel.stop();
        if state.scroll.scroll_to_left(f64::from(to)) {
            window.request_animation_frame();
        }
    }

    /// Os títulos `seen`, em fila, e os `far`, cada um no lugar dele.
    fn titles(
        &self,
        places: &[Place],
        seen: Range<usize>,
        far: &[usize],
        left: f32,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let first = seen.start;
        let far: Vec<AnyElement> = far
            .iter()
            .map(|&at| {
                div()
                    .absolute()
                    .top_0()
                    .left(px(places[at].left - left))
                    .child(self.title(at, &places[at], window, cx))
                    .into_any_element()
            })
            .collect();
        let places = &places[seen];
        let start = places.first().map_or(0., |place| place.left);
        let row = div()
            .absolute()
            .top_0()
            .left(px(start - left))
            .flex()
            .h(px(HEAD_HEIGHT));
        let mut cells = Vec::with_capacity(places.len());
        for (at, place) in places.iter().enumerate() {
            cells.push(self.title(first + at, place, window, cx));
        }
        let row = row.children(cells);
        let grips = self.options.resizable.then(|| {
            places
                .iter()
                .map(|place| self.grip(place, left, cx))
                .collect::<Vec<_>>()
        });
        let titles = div()
            .relative()
            .size_full()
            .child(row)
            .children(far)
            .children(grips.into_iter().flatten());
        if !self.options.reorderable {
            return titles.into_any_element();
        }
        let (dnd, scroll) = {
            let state = self.state.read(cx);
            (state.dnd.clone(), state.scroll.clone())
        };
        let (over, end) = (self.state.clone(), self.state.clone());
        let handlers = self.handlers.clone();
        // A ordem de agora, como o arrastar a entende, e de volta.
        let groups = |order: &[usize]| {
            SortableGroups::new([(
                GROUP,
                order.iter().map(|ix| dnd_id(*ix)).collect::<Vec<_>>(),
            )])
        };
        let order = |groups: &SortableGroups, now: &[usize]| -> Vec<usize> {
            let columns: HashMap<DndId, usize> = now.iter().map(|ix| (dnd_id(*ix), *ix)).collect();
            (groups.items(&GROUP.into()).iter())
                .filter_map(|id| columns.get(id).copied())
                .collect()
        };
        DndArea::new("columns", &dnd)
            .modifiers([Modifier::HorizontalAxis])
            .on_over(move |event, _, cx| {
                over.update(cx, |state, cx| {
                    let mut next = groups(&state.layout.order);
                    if next.drag_over(event) {
                        state.layout.order = order(&next, &state.layout.order);
                        cx.notify();
                    }
                })
            })
            .on_end(move |event, window, cx| {
                let moved = end.update(cx, |state, cx| {
                    let mut now = groups(&state.layout.order);
                    if event.canceled {
                        if now.cancel(event) {
                            state.layout.order = order(&now, &state.layout.order);
                            cx.notify();
                        }
                        return None;
                    }
                    let at = now.position(&event.source.id).map(|(_, at)| at);
                    (at != event.initial_index).then(|| state.layout.clone())
                });
                if let (Some(layout), Some(handler)) = (moved, &handlers.layout) {
                    handler(&layout, window, cx);
                }
            })
            .child(dnd.scroll_area("sides", WheelTarget::Columns(scroll), titles))
            .into_any_element()
    }

    /// Um título, que diz ao estado se tem o foco.
    fn title(&self, at: usize, place: &Place, window: &mut Window, cx: &mut App) -> AnyElement {
        let ix = place.column;
        let focus = window
            .use_keyed_state(("title-focus", ix), cx, |_, cx| {
                cx.focus_handle().tab_stop(false)
            })
            .read(cx)
            .clone();
        if focus.contains_focused(window, cx) {
            self.state.read(cx).title.set(Some(ix));
        }
        div()
            .track_focus(&focus)
            .flex_shrink_0()
            .child(self.title_alone(at, place, cx))
            .into_any_element()
    }

    fn title_alone(&self, at: usize, place: &Place, cx: &mut App) -> AnyElement {
        let theme = *cx.theme();
        let column = &self.columns[place.column];
        let ix = place.column;
        let (sort, dnd) = {
            let state = self.state.read(cx);
            (
                state.sort.filter(|sort| sort.column == ix),
                state.dnd.clone(),
            )
        };
        let title = column.title.clone();
        // `size-4 shrink-0 opacity-80`.
        let chevron = sort.map(|sort| {
            Icon::new(if sort.descending {
                IconName::ChevronDown
            } else {
                IconName::ChevronUp
            })
            .size(16.)
            .color(with_alpha(theme.muted_foreground, 0.8))
        });
        // À direita, o chevron vai antes: o título fica sobre os números.
        let (right, center) = (column.align == Align::Right, column.align == Align::Center);
        let text = div()
            .min_w_0()
            .flex_1()
            .truncate()
            .when(right, |this| this.text_right())
            // Do tamanho do texto, no meio: ver o espaço do outro lado, abaixo.
            .when(center, |this| {
                this.flex_none().flex_shrink(1.).text_center()
            })
            .child(title.clone());
        let content = div()
            .size_full()
            .flex()
            .items_center()
            .px(px(CELL_PADDING))
            .map(|this| {
                if !center {
                    return this
                        .justify_between()
                        .gap(px(8.))
                        .when(right, |this| this.flex_row_reverse())
                        .child(text)
                        .children(chevron);
                }
                // Do outro lado do chevron, o mesmo espaço: o título não sai do
                // meio. Numa coluna estreita, é esse espaço que cede primeiro.
                this.justify_center()
                    .when(chevron.is_some(), |this| {
                        this.child(div().w(px(20.)).min_w_0().flex_shrink(1000.))
                    })
                    .child(text)
                    .children(chevron.map(|icon| div().flex_shrink_0().pl(px(4.)).child(icon)))
            });
        let spoken = match sort {
            Some(sort) if sort.descending => format!("{title}, sorted descending").into(),
            Some(_) => format!("{title}, sorted ascending").into(),
            None => title.clone(),
        };
        let cell = if column.sortable {
            let (state, handlers) = (self.state.clone(), self.handlers.clone());
            let button = crate::kit::base::Button::new("sort")
                .aria_label(spoken)
                .size_full()
                .cursor_pointer()
                .on_click(move |_, window, cx| {
                    let sort = state.update(cx, |state, cx| {
                        state.sort = TableSort::next(state.sort, ix);
                        cx.notify();
                        state.sort
                    });
                    if let Some(handler) = &handlers.sort {
                        handler(sort, window, cx);
                    }
                })
                .child(content)
                .children(crate::probe::here_interactive(
                    || format!("{}/title-{ix}", self.id),
                    "data-table-title",
                    crate::probe::square(),
                    Some(match sort {
                        None => 0.,
                        Some(sort) if sort.descending => 2.,
                        Some(_) => 1.,
                    }),
                ));
            crate::style::focus_visible_shadows(button, crate::style::ring_2_inset(theme.ring))
                .into_any_element()
        } else {
            content.into_any_element()
        };
        let cell = div()
            .size_full()
            .font_weight(FontWeight::MEDIUM)
            .text_size(px(TEXT_SIZE))
            .line_height(px(TEXT_SIZE))
            .text_color(theme.muted_foreground)
            .child(cell);
        // Em volta de quem tem o foco, seja o título, seja o item que se
        // arrasta: Shift com as setas vale nos dois.
        let shell = div()
            .id(ElementId::from(("column", ix)))
            .role(Role::ColumnHeader)
            .aria_label(title.clone())
            .aria_column_index(at + usize::from(self.options.selectable))
            .w(px(place.width))
            .h(px(HEAD_HEIGHT))
            .flex_shrink_0()
            .when(self.options.resizable, |this| {
                let (state, handlers) = (self.state.clone(), self.handlers.clone());
                let (width, least) = (place.width, column.min_width);
                this.on_key_down(move |event: &KeyDownEvent, window, cx| {
                    let by = match event.keystroke.key.as_str() {
                        "left" => -KEY_STEP,
                        "right" => KEY_STEP,
                        _ => return,
                    };
                    if !event.keystroke.modifiers.shift {
                        return;
                    }
                    cx.stop_propagation();
                    let layout = state.update(cx, |state, cx| {
                        state.layout.set_width(ix, Some((width + by).max(least)));
                        cx.notify();
                        state.layout.clone()
                    });
                    if let Some(handler) = &handlers.layout {
                        handler(&layout, window, cx);
                    }
                })
            });
        if !self.options.reorderable {
            // Só redimensionável: nada mais receberia o foco.
            let alone = self.options.resizable && !column.sortable;
            return if alone {
                crate::style::focus_visible_shadows(
                    shell.tab_index(0),
                    crate::style::ring_2_inset(theme.ring),
                )
                .child(cell)
                .into_any_element()
            } else {
                shell.child(cell).into_any_element()
            };
        }
        let item = dnd
            .sortable(dnd_id(ix), GROUP, at)
            .size_full()
            .label(title.clone())
            // Um clique, mesmo demorado, ainda ordena.
            .activation([Activation::Distance {
                value: 5.,
                tolerance: None,
            }])
            // As linhas embaixo vão direto para o lugar novo; o título também.
            .transition(None)
            .feedback(Feedback::Clone(0.5))
            .overlay(move |_, cx| {
                let muted = cx.theme().muted_foreground;
                crate::style::menu_surface(cx.theme())
                    .w_full()
                    .h(px(HEAD_HEIGHT))
                    .items_center()
                    .when(center, |this| this.justify_center())
                    .px(px(CELL_PADDING))
                    .font_medium()
                    .text_size(px(TEXT_SIZE))
                    .text_color(muted)
                    .child(div().min_w_0().truncate().child(title.clone()))
            })
            .child(cell);
        shell.child(item).into_any_element()
    }

    /// A borda direita de uma coluna, que se arrasta.
    fn grip(&self, place: &Place, left: f32, cx: &App) -> AnyElement {
        let theme = cx.theme();
        let ix = place.column;
        let state = self.state.clone();
        let handlers = self.handlers.clone();
        let resizing = state.read(cx).resizing.clone();
        let held = resizing.get().is_some_and(|resize| resize.column == ix);
        let width = place.width;
        let hover = SharedString::from(format!("data-table-grip-{ix}"));
        div()
            .id(ElementId::from(("grip", ix)))
            .group(hover.clone())
            .absolute()
            .top_0()
            .left(px(place.right() - left - GRIP / 2.))
            .w(px(GRIP))
            .h_full()
            .flex()
            .justify_center()
            .cursor_col_resize()
            // Quem está embaixo não vê o ponteiro: nem ordena, nem arrasta.
            .occlude()
            .on_mouse_down(
                MouseButton::Left,
                move |event: &MouseDownEvent, window, cx| {
                    cx.stop_propagation();
                    if event.click_count == 2 {
                        resizing.set(None);
                        let layout = state.update(cx, |state, cx| {
                            state.layout.set_width(ix, None);
                            cx.notify();
                            state.layout.clone()
                        });
                        if let Some(handler) = &handlers.layout {
                            handler(&layout, window, cx);
                        }
                        return;
                    }
                    let focused = window.is_window_active();
                    // As teclas do gesto (Esc) são da tabela.
                    let focus = state.read(cx).focus.clone();
                    focus.focus(window, cx);
                    state.update(cx, |state, cx| {
                        state.resizing.set(Some(Resize {
                            column: ix,
                            pointer: event.position.x.into(),
                            width,
                            before: state.layout.widths.get(ix).copied().flatten(),
                            focused,
                        }));
                        cx.notify();
                    });
                },
            )
            .children(crate::probe::here_interactive(
                || format!("{}/grip-{ix}", self.id),
                "data-table-grip",
                crate::probe::square(),
                Some(width),
            ))
            .child(
                div()
                    .h_full()
                    .flex()
                    .opacity(if held { 1. } else { 0. })
                    .group_hover(hover, |style| style.opacity(1.))
                    .child(Separator::vertical().color(theme.ring)),
            )
            .into_any_element()
    }
}

/// O nome de cada coluna à vista, para o leitor de tela, quando o cabeçalho é
/// só pintado (os elementos dele já falam por si).
pub(super) fn visible_titles<'a>(
    painter: &'a Painter,
    places: &'a [Place],
    left: f32,
    width: f32,
) -> impl Iterator<Item = (usize, &'a Place, SharedString)> {
    let quiet = painter.options.header && !painter.has_gestures();
    let seen = shown(places, left, width);
    places
        .iter()
        .enumerate()
        .take(if quiet { seen.end } else { 0 })
        .skip(seen.start)
        .map(|(at, place)| (at, place, painter.columns[place.column].title.clone()))
}
