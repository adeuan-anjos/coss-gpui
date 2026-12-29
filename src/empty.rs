//! Empty — `apps/ui/registry/default/ui/empty.tsx` do coss ui.
//!
//! - `Empty`: `flex min-w-0 flex-1 flex-col items-center justify-center gap-6
//!   text-balance px-6 py-12 text-center md:py-20`;
//! - `EmptyHeader`: `flex max-w-sm flex-col items-center text-center`;
//! - `EmptyMedia`: `relative mb-6` em volta da mídia. A variante `icon` é um
//!   cartão `size-9 rounded-md border bg-card text-foreground shadow-sm/5`
//!   com o reflexo `before:` e o ícone em `size-4.5`, e duas cópias vazias
//!   atrás, giradas ±10° e reduzidas a 84% a partir dos cantos de baixo
//!   (`absolute bottom-px origin-bottom-left -translate-x-0.5 -rotate-10
//!   scale-84 shadow-none` e o espelho);
//! - `EmptyTitle`: `font-bold font-heading text-xl` (`--font-heading` é a
//!   própria `--font-sans`);
//! - `EmptyDescription`: `text-muted-foreground text-sm`, `mt-1` logo depois
//!   do título;
//! - `EmptyContent`: `flex w-full min-w-0 max-w-sm flex-col items-center
//!   gap-4 text-balance text-sm`.
//!
//! Escritas como no original: o cartão tem o reflexo
//! `before:pointer-events-none before:absolute before:inset-0
//! before:rounded-[calc(var(--radius-md)-1px)]
//! before:shadow-[0_1px_--theme(--color-black/4%)]
//! dark:before:shadow-[0_-1px_--theme(--color-white/6%)]` (`edge_highlight`),
//! o ícone `[&_svg:not([class*='size-'])]:size-4.5` e
//! `[&_svg]:pointer-events-none [&_svg]:shrink-0`; as cópias giram em volta de
//! `origin-bottom-left`/`origin-bottom-right`; a descrição tem
//! `[[data-slot=empty-title]+&]:mt-1` (só logo depois do título). Not ported:
//! links dentro da descrição (`[&>a]:underline [&>a]:underline-offset-4
//! [&>a:hover]:text-primary`), porque a descrição aqui é texto.
//!
//! O GPUI não gira nem escala caixas: as duas cópias são pintadas como
//! caminhos (fundo, borda e reflexo) com a mesma transformação do CSS
//! (`translate`, depois `rotate`, depois `scale`, em volta da origem).
//!
//! ```ignore
//! Empty::new()
//!     .header(
//!         EmptyHeader::new()
//!             .media(EmptyMedia::icon(IconName::Route))
//!             .title("No upcoming meetings")
//!             .description("Create a meeting to get started."),
//!     )
//!     .content(EmptyContent::new().child(Button::new("create").label("Create meeting")));
//! ```

#[allow(unused_imports)]
use crate::engine::prelude::*;
use crate::icon::{Icon, IconName};
use crate::kit::{
    AnyElement, App, Bounds, FontWeight, Hsla, IntoElement, ParentElement, PathBuilder, Pixels,
    Point, RenderOnce, StyleRefinement, Styled, Window, base::StyledExt as _, canvas, div, point,
    prelude::FluentBuilder as _, px,
};
use crate::style::{edge_highlight, shadow_sm};
use crate::theme::{ActiveTheme, Theme, radius};

/// Empty (`data-slot="empty"`).
#[derive(IntoElement, Default)]
pub struct Empty {
    header: Option<EmptyHeader>,
    content: Option<EmptyContent>,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl Empty {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn header(mut self, header: EmptyHeader) -> Self {
        self.header = Some(header);
        self
    }

    pub fn content(mut self, content: EmptyContent) -> Self {
        self.content = Some(content);
        self
    }
}

impl ParentElement for Empty {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for Empty {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Empty {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .flex()
            .min_w_0()
            .flex_1()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(24.))
            .px(px(24.))
            .py(px(80.))
            .text_center()
            // `text-balance`
            .text_balance()
            .refine_style(&self.style)
            .when_some(self.header, |this, header| this.child(header))
            .when_some(self.content, |this, content| this.child(content))
            .children(self.children)
    }
}

/// EmptyHeader: mídia, título e descrição.
#[derive(IntoElement, Default)]
pub struct EmptyHeader {
    media: Option<EmptyMedia>,
    title: Option<AnyElement>,
    description: Option<AnyElement>,
    style: StyleRefinement,
}

impl EmptyHeader {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn media(mut self, media: EmptyMedia) -> Self {
        self.media = Some(media);
        self
    }

