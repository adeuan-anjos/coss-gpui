//! DictationButton: o microfone de um campo. Começa e para o ditado.
//! **Não existe no coss ui** (extensão, ver [`super`]).
//!
//! A faixa que aparece no compositor enquanto se fala é o
//! [`super::ComposerVoice`]; o texto que chega ao vivo, o
//! [`super::LiveTranscript`].

use std::rc::Rc;

use crate::button::{Button, ButtonSize, ButtonVariant};
use crate::icon::IconName;
use crate::kit::{App, ElementId, IntoElement, RenderOnce, Window, prelude::FluentBuilder as _};

use super::AiText;
use super::voice::VoiceLevel;
use super::voice_wave::{VoiceWave, VoiceWaveKind};

type Handler = Rc<dyn Fn(&mut Window, &mut App)>;

/// Em que pé está o ditado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DictationState {
    #[default]
    Idle,
    Listening,
    /// O som já foi; o texto ainda não chegou.
    Transcribing,
}

/// O botão do microfone, do tamanho dos botões do compositor.
#[derive(IntoElement)]
pub struct DictationButton {
    id: ElementId,
    state: DictationState,
    level: Option<VoiceLevel>,
    disabled: bool,
    on_click: Option<Handler>,
}

impl DictationButton {
    pub fn new(id: impl Into<ElementId>, state: DictationState) -> Self {
        Self {
            id: id.into(),
            state,
            level: None,
            disabled: false,
            on_click: None,
        }
    }

    /// O volume do microfone: ouvindo, o ícone vira a onda dele.
    pub fn level(mut self, level: &VoiceLevel) -> Self {
        self.level = Some(level.clone());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Começar, ou parar, conforme o estado.
    pub fn on_click(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for DictationButton {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let words = AiText::current(cx);
        let id = self.id;
        let listening = self.state == DictationState::Listening;
        let button = Button::new((id.clone(), "button"))
            .size(ButtonSize::Icon)
            .variant(if listening {
                ButtonVariant::Default
            } else {
                ButtonVariant::Ghost
            })
            .disabled(self.disabled)
            .loading(self.state == DictationState::Transcribing)
            .accessibility_label(match self.state {
                DictationState::Idle => words.start_dictation.clone(),
                DictationState::Listening => words.stop_dictation.clone(),
                DictationState::Transcribing => words.transcribing.clone(),
            })
            .map(|this| match (&self.level, listening) {
                (Some(level), true) => this.child(
                    VoiceWave::new((id.clone(), "level"), level)
                        .kind(VoiceWaveKind::Bars(4))
                        .height(16.),
                ),
                (None, true) => this.icon(IconName::AudioLines),
                _ => this.icon(IconName::Mic),
            })
            .when_some(self.on_click, |this, handler| {
                this.on_click(move |_, window, cx| handler(window, cx))
            });
        crate::probe::wrap(
            button,
            move || crate::probe::key(&id, "toggle"),
            "dictation-button",
            Some(self.state as u8 as f32),
            true,
        )
    }
}
