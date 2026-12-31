//! Label — `apps/ui/registry/default/ui/label.tsx` do coss ui; também o
//! `FieldLabel` de `apps/ui/registry/default/ui/field.tsx` (mesmas classes,
//! ver [`crate::FieldLabel`]).
//!
//! `inline-flex items-center gap-2 font-medium text-sm/4 text-foreground`.
//! Aceita filhos (por exemplo, um checkbox antes do texto). Os métodos de
//! estilo e [`Label::hover`] fazem o papel do `className` (o cartão do
//! exemplo "Card Style" do Switch).

use crate::kit::{
    AnyElement, App, ElementId, FocusHandle, FontWeight, Hsla, InteractiveElement as _,
    IntoElement, ParentElement, RenderOnce, SharedString, StatefulInteractiveElement as _,
    StyleRefinement, Styled, Window, base::StyledExt as _, div, prelude::FluentBuilder as _, px,
};

type HoverStyle = Box<dyn Fn(StyleRefinement) -> StyleRefinement>;
use crate::theme::ActiveTheme;

#[derive(IntoElement)]
pub struct Label {
    text: Option<SharedString>,
    color: Option<Hsla>,
    children: Vec<AnyElement>,
    style: StyleRefinement,
    hover: Option<HoverStyle>,
    target: Option<FocusHandle>,
    id: Option<ElementId>,
}

impl Label {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: Some(text.into()),
            color: None,
            children: Vec::new(),
            style: StyleRefinement::default(),
            hover: None,
            target: None,
            id: None,
        }
    }

    /// O texto próprio, para dar nome ao campo.
    pub(crate) fn text(&self) -> Option<SharedString> {
        self.text.clone()
    }

    /// Label sem texto próprio, só com filhos.
    pub fn empty() -> Self {
        Self {
            text: None,
            color: None,
            children: Vec::new(),
            style: StyleRefinement::default(),
            hover: None,
            target: None,
            id: None,
        }
    }

    /// `htmlFor`: clicar no rótulo foca o campo, como o `<label>` do
    /// navegador. Use o `focus_handle` do estado do campo; precisa de
    /// [`Label::id`].
    pub fn html_for(mut self, target: FocusHandle) -> Self {
        self.target = Some(target);
        self
    }

    /// Cor do texto (padrão: `--foreground`).
    pub fn color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }

    /// Estilo no hover (`hover:` do `className`). Só funciona com
    /// [`Label::id`]: sem id, o GPUI não redesenha ao entrar e sair.
    pub fn hover(mut self, style: impl Fn(StyleRefinement) -> StyleRefinement + 'static) -> Self {
        self.hover = Some(Box::new(style));
        self
    }

    /// Id do rótulo, necessário para [`Label::hover`] e [`Label::html_for`].
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }
}

impl Styled for Label {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for Label {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Label {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let color = self.color.unwrap_or(cx.theme().foreground);
        let label = div()
            .flex()
            .items_center()
            .gap(px(8.))
            .font_weight(FontWeight::MEDIUM)
            .text_size(px(14.))
            .line_height(px(16.))
            .text_color(color)
            .refine_style(&self.style)
            .children(self.children)
            .when_some(self.text, |this, text| this.child(text));
        let Some(id) = self.id else {
            return label.into_any_element();
        };
        label
            .id(id)
            .when_some(self.hover, |this, hover| this.hover(hover))
            .when_some(self.target, |this, target| {
                // No clique completo (apertar e soltar no rótulo): no aperto, o
                // próprio campo tira o foco (clique fora dele), e focar antes
                // disso seria desfeito; soltar depois de arrastar de fora não
                // conta.
                this.on_click(move |_, window, cx| target.focus(window, cx))
            })
            .into_any_element()
    }
}
