//! ThinkingStates: o que o agente está fazendo agora, numa linha viva.
//! **Não existe no coss ui** (extensão, ver [`super`]).
//!
//! Um indicador, o estado com brilho e o tempo. Quando o estado muda, o texto
//! antigo sobe e some enquanto o novo entra por baixo, e a largura acompanha:
//! o tempo ao lado desliza em vez de pular. No fim, o giro vira ✓ e a frase
//! diz quanto levou.

use std::time::{Duration, Instant};

use crate::kit::{
    AnyElement, App, ElementId, InteractiveElement as _, IntoElement, ParentElement as _,
    RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled as _, Window, div,
    prelude::FluentBuilder as _, px,
};
use crate::style::{Transition, ease, tabular_nums};
use crate::theme::{ActiveTheme, with_alpha};

use super::{AgentStatus, AiText, MatrixLoader, MatrixPattern, Shimmer, StatusSpinner};

const TEXT: f32 = 14.;
const LINE: f32 = 20.;
/// A troca de um estado pelo outro.
const SWAP: Duration = Duration::from_millis(260);
/// Quanto o texto anda na troca.
const TRAVEL: f32 = 10.;
/// Cada estado de uma lista fica este tempo.
const INTERVAL: Duration = Duration::from_millis(2600);

/// O desenho antes do texto.
#[derive(Clone, Copy, Debug, Default)]
pub enum ThinkingIndicator {
    #[default]
    Spinner,
    Matrix(MatrixPattern),
    None,
}

/// A linha de estado.
#[derive(IntoElement)]
pub struct ThinkingStates {
    id: ElementId,
    states: Vec<SharedString>,
    interval: Duration,
    indicator: ThinkingIndicator,
    elapsed: bool,
    done: bool,
    done_label: Option<SharedString>,
}

impl ThinkingStates {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            states: Vec::new(),
            interval: INTERVAL,
            indicator: ThinkingIndicator::default(),
            elapsed: true,
            done: false,
            done_label: None,
        }
    }

    /// O estado de agora ("Reading files"), quando o app sabe qual é.
    pub fn state(mut self, state: impl Into<SharedString>) -> Self {
        self.states = vec![state.into()];
        self
    }

    /// Vários estados que se revezam, quando o app não sabe.
    pub fn states(mut self, states: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.states = states.into_iter().map(Into::into).collect();
        self
    }

    /// Quanto cada estado da lista fica (padrão: 2,6 s).
    pub fn interval(mut self, interval: Duration) -> Self {
        self.interval = interval.max(SWAP);
        self
    }

    pub fn indicator(mut self, indicator: ThinkingIndicator) -> Self {
        self.indicator = indicator;
        self
    }

    /// Mostra há quanto tempo começou (padrão: sim).
    pub fn elapsed(mut self, elapsed: bool) -> Self {
        self.elapsed = elapsed;
        self
    }

    /// Terminou: o indicador vira ✓ e o texto, quanto levou.
    pub fn done(mut self, done: bool) -> Self {
        self.done = done;
        self
    }

    /// O texto do fim, no lugar de "Thought for 5 seconds".
    pub fn done_label(mut self, label: impl Into<SharedString>) -> Self {
        self.done_label = Some(label.into());
        self
    }
}

struct State {
    started: Instant,
    /// Quanto levou, quando terminou.
    took: Option<Duration>,
    /// Esta linha já foi vista trabalhando.
    ran: bool,
    current: SharedString,
    previous: Option<SharedString>,
    swap: Transition,
    width: Transition,
}

fn measure(text: &SharedString, window: &Window) -> f32 {
    let run = window.text_style().to_run(text.len());
    let width = window
        .text_system()
        .layout_line(text, px(TEXT), &[run], None)
        .width;
    // Folga para o arredondamento da caixa não cortar a última letra.
    f32::from(width).ceil() + 1.
}

