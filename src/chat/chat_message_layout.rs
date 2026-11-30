//! ChatMessageLayout — `apps/ui/registry/default/chat/chat-message-layout.tsx`
//! do coss ui.
//!
//! O `<article>` é uma grade `grid-cols-1`: com avatar
//! (`has-[>[data-slot=chat-message-avatar]]:grid-cols-[auto_minmax(0,1fr)]
//! has-[>[data-slot=chat-message-avatar]]:gap-x-2`), duas colunas com 8 px;
//! com cabeçalho (`has-[>[data-slot=chat-message-header]]:gap-y-1`), 4 px
//! entre as linhas. O cabeçalho ocupa a linha 1 da
//! coluna do conteúdo; avatar e conteúdo, a linha 2. Aqui a mesma grade é
//! montada com caixas flex (a coluna do avatar tem a largura dele, `w-7`):
//!
//! - `ChatMessageLayout`: `group/message relative rounded-xl items-start
//!   outline-none focus-visible:ring-2 focus-visible:ring-ring scroll-m-8`;
//! - `ChatMessageAvatar`: `col-start-1 row-start-2 w-7`;
//! - `ChatMessageHeader`: `px-1 font-medium text-muted-foreground text-xs`,
//!   `row-start-1` e, com avatar,
//!   `in-[[data-slot=chat-message]:has(>[data-slot=chat-message-avatar])]:col-start-2`
//!   (a coluna do conteúdo); à direita nas mensagens enviadas
//!   (`group-data-[align=end]/message:justify-self-end`);
//! - `ChatMessageContent`: `flex min-w-0 flex-col gap-1`, itens à direita
//!   nas enviadas (`group-data-[align=end]/message:items-end`);
//! - `ChatMessageFooter`: `flex items-center gap-1.5 px-1 pt-0.5
//!   text-[.625rem] text-muted-foreground`. A classe não traz altura de
//!   linha: o texto herda `leading-normal` (1,5) do corpo, 15 px.

use crate::hover_group::HoverGroup;
use crate::kit::{
    AnyElement, App, ElementId, FocusHandle, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement, RenderOnce, SharedString, StatefulInteractiveElement as _, StyleRefinement,
    Styled, Window, base::StyledExt as _, div, prelude::FluentBuilder as _, px,
};
use crate::style::ring_2;
use crate::theme::{ActiveTheme, radius};

/// Lado do conteúdo (`data-align`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ChatAlign {
    /// Recebida, à esquerda.
    #[default]
    Start,
    /// Enviada, à direita.
    End,
}

/// `w-7` do avatar.
pub const AVATAR_COLUMN: f32 = 28.; // w-7
/// `gap-x-2` entre o avatar e o conteúdo.
pub const AVATAR_GAP: f32 = 8.;

/// ChatMessageLayout (`data-slot="chat-message"`).
#[derive(IntoElement)]
pub struct ChatMessageLayout {
    id: ElementId,
    align: ChatAlign,
    header: Option<ChatMessageHeader>,
    avatar: Option<ChatMessageAvatar>,
    content: Option<ChatMessageContent>,
    group: Option<HoverGroup>,
    focus: Option<FocusHandle>,
    label: Option<SharedString>,
    style: StyleRefinement,
    probe: Vec<AnyElement>,
}

impl ChatMessageLayout {
    pub fn new(id: impl Into<ElementId>, align: ChatAlign) -> Self {
        Self {
            id: id.into(),
            align,
            header: None,
            avatar: None,
            content: None,
            group: None,
            focus: None,
            label: None,
            style: StyleRefinement::default(),
            probe: Vec::new(),
        }
    }

    pub fn header(mut self, header: ChatMessageHeader) -> Self {
        self.header = Some(header);
        self
    }

    pub fn avatar(mut self, avatar: ChatMessageAvatar) -> Self {
        self.avatar = Some(avatar);
        self
    }

    pub fn content(mut self, content: ChatMessageContent) -> Self {
        self.content = Some(content);
        self
    }

    /// `group/message`: o hover do artigo alimenta este grupo (a barra de
    /// ações aparece com ele).
    pub fn hover_group(mut self, group: &HoverGroup) -> Self {
        self.group = Some(group.clone());
        self
    }

    /// `tabIndex={-1}`: o artigo recebe foco por código (a citação leva a
    /// ele) e mostra o anel no foco pelo teclado.
    pub fn focus(mut self, handle: &FocusHandle) -> Self {
        self.focus = Some(handle.clone());
        self
    }

