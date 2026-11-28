//! Peças do chat do coss ui — `apps/ui/registry/default/chat/*.tsx`
//! (coss.com/ui/chat): balão, data fixa, divisória de não lidas, indicador de
//! entrega, botão "ir para o fim", texto com menções, "digitando…" e o layout
//! de uma mensagem (avatar, cabeçalho, conteúdo, rodapé).
//!
//! São blocos de montagem; a lista de mensagens, a rolagem e o compositor
//! ficam com a aplicação (por exemplo, com [`crate::ScrollArea`] e
//! [`crate::InputGroup`]).

use std::time::Duration;

use crate::button::{Button, ButtonSize, ButtonVariant};
use crate::icon::{Icon, IconName};
use crate::kit::{
    Animation, AnimationExt as _, AnyElement, App, ClickEvent, ElementId, FontWeight,
    HighlightStyle, Hsla, InteractiveElement as _, IntoElement, ParentElement, RenderOnce, Role,
    SharedString, StatefulInteractiveElement as _, Styled, StyledText, Window, div,
    prelude::FluentBuilder as _, px, rgb,
};
use crate::theme::{ActiveTheme, with_alpha};
use crate::tooltip::Tooltip;

/// Lado da mensagem.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ChatAlign {
    /// Recebida, à esquerda.
    #[default]
    Start,
    /// Enviada, à direita.
    End,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ChatBubbleVariant {
    /// `bg-foreground/12` (mensagens enviadas).
    #[default]
    Default,
    /// `bg-foreground/4` (mensagens recebidas).
    Muted,
}

/// ChatBubble: `rounded-2xl px-3.5 py-2.5 gap-2`, com o canto do lado da
/// mensagem em `rounded-md` quando abre um grupo.
#[derive(IntoElement)]
pub struct ChatBubble {
    align: ChatAlign,
    variant: ChatBubbleVariant,
    grouped: bool,
    children: Vec<AnyElement>,
}

impl ChatBubble {
    pub fn new() -> Self {
        Self {
            align: ChatAlign::Start,
            variant: ChatBubbleVariant::Default,
            grouped: false,
            children: Vec::new(),
        }
    }

    /// Balão de uma mensagem enviada ou recebida, como `ChatMessageBubble`:
    /// enviada é `End`/`Default`, recebida é `Start`/`Muted`.
    pub fn message(outgoing: bool, first_in_group: bool) -> Self {
        Self::new()
            .align(if outgoing {
                ChatAlign::End
            } else {
                ChatAlign::Start
            })
            .variant(if outgoing {
                ChatBubbleVariant::Default
            } else {
                ChatBubbleVariant::Muted
            })
            .grouped(!first_in_group)
    }

    pub fn align(mut self, align: ChatAlign) -> Self {
        self.align = align;
        self
    }

    pub fn variant(mut self, variant: ChatBubbleVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Continuação de um grupo: os quatro cantos ficam redondos.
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

impl RenderOnce for ChatBubble {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let bg = with_alpha(
            theme.foreground,
            match self.variant {
                ChatBubbleVariant::Default => 0.12,
                ChatBubbleVariant::Muted => 0.04,
            },
        );
        // `rounded-ss-md` / `rounded-se-md`: 10 − 2 = 8 px.
        let small = px(crate::theme::radius::MD);
        div()
            .relative()
            .flex()
            .flex_col()
            .min_w_0()
            .gap(px(8.))
            .rounded(px(16.))
            .when(!self.grouped, |this| match self.align {
                ChatAlign::End => this.rounded_tr(small),
                ChatAlign::Start => this.rounded_tl(small),
            })
            .px(px(14.))
            .py(px(10.))
            .bg(bg)
            .text_color(theme.foreground)
            .children(self.children)
    }
}

/// ChatBubbleReactions: a fila de reações sob o texto (`flex-wrap gap-1 px-0.5`).
pub fn chat_bubble_reactions(children: impl IntoIterator<Item = AnyElement>) -> AnyElement {
    div()
        .flex()
        .flex_wrap()
        .gap(px(4.))
        .px(px(2.))
        .children(children)
        .into_any_element()
}

/// ChatMessageText: `text-sm leading-[1.55] whitespace-pre-wrap`, com as
/// menções (`@nome` de `mentions`) em `font-medium`.
#[derive(IntoElement)]
pub struct ChatMessageText {
    text: SharedString,
    mentions: Vec<SharedString>,
}

impl ChatMessageText {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            mentions: Vec::new(),
        }
    }

    /// Nomes que, precedidos de `@` e de espaço (ou do começo), viram menção.
    pub fn mentions(mut self, names: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.mentions = names.into_iter().map(Into::into).collect();
        self
    }
}