impl RenderOnce for ThinkingStates {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let now = super::motion::frame_now(window, cx);
        let reduce = cx.reduce_motion();
        let done = self.done;
        let first = self
            .states
            .first()
            .cloned()
            .unwrap_or_else(|| AiText::current(cx).thinking.clone());
        let state = {
            let width = measure(&first, window);
            window.use_keyed_state((self.id.clone(), "states"), cx, |_, _| State {
                started: now,
                took: None,
                ran: false,
                current: first.clone(),
                previous: None,
                swap: Transition::at(1., SWAP, Duration::ZERO, ease),
                width: Transition::at(width, SWAP, Duration::ZERO, ease),
            })
        };
        let (elapsed, ran) = state.update(cx, |state, _| {
            let elapsed = if done {
                let took = now.saturating_duration_since(state.started);
                *state.took.get_or_insert(took)
            } else {
                // Voltou a pensar: outro relógio.
                if state.took.take().is_some() {
                    state.started = now;
                }
                state.ran = true;
                now.saturating_duration_since(state.started)
            };
            (elapsed, state.ran)
        });
        let label = if done {
            self.done_label
                .unwrap_or_else(|| (AiText::current(cx).thought_for)(elapsed))
        } else if self.states.len() > 1 {
            let turn = elapsed.as_millis() / self.interval.as_millis();
            self.states[turn as usize % self.states.len()].clone()
        } else {
            first
        };
        let next = measure(&label, window);
        let wanted = label.clone();
        let (current, previous, t, width, moving) = state.update(cx, |state, _| {
            // Um estado que chega no meio da troca espera ela acabar (um quarto de
            // segundo): trocar de novo ali faria o texto do meio saltar.
            if state.current != label && !state.swap.running(now) {
                state.previous = Some(std::mem::replace(&mut state.current, label));
                state.swap = Transition::at(0., SWAP, Duration::ZERO, ease);
                state.swap.set_motion(1., now, reduce);
            }
            let width = if state.current == wanted {
                next
            } else {
                measure(&state.current, window)
            };
            state.width.set_motion(width, now, reduce);
            if reduce {
                state.swap = Transition::at(1., SWAP, Duration::ZERO, ease);
            }
            let swapping = state.swap.running(now);
            if !swapping {
                state.previous = None;
            }
            let moving = swapping || state.width.running(now);
            (
                state.current.clone(),
                state.previous.clone(),
                state.swap.value(now),
                state.width.value(now),
                moving,
            )
        });
        // Trabalhando, quem pede quadros é o brilho do texto. Sem ele (movimento
        // reduzido), só mudam o contador e o estado da vez.
        if moving {
            window.request_animation_frame();
        } else if !done && reduce {
            // Até a próxima mudança: o segundo seguinte ou o próximo estado.
            let until = |period: Duration| {
                let period = period.as_millis().max(1);
                Duration::from_millis((period - elapsed.as_millis() % period) as u64)
            };
            let second = self.elapsed.then(|| until(Duration::from_secs(1)));
            let state = (self.states.len() > 1).then(|| until(self.interval));
            if let Some(after) = second.into_iter().chain(state).min() {
                super::motion::wake_in(&self.id, after, window, cx);
            }
        }

        let color = theme.muted_foreground;
        let status = if done {
            AgentStatus::Complete
        } else {
            AgentStatus::Running
        };
        let spinner =
            || StatusSpinner::new((self.id.clone(), "spinner"), status).into_any_element();
        let indicator: Option<AnyElement> = match self.indicator {
            ThinkingIndicator::None => None,
            ThinkingIndicator::Spinner => Some(spinner()),
            ThinkingIndicator::Matrix(_) if done && ran => Some(
                StatusSpinner::new((self.id.clone(), "spinner"), status)
                    .was_running()
                    .into_any_element(),
            ),
            ThinkingIndicator::Matrix(_) if done => Some(spinner()),
            ThinkingIndicator::Matrix(pattern) => Some(
                MatrixLoader::new()
                    .pattern(pattern)
                    .size(16.)
                    .grid(4)
                    .into_any_element(),
            ),
        };
        let layer = |text: SharedString, y: f32, opacity: f32| {
            div()
                .absolute()
                .left_0()
                .top(px(y))
                .opacity(opacity)
                .whitespace_nowrap()
                .child(Shimmer::new(text).active(!done))
        };
        let key = self.id.clone();
        div()
            .id(self.id)
            .role(Role::Status)
            .aria_label(current.clone())
            .relative()
            .flex()
            .items_center()
            .gap(px(8.))
            .text_size(px(TEXT))
            .line_height(px(LINE))
            .text_color(color)
            .children(crate::probe::here(
                || crate::probe::key(&key, "status"),
                "thinking-status",
                crate::probe::square(),
                Some(if done { 1. } else { 0. }),
            ))
            .children(indicator)
            .child(
                div()
                    .relative()
                    .flex_none()
                    .overflow_hidden()
                    .h(px(LINE))
                    .w(px(width))
                    .when_some(previous, |this, text| {
                        this.child(layer(text, -TRAVEL * t, 1. - t))
                    })
                    .child(layer(current, TRAVEL * (1. - t), t)),
            )
            .when(self.elapsed && !done, |this| {
                this.child(
                    div()
                        .flex_none()
                        .font_features(tabular_nums())
                        .text_color(with_alpha(color, 0.8))
                        .child((AiText::current(cx).elapsed)(elapsed)),
                )
            })
    }
}
