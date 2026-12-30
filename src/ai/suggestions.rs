//! Suggestions: pedidos prontos, a um clique.
//! **Não existe no coss ui** (extensão, ver [`super`]). Cada um é um
//! [`crate::Button`] `outline`.

use std::rc::Rc;

use crate::button::{Button, ButtonSize, ButtonVariant};
use crate::icon::IconName;
use crate::kit::{
    App, ElementId, IntoElement, ParentElement as _, RenderOnce, SharedString, Styled as _, Window,
    div, prelude::FluentBuilder as _, px,
};

type OnSelect = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// As sugestões, que quebram a linha quando não cabem.
#[derive(IntoElement)]
pub struct Suggestions {
    id: ElementId,
    items: Vec<(Option<IconName>, SharedString)>,
    stacked: bool,
    centered: bool,
    disabled: bool,
    on_select: Option<OnSelect>,
}

impl Suggestions {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            stacked: false,
            centered: false,
            disabled: false,
            on_select: None,
        }
    }

    pub fn item(mut self, text: impl Into<SharedString>) -> Self {
        self.items.push((None, text.into()));
        self
    }

    pub fn icon_item(mut self, icon: IconName, text: impl Into<SharedString>) -> Self {
        self.items.push((Some(icon), text.into()));
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.items
            .extend(items.into_iter().map(|text| (None, text.into())));
        self
    }

    /// Uma por linha: as perguntas para continuar, depois de uma resposta.
    pub fn stacked(mut self, stacked: bool) -> Self {
        self.stacked = stacked;
        self
    }

    /// No meio da linha: numa conversa vazia, embaixo de um título centrado.
    pub fn centered(mut self, centered: bool) -> Self {
        self.centered = centered;
        self
    }

    /// Enquanto o agente responde.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Recebe o texto escolhido.
    pub fn on_select(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Suggestions {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            id,
            items,
            stacked,
            centered,
            disabled,
            on_select,
        } = self;
        let buttons = items
            .into_iter()
            .enumerate()
            .map(move |(ix, (icon, text))| {
                let on_select = on_select.clone();
                let part = format!("item-{ix}");
                let button = Button::new((id.clone(), part.clone()))
                    .variant(if stacked {
                        ButtonVariant::Ghost
                    } else {
                        ButtonVariant::Outline
                    })
                    .size(ButtonSize::Sm)
                    .disabled(disabled)
                    .when_some(icon, |this, icon| this.icon(icon))
                    .label(text.clone())
                    .on_click(move |_, window, cx| {
                        if let Some(on_select) = &on_select {
                            on_select(&text, window, cx);
                        }
                    });
                let id = id.clone();
                crate::probe::wrap(
                    button,
                    move || crate::probe::key(&id, &part),
                    "suggestion",
                    None,
                    !disabled,
                )
            });
        div()
            .flex()
            .w_full()
            .min_w_0()
            .map(|this| {
                if stacked {
                    this.flex_col().items_start().gap(px(2.))
                } else {
                    this.flex_wrap().gap(px(8.))
                }
            })
            .when(centered && !stacked, |this| this.justify_center())
            .children(buttons)
    }
}