/// Faixas das menções em `text`, como o `split` do original.
fn mention_ranges(text: &str, mentions: &[SharedString]) -> Vec<std::ops::Range<usize>> {
    let mut ranges = Vec::new();
    if mentions.is_empty() || !text.contains('@') {
        return ranges;
    }
    let bytes: Vec<(usize, char)> = text.char_indices().collect();
    let mut ix = 0;
    while ix < bytes.len() {
        let (start, ch) = bytes[ix];
        let at_boundary = ix == 0 || bytes[ix - 1].1.is_whitespace();
        if ch == '@' && at_boundary {
            // `@[\p{L}\p{N}_.-]+`
            let mut end_ix = ix + 1;
            while end_ix < bytes.len() {
                let c = bytes[end_ix].1;
                if c.is_alphanumeric() || matches!(c, '_' | '.' | '-') {
                    end_ix += 1;
                } else {
                    break;
                }
            }
            let end = bytes.get(end_ix).map_or(text.len(), |(b, _)| *b);
            let token = &text[start..end];
            let matched = if mentions.iter().any(|name| token[1..] == **name) {
                Some(end)
            } else {
                // Sem a pontuação final (`@ana.` vira `@ana`).
                let trimmed = token.trim_end_matches(['.', '-']);
                mentions
                    .iter()
                    .any(|name| trimmed.len() > 1 && trimmed[1..] == **name)
                    .then(|| start + trimmed.len())
            };
            if let Some(end) = matched {
                ranges.push(start..end);
            }
            ix = end_ix.max(ix + 1);
        } else {
            ix += 1;
        }
    }
    ranges
}

impl RenderOnce for ChatMessageText {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let highlights = mention_ranges(&self.text, &self.mentions)
            .into_iter()
            .map(|range| {
                (
                    range,
                    HighlightStyle {
                        font_weight: Some(FontWeight::MEDIUM),
                        ..Default::default()
                    },
                )
            })
            .collect::<Vec<_>>();
        div()
            .text_size(px(14.))
            .line_height(px(14. * 1.55))
            .child(StyledText::new(self.text).with_highlights(highlights))
    }
}

/// ChatDatePill: a data fixa no topo da conversa (`h-6 rounded-full border
/// bg-popover/90 px-2 text-xs font-medium`). O original desfoca o que passa
/// por trás (`backdrop-blur-xs`); o GPUI não desfoca, então o fundo fica
/// a 90% sem desfoque.
#[derive(IntoElement)]
pub struct ChatDatePill {
    text: SharedString,
}

impl ChatDatePill {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self { text: text.into() }
    }
}

impl RenderOnce for ChatDatePill {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        div()
            .mx_auto()
            .flex()
            .flex_none()
            .h(px(24.))
            .items_center()
            .justify_center()
            .rounded_full()
            .border_1()
            .border_color(theme.border)
            .bg(with_alpha(theme.popover, 0.9))
            .px(px(8.))
            .font_weight(FontWeight::MEDIUM)
            .text_size(px(12.))
            .line_height(px(16.))
            .text_color(theme.foreground)
            .child(self.text)
    }
}

/// ChatUnreadDivider: linha `bg-input` dos dois lados do texto, `my-4 gap-3`.
#[derive(IntoElement)]
pub struct ChatUnreadDivider {
    text: SharedString,
}

