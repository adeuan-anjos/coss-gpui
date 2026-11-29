//! ChatEmptyState, ChatLoadingState e ChatStatusBar —
//! `apps/ui/registry/default/chat/chat-states.tsx` do coss ui.
//!
//! - vazio: [`Empty`] `role="status"` com `min-h-64 gap-4 py-10`, a mídia
//!   `variant="icon"` com `mb-2 bg-popover`, título, descrição e, se houver,
//!   o conteúdo;
//! - carregando: `flex flex-col gap-5 py-4` com quatro linhas de
//!   [`Skeleton`] (recebida, enviada, recebida, enviada): nas recebidas um
//!   cabeçalho `h-3 w-20` e o avatar `size-7 rounded-full`; o balão
//!   `h-11 w-56 max-w-[83%] rounded-2xl` com o canto do lado em
//!   `rounded-md` (`rounded-ss-md` nas recebidas, `rounded-se-md` nas
//!   enviadas), e o horário `mx-1 h-2 w-9`; com movimento reduzido o brilho
//!   do [`Skeleton`] fica parado (`motion-reduce:animate-none`,
//!   [`Skeleton::animate`]);
//! - barra de status: `flex shrink-0 items-center justify-between gap-3
//!   border-border/60 border-y bg-muted/72 px-5 py-2.5`, texto `text-xs` com
//!   o título em `font-medium` e a descrição `mt-1 text-muted-foreground`.

use crate::empty::{Empty, EmptyContent, EmptyHeader, EmptyMedia};
use crate::icon::IconName;
use crate::kit::{
    AnyElement, App, ElementId, FontWeight, InteractiveElement as _, IntoElement, ParentElement,
    RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled, Window, div,
    prelude::FluentBuilder as _, px, relative,
};
use crate::skeleton::Skeleton;
use crate::theme::{ActiveTheme, with_alpha};

use super::chat_bubble::{BUBBLE_RADIUS, bubble_corners};
use super::chat_message_layout::{
    ChatAlign, ChatMessageAvatar, ChatMessageContent, ChatMessageHeader, ChatMessageLayout,
};

/// ChatEmptyState.
#[derive(IntoElement)]
pub struct ChatEmptyState {
    icon: IconName,
    title: SharedString,
    description: SharedString,
    children: Vec<AnyElement>,
}

impl ChatEmptyState {
    pub fn new(
        icon: IconName,
        title: impl Into<SharedString>,
        description: impl Into<SharedString>,
    ) -> Self {
        Self {
            icon,
            title: title.into(),
            description: description.into(),
            children: Vec::new(),
        }
    }
}

impl ParentElement for ChatEmptyState {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ChatEmptyState {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let popover = cx.theme().popover;
        let has_content = !self.children.is_empty();
        // `role="status"` no Empty.
        div()
            .id(ElementId::Name(format!("chat-empty-{}", self.title).into()))
            .role(Role::Status)
            .flex()
            .flex_1()
            .flex_col()
            .child(
                Empty::new()
                    .min_h(px(256.))
                    .gap(px(16.))
                    .py(px(40.))
                    .header(
                        EmptyHeader::new()
                            .media(
                                EmptyMedia::icon(self.icon)
                                    .margin_bottom(8.)
                                    .surface(popover),
                            )
                            .title(self.title)
                            .description(self.description),
                    )
                    .when(has_content, |this| {
                        this.content(EmptyContent::new().children(self.children))
                    }),
            )
    }
}

/// ChatLoadingState: o esqueleto da conversa.
#[derive(IntoElement)]
pub struct ChatLoadingState {
    label: SharedString,
    children: Vec<AnyElement>,
}

impl ChatLoadingState {
    /// `label`: o texto lido pelos leitores de tela.
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            children: Vec::new(),
        }
    }
}

impl ParentElement for ChatLoadingState {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ChatLoadingState {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        // `motion-reduce:animate-none`: com movimento reduzido a faixa fica
        // parada.
        let animate = !cx.reduce_motion();
        let skeleton = move || Skeleton::new().animate(animate);
        let rows = [
            ("first", ChatAlign::Start),
            ("second", ChatAlign::End),
            ("third", ChatAlign::Start),
            ("fourth", ChatAlign::End),
        ];
        // `role="status"` com o rótulo lido (`sr-only`).
        div()
            .id(ElementId::Name(
                format!("chat-loading-{}", self.label).into(),
            ))
            .role(Role::Status)
            .aria_label(self.label)
            .flex()
            .flex_col()
            .gap(px(20.))
            .py(px(16.))
            .children(rows.into_iter().map(|(id, align)| {
                let incoming = align == ChatAlign::Start;
                let corners = bubble_corners(align, false);
                let bubble = skeleton()
                    .h(px(44.))
                    .w(px(224.))
                    .max_w(relative(0.83))
                    .rounded(px(BUBBLE_RADIUS)) // rounded-2xl
                    .rounded_tl(corners.top_left) // rounded-ss-md rounded-se-md
                    .rounded_tr(corners.top_right);
                let mut layout = ChatMessageLayout::new(
                    ElementId::Name(format!("chat-loading-{id}").into()),
                    align,
                );
                if incoming {
                    layout = layout
                        .header(ChatMessageHeader::new().child(skeleton().h(px(12.)).w(px(80.))))
                        .avatar(
                            ChatMessageAvatar::new().child(skeleton().size(px(28.)).rounded_full()),
                        );
                }
                layout.content(
                    ChatMessageContent::new()
                        .child(bubble)
                        .child(skeleton().mx(px(4.)).h(px(8.)).w(px(36.))),
                )
            }))
            .children(self.children)
    }
}

/// ChatStatusBar: aviso de conexão acima da conversa.
#[derive(IntoElement)]
pub struct ChatStatusBar {
    title: SharedString,
    description: SharedString,
    action: Option<AnyElement>,
}

impl ChatStatusBar {
    pub fn new(title: impl Into<SharedString>, description: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            description: description.into(),
            action: None,
        }
    }

    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.action = Some(action.into_any_element());
        self
    }
}

impl RenderOnce for ChatStatusBar {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        div()
            .id(ElementId::Name(
                format!("chat-status-{}", self.title).into(),
            ))
            .role(Role::Status)
            .flex()
            .flex_shrink_0()
            .items_center()
            .justify_between()
            .gap(px(12.))
            .border_t_1() // border-y
            .border_b_1()
            .border_color(with_alpha(theme.border, 0.6))
            .bg(with_alpha(theme.muted, 0.72))
            .px(px(20.))
            .py(px(10.))
            .child(
                // No CSS o item flex encolhe até a maior palavra e o texto
                // quebra; no GPUI o mínimo de um texto é a linha inteira, então
                // o texto ocupa o espaço que sobra (página "Browser vs GPUI").
                div()
                    .flex_1()
                    .min_w_0()
                    .text_size(px(12.))
                    .line_height(px(16.))
                    .child(div().font_weight(FontWeight::MEDIUM).child(self.title))
                    .child(
                        div()
                            .mt(px(4.))
                            .text_color(theme.muted_foreground)
                            .child(self.description),
                    ),
            )
            .when_some(self.action, |this, action| this.child(action))
    }
}
