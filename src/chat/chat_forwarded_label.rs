//! ChatForwardedLabel — o rótulo "Forwarded" de
//! `apps/ui/registry/default/chat-demo/chat-demo-message.tsx` do coss ui
//! (`ChatDemoMessageBody`: `{message.forwarded && <span …>Forwarded</span>}`).
//! O coss não o publica como peça do registro `chat/`: ele vive no demo do
//! chat, e aqui vira componente para os aplicativos o porem no conteúdo do
//! balão, acima da citação ([`super::ChatReplyReference`]).
//!
//! ## Registro de conversão
//!
//! | Classes | Aqui |
//! |---|---|
//! | `text-xs` | 12 px, linha de 16 |
//! | `italic` | `italic()` |
//! | `opacity-65` | `opacity(0.65)` (a cor do texto do balão, mais clara) |
//!
//! Extensão de API (o original escreve o texto no JSX): o texto vem de
//! [`ChatForwardedLabel::new`], para o aplicativo traduzir; o do coss é
//! "Forwarded".

use crate::kit::{
    App, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div, px,
};

/// O rótulo de mensagem encaminhada do chat-demo do coss.
#[derive(IntoElement)]
pub struct ChatForwardedLabel {
    label: SharedString,
}

impl ChatForwardedLabel {
    /// O rótulo com o texto (o do coss é "Forwarded").
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
        }
    }
}

impl Default for ChatForwardedLabel {
    fn default() -> Self {
        Self::new("Forwarded")
    }
}

impl RenderOnce for ChatForwardedLabel {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .text_size(px(12.)) // text-xs
            .line_height(px(16.))
            .italic()
            .opacity(0.65) // opacity-65
            .child(self.label)
    }
}
