//! A rolagem suave da roda do mouse, sobre as APIs do GPUI oficial.
//!
//! O GPUI pula de uma vez a cada clique da roda. O [`SmoothWheel`] envolve a
//! área com rolagem, deixa o GPUI aplicar o pulo (as regras de eixo e de quem
//! está por cima são as dele), desfaz o pulo antes do quadro seguinte e anima até o
//! destino com a curva do Chrome: 100 px por clique, ease-in-out de 100 a
//! 200 ms, e um clique no meio do caminho continua na velocidade em que estava.
//! O touchpad manda pixels exatos e segue direto, sem animação.
//!
//! A [`ScrollArea`](crate::ScrollArea) já o usa quando o crate compila sem o
//! recurso `gpui-anjos`; com ele, a animação é a do próprio fork.
//
// A curva é portada do `cc/animation/scroll_offset_animation_curve.cc` do
// Chromium: Copyright 2015 The Chromium Authors, BSD-3-Clause (texto em
// `THIRD_PARTY_NOTICES.md`).

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Instant;

use crate::kit::{
    AnyElement, App, Bounds, DispatchPhase, Element, ElementId, GlobalElementId,
    InspectorElementId, IntoElement, LayoutId, ListOffset, ListState, Pixels, Point, ScrollDelta,
    ScrollEvent, ScrollHandle, Window, point, px,
};

/// Uma linha da roda no Chrome para Windows: as três de um clique dão 100 px.
const WHEEL_LINE: f32 = 100. / 3.;
const EASE_IN_OUT: CubicBezier = CubicBezier {
    x1: 0.42,
    y1: 0.,
    x2: 0.58,
    y2: 1.,
};
const EPSILON: f64 = 0.01;

/// A duração, em segundos, de um trecho de `distance` px: 12 quadros de 60 Hz
/// até 120 px, 6 a partir de 480 px (`DurationBehavior::kInverseDelta`).
fn duration(distance: f64) -> f64 {
    (12. - (distance.abs() - 120.) / 60.).clamp(6., 12.) / 60.
}

/// O `cubic-bezier(x1, y1, x2, y2)` do CSS.
#[derive(Clone, Copy, Debug)]
struct CubicBezier {
    x1: f64,
    y1: f64,
    x2: f64,
    y2: f64,
}

impl CubicBezier {
    fn component(p1: f64, p2: f64, s: f64) -> f64 {
        let inv = 1. - s;
        3. * inv * inv * s * p1 + 3. * inv * s * s * p2 + s * s * s
    }

    fn derivative(p1: f64, p2: f64, s: f64) -> f64 {
        let inv = 1. - s;
        3. * inv * inv * p1 + 6. * inv * s * (p2 - p1) + 3. * s * s * (1. - p2)
    }

    /// O parâmetro da curva cujo x é `t`.
    fn solve(&self, t: f64) -> f64 {
        let mut s = t;
        for _ in 0..8 {
            let error = Self::component(self.x1, self.x2, s) - t;
            if error.abs() < 1e-7 {
                return s;
            }
            let slope = Self::derivative(self.x1, self.x2, s);
            if slope.abs() < 1e-6 {
                break;
            }
            s -= error / slope;
        }
        let (mut low, mut high) = (0., 1.);
        s = t;
        for _ in 0..40 {
            let x = Self::component(self.x1, self.x2, s);
            if (x - t).abs() < 1e-7 {
                break;
            }
            if x < t {
                low = s;
            } else {
                high = s;
            }
            s = (low + high) / 2.;
        }
        s
    }

    fn value(&self, t: f64) -> f64 {
        Self::component(self.y1, self.y2, self.solve(t.clamp(0., 1.)))
    }

    /// dy/dx em `t`.
    fn velocity(&self, t: f64) -> f64 {
        let s = self.solve(t.clamp(0., 1.));
        let dx = Self::derivative(self.x1, self.x2, s);
        if dx.abs() < 1e-9 {
            return 0.;
        }
        Self::derivative(self.y1, self.y2, s) / dx
    }
}

