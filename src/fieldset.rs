//! Fieldset — `apps/ui/registry/default/ui/fieldset.tsx` do coss ui: um grupo
//! de campos com um título.
//!
//! | Parte | Classes do coss | Aqui |
//! |---|---|---|
//! | `Fieldset` | nenhuma (o `className` do exemplo) | os métodos de estilo |
//! | `FieldsetLegend` | `font-semibold text-foreground` | [`FieldsetLegend`]; o exemplo troca o peso e o tamanho |
//!
//! O texto do título dá o nome do grupo ao leitor de tela.
//!
//! - Not ported: `disabled`, que desabilitaria os campos de dentro (nenhum exemplo o usa).

use crate::kit::{
    AnyElement, App, ElementId, FontWeight, InteractiveElement as _, IntoElement, ParentElement,
    RenderOnce, Role, SharedString, StatefulInteractiveElement as _, StyleRefinement, Styled,
    Window, base::StyledExt as _, div, prelude::FluentBuilder as _,
};
use crate::theme::ActiveTheme;

/// `FieldsetLegend`.
#[derive(IntoElement)]
pub struct FieldsetLegend {
    text: SharedString,
    style: StyleRefinement,
}

impl FieldsetLegend {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            style: StyleRefinement::default(),
        }
    }
}

impl Styled for FieldsetLegend {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for FieldsetLegend {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        div()
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(cx.theme().foreground)
            .refine_style(&self.style)
            .child(self.text)
    }
}

/// `Fieldset`.
#[derive(IntoElement)]
pub struct Fieldset {
    id: ElementId,
    legend: Option<FieldsetLegend>,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl Fieldset {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            legend: None,
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    pub fn legend(mut self, legend: FieldsetLegend) -> Self {
        self.legend = Some(legend);
        self
    }
}

impl Styled for Fieldset {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for Fieldset {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Fieldset {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let name = self.legend.as_ref().map(|legend| legend.text.clone());
        div()
            .id(self.id)
            .role(Role::Group)
            .when_some(name, |this, name| this.aria_label(name))
            .refine_style(&self.style)
            .children(self.legend)
            .children(self.children)
    }
}
