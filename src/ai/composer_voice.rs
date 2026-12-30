//! ComposerVoice: a voz dentro do [`crate::Composer`]. A mesma linha em que
//! ficam os botões vira a faixa do ditado, ou a de uma chamada com a conversa.
//! **Não existe no coss ui** (extensão, ver [`super`]).
//!
//! Nada aqui é trocado de uma vez: a onda se abre a partir do microfone, os
//! botões do fim dão lugar uns aos outros no mesmo canto, e a espera é a própria
//! onda, que para e passa a correr em vez de subir. Interrompida no meio, cada
//! passagem volta de onde está.
//!
//! Teclado: com o foco na faixa, Enter conclui o ditado e Esc o cancela.
//!
//! Vai num [`crate::ComposerActionGroup::fill`], que ocupa a linha inteira. O
//! texto ao vivo é o [`crate::Composer::speech`].

use std::rc::Rc;
use std::time::Duration;

use crate::button::{Button, ButtonSize, ButtonVariant};
use crate::chat_media::format_duration;
use crate::icon::IconName;
use crate::kit::{
    AnyElement, App, ElementId, FocusHandle, InteractiveElement as _, IntoElement,
    ParentElement as _, RenderOnce, Role, SharedString, StatefulInteractiveElement as _,
    Styled as _, Window, div, prelude::FluentBuilder as _, px,
};
use crate::style::{Transition, ease, tabular_nums};
use crate::theme::ActiveTheme;

use super::dictation::DictationState;
use super::motion::frame_now;
use super::swap_text::SwapText;
use super::voice::{VoiceLevel, VoiceState};
use super::voice_wave::VoiceWave;
use super::{AgentStatus, AiText, StatusSpinner};

type Handler = Rc<dyn Fn(&mut Window, &mut App)>;

/// Dos botões à onda, e de volta.
const OPEN: Duration = Duration::from_millis(360);
/// Da onda à espera.
const WAIT: Duration = Duration::from_millis(320);

/// O que a linha mostra.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ComposerVoiceMode {
    /// Os botões de sempre.
    #[default]
    Off,
    /// Ditando: o que se diz vai para o rascunho.
    Listening,
    /// O som já foi; falta o texto.
    Transcribing,
    /// Falando com a conversa: o que se diz vira mensagem.
    Call(VoiceState),
}

impl From<DictationState> for ComposerVoiceMode {
    fn from(state: DictationState) -> Self {
        match state {
            DictationState::Idle => Self::Off,
            DictationState::Listening => Self::Listening,
            DictationState::Transcribing => Self::Transcribing,
        }
    }
}

impl From<VoiceState> for ComposerVoiceMode {
    /// Uma chamada encerrada devolve os botões.
    fn from(state: VoiceState) -> Self {
        match state {
            VoiceState::Ended => Self::Off,
            state => Self::Call(state),
        }
    }
}

impl ComposerVoiceMode {
    fn is_busy(self) -> bool {
        matches!(
            self,
            Self::Transcribing | Self::Call(VoiceState::Connecting | VoiceState::Thinking)
        )
    }
}

/// A linha de baixo do compositor, com voz.
#[derive(IntoElement)]
pub struct ComposerVoice {
    id: ElementId,
    mode: ComposerVoiceMode,
    level: VoiceLevel,
    start: Vec<AnyElement>,
    end: Vec<AnyElement>,
    elapsed: Option<Duration>,
    muted: bool,
    waiting: Option<SharedString>,
    on_cancel: Option<Handler>,
    on_done: Option<Handler>,
    on_mute: Option<Handler>,
    on_end: Option<Handler>,
    focus_back: Option<FocusHandle>,
}