impl ChatUnreadDivider {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self { text: text.into() }
    }
}

impl RenderOnce for ChatUnreadDivider {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let line = || div().h(px(1.)).flex_1().bg(theme.input);
        div()
            .my(px(16.))
            .flex()
            .items_center()
            .gap(px(12.))
            .font_weight(FontWeight::MEDIUM)
            .text_size(px(12.))
            .line_height(px(16.))
            .text_color(theme.foreground)
            .child(line())
            .child(self.text)
            .child(line())
    }
}

/// Estado de entrega de uma mensagem enviada.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeliveryStatus {
    Sending,
    Sent,
    Delivered,
    Read,
    Failed,
}

/// ChatDeliveryIndicator: ícone de 12 px do estado de entrega. Lida em
/// `text-sky-600 dark:text-sky-400`, falha em `text-destructive`.
#[derive(IntoElement)]
pub struct ChatDeliveryIndicator {
    id: ElementId,
    status: DeliveryStatus,
    label: SharedString,
}

impl ChatDeliveryIndicator {
    /// `label` descreve o estado ("Lida às 10:42"): é o nome lido pelos
    /// leitores de tela e o texto ao passar o mouse (`aria-label` e `title`).
    pub fn new(
        id: impl Into<ElementId>,
        status: DeliveryStatus,
        label: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            status,
            label: label.into(),
        }
    }
}

/// Tailwind v4 `sky-600` e `sky-400`.
const SKY_600: u32 = 0x0084d1;
const SKY_400: u32 = 0x00bcff;

impl RenderOnce for ChatDeliveryIndicator {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let icon = match self.status {
            DeliveryStatus::Sending => IconName::Clock,
            DeliveryStatus::Sent => IconName::Check,
            DeliveryStatus::Delivered | DeliveryStatus::Read => IconName::CheckCheck,
            DeliveryStatus::Failed => IconName::CircleAlert,
        };
        // Herda a cor do rodapé (`text-muted-foreground`).
        let color: Hsla = match self.status {
            DeliveryStatus::Read => rgb(if theme.is_dark { SKY_400 } else { SKY_600 }).into(),
            DeliveryStatus::Failed => theme.destructive,
            _ => theme.muted_foreground,
        };
        let icon = div()
            .id((self.id.clone(), "icon"))
            .flex()
            .role(Role::Image)
            .aria_label(self.label.clone())
            .child(Icon::new(icon).size(12.).color(color));
        // O `title` do original vira o Tooltip.
        Tooltip::new(self.id, icon).content(self.label)
    }
}

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// ChatJumpToLatestButton: botão `outline` `xs` arredondado com seta para
/// baixo, sobre um fundo `bg-popover/90`.
#[derive(IntoElement)]
pub struct ChatJumpToLatestButton {
    id: ElementId,
    label: SharedString,
    on_click: Option<ClickHandler>,
}

impl ChatJumpToLatestButton {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            on_click: None,
        }
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for ChatJumpToLatestButton {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let surface = with_alpha(cx.theme().popover, 0.9);
        let on_click = self.on_click;
        div().flex().rounded_full().bg(surface).child(
            Button::new(self.id)
                .variant(ButtonVariant::Outline)
                .size(ButtonSize::Xs)
                .radius(f32::INFINITY)
                .gap(8.)
                .icon(IconName::ArrowDown)
                .label(self.label)
                .when_some(on_click, |this, handler| {
                    this.on_click(move |event, window, cx| handler(event, window, cx))
                }),
        )
    }
}

/// ChatTypingIndicator: três pontos que pulam num balão `bg-muted/72` e o
/// texto ao lado (`gap-2.5 text-xs text-muted-foreground`).
///
/// Cada ponto sobe 2 px e cresce de 80% para 110% em 22% do ciclo de 1,4 s,
/// com 0,16 s de atraso entre eles, como o original. O GPUI não escala
/// elementos, então o crescimento muda o tamanho do ponto em volta do centro.
#[derive(IntoElement)]
pub struct ChatTypingIndicator {
    id: ElementId,
    label: SharedString,
}

