//! ChatMessageBubble — `apps/ui/registry/default/chat/chat-message-bubble.tsx`
//! do coss ui.
//!
//! O [`ChatBubble`] de uma mensagem: enviada = `end`/`default`, recebida =
//! `start`/`muted`; `firstInGroup` falso = `grouped`.
//!
//! Com `highlighted`, um anel `ring-2 ring-foreground/25 ring-offset-2
//! ring-offset-background` nos cantos do balão aparece e some (opacidade
//! `[0, 1, 0]` em 420 ms, tempos `[0, 0.28, 1]`, `easeOut`).
//!
//! O anel é uma camada `pointer-events-none rounded-[inherit]` (não recebe o
//! ponteiro e segue os cantos do balão).
//!
//! Não portados, por serem da escala: `origin-top-right origin-top-left
//! origin-center` (o ponto fixo da entrada e do pulo).
//!
//! Diferenças (página "Browser vs GPUI"): o GPUI não escala elementos, então
//! a entrada `scale(0.92)` → `1` (mola de 0,35 s) e o pulo de atenção
//! `scale(1.05)` não existem; o anel do destaque sim.

use std::time::Duration;

use crate::kit::{
    Animation, AnimationExt as _, AnyElement, App, BoxShadow, ElementId, IntoElement,
    ParentElement, RenderOnce, StyleRefinement, Styled, Window, div, point,
    prelude::FluentBuilder as _, px,
};
use crate::theme::{ActiveTheme, with_alpha};

use super::chat_bubble::{ChatBubble, ChatBubbleVariant, bubble_corners};
use super::{ChatSide, keyframes, motion_ease_out};

/// Duração do destaque (`duration: 0.42`).
pub const HIGHLIGHT_DURATION: Duration = Duration::from_millis(420);
/// Extensão: a duração do destaque que fica, fornecida pela lista em volta
/// ([`crate::ChatHistory`] põe cada linha dentro de um
/// [`crate::context::Provider`] com ela); um [`super::ChatMessage`] dentro
/// dela usa essa duração sem o aplicativo precisar pedir.
pub(crate) struct HighlightHold(pub Duration);

/// Extensão ([`ChatMessageBubble::highlight_hold`]): entrada e saída do anel
/// que fica.
pub const HIGHLIGHT_FADE_IN: Duration = Duration::from_millis(200);
pub const HIGHLIGHT_FADE_OUT: Duration = Duration::from_millis(500);

/// ChatMessageBubble (`data-slot="chat-message-bubble"`).
#[derive(IntoElement)]
pub struct ChatMessageBubble {
    id: ElementId,
    side: ChatSide,
    first_in_group: bool,
    highlighted: bool,
    highlight_hold: Option<Duration>,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl ChatMessageBubble {
    pub fn new(id: impl Into<ElementId>, side: ChatSide) -> Self {
        Self {
            id: id.into(),
            side,
            first_in_group: true,
            highlighted: false,
            highlight_hold: None,
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// `firstInGroup` (padrão `true`).
    pub fn first_in_group(mut self, first: bool) -> Self {
        self.first_in_group = first;
        self
    }

    /// `highlighted`: chama a atenção para a mensagem citada.
    pub fn highlighted(mut self, highlighted: bool) -> Self {
        self.highlighted = highlighted;
        self
    }

    /// Extensão do coss-gpui: o anel do destaque aparece, **fica** e some em
    /// `duration` (em vez do pulso de 420 ms do coss), para quem vem de uma
    /// citação ter tempo de achar a mensagem ([`crate::ChatHistory`]).
    pub fn highlight_hold(mut self, duration: Option<Duration>) -> Self {
        self.highlight_hold = duration;
        self
    }
}

impl ParentElement for ChatMessageBubble {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for ChatMessageBubble {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// O anel do destaque (`highlighted`) numa caixa com estes cantos: a camada
/// que aparece e some em [`HIGHLIGHT_DURATION`]. Com movimento reduzido, o
/// anel fica parado enquanto durar o destaque (a animação de uma vez iria
/// direto ao quadro final, sem anel, e a mensagem citada não se destacaria).
///
/// `hold` (extensão): em vez do pulso, entra em [`HIGHLIGHT_FADE_IN`], fica
/// e sai em [`HIGHLIGHT_FADE_OUT`] no fim de `hold`.
pub(crate) fn highlight_ring(
    id: ElementId,
    corners: crate::kit::Corners<crate::kit::Pixels>,
    hold: Option<Duration>,
    cx: &App,
) -> AnyElement {
    let theme = cx.theme();
    let ring_color = with_alpha(theme.foreground, 0.25);
    let offset_color = theme.background; // ring-offset-2 ring-offset-background
    let ring = move |opacity: f32| {
        let shadow = |color, spread: f32| BoxShadow {
            color: with_alpha(color, opacity),
            offset: point(px(0.), px(0.)),
            blur_radius: px(0.),
            spread_radius: px(spread),
            inset: false,
        };
        // `ring-offset-2` por baixo do `ring-2`: 2 px de fundo e mais 2
        // de anel por fora.
        vec![shadow(ring_color, 4.), shadow(offset_color, 2.)]
    };
    let layer = div()
        .absolute()
        .inset_0()
        .rounded_tl(corners.top_left)
        .rounded_tr(corners.top_right)
        .rounded_bl(corners.bottom_left)
        .rounded_br(corners.bottom_right);
    if cx.reduce_motion() {
        return layer.shadow(ring(1.)).into_any_element();
    }
    if let Some(hold) = hold {
        let total = hold.as_secs_f32().max(0.001);
        let fade_in = (HIGHLIGHT_FADE_IN.as_secs_f32() / total).min(0.4);
        let fade_out = 1. - (HIGHLIGHT_FADE_OUT.as_secs_f32() / total).min(0.4);
        return layer
            .with_animation(
                (id, "highlight-hold"),
                Animation::new(hold),
                move |this, t| {
                    let opacity = keyframes(
                        t,
                        &[0., 1., 1., 0.],
                        &[0., fade_in, fade_out, 1.],
                        motion_ease_out,
                    );
                    this.shadow(ring(opacity))
                },
            )
            .into_any_element();
    }
    layer
        .with_animation(
            (id, "highlight"),
            Animation::new(HIGHLIGHT_DURATION),
            move |this, t| {
                let opacity = keyframes(t, &[0., 1., 0.], &[0., 0.28, 1.], motion_ease_out);
                this.shadow(ring(opacity))
            },
        )
        .into_any_element()
}

impl RenderOnce for ChatMessageBubble {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let align = self.side.align();
        let grouped = !self.first_in_group;
        let corners = bubble_corners(align, grouped);
        let mut bubble = ChatBubble::new()
            .align(align)
            .variant(if self.side.is_outgoing() {
                ChatBubbleVariant::Default
            } else {
                ChatBubbleVariant::Muted
            })
            .grouped(grouped);
        *bubble.style() = self.style;
        bubble
            .children(self.children)
            .when(self.highlighted, |this| {
                this.child(highlight_ring(self.id, corners, self.highlight_hold, cx))
            })
    }
}
