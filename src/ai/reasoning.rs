//! Reasoning: o que o modelo pensa, enquanto pensa.
//! **Não existe no coss ui** (extensão, ver [`super`]).
//!
//! Abre sozinho quando o raciocínio começa, mostra as últimas linhas numa
//! altura fixa (o texto corre dentro dela sem empurrar a conversa) e fecha um
//! segundo depois do fim, resumido em "Thought for 5 seconds". Quem abriu ou
//! fechou à mão manda: dali em diante ele não mexe mais.

use std::time::{Duration, Instant};

use crate::icon::IconName;
use crate::kit::{
    App, ElementId, Hsla, IntoElement, ParentElement as _, RenderOnce, ScrollHandle, SharedString,
    Styled as _, Window, div, prelude::FluentBuilder as _,
};
use crate::scroll_area::ScrollArea;

use super::motion::{follow_end, wake_in};
use super::{AgentStatus, AiText, StreamingText, TraceCollapsible, TraceLine};

/// Entre o fim do raciocínio e o fechar.
const CLOSE_DELAY: Duration = Duration::from_millis(1000);
/// Seis linhas e meia de 22 px: a metade diz que há mais.
const MAX_HEIGHT: f32 = 143.;

/// O raciocínio de uma resposta.
#[derive(IntoElement)]
pub struct Reasoning {
    id: ElementId,
    text: SharedString,
    streaming: bool,
    default_open: bool,
    auto_close: bool,
    duration: Option<Duration>,
    label: Option<SharedString>,
    icon: Option<IconName>,
    max_height: f32,
    surface: Option<Hsla>,
}

impl Reasoning {
    /// `text` é tudo o que chegou até agora.
    pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            text: text.into(),
            streaming: false,
            default_open: false,
            auto_close: true,
            duration: None,
            label: None,
            icon: None,
            max_height: MAX_HEIGHT,
            surface: None,
        }
    }

    /// O modelo ainda está pensando.
    pub fn streaming(mut self, streaming: bool) -> Self {
        self.streaming = streaming;
        self
    }

    /// Um raciocínio já terminado nasce aberto (padrão: fechado).
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// Fecha 1 s depois do fim (padrão: sim).
    pub fn auto_close(mut self, auto_close: bool) -> Self {
        self.auto_close = auto_close;
        self
    }

    /// Quanto levou, para uma conversa reaberta (sem isto, é medido).
    pub fn duration(mut self, duration: Duration) -> Self {
        self.duration = Some(duration);
        self
    }

    /// O título enquanto pensa (padrão: "Thinking").
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Um ícone no lugar do giro que vira ✓.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// A altura máxima do texto, em px (padrão: 143, seis linhas e meia).
    pub fn max_height(mut self, height: f32) -> Self {
        self.max_height = height;
        self
    }

    /// A cor atrás do texto, para o desbotado das bordas (padrão:
    /// `--background`).
    pub fn surface(mut self, color: Hsla) -> Self {
        self.surface = Some(color);
        self
    }
}

#[derive(Default)]
struct State {
    started: Option<Instant>,
    /// Quando acabou e quanto levou.
    ended: Option<(Instant, Duration)>,
    /// O que a pessoa escolheu.
    choice: Option<bool>,
    /// O texto já esteve na tela.
    shown: bool,
    scroll: ScrollHandle,
}

impl State {
    fn update(&mut self, streaming: bool, now: Instant) {
        match (streaming, self.started) {
            (true, None) => {
                self.started = Some(now);
                self.ended = None;
                self.choice = None;
            }
            (false, Some(at)) => {
                self.ended = Some((now, now.saturating_duration_since(at)));
                self.started = None;
            }
            _ => {}
        }
    }

    /// Se está aberto, e se ainda vai fechar sozinho.
    fn open(&self, default_open: bool, auto_close: bool, now: Instant) -> (bool, bool) {
        if let Some(choice) = self.choice {
            return (choice, false);
        }
        if self.started.is_some() {
            return (true, false);
        }
        match self.ended {
            Some((at, _)) if auto_close => {
                let waiting = now.saturating_duration_since(at) < CLOSE_DELAY;
                (waiting, waiting)
            }
            Some(_) => (true, false),
            None => (default_open, false),
        }
    }
}

