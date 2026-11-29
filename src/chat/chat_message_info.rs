//! ChatMessageInfo — `apps/ui/registry/default/chat/chat-message-info.tsx` do
//! coss ui.
//!
//! A mensagem à direita (`mb-7 flex flex-col items-end gap-1`, num
//! `w-fit min-w-0 max-w-[83%]`) com o rodapé de metadados, e por baixo os
//! grupos de recibos (`flex flex-col gap-7`), cada um uma
//! [`ChatMemberSection`] com ícone e rótulo no título.

use crate::kit::{
    AnyElement, App, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div, px,
    relative,
};

use super::chat_members::{ChatMemberEntry, ChatMemberSection};
use super::chat_message_layout::ChatMessageFooter;

/// Um grupo de recibos ("Read by", "Delivered to", "Pending delivery").
pub struct ChatMessageInfoGroup {
    pub label: SharedString,
    pub icon: Option<AnyElement>,
    pub members: Vec<ChatMemberEntry>,
}

/// ChatMessageInfo (`data-slot="chat-message-info"`).
#[derive(IntoElement)]
pub struct ChatMessageInfo {
    message: AnyElement,
    metadata: Vec<AnyElement>,
    groups: Vec<ChatMessageInfoGroup>,
}

impl ChatMessageInfo {
    pub fn new(
        message: impl IntoElement,
        metadata: impl IntoIterator<Item = AnyElement>,
        groups: impl IntoIterator<Item = ChatMessageInfoGroup>,
    ) -> Self {
        Self {
            message: message.into_any_element(),
            metadata: metadata.into_iter().collect(),
            groups: groups.into_iter().collect(),
        }
    }
}

impl RenderOnce for ChatMessageInfo {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .child(
                div()
                    .mb(px(28.))
                    .flex()
                    .flex_col()
                    .items_end()
                    .gap(px(4.))
                    .child(div().min_w_0().max_w(relative(0.83)).child(self.message))
                    .child(ChatMessageFooter::new().children(self.metadata)),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(28.))
                    .children(self.groups.into_iter().map(|group| {
                        let mut heading = Vec::new();
                        heading.extend(group.icon);
                        heading.push(group.label.into_any_element());
                        ChatMemberSection::new(group.members).heading(heading)
                    })),
            )
    }
}
