//! ChatPinnedMessage — a barra da mensagem fixada de
//! `apps/ui/registry/default/chat-demo/chat-demo.tsx` do coss ui (o
//! `<Button>` logo abaixo do `DrawerHeader` do `ChatDemo`). O coss não a
//! publica como peça do registro `chat/`: ela vive no demo do chat, e aqui
//! vira componente para os aplicativos usarem a mesma barra.
//!
//! Um `Button variant="ghost"` largo, com o alfinete, a coluna com o rótulo
//! e o texto truncado, e a seta. O clique é da aplicação (o `onJump` do
//! original leva até a mensagem); `aria-label="Jump to pinned message"`.
//!
//! ## Registro de conversão
//!
//! | Parte | Classes | Aqui |
//! |---|---|---|
//! | o botão | `Button variant="ghost"` | [`Button`] com [`ButtonVariant::Ghost`] (o `hover:bg-accent` e o anel de foco vêm dele) |
//! | | `h-auto sm:h-auto py-2.5` | `h_auto()` com `padding_y(10.)` |
//! | | `px-5` | `padding_x(20.)` (troca o `px-[calc(--spacing(3)-1px)]` do tamanho) |
//! | | `shrink-0 justify-start text-start` | o `flex_shrink_0` do botão, `justify_start()`; `text-start` é o alinhamento padrão |
//! | | `gap-3` | `gap(12.)` |
//! | | `rounded-none` | `radius(0.)` |
//! | | `border-border/60 border-x-0 border-y` | `border_color(border × 0,6)`, `border_x_0()` (fica a borda de cima e a de baixo, `border-y`) |
//! | | `bg-muted/72` | `bg(muted × 0,72)` |
//! | `PinIcon` | `size-3.5 text-muted-foreground` | `icon_sized(Pin, 14.)` com `icon_color(muted-foreground)` (ainda com os 80% do botão) |
//! | a coluna | `flex min-w-0 flex-1 flex-col gap-0.5` | `flex().min_w_0().flex_1().flex_col().gap(px(2.))` |
//! | o rótulo | `font-medium text-[.625rem] text-muted-foreground` | 10 px, `MEDIUM`, `muted_foreground`; a linha herda o `sm:text-sm` do botão (20/14 × 10 px) |
//! | o texto | `truncate font-normal text-xs` | 12 px (linha de 16), `NORMAL`, `truncate()` |
//! | `ChevronRightIcon` | `size-3 text-muted-foreground` | `icon_sized(ChevronRight, 12.)` com a mesma cor |
//!
//! Extensão de API (o original escreve os textos no JSX):
//! [`ChatPinnedMessage::label`] (padrão "Pinned message") e
//! [`ChatPinnedMessage::accessibility_label`] (padrão "Jump to pinned
//! message"), para o aplicativo traduzir. A barra se mede na sonda como
//! parte interativa com a chave do `id` (tipo `pinned-message`): os roteiros
//! clicam `click-part <id>`.

use std::rc::Rc;

use crate::button::{Button, ButtonVariant};
use crate::icon::IconName;
use crate::kit::{
    App, ClickEvent, ElementId, FontWeight, IntoElement, ParentElement, RenderOnce, SharedString,
    Styled, Window, div, px,
};
use crate::theme::{ActiveTheme, with_alpha};

type ClickHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// A barra da mensagem fixada do chat-demo do coss.
#[derive(IntoElement)]
pub struct ChatPinnedMessage {
    id: ElementId,
    text: SharedString,
    label: SharedString,
    accessibility_label: SharedString,
    on_click: Option<ClickHandler>,
}

impl ChatPinnedMessage {
    /// A barra com o texto da mensagem fixada (`pinnedMessage.text`).
    pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            text: text.into(),
            label: "Pinned message".into(),
            accessibility_label: "Jump to pinned message".into(),
            on_click: None,
        }
    }

    /// O rótulo acima do texto (padrão "Pinned message").
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// O nome lido por leitores de tela (padrão "Jump to pinned message").
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = label.into();
        self
    }

    /// O clique (`onClick={() => onJump(pinnedMessage.id)}`).
    pub fn on_click(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for ChatPinnedMessage {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let muted = theme.muted_foreground;
        let on_click = self.on_click;
        let key = self.id.to_string();
        // gpui: invólucro da sonda (o Button não se mede); coluna para o
        // botão ocupar a largura, como o `<button>` no `flex-col` do popup.
        div()
            .relative()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .children(crate::probe::here_interactive(
                || key,
                "pinned-message",
                crate::probe::square(),
                None,
            ))
            .child(
                Button::new(self.id)
                    .variant(ButtonVariant::Ghost)
                    .h_auto()
                    .padding_y(10.) // py-2.5
                    .padding_x(20.) // px-5
                    .justify_start()
                    .gap(12.) // gap-3
                    .radius(0.) // rounded-none
                    .border_x_0()
                    .border_color(with_alpha(theme.border, 0.6)) // border-border/60
                    .bg(with_alpha(theme.muted, 0.72)) // bg-muted/72
                    .icon_color(muted)
                    .accessibility_label(self.accessibility_label)
                    .icon_sized(IconName::Pin, 14.) // size-3.5
                    .child(
                        div()
                            .flex()
                            .min_w_0()
                            .flex_1()
                            .flex_col()
                            .gap(px(2.)) // gap-0.5
                            .child(
                                div()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_size(px(10.)) // text-[.625rem]
                                    // gpui: herdada do `sm:text-sm` do botão (20/14 × 10 px).
                                    .line_height(px(10. * 20. / 14.))
                                    .text_color(muted)
                                    .child(self.label),
                            )
                            .child(
                                div()
                                    .truncate()
                                    .font_weight(FontWeight::NORMAL)
                                    .text_size(px(12.)) // text-xs
                                    .line_height(px(16.))
                                    .child(self.text),
                            ),
                    )
                    .icon_sized(IconName::ChevronRight, 12.) // size-3
                    .on_click(move |_: &ClickEvent, window, cx| {
                        if let Some(on_click) = &on_click {
                            on_click(window, cx);
                        }
                    }),
            )
    }
}
