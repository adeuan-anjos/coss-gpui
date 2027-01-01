//! TextSelection: a seleção que passa de um texto ao outro. **Não existe no coss ui**
//! (extensão, ver [`super`]).
//!
//! Uma resposta são muitos [`super::StreamingText`], cada um numa linha de uma lista
//! virtual. O navegador seleciona por cima de todos; aqui, quem os junta é um grupo:
//! cada texto diz o lugar dele, e a [`TextSelectionArea`] em volta cuida do ponteiro e
//! do Ctrl+C. Os gestos são os do [`crate::ChatMessageText`].
//!
//! O que está selecionado é guardado pelo lugar do texto e pelo byte, não pela linha:
//! ela pode sair da tela, e o texto dela continua na cópia.

use std::collections::BTreeMap;
use std::ops::{Range, RangeInclusive};
use std::rc::Rc;
use std::time::Instant;

use crate::chat::{COPY_CONTEXT, CopySelection, line_range, word_range};
use crate::kit::base::StyledExt as _;
use crate::kit::{
    AnyElement, App, Bounds, ClipboardItem, CursorStyle, DispatchPhase, ElementId, Entity,
    FocusHandle, Hitbox, HitboxBehavior, InteractiveElement as _, IntoElement, MouseButton,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement, Pixels, Point, RenderOnce,
    SharedString, StyleRefinement, Styled, Subscription, WeakEntity, Window, canvas, div, point,
    px, size,
};

use super::motion::frame_now;
use super::rich_text::RichHandle;

/// Quanto o ponteiro anda até o aperto deixar de ser um clique.
const CLICK_SLOP: f32 = 4.;
/// Um aperto a esta distância de um texto, em cima ou embaixo, ainda é nele: o vão entre
/// dois parágrafos.
const NEAR: f32 = 12.;
/// Entre dois textos, na cópia.
const BETWEEN: &str = "\n\n";
/// Arrastar para fora da lista rola: quantos pixels por segundo para cada pixel de
/// distância, e entre que limites.
const PULL: f32 = 12.;
const PULL_MIN: f32 = 80.;
const PULL_MAX: f32 = 2000.;

/// Um ponto da seleção: o lugar do texto e o byte dentro dele.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
struct Spot {
    order: i64,
    ix: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Unit {
    Letter,
    Word,
    Line,
}

#[derive(Clone, Debug)]
struct Drag {
    unit: Unit,
    /// A palavra ou o parágrafo do aperto: fica sempre selecionado.
    origin: (Spot, Spot),
    start: Point<Pixels>,
    moved: bool,
}

/// Onde um texto está, no quadro que se vê.
struct Place {
    bounds: Bounds<Pixels>,
    clip: Bounds<Pixels>,
    hitbox: Hitbox,
    layout: RichHandle,
}

struct Part {
    text: SharedString,
    /// O texto continua montado.
    mount: WeakEntity<Mount>,
    /// `None` numa linha montada só para ser medida.
    place: Option<Place>,
}

/// Vive enquanto o texto está montado, e refaz a view dele quando a seleção muda.
struct Mount {
    _changed: Subscription,
}

type Source = Rc<dyn Fn(RangeInclusive<i64>, &App) -> Vec<(i64, SharedString)>>;

struct State {
    focus: FocusHandle,
    anchor: Spot,
    head: Spot,
    /// Já houve um aperto num texto: o Shift tem de onde estender.
    started: bool,
    drag: Option<Drag>,
    /// O último aperto virou arraste: o botão embaixo dele não foi clicado.
    dragged: bool,
    /// Um aperto num lugar da área sem texto. Se for um clique, a seleção some; se for
    /// um arraste (a barra de rolagem), não.
    blank: Option<Point<Pixels>>,
    /// Um aperto numa peça de [`TextSelection::keep`].
    kept: Option<Point<Pixels>>,
    pointer: Point<Pixels>,
    pulled: Option<Instant>,
    parts: BTreeMap<i64, Part>,
    source: Option<Source>,
}

impl State {
    fn ends(&self) -> (Spot, Spot) {
        (self.anchor.min(self.head), self.anchor.max(self.head))
    }

