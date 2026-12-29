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
//!
//! **Extensão (não existe no coss ui): [`ChatMessage::attachment`].** O
//! balão do coss só tem texto (`px-3.5 py-2.5`). Com um anexo (foto, vídeo,
//! áudio, documento, localização, de [`crate::chat_media`]) o balão fica com
//! `p-1 gap-1`: o anexo ocupa o balão inteiro com 4 px de respiro e cantos
//! concêntricos (os do balão menos 4 px, que o anexo lê de
//! [`AttachmentInset`]); o que vem antes dele (a citação) e depois (a
//! legenda) ganha `px-2.5 py-1.5`, e o texto fica exatamente onde estaria
//! num balão de texto: 4 + 10 = 14 px dos lados e 10 px em cima e embaixo
//! (o `p-1` ou o `gap-1` até a mídia, mais 6), centrado no espaço dele.

use crate::base_popup::PopupReference;
use crate::hover_group::HoverGroup;
use crate::kit::{
    AnyElement, App, Corners, ElementId, FocusHandle, Hsla, IntoElement, ParentElement, Pixels,
    RenderOnce, SharedString, Styled, Window, div, prelude::FluentBuilder as _, px, relative,
};
use crate::theme::{ActiveTheme as _, over};

use super::ChatSide;
use super::chat_bubble::{BUBBLE_RADIUS, ChatBubbleReactions, ChatBubbleVariant, bubble_corners};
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
    /// Extensão: sem balão, com barra e destaque ([`Self::bare`]).
    bare: bool,
    highlighted: bool,
    highlight_hold: Option<std::time::Duration>,
    children: Vec<AnyElement>,
    actions: Option<ChatMessageActionToolbar>,
    reactions: Vec<AnyElement>,
    footer: Vec<AnyElement>,
    focus: Option<FocusHandle>,
    label: Option<SharedString>,
    bubble_reference: Option<PopupReference>,
    /// O anexo e quantos filhos vieram antes dele.
    attachment: Option<(AnyElement, usize)>,
    surface: Option<Hsla>,
}

/// O respiro entre o balão e o anexo ([`ChatMessage::attachment`]).
pub const ATTACHMENT_INSET: f32 = 4.;

/// Os cantos de um anexo dentro do balão: os do balão menos o respiro
/// (concêntricos). As peças de [`crate::chat_media`] os leem durante o
/// desenho.
#[derive(Clone, Copy, Debug)]
pub struct AttachmentInset {
    pub corners: Corners<Pixels>,
}