impl RenderOnce for Reasoning {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let now = super::motion::frame_now(window, cx);
        let state =
            window.use_keyed_state((self.id.clone(), "reasoning"), cx, |_, _| State::default());
        let streaming = self.streaming;
        let (open, waiting, ending, elapsed, scroll) = state.update(cx, |state, _| {
            state.update(streaming, now);
            let (open, waiting) = state.open(self.default_open, self.auto_close, now);
            let elapsed = match state.started {
                Some(at) => Some(now.saturating_duration_since(at)),
                None => state.ended.map(|(_, took)| took),
            };
            let ending = open
                && state
                    .ended
                    .is_some_and(|(at, _)| now.saturating_duration_since(at) < CLOSE_DELAY);
            (open, waiting, ending, elapsed, state.scroll.clone())
        });
        // Pensando, quem pede quadros é o que se mexe (o brilho, o texto); sem
        // nada se mexendo, só o contador muda, uma vez por segundo.
        if waiting || ending {
            window.request_animation_frame();
        } else if streaming && cx.reduce_motion() {
            wake_in(&self.id, Duration::from_secs(1), window, cx);
        }
        // Também logo depois do fim: a última linha ainda desliza.
        if streaming || ending {
            follow_end(&scroll);
        }

        let elapsed = self.duration.or(elapsed);
        let words = AiText::current(cx);
        let title = match elapsed {
            _ if streaming => self.label.unwrap_or_else(|| words.thinking.clone()),
            Some(elapsed) => (words.thought_for)(elapsed),
            None => words.thought_briefly.clone(),
        };
        let line = TraceLine::new((self.id.clone(), "line"), title)
            .slide()
            .status(if streaming {
                AgentStatus::Running
            } else {
                AgentStatus::Complete
            })
            .when_some(self.icon, |this, icon| this.icon(icon))
            .when_some(elapsed.filter(|_| streaming), |this, elapsed| {
                this.description((words.elapsed)(elapsed))
            });
        let body = (!self.text.trim().is_empty()).then(|| {
            ScrollArea::new((self.id.clone(), "scroll"))
                .vertical(true)
                .scrollbar_gutter(true)
                .scroll_fade(true)
                .follows_content()
                .max_height(self.max_height)
                .track_scroll(&scroll)
                .when_some(self.surface, |this, color| this.surface(color))
                .child(div().w_full().child(
                    StreamingText::new((self.id.clone(), "text"), self.text).streaming(streaming),
                ))
        });
        // O raciocínio que começa agora abre o espaço dele deslizando: no primeiro
        // quadro com texto, o painel ainda está fechado.
        let first = body.is_some() && !state.read(cx).shown;
        if first {
            state.update(cx, |state, _| state.shown = true);
        }
        let opening = first && streaming;
        if opening {
            window.request_animation_frame();
        }
        TraceCollapsible::new(self.id, line)
            .open(open && !opening)
            .on_open_change(move |open, _, cx| {
                state.update(cx, |state, cx| {
                    state.choice = Some(open);
                    cx.notify();
                })
            })
            .children(body)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opens_while_thinking_and_closes_a_second_later() {
        let start = Instant::now();
        let at = |ms| start + Duration::from_millis(ms);
        let mut state = State::default();
        assert!(!state.open(false, true, start).0);
        state.update(true, start);
        assert!(state.open(false, true, at(10)).0);
        state.update(false, at(5000));
        assert_eq!(state.ended.unwrap().1, Duration::from_secs(5));
        assert_eq!(state.open(false, true, at(5500)), (true, true));
        assert_eq!(state.open(false, true, at(6000)), (false, false));
        assert_eq!(state.open(false, false, at(9000)), (true, false));
    }

    #[test]
    fn the_person_has_the_last_word() {
        let start = Instant::now();
        let mut state = State::default();
        state.update(true, start);
        state.choice = Some(false);
        assert_eq!(state.open(false, true, start), (false, false));
        state.update(false, start);
        state.choice = Some(true);
        assert_eq!(
            state.open(false, true, start + Duration::from_secs(60)),
            (true, false)
        );
        // Outro raciocínio recomeça do automático.
        state.update(true, start + Duration::from_secs(61));
        assert_eq!(state.choice, None);
    }
}