    /// `EmptyTitle`.
    pub fn title(mut self, title: impl IntoElement) -> Self {
        self.title = Some(title.into_any_element());
        self
    }

    /// `EmptyDescription`.
    pub fn description(mut self, description: impl IntoElement) -> Self {
        self.description = Some(description.into_any_element());
        self
    }
}

impl Styled for EmptyHeader {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for EmptyHeader {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let after_title = self.title.is_some();
        // A linha de base do título onde o Chrome a põe (fonte de 20 px numa
        // linha de 28 px: a meia-entrelinha arredondada para baixo).
        let title_shift = crate::chat::chrome_baseline_shift(window, 20., 28.);
        div()
            .flex()
            .max_w(px(384.))
            .flex_col()
            .items_center()
            .text_center()
            .refine_style(&self.style)
            .when_some(self.media, |this, media| this.child(media))
            .when_some(self.title, |this, title| {
                this.child(
                    div()
                        .font_weight(FontWeight::BOLD)
                        .text_size(px(20.))
                        .line_height(px(28.))
                        .child(div().relative().top(px(-title_shift)).child(title)),
                )
            })
            .when_some(self.description, |this, description| {
                this.child(
                    div()
                        .when(after_title, |this| this.mt(px(4.)))
                        .text_size(px(14.))
                        .line_height(px(20.))
                        .text_color(theme.muted_foreground)
                        .child(description),
                )
            })
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum EmptyMediaVariant {
    /// `bg-transparent`: a mídia como veio (um avatar, uma imagem).
    #[default]
    Default,
    /// O cartão com ícone e as duas cópias giradas atrás.
    Icon,
}

/// EmptyMedia (`data-slot="empty-media"`).
#[derive(IntoElement)]
pub struct EmptyMedia {
    variant: EmptyMediaVariant,
    surface: Option<Hsla>,
    margin_bottom: Option<f32>,
    children: Vec<AnyElement>,
}

impl EmptyMedia {
    pub fn new() -> Self {
        Self {
            variant: EmptyMediaVariant::Default,
            surface: None,
            margin_bottom: None,
            children: Vec::new(),
        }
    }

    /// `variant="icon"` com o ícone dado (`size-4.5`).
    pub fn icon(name: IconName) -> Self {
        Self::new()
            .variant(EmptyMediaVariant::Icon)
            .child(Icon::new(name).size(18.))
    }

