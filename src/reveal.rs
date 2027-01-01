//! A altura que se abre e se fecha, do `CollapsiblePanel`
//! (`apps/ui/registry/default/ui/collapsible.tsx`). O `MotionReveal` do GPUI
//! Kit só aprende a altura do conteúdo depois do primeiro quadro: um painel que
//! nasce aberto era medido fechado, e numa lista virtual a linha que voltava à tela
//! empurrava o resto ao crescer. Aqui, aberto e parado, o conteúdo entra na conta do
//! layout como qualquer filho.

use crate::kit::{
    AnyElement, App, AvailableSpace, Bounds, ContentMask, Display, Element, ElementId,
    FlexDirection, GlobalElementId, InspectorElementId, LayoutId, Overflow, Pixels, Style, Window,
    px, relative, size,
};

pub(crate) struct Reveal {
    id: ElementId,
    progress: f32,
    child: AnyElement,
}

impl Reveal {
    /// `progress`: quanto se vê, de 0 a 1.
    pub(crate) fn new(id: impl Into<ElementId>, progress: f32, child: AnyElement) -> Self {
        Self {
            id: id.into(),
            progress: progress.clamp(0., 1.),
            child,
        }
    }

    /// A altura inteira do conteúdo, vista no último quadro.
    fn height(id: Option<&GlobalElementId>, set: Option<Pixels>, window: &mut Window) -> Pixels {
        let Some(id) = id else {
            return px(0.);
        };
        window.with_element_state(id, |state: Option<Pixels>, _| {
            let height = set.or(state).unwrap_or_default();
            (height, height)
        })
    }
}

impl Element for Reveal {
    /// O filho no layout, com o painel aberto e parado.
    type RequestLayoutState = Option<LayoutId>;
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        id: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Option<LayoutId>) {
        let mut style = Style {
            // As margens do conteúdo ficam dentro, como quando ele é medido à parte.
            display: Display::Flex,
            flex_direction: FlexDirection::Column,
            ..Style::default()
        };
        // Toda a largura que há, sem pedir nenhuma: o conteúdo não alarga quem está em
        // volta, aberto ou a caminho.
        style.size.width = px(0.).into();
        style.min_size.width = relative(1.).into();
        style.overflow.y = Overflow::Hidden;
        if self.progress >= 1. {
            let child = self.child.request_layout(window, cx);
            return (window.request_layout(style, [child], cx), Some(child));
        }
        let full = Self::height(id, None, window);
        style.size.height = (full * self.progress).into();
        (window.request_layout(style, None, cx), None)
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        child: &mut Option<LayoutId>,
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(child) = child {
            let height = window.layout_bounds(*child).size.height;
            Self::height(id, Some(height), window);
            window.with_content_mask(Some(ContentMask { bounds }), |window| {
                self.child.prepaint(window, cx);
            });
            return;
        }
        let space = size(
            AvailableSpace::Definite(bounds.size.width),
            AvailableSpace::MinContent,
        );
        let height = self.child.layout_as_root(space, window, cx).height;
        if Self::height(id, None, window) != height {
            Self::height(id, Some(height), window);
            window.request_animation_frame();
        }
        window.with_content_mask(Some(ContentMask { bounds }), |window| {
            self.child.prepaint_at(bounds.origin, window, cx);
        });
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut Option<LayoutId>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        window.with_content_mask(Some(ContentMask { bounds }), |window| {
            self.child.paint(window, cx);
        });
    }
}
