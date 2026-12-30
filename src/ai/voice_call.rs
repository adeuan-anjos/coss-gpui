//! VoiceCall: uma chamada de voz com o agente, e VoiceCallBar, a mesma chamada
//! numa linha, para continuar conversando enquanto se faz outra coisa.
//! **Não existe no coss ui** (extensão, ver [`super`]).
//!
//! A chamada não tem fundo: o app a põe num [`crate::Dialog`], num
//! [`crate::Card`] ou na janela inteira.

use std::rc::Rc;
use std::time::Duration;

use crate::button::{Button, ButtonSize, ButtonVariant};
use crate::chat_media::format_duration;
use crate::conversation_row::ConversationRow;
use crate::icon::IconName;
use crate::item::{ItemSize, ItemVariant};
use crate::kit::{
    AnyElement, App, ElementId, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement as _, RenderOnce, Role, SharedString, StatefulInteractiveElement as _,
    Styled as _, Window, div, prelude::FluentBuilder as _, px,
};
use crate::style::tabular_nums;
use crate::theme::ActiveTheme;

use super::voice::{VoiceLevel, VoiceState};
use super::voice_wave::{VoiceWave, VoiceWaveKind};
use super::{AgentBot, AiText, Shimmer, StreamingText, VoiceOrb};

type Handler = Rc<dyn Fn(&mut Window, &mut App)>;

/// Três linhas de legenda.
const CAPTION: f32 = 72.;

/// O estado em palavras, com o tempo ao lado.
fn status(state: VoiceState, elapsed: Option<Duration>, cx: &App) -> impl IntoElement {
    let label = state.label(cx);
    let busy = matches!(state, VoiceState::Connecting | VoiceState::Thinking);
    div()
        .id("status")
        .role(Role::Status)
        .aria_label(label.clone())
        .flex()
        .items_center()
        .gap(px(6.))
        .child(if busy {
            Shimmer::new(label).into_any_element()
        } else {
            label.into_any_element()
        })
        .when_some(elapsed, |this, elapsed| {
            this.child("·").child(
                div()
                    .font_features(tabular_nums())
                    .child(format_duration(elapsed)),
            )
        })
}

fn control(
    id: &ElementId,
    part: &'static str,
    (label, icon): (SharedString, IconName),
    variant: ButtonVariant,
    size: ButtonSize,
    value: Option<f32>,
    handler: Option<Handler>,
) -> AnyElement {
    let key = id.clone();
    crate::probe::wrap(
        Button::new((id.clone(), part))
            .size(size)
            .variant(variant)
            .icon(icon)
            .accessibility_label(label)
            .when_some(handler, |this, handler| {
                this.on_click(move |_, window, cx| handler(window, cx))
            }),
        move || crate::probe::key(&key, part),
        "voice-control",
        value,
        true,
    )
    .into_any_element()
}

fn mute(
    id: &ElementId,
    muted: bool,
    size: ButtonSize,
    handler: Option<Handler>,
    cx: &App,
) -> AnyElement {
    let words = AiText::current(cx);
    let face = if muted {
        (words.unmute.clone(), IconName::MicOff)
    } else {
        (words.mute.clone(), IconName::Mic)
    };
    let variant = if muted {
        ButtonVariant::Secondary
    } else {
        ButtonVariant::Outline
    };
    let value = Some(if muted { 1. } else { 0. });
    control(id, "mute", face, variant, size, value, handler)
}

/// A chamada inteira: o rosto, o nome, o estado, a legenda e os controles.
#[derive(IntoElement)]
pub struct VoiceCall {
    id: ElementId,
    name: SharedString,
    state: VoiceState,
    muted: bool,
    level: Option<VoiceLevel>,
    elapsed: Option<Duration>,
    face: Option<AnyElement>,
    caption: Option<(ElementId, SharedString, bool)>,
    captions: bool,
    controls: Vec<AnyElement>,
    on_mute: Option<Handler>,
    on_end: Option<Handler>,
    on_restart: Option<Handler>,
}

