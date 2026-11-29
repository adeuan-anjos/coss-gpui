//! ChatMemberList e ChatMemberSection — `apps/ui/registry/default/chat/chat-members.tsx`
//! do coss ui.
//!
//! - lista: `m-0 flex list-none flex-col gap-2 p-0`; cada linha `flex
//!   min-w-0 items-center gap-3` com o avatar, o nome (`truncate text-sm`,
//!   `font-medium` ou `text-muted-foreground` quando `dimmed`) e os selos
//!   numa caixa `flex min-w-0 flex-1 flex-wrap items-center gap-x-1.5
//!   gap-y-1`, e a ação no fim;
//! - seção: `flex flex-col gap-4` com um título `flex items-center gap-2
//!   font-medium text-muted-foreground text-xs`. Sem membros, não desenha
//!   nada.

use crate::kit::{
    AnyElement, App, FontWeight, IntoElement, ParentElement, RenderOnce, SharedString, Styled,
    Window, div, prelude::FluentBuilder as _, px,
};
use crate::theme::ActiveTheme;

/// Um membro (`ChatMemberEntry`).
pub struct ChatMemberEntry {
    pub name: SharedString,
    pub avatar: Option<AnyElement>,
    pub badges: Vec<AnyElement>,
    pub action: Option<AnyElement>,
    pub dimmed: bool,
}

impl ChatMemberEntry {
    pub fn new(name: impl Into<SharedString>) -> Self {
        Self {
            name: name.into(),
            avatar: None,
            badges: Vec::new(),
            action: None,
            dimmed: false,
        }
    }

    pub fn avatar(mut self, avatar: impl IntoElement) -> Self {
        self.avatar = Some(avatar.into_any_element());
        self
    }

    pub fn badge(mut self, badge: impl IntoElement) -> Self {
        self.badges.push(badge.into_any_element());
        self
    }

    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.action = Some(action.into_any_element());
        self
    }

    pub fn dimmed(mut self, dimmed: bool) -> Self {
        self.dimmed = dimmed;
        self
    }
}

/// ChatMemberList (`data-slot="chat-member-list"`).
#[derive(IntoElement)]
pub struct ChatMemberList {
    members: Vec<ChatMemberEntry>,
}

impl ChatMemberList {
    pub fn new(members: impl IntoIterator<Item = ChatMemberEntry>) -> Self {
        Self {
            members: members.into_iter().collect(),
        }
    }
}

impl RenderOnce for ChatMemberList {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let muted = cx.theme().muted_foreground;
        div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .children(self.members.into_iter().map(|member| {
                div()
                    .flex()
                    .min_w_0()
                    .items_center()
                    .gap(px(12.))
                    .when_some(member.avatar, |this, avatar| this.child(avatar))
                    .child(
                        div()
                            .flex()
                            .min_w_0()
                            .flex_1()
                            .flex_wrap()
                            .items_center()
                            .gap_x(px(6.))
                            .gap_y(px(4.))
                            .child(
                                div()
                                    .truncate()
                                    .text_size(px(14.))
                                    .line_height(px(20.))
                                    .map(|this| {
                                        if member.dimmed {
                                            this.text_color(muted)
                                        } else {
                                            this.font_weight(FontWeight::MEDIUM)
                                        }
                                    })
                                    .child(member.name),
                            )
                            .children(member.badges),
                    )
                    .when_some(member.action, |this, action| this.child(action))
            }))
    }
}

/// ChatMemberSection: uma lista com título.
#[derive(IntoElement)]
pub struct ChatMemberSection {
    heading: Vec<AnyElement>,
    members: Vec<ChatMemberEntry>,
}

impl ChatMemberSection {
    pub fn new(members: impl IntoIterator<Item = ChatMemberEntry>) -> Self {
        Self {
            heading: Vec::new(),
            members: members.into_iter().collect(),
        }
    }

    /// `heading`: ícone e texto do título.
    pub fn heading(mut self, parts: impl IntoIterator<Item = AnyElement>) -> Self {
        self.heading.extend(parts);
        self
    }
}

impl RenderOnce for ChatMemberSection {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        if self.members.is_empty() {
            return div().hidden().into_any_element();
        }
        let muted = cx.theme().muted_foreground;
        let has_heading = !self.heading.is_empty();
        div()
            .flex()
            .flex_col()
            .gap(px(16.))
            .when(has_heading, |this| {
                this.child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(muted)
                        .text_size(px(12.))
                        .line_height(px(16.))
                        .children(self.heading),
                )
            })
            .child(ChatMemberList::new(self.members))
            .into_any_element()
    }
}