    pub fn variant(mut self, variant: EmptyMediaVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Troca o `bg-card` do cartão (o `bg-popover` do `ChatEmptyState`).
    pub fn surface(mut self, color: Hsla) -> Self {
        self.surface = Some(color);
        self
    }

    /// Um `mb-*` no `className`: no coss a classe vai para o invólucro *e*
    /// para os cartões. Como o invólucro é item flex (contexto próprio), a
    /// margem do cartão não colapsa com a dele: o invólucro cresce `m` e as
    /// cópias absolutas, que também ganham a margem, continuam alinhadas ao
    /// fundo do cartão. Padrão `mb-6` só no invólucro.
    pub fn margin_bottom(mut self, margin: f32) -> Self {
        self.margin_bottom = Some(margin);
        self
    }
}

impl Default for EmptyMedia {
    fn default() -> Self {
        Self::new()
    }
}

impl ParentElement for EmptyMedia {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

/// `size-9` do cartão.
const MEDIA_SIZE: f32 = 36.; // size-9
/// `scale-84`.
const TILT_SCALE: f32 = 0.84;
/// `rotate-10`, em graus.
const TILT_DEGREES: f32 = 10.;

impl RenderOnce for EmptyMedia {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let wrapper = div().relative().mb(px(self.margin_bottom.unwrap_or(24.))); // mb-6
        match self.variant {
            EmptyMediaVariant::Default => wrapper.child(
                // bg-transparent
                div()
                    .flex()
                    .flex_shrink_0()
                    .items_center()
                    .justify_center()
                    .when_some(self.surface, |this, surface| this.bg(surface))
                    .children(self.children),
            ),
            EmptyMediaVariant::Icon => {
                let surface = self.surface.unwrap_or(theme.card);
                // O cartão ganha a margem do `className` por baixo dele.
                let card_margin = self.margin_bottom.unwrap_or(0.);
                let tilted = {
                    canvas(
                        |_, _, _| (),
                        move |bounds, _, window, _| {
                            paint_tilted(&theme, surface, bounds, -1., window);
                            paint_tilted(&theme, surface, bounds, 1., window);
                        },
                    )
                    .absolute()
                    .top_0()
                    .left_0()
                    .size(px(MEDIA_SIZE))
                };
                wrapper
                    .w(px(MEDIA_SIZE))
                    .h(px(MEDIA_SIZE + card_margin))
                    .child(tilted)
                    .child(
                        div()
                            .relative()
                            .flex()
                            .size(px(MEDIA_SIZE))
                            .flex_shrink_0()
                            .items_center()
                            .justify_center()
                            .rounded(px(radius::MD))
                            .border_1()
                            .border_color(theme.border)
                            .bg(surface)
                            .text_color(theme.foreground)
                            .shadow(shadow_sm(0.05))
                            .child(edge_highlight(&theme, radius::MD, 0.04))
                            .children(self.children),
                    )
            }
        }
    }
}

/// Pinta uma cópia girada do cartão. `side` −1: a da esquerda
/// (`origin-bottom-left -translate-x-0.5 -rotate-10`); +1: a da direita.
fn paint_tilted(
    theme: &Theme,
    surface: Hsla,
    bounds: Bounds<Pixels>,
    side: f32,
    window: &mut Window,
) {
    let size = MEDIA_SIZE;
    // `bottom-px`: a caixa termina 1 px acima do fundo do cartão.
    let bottom = size - 1.; // bottom-px
    let top = bottom - size;
    let origin = if side < 0. {
        (0., bottom)
    } else {
        (size, bottom)
    };
    let (sin, cos) = (side * TILT_DEGREES).to_radians().sin_cos();
    let map = |x: f32, y: f32| -> Point<Pixels> {
        let (dx, dy) = ((x - origin.0) * TILT_SCALE, (y - origin.1) * TILT_SCALE);
        point(
            bounds.origin.x + px(origin.0 + side * 2. + dx * cos - dy * sin),
            bounds.origin.y + px(origin.1 + dx * sin + dy * cos),
        )
    };
    let fill = |inset: f32, shift: f32, color: Hsla, window: &mut Window| {
        let r = radius::MD - inset;
        let mut path = PathBuilder::fill();
        let points = rounded_rect(
            inset,
            top + inset + shift,
            size - inset,
            bottom - inset + shift,
            r,
        );
        let mapped: Vec<_> = points.iter().map(|&(x, y)| map(x, y)).collect();
        path.add_polygon(&mapped, true);
        if let Ok(path) = path.build() {
            window.paint_path(path, color);
        }
    };
    fill(0., 0., surface, window);
    // `border`: a faixa de 1 px por dentro da caixa.
    let mut border = PathBuilder::stroke(px(TILT_SCALE));
    let points = rounded_rect(0.5, top + 0.5, size - 0.5, bottom - 0.5, radius::MD - 0.5);
    let mapped: Vec<_> = points.iter().map(|&(x, y)| map(x, y)).collect();
    border.add_polygon(&mapped, true);
    if let Ok(path) = border.build() {
        window.paint_path(path, theme.border);
    }
    // O reflexo `before:` (sombra de 1 px da área interna): pinta a área
    // deslocada e cobre de novo a área interna com o fundo.
    let (shift, color) = if theme.is_dark {
        (-1., crate::kit::hsla(0., 0., 1., 0.06))
    } else {
        (1., crate::kit::hsla(0., 0., 0., 0.04))
    };
    fill(1., shift, color, window);
    fill(1., 0., surface, window);
}

/// Contorno de um retângulo arredondado como polígono (8 segmentos por canto).
fn rounded_rect(left: f32, top: f32, right: f32, bottom: f32, r: f32) -> Vec<(f32, f32)> {
    const STEPS: usize = 8;
    let r = r.max(0.).min((right - left) / 2.).min((bottom - top) / 2.);
    let corners = [
        (right - r, top + r, -90f32),
        (right - r, bottom - r, 0.),
        (left + r, bottom - r, 90.),
        (left + r, top + r, 180.),
    ];
    let mut points = Vec::with_capacity(4 * (STEPS + 1));
    for (cx, cy, start) in corners {
        for step in 0..=STEPS {
            let angle = (start + 90. * step as f32 / STEPS as f32).to_radians();
            points.push((cx + r * angle.cos(), cy + r * angle.sin()));
        }
    }
    points
}

/// EmptyContent: ações abaixo do cabeçalho.
#[derive(IntoElement, Default)]
pub struct EmptyContent {
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl EmptyContent {
    pub fn new() -> Self {
        Self::default()
    }
}

impl ParentElement for EmptyContent {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for EmptyContent {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for EmptyContent {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .flex()
            .w_full()
            .min_w_0()
            .max_w(px(384.))
            .flex_col()
            .items_center()
            .gap(px(16.))
            // `text-balance`
            .text_balance()
            .text_size(px(14.))
            .line_height(px(20.))
            .refine_style(&self.style)
            .children(self.children)
    }
}
