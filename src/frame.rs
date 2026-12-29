//! Frame — `apps/ui/registry/default/ui/frame.tsx` do coss ui.
//!
//! Moldura para agrupar informações: fundo `bg-muted/72` com `p-1`, painéis
//! claros por dentro (`FramePanel`) e cabeçalho/rodapé no fundo da moldura.
//!
//! ```ignore
//! Frame::new()
//!     .header(FrameHeader::new().title("Section header").description("Brief description"))
//!     .panel(FramePanel::new().child(content))
//!     .footer(FrameFooter::new().child(footer));
//! ```
//!
//! A superfície do painel ([`panel_surface`]) e o fundo da moldura
//! ([`frame_background`]) ficam aqui e são as únicas cópias: outros
//! componentes que precisem delas (o Item) chamam estas funções.

use crate::kit::{
    AnyElement, App, FontWeight, Hsla, IntoElement, ParentElement, RenderOnce, Styled, Window, div,
    prelude::FluentBuilder as _, px,
};
use crate::style::{raised_surface, shadow_xs};
use crate::theme::{ActiveTheme, Theme, over, radius, with_alpha};

/// `rounded-2xl` (padrão do Tailwind: o coss não redefine `--radius-2xl`).
pub const FRAME_RADIUS: f32 = 16.;
/// `rounded-xl` do painel.
pub const PANEL_RADIUS: f32 = radius::XL;

/// `bg-muted/72`: o fundo da moldura.
pub fn frame_background(theme: &Theme) -> Hsla {
    with_alpha(theme.muted, 0.72)
}

/// A superfície do FramePanel, sem o padding:
/// `relative rounded-xl border bg-background bg-clip-padding shadow-xs/5` e o
/// reflexo `before:shadow-[0_1px_black/4%]` / `dark:before:shadow-[0_-1px_white/6%]`
/// ([`raised_surface`] com `bg-background`; o Card usa a mesma com `bg-card`).
///
/// `radius` permite outro raio na mesma superfície (o Item usa `rounded-xl`
/// também).
pub fn panel_surface<E: Styled + ParentElement>(this: E, theme: &Theme, radius: f32) -> E {
    raised_surface(this, theme, radius, theme.background)
}

/// O anel de foco ([`crate::style::focus_ring`]) sobre a sombra do painel:
/// no CSS, o `box-shadow` do foco soma o anel e a `shadow-xs/5`.
pub fn panel_focus_ring(theme: &Theme) -> Vec<crate::kit::BoxShadow> {
    let mut shadows = crate::style::focus_ring(theme);
    shadows.extend(shadow_xs(0.05));
    shadows
}

/// As cores da moldura e do painel para a [`crate::FolderTabs`], já sobre o
/// fundo da tela: a faixa das abas é a moldura, e a aba ativa, o painel.
#[derive(Clone, Copy)]
pub(crate) struct FolderColors {
    pub bar: Hsla,
    pub panel: Hsla,
    pub border: Hsla,
}

pub(crate) fn folder_colors(theme: &Theme) -> FolderColors {
    FolderColors {
        bar: over(frame_background(theme), theme.background),
        panel: theme.background,
        border: theme.border,
    }
}

enum Part {
    Header(FrameHeader),
    Panel(FramePanel),
    Footer(FrameFooter),
    Other(AnyElement),
}

/// Frame: `relative flex flex-col rounded-2xl bg-muted/72 p-1`; dois painéis
/// seguidos ganham `mt-1` entre eles.
#[derive(IntoElement, Default)]
pub struct Frame {
    parts: Vec<Part>,
}

impl Frame {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn header(mut self, header: FrameHeader) -> Self {
        self.parts.push(Part::Header(header));
        self
    }

    pub fn panel(mut self, panel: FramePanel) -> Self {
        self.parts.push(Part::Panel(panel));
        self
    }

    pub fn footer(mut self, footer: FrameFooter) -> Self {
        self.parts.push(Part::Footer(footer));
        self
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.parts.push(Part::Other(child.into_any_element()));
        self
    }
}

