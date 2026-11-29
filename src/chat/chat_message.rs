//! ChatMessage — `apps/ui/registry/default/chat/chat-message.tsx` do coss ui.
//!
//! Uma linha de mensagem: [`ChatMessageLayout`] com o autor e o avatar (só
//! nas recebidas e fora de grupo; o avatar agrupado guarda a coluna), o balão
//! numa linha `flex w-full min-w-0 items-center gap-2` (invertida nas
//! enviadas) com a barra de ações ao lado, e por baixo as reações e o rodapé.
//! O balão fica num invólucro `relative min-w-0 max-w-[83%] shrink`.
//!
//! Texto puro vira [`ChatMessageText`]; `bubble(false)` mostra o conteúdo sem
//! balão (mensagem apagada); `lifted` esconde autor, avatar e balão sem
//! tirar o lugar deles (`invisible`), para a resposta em foco.

use crate::hover_group::HoverGroup;
use crate::kit::base::PopupReference;
use crate::kit::{
    AnyElement, App, ElementId, FocusHandle, IntoElement, ParentElement, RenderOnce, SharedString,
    Styled, Window, div, prelude::FluentBuilder as _, px, relative,
};

use super::ChatSide;
use super::chat_bubble::ChatBubbleReactions;
use super::chat_message_actions::ChatMessageActionToolbar;
use super::chat_message_bubble::ChatMessageBubble;
use super::chat_message_layout::{
    ChatMessageAvatar, ChatMessageContent, ChatMessageFooter, ChatMessageHeader, ChatMessageLayout,
};
use super::chat_message_text::ChatMessageText;

/// ChatMessage.
#[derive(IntoElement)]
pub struct ChatMessage {
    id: ElementId,
    side: ChatSide,
    author: Option<AnyElement>,
    avatar: Option<AnyElement>,
    grouped: bool,
    lifted: bool,
    bubble: bool,
    highlighted: bool,
    children: Vec<AnyElement>,
    actions: Option<ChatMessageActionToolbar>,
    reactions: Vec<AnyElement>,
    footer: Vec<AnyElement>,
    focus: Option<FocusHandle>,
    label: Option<SharedString>,
    bubble_reference: Option<PopupReference>,
}

impl ChatMessage {
    /// `id` estável (a chave da mensagem, não a posição).
    pub fn new(id: impl Into<ElementId>, side: ChatSide) -> Self {
        Self {
            id: id.into(),
            side,
            author: None,
            avatar: None,
            grouped: false,
            lifted: false,
            bubble: true,
            highlighted: false,
            children: Vec::new(),
            actions: None,
            reactions: Vec::new(),
            footer: Vec::new(),
            focus: None,
            label: None,
            bubble_reference: None,
        }
    }

    pub fn author(mut self, author: impl IntoElement) -> Self {
        self.author = Some(author.into_any_element());
        self
    }

    pub fn avatar(mut self, avatar: impl IntoElement) -> Self {
        self.avatar = Some(avatar.into_any_element());
        self
    }

    /// Continuação de um grupo do mesmo autor.
    pub fn grouped(mut self, grouped: bool) -> Self {
        self.grouped = grouped;
        self
    }

    /// Esconde autor, avatar e balão guardando o lugar.
    pub fn lifted(mut self, lifted: bool) -> Self {
        self.lifted = lifted;
        self
    }

    /// `bubble={false}`: o conteúdo sem balão.
    pub fn bubble(mut self, bubble: bool) -> Self {
        self.bubble = bubble;
        self
    }

    pub fn highlighted(mut self, highlighted: bool) -> Self {
        self.highlighted = highlighted;
        self
    }

    /// Conteúdo de texto (`children` string do original).
    pub fn text(self, text: impl Into<SharedString>) -> Self {
        self.child(ChatMessageText::new(text))
    }

    /// A barra de ações ao lado do balão.
    pub fn actions(mut self, actions: ChatMessageActionToolbar) -> Self {
        self.actions = Some(actions);
        self
    }

    pub fn reaction(mut self, reaction: impl IntoElement) -> Self {
        self.reactions.push(reaction.into_any_element());
        self
    }

    pub fn reactions(mut self, reactions: impl IntoIterator<Item = AnyElement>) -> Self {
        self.reactions.extend(reactions);
        self
    }

    /// Itens do rodapé (horário, entrega).
    pub fn footer(mut self, items: impl IntoIterator<Item = AnyElement>) -> Self {
        self.footer.extend(items);
        self
    }

    /// `tabIndex={-1}`: foco por código (navegação da citação).
    pub fn focus(mut self, handle: &FocusHandle) -> Self {
        self.focus = Some(handle.clone());
        self
    }

    /// `bubbleProps.ref`: mede a caixa do balão (a origem e a largura de
    /// [`super::ChatReplyPreview`]).
    pub fn bubble_reference(mut self, reference: PopupReference) -> Self {
        self.bubble_reference = Some(reference);
        self
    }

    /// `aria-label` do artigo.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
}

impl ParentElement for ChatMessage {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ChatMessage {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let own = self.side.is_outgoing();
        let lifted = self.lifted;
        let group = HoverGroup::new((self.id.clone(), "message"), window, cx);
        let mut content = ChatMessageContent::new();
        if self.bubble {
            let bubble = ChatMessageBubble::new((self.id.clone(), "bubble"), self.side)
                .first_in_group(!self.grouped)
                .highlighted(self.highlighted)
                .when(lifted, |this| this.invisible())
                .children(self.children);
            content = content.child(
                div()
                    .flex()
                    .w_full()
                    .min_w_0()
                    .items_center()
                    .gap(px(8.))
                    .when(own, |this| this.flex_row_reverse())
                    .child(
                        div()
                            .relative()
                            .min_w_0()
                            .max_w(relative(0.83))
                            .flex_shrink(1.)
                            .child(bubble)
                            .when_some(self.bubble_reference, |this, reference| {
                                this.child(reference.measure())
                            }),
                    )
                    .when_some(self.actions, |this, actions| {
                        this.child(actions.side(self.side).group(&group))
                    }),
            );
        } else {
            content = content.children(self.children);
        }
        if !self.reactions.is_empty() {
            content = content.child(ChatBubbleReactions::new().children(self.reactions));
        }
        if !self.footer.is_empty() {
            content = content.child(ChatMessageFooter::new().children(self.footer));
        }

        let mut layout = ChatMessageLayout::new(self.id, self.side.align()).hover_group(&group);
        if let Some(author) = self.author.filter(|_| !own && !self.grouped) {
            layout = layout.header(ChatMessageHeader::new().invisible(lifted).child(author));
        }
        if let Some(avatar) = self.avatar.filter(|_| !own) {
            let mut column = ChatMessageAvatar::new().invisible(lifted);
            if !self.grouped {
                column = column.child(avatar);
            }
            layout = layout.avatar(column);
        }
        layout
            .content(content)
            .when_some(self.focus, |this, focus| this.focus(&focus))
            .when_some(self.label, |this, label| this.label(label))
    }
}