impl VoiceCall {
    pub fn new(id: impl Into<ElementId>, name: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            state: VoiceState::default(),
            muted: false,
            level: None,
            elapsed: None,
            face: None,
            caption: None,
            captions: true,
            controls: Vec::new(),
            on_mute: None,
            on_end: None,
            on_restart: None,
        }
    }

    pub fn state(mut self, state: VoiceState) -> Self {
        self.state = state;
        self
    }

    /// O microfone está desligado, seja quem for que fala agora.
    pub fn muted(mut self, muted: bool) -> Self {
        self.muted = muted;
        self
    }

    /// O volume de quem fala agora.
    pub fn level(mut self, level: &VoiceLevel) -> Self {
        self.level = Some(level.clone());
        self
    }

    pub fn elapsed(mut self, elapsed: Duration) -> Self {
        self.elapsed = Some(elapsed);
        self
    }

    /// O que fica no alto (padrão: um [`VoiceOrb`] com um [`AgentBot`] dentro).
    pub fn face(mut self, face: impl IntoElement) -> Self {
        self.face = Some(face.into_any_element());
        self
    }

    /// O que se diz agora. `turn` muda a cada vez que alguém começa a falar;
    /// `live` enquanto ainda chegam palavras.
    pub fn caption(
        mut self,
        turn: impl Into<ElementId>,
        text: impl Into<SharedString>,
        live: bool,
    ) -> Self {
        self.caption = Some((turn.into(), text.into(), live));
        self
    }

    /// Guarda o lugar da legenda (padrão). Sem isto, ela não aparece.
    pub fn show_captions(mut self, show: bool) -> Self {
        self.captions = show;
        self
    }

    /// Mais um controle, entre o microfone e o desligar.
    pub fn control(mut self, control: impl IntoElement) -> Self {
        self.controls.push(control.into_any_element());
        self
    }

    pub fn on_mute(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_mute = Some(Rc::new(handler));
        self
    }

    pub fn on_end(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_end = Some(Rc::new(handler));
        self
    }

    /// Encerrada, oferece ligar de novo.
    pub fn on_restart(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_restart = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for VoiceCall {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let (id, state) = (self.id, self.state);
        let level = self.level.unwrap_or_default();
        let face = self.face.unwrap_or_else(|| {
            VoiceOrb::new((id.clone(), "orb"), state)
                .level(&level)
                .size(200.)
                .child(
                    AgentBot::new((id.clone(), "bot"))
                        .mood(state)
                        .level(&level)
                        .size(132.),
                )
                .into_any_element()
        });
        let ended = state == VoiceState::Ended;
        let controls = div()
            .flex()
            .items_center()
            .justify_center()
            .gap(px(12.))
            .h(px(40.))
            .map(|this| {
                if ended {
                    return this.when_some(self.on_restart, |this, handler| {
                        let key = id.clone();
                        this.child(crate::probe::wrap(
                            Button::new((id.clone(), "restart"))
                                .variant(ButtonVariant::Outline)
                                .size(ButtonSize::Lg)
                                .icon(IconName::Phone)
                                .label(AiText::current(cx).call_again.clone())
                                .on_click(move |_, window, cx| handler(window, cx)),
                            move || crate::probe::key(&key, "restart"),
                            "voice-control",
                            None,
                            true,
                        ))
                    });
                }
                this.child(mute(
                    &id,
                    self.muted || state == VoiceState::Muted,
                    ButtonSize::IconXl,
                    self.on_mute,
                    cx,
                ))
                .children(self.controls)
                .child(control(
                    &id,
                    "end",
                    (AiText::current(cx).end_call.clone(), IconName::PhoneOff),
                    ButtonVariant::Destructive,
                    ButtonSize::IconXl,
                    None,
                    self.on_end,
                ))
            });
        // Com o id: duas chamadas na mesma tela não dividem a legenda.
        div()
            .id(id)
            .flex()
            .flex_col()
            .items_center()
            .w_full()
            .min_w_0()
            .gap(px(20.))
            .text_size(px(14.))
            .line_height(px(20.))
            .child(face)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(4.))
                    .child(
                        div()
                            .text_size(px(18.))
                            .line_height(px(28.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(self.name),
                    )
                    .child(div().text_color(theme.muted_foreground).child(status(
                        state,
                        self.elapsed,
                        cx,
                    ))),
            )
            .when(self.captions, |this| {
                // A altura não muda com o texto: os botões não saem do lugar. O que
                // passa de três linhas sai por cima. Alinhada à esquerda, como toda
                // legenda ao vivo: no meio, cada palavra empurraria a linha.
                this.child(
                    div()
                        .flex()
                        .flex_col()
                        .justify_end()
                        .w_full()
                        .max_w(px(360.))
                        .h(px(CAPTION))
                        .overflow_hidden()
                        .text_size(px(16.))
                        .line_height(px(24.))
                        .when_some(self.caption, |this, (turn, text, live)| {
                            this.child(
                                div()
                                    .flex_none()
                                    .w_full()
                                    .child(StreamingText::new(turn, text).streaming(live)),
                            )
                        }),
                )
            })
            .child(controls)
    }
}