    fn is_empty(&self) -> bool {
        self.anchor == self.head
    }

    /// O pedaço selecionado de um texto de `len` bytes.
    fn range(&self, order: i64, len: usize) -> Range<usize> {
        let (from, to) = self.ends();
        if self.is_empty() || order < from.order || order > to.order {
            return 0..0;
        }
        let at = |spot: Spot, other: usize| {
            if spot.order == order {
                spot.ix.min(len)
            } else {
                other
            }
        };
        let start = at(from, 0);
        start..at(to, len).max(start)
    }

    fn clear(&mut self) -> bool {
        let changed = !self.is_empty();
        self.head = self.anchor;
        self.started = false;
        self.drag = None;
        changed
    }

    /// Um texto montado neste quadro.
    fn mount(&mut self, order: i64, text: &SharedString, mount: WeakEntity<Mount>) {
        let used = self.range(order, usize::MAX).end;
        if let Some(part) = self.parts.get_mut(&order) {
            // Outro texto no mesmo lugar (gerar de novo): os bytes já não são os dele.
            let kept = used.min(part.text.len());
            let other = part.text != *text
                && part.text.as_bytes().get(..kept) != text.as_bytes().get(..kept);
            *part = Part {
                text: text.clone(),
                mount,
                place: None,
            };
            if used > 0 && other {
                self.clear();
            }
            return;
        }
        if self.is_empty() && self.parts.len() >= 256 {
            self.parts.retain(|_, part| part.mount.upgrade().is_some());
        }
        self.parts.insert(
            order,
            Part {
                text: text.clone(),
                mount,
                place: None,
            },
        );
    }

    /// Os textos que se veem agora.
    fn seen(&self) -> impl Iterator<Item = (i64, &Part, &Place)> {
        self.parts.iter().filter_map(|(order, part)| {
            let place = part.place.as_ref()?;
            part.mount.upgrade()?;
            Some((*order, part, place))
        })
    }

    /// O texto embaixo do ponteiro, ou encostado nele. `free`: nada cobre a área ali.
    fn under(&self, position: Point<Pixels>, free: bool, window: &Window) -> Option<i64> {
        let mut seen = self.seen();
        let under = seen.find(|(_, _, place)| place.hitbox.is_hovered(window));
        if let Some((order, ..)) = under {
            return Some(order);
        }
        self.seen()
            .filter(|_| free)
            .map(|(order, _, place)| (order, place.bounds.intersect(&place.clip)))
            .filter(|(_, seen)| (seen.left()..=seen.right()).contains(&position.x))
            .map(|(order, seen)| {
                let away = (seen.top() - position.y).max(position.y - seen.bottom());
                (order, f32::from(away))
            })
            .filter(|(_, away)| *away <= NEAR)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(order, _)| order)
    }

    /// Entre as letras mais perto de `position`, e a letra embaixo dele.
    fn spots(&self, order: i64, position: Point<Pixels>) -> Option<(Spot, Spot)> {
        let place = self.parts.get(&order)?.place.as_ref()?;
        // Fora do que se vê, vale a borda.
        let y = position
            .y
            .min(place.clip.bottom() - px(1.))
            .max(place.clip.top());
        let at = point(position.x, y) - place.bounds.origin;
        let layout = place.layout.borrow();
        let spot = |ix| Spot { order, ix };
        Some((
            spot(layout.index_at(at, true)),
            spot(layout.index_at(at, false)),
        ))
    }

    /// A palavra ou o parágrafo em volta de um ponto.
    fn around(&self, spot: Spot, unit: Unit) -> (Spot, Spot) {
        let Some(part) = self.parts.get(&spot.order) else {
            return (spot, spot);
        };
        let line = line_range(&part.text, spot.ix);
        let range = match unit {
            Unit::Letter => spot.ix..spot.ix,
            Unit::Line => line,
            // Só o parágrafo é percorrido, por maior que seja o texto.
            Unit::Word => {
                let word = word_range(&part.text[line.clone()], spot.ix - line.start);
                line.start + word.start..line.start + word.end
            }
        };
        let at = |ix| Spot { ix, ..spot };
        (at(range.start), at(range.end))
    }

