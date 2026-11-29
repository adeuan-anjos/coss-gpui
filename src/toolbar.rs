//! Toolbar — `apps/ui/registry/default/ui/toolbar.tsx` do coss ui.
//!
//! O comportamento (papel `toolbar`, foco que anda pelas setas e dá a volta
//! nas pontas, `loopFocus` do Base UI) vem do `Toolbar` do `gpui-base`; o
//! coss-gpui só põe o visual:
//!
//! - `Toolbar`: `relative flex gap-2 rounded-xl border bg-card
//!   not-dark:bg-clip-padding p-1 text-card-foreground`;
//! - `ToolbarGroup`: `flex items-center gap-1`;
//! - `ToolbarSeparator`: `shrink-0 bg-border`, vertical `my-1.5 w-px`
//!   esticado na altura (horizontal: `my-0.5 h-px w-full`) — a
//!   [`Separator`](crate::Separator) com essas margens. No original:
//!   `data-[orientation=horizontal]:h-px data-[orientation=horizontal]:w-full
//!   data-[orientation=vertical]:w-px
//!   data-[orientation=vertical]:not-[[class^='h-']]:not-[[class*='_h-']]:self-stretch`;
//! - `ToolbarButton`: sem classe própria; no coss ele *é* o botão passado no
//!   `render` (`<Button>`, `<Toggle>`, `<ToggleGroupItem>`). Aqui o próprio
//!   botão portado entra como filho e a navegação pelas setas o encontra pelo
//!   foco, então não há tipo `ToolbarButton`.
//!
//! Classes do chamador (`className`) entram pelos métodos de estilo, que
//! valem por cima: o `ChatMessageActionToolbar` usa
//! `.gap_0().rounded_full().bg(transparent()).p(px(2.))`.
//!
//! ```ignore
//! Toolbar::new("format")
//!     .child(ToolbarGroup::new("align").child(Toggle::new("bold").icon(IconName::Bold)))
//!     .child(ToolbarSeparator::vertical())
//!     .child(Button::new("save").label("Save"));
//! ```

use crate::kit::{
    AnyElement, App, Axis, ElementId, InteractiveElement, Interactivity, IntoElement,
    ParentElement, RenderOnce, SharedString, StatefulInteractiveElement, StyleRefinement, Styled,
    Window,
    base::{StyledExt as _, Toolbar as BaseToolbar, ToolbarGroup as BaseToolbarGroup},
    prelude::FluentBuilder as _,
    px,
};
use crate::separator::{Orientation, Separator};
use crate::theme::{ActiveTheme, radius};

/// Toolbar (`data-slot="toolbar"`).
#[derive(IntoElement)]
pub struct Toolbar {
    base: BaseToolbar,
    axis: Axis,
    label: Option<SharedString>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl Toolbar {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            base: BaseToolbar::new(id),
            axis: Axis::Horizontal,
            label: None,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// `orientation="vertical"`: os itens em coluna e as setas ↑/↓.
    pub fn vertical(mut self) -> Self {
        self.axis = Axis::Vertical;
        self
    }

    /// `aria-label`.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// `disabled`: as setas não andam (os botões continuam do dono).
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.base = self.base.disabled(disabled);
        self
    }
}

impl ParentElement for Toolbar {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for Toolbar {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl InteractiveElement for Toolbar {
    fn interactivity(&mut self) -> &mut Interactivity {
        self.base.interactivity()
    }
}

impl StatefulInteractiveElement for Toolbar {}

impl RenderOnce for Toolbar {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let vertical = self.axis == Axis::Vertical;
        self.base
            .axis(self.axis)
            .relative()
            .flex()
            .when(vertical, |this| this.flex_col())
            .gap(px(8.))
            .rounded(px(radius::XL))
            .border_1()
            .border_color(theme.border)
            .bg(theme.card)
            .p(px(4.))
            .text_color(theme.card_foreground)
            .when_some(self.label, |this, label| this.aria_label(label))
            .refine_style(&self.style)
            .children(self.children)
    }
}

/// `ToolbarGroup`: `flex items-center gap-1`.
#[derive(IntoElement)]
pub struct ToolbarGroup {
    base: BaseToolbarGroup,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl ToolbarGroup {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            base: BaseToolbarGroup::new(id),
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Nome do grupo para leitores de tela.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.base = self.base.label(label);
        self
    }
}

impl ParentElement for ToolbarGroup {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for ToolbarGroup {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for ToolbarGroup {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        self.base
            .flex()
            .items_center()
            .gap(px(4.))
            .refine_style(&self.style)
            .children(self.children)
    }
}

/// `ToolbarSeparator`: a [`Separator`] com as margens da barra
/// (`data-[orientation=vertical]:my-1.5`, `data-[orientation=horizontal]:my-0.5`).
/// A orientação é a da linha: numa barra horizontal, a linha é vertical.
pub struct ToolbarSeparator;

impl ToolbarSeparator {
    /// Linha vertical, para barras horizontais.
    pub fn vertical() -> Separator {
        Separator::new(Orientation::Vertical).my(px(6.))
    }

    /// Linha horizontal, para barras verticais.
    pub fn horizontal() -> Separator {
        Separator::new(Orientation::Horizontal).my(px(2.))
    }
}
