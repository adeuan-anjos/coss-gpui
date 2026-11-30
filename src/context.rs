//! Contexto de desenho: o `React.Context` com que as partes do Base UI leem a
//! raiz (`ProgressValue` e `ProgressIndicator` leem o valor do `Progress`; o
//! `SliderValue`, o do `Slider`).
//!
//! Infraestrutura (não é um componente do coss). Um componente do GPUI é
//! desenhado (`RenderOnce::render`) quando o elemento em volta pede o layout
//! dos filhos, não quando é criado. [`Provider`] guarda o valor numa pilha
//! enquanto o filho dele pede layout, se prepara e se pinta, e as partes
//! dentro dele, a qualquer profundidade, o leem com [`current`]. É a mesma
//! ideia do `PressedScope` do Button, para qualquer tipo.

use std::any::Any;
use std::cell::RefCell;
use std::rc::Rc;

use crate::kit::{
    AnyElement, App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, LayoutId,
    Pixels, Window,
};

thread_local! {
    static STACK: RefCell<Vec<Rc<dyn Any>>> = const { RefCell::new(Vec::new()) };
}

/// O valor de tipo `T` do [`Provider`] mais próximo em volta, durante o
/// desenho; `None` fora de um.
pub(crate) fn current<T: 'static>() -> Option<Rc<T>> {
    STACK.with(|stack| {
        stack
            .borrow()
            .iter()
            .rev()
            .find_map(|value| value.clone().downcast::<T>().ok())
    })
}

/// Fornece `value` às partes desenhadas dentro de `child`.
pub(crate) struct Provider {
    value: Rc<dyn Any>,
    child: AnyElement,
}

impl Provider {
    pub(crate) fn new<T: 'static>(value: T, child: AnyElement) -> Self {
        Self {
            value: Rc::new(value),
            child,
        }
    }
}

/// Executa `f` com `value` no alto da pilha.
fn with_value<R>(value: &Rc<dyn Any>, f: impl FnOnce() -> R) -> R {
    STACK.with(|stack| stack.borrow_mut().push(value.clone()));
    let result = f();
    STACK.with(|stack| stack.borrow_mut().pop());
    result
}

impl Element for Provider {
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
        let value = self.value.clone();
        (
            with_value(&value, || self.child.request_layout(window, cx)),
            (),
        )
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        // Listas virtuais desenham os itens só aqui.
        let value = self.value.clone();
        with_value(&value, || self.child.prepaint(window, cx));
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
        let value = self.value.clone();
        with_value(&value, || self.child.paint(window, cx));
    }
}

#[cfg(test)]
mod tests {
    use std::any::Any;
    use std::rc::Rc;

    use super::{current, with_value};

    #[test]
    fn the_nearest_provider_wins_and_leaves_on_exit() {
        let outer: Rc<dyn Any> = Rc::new(1u32);
        let inner: Rc<dyn Any> = Rc::new(2u32);
        assert!(current::<u32>().is_none());
        with_value(&outer, || {
            assert_eq!(current::<u32>().as_deref(), Some(&1));
            with_value(&inner, || {
                assert_eq!(current::<u32>().as_deref(), Some(&2));
                // Outro tipo continua no de fora.
                assert!(current::<&str>().is_none());
            });
            assert_eq!(current::<u32>().as_deref(), Some(&1));
        });
        assert!(current::<u32>().is_none());
    }
}