/// O caminho de um eixo, em px percorridos desde o começo da animação.
#[derive(Clone, Copy, Debug)]
struct Glide {
    from: f64,
    target: f64,
    start: Instant,
    duration: f64,
    curve: CubicBezier,
}

impl Glide {
    fn new(target: f64, now: Instant) -> Self {
        Self {
            from: 0.,
            target,
            start: now,
            duration: duration(target),
            curve: EASE_IN_OUT,
        }
    }

    fn progress(&self, now: Instant) -> f64 {
        if self.duration <= 0. {
            return 1.;
        }
        (now.saturating_duration_since(self.start).as_secs_f64() / self.duration).min(1.)
    }

    fn position(&self, now: Instant) -> f64 {
        let t = self.progress(now);
        if t >= 1. {
            return self.target;
        }
        self.from + (self.target - self.from) * self.curve.value(t)
    }

    /// Um clique no meio da animação (`UpdateTarget`): segue de onde está, na
    /// velocidade em que está.
    fn retarget(&mut self, target: f64, now: Instant) {
        if (self.target - target).abs() < EPSILON {
            self.target = target;
            return;
        }
        let current = self.position(now);
        let distance = target - current;
        let velocity = if self.duration <= 0. {
            0.
        } else {
            self.curve.velocity(self.progress(now)) * (self.target - self.from) / self.duration
        };
        self.from = current;
        self.target = target;
        self.start = now;
        if distance.abs() < EPSILON {
            self.duration = 0.;
            return;
        }
        // Na velocidade atual, com folga para a freada: o menor dos dois
        // evita que uma rolagem rápida passe do ponto e volte.
        let bound = distance / velocity * 2.5;
        self.duration = if velocity.abs() < EPSILON || bound < 0. {
            duration(distance)
        } else {
            duration(distance).min(bound)
        };
        let slope = (velocity * self.duration / distance).clamp(-1000., 1000.);
        self.curve = CubicBezier {
            y1: EASE_IN_OUT.x1 * slope,
            ..EASE_IN_OUT
        };
    }
}

/// A posição que o [`SmoothWheel`] anima: a de um elemento com rolagem
/// (`ScrollHandle`) ou a de uma `list` (`ListState`).
#[derive(Clone)]
pub enum WheelTarget {
    Handle(ScrollHandle),
    List(ListState),
}

impl From<&ScrollHandle> for WheelTarget {
    fn from(handle: &ScrollHandle) -> Self {
        Self::Handle(handle.clone())
    }
}

impl From<&ListState> for WheelTarget {
    fn from(list: &ListState) -> Self {
        Self::List(list.clone())
    }
}

/// Onde a área está. A lista guarda a linha do alto, que não muda de lugar
/// quando entram linhas acima.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Place {
    Offset(Point<Pixels>),
    Row { at: ListOffset, count: usize },
}

impl Place {
    /// Se é o mesmo lugar, mesmo com linhas que entraram ou saíram da lista.
    fn still(&self, now: &Place) -> bool {
        match (self, now) {
            (
                Self::Row { at, count },
                Self::Row {
                    at: at_now,
                    count: count_now,
                },
            ) => {
                at.offset_in_item == at_now.offset_in_item
                    && (at.item_ix == at_now.item_ix
                        || at.item_ix + count_now == at_now.item_ix + count)
            }
            _ => self == now,
        }
    }
}

/// Para que lados a área ainda rola, em cada eixo: (para trás, para a frente).
pub(crate) struct Room {
    pub x: (bool, bool),
    pub y: (bool, bool),
}

impl WheelTarget {
    /// Rola em `by` (positivo desce), sem animar. Devolve se andou.
    pub(crate) fn nudge(&self, by: Point<Pixels>) -> bool {
        let before = self.place();
        match self {
            Self::Handle(_) => {
                let (at, max) = (self.scrolled(), self.max());
                self.scroll_to(point(
                    (at.x + by.x).max(px(0.)).min(max.x),
                    (at.y + by.y).max(px(0.)).min(max.y),
                ));
            }
            Self::List(list) => crate::scroll_area::scroll_list_by(list, by.y),
        }
        self.place() != before
    }

