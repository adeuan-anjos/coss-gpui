//! ChatTypingIndicator — `apps/ui/registry/default/chat/chat-typing-indicator.tsx`
//! do coss ui.
//!
//! Entra e sai pela altura e pela opacidade (`height: 0 → auto`,
//! `opacity: 0 → 1`, 0,2 s com `[0.22, 1, 0.36, 1]`) dentro de um
//! `overflow-hidden`; só sai da árvore depois da saída. Por dentro,
//! `role="status" flex items-center gap-2.5`: o balão `flex items-center
//! gap-1 rounded-2xl rounded-es-md bg-muted/72 px-3 py-3.5` com três pontos
//! `size-1.5 rounded-full bg-muted-foreground` e o texto `min-w-0
//! text-muted-foreground text-xs`.
//!
//! Cada ponto repete, em 1,4 s com `easeInOut`, os quadros
//! `translateY 0 → -2 → 0 → 0`, `scale 0.8 → 1.1 → 0.8 → 0.8` e
//! `opacity 0.4 → 1 → 0.4 → 0.4` nos tempos `[0, 0.22, 0.44, 1]`, com
//! 0,16 s de atraso por ponto. A escala de um círculo é o raio dele: o ponto
//! muda de tamanho em volta do centro. O `scale(0.92)` de entrada do balão
//! (`origin-bottom-left`) não existe no GPUI (página "Browser vs GPUI"). Os
//! pontos são `block` (caixas, não texto).

use std::time::{Duration, Instant};

use crate::kit::{
    App, ElementId, InteractiveElement as _, IntoElement, ParentElement, RenderOnce, Role,
    SharedString, StatefulInteractiveElement as _, StyleRefinement, Styled, Window,
    base::MotionReveal, base::StyledExt as _, div, px,
};
use crate::style::Transition;
use crate::theme::{ActiveTheme, radius, with_alpha};

use super::{chat_ease, keyframes, motion_ease_in_out};

/// `duration: 0.2`.
const PRESENCE: Duration = Duration::from_millis(200);
/// `duration: 1.4`.
const CYCLE: f32 = 1.4;
/// `size-1.5`.
const DOT: f32 = 6.; // size-1.5

/// ChatTypingIndicator (`data-slot="chat-typing-indicator"`).
#[derive(IntoElement)]
pub struct ChatTypingIndicator {
    id: ElementId,
    label: SharedString,
    visible: bool,
    style: StyleRefinement,
}

impl ChatTypingIndicator {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            visible: true,
            style: StyleRefinement::default(),
        }
    }

    /// `visible` (padrão `true`): entra e sai animado.
    pub fn visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }
}

/// O `className` vai para a linha de dentro (`pt-4` na conversa).
impl Styled for ChatTypingIndicator {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for ChatTypingIndicator {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let visible = self.visible;
        let now = Instant::now();
        let reduce = cx.reduce_motion();
        let presence = window.use_keyed_state((self.id.clone(), "presence"), cx, move |_, _| {
            // Montado já visível, entra animado (`initial` de altura 0).
            Transition::at(0., PRESENCE, Duration::ZERO, chat_ease)
        });
        let (progress, running) = presence.update(cx, |state, _| {
            state.set(if visible { 1. } else { 0. }, now);
            if reduce {
                *state = Transition::at(
                    if visible { 1. } else { 0. },
                    PRESENCE,
                    Duration::ZERO,
                    chat_ease,
                );
            }
            (state.value(now), state.running(now))
        });
        if running {
            window.request_animation_frame();
        }
        if !visible && !running {
            return div().hidden().into_any_element();
        }

        let color = theme.muted_foreground;
        // O ciclo começa quando os pontos aparecem; o relógio é o das
        // animações em loop ([`crate::clock`]).
        let started = *window
            .use_keyed_state((self.id.clone(), "dots"), cx, |_, _| crate::clock::now())
            .read(cx);
        let cycle = (crate::clock::now() - started).as_secs_f32() / CYCLE;
        if !reduce {
            window.request_animation_frame();
        }
        let dots = (0..3usize).map(|ix| {
            let dot = div().absolute().rounded_full().bg(color);
            div().relative().size(px(DOT)).child(if reduce {
                dot.size(px(DOT))
            } else {
                // O atraso só vale na primeira volta; depois o ciclo se
                // repete igual, então ele vira um deslocamento de fase
                // (antes de começar, o ponto está no repouso).
                let delay = ix as f32 * 0.16 / CYCLE;
                let t = (cycle - delay).rem_euclid(1.);
                let times = [0., 0.22, 0.44, 1.];
                let rise = keyframes(t, &[0., -2., 0., 0.], &times, motion_ease_in_out);
                let scale = keyframes(t, &[0.8, 1.1, 0.8, 0.8], &times, motion_ease_in_out);
                let opacity = keyframes(t, &[0.4, 1., 0.4, 0.4], &times, motion_ease_in_out);
                let size = DOT * scale;
                let inset = (DOT - size) / 2.;
                dot.size(px(size))
                    .left(px(inset))
                    .top(px(inset + rise))
                    .opacity(opacity)
            })
        });
        let row = div()
            .id(ElementId::Name(format!("{}-status", self.id).into()))
            .role(Role::Status)
            .aria_label(self.label.clone())
            .flex()
            .items_center()
            .gap(px(10.))
            .refine_style(&self.style)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .rounded(px(16.)) // rounded-2xl
                    // `rounded-es-md`
                    .rounded_bl(px(radius::MD))
                    .bg(with_alpha(theme.muted, 0.72))
                    .px(px(12.))
                    .py(px(14.))
                    .children(dots),
            )
            .child(
                div()
                    .min_w_0()
                    .text_size(px(12.))
                    .line_height(px(16.))
                    .text_color(theme.muted_foreground)
                    .child(self.label),
            );
        div()
            .w_full()
            .opacity(progress)
            .child(MotionReveal::new(
                (self.id, "reveal"),
                progress,
                row.into_any_element(),
            ))
            .into_any_element()
    }
}
