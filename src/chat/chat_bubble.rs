//! ChatBubble — `apps/ui/registry/default/chat/chat-bubble.tsx` do coss ui.
//!
//! `relative flex min-w-0 flex-col gap-2 rounded-2xl px-3.5 py-2.5
//! text-foreground`, fundo `bg-foreground/12` (`default`) ou
//! `bg-foreground/4` (`muted`). Quando abre um grupo (`grouped` falso), o
//! canto de cima do lado da mensagem fica em `rounded-md`
//! (`rounded-ss-md` à esquerda, `rounded-se-md` à direita).

use crate::kit::{
    AnyElement, App, Corners, Hsla, IntoElement, ParentElement, Pixels, RenderOnce,
    StyleRefinement, Styled, Window, base::StyledExt as _, div, px,
};
use crate::theme::{ActiveTheme, Theme, radius, with_alpha};

use super::ChatAlign;

/// `rounded-2xl`.
pub const BUBBLE_RADIUS: f32 = 16.; // rounded-2xl

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ChatBubbleVariant {
    /// `bg-foreground/12`.
    #[default]
    Default,
    /// `bg-foreground/4`.
    Muted,
}

impl ChatBubbleVariant {
    pub fn background(self, theme: &Theme) -> Hsla {
        match self {
            Self::Default => with_alpha(theme.foreground, 0.12),
            Self::Muted => with_alpha(theme.foreground, 0.04),
        }
    }
}

/// Os cantos do balão: `rounded-2xl`, com o de cima do lado da mensagem em
/// `rounded-md` quando abre um grupo.
pub fn bubble_corners(align: ChatAlign, grouped: bool) -> Corners<Pixels> {
    let full = px(BUBBLE_RADIUS);
    let small = px(radius::MD);
    let mut corners = Corners::all(full);
    if !grouped {
        match align {
            ChatAlign::Start => corners.top_left = small,
            ChatAlign::End => corners.top_right = small,
        }
    }
    corners
}

/// ChatBubble (`data-slot="chat-bubble"`).
#[derive(IntoElement)]
pub struct ChatBubble {
    align: ChatAlign,
    variant: ChatBubbleVariant,
    grouped: bool,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl ChatBubble {
    pub fn new() -> Self {
        Self {
            align: ChatAlign::Start,
            variant: ChatBubbleVariant::Default,
            grouped: false,
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    pub fn align(mut self, align: ChatAlign) -> Self {
        self.align = align;
        self
    }

    pub fn variant(mut self, variant: ChatBubbleVariant) -> Self {
        self.variant = variant;
        self
    }

    /// `grouped`: continuação de um grupo, com os quatro cantos iguais.
    pub fn grouped(mut self, grouped: bool) -> Self {
        self.grouped = grouped;
        self
    }
}

impl Default for ChatBubble {
    fn default() -> Self {
        Self::new()
    }
}

impl ParentElement for ChatBubble {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for ChatBubble {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for ChatBubble {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let corners = bubble_corners(self.align, self.grouped);
        div()
            .relative()
            .flex()
            .min_w_0()
            .flex_col()
            .gap(px(8.))
            .px(px(14.))
            .py(px(10.))
            .text_color(theme.foreground)
            .bg(self.variant.background(theme))
            .rounded_tl(corners.top_left)
            .rounded_tr(corners.top_right)
            .rounded_bl(corners.bottom_left)
            .rounded_br(corners.bottom_right)
            .refine_style(&self.style)
            .children(self.children)
    }
}

/// ChatBubbleReactions: `flex flex-wrap gap-1 px-0.5`.
#[derive(IntoElement, Default)]
pub struct ChatBubbleReactions {
    children: Vec<AnyElement>,
}

impl ChatBubbleReactions {
    pub fn new() -> Self {
        Self::default()
    }
}

impl ParentElement for ChatBubbleReactions {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ChatBubbleReactions {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .flex()
            .flex_wrap()
            .gap(px(4.))
            .px(px(2.))
            .children(self.children)
    }
}
