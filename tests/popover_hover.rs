//! O foco e o aperto do popover com `openOnHover`, sem janela. Fora de `src/`
//! porque os estilos da cena de teste contariam como conversão do
//! `popover.tsx` em `tests/classes.rs`.

use std::cell::Cell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use coss_gpui::button::Button;
use coss_gpui::kit::{
    Context, FocusHandle, InteractiveElement as _, IntoElement, KeyDownEvent, Keystroke, Modifiers,
    ParentElement as _, Render, Styled as _, Window, div, point, px,
};
use coss_gpui::popover::Popover;

struct View {
    open: Rc<Cell<bool>>,
    inside: FocusHandle,
}

impl Render for View {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let open = self.open.clone();
        let inside = self.inside.clone();
        // `items_start`: o gatilho no tamanho dele, com espaço para o popup.
        div().size_full().flex().items_start().child(
            Popover::new("hover", Button::new("trigger").label("Open"))
                .open_on_hover(true)
                .delay(Duration::ZERO)
                .on_open_change(move |now, _, _| open.set(now))
                .content(move |_, _, _| div().track_focus(&inside).size(px(20.))),
        )
    }
}

/// Aberto pelo hover, o foco não entra; o aperto até 500 ms depois só fixa
/// e leva o foco ao primeiro focável, que Esc devolve ao gatilho; passados
/// os 500 ms, o aperto fecha.
#[gpui::test]
fn a_press_after_the_hover_pins_then_closes(cx: &mut gpui::TestAppContext) {
    cx.update(coss_gpui::init);
    let clock = Rc::new(Cell::new(Instant::now()));
    let source = clock.clone();
    coss_gpui::clock::set_source(Some(Box::new(move || source.get())));
    let open = Rc::new(Cell::new(false));
    let inside = cx.update(|cx| cx.focus_handle().tab_stop(true));
    let (_, cx) = cx.add_window_view({
        let (open, inside) = (open.clone(), inside.clone());
        move |_, _| View { open, inside }
    });
    let draw = |cx: &mut gpui::VisualTestContext| {
        for _ in 0..2 {
            cx.update(|window, cx| {
                window.simulate_next_frame(cx);
                window.refresh();
                window.draw(cx).clear(cx);
            });
            cx.run_until_parked();
        }
    };
    let key = |cx: &mut gpui::VisualTestContext, key: &'static str| {
        cx.simulate_event(KeyDownEvent {
            keystroke: Keystroke::parse(key).expect("tecla"),
            is_held: false,
            prefer_character_input: false,
        });
    };
    let (at, away) = (point(px(20.), px(12.)), point(px(400.), px(400.)));
    draw(cx);

    cx.simulate_mouse_move(at, None, Modifiers::default());
    draw(cx);
    assert!(open.get(), "o hover não abriu");
    assert!(!cx.update(|window, _| inside.is_focused(window)));

    cx.simulate_click(at, Modifiers::default());
    draw(cx);
    assert!(open.get(), "o aperto logo depois do hover fechou");
    assert!(
        cx.update(|window, _| inside.is_focused(window)),
        "fixado, o foco não entrou no popup"
    );

    key(cx, "escape");
    draw(cx);
    assert!(!open.get(), "Esc não fechou");
    key(cx, "enter");
    draw(cx);
    assert!(open.get(), "o foco não voltou ao gatilho");
    key(cx, "escape");
    draw(cx);

    cx.simulate_mouse_move(away, None, Modifiers::default());
    draw(cx);
    cx.simulate_mouse_move(at, None, Modifiers::default());
    draw(cx);
    assert!(open.get(), "o hover não reabriu");
    clock.set(clock.get() + Duration::from_millis(600));
    cx.simulate_click(at, Modifiers::default());
    draw(cx);
    assert!(!open.get(), "o aperto 600 ms depois do hover não fechou");
    coss_gpui::clock::set_source(None);
}
