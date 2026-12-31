//! O campo numérico: teclado do padrão Spinbutton, texto digitado, botões que
//! repetem e o que o leitor de tela ouve.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use coss_gpui::kit::{
    Context, IntoElement, Modifiers, MouseButton, ParentElement as _, Pixels, Point, Render,
    Styled as _, Window, div, point, px, size,
};
use coss_gpui::{Form, Label, NumberField, NumberFormat};
use gpui::{TestAppContext, VisualTestContext};

type Values = Rc<RefCell<Vec<Option<f64>>>>;

struct View {
    value: Rc<Cell<Option<f64>>>,
    /// O app guarda o que o campo avisa.
    follow: bool,
    changes: Values,
    commits: Values,
    build: fn(NumberField) -> NumberField,
}

impl Render for View {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (value, follow) = (self.value.clone(), self.follow);
        let (changes, commits) = (self.changes.clone(), self.commits.clone());
        let view = cx.entity();
        let field = NumberField::new("field")
            .value(self.value.get())
            .accessibility_label("Hash")
            .on_change(move |new, _, cx| {
                changes.borrow_mut().push(new);
                if follow {
                    value.set(new);
                }
                view.update(cx, |_, cx| cx.notify());
            })
            .on_commit(move |new, _, _| commits.borrow_mut().push(new));
        div()
            .size_full()
            .child(div().w(px(200.)).child((self.build)(field)))
    }
}

struct Test<'a> {
    cx: &'a mut VisualTestContext,
    value: Rc<Cell<Option<f64>>>,
    changes: Values,
    commits: Values,
}

const MINUS: f32 = 10.;
const TEXT: f32 = 100.;
const PLUS: f32 = 190.;

fn at(x: f32) -> Point<Pixels> {
    point(px(x), px(16.))
}

fn open(
    cx: &mut TestAppContext,
    value: Option<f64>,
    follow: bool,
    build: fn(NumberField) -> NumberField,
) -> Test<'_> {
    cx.update(coss_gpui::init);
    let executor = cx.executor();
    coss_gpui::clock::set_source(Some(Box::new(move || executor.now())));
    let value = Rc::new(Cell::new(value));
    let (changes, commits) = (Values::default(), Values::default());
    let view = View {
        value: value.clone(),
        follow,
        changes: changes.clone(),
        commits: commits.clone(),
        build,
    };
    let (_, cx) = cx.add_window_view(move |_, _| view);
    cx.simulate_resize(size(px(400.), px(300.)));
    // Só uma janela ativa avisa que um campo perdeu o foco.
    cx.update(|window, _| window.activate_window());
    cx.simulate_accessibility_activation();
    let mut test = Test {
        cx,
        value,
        changes,
        commits,
    };
    test.frame(0);
    test
}

impl Test<'_> {
    fn frame(&mut self, ms: u64) {
        self.cx.executor().advance_clock(Duration::from_millis(ms));
        self.cx.run_until_parked();
        self.cx.update(|window, cx| {
            window.refresh();
            window.draw(cx).clear(cx)
        });
        self.cx.run_until_parked();
    }

    fn focus(&mut self) {
        self.cx.simulate_click(at(TEXT), Modifiers::default());
        self.frame(16);
    }

    fn keys(&mut self, keys: &str) -> Option<f64> {
        for key in keys.split(' ') {
            self.cx.simulate_keystrokes(key);
            self.frame(16);
        }
        self.value.get()
    }

    fn replace(&mut self, text: &str) {
        self.keys("ctrl-a");
        self.cx.simulate_input(text);
        self.frame(16);
    }

    fn tree(&mut self) -> String {
        self.frame(16);
        self.cx
            .update(|window, _| window.debug_a11y_tree_json())
            .expect("sem árvore")
    }

    fn down(&mut self, x: f32) {
        self.cx
            .simulate_mouse_down(at(x), MouseButton::Left, Modifiers::default());
        self.frame(0);
    }

    fn up(&mut self, x: f32) {
        self.cx
            .simulate_mouse_up(at(x), MouseButton::Left, Modifiers::default());
        self.frame(0);
    }
}

