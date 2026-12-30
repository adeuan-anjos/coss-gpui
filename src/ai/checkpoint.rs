//! Checkpoint: um ponto da conversa a que se pode voltar.
//! **Não existe no coss ui** (extensão, ver [`super`]). A linha é a
//! [`crate::Separator`], e voltar, um [`crate::Button`].

use std::rc::Rc;

use crate::button::{Button, ButtonSize, ButtonVariant};
use crate::icon::{Icon, IconName};
use crate::kit::{
    App, ElementId, IntoElement, ParentElement as _, RenderOnce, SharedString, Styled as _, Window,
    div, prelude::FluentBuilder as _, px,
};
use crate::separator::Separator;
use crate::theme::ActiveTheme;

use super::AiText;

type OnRestore = Rc<dyn Fn(&mut Window, &mut App)>;

/// A marca entre duas mensagens.
#[derive(IntoElement)]
pub struct Checkpoint {
    id: ElementId,
    label: SharedString,
    action: Option<SharedString>,
    on_restore: Option<OnRestore>,
}

impl Checkpoint {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            action: None,
            on_restore: None,
        }
    }

    /// O texto do botão (padrão: "Restore").
    pub fn action_label(mut self, label: impl Into<SharedString>) -> Self {
        self.action = Some(label.into());
        self
    }

    /// Mostra o botão de voltar. No ponto em que a conversa já está, não
    /// ligue: não há para onde voltar.
    pub fn on_restore(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_restore = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Checkpoint {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let id = self.id;
        let action = self
            .action
            .unwrap_or_else(|| AiText::current(cx).restore.clone());
        let button = self.on_restore.map(|on_restore| {
            let button = Button::new((id.clone(), "restore"))
                .variant(ButtonVariant::Outline)
                .size(ButtonSize::Xs)
                .accessibility_label(format!("{action}: {}", self.label))
                .label(action)
                .on_click(move |_, window, cx| on_restore(window, cx));
            crate::probe::wrap(
                button,
                move || crate::probe::key(&id, "restore"),
                "checkpoint-restore",
                None,
                true,
            )
        });
        let line = || div().flex_1().min_w(px(16.)).child(Separator::horizontal());
        div()
            .flex()
            .w_full()
            .min_w_0()
            .items_center()
            .gap(px(12.))
            // A mesma altura com e sem o botão.
            .min_h(px(24.))
            .child(line())
            .child(
                div()
                    .flex()
                    .min_w_0()
                    .items_center()
                    .gap(px(6.))
                    .text_size(px(12.))
                    .line_height(px(16.))
                    .text_color(theme.muted_foreground)
                    .child(Icon::new(IconName::Bookmark).size(14.))
                    .child(div().min_w_0().truncate().child(self.label))
                    .when_some(button, |this, button| {
                        this.child(div().flex_none().ml(px(4.)).child(button))
                    }),
            )
            .child(line())
    }
}
