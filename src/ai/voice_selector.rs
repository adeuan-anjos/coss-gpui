//! VoiceSelector: a voz do agente, com um botão de ouvir em cada uma; e
//! MicSelector: por qual microfone falar.
//! **Não existe no coss ui** (extensão, ver [`super`]). A lista é o
//! [`crate::ItemGroup`] com a [`crate::ConversationRow`]; o microfone, o [`crate::Menu`].

use std::rc::Rc;

use crate::button::{Button, ButtonSize, ButtonVariant};
use crate::conversation_row::ConversationRow;
use crate::icon::{Icon, IconName};
use crate::item::{ItemGroup, ItemSize, ItemVariant};
use crate::kit::{
    AnyElement, App, ElementId, Hsla, IntoElement, ParentElement as _, RenderOnce, SharedString,
    Styled as _, Window, div, prelude::FluentBuilder as _, px,
};
use crate::menu::{Menu, MenuRadioGroup, MenuRadioItem};
use crate::popup::{Align, Side};
use crate::theme::ActiveTheme;

use super::{AgentBot, AiText, BotMood, BotShape};

type OnValue = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// Uma voz.
pub struct VoiceOption {
    value: SharedString,
    name: SharedString,
    description: Option<SharedString>,
    shape: BotShape,
    color: Option<Hsla>,
    face: Option<AnyElement>,
}

impl VoiceOption {
    pub fn new(value: impl Into<SharedString>, name: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            name: name.into(),
            description: None,
            shape: BotShape::default(),
            color: None,
            face: None,
        }
    }

    /// Como ela soa: "Warm and calm".
    pub fn description(mut self, text: impl Into<SharedString>) -> Self {
        self.description = Some(text.into());
        self
    }

    /// A forma e a cor do [`AgentBot`] desta voz.
    pub fn look(mut self, shape: BotShape, color: Hsla) -> Self {
        self.shape = shape;
        self.color = Some(color);
        self
    }

    /// Outro rosto no lugar do [`AgentBot`].
    pub fn face(mut self, face: impl IntoElement) -> Self {
        self.face = Some(face.into_any_element());
        self
    }
}

/// A lista de vozes.
#[derive(IntoElement)]
pub struct VoiceSelector {
    id: ElementId,
    voices: Vec<VoiceOption>,
    value: Option<SharedString>,
    playing: Option<SharedString>,
    on_change: Option<OnValue>,
    on_preview: Option<OnValue>,
}

impl VoiceSelector {
    pub fn new(id: impl Into<ElementId>, voices: impl IntoIterator<Item = VoiceOption>) -> Self {
        Self {
            id: id.into(),
            voices: voices.into_iter().collect(),
            value: None,
            playing: None,
            on_change: None,
            on_preview: None,
        }
    }

    /// A voz em uso.
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// A voz que toca agora: o rosto dela fala, e o botão a para.
    pub fn playing(mut self, value: Option<SharedString>) -> Self {
        self.playing = value;
        self
    }