    /// `aria-label` do artigo.
    /// A medida da mensagem para os portões (`coss_gpui::probe`).
    pub(crate) fn probe(mut self, probe: impl IntoIterator<Item = AnyElement>) -> Self {
        self.probe.extend(probe);
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
}

impl Styled for ChatMessageLayout {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for ChatMessageLayout {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let end = self.align == ChatAlign::End;
        let has_avatar = self.avatar.is_some();
        let ring = ring_2(theme.ring);
        let row = div()
            .flex()
            .w_full()
            .items_start()
            .when(has_avatar, |this| this.gap(px(AVATAR_GAP)))
            .when_some(self.avatar, |this, avatar| this.child(avatar))
            .when_some(
                self.content.map(|c| c.align(self.align)),
                |this, content| this.child(content),
            );
        div()
            .id(self.id)
            .relative()
            .flex()
            .flex_col()
            .rounded(px(radius::XL))
            .when(self.header.is_some(), |this| this.gap(px(4.)))
            .when_some(self.label, |this, label| this.aria_label(label))
            // `group-hover/message` e `has-focus-visible`: o hover e o foco
            // dentro do artigo alimentam o grupo (a barra de ações). Com foco
            // próprio (`tabIndex={-1}`), o artigo usa o dele.
            .when_some(self.group.clone(), |this, group| {
                this.on_hover(group.on_hover())
            })
            .map(|this| match (self.focus, self.group) {
                (Some(focus), _) => this
                    .track_focus(&focus.tab_stop(false))
                    .focus_visible(move |style| style.shadow(ring.clone())),
                // O foco do grupo serve só para saber se há foco dentro: um
                // clique no artigo não o tira do compositor (o `<article>`
                // não é focável), como a `Toolbar` do `gpui-base`.
                (None, Some(group)) => this
                    .track_focus(&group.focus_handle().tab_stop(false))
                    .on_any_mouse_down(|_, window, _| window.prevent_default()),
                (None, None) => this,
            })
            .refine_style(&self.style)
            .when_some(self.header, |this, header| {
                this.child(
                    div()
                        .flex()
                        .when(end, |this| this.justify_end())
                        .when(has_avatar, |this| this.pl(px(AVATAR_COLUMN + AVATAR_GAP)))
                        .child(header),
                )
            })
            .child(row)
            .children(self.probe)
    }
}

/// ChatMessageAvatar: a coluna do avatar (`w-7`).
#[derive(IntoElement, Default)]
pub struct ChatMessageAvatar {
    children: Vec<AnyElement>,
    invisible: bool,
}

impl ChatMessageAvatar {
    pub fn new() -> Self {
        Self::default()
    }

    /// `invisible`: guarda o lugar sem desenhar (mensagem "levantada").
    pub fn invisible(mut self, invisible: bool) -> Self {
        self.invisible = invisible;
        self
    }
}

impl ParentElement for ChatMessageAvatar {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ChatMessageAvatar {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .flex_shrink_0()
            .w(px(AVATAR_COLUMN))
            .when(!self.invisible, |this| this.children(self.children))
    }
}

/// ChatMessageHeader: o nome do autor.
#[derive(IntoElement, Default)]
pub struct ChatMessageHeader {
    children: Vec<AnyElement>,
    invisible: bool,
}

impl ChatMessageHeader {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn invisible(mut self, invisible: bool) -> Self {
        self.invisible = invisible;
        self
    }
}

impl ParentElement for ChatMessageHeader {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ChatMessageHeader {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let invisible = self.invisible;
        div()
            .px(px(4.))
            .font_weight(FontWeight::MEDIUM)
            .text_size(px(12.))
            .line_height(px(16.))
            .text_color(theme.muted_foreground)
            .when(invisible, |this| this.opacity(0.))
            .children(self.children)
    }
}

/// ChatMessageContent: o balão, as reações e o rodapé.
#[derive(IntoElement, Default)]
pub struct ChatMessageContent {
    align: ChatAlign,
    children: Vec<AnyElement>,
}

impl ChatMessageContent {
    pub fn new() -> Self {
        Self::default()
    }

    fn align(mut self, align: ChatAlign) -> Self {
        self.align = align;
        self
    }
}

impl ParentElement for ChatMessageContent {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ChatMessageContent {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .flex()
            .flex_1()
            .min_w_0()
            .flex_col()
            .gap(px(4.))
            .when(self.align == ChatAlign::End, |this| this.items_end())
            .children(self.children)
    }
}

/// ChatMessageFooter: horário e entrega.
#[derive(IntoElement, Default)]
pub struct ChatMessageFooter {
    children: Vec<AnyElement>,
}

impl ChatMessageFooter {
    pub fn new() -> Self {
        Self::default()
    }
}

impl ParentElement for ChatMessageFooter {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ChatMessageFooter {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        div()
            .flex()
            .items_center()
            .gap(px(6.))
            .px(px(4.))
            .pt(px(2.))
            .text_size(px(10.))
            // gpui: herdado do corpo (`leading-normal`, 1,5 × 10 px).
            .line_height(px(15.))
            .text_color(theme.muted_foreground)
            .children(self.children)
    }
}