    fn press(&mut self, order: i64, event: &MouseDownEvent) {
        let Some((caret, under)) = self.spots(order, event.position) else {
            return;
        };
        let unit = match event.click_count {
            0 | 1 => Unit::Letter,
            2 => Unit::Word,
            _ => Unit::Line,
        };
        let mut origin = (caret, caret);
        if unit != Unit::Letter {
            origin = self.around(under, unit);
            (self.anchor, self.head) = origin;
        } else if event.modifiers.shift && self.started {
            self.head = caret;
        } else {
            (self.anchor, self.head) = origin;
        }
        self.started = true;
        self.dragged = false;
        self.pointer = event.position;
        self.pulled = None;
        self.drag = Some(Drag {
            unit,
            origin,
            start: event.position,
            moved: false,
        });
    }

    /// Leva a ponta da seleção até o ponteiro. Devolve se ela mudou.
    fn follow(&mut self, position: Point<Pixels>) -> bool {
        self.pointer = position;
        let Some(drag) = &mut self.drag else {
            return false;
        };
        let away = position - drag.start;
        drag.moved |= f32::from(away.x).abs() > CLICK_SLOP || f32::from(away.y).abs() > CLICK_SLOP;
        if !drag.moved && drag.unit == Unit::Letter {
            return false;
        }
        let drag = drag.clone();
        // O texto mais perto, na vertical primeiro: entre dois parágrafos não há nenhum.
        let gap =
            |at: Pixels, from: Pixels, to: Pixels| f32::from((from - at).max(at - to).max(px(0.)));
        let near = self
            .seen()
            .map(|(order, _, place)| (order, place.bounds.intersect(&place.clip)))
            .filter(|(_, seen)| seen.size.height > px(0.))
            .map(|(order, seen)| {
                let down = gap(position.y, seen.top(), seen.bottom());
                (order, down, gap(position.x, seen.left(), seen.right()))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1).then(a.2.total_cmp(&b.2)));
        let Some((caret, _)) = near.and_then(|(order, ..)| self.spots(order, position)) else {
            return false;
        };
        let (anchor, head) = if drag.unit == Unit::Letter {
            (self.anchor, caret)
        } else {
            let (from, to) = self.around(caret, drag.unit);
            if caret < drag.origin.0 {
                (drag.origin.1, from)
            } else {
                (drag.origin.0, to.max(drag.origin.1))
            }
        };
        let changed = (anchor, head) != (self.anchor, self.head);
        (self.anchor, self.head) = (anchor, head);
        changed
    }

    fn text(&self, cx: &App) -> Option<SharedString> {
        if self.is_empty() {
            return None;
        }
        let (from, to) = self.ends();
        let orders = from.order..=to.order;
        let mut texts: BTreeMap<i64, SharedString> = match &self.source {
            Some(source) => source(orders.clone(), cx).into_iter().collect(),
            None => BTreeMap::new(),
        };
        for (order, part) in self.parts.range(orders.clone()) {
            texts.insert(*order, part.text.clone());
        }
        let pieces: Vec<&str> = texts
            .range(orders)
            .map(|(order, text)| {
                let range = self.range(*order, text.len());
                let start = text.floor_char_boundary(range.start);
                &text[start..text.floor_char_boundary(range.end)]
            })
            .filter(|piece| !piece.is_empty())
            .collect();
        (!pieces.is_empty()).then(|| pieces.join(BETWEEN).into())
    }
}

/// Uma seleção que passa por vários textos. Barata de clonar; a mesma a cada quadro
/// para o mesmo `id`. Quem a cria é refeito quando ela muda.
///
/// ```ignore
/// let selection = TextSelection::new("answer-selection", window, cx);
/// selection.area().child(conversation) // cada parágrafo: `.selectable(&selection, ordem)`
/// ```
#[derive(Clone)]
pub struct TextSelection(Entity<State>);

