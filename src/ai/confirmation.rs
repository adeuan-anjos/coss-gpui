//! Confirmation: o agente pede licença antes de fazer.
//! **Não existe no coss ui** (extensão, ver [`super`]).
//!
//! É um pedido, não um passo: fica fora do [`super::Trace`], no cartão do
//! [`crate::Item`]. Respondido, vira uma linha igual às outras.

use std::rc::Rc;

use crate::button::{Button, ButtonSize, ButtonVariant};
use crate::frame::{FrameDescription, FrameTitle};
use crate::icon::{Icon, IconName};
use crate::item::{Item, ItemSize, ItemVariant};
use crate::kit::{
    AnyElement, App, ElementId, IntoElement, ParentElement, RenderOnce, SharedString, Styled as _,
    Window, div, prelude::FluentBuilder as _, px,
};

use super::AiText;
use super::motion::{HeightHandle, smooth_height};
use super::{AgentStatus, TraceLine};

/// O que a pessoa respondeu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConfirmationAnswer {
    Approved,
    /// Aprovado agora e nas próximas vezes.
    Always,
    Denied,
}

type OnAnswer = Rc<dyn Fn(ConfirmationAnswer, &mut Window, &mut App)>;

/// Um pedido de licença.
#[derive(IntoElement)]
pub struct Confirmation {
    id: ElementId,
    title: SharedString,
    description: Option<SharedString>,
    icon: IconName,
    answer: Option<ConfirmationAnswer>,
    destructive: bool,
    always: bool,
    labels: Option<[SharedString; 3]>,
    on_answer: Option<OnAnswer>,
    children: Vec<AnyElement>,
}

impl Confirmation {
    /// `title` é a pergunta: "Run npm publish?".
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            description: None,
            icon: IconName::ShieldAlert,
            answer: None,
            destructive: false,
            always: false,
            labels: None,
            on_answer: None,
            children: Vec::new(),
        }
    }

    /// O que acontece se a pessoa deixar.
    pub fn description(mut self, text: impl Into<SharedString>) -> Self {
        self.description = Some(text.into());
        self
    }

    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = icon;
        self
    }

    /// A resposta já dada: em vez do pedido, aparece a linha dela.
    pub fn answer(mut self, answer: Option<ConfirmationAnswer>) -> Self {
        self.answer = answer;
        self
    }

    /// Não dá para desfazer: aprovar é um botão vermelho.
    pub fn destructive(mut self, destructive: bool) -> Self {
        self.destructive = destructive;
        self
    }

    /// Oferece também "Always allow".
    pub fn allow_always(mut self, always: bool) -> Self {
        self.always = always;
        self
    }

    /// Os textos dos botões: aprovar, sempre e negar.
    pub fn labels(
        mut self,
        approve: impl Into<SharedString>,
        always: impl Into<SharedString>,
        deny: impl Into<SharedString>,
    ) -> Self {
        self.labels = Some([approve.into(), always.into(), deny.into()]);
        self
    }

    pub fn on_answer(
        mut self,
        handler: impl Fn(ConfirmationAnswer, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_answer = Some(Rc::new(handler));
        self
    }
}

/// O que vai rodar, embaixo da pergunta (um [`super::CodeBlock`]).
impl ParentElement for Confirmation {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Confirmation {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // Respondido, o cartão vira uma linha: o que vem embaixo sobe
        // deslizando.
        let state = window.use_keyed_state((self.id.clone(), "height"), cx, |_, _| {
            (HeightHandle::default(), self.answer)
        });
        let (height, before) = state.read(cx).clone();
        let changed = before != self.answer;
        if changed {
            let answer = self.answer;
            state.update(cx, |state, _| state.1 = answer);
        }
        let content = self.content(cx);
        smooth_height(&height, changed, false, content, window, cx).0
    }
}

impl Confirmation {
    fn content(self, cx: &App) -> AnyElement {
        let words = AiText::current(cx);
        if let Some(answer) = self.answer {
            let denied = answer == ConfirmationAnswer::Denied;
            return TraceLine::new((self.id, "answer"), self.title)
                .status(AgentStatus::Complete)
                .when(denied, |this| this.icon(IconName::Ban))
                .description(match answer {
                    ConfirmationAnswer::Approved => words.approved.clone(),
                    ConfirmationAnswer::Always => words.always_allowed.clone(),
                    ConfirmationAnswer::Denied => words.denied.clone(),
                })
                .into_any_element();
        }
        let labels = self.labels.unwrap_or_else(|| {
            [&words.approve, &words.always_allow, &words.deny].map(SharedString::clone)
        });
        let id = self.id.clone();
        let on_answer = self.on_answer;
        let button = |part: &'static str,
                      label: &SharedString,
                      variant: ButtonVariant,
                      answer: ConfirmationAnswer| {
            let on_answer = on_answer.clone();
            let button = Button::new((id.clone(), part))
                .size(ButtonSize::Sm)
                .variant(variant)
                .label(label.clone())
                .on_click(move |_, window, cx| {
                    if let Some(on_answer) = &on_answer {
                        on_answer(answer, window, cx);
                    }
                });
            let key = id.clone();
            crate::probe::wrap(
                button,
                move || crate::probe::key(&key, part),
                "confirmation-button",
                None,
                true,
            )
        };
        let [approve, always, deny] = &labels;
        let actions = div()
            .flex()
            .flex_wrap()
            .justify_end()
            .w_full()
            .gap(px(8.))
            .child(button(
                "deny",
                deny,
                ButtonVariant::Ghost,
                ConfirmationAnswer::Denied,
            ))
            .when(self.always, |this| {
                this.child(button(
                    "always",
                    always,
                    ButtonVariant::Outline,
                    ConfirmationAnswer::Always,
                ))
            })
            .child(button(
                "approve",
                approve,
                if self.destructive {
                    ButtonVariant::Destructive
                } else {
                    ButtonVariant::Default
                },
                ConfirmationAnswer::Approved,
            ));
        // A pergunta e a explicação quebram a linha: cortar com reticências
        // esconderia o que a pessoa está aprovando. Por isso vão no rodapé do
        // Item, e não no título dele, que é de uma linha só.
        let key = self.id.clone();
        let content = div()
            .flex()
            .flex_col()
            .w_full()
            .min_w_0()
            .gap(px(12.))
            .child(
                div()
                    .flex()
                    .w_full()
                    .min_w_0()
                    .gap(px(8.))
                    .child(
                        // O ícone de 16 px no meio da primeira linha de 20 px.
                        div()
                            .flex_none()
                            .pt(px(2.))
                            .child(Icon::new(self.icon).size(16.)),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w_0()
                            .gap(px(4.))
                            .child(FrameTitle::new(self.title))
                            .when_some(self.description, |this, text| {
                                this.child(FrameDescription::new(text))
                            }),
                    ),
            )
            .children(self.children)
            .child(actions);
        div()
            .relative()
            .w_full()
            .min_w_0()
            .child(
                Item::new(self.id)
                    .variant(ItemVariant::Outline)
                    .size(ItemSize::Sm)
                    .footer(content),
            )
            .children(crate::probe::here(
                || crate::probe::key(&key, "card"),
                "confirmation-card",
                crate::probe::square(),
                None,
            ))
            .into_any_element()
    }
}
