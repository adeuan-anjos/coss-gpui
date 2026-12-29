//! Card — `apps/ui/registry/default/ui/card.tsx` do coss ui.
//!
//! Contêiner de conteúdo: [`Card`] com cabeçalho, painel e rodapé, e a
//! moldura [`CardFrame`], que agrupa cabeçalho, cartões e rodapé num fundo
//! `bg-muted/72`.
//!
//! ```ignore
//! Card::new()
//!     .header(CardHeader::new().title("Title").description("Description"))
//!     .panel(CardPanel::new().child("Content"))
//!     .footer(CardFooter::new().child("Footer"));
//!
//! CardFrame::new()
//!     .header(CardFrameHeader::new().title("Project").description("…").action(button))
//!     .card(Card::new().panel(CardPanel::new().child("Content")))
//!     .footer(CardFrameFooter::new().child("Footer"));
//! ```
//!
//! Peças e de onde vêm:
//!
//! | Parte | Origem |
//! |---|---|
//! | Superfície do Card e do CardFrame | [`style::raised_surface`] (a mesma do FramePanel), com `bg-card` |
//! | `before:bg-muted/72` do CardFrame | [`frame::frame_background`] |
//!
//! Os seletores de contexto do original (`in-[[data-slot=card]:has(…)]`,
//! `*:data-[slot=card]:…`) viram campos que o pai preenche ao montar os
//! filhos. Os métodos de estilo ([`Styled`]) fazem o papel do `className`;
//! as regras de contexto são aplicadas depois deles, como o Tailwind faz com
//! as variantes `in-*`.

use crate::frame::frame_background;
use crate::kit::{
    AnyElement, App, FontWeight, Hsla, IntoElement, ParentElement, RenderOnce, StyleRefinement,
    Styled, Window, base::StyledExt as _, div, prelude::FluentBuilder as _, px,
};
use crate::style::raised_surface;
use crate::theme::{ActiveTheme, Theme, radius};

/// `rounded-2xl` (o coss não redefine `--radius-2xl`).
pub const CARD_RADIUS: f32 = 16.;

/// `text-sm`: 14 px com linha de 20 px.
fn text_sm<E: Styled>(this: E) -> E {
    this.text_size(px(14.)).line_height(px(20.))
}

/// Posição de um Card dentro do CardFrame (`first:`/`last:` entre os filhos).
#[derive(Clone, Copy)]
struct FramePosition {
    first: bool,
    last: bool,
}

enum CardPart {
    Header(CardHeader),
    Panel(CardPanel),
    Footer(CardFooter),
    Other(AnyElement),
}

/// Card: `relative flex flex-col rounded-2xl border bg-card
/// not-dark:bg-clip-padding text-card-foreground shadow-xs/5` com o reflexo
/// `before:` ([`raised_surface`]).
///
/// Dentro de um [`CardFrame`], recebe as regras `*:data-[slot=card]:…` da
/// moldura (veja [`CardFrame`]).
#[derive(IntoElement, Default)]
pub struct Card {
    parts: Vec<CardPart>,
    style: StyleRefinement,
    frame: Option<FramePosition>,
}

/// Os métodos de estilo fazem o papel do `className` (`flex-1`, `max-w-xs`).
impl Styled for Card {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl Card {
    pub fn new() -> Self {
        Self::default()
    }

    /// CardHeader.
    pub fn header(mut self, header: CardHeader) -> Self {
        self.parts.push(CardPart::Header(header));
        self
    }

    /// CardPanel (também exportado como `CardContent` no original).
    pub fn panel(mut self, panel: CardPanel) -> Self {
        self.parts.push(CardPart::Panel(panel));
        self
    }

    /// CardFooter.
    pub fn footer(mut self, footer: CardFooter) -> Self {
        self.parts.push(CardPart::Footer(footer));
        self
    }

    /// Filho sem `data-slot` (não conta para as regras de contexto).
    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.parts.push(CardPart::Other(child.into_any_element()));
        self
    }
}

impl RenderOnce for Card {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        // `has(>[data-slot=card-panel])`, `has(>[data-slot=card-header]:not(.border-b))`
        // e `has(>[data-slot=card-footer]:not(.border-t))`.
        let has_panel = self
            .parts
            .iter()
            .any(|part| matches!(part, CardPart::Panel(_)));
        let plain_header = self
            .parts
            .iter()
            .any(|part| matches!(part, CardPart::Header(header) if !header.border_b));
        let plain_footer = self
            .parts
            .iter()
            .any(|part| matches!(part, CardPart::Footer(footer) if !footer.border_t));
        let children: Vec<AnyElement> = self
            .parts
            .into_iter()
            .map(|part| match part {
                CardPart::Header(mut header) => {
                    header.card_has_panel = has_panel;
                    header.into_any_element()
                }
                CardPart::Panel(mut panel) => {
                    panel.after_plain_header = plain_header;
                    panel.before_plain_footer = plain_footer;
                    panel.into_any_element()
                }
                CardPart::Footer(mut footer) => {
                    footer.card_has_panel = has_panel;
                    footer.into_any_element()
                }
                CardPart::Other(element) => element,
            })
            .collect();