    pub(crate) fn room(&self) -> Room {
        const EDGE: Pixels = px(0.5);
        let (at, max) = (self.scrolled(), self.max());
        Room {
            x: (at.x > EDGE, at.x < max.x - EDGE),
            y: (at.y > EDGE, at.y < max.y - EDGE),
        }
    }

    fn place(&self) -> Place {
        match self {
            Self::Handle(handle) => Place::Offset(handle.offset()),
            Self::List(list) => Place::Row {
                at: list.logical_scroll_top(),
                count: list.item_count(),
            },
        }
    }

    fn restore(&self, place: Place) {
        match (self, place) {
            (Self::Handle(handle), Place::Offset(offset)) => handle.set_offset(offset),
            (Self::List(list), Place::Row { at, .. }) => list.scroll_to(at),
            _ => {}
        }
    }

    fn max(&self) -> Point<Pixels> {
        match self {
            Self::Handle(handle) => handle.max_offset(),
            Self::List(list) => list.max_offset_for_scrollbar(),
        }
    }

    /// A distância até o começo, dentro dos limites.
    pub(crate) fn scrolled(&self) -> Point<Pixels> {
        let offset = match self {
            Self::Handle(handle) => handle.offset(),
            Self::List(list) => list.scroll_px_offset_for_scrollbar(),
        };
        let max = self.max();
        point(
            (-offset.x).min(max.x).max(px(0.)),
            (-offset.y).min(max.y).max(px(0.)),
        )
    }