impl ChatTypingIndicator {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
        }
    }
}

/// `ease: "easeInOut"` do motion (`cubic-bezier(0.42, 0, 0.58, 1)`).
fn ease_in_out(t: f32) -> f32 {
    crate::style::cubic_bezier(0.42, 0., 0.58, 1., t)
}

/// Quadro do ponto no instante `t` (0 a 1) do ciclo: (subida em px, escala, opacidade).
fn dot_frame(t: f32) -> (f32, f32, f32) {
    // times: [0, 0.22, 0.44, 1]
    let lerp = |a: f32, b: f32, p: f32| a + (b - a) * ease_in_out(p);
    if t < 0.22 {
        let p = t / 0.22;
        (lerp(0., 2., p), lerp(0.8, 1.1, p), lerp(0.4, 1., p))
    } else if t < 0.44 {
        let p = (t - 0.22) / 0.22;
        (lerp(2., 0., p), lerp(1.1, 0.8, p), lerp(1., 0.4, p))
    } else {
        (0., 0.8, 0.4)
    }
}

impl RenderOnce for ChatTypingIndicator {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        const DOT: f32 = 6.;
        const CYCLE: f32 = 1.4;
        let color = theme.muted_foreground;
        let dots = (0..3).map(|ix| {
            // O atraso vira deslocamento de fase: o ciclo repete igual.
            let phase = ix as f32 * 0.16 / CYCLE;
            div()
                .size(px(DOT))
                .flex()
                .items_center()
                .justify_center()
                .child(div().rounded_full().bg(color).with_animation(
                    (self.id.clone(), ["dot-0", "dot-1", "dot-2"][ix]),
                    Animation::new(Duration::from_secs_f32(CYCLE)).repeat(),
                    move |this, delta| {
                        let (rise, scale, opacity) = dot_frame((delta - phase).rem_euclid(1.));
                        let size = DOT * scale;
                        this.size(px(size)).mb(px(rise * 2.)).opacity(opacity)
                    },
                ))
        });
        div()
            .flex()
            .items_center()
            .gap(px(10.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .rounded(px(16.))
                    // `rounded-es-md`
                    .rounded_bl(px(crate::theme::radius::MD))
                    .bg(with_alpha(theme.muted, 0.72))
                    .px(px(12.))
                    .py(px(14.))
                    .children(dots),
            )
            .child(
                div()
                    .min_w_0()
                    .text_size(px(12.))
                    .line_height(px(16.))
                    .text_color(theme.muted_foreground)
                    .child(self.label),
            )
    }
}

/// ChatMessage: grade de uma mensagem com avatar opcional (`w-7`, `gap-x-2`),
/// cabeçalho (`text-xs font-medium text-muted-foreground`), conteúdo
/// (`gap-1`) e rodapé (`text-[.625rem] gap-1.5`).
#[derive(IntoElement)]
pub struct ChatMessage {
    align: ChatAlign,
    avatar: Option<AnyElement>,
    header: Option<AnyElement>,
    content: Vec<AnyElement>,
    footer: Option<AnyElement>,
}

impl ChatMessage {
    pub fn new(align: ChatAlign) -> Self {
        Self {
            align,
            avatar: None,
            header: None,
            content: Vec::new(),
            footer: None,
        }
    }

    /// ChatMessageAvatar: coluna de 28 px, alinhada ao conteúdo.
    pub fn avatar(mut self, avatar: impl IntoElement) -> Self {
        self.avatar = Some(avatar.into_any_element());
        self
    }

    /// ChatMessageHeader (nome de quem enviou).
    pub fn header(mut self, text: impl Into<SharedString>) -> Self {
        self.header = Some(div().child(text.into()).into_any_element());
        self
    }

    /// ChatMessageContent: os balões, empilhados com 4 px.
    pub fn content(mut self, element: impl IntoElement) -> Self {
        self.content.push(element.into_any_element());
        self
    }

