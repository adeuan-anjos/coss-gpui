//! Navegação por setas de um grupo de itens focáveis, como o `CompositeRoot`
//! do Base UI (usado pelo Toggle Group e pelo Segmented Control).
//!
//! Só um item fica na ordem do Tab, o "destacado": no começo o primeiro
//! habilitado, depois o último que recebeu foco. As setas da orientação do
//! grupo movem o foco (sem pressionar), pulando os desabilitados e dando a
//! volta nas pontas (`loopFocus`, ligado por padrão); Home e End vão ao
//! primeiro e ao último. Fora da orientação, a tecla segue adiante.

use crate::kit::{App, Div, FocusHandle, InteractiveElement, KeyBinding, Stateful, Window};
use crate::separator::Orientation;

crate::kit::actions!(
    coss_composite,
    [ArrowLeft, ArrowRight, ArrowUp, ArrowDown, Home, End]
);

const CONTEXT: &str = "CossComposite";

pub(crate) fn init(cx: &mut App) {
    let context = Some(CONTEXT);
    cx.bind_keys([
        KeyBinding::new("left", ArrowLeft, context),
        KeyBinding::new("right", ArrowRight, context),
        KeyBinding::new("up", ArrowUp, context),
        KeyBinding::new("down", ArrowDown, context),
        KeyBinding::new("home", Home, context),
        KeyBinding::new("end", End, context),
    ]);
}

/// Os itens do grupo, na ordem.
#[derive(Clone)]
pub(crate) struct Items {
    pub handles: Vec<FocusHandle>,
    pub disabled: Vec<bool>,
}

impl Items {
    fn focused(&self, window: &Window) -> Option<usize> {
        self.handles.iter().position(|h| h.is_focused(window))
    }

    fn first_enabled(&self) -> Option<usize> {
        self.disabled.iter().position(|d| !d)
    }

    fn last_enabled(&self) -> Option<usize> {
        self.disabled.iter().rposition(|d| !d)
    }

    /// O próximo habilitado a partir de `from` no sentido `step` (±1).
    fn step(&self, from: usize, step: isize, looping: bool) -> Option<usize> {
        let n = self.handles.len() as isize;
        let mut i = from as isize;
        for _ in 0..n {
            i += step;
            if i < 0 || i >= n {
                if !looping {
                    return None;
                }
                i = i.rem_euclid(n);
            }
            if !self.disabled[i as usize] {
                return Some(i as usize);
            }
        }
        None
    }

    /// O item que fica na ordem do Tab: o destacado, ou o primeiro
    /// habilitado se ele sumiu ou ficou desabilitado.
    pub fn tab_stop(&self, highlighted: usize) -> Option<usize> {
        if highlighted < self.disabled.len() && !self.disabled[highlighted] {
            Some(highlighted)
        } else {
            self.first_enabled()
        }
    }

    /// O item focado agora, para virar o destacado.
    pub fn focused_index(&self, window: &Window) -> Option<usize> {
        self.focused(window)
    }
}

enum Move {
    Back,
    Forward,
    First,
    Last,
}

/// Liga as setas ao grupo. `on_move` recebe o índice que ganhou o foco
/// (o Segmented Control com Radio Group também o seleciona).
pub(crate) fn keyboard(
    element: Stateful<Div>,
    items: Items,
    orientation: Orientation,
    looping: bool,
    home_end: bool,
    on_move: impl Fn(usize, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let on_move = std::rc::Rc::new(on_move);
    let go = move |movement: Move, window: &mut Window, cx: &mut App| {
        let Some(from) = items.focused(window) else {
            cx.propagate();
            return;
        };
        let target = match movement {
            Move::Back => items.step(from, -1, looping),
            Move::Forward => items.step(from, 1, looping),
            Move::First => items.first_enabled(),
            Move::Last => items.last_enabled(),
        };
        if let Some(target) = target {
            items.handles[target].focus(window, cx);
            // O foco já refaz as views que o mostram.
            on_move(target, window, cx);
        }
    };
    let go = std::rc::Rc::new(go);
    let horizontal = orientation == Orientation::Horizontal;
    let arrow = |movement: fn() -> Move, active: bool| {
        let go = go.clone();
        move |window: &mut Window, cx: &mut App| {
            if active {
                go(movement(), window, cx);
            } else {
                cx.propagate();
            }
        }
    };
    let (left, right) = (
        arrow(|| Move::Back, horizontal),
        arrow(|| Move::Forward, horizontal),
    );
    let (up, down) = (
        arrow(|| Move::Back, !horizontal),
        arrow(|| Move::Forward, !horizontal),
    );
    // `enableHomeAndEndKeys`: o Toggle Group liga, o Radio Group não.
    let (home, end) = (
        arrow(|| Move::First, home_end),
        arrow(|| Move::Last, home_end),
    );
    element
        .key_context(CONTEXT)
        .on_action(move |_: &ArrowLeft, window, cx| left(window, cx))
        .on_action(move |_: &ArrowRight, window, cx| right(window, cx))
        .on_action(move |_: &ArrowUp, window, cx| up(window, cx))
        .on_action(move |_: &ArrowDown, window, cx| down(window, cx))
        .on_action(move |_: &Home, window, cx| home(window, cx))
        .on_action(move |_: &End, window, cx| end(window, cx))
}