fn hash(field: NumberField) -> NumberField {
    field
        .min(1.)
        .max(16_384.)
        .large_step(100.)
        .format(NumberFormat::pt_br())
}

#[gpui::test]
fn the_keys_follow_the_spinbutton_pattern(cx: &mut TestAppContext) {
    let mut test = open(cx, Some(1024.), true, hash);
    test.focus();
    assert_eq!(test.keys("up"), Some(1025.));
    assert_eq!(test.keys("down down"), Some(1023.));
    assert_eq!(test.keys("pageup"), Some(1123.));
    assert_eq!(test.keys("pagedown pagedown"), Some(923.));
    assert_eq!(test.keys("shift-up"), Some(1023.));
    assert_eq!(test.keys("shift-down"), Some(923.));
    assert_eq!(test.keys("home"), Some(1.));
    assert_eq!(test.keys("down"), Some(1.), "não passa do mínimo");
    assert_eq!(test.keys("end"), Some(16_384.));
    assert_eq!(test.keys("pageup"), Some(16_384.), "não passa do máximo");
    assert_eq!(*test.changes.borrow(), *test.commits.borrow());
    assert_eq!(test.changes.borrow().len(), 10, "um limite não avisa");
}

#[gpui::test]
fn typed_text_counts_on_enter_and_on_leaving(cx: &mut TestAppContext) {
    let mut test = open(cx, Some(16.), true, hash);
    test.focus();
    test.replace("2.048");
    assert_eq!(test.value.get(), Some(16.), "digitando, ainda não vale");
    assert_eq!(test.keys("enter"), Some(2048.));
    // Fora do limite, o mais perto; o que não é número volta.
    test.replace("99999");
    assert_eq!(test.keys("enter"), Some(16_384.));
    test.replace("abc");
    assert_eq!(test.keys("enter"), Some(16_384.));
    assert!(test.tree().contains("16.384"), "o texto voltou");
    test.replace("64");
    test.cx
        .simulate_click(point(px(300.), px(200.)), Modifiers::default());
    test.frame(16);
    test.frame(16);
    assert_eq!(test.value.get(), Some(64.), "sair do campo confirma");
    assert_eq!(
        *test.commits.borrow(),
        [Some(2048.), Some(16_384.), Some(64.)]
    );
}

#[gpui::test]
fn a_step_starts_from_what_is_typed(cx: &mut TestAppContext) {
    let mut test = open(cx, Some(16.), true, hash);
    test.focus();
    test.replace("300");
    assert_eq!(test.keys("up"), Some(301.));
}

#[gpui::test]
fn an_empty_field_is_none_and_starts_at_the_minimum(cx: &mut TestAppContext) {
    let mut test = open(cx, Some(16.), true, hash);
    test.focus();
    test.keys("ctrl-a backspace");
    assert_eq!(test.keys("enter"), None);
    assert_eq!(test.keys("up"), Some(1.));
}

#[gpui::test]
fn the_app_may_refuse_a_value(cx: &mut TestAppContext) {
    let mut test = open(cx, Some(16.), false, hash);
    test.focus();
    test.keys("up");
    assert_eq!(*test.changes.borrow(), [Some(17.)]);
    let tree = test.tree();
    assert!(
        tree.contains("\"16\"") && !tree.contains("\"17\""),
        "{tree}"
    );
}

