//! Um texto curto que dá lugar a outro no mesmo canto, com a largura
//! deslizando de um ao outro: o que está ao lado não salta.
//! **Não existe no coss ui** (extensão, ver [`super`]).

use std::time::{Duration, Instant};

use crate::kit::{
    App, ElementId, IntoElement, ParentElement as _, RenderOnce, SharedString, Styled as _, Window,
    div, px,
};
use crate::style::{Transition, ease};

use super::Shimmer;
use super::motion::{Glide, frame_now};

const SWAP: Duration = Duration::from_millis(220);

/// `kind` diz quando a troca é animada: os segundos de um relógio mudam o texto,
/// não o tipo.
#[derive(IntoElement)]
pub(super) struct SwapText {
    pub id: ElementId,
    pub kind: &'static str,
    pub text: SharedString,
    pub busy: bool,
}

/// A troca de uma coisa por outra no mesmo lugar: quanto se vê de cada uma.
/// `K` diz qual é qual.
pub(super) struct Swap<K> {
    pub now: K,
    pub old: Option<K>,
    /// Com que opacidade cada um começou.
    entering_from: f32,
    leaving_from: f32,
    shown: Transition,
    length: Duration,
}

impl<K: Copy + PartialEq> Swap<K> {
    /// Já no lugar, sem animar.
    pub(super) fn new(now: K, length: Duration) -> Self {
        Self {
            now,
            old: None,
            entering_from: 1.,
            leaving_from: 0.,
            shown: Transition::at(1., length, Duration::ZERO, ease),
            length,
        }
    }

    /// Anda até `now`.
    pub(super) fn step(&mut self, now: Instant, reduce: bool) {
        self.shown.set_motion(1., now, reduce);
    }

    pub(super) fn moving(&self, now: Instant) -> bool {
        self.shown.running(now)
    }

    /// A opacidade do que entra e do que sai. Primeiro um sai, depois o outro
    /// entra: juntos, eles se embolam.
    pub(super) fn opacities(&self, now: Instant) -> (f32, f32) {
        let (entered, left) = self.progress(now);
        (
            self.entering_from + (1. - self.entering_from) * entered,
            self.leaving_from * (1. - left),
        )
    }

    #[cfg(test)]
    pub(super) fn restart_at(&mut self, now: Instant) {
        self.shown = Transition::at(0., self.length, Duration::ZERO, ease);
        self.shown.set(1., now);
    }

    /// Quanto do caminho cada um já fez: o que entra e o que sai.
    pub(super) fn progress(&self, now: Instant) -> (f32, f32) {
        let t = self.shown.value(now);
        (((t - 0.35) / 0.65).clamp(0., 1.), (t / 0.5).clamp(0., 1.))
    }

    /// Outro no lugar. Trocado no meio, cada um continua da opacidade em que está;
    /// se o que volta é o que saía, ele só dá meia-volta. Devolve se quem estava é
    /// agora o que sai.
    pub(super) fn to(&mut self, next: K, now: Instant) -> bool {
        let (entering, leaving) = self.opacities(now);
        let back = self.old == Some(next);
        self.entering_from = if back { leaving } else { 0. };
        // De três, os dois que mais se veem: o que mal apareceu some primeiro.
        let took = back || entering >= leaving;
        if took {
            self.leaving_from = entering;
            self.old = Some(self.now);
        } else {
            self.leaving_from = leaving;
        }
        self.now = next;
        self.shown = Transition::at(0., self.length, Duration::ZERO, ease);
        took
    }
}

struct State {
    swap: Swap<&'static str>,
    text: SharedString,
    old: SharedString,
    width: Option<Glide>,
}

impl RenderOnce for SwapText {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let now: Instant = frame_now(window, cx);
        let reduce = cx.reduce_motion();
        let style = window.text_style();
        let size = style.font_size.to_pixels(window.rem_size());
        let run = style.to_run(self.text.len());
        let target = f32::from(
            window
                .text_system()
                .shape_line(self.text.clone(), size, &[run], None)
                .width,
        )
        .ceil();
        let state = window.use_keyed_state((self.id, "swap"), cx, |_, _| State {
            swap: Swap::new(self.kind, SWAP),
            text: self.text.clone(),
            old: SharedString::default(),
            width: None,
        });
        let (old, entering, leaving, width, moving) = state.update(cx, |state, _| {
            if state.swap.now != self.kind {
                let text = std::mem::take(&mut state.text);
                if state.swap.to(self.kind, now) {
                    state.old = text;
                }
            }
            state.text = self.text.clone();
            state.swap.step(now, reduce);
            let glide = state.width.get_or_insert(Glide::new(target, now));
            if reduce {
                *glide = Glide::new(target, now);
            }
            let width = glide.toward(target, now);
            let (entering, leaving) = state.swap.opacities(now);
            let moving = state.width.is_some_and(|glide| glide.moving()) || state.swap.moving(now);
            (state.old.clone(), entering, leaving, width, moving)
        });
        if moving {
            window.request_animation_frame();
        }
        let line = window.line_height();
        let layer = |opacity: f32| {
            div()
                .absolute()
                .top_0()
                .right_0()
                .whitespace_nowrap()
                .opacity(opacity)
        };
        div()
            .relative()
            .flex_none()
            .w(px(width))
            .h(line)
            .children((leaving > 0. && !old.is_empty()).then(|| layer(leaving).child(old)))
            .child(if self.busy {
                layer(entering).child(Shimmer::new(self.text))
            } else {
                layer(entering).child(self.text)
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Trocas em qualquer momento, inclusive de volta: nenhum texto pula de
    /// opacidade.
    #[test]
    fn no_text_jumps_however_fast_it_changes() {
        for gap in [10, 40, 70, 110, 160, 300] {
            let start = Instant::now();
            let mut state = Swap::new("a", SWAP);
            let order = ["b", "a", "b", "c", "a", "b"];
            let of = |state: &Swap<&str>, now, name: &str| {
                let (entering, leaving) = state.opacities(now);
                if state.now == name {
                    entering
                } else if state.old == Some(name) {
                    leaving
                } else {
                    0.
                }
            };
            let mut before = [1., 0., 0.];
            for ms in 1..2200u64 {
                let now = start + Duration::from_millis(ms);
                if ms % gap == 0
                    && let Some(kind) = order.get((ms / gap) as usize - 1)
                {
                    state.to(kind, now);
                    // `Transition::at` marca a hora de agora: a do teste é outra.
                    state.shown = Transition::at(0., SWAP, Duration::ZERO, ease);
                    state.shown.set(1., now);
                } else {
                    state.shown.set(1., now);
                }
                for (ix, name) in ["a", "b", "c"].iter().enumerate() {
                    let at = of(&state, now, name);
                    // O terceiro texto só some de vez se já mal se via.
                    let limit = if at == 0. { 0.5 } else { 0.06 };
                    assert!(
                        (at - before[ix]).abs() < limit,
                        "{name} a {gap} ms em {ms}: {} → {at}",
                        before[ix]
                    );
                    before[ix] = at;
                }
            }
            assert_eq!(before, [0., 1., 0.]);
        }
    }
}