    /// Um balão como o `ChatMessage` de alto nível do original o põe:
    /// numa linha `flex w-full items-center gap-2` (invertida nas mensagens
    /// próprias), dentro de `relative min-w-0 max-w-[83%] shrink`, seguido das
    /// `actions` (opcionais).
    pub fn bubble(mut self, bubble: impl IntoElement) -> Self {
        let end = self.align == ChatAlign::End;
        self.content.push(
            div()
                .flex()
                .w_full()
                .min_w_0()
                .items_center()
                .gap(px(8.))
                .when(end, |this| this.flex_row_reverse())
                .child(
                    div()
                        .relative()
                        .min_w_0()
                        .max_w(crate::kit::relative(0.83))
                        .flex_shrink(1.)
                        .child(bubble),
                )
                .into_any_element(),
        );
        self
    }

    /// ChatMessageFooter: hora, indicador de entrega etc., já montados.
    pub fn footer(mut self, children: impl IntoIterator<Item = AnyElement>) -> Self {
        self.footer = Some(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .children(children)
                .into_any_element(),
        );
        self
    }
}

impl RenderOnce for ChatMessage {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let end = self.align == ChatAlign::End;
        let muted = theme.muted_foreground;
        let has_avatar = self.avatar.is_some();
        // O avatar fica na linha do conteúdo, abaixo do cabeçalho
        // (`row-start-2`): desce a linha do cabeçalho (16 px) mais o `gap-y-1`.
        let avatar_offset = if self.header.is_some() { 20. } else { 0. };
        let column = div()
            .flex()
            .flex_col()
            .min_w_0()
            .flex_1()
            .when(self.header.is_some(), |this| this.gap(px(4.)))
            .when(end, |this| this.items_end())
            .when(!end, |this| this.items_start())
            .when_some(self.header, |this, header| {
                this.child(
                    div()
                        .px(px(4.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_size(px(12.))
                        .line_height(px(16.))
                        .text_color(muted)
                        .child(header),
                )
            })
            .child(
                div()
                    .flex()
                    .flex_col()
                    .min_w_0()
                    .gap(px(4.))
                    .when(end, |this| this.items_end())
                    .when(!end, |this| this.items_start())
                    .children(self.content)
                    .when_some(self.footer, |this, footer| {
                        this.child(
                            div()
                                .px(px(4.))
                                .pt(px(2.))
                                .text_size(px(10.))
                                .line_height(px(14.))
                                .text_color(muted)
                                .child(footer),
                        )
                    }),
            );
        div()
            .relative()
            .flex()
            .items_start()
            .when(has_avatar, |this| this.gap(px(8.)))
            .when_some(self.avatar, |this, avatar| {
                // O avatar fica na linha do conteúdo, abaixo do cabeçalho.
                this.child(
                    div()
                        .w(px(28.))
                        .flex_shrink_0()
                        .mt(px(avatar_offset))
                        .child(avatar),
                )
            })
            .child(column)
    }
}

#[cfg(test)]
mod tests {
    use super::{SharedString, dot_frame, mention_ranges};

    #[test]
    fn mentions_follow_the_original_split() {
        let names: Vec<SharedString> = vec!["ana".into(), "bruno.s".into()];
        let text = "oi @ana. e @bruno.s, email@ana nao";
        let ranges = mention_ranges(text, &names);
        let found: Vec<&str> = ranges.iter().map(|r| &text[r.clone()]).collect();
        assert_eq!(found, vec!["@ana", "@bruno.s"]);
    }

    #[test]
    fn typing_dot_keyframes() {
        assert_eq!(dot_frame(0.), (0., 0.8, 0.4));
        let (rise, scale, opacity) = dot_frame(0.22);
        assert!(
            (rise - 2.).abs() < 1e-3 && (scale - 1.1).abs() < 1e-3 && (opacity - 1.).abs() < 1e-3
        );
        assert_eq!(dot_frame(0.9), (0., 0.8, 0.4));
    }
}