#[gpui::test]
fn holding_a_button_repeats_until_released_or_at_the_limit(cx: &mut TestAppContext) {
    let mut test = open(cx, Some(5.), true, |field| field.min(0.).max(10.));
    test.down(PLUS);
    assert_eq!(test.value.get(), Some(6.), "o aperto já anda");
    test.frame(450);
    assert_eq!(
        test.value.get(),
        Some(6.),
        "a repetição espera 400 ms e um intervalo"
    );
    test.frame(10);
    assert_eq!(test.value.get(), Some(7.));
    test.frame(60);
    assert_eq!(test.value.get(), Some(8.));
    assert!(test.commits.borrow().is_empty(), "segurando, não terminou");
    // Solto fora do campo, também para.
    test.up(350.);
    test.frame(500);
    assert_eq!(test.value.get(), Some(8.));
    assert_eq!(*test.commits.borrow(), [Some(8.)]);

    test.down(MINUS);
    test.frame(460);
    for _ in 0..20 {
        test.frame(60);
    }
    test.up(MINUS);
    assert_eq!(test.value.get(), Some(0.));
    assert_eq!(*test.commits.borrow(), [Some(8.), Some(0.)]);
    // O foco ficou no texto: as setas andam.
    assert_eq!(test.keys("up"), Some(1.));
}

#[gpui::test]
fn a_button_at_the_limit_does_not_take_the_focus(cx: &mut TestAppContext) {
    let mut test = open(cx, Some(1.), true, hash);
    test.down(MINUS);
    test.up(MINUS);
    assert_eq!(test.keys("up"), Some(1.), "o campo não tem o foco");
    test.down(PLUS);
    test.up(PLUS);
    assert_eq!(test.keys("up"), Some(3.));
}

#[gpui::test]
fn a_disabled_field_does_nothing(cx: &mut TestAppContext) {
    let mut test = open(cx, Some(5.), true, |field| field.disabled(true));
    test.focus();
    test.keys("up home end");
    test.down(PLUS);
    test.frame(1000);
    test.up(PLUS);
    assert!(test.changes.borrow().is_empty());
}

#[gpui::test]
fn dragging_the_label_moves_the_value(cx: &mut TestAppContext) {
    let mut test = open(cx, Some(5.), true, |field| {
        field.min(0.).max(10.).scrub_label("Quantity")
    });
    let y = |x: f32| point(px(x), px(8.));
    let none = Modifiers::default();
    test.cx.simulate_mouse_down(y(10.), MouseButton::Left, none);
    test.cx
        .simulate_mouse_move(y(16.), Some(MouseButton::Left), none);
    test.frame(0);
    assert_eq!(test.value.get(), Some(10.), "seis passos, até o limite");
    test.cx
        .simulate_mouse_move(y(-90.), Some(MouseButton::Left), none);
    test.frame(0);
    assert_eq!(test.value.get(), Some(0.));
    test.cx.simulate_mouse_up(y(-90.), MouseButton::Left, none);
    test.frame(0);
    assert_eq!(*test.commits.borrow(), [Some(0.)]);
}

#[gpui::test]
fn a_screen_reader_hears_the_number_and_its_limits(cx: &mut TestAppContext) {
    let mut test = open(cx, Some(1024.), true, |field| {
        hash(field).button_labels("Diminuir", "Aumentar")
    });
    test.focus();
    let tree = test.tree().to_lowercase();
    for part in [
        "spinbutton",
        "hash",
        "1.024",
        "16384",
        "diminuir",
        "aumentar",
    ] {
        assert!(tree.contains(part), "falta {part:?} em {tree}");
    }
}

/// Os passos de um arrasto do rótulo de 6 px, em movimentos de `by` px.
fn scrubbed(cx: &mut TestAppContext, by: f32, shift: bool) -> Option<f64> {
    let mut test = open(cx, Some(5.), true, |field| field.scrub_label("Quantity"));
    let modifiers = Modifiers {
        shift,
        ..Default::default()
    };
    let y = |x: f32| point(px(x), px(8.));
    test.cx
        .simulate_mouse_down(y(10.), MouseButton::Left, modifiers);
    for step in 1..=(6. / by).round() as usize {
        test.cx.simulate_mouse_move(
            y(10. + by * step as f32),
            Some(MouseButton::Left),
            modifiers,
        );
        test.frame(0);
    }
    test.value.get()
}