/// Extensão: o corpo de um balão com anexo (ver o módulo): a citação acima,
/// o anexo com os cantos concêntricos e a legenda abaixo, com os recuos do
/// balão de texto. O [`ChatMessage`] e a mensagem levantada da resposta
/// ([`super::ChatReplyPreview::attachment`]) desenham o mesmo corpo.
pub(crate) fn attachment_children(
    id: &ElementId,
    side: ChatSide,
    grouped: bool,
    mut children: Vec<AnyElement>,
    attachment: AnyElement,
    split: usize,
) -> Vec<AnyElement> {
    let after = children.split_off(split.min(children.len()));
    let before = children;
    let mut corners = bubble_corners(side.align(), grouped);
    for corner in [
        &mut corners.top_left,
        &mut corners.top_right,
        &mut corners.bottom_left,
        &mut corners.bottom_right,
    ] {
        *corner = (*corner - px(ATTACHMENT_INSET)).max(px(0.));
    }
    // Com a citação acima, o anexo não encosta no alto do balão: os
    // cantos de cima são os de dentro (`rounded-2xl` menos o respiro).
    if !before.is_empty() {
        corners.top_left = px(BUBBLE_RADIUS - ATTACHMENT_INSET);
        corners.top_right = px(BUBBLE_RADIUS - ATTACHMENT_INSET);
    }
    // Citação e legenda com o recuo do balão de texto (`px-3.5
    // py-2.5`) dos dois lados: 4 (p-1 ou gap-1) + 6 = 10 px acima e
    // abaixo do texto, centrado no espaço dele. Antes a legenda só
    // tinha os 4 px do vão até a mídia acima e 10 abaixo (texto
    // grudado no alto).
    let id = id.clone();
    let text = |items: Vec<AnyElement>, part: &'static str| {
        let key = crate::probe::key(&id, part);
        div()
            .flex()
            .flex_col()
            // `w-0 min-w-full`: o texto quebra na largura do anexo em
            // vez de alargar o balão (a mídia ocupa o balão inteiro).
            .w(px(0.)) // gpui: extensão (w-0)
            .min_w_full()
            .px(px(10.)) // gpui: extensão (px-2.5: 4 + 10 = o px-3.5 do balão)
            .py(px(6.)) // gpui: extensão (py-1.5: 4 + 6 = o py-2.5)
            // O texto sem o recuo, medido (regra 9 dos contratos:
            // centrado no espaço dele).
            .child(
                div()
                    .relative()
                    .flex()
                    .flex_col()
                    .gap(px(8.)) // gap-2 do balão
                    .children(items)
                    .children(crate::probe::here(
                        || key,
                        "attachment-text",
                        crate::probe::square(),
                        None,
                    )),
            )
            .into_any_element()
    };
    children = Vec::new();
    if !before.is_empty() {
        children.push(text(before, "text-before"));
    }
    let attachment_key = crate::probe::key(&id, "attachment");
    children.push(
        div()
            .relative()
            .flex()
            .flex_col()
            .child(crate::context::Provider::new(
                AttachmentInset { corners },
                attachment,
            ))
            .children(crate::probe::here(
                || attachment_key,
                "attachment",
                crate::probe::square(),
                None,
            ))
            .into_any_element(),
    );
    if !after.is_empty() {
        children.push(text(after, "text-after"));
    }
    children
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
            bare: false,
            highlighted: false,
            highlight_hold: None,
            children: Vec::new(),
            actions: None,
            reactions: Vec::new(),
            footer: Vec::new(),
            focus: None,
            label: None,
            bubble_reference: None,
            attachment: None,
            surface: None,
        }
    }

    /// Extensão: a cor sobre a qual o balão é pintado. O fundo dele no coss é
    /// translúcido (`foreground` a 12% ou 4%), feito para um fundo liso; sobre
    /// uma imagem ela apareceria por trás do texto. Com a cor, o balão sai
    /// opaco, igual ao que se vê sobre ela. Sem a chamada, nada muda.
    pub fn surface(mut self, color: Hsla) -> Self {
        self.surface = Some(color);
        self
    }

    /// Extensão: o anexo da mensagem (ver o módulo). Os filhos dados antes
    /// desta chamada (a citação) ficam acima dele; os dados depois (a
    /// legenda), abaixo.
    pub fn attachment(mut self, attachment: impl IntoElement) -> Self {
        self.attachment = Some((attachment.into_any_element(), self.children.len()));
        self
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

    /// Extensão (**Não existe no coss ui**): sem balão como `bubble(false)`,
    /// mas na linha do balão, com a barra de ações ao lado e o anel do
    /// destaque em volta do conteúdo (figurinha, mídia solta: dá para reagir
    /// e ela se destaca quando citada). `bubble(false)` continua como no
    /// coss: o conteúdo solto, sem barra (o aviso de mensagem apagada).
    pub fn bare(mut self, bare: bool) -> Self {
        self.bare = bare;
        if bare {
            self.bubble = false;
        }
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

    /// Extensão do coss-gpui ([`super::ChatMessageBubble::highlight_hold`]):
    /// o destaque fica `duration` em vez do pulso de 420 ms.
    pub fn highlight_hold(mut self, duration: Option<std::time::Duration>) -> Self {
        self.highlight_hold = duration;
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
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // Dentro de uma ChatHistory, o destaque fica o tempo dela (extensão).
        if self.highlight_hold.is_none() {
            self.highlight_hold =
                crate::context::current::<super::chat_message_bubble::HighlightHold>()
                    .map(|hold| hold.0);
        }
        let own = self.side.is_outgoing();
        let lifted = self.lifted;
        // Com `bubble(false)` (sem `bare`), o coss não mostra a barra.
        let actions_given = self.actions.is_some();
        let has_actions = actions_given && (self.bubble || self.bare);
        let group = HoverGroup::new((self.id.clone(), "message"), window, cx);
        let mut content = ChatMessageContent::new();
        let mut children = self.children;
        let mut attached = false;
        if let Some((attachment, split)) = self.attachment {
            attached = true;
            children = attachment_children(
                &self.id,
                self.side,
                self.grouped,
                children,
                attachment,
                split,
            );
        }
        if self.bubble {
            let bubble = ChatMessageBubble::new((self.id.clone(), "bubble"), self.side)
                .first_in_group(!self.grouped)
                .highlighted(self.highlighted)
                .highlight_hold(self.highlight_hold)
                .when(lifted, |this| this.invisible())
                .when_some(self.surface, |this, surface| {
                    let variant = if own {
                        ChatBubbleVariant::Default
                    } else {
                        ChatBubbleVariant::Muted
                    };
                    this.bg(over(variant.background(cx.theme()), surface))
                })
                .when(attached, |this| {
                    this.p(px(ATTACHMENT_INSET)) // gpui: extensão (p-1 com anexo)
                        .gap(px(ATTACHMENT_INSET)) // gpui: extensão (gap-1 com anexo)
                })
                .children(children)
                // O balão medido (com ou sem anexo): os roteiros conferem
                // que ele não anda nem muda de tamanho (`rigid`).
                .children(crate::probe::here(
                    || crate::probe::key(&self.id, "bubble"),
                    "bubble",
                    bubble_corners(self.side.align(), self.grouped),
                    // 1 levantado pela resposta (guarda o lugar sem pintar).
                    Some(if lifted { 1. } else { 0. }),
                ));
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
                        this.child(actions.side(self.side).group(&group).probe_owner(&self.id))
                    }),
            );
        } else if self.bare {
            // Extensão `bare` (figurinha, mídia solta): a mesma linha do
            // balão, com a barra de ações ao lado e o anel do destaque em
            // volta do conteúdo.
            let corners = crate::kit::Corners::all(px(BUBBLE_RADIUS));
            let id = self.id.clone();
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
                            .flex()
                            .flex_col()
                            .min_w_0()
                            .max_w(relative(0.83))
                            .flex_shrink(1.)
                            .when(lifted, |this| this.invisible())
                            .children(children)
                            // O conteúdo solto medido, como o `bubble`
                            // (1 levantado pela resposta).
                            .children(crate::probe::here(
                                || crate::probe::key(&id, "bare"),
                                "bare",
                                corners,
                                Some(if lifted { 1. } else { 0. }),
                            ))
                            .when(self.highlighted, |this| {
                                this.child(super::chat_message_bubble::highlight_ring(
                                    (id, "bare").into(),
                                    corners,
                                    self.highlight_hold,
                                    cx,
                                ))
                            })
                            .when_some(self.bubble_reference, |this, reference| {
                                this.child(reference.measure())
                            }),
                    )
                    .when_some(self.actions, |this, actions| {
                        this.child(actions.side(self.side).group(&group).probe_owner(&self.id))
                    }),
            );
        } else {
            // `bubble={false}` do coss: o conteúdo solto.
            content = content.children(children);
        }
        if !self.reactions.is_empty() {
            content = content.child(ChatBubbleReactions::new().children(self.reactions));
        }
        if !self.footer.is_empty() {
            content = content.child(ChatMessageFooter::new().children(self.footer));
        }

        // A mensagem medida: com a barra de ações, o hover é um gesto (mostra
        // a barra); o valor é o destaque da citação.
        let message_key = crate::probe::key(&self.id, "message");
        let highlight = Some(if self.highlighted { 1. } else { 0. });
        let probe = if has_actions {
            crate::probe::here_interactive(
                || message_key,
                "message",
                crate::probe::square(),
                highlight,
            )
        } else {
            crate::probe::here(|| message_key, "message", crate::probe::square(), highlight)
        };
        // A barra passada que `bubble(false)` não desenha (regra 7 dos
        // contratos): o portão reprova em vez de a barra sumir calada.
        let dropped = (actions_given && !has_actions)
            .then(|| {
                crate::probe::here(
                    || crate::probe::key(&self.id, "dropped"),
                    "dropped",
                    crate::probe::square(),
                    None,
                )
            })
            .flatten();
        let mut layout = ChatMessageLayout::new(self.id, self.side.align())
            .hover_group(&group)
            .probe(probe.into_iter().chain(dropped));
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
