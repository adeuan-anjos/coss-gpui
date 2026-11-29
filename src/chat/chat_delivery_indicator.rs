//! ChatDeliveryIndicator — `apps/ui/registry/default/chat/chat-delivery-indicator.tsx`
//! do coss ui.
//!
//! Um ícone `size-3` por estado: `Clock` (enviando), `Check` (enviada),
//! `CheckCheck` (entregue e lida), `CircleAlert` (falhou). Lida em
//! `text-sky-600` (`dark:text-sky-400`); falha em `text-destructive`; os
//! outros herdam a cor do rodapé. É uma imagem com nome (`role="img"`
//! `aria-label`), não uma região viva.

use crate::icon::{Icon, IconName};
use crate::kit::{
    App, Hsla, InteractiveElement as _, IntoElement, ParentElement, RenderOnce, Role, SharedString,
    StatefulInteractiveElement as _, Styled, Window, div, rgb,
};
use crate::theme::{ActiveTheme, palette};

/// `status` do original.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeliveryStatus {
    Sending,
    Sent,
    Delivered,
    Read,
    Failed,
}

/// ChatDeliveryIndicator (`data-slot="chat-delivery-indicator"`).
#[derive(IntoElement)]
pub struct ChatDeliveryIndicator {
    status: DeliveryStatus,
    label: SharedString,
}

impl ChatDeliveryIndicator {
    pub fn new(status: DeliveryStatus, label: impl Into<SharedString>) -> Self {
        Self {
            status,
            label: label.into(),
        }
    }
}

impl RenderOnce for ChatDeliveryIndicator {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let icon = match self.status {
            DeliveryStatus::Sending => IconName::Clock,
            DeliveryStatus::Sent => IconName::Check,
            DeliveryStatus::Delivered | DeliveryStatus::Read => IconName::CheckCheck,
            DeliveryStatus::Failed => IconName::CircleAlert,
        };
        let color: Hsla = match self.status {
            DeliveryStatus::Read if theme.is_dark => rgb(palette::SKY_400).into(),
            DeliveryStatus::Read => rgb(palette::SKY_600).into(), // text-sky-600
            DeliveryStatus::Failed => theme.destructive,
            _ => theme.muted_foreground,
        };
        let id = SharedString::from(format!("delivery-{}", self.label));
        div()
            .id(id)
            .flex()
            .role(Role::Image)
            .aria_label(self.label)
            .child(Icon::new(icon).size(12.).color(color))
    }
}