impl RenderOnce for Frame {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let mut previous_panel = false;
        let children: Vec<AnyElement> = self
            .parts
            .into_iter()
            .map(|part| {
                let is_panel = matches!(part, Part::Panel(_));
                // `*:[[data-slot=frame-panel]+[data-slot=frame-panel]]:mt-1`.
                let gap = is_panel && previous_panel;
                previous_panel = is_panel;
                let element = match part {
                    Part::Header(header) => header.into_any_element(),
                    Part::Panel(panel) => panel.into_any_element(),
                    Part::Footer(footer) => footer.into_any_element(),
                    Part::Other(element) => element,
                };
                div()
                    .when(gap, |this| this.mt(px(4.)))
                    .child(element)
                    .into_any_element()
            })
            .collect();
        div()
            .relative()
            .flex()
            .flex_col()
            .w_full()
            .rounded(px(FRAME_RADIUS))
            .bg(frame_background(&theme))
            .p(px(4.))
            .children(children)
    }
}

/// FramePanel: [`panel_surface`] com `p-5`.
#[derive(IntoElement)]
pub struct FramePanel {
    padding: f32,
    children: Vec<AnyElement>,
}

impl Default for FramePanel {
    fn default() -> Self {
        Self {
            padding: 20.,
            children: Vec::new(),
        }
    }
}

impl FramePanel {
    pub fn new() -> Self {
        Self::default()
    }

    /// Outro padding (`className="p-0"` no exemplo de painéis empilhados).
    pub fn padding(mut self, padding: f32) -> Self {
        self.padding = padding;
        self
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }
}

impl RenderOnce for FramePanel {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        panel_surface(div(), &theme, PANEL_RADIUS)
            .p(px(self.padding))
            .children(self.children)
    }
}

/// FrameHeader: `flex flex-col px-5 py-4`, com FrameTitle
/// (`font-semibold text-sm`) e FrameDescription (`text-muted-foreground
/// text-sm`).
#[derive(IntoElement, Default)]
pub struct FrameHeader {
    row: bool,
    children: Vec<AnyElement>,
}

impl FrameHeader {
    pub fn new() -> Self {
        Self::default()
    }

    /// FrameTitle.
    pub fn title(mut self, text: impl IntoElement) -> Self {
        self.children.push(FrameTitle::new(text).into_any_element());
        self
    }

    /// FrameDescription.
    pub fn description(mut self, text: impl IntoElement) -> Self {
        self.children
            .push(FrameDescription::new(text).into_any_element());
        self
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }

    /// O cabeçalho em linha do `p-frame-2` (o Frame recolhível):
    /// `className="flex-row items-center justify-between px-2 py-2"`, com o
    /// texto no começo e um botão de ícone no fim.
    pub fn row(mut self) -> Self {
        self.row = true;
        self
    }
}

impl RenderOnce for FrameHeader {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        if self.row {
            return div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .px(px(8.))
                .py(px(8.))
                .children(self.children);
        }
        div()
            .flex()
            .flex_col()
            .px(px(20.))
            .py(px(16.))
            .children(self.children)
    }
}

/// FrameTitle: `font-semibold text-sm`.
#[derive(IntoElement)]
pub struct FrameTitle {
    child: AnyElement,
}

impl FrameTitle {
    pub fn new(child: impl IntoElement) -> Self {
        Self {
            child: child.into_any_element(),
        }
    }
}

impl RenderOnce for FrameTitle {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .text_size(px(14.))
            .line_height(px(20.))
            .font_weight(FontWeight::SEMIBOLD)
            .child(self.child)
    }
}

/// FrameDescription: `text-muted-foreground text-sm`.
#[derive(IntoElement)]
pub struct FrameDescription {
    child: AnyElement,
}

impl FrameDescription {
    pub fn new(child: impl IntoElement) -> Self {
        Self {
            child: child.into_any_element(),
        }
    }
}

impl RenderOnce for FrameDescription {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        div()
            .text_size(px(14.))
            .line_height(px(20.))
            .text_color(cx.theme().muted_foreground)
            .child(self.child)
    }
}

/// FrameFooter: `px-5 py-4`.
#[derive(IntoElement, Default)]
pub struct FrameFooter {
    children: Vec<AnyElement>,
}

impl FrameFooter {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }
}

impl RenderOnce for FrameFooter {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div().px(px(20.)).py(px(16.)).children(self.children)
    }
}