        let Some(position) = self.frame else {
            // Bloco (`display: flex` ocupa a linha), como o `div` do original.
            return raised_surface(div(), &theme, CARD_RADIUS, theme.card)
                .flex()
                .flex_col()
                .w_full()
                .text_color(theme.card_foreground)
                .refine_style(&self.style)
                .children(children)
                .into_any_element();
        };
        framed_card(&theme, position, self.style, children)
    }
}

/// Card dentro do CardFrame:
///
/// - `*:data-[slot=card]:-m-px`: o cartão cobre a borda da moldura;
/// - `*:not-first:data-[slot=card]:rounded-t-xl`,
///   `*:not-last:data-[slot=card]:rounded-b-xl`;
/// - `*:data-[slot=card]:bg-clip-padding`, `shadow-none`, `before:hidden`;
/// - `[clip-path:inset(var(--clip-top)_1px_var(--clip-bottom)_1px_round_calc(var(--radius-2xl)-1px))]`
///   com `first:[--clip-top:1px]` e `last:[--clip-bottom:1px]`: o recorte
///   tira as bordas laterais do cartão (a da moldura aparece) e as de cima e
///   de baixo quando ele encosta na borda da moldura.
///
/// O recorte é um `overflow_hidden` num envoltório do tamanho da área visível
/// (o GPUI recorta por retângulo; o canto arredondado do recorte coincide com
/// o do próprio cartão, `rounded-2xl` deslocado 1 px, raio interno de 15 px).
/// Sem sombra, o `bg-clip-padding` é exato: o fundo vai num filho dentro da
/// borda.
fn framed_card(
    theme: &Theme,
    position: FramePosition,
    style: StyleRefinement,
    children: Vec<AnyElement>,
) -> AnyElement {
    let top = if position.first {
        CARD_RADIUS
    } else {
        radius::XL
    };
    let bottom = if position.last {
        CARD_RADIUS
    } else {
        radius::XL
    };
    // `flex-1` e afins do `className` valem para o item da moldura: o
    // envoltório.
    let wrapper_style = StyleRefinement {
        flex_grow: style.flex_grow,
        flex_shrink: style.flex_shrink,
        flex_basis: style.flex_basis,
        ..StyleRefinement::default()
    };
    let card = div()
        .relative()
        .flex()
        .flex_col()
        .flex_grow(1.)
        .mx(px(-1.))
        .when(position.first, |this| this.mt(px(-1.)))
        .when(position.last, |this| this.mb(px(-1.)))
        .rounded_t(px(top))
        .rounded_b(px(bottom))
        .border_1()
        .border_color(theme.border)
        .text_color(theme.card_foreground)
        .child(
            div()
                .absolute()
                .top_0()
                .left_0()
                .right_0()
                .bottom_0()
                .rounded_t(px(top - 1.))
                .rounded_b(px(bottom - 1.))
                .bg(theme.card),
        )
        .refine_style(&style)
        .children(children);
    div()
        .flex()
        .flex_col()
        .overflow_hidden()
        .when(!position.first, |this| this.mt(px(-1.)))
        .when(!position.last, |this| this.mb(px(-1.)))
        .refine_style(&wrapper_style)
        .child(card)
        .into_any_element()
}

/// CardHeader: `grid auto-rows-min grid-rows-[auto_auto] items-start gap-1.5
/// p-6`, `in-[[data-slot=card]:has(>[data-slot=card-panel])]:pb-4` e
/// `has-data-[slot=card-action]:grid-cols-[1fr_auto]`.
///
/// A grade vira uma coluna (título, 6 px, descrição) e, com [`CardAction`], a
/// ação à direita (`col-start-2 row-span-2 row-start-1 self-start
/// justify-self-end`). As duas linhas são explícitas: sem descrição, o
/// espaço de 6 px continua lá.
#[derive(IntoElement, Default)]
pub struct CardHeader {
    children: Vec<AnyElement>,
    action: Option<CardAction>,
    border_b: bool,
    card_has_panel: bool,
    style: StyleRefinement,
}

