//! ModelSelector: qual modelo responde, e com quanto esforço.
//! **Não existe no coss ui** (extensão, ver [`super`]). É o [`crate::Menu`] com
//! um [`crate::Button`] `ghost`, do tamanho dos botões do compositor.

use std::rc::Rc;

use crate::button::{Button, ButtonSize, ButtonVariant};
use crate::icon::IconName;
use crate::kit::{
    App, ElementId, IntoElement, RenderOnce, SharedString, Window, prelude::FluentBuilder as _,
};
use crate::menu::{Menu, MenuRadioGroup, MenuRadioItem};
use crate::popup::{Align, Side};

use super::AiText;

/// Um modelo, ou um nível de esforço.
#[derive(Clone, Debug)]
pub struct ModelOption {
    value: SharedString,
    label: SharedString,
    disabled: bool,
}

impl ModelOption {
    pub fn new(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            disabled: false,
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

type OnChange = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

struct Choice {
    options: Vec<ModelOption>,
    value: SharedString,
    on_change: OnChange,
}

impl Choice {
    fn label(&self) -> Option<SharedString> {
        self.options
            .iter()
            .find(|option| option.value == self.value)
            .map(|option| option.label.clone())
    }

    fn add_to(self, title: SharedString, menu: Menu) -> Menu {
        let on_change = self.on_change;
        menu.label(title).radio_group(
            self.options.into_iter().fold(
                MenuRadioGroup::new()
                    .value(self.value)
                    .close_on_click(true)
                    .on_change(move |value, window, cx| on_change(value, window, cx)),
                |group, option| {
                    group.item(
                        MenuRadioItem::new(option.value, option.label).disabled(option.disabled),
                    )
                },
            ),
        )
    }
}

/// O botão com o modelo em uso.
#[derive(IntoElement)]
pub struct ModelSelector {
    id: ElementId,
    model: Option<Choice>,
    effort: Option<Choice>,
    side: Side,
    disabled: bool,
}

impl ModelSelector {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            model: None,
            effort: None,
            // O compositor fica embaixo da conversa: o menu sobe.
            side: Side::Top,
            disabled: false,
        }
    }

    /// Os modelos e o escolhido.
    pub fn models(
        mut self,
        value: impl Into<SharedString>,
        options: impl IntoIterator<Item = ModelOption>,
        on_change: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.model = Some(Choice {
            options: options.into_iter().collect(),
            value: value.into(),
            on_change: Rc::new(on_change),
        });
        self
    }

    /// Os níveis de esforço e o escolhido.
    pub fn efforts(
        mut self,
        value: impl Into<SharedString>,
        options: impl IntoIterator<Item = ModelOption>,
        on_change: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.effort = Some(Choice {
            options: options.into_iter().collect(),
            value: value.into(),
            on_change: Rc::new(on_change),
        });
        self
    }

    pub fn side(mut self, side: Side) -> Self {
        self.side = side;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl RenderOnce for ModelSelector {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let words = AiText::current(cx);
        let (model_title, effort_title) = (words.model.clone(), words.effort.clone());
        let model = self.model.as_ref().and_then(Choice::label);
        let effort = self.effort.as_ref().and_then(Choice::label);
        let label = [model, effort]
            .into_iter()
            .flatten()
            .map(String::from)
            .collect::<Vec<_>>()
            .join(" · ");
        let trigger = Button::new((self.id.clone(), "trigger"))
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Sm)
            .disabled(self.disabled)
            .label(if label.is_empty() {
                model_title.clone()
            } else {
                label.into()
            })
            .icon_sized(IconName::ChevronDown, 14.);
        let both = self.model.is_some() && self.effort.is_some();
        Menu::new(self.id, trigger)
            .side(self.side)
            .align(Align::Start)
            .when_some(self.model, |menu, model| model.add_to(model_title, menu))
            .when(both, |menu| menu.separator())
            .when_some(self.effort, |menu, effort| {
                effort.add_to(effort_title, menu)
            })
    }
}