/// A chamada numa linha.
#[derive(IntoElement)]
pub struct VoiceCallBar {
    id: ElementId,
    name: SharedString,
    state: VoiceState,
    muted: bool,
    level: VoiceLevel,
    elapsed: Option<Duration>,
    face: Option<AnyElement>,
    on_mute: Option<Handler>,
    on_end: Option<Handler>,
    on_restart: Option<Handler>,
}

impl VoiceCallBar {
    pub fn new(
        id: impl Into<ElementId>,
        name: impl Into<SharedString>,
        level: &VoiceLevel,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            state: VoiceState::default(),
            muted: false,
            level: level.clone(),
            elapsed: None,
            face: None,
            on_mute: None,
            on_end: None,
            on_restart: None,
        }
    }

    pub fn state(mut self, state: VoiceState) -> Self {
        self.state = state;
        self
    }

    /// O microfone está desligado, seja quem for que fala agora.
    pub fn muted(mut self, muted: bool) -> Self {
        self.muted = muted;
        self
    }

    pub fn elapsed(mut self, elapsed: Duration) -> Self {
        self.elapsed = Some(elapsed);
        self
    }

    /// O que fica à esquerda (padrão: um [`AgentBot`] de 40 px).
    pub fn face(mut self, face: impl IntoElement) -> Self {
        self.face = Some(face.into_any_element());
        self
    }

    pub fn on_mute(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_mute = Some(Rc::new(handler));
        self
    }

    pub fn on_end(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_end = Some(Rc::new(handler));
        self
    }

    /// Encerrada, oferece ligar de novo.
    pub fn on_restart(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_restart = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for VoiceCallBar {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let (id, state) = (self.id, self.state);
        let face = self.face.unwrap_or_else(|| {
            AgentBot::new((id.clone(), "bot"))
                .mood(state)
                .level(&self.level)
                .size(40.)
                .into_any_element()
        });
        let row = ConversationRow::new(id.clone(), self.name)
            .preview(status(state, self.elapsed, cx))
            .item(face, cx.theme().muted_foreground)
            .variant(ItemVariant::Outline)
            .size(ItemSize::Sm);
        if state == VoiceState::Ended {
            return match self.on_restart {
                Some(handler) => row.action(control(
                    &id,
                    "restart",
                    (AiText::current(cx).call_again.clone(), IconName::Phone),
                    ButtonVariant::Outline,
                    ButtonSize::Icon,
                    None,
                    Some(handler),
                )),
                None => row,
            };
        }
        row.action(
            VoiceWave::new((id.clone(), "wave"), &self.level)
                .kind(VoiceWaveKind::Bars(5))
                .height(20.)
                .active(state.has_sound()),
        )
        .action(mute(
            &id,
            self.muted || state == VoiceState::Muted,
            ButtonSize::Icon,
            self.on_mute,
            cx,
        ))
        .action(control(
            &id,
            "end",
            (AiText::current(cx).end_call.clone(), IconName::PhoneOff),
            ButtonVariant::Destructive,
            ButtonSize::Icon,
            None,
            self.on_end,
        ))
    }
}