    fn scroll_to(&self, scrolled: Point<Pixels>) {
        let offset = point(-scrolled.x, -scrolled.y);
        match self {
            Self::Handle(handle) => handle.set_offset(offset),
            Self::List(list) => list.set_offset_from_scrollbar(offset),
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Axis {
    X,
    Y,
}

fn along(axis: Axis, point: Point<Pixels>) -> f64 {
    f64::from(f32::from(match axis {
        Axis::X => point.x,
        Axis::Y => point.y,
    }))
}

/// Uma animação em curso. Ela anda em passos relativos: linhas medidas ou
/// acrescentadas no meio do caminho não a tiram do lugar.
#[derive(Clone, Copy)]
struct Motion {
    axis: Axis,
    glide: Glide,
    applied: f64,
    /// Onde ela deixou a área; qualquer outra rolagem (barra, teclado,
    /// touchpad, o app) a encerra.
    place: Place,
}

impl Motion {
    fn remaining(&self) -> f64 {
        self.glide.target - self.applied
    }
}

thread_local! {
    /// Se uma área de dentro já ficou com o clique da roda que está sendo
    /// entregue: as de fora não andam junto, como no navegador.
    static TAKEN: Cell<bool> = const { Cell::new(false) };
}

/// Um clique da roda: desfaz o pulo do GPUI e começa ou estende a animação.
/// Devolve se há o que redesenhar.
fn notch(
    target: &WheelTarget,
    motion: &mut Option<Motion>,
    before: Place,
    lines: Point<f32>,
    now: Instant,
) -> bool {
    let after = target.place();
    if after == before {
        // Não era para esta área, ou ela já está no fim.
        return false;
    }
    // Para que lado o GPUI andou: é ele quem decide o eixo.
    let axis = match (before, after) {
        (Place::Offset(before), Place::Offset(after)) if after.y == before.y => Axis::X,
        _ => Axis::Y,
    };
    target.restore(before);
    if TAKEN.get() {
        return false;
    }
    let lines = match axis {
        Axis::X if lines.x != 0. => lines.x,
        Axis::X => lines.y,
        Axis::Y if lines.y != 0. => lines.y,
        Axis::Y => lines.x,
    };
    let running = motion.filter(|motion| motion.axis == axis && motion.place.still(&before));
    let top = along(axis, target.scrolled());
    // O clique soma ao destino da animação, não ao ponto em que ela está.
    let base = top + running.map_or(0., |motion| motion.remaining());
    let goal = (base - f64::from(lines * WHEEL_LINE)).clamp(0., along(axis, target.max()).max(0.));
    if (goal - base).abs() < EPSILON {
        if running.is_some() {
            TAKEN.set(true);
        }
        return false;
    }
    TAKEN.set(true);
    *motion = Some(match running {
        Some(mut motion) => {
            motion.glide.retarget(motion.applied + goal - top, now);
            motion.place = before;
            motion
        }
        None => Motion {
            axis,
            glide: Glide::new(goal - top, now),
            applied: 0.,
            place: before,
        },
    });
    true
}

/// Anda a animação até `now`; devolve se ainda falta.
fn step(target: &WheelTarget, motion: &mut Option<Motion>, now: Instant) -> bool {
    let Some(mut current) = motion.take() else {
        return false;
    };
    if !current.place.still(&target.place()) {
        return false;
    }
    let position = current.glide.position(now);
    let step = position - current.applied;
    current.applied = position;
    let running = current.glide.progress(now) < 1.;
    if step != 0. {
        let mut scrolled = target.scrolled();
        let top = along(current.axis, scrolled);
        let next = (top + step).clamp(0., along(current.axis, target.max()).max(0.));
        if next == top {
            // Encostou no fim antes do previsto.
            return false;
        }
        match current.axis {
            Axis::X => scrolled.x = px(next as f32),
            Axis::Y => scrolled.y = px(next as f32),
        }
        target.scroll_to(scrolled);
    }
    if running {
        current.place = target.place();
        *motion = Some(current);
    }
    running
}

/// A animação da área, guardada de um quadro para o outro.
#[derive(Clone, Default)]
pub struct Running(Rc<RefCell<Option<Motion>>>);

/// Anima a roda do mouse na área com rolagem que envolve, como o Chrome.
///
/// ```ignore
/// SmoothWheel::new("wheel", &handle, div().id("page").overflow_y_scroll().track_scroll(&handle))
/// ```
///
/// O `handle` tem de ser o da própria área. Não muda o layout dela. Um
/// `on_scroll` na própria área não pode chamar `stop_propagation`: o pulo do
/// GPUI ficaria sem ser desfeito. Com `App::reduce_motion`, nada é animado.
pub struct SmoothWheel {
    id: ElementId,
    target: WheelTarget,
    child: AnyElement,
}

impl SmoothWheel {
    pub fn new(
        id: impl Into<ElementId>,
        target: impl Into<WheelTarget>,
        child: impl IntoElement,
    ) -> Self {
        Self {
            id: id.into(),
            target: target.into(),
            child: child.into_any_element(),
        }
    }
}

impl Element for SmoothWheel {
    type RequestLayoutState = ();
    type PrepaintState = Running;

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        (self.child.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let motion = window.with_element_state(
            id.expect("o SmoothWheel tem id"),
            |state: Option<Self::PrepaintState>, _| {
                let state = state.unwrap_or_default();
                (state.clone(), state)
            },
        );
        let now = cx.background_executor().now();
        if step(&self.target, &mut motion.0.borrow_mut(), now) {
            window.request_animation_frame();
        }
        self.child.prepaint(window, cx);
        // O GPUI ajusta a posição aos limites ao dispor o conteúdo.
        if let Some(motion) = motion.0.borrow_mut().as_mut() {
            motion.place = self.target.place();
        }
        motion
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        motion: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        // Registrado antes da área: na descida do evento, corre antes do pulo
        // do GPUI; na subida, depois dele e das áreas de dentro.
        let (target, motion) = (self.target.clone(), motion.clone());
        let view = window.current_view();
        let before = Cell::new(None);
        window.on_mouse_event(move |event: &ScrollEvent, phase, _, cx| {
            let ScrollDelta::Lines(lines) = event.delta else {
                return;
            };
            if cx.reduce_motion() {
                return;
            }
            if phase == DispatchPhase::Capture {
                TAKEN.set(false);
                before.set(Some(target.place()));
            } else if let Some(before) = before.take() {
                let now = cx.background_executor().now();
                if notch(&target, &mut motion.0.borrow_mut(), before, lines, now) {
                    cx.notify(view);
                }
            }
        });
        self.child.paint(window, cx);
    }
}