impl Styled for CardHeader {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl CardHeader {
    pub fn new() -> Self {
        Self::default()
    }

    /// CardTitle.
    pub fn title(mut self, text: impl IntoElement) -> Self {
        self.children.push(CardTitle::new(text).into_any_element());
        self
    }

    /// CardDescription.
    pub fn description(mut self, text: impl IntoElement) -> Self {
        self.children
            .push(CardDescription::new(text).into_any_element());
        self
    }

    /// CardAction.
    pub fn action(mut self, action: CardAction) -> Self {
        self.action = Some(action);
        self
    }

    /// `className="border-b"`: linha embaixo; o painel seguinte mantém o
    /// `pt-6` (a regra `:not(.border-b)`).
    pub fn border_bottom(mut self) -> Self {
        self.border_b = true;
        self
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }
}

impl RenderOnce for CardHeader {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let border = cx.theme().border;
        // `grid-rows-[auto_auto]`: as duas linhas existem mesmo vazias, com o
        // `gap-1.5` entre elas.
        let missing = 2usize.saturating_sub(self.children.len());
        let column = div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .children(self.children)
            .children((0..missing).map(|_| div()));
        div()
            .p(px(24.))
            .when(self.border_b, |this| this.border_b_1().border_color(border))
            .refine_style(&self.style)
            .when(self.card_has_panel, |this| this.pb(px(16.)))
            .map(|this| match self.action {
                Some(action) => this
                    .flex()
                    .flex_row()
                    .items_start()
                    .gap(px(6.))
                    .child(column.flex_1().min_w_0())
                    .child(action),
                None => this.child(column),
            })
    }
}

/// CardTitle: `font-heading font-semibold text-lg leading-none` (18 px, linha
/// de 18 px; `--font-heading` é a fonte do texto).
#[derive(IntoElement)]
pub struct CardTitle {
    child: AnyElement,
}

impl CardTitle {
    pub fn new(child: impl IntoElement) -> Self {
        Self {
            child: child.into_any_element(),
        }
    }
}

impl RenderOnce for CardTitle {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .text_size(px(18.))
            .line_height(px(18.))
            .font_weight(FontWeight::SEMIBOLD)
            .child(self.child)
    }
}

/// CardDescription: `text-muted-foreground text-sm`.
#[derive(IntoElement)]
pub struct CardDescription {
    child: AnyElement,
}

impl CardDescription {
    pub fn new(child: impl IntoElement) -> Self {
        Self {
            child: child.into_any_element(),
        }
    }
}

impl RenderOnce for CardDescription {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        text_sm(div())
            .text_color(cx.theme().muted_foreground)
            .child(self.child)
    }
}

/// CardAction: `col-start-2 row-span-2 row-start-1 inline-flex self-start
/// justify-self-end`.
#[derive(IntoElement, Default)]
pub struct CardAction {
    children: Vec<AnyElement>,
}

impl CardAction {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }
}

impl RenderOnce for CardAction {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .flex()
            .flex_none()
            .self_start()
            .children(self.children)
    }
}

/// CardPanel: `flex-1 p-6`,
/// `in-[[data-slot=card]:has(>[data-slot=card-header]:not(.border-b))]:pt-0` e
/// `in-[[data-slot=card]:has(>[data-slot=card-footer]:not(.border-t))]:pb-0`.
#[derive(IntoElement, Default)]
pub struct CardPanel {
    children: Vec<AnyElement>,
    after_plain_header: bool,
    before_plain_footer: bool,
    style: StyleRefinement,
}

/// `className`: `p-5`, `min-h-72`, `flex flex-col justify-center`.
impl Styled for CardPanel {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl CardPanel {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }
}

impl RenderOnce for CardPanel {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .flex_1()
            .p(px(24.))
            .refine_style(&self.style)
            .when(self.after_plain_header, |this| this.pt_0())
            .when(self.before_plain_footer, |this| this.pb_0())
            .children(self.children)
    }
}

/// CardFooter: `flex items-center p-6` e
/// `in-[[data-slot=card]:has(>[data-slot=card-panel])]:pt-4`.
#[derive(IntoElement, Default)]
pub struct CardFooter {
    children: Vec<AnyElement>,
    border_t: bool,
    card_has_panel: bool,
    style: StyleRefinement,
}

impl Styled for CardFooter {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl CardFooter {
    pub fn new() -> Self {
        Self::default()
    }