impl TextSelection {
    pub fn new(id: impl Into<ElementId>, window: &mut Window, cx: &mut App) -> Self {
        Self(window.use_keyed_state(id, cx, |_, cx| State {
            focus: cx.focus_handle(),
            anchor: Spot::default(),
            head: Spot::default(),
            started: false,
            drag: None,
            dragged: false,
            blank: None,
            kept: None,
            pointer: Point::default(),
            pulled: None,
            parts: BTreeMap::new(),
            source: None,
        }))
    }

    /// O que vai em volta dos textos: cuida do ponteiro e do Ctrl+C. Sem ela, nada se
    /// seleciona.
    pub fn area(&self) -> TextSelectionArea {
        TextSelectionArea {
            selection: self.clone(),
            source: None,
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// O que está selecionado, com uma linha em branco entre dois textos.
    pub fn text(&self, cx: &App) -> Option<SharedString> {
        self.0.read(cx).text(cx)
    }

    /// O menor retângulo com o que se vê da seleção, na janela: ao lado dele o app abre
    /// a barra dele. `None` sem seleção, ou com ela toda fora da vista. Vale para o
    /// último quadro desenhado.
    pub fn bounds(&self, cx: &App) -> Option<Bounds<Pixels>> {
        let state = self.0.read(cx);
        let mut around: Option<Bounds<Pixels>> = None;
        for (order, _, place) in state.seen() {
            let range = state.range(order, usize::MAX);
            if range.is_empty() {
                continue;
            }
            let from = place.clip.top() - place.bounds.top();
            let to = place.clip.bottom() - place.bounds.top();
            for rect in place.layout.borrow().rects(&range, from.into(), to.into()) {
                let rect = Bounds::new(rect.origin + place.bounds.origin, rect.size);
                let rect = rect.intersect(&place.clip);
                if rect.size.width > px(0.) && rect.size.height > px(0.) {
                    around = Some(around.map_or(rect, |all| all.union(&rect)));
                }
            }
        }
        around
    }

    /// O botão do mouse ainda está apertado: espere soltar para abrir uma barra.
    pub fn is_selecting(&self, cx: &App) -> bool {
        self.0.read(cx).drag.is_some()
    }

    pub fn clear(&self, cx: &mut App) {
        self.0.update(cx, |state, cx| {
            if state.clear() {
                cx.notify();
            }
        });
    }

    /// Uma peça em que apertar não desfaz a seleção: a barra "Citar / Copiar".
    pub fn keep(&self, element: impl IntoElement) -> AnyElement {
        let state = self.0.clone();
        div()
            .capture_any_mouse_down(move |event, _, cx| {
                state.update(cx, |state, _| state.kept = Some(event.position));
            })
            .child(element)
            .into_any_element()
    }

    /// Um texto que se monta neste quadro.
    pub(super) fn mount(
        &self,
        id: &ElementId,
        order: i64,
        text: &SharedString,
        window: &mut Window,
        cx: &mut App,
    ) {
        let group = self.0.clone();
        let name = SharedString::from(format!("selection-{}", group.entity_id()));
        let mount = window.use_keyed_state((id.clone(), name), cx, |_, cx| Mount {
            _changed: cx.observe(&group, |_, _, cx| cx.notify()),
        });
        self.0.update(cx, |state, _| {
            state.mount(order, text, mount.downgrade());
        });
    }

    pub(super) fn range(&self, order: i64, len: usize, cx: &App) -> Range<usize> {
        self.0.read(cx).range(order, len)
    }

    /// O aperto que acaba agora foi um arraste, não um clique.
    pub(super) fn was_dragged(&self, cx: &App) -> bool {
        self.0.read(cx).dragged
    }

    /// Onde o texto ficou neste quadro. Com a ponta da seleção nele e o ponteiro fora
    /// da lista, ela rola.
    pub(super) fn place(
        &self,
        order: i64,
        bounds: Bounds<Pixels>,
        hitbox: &Hitbox,
        layout: &RichHandle,
        window: &mut Window,
        cx: &mut App,
    ) {
        let clip = window.content_mask().bounds;
        let now = frame_now(window, cx);
        let pull = self.0.update(cx, |state, _| {
            if let Some(part) = state.parts.get_mut(&order) {
                part.place = Some(Place {
                    bounds,
                    clip,
                    hitbox: hitbox.clone(),
                    layout: layout.clone(),
                });
            }
            let moving = state.drag.as_ref().is_some_and(|drag| drag.moved);
            if !moving || state.head.order != order {
                return None;
            }
            let y = state.pointer.y;
            let beyond = f32::from((y - clip.bottom()).max(px(0.)) + (y - clip.top()).min(px(0.)));
            if beyond == 0. {
                state.pulled = None;
                return None;
            }
            let before = state.pulled.replace(now).unwrap_or(now);
            let time = now.saturating_duration_since(before).as_secs_f32().min(0.1);
            Some((beyond.abs() * PULL).clamp(PULL_MIN, PULL_MAX) * time * beyond.signum())
        });
        let Some(pull) = pull else {
            return;
        };
        if pull != 0. {
            let edge = if pull > 0. { clip.bottom() } else { clip.top() };
            window.request_autoscroll(Bounds::new(
                point(clip.left(), edge + px(pull)),
                size(px(1.), px(0.)),
            ));
        }
        window.request_animation_frame();
    }
}

/// O que vai em volta dos textos de uma [`TextSelection`].
#[derive(IntoElement)]
pub struct TextSelectionArea {
    selection: TextSelection,
    source: Option<Source>,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl TextSelectionArea {
    /// Os textos entre dois lugares, com o lugar de cada um. A cópia já leva todo texto
    /// que passou pela tela; isto é para os que uma seleção alcança sem os mostrar (um
    /// Shift+clique depois de pular pela barra de rolagem).
    pub fn source(
        mut self,
        texts: impl Fn(RangeInclusive<i64>, &App) -> Vec<(i64, SharedString)> + 'static,
    ) -> Self {
        self.source = Some(Rc::new(texts));
        self
    }
}

impl ParentElement for TextSelectionArea {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for TextSelectionArea {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// Os gestos, na janela inteira: a linha em que o arraste começou pode já ter saído
/// da tela. Na captura, para o botão embaixo do ponteiro não os esconder.
fn listen(state: &Entity<State>, area: Hitbox, window: &mut Window) {
    window.on_mouse_event({
        let state = state.clone();
        move |event: &MouseDownEvent, phase, window, cx| {
            if phase != DispatchPhase::Capture || event.button != MouseButton::Left {
                return;
            }
            if let Some(order) = {
                let free = area.is_hovered(window);
                state.read(cx).under(event.position, free, window)
            } {
                state.update(cx, |state, cx| {
                    state.press(order, event);
                    cx.notify();
                });
                return;
            }
            // Depois de todos saberem do aperto: uma peça de `keep` segura a seleção.
            let (state, position) = (state.clone(), event.position);
            let inside = area.bounds.contains(&position);
            cx.defer(move |cx| {
                state.update(cx, |state, cx| {
                    if state.kept.take() == Some(position) {
                        return;
                    }
                    if inside {
                        state.blank = Some(position);
                    } else if state.clear() {
                        cx.notify();
                    }
                });
            });
        }
    });
    window.on_mouse_event({
        let state = state.clone();
        move |event: &MouseMoveEvent, phase, _, cx| {
            if phase != DispatchPhase::Capture || state.read(cx).drag.is_none() {
                return;
            }
            state.update(cx, |state, cx| {
                // O botão foi solto fora da janela.
                if event.pressed_button != Some(MouseButton::Left) {
                    state.drag = None;
                    cx.notify();
                } else if state.follow(event.position) {
                    cx.notify();
                }
            });
        }
    });
    window.on_mouse_event({
        let state = state.clone();
        move |event: &MouseUpEvent, phase, _, cx| {
            if phase != DispatchPhase::Capture || event.button != MouseButton::Left {
                return;
            }
            state.update(cx, |state, cx| {
                if let Some(drag) = state.drag.take() {
                    state.dragged = drag.moved;
                    cx.notify();
                }
                if let Some(start) = state.blank.take() {
                    let away = event.position - start;
                    let still = f32::from(away.x).abs().max(f32::from(away.y).abs()) <= CLICK_SLOP;
                    if still && state.clear() {
                        cx.notify();
                    }
                }
            });
        }
    });
}

impl RenderOnce for TextSelectionArea {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = self.selection.0.clone();
        let source = self.source;
        let focus = state.update(cx, |state, _| {
            state.source = source;
            state.focus.clone()
        });
        let copied = state.clone();
        div()
            .relative()
            .track_focus(&focus)
            .key_context(COPY_CONTEXT)
            .on_action(
                move |_: &CopySelection, _, cx| match copied.read(cx).text(cx) {
                    Some(text) => {
                        cx.write_to_clipboard(ClipboardItem::new_string(text.to_string()));
                    }
                    None => cx.propagate(),
                },
            )
            .refine_style(&self.style)
            .children(self.children)
            .child(
                canvas(
                    |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
                    move |_, area, window, cx| {
                        listen(&state, area, window);
                        let moving = |drag: &Drag| drag.moved;
                        if state.read(cx).drag.as_ref().is_some_and(moving) {
                            window.set_window_cursor_style(CursorStyle::IBeam);
                            // A lista andou com o ponteiro parado: a ponta anda também.
                            let state = state.clone();
                            window.defer(cx, move |_, cx| {
                                state.update(cx, |state, cx| {
                                    if state.follow(state.pointer) {
                                        cx.notify();
                                    }
                                });
                            });
                        }
                    },
                )
                .absolute()
                .inset_0(),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state(focus: FocusHandle, texts: &[(i64, &str)]) -> State {
        let part = |text: &str| Part {
            text: text.to_string().into(),
            mount: WeakEntity::new_invalid(),
            place: None,
        };
        State {
            focus,
            anchor: Spot::default(),
            head: Spot::default(),
            started: true,
            drag: None,
            dragged: false,
            blank: None,
            kept: None,
            pointer: Point::default(),
            pulled: None,
            parts: texts.iter().map(|(at, text)| (*at, part(text))).collect(),
            source: None,
        }
    }

    #[gpui::test]
    fn the_copy_goes_through_the_texts_in_between(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| {
            let mut state = state(cx.focus_handle(), &[(-1, "ação um"), (4, ""), (7, "fim é")]);
            let spot = |order, ix| Spot { order, ix };
            (state.anchor, state.head) = (spot(7, 3), spot(-1, 7));
            // De trás para a frente é a mesma seleção. O texto vazio não deixa buraco.
            assert_eq!(state.text(cx).unwrap(), "um\n\nfim");
            assert_eq!(state.range(4, 0), 0..0);
            assert_eq!(state.range(8, 5), 0..0);
            // Um que nunca apareceu vem do app.
            state.source = Some(Rc::new(|orders, _| {
                assert_eq!(orders, -1..=7);
                vec![(2, "meio".into()), (7, "velho".into())]
            }));
            assert_eq!(state.text(cx).unwrap(), "um\n\nmeio\n\nfim");
        });
    }

    #[gpui::test]
    fn another_text_in_the_same_place_lets_go(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| {
            let mut state = state(cx.focus_handle(), &[(1, "one two")]);
            state.head = Spot { order: 1, ix: 3 };
            state.anchor = Spot { order: 1, ix: 0 };
            // O texto que chega não desfaz a seleção do que já estava ali.
            state.mount(1, &"one two three".into(), WeakEntity::new_invalid());
            assert_eq!(state.text(cx).unwrap(), "one");
            state.mount(1, &"another".into(), WeakEntity::new_invalid());
            assert_eq!(state.text(cx), None);
        });
    }
}