impl ComposerVoice {
    pub fn new(
        id: impl Into<ElementId>,
        mode: impl Into<ComposerVoiceMode>,
        level: &VoiceLevel,
    ) -> Self {
        Self {
            id: id.into(),
            mode: mode.into(),
            level: level.clone(),
            start: Vec::new(),
            end: Vec::new(),
            elapsed: None,
            muted: false,
            waiting: None,
            on_cancel: None,
            on_done: None,
            on_mute: None,
            on_end: None,
            focus_back: None,
        }
    }

    /// Um botão do começo da linha, à vista sem voz.
    pub fn start(mut self, element: impl IntoElement) -> Self {
        self.start.push(element.into_any_element());
        self
    }

    /// Um botão do fim da linha, à vista sem voz. O último é o de enviar: o ✓
    /// do ditado nasce no lugar dele.
    pub fn end(mut self, element: impl IntoElement) -> Self {
        self.end.push(element.into_any_element());
        self
    }

    pub fn elapsed(mut self, elapsed: Duration) -> Self {
        self.elapsed = Some(elapsed);
        self
    }

    /// Na chamada: o microfone está desligado.
    pub fn muted(mut self, muted: bool) -> Self {
        self.muted = muted;
        self
    }

    /// O texto da espera (padrão: "Transcribing").
    pub fn waiting(mut self, text: impl Into<SharedString>) -> Self {
        self.waiting = Some(text.into());
        self
    }

    /// Ditado: joga fora o que foi dito.
    pub fn on_cancel(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_cancel = Some(Rc::new(handler));
        self
    }

    /// Ditado: terminou de falar.
    pub fn on_done(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_done = Some(Rc::new(handler));
        self
    }

    /// Para onde o foco vai quando a voz termina, se ele estava na faixa: em geral o
    /// campo ([`crate::ComposerState::focus_handle`]). Quem estava digitando em
    /// outro lugar continua lá.
    pub fn focus_back(mut self, handle: FocusHandle) -> Self {
        self.focus_back = Some(handle);
        self
    }

    /// Chamada: liga ou desliga o microfone.
    pub fn on_mute(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_mute = Some(Rc::new(handler));
        self
    }

    /// Chamada: desliga.
    pub fn on_end(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_end = Some(Rc::new(handler));
        self
    }
}

struct State {
    open: Transition,
    busy: Transition,
    /// O último modo com voz: é ele que se vê enquanto a faixa se fecha.
    mode: ComposerVoiceMode,
    elapsed: Option<Duration>,
    /// O modo do último quadro, também sem voz.
    before: ComposerVoiceMode,
    focus: FocusHandle,
}

/// O pedaço de `t` entre `from` e `to`, de 0 a 1.
fn part(t: f32, from: f32, to: f32) -> f32 {
    ((t - from) / (to - from)).clamp(0., 1.)
}

impl RenderOnce for ComposerVoice {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let now = frame_now(window, cx);
        let words = AiText::current(cx).clone();
        let reduce = cx.reduce_motion();
        let id = self.id;
        let wanted = if self.mode == ComposerVoiceMode::Off {
            0.
        } else {
            1.
        };
        let state = window.use_keyed_state((id.clone(), "voice"), cx, |_, cx| State {
            open: Transition::at(wanted, OPEN, Duration::ZERO, ease),
            busy: Transition::at(0., WAIT, Duration::ZERO, ease),
            mode: self.mode,
            elapsed: self.elapsed,
            before: self.mode,
            focus: cx.focus_handle(),
        });
        // O botão que tinha o foco sai de cena quando a faixa troca de botões. O foco
        // fica nela (com Enter e Esc), e volta ao campo no fim. Numa chamada os
        // botões são os mesmos do começo ao fim, seja de quem for a vez.
        let focus = state.read(cx).focus.clone();
        let before = state.read(cx).before;
        if before != self.mode {
            state.update(cx, |state, _| state.before = self.mode);
            let swapped = std::mem::discriminant(&before) != std::mem::discriminant(&self.mode);
            if swapped && focus.contains_focused(window, cx) {
                let to = match (&self.focus_back, self.mode) {
                    (Some(back), ComposerVoiceMode::Off) => back,
                    _ => &focus,
                };
                window.focus(to, cx);
            }
        }
        let (open, busy, mode, elapsed, moving) = state.update(cx, |state, _| {
            if self.mode != ComposerVoiceMode::Off {
                state.mode = self.mode;
                state.elapsed = self.elapsed;
                let busy = if self.mode.is_busy() { 1. } else { 0. };
                // Uma faixa que ainda não se via já nasce na espera.
                let skip = reduce || state.open.value(now) == 0.;
                state.busy.set_motion(busy, now, skip);
            }
            state.open.set_motion(wanted, now, reduce);
            (
                state.open.value(now),
                state.busy.value(now),
                state.mode,
                state.elapsed,
                state.open.running(now) || state.busy.running(now),
            )
        });
        if moving {
            window.request_animation_frame();
        }

