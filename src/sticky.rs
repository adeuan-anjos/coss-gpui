//! `position: sticky` com `top` (o GPUI não tem posição grudenta).
//!
//! Infraestrutura (não é um componente do coss): o `sticky` do CSS, que o
//! coss usa em classes (`sticky top-4` da [`crate::ChatDatePill`]).
//!
//! O elemento fica no lugar dele no layout (invisível, guardando o espaço) e
//! uma cópia é desenhada por cima do resto (`defer_draw`), recortada pela área
//! rolável em volta, na posição que o navegador daria: nunca acima do lugar
//! dele, grudada a `top` px do alto da área visível e empurrada para cima
//! quando o fim do contêiner (o bloco que a contém, medido com
//! [`PopupReference::measure`]) chega.
//!
//! ```ignore
//! let group = PopupReference::new();
//! div().relative().flex().flex_col()
//!     .child(group.measure())
//!     .child(Sticky::new(&group, 16., || ChatDatePill::new("Today").into_any_element()))
//!     .children(messages)
//! ```
//!
//! O contêiner precisa vir antes no desenho (o `measure` como primeiro filho),
//! para a caixa dele valer no mesmo quadro.

use crate::base_popup::PopupReference;
use crate::kit::{
    AnyElement, App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, IntoElement,
    LayoutId, ParentElement as _, Pixels, Position, Style, Styled as _, Window, div, point, px,
};

/// Um elemento com `position: sticky; top: <top>px`.
pub struct Sticky {
    container: PopupReference,
    top: f32,
    placeholder: AnyElement,
    copy: Option<AnyElement>,
}

impl Sticky {
    /// `build` cria o elemento duas vezes: o lugar no layout (invisível) e a
    /// cópia grudada.
    pub fn new(container: &PopupReference, top: f32, build: impl Fn() -> AnyElement) -> Self {
        Self {
            container: container.clone(),
            top,
            placeholder: div().invisible().child(build()).into_any_element(),
            // Posicionada por cima do lugar dele, sem ocupar espaço; o desenho
            // é adiado (`defer_draw`) com o deslocamento grudado.
            copy: Some(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .w_full()
                    .child(build())
                    .into_any_element(),
            ),
        }
    }
}

/// A posição vertical (na janela) do elemento grudento: `natural` é onde ele
/// fica no layout, `height` a altura, `viewport_top` o alto da área visível e
/// `container_bottom` o fim do bloco que o contém.
pub fn sticky_y(
    natural: f32,
    height: f32,
    viewport_top: f32,
    top: f32,
    container_bottom: Option<f32>,
) -> f32 {
    let mut y = natural.max(viewport_top + top);
    if let Some(bottom) = container_bottom {
        y = y.min(bottom - height);
    }
    y.max(natural)
}

impl Element for Sticky {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let placeholder = self.placeholder.request_layout(window, cx);
        let mut children = vec![placeholder];
        if let Some(copy) = self.copy.as_mut() {
            children.push(copy.request_layout(window, cx));
        }
        let style = Style {
            position: Position::Relative,
            ..Style::default()
        };
        (window.request_layout(style, children, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.placeholder.prepaint(window, cx);
        let mask = window.content_mask();
        let y = sticky_y(
            f32::from(bounds.origin.y),
            f32::from(bounds.size.height),
            f32::from(mask.bounds.origin.y),
            self.top,
            self.container
                .bounds()
                .map(|c| f32::from(c.origin.y + c.size.height)),
        );
        // `z-20`: por cima das mensagens, recortado pela área rolável.
        if let Some(copy) = self.copy.take() {
            let offset = window.element_offset() + point(px(0.), px(y) - bounds.origin.y);
            // Dentro de uma gaveta, acima da camada dela.
            let priority = crate::drawer::layer_priority() + 1;
            window.defer_draw(copy, offset, priority, Some(mask));
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.placeholder.paint(window, cx);
    }
}

#[cfg(test)]
mod tests {
    use super::sticky_y;

    #[test]
    fn sticks_below_the_top_and_stops_at_the_container_end() {
        // No lugar enquanto está abaixo do alto + 16.
        assert_eq!(sticky_y(100., 24., 0., 16., Some(500.)), 100.);
        // Rolou: gruda a 16 px do alto da área visível.
        assert_eq!(sticky_y(100., 24., 200., 16., Some(500.)), 216.);
        // O fim do contêiner empurra para cima.
        assert_eq!(sticky_y(100., 24., 480., 16., Some(500.)), 476.);
        // Nunca acima do lugar dele.
        assert_eq!(sticky_y(100., 24., 480., 16., Some(110.)), 100.);
    }
}