    pub fn on_change(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Ouvir uma amostra, ou parar a que toca.
    pub fn on_preview(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_preview = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for VoiceSelector {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id;
        let part = |value: &SharedString, name: &str| {
            ElementId::from((id.clone(), SharedString::from(format!("{value}-{name}"))))
        };
        let mut group = ItemGroup::new((id.clone(), "voices")).gap(8.);
        for voice in self.voices {
            let playing = self.playing.as_ref() == Some(&voice.value);
            let selected = self.value.as_ref() == Some(&voice.value);
            let face = voice.face.unwrap_or_else(|| {
                AgentBot::new(part(&voice.value, "face"))
                    .shape(voice.shape)
                    .mood(if playing {
                        BotMood::Speaking
                    } else {
                        BotMood::Idle
                    })
                    // Uma lista não fica toda se mexendo: só a que fala.
                    .animated(playing)
                    .size(36.)
                    .when_some(voice.color, AgentBot::color)
                    .into_any_element()
            });
            let mut line = ConversationRow::new(part(&voice.value, "voice"), voice.name.clone());
            if let Some(text) = voice.description {
                line = line.preview(text);
            }
            let mut item = line
                .item(face, cx.theme().muted_foreground)
                .variant(ItemVariant::Outline)
                .size(ItemSize::Sm)
                .choice(selected, false)
                .accessibility_label(voice.name.clone());
            // O lugar do ✓ existe em todas: escolher não anda com o botão.
            item = item.action(
                div()
                    .relative()
                    .size(px(16.))
                    .children(crate::probe::here(
                        || format!("{id}-{}/chosen", voice.value),
                        "voice-chosen",
                        crate::probe::square(),
                        Some(if selected { 1. } else { 0. }),
                    ))
                    .when(selected, |this| this.child(Icon::new(IconName::Check))),
            );
            if let Some(on_preview) = &self.on_preview {
                let (on_preview, value) = (on_preview.clone(), voice.value.clone());
                let key = part(&voice.value, "preview");
                let label = if playing {
                    (AiText::current(cx).voice_stop)(&voice.name)
                } else {
                    (AiText::current(cx).voice_listen)(&voice.name)
                };
                item = item.action_control(crate::probe::wrap(
                    Button::new(key.clone())
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::IconSm)
                        .icon(if playing {
                            IconName::Pause
                        } else {
                            IconName::Play
                        })
                        .accessibility_label(label)
                        .on_click(move |_, window, cx| on_preview(&value, window, cx)),
                    move || crate::probe::key(&key, "button"),
                    "voice-preview",
                    Some(if playing { 1. } else { 0. }),
                    true,
                ));
            }
            if let Some(on_change) = &self.on_change {
                let (on_change, value) = (on_change.clone(), voice.value.clone());
                item = item.on_click(move |_, window, cx| on_change(&value, window, cx));
            }
            group = group.item(item);
        }
        group
    }
}

/// O microfone em uso, num botão com a lista dos outros.
#[derive(IntoElement)]
pub struct MicSelector {
    id: ElementId,
    value: SharedString,
    devices: Vec<(SharedString, SharedString)>,
    side: Side,
    on_change: Option<OnValue>,
}

impl MicSelector {
    /// `value` é o microfone em uso.
    pub fn new(id: impl Into<ElementId>, value: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            value: value.into(),
            devices: Vec::new(),
            side: Side::Bottom,
            on_change: None,
        }
    }

    /// Mais um microfone: o identificador e o nome.
    pub fn device(mut self, value: impl Into<SharedString>, name: impl Into<SharedString>) -> Self {
        self.devices.push((value.into(), name.into()));
        self
    }

    pub fn side(mut self, side: Side) -> Self {
        self.side = side;
        self
    }

    pub fn on_change(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for MicSelector {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let words = AiText::current(cx);
        let name = self
            .devices
            .iter()
            .find(|(value, _)| *value == self.value)
            .map_or_else(|| words.no_microphone.clone(), |(_, name)| name.clone());
        let trigger = Button::new((self.id.clone(), "trigger"))
            .variant(ButtonVariant::Outline)
            .disabled(self.devices.is_empty())
            .icon(IconName::Mic)
            .label(name)
            .icon_sized(IconName::ChevronDown, 14.);
        let on_change = self.on_change;
        let group = MenuRadioGroup::new()
            .value(self.value)
            .close_on_click(true)
            .on_change(move |value, window, cx| {
                if let Some(on_change) = &on_change {
                    on_change(value, window, cx);
                }
            });
        Menu::new(self.id, trigger)
            .side(self.side)
            .align(Align::Start)
            .label(words.microphone.clone())
            .radio_group(
                self.devices
                    .into_iter()
                    .fold(group, |group, (value, name)| {
                        group.item(MenuRadioItem::new(value, name))
                    }),
            )
    }
}