        // Só o modo de agora responde: uma faixa que se fecha ainda mostra os botões
        // dela, mas concluir uma fala cancelada a traria de volta.
        let listening = self.mode == ComposerVoiceMode::Listening;
        let calling = matches!(self.mode, ComposerVoiceMode::Call(_));
        let on_done = self.on_done.filter(|_| listening);
        let on_cancel = self
            .on_cancel
            .filter(|_| listening || self.mode == ComposerVoiceMode::Transcribing);
        let on_mute = self.on_mute.filter(|_| calling);
        let on_end = self.on_end.filter(|_| calling);
        let keys = (on_done.clone(), on_cancel.clone(), focus.clone());

        // Os de sempre saem antes de os outros entrarem no mesmo lugar.
        let rest = 1. - part(open, 0., 0.45);
        let voice = part(open, 0.35, 0.9);
        let row = || div().flex().items_center().gap(px(4.));
        let key = id.clone();
        div()
            .track_focus(&focus)
            .on_key_down(move |event, window, cx| {
                let (done, cancel, focus) = &keys;
                let handler = match event.keystroke.key.as_str() {
                    // Num botão da faixa, o Enter é do botão.
                    "enter" if focus.is_focused(window) => done,
                    "escape" => cancel,
                    _ => return,
                };
                if let Some(handler) = handler {
                    handler(window, cx);
                    cx.stop_propagation();
                }
            })
            .relative()
            .flex_1()
            .min_w_0()
            .h(px(32.))
            .text_size(px(14.))
            .line_height(px(20.))
            .children(crate::probe::here(
                || crate::probe::key(&key, "bar"),
                "composer-voice",
                crate::probe::square(),
                Some(open),
            ))
            .when(rest > 0., |this| {
                this.child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .size_full()
                        .gap(px(8.))
                        .when(rest < 1., |this| this.opacity(rest))
                        .child(row().min_w_0().children(self.start))
                        .child(row().flex_none().children(self.end)),
                )
            })
            .when(open > 0., |this| {
                let call = match mode {
                    ComposerVoiceMode::Call(state) => Some(state),
                    _ => None,
                };
                let button = |part: &'static str,
                              label: SharedString,
                              icon: IconName,
                              variant: ButtonVariant,
                              value: Option<f32>,
                              handler: Option<Handler>| {
                    let key = id.clone();
                    crate::probe::wrap(
                        Button::new((id.clone(), part))
                            .size(ButtonSize::Icon)
                            .variant(variant)
                            .icon(icon)
                            .accessibility_label(label)
                            .when_some(handler, |this, handler| {
                                this.on_click(move |_, window, cx| handler(window, cx))
                            }),
                        move || crate::probe::key(&key, part),
                        "dictation-action",
                        value,
                        true,
                    )
                };
                let left = if call.is_some() {
                    let (label, icon, variant) = if self.muted {
                        (
                            words.unmute.clone(),
                            IconName::MicOff,
                            ButtonVariant::Secondary,
                        )
                    } else {
                        (words.mute.clone(), IconName::Mic, ButtonVariant::Ghost)
                    };
                    let value = if self.muted { 1. } else { 0. };
                    button("mute", label, icon, variant, Some(value), on_mute)
                } else {
                    button(
                        "cancel",
                        words.cancel_dictation.clone(),
                        IconName::X,
                        ButtonVariant::Ghost,
                        None,
                        on_cancel,
                    )
                };
                let right = if call.is_some() {
                    button(
                        "end",
                        words.end_call.clone(),
                        IconName::PhoneOff,
                        ButtonVariant::Destructive,
                        None,
                        on_end,
                    )
                    .into_any_element()
                } else {
                    // O ✓ dá lugar ao giro no mesmo canto.
                    let check = 1. - part(busy, 0., 0.55);
                    let spin = part(busy, 0.45, 1.);
                    div()
                        .relative()
                        .size(px(32.))
                        .when(check > 0., |this| {
                            this.child(div().opacity(check).child(button(
                                "done",
                                words.finish_dictation.clone(),
                                IconName::Check,
                                ButtonVariant::Default,
                                None,
                                on_done,
                            )))
                        })
                        .when(spin > 0., |this| {
                            this.child(
                                div()
                                    .absolute()
                                    .inset_0()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .opacity(spin)
                                    .child(StatusSpinner::new(
                                        (id.clone(), "busy"),
                                        AgentStatus::Running,
                                    )),
                            )
                        })
                        .into_any_element()
                };
                let time = elapsed.map(format_duration);
                let (kind, text) = match call {
                    // Mudo só enquanto é a vez da pessoa.
                    Some(VoiceState::Listening) if self.muted => {
                        ("muted", (words.voice_state)(VoiceState::Muted))
                    }
                    Some(state) => (
                        match state {
                            VoiceState::Connecting => "connecting",
                            VoiceState::Listening => "listening",
                            VoiceState::Thinking => "thinking",
                            VoiceState::Speaking => "speaking",
                            _ => "muted",
                        },
                        (words.voice_state)(state),
                    ),
                    None if mode == ComposerVoiceMode::Transcribing => (
                        "waiting",
                        self.waiting
                            .clone()
                            .unwrap_or_else(|| words.transcribing.clone()),
                    ),
                    None => ("time", time.clone().unwrap_or_default()),
                };
                let status = text.clone();
                let sounds = match mode {
                    ComposerVoiceMode::Listening => true,
                    ComposerVoiceMode::Call(state) => state.has_sound(),
                    _ => false,
                };
                this.child(
                    div()
                        .id(id.clone())
                        .role(Role::Status)
                        // O tempo não: o leitor falaria a cada segundo.
                        .when(kind != "time", |this| this.aria_label(status))
                        .when(kind == "time", |this| {
                            this.aria_label((words.voice_state)(VoiceState::Listening))
                        })
                        .absolute()
                        .inset_0()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(
                            // Entra vindo da esquerda, um tico.
                            div()
                                .relative()
                                .flex_none()
                                .left(px(-6. * (1. - voice)))
                                .opacity(voice)
                                .child(left),
                        )
                        .child(
                            div().flex_1().min_w_0().child(
                                VoiceWave::new((id.clone(), "sound"), &self.level)
                                    .active(sounds && self.mode == mode)
                                    .busy(busy)
                                    .reveal(open),
                            ),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_none()
                                .gap(px(6.))
                                .opacity(voice)
                                .text_color(theme.muted_foreground)
                                .font_features(tabular_nums())
                                .child(SwapText {
                                    id: (id.clone(), "status").into(),
                                    kind,
                                    text,
                                    busy: mode.is_busy(),
                                })
                                .children(time.filter(|_| call.is_some())),
                        )
                        .child(div().flex_none().opacity(voice).child(right)),
                )
            })
    }
}