    /// `className="border-t"`: linha em cima; o painel anterior mantém o
    /// `pb-6` (a regra `:not(.border-t)`).
    pub fn border_top(mut self) -> Self {
        self.border_t = true;
        self
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }
}

impl RenderOnce for CardFooter {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let border = cx.theme().border;
        div()
            .flex()
            .items_center()
            .p(px(24.))
            .when(self.border_t, |this| this.border_t_1().border_color(border))
            .refine_style(&self.style)
            .when(self.card_has_panel, |this| this.pt(px(16.)))
            .children(self.children)
    }
}

enum FramePart {
    Header(CardFrameHeader),
    Card(Card),
    Footer(CardFrameFooter),
    Other(AnyElement),
}

/// CardFrame: `relative flex flex-col rounded-2xl border bg-card
/// not-dark:bg-clip-padding text-card-foreground shadow-xs/5` com o reflexo
/// ([`raised_surface`]) e o `before:bg-muted/72` por dentro da borda
/// ([`frame_background`]).
///
/// Cartões adicionados com [`CardFrame::card`] recebem as regras
/// `*:data-[slot=card]:…` da moldura: cobrem a borda (`-m-px`), perdem sombra
/// e reflexo, arredondam com `rounded-xl` onde encostam noutro filho e são
/// recortados para a borda da moldura continuar à vista.
#[derive(IntoElement, Default)]
pub struct CardFrame {
    parts: Vec<FramePart>,
    style: StyleRefinement,
    outline: Option<Outline>,
}

/// Contorno externo de [`CardFrame::outline`].
#[derive(Clone, Copy)]
struct Outline {
    offset: f32,
    radius: f32,
    color: Hsla,
}

/// Os métodos de estilo fazem o papel do `className` (`w-full`, `max-w-xs`).
impl Styled for CardFrame {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl CardFrame {
    pub fn new() -> Self {
        Self::default()
    }

    /// CardFrameHeader.
    pub fn header(mut self, header: CardFrameHeader) -> Self {
        self.parts.push(FramePart::Header(header));
        self
    }

    /// Card dentro da moldura (`*:data-[slot=card]:…`).
    pub fn card(mut self, card: Card) -> Self {
        self.parts.push(FramePart::Card(card));
        self
    }

    /// Uma tabela, que cobre a borda da moldura:
    /// `*:data-[slot=table-container]:-m-px
    /// *:data-[slot=table-container]:w-[calc(100%+2px)]`. O
    /// `has-data-[slot=table-container]:overflow-hidden` não tem o que cortar:
    /// o corpo da tabela já arredonda os próprios cantos.
    pub fn table(mut self, table: crate::table::Table) -> Self {
        self.parts.push(FramePart::Other(
            // gpui: `-m-px` dos quatro lados; a largura cresce com a margem.
            div().m(px(-1.)).child(table).into_any_element(),
        ));
        self
    }

    /// CardFrameFooter.
    pub fn footer(mut self, footer: CardFrameFooter) -> Self {
        self.parts.push(FramePart::Footer(footer));
        self
    }

    /// Filho sem `data-slot` (conta para `first:`/`last:` dos cartões).
    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.parts.push(FramePart::Other(child.into_any_element()));
        self
    }

    /// **Extensão** (o `CardFrame` não tem essa propriedade): contorno de
    /// 1 px a `offset` px por fora da moldura, com raio `radius`. Converte o
    /// `className` de um pseudo-elemento `after:` posto pelo chamador, como o
    /// das peças da vitrine do Chat do coss: `after:pointer-events-none
    /// after:absolute after:-inset-[5px] after:-z-1
    /// after:rounded-[calc(var(--radius-xl)+4px)] after:border
    /// after:border-border/64` = `.outline(5., radius::XL + 4.,
    /// with_alpha(theme.border, 0.64))`.
    ///
    /// Fica por baixo da moldura (`-z-1`) e não recebe o mouse.
    pub fn outline(mut self, offset: f32, radius: f32, color: Hsla) -> Self {
        self.outline = Some(Outline {
            offset,
            radius,
            color,
        });
        self
    }
}

