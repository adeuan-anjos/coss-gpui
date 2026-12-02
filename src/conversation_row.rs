//! **Não existe no coss ui**. Linha de conversa construída sobre o Item.
//! Avatar → ItemMedia; nome e prévia → ItemContent; contador → Badge pequeno.
use crate::kit::{
    Hsla, IntoElement, ParentElement, SharedString, Styled, div, prelude::FluentBuilder as _, px,
};
use crate::{Badge, BadgeSize, Icon, IconName, Item, ItemContent, ItemMedia};
#[derive(Default)]
pub struct ConversationStatus {
    pub favorite: bool,
    pub muted: bool,
    pub pinned: bool,
    /// None: lida; Some(0): marca sem número.
    pub unread: Option<u32>,
}
pub struct ConversationRow {
    pub id: SharedString,
    pub name: SharedString,
    pub preview: SharedString,
    pub time: SharedString,
    pub badge_id: SharedString,
    pub status: ConversationStatus,
}
impl ConversationRow {
    pub fn item(self, avatar: impl IntoElement, muted: Hsla) -> Item {
        let content = ItemContent::new()
            .title(self.name)
            .title_end(
                div()
                    .text_size(px(12.))
                    .line_height(px(16.))
                    .text_color(muted)
                    .child(self.time),
            )
            .description(self.preview)
            .description_end(status(self.status, muted, self.badge_id));
        Item::new(self.id)
            .media(ItemMedia::new(avatar))
            .content(content)
    }
}
fn status(status: ConversationStatus, muted: Hsla, badge_id: SharedString) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap(px(4.))
        .when(status.unread.is_some(), |this| {
            this.children(crate::probe::here(
                || badge_id.to_string(),
                "unread-status",
                crate::probe::square(),
                status.unread.map(|n| n as f32),
            ))
        })
        .when(status.favorite, |this| {
            this.child(Icon::new(IconName::Star).size(16.).color(muted))
        })
        .when(status.muted, |this| {
            this.child(Icon::new(IconName::BellOff).size(16.).color(muted))
        })
        .when(status.pinned, |this| {
            this.child(Icon::new(IconName::Pin).size(16.).color(muted))
        })
        .when(status.unread.is_some(), |this| {
            // `size="sm"` (16 px): a altura dos ícones ao lado. Marcada como
            // não lida, sem número: o Badge vazio (16 × 16).
            let badge = Badge::new(badge_id).size(BadgeSize::Sm);
            this.child(
                if let Some(count) = status.unread.filter(|count| *count > 0) {
                    badge.label(count.to_string())
                } else {
                    badge
                },
            )
        })
}