#[gpui::test]
fn a_fast_drag_of_the_label_moves_a_step_per_pixel(cx: &mut TestAppContext) {
    assert_eq!(scrubbed(cx, 6., false), Some(11.));
}

#[gpui::test]
fn a_slow_drag_of_the_label_moves_a_step_every_two_pixels(cx: &mut TestAppContext) {
    assert_eq!(scrubbed(cx, 1., false), Some(8.));
}

#[gpui::test]
fn dragging_the_label_with_shift_takes_the_large_step(cx: &mut TestAppContext) {
    assert_eq!(scrubbed(cx, 6., true), Some(65.));
}

#[gpui::test]
fn a_drag_in_fractions_of_a_pixel_keeps_whole_steps(cx: &mut TestAppContext) {
    let value = scrubbed(cx, 0.75, false).unwrap();
    assert!(value > 5. && value.fract() == 0., "{value}");
}

#[gpui::test]
fn an_empty_field_starts_at_the_value_nearest_zero(cx: &mut TestAppContext) {
    let mut test = open(cx, None, true, |field| field.min(-10.).max(10.));
    test.focus();
    assert_eq!(test.keys("up"), Some(0.));
}

#[gpui::test]
fn an_empty_field_below_zero_starts_at_the_maximum(cx: &mut TestAppContext) {
    let mut test = open(cx, None, true, |field| field.min(-100.).max(-1.));
    test.focus();
    assert_eq!(test.keys("up"), Some(-1.));
}

#[gpui::test]
fn too_many_digits_are_not_a_number(cx: &mut TestAppContext) {
    let mut test = open(cx, Some(7.), true, |field| field);
    test.focus();
    test.replace(&"9".repeat(400));
    assert_eq!(test.keys("enter"), Some(7.));
    // Finito, mas além dos inteiros exatos: o limite deles.
    test.replace(&"9".repeat(30));
    assert_eq!(test.keys("enter"), Some(9_007_199_254_740_991.));
}

#[gpui::test]
fn what_is_not_finite_does_not_count(cx: &mut TestAppContext) {
    let mut test = open(cx, Some(7.), true, |field| {
        field
            .step(f64::NAN)
            .large_step(f64::INFINITY)
            .min(f64::NAN)
            .max(f64::NAN)
    });
    test.focus();
    assert_eq!(test.keys("up pageup"), Some(18.), "os passos padrão");
}

#[gpui::test]
fn the_value_rounds_to_the_decimals_asked_for(cx: &mut TestAppContext) {
    let mut test = open(cx, Some(1.), true, |field| {
        field.format(NumberFormat::default().decimals(0, 0))
    });
    test.focus();
    test.replace("2.5");
    assert_eq!(test.keys("enter"), Some(3.));
    assert!(test.tree().contains("\"3\""));
}

#[gpui::test]
fn without_decimals_the_value_keeps_every_digit(cx: &mut TestAppContext) {
    let mut test = open(cx, Some(1.), true, |field| field);
    test.focus();
    test.replace("2.123456");
    assert_eq!(test.keys("enter"), Some(2.123456));
}

#[gpui::test]
fn a_tiny_step_moves(cx: &mut TestAppContext) {
    let mut test = open(cx, Some(0.), true, |field| field.step(1e-16));
    test.focus();
    assert_eq!(test.keys("up up up"), Some(3e-16));
}

#[gpui::test]
fn holding_stops_outside_the_button_and_goes_on_inside(cx: &mut TestAppContext) {
    let mut test = open(cx, Some(5.), true, |field| field);
    let left = Some(MouseButton::Left);
    let none = Modifiers::default();
    test.down(PLUS);
    test.cx
        .simulate_mouse_move(point(px(350.), px(250.)), left, none);
    test.frame(460);
    test.frame(500);
    assert_eq!(test.value.get(), Some(6.), "fora, parado");
    test.cx.simulate_mouse_move(at(PLUS), left, none);
    test.frame(0);
    assert_eq!(test.value.get(), Some(7.), "de volta, já anda");
    test.frame(460);
    assert_eq!(test.value.get(), Some(8.));
    test.cx
        .simulate_mouse_move(point(px(350.), px(250.)), left, none);
    test.up(350.);
    assert_eq!(*test.commits.borrow(), [Some(8.)], "soltar fora termina");
    test.cx.simulate_mouse_move(at(PLUS), None, none);
    test.frame(460);
    assert_eq!(test.value.get(), Some(8.));
}