impl RenderOnce for CardFrame {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let count = self.parts.len();
        let children: Vec<AnyElement> = self
            .parts
            .into_iter()
            .enumerate()
            .map(|(ix, part)| match part {
                FramePart::Header(header) => header.into_any_element(),
                FramePart::Card(mut card) => {
                    card.frame = Some(FramePosition {
                        first: ix == 0,
                        last: ix + 1 == count,
                    });
                    card.into_any_element()
                }
                FramePart::Footer(footer) => footer.into_any_element(),
                FramePart::Other(element) => element,
            })
            .collect();
        div()
            .when_some(self.outline, |this, outline| {
                let outset = px(-(outline.offset + 1.));
                // `after:-inset-[Npx]` parte da caixa da borda; as posições
                // absolutas do GPUI partem de dentro dela (mais 1 px).
                this.child(
                    div()
                        .absolute()
                        .top(outset)
                        .left(outset)
                        .right(outset)
                        .bottom(outset)
                        .rounded(px(outline.radius))
                        .border_1()
                        .border_color(outline.color),
                )
            })
            .map(|this| raised_surface(this, &theme, CARD_RADIUS, theme.card))
            .child(
                // `before:absolute before:inset-0
                // before:rounded-[calc(var(--radius-2xl)-1px)] before:bg-muted/72`.
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .right_0()
                    .bottom_0()
                    .rounded(px(CARD_RADIUS - 1.))
                    .bg(frame_background(&theme)),
            )
            .flex()
            .flex_col()
            .w_full()
            .text_color(theme.card_foreground)
            .refine_style(&self.style)
            .children(children)
    }
}

/// CardFrameHeader: `relative grid auto-rows-min grid-rows-[auto_auto]
/// items-start gap-x-4 px-6 py-4` e
/// `has-data-[slot=card-frame-action]:grid-cols-[1fr_auto]` (o `flex
/// flex-col` do original perde para o `grid` no `tailwind-merge`).
///
/// Título e descrição ficam numa coluna; a ação ([`CardFrameAction`],
/// `col-start-2 nth-3:row-span-2 self-center justify-self-end`) à direita,
/// centrada na altura do cabeçalho, a 16 px.
#[derive(IntoElement, Default)]
pub struct CardFrameHeader {
    children: Vec<AnyElement>,
    action: Option<CardFrameAction>,
    style: StyleRefinement,
}

impl Styled for CardFrameHeader {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl CardFrameHeader {
    pub fn new() -> Self {
        Self::default()
    }

    /// CardFrameTitle.
    pub fn title(mut self, text: impl IntoElement) -> Self {
        self.children
            .push(CardFrameTitle::new(text).into_any_element());
        self
    }

    /// CardFrameDescription.
    pub fn description(mut self, text: impl IntoElement) -> Self {
        self.children
            .push(CardFrameDescription::new(text).into_any_element());
        self
    }

    /// CardFrameAction.
    pub fn action(mut self, action: CardFrameAction) -> Self {
        self.action = Some(action);
        self
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }
}

impl RenderOnce for CardFrameHeader {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let column = div().flex().flex_col().children(self.children);
        div()
            .relative()
            .px(px(24.))
            .py(px(16.))
            .refine_style(&self.style)
            .map(|this| match self.action {
                Some(action) => this
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(16.))
                    .child(column.flex_1().min_w_0())
                    .child(action),
                None => this.child(column),
            })
    }
}

/// CardFrameTitle: `self-center font-semibold text-sm`.
#[derive(IntoElement)]
pub struct CardFrameTitle {
    child: AnyElement,
}

impl CardFrameTitle {
    pub fn new(child: impl IntoElement) -> Self {
        Self {
            child: child.into_any_element(),
        }
    }
}

impl RenderOnce for CardFrameTitle {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        text_sm(div())
            .font_weight(FontWeight::SEMIBOLD)
            .child(self.child)
    }
}

/// CardFrameDescription: `self-center text-muted-foreground text-sm`.
#[derive(IntoElement)]
pub struct CardFrameDescription {
    child: AnyElement,
}

impl CardFrameDescription {
    pub fn new(child: impl IntoElement) -> Self {
        Self {
            child: child.into_any_element(),
        }
    }
}

impl RenderOnce for CardFrameDescription {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        text_sm(div())
            .text_color(cx.theme().muted_foreground)
            .child(self.child)
    }
}

/// CardFrameAction: `col-start-2 nth-3:row-span-2 nth-3:row-start-1
/// inline-flex self-center justify-self-end`.
#[derive(IntoElement, Default)]
pub struct CardFrameAction {
    children: Vec<AnyElement>,
}

impl CardFrameAction {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }
}

impl RenderOnce for CardFrameAction {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .flex()
            .flex_none()
            .self_center()
            .children(self.children)
    }
}

/// CardFrameFooter: `px-6 py-4`.
#[derive(IntoElement, Default)]
pub struct CardFrameFooter {
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

/// `className="px-5"` na vitrine do Chat.
impl Styled for CardFrameFooter {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl CardFrameFooter {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }
}

impl RenderOnce for CardFrameFooter {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .px(px(24.))
            .py(px(16.))
            .refine_style(&self.style)
            .children(self.children)
    }
}