/// Clica em `to` com o campo desabilitado, embaixo de um rótulo; diz se algo
/// ficou com o foco.
fn focus_when_disabled(cx: &mut TestAppContext, x: f32, y: f32) -> bool {
    let test = open(cx, Some(5.), true, |field| {
        field.disabled(true).label(Label::new("Quantity"))
    });
    test.cx
        .simulate_click(point(px(x), px(y)), Modifiers::default());
    test.cx.run_until_parked();
    test.cx.update(|window, cx| window.focused(cx).is_some())
}

#[gpui::test]
fn the_label_of_a_disabled_field_does_not_focus_it(cx: &mut TestAppContext) {
    assert!(!focus_when_disabled(cx, 20., 8.));
}

#[gpui::test]
fn the_buttons_of_a_disabled_field_do_not_focus_it(cx: &mut TestAppContext) {
    assert!(!focus_when_disabled(cx, PLUS, 40.));
}

#[gpui::test]
fn the_text_of_a_disabled_field_does_not_focus_it(cx: &mut TestAppContext) {
    // `pointer-events-none`: nem o editor, que também aceitaria o foco.
    assert!(!focus_when_disabled(cx, TEXT, 40.));
}

/// Quantas vezes o leitor de tela pode clicar, somar ou diminuir.
fn actions(test: &mut Test) -> usize {
    let tree = test.tree();
    ["\"Click\"", "\"Increment\"", "\"Decrement\""]
        .iter()
        .map(|action| tree.matches(action).count())
        .sum()
}

#[gpui::test]
fn a_screen_reader_cannot_change_a_disabled_field(cx: &mut TestAppContext) {
    let mut test = open(cx, Some(5.), true, |field| field.disabled(true));
    assert_eq!(actions(&mut test), 0);
}

#[gpui::test]
fn a_screen_reader_cannot_press_a_button_at_the_limit(cx: &mut TestAppContext) {
    let mut test = open(cx, Some(1.), true, hash);
    assert_eq!(actions(&mut test), 3, "sem o clique do botão de menos");
    test.focus();
    test.keys("up");
    assert_eq!(actions(&mut test), 4);
}

/// O campo num formulário que envia o valor guardado pelo app.
struct InForm {
    value: Rc<Cell<Option<f64>>>,
    sent: Values,
}

impl Render for InForm {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (set, get) = (self.value.clone(), self.value.clone());
        let (sent, view) = (self.sent.clone(), cx.entity());
        div().size_full().child(
            Form::new("form")
                .on_submit(move |_, _| sent.borrow_mut().push(get.get()))
                .child(NumberField::new("field").value(self.value.get()).on_change(
                    move |new, _, cx| {
                        set.set(new);
                        view.update(cx, |_, cx| cx.notify());
                    },
                )),
        )
    }
}

#[gpui::test]
fn enter_sends_the_form_with_what_was_typed(cx: &mut TestAppContext) {
    cx.update(coss_gpui::init);
    let value = Rc::new(Cell::new(Some(10.)));
    let sent = Values::default();
    let view = InForm {
        value: value.clone(),
        sent: sent.clone(),
    };
    let (_, cx) = cx.add_window_view(move |_, _| view);
    cx.simulate_resize(size(px(400.), px(300.)));
    cx.update(|window, _| window.activate_window());
    let mut test = Test {
        cx,
        value,
        changes: Values::default(),
        commits: Values::default(),
    };
    test.frame(0);
    test.focus();
    test.replace("25");
    test.keys("enter");
    assert_eq!(*sent.borrow(), [Some(25.)]);
}
