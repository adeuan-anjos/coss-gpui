//! O Command: a lista comprida, os passos na mesma janela e o limite do campo.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use coss_gpui::kit::{
    App, AppContext as _, Bounds, ClipboardItem, Context, Entity, EntityInputHandler as _,
    IntoElement, Modifiers, MouseButton, ParentElement as _, Pixels, Render, Styled as _, Window,
    canvas, div, point, px, size,
};
use coss_gpui::{
    Autocomplete, AutocompleteItem, AutocompleteState, Button, ButtonSize, Command, CommandDialog,
    CommandDialogHandle, CommandDialogPopup, CommandFooter, CommandGroup, CommandItem,
    CommandState, IconName, InputState,
};
use gpui::{TestAppContext, VisualTestContext};

type Build = Rc<dyn Fn(&Entity<CommandState>, &mut Window, &mut App) -> gpui::AnyElement>;
type Boxes = Rc<Cell<Bounds<Pixels>>>;

struct View {
    state: Entity<CommandState>,
    build: Build,
}

impl Render for View {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .child((self.build)(&self.state, window, cx))
    }
}

fn open(
    cx: &mut TestAppContext,
    build: impl Fn(&Entity<CommandState>, &mut Window, &mut App) -> gpui::AnyElement + 'static,
) -> (Entity<CommandState>, &mut VisualTestContext) {
    open_with(cx, |input| input, build)
}

fn open_with(
    cx: &mut TestAppContext,
    configure: impl FnOnce(InputState) -> InputState + 'static,
    build: impl Fn(&Entity<CommandState>, &mut Window, &mut App) -> gpui::AnyElement + 'static,
) -> (Entity<CommandState>, &mut VisualTestContext) {
    cx.update(|cx| {
        coss_gpui::kit::init(cx);
        coss_gpui::init(cx);
    });
    let executor = cx.executor();
    coss_gpui::clock::set_source(Some(Box::new(move || executor.now())));
    let kept: Rc<RefCell<Option<Entity<CommandState>>>> = Rc::default();
    let out = kept.clone();
    let (_, cx) = cx.add_window_view(move |window, cx| {
        let state = cx.new(|cx| CommandState::new(window, cx, configure));
        *out.borrow_mut() = Some(state.clone());
        View {
            state,
            build: Rc::new(build),
        }
    });
    cx.simulate_resize(size(px(900.), px(800.)));
    cx.update(|window, _| window.activate_window());
    cx.simulate_accessibility_activation();
    let state = kept.borrow_mut().take().expect("o estado");
    settle(cx);
    (state, cx)
}

fn settle(cx: &mut VisualTestContext) {
    for _ in 0..12 {
        cx.executor().advance_clock(Duration::from_millis(40));
        cx.update(|window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
        });
        cx.run_until_parked();
    }
}

fn keys(cx: &mut VisualTestContext, keys: &str) {
    for key in keys.split(' ') {
        cx.simulate_keystrokes(key);
        settle(cx);
    }
}

/// Um elemento que anota onde ficou.
fn marked(at: &Boxes, child: impl IntoElement) -> gpui::Div {
    let at = at.clone();
    div().relative().child(child).child(
        canvas(move |bounds, _, _| at.set(bounds), |_, _, _, _| {})
            .absolute()
            .top_0()
            .left_0()
            .size_full(),
    )
}

fn items(count: usize) -> impl Iterator<Item = CommandItem> {
    (0..count).map(|ix| CommandItem::new(format!("{ix}"), format!("Item {ix}")))
}

type Rows = Rc<RefCell<Vec<(String, Bounds<Pixels>)>>>;

/// O Command com `count` itens; anota os itens montados neste quadro.
fn long<'a>(
    cx: &'a mut TestAppContext,
    count: &Rc<Cell<usize>>,
    built: &Rows,
    chosen: &Rc<RefCell<String>>,
) -> (Entity<CommandState>, &'a mut VisualTestContext) {
    let (count, built, chosen) = (count.clone(), built.clone(), chosen.clone());
    let (state, cx) = open(cx, move |state, _, _| {
        built.borrow_mut().clear();
        let (built, chosen) = (built.clone(), chosen.clone());
        Command::new("long", state)
            .items(items(count.get()))
            .empty("Nada")
            .item_content(move |item, _, _| {
                let (built, label) = (built.clone(), item.label.to_string());
                div()
                    .w_full()
                    .h(px(20.))
                    .child(
                        canvas(
                            move |bounds, _, _| built.borrow_mut().push((label, bounds)),
                            |_, _, _, _| {},
                        )
                        .size_full(),
                    )
                    .into_any_element()
            })
            .on_select(move |item, _, _| *chosen.borrow_mut() = item.label.to_string())
            .into_any_element()
    });
    let input = state.read_with(cx, |state, _| state.input().clone());
    cx.update(|window, cx| input.update(cx, |input, cx| input.focus(window, cx)));
    settle(cx);
    (state, cx)
}

fn row(built: &Rows, label: &str) -> Option<Bounds<Pixels>> {
    let built = built.borrow();
    built.iter().find(|row| row.0 == label).map(|row| row.1)
}

/// A lista ocupa do campo (46) ao fim da altura do Command.
fn seen(bounds: Bounds<Pixels>) -> bool {
    bounds.top() >= px(46.) && bounds.bottom() <= px(420.)
}

#[gpui::test]
fn a_long_list_builds_only_what_shows(cx: &mut TestAppContext) {
    let (count, built, chosen) = (Rc::new(Cell::new(1000)), Rows::default(), Rc::default());
    let (state, cx) = long(cx, &count, &built, &chosen);
    let highlighted = |cx: &mut VisualTestContext| {
        state.read_with(cx, |state, _| {
            state.highlighted().map(|item| item.label.to_string())
        })
    };
    assert!(
        (8..40).contains(&built.borrow().len()),
        "{}",
        built.borrow().len()
    );
    assert_eq!(highlighted(cx).as_deref(), Some("Item 0"));

    // Para cima, dá a volta até o último, que fica à vista; e volta.
    keys(cx, "up");
    assert_eq!(highlighted(cx).as_deref(), Some("Item 999"));
    assert!(row(&built, "Item 999").is_some_and(seen));
    keys(cx, "down");
    assert!(row(&built, "Item 0").is_some_and(seen));
    for ix in 1..30 {
        keys(cx, "down");
        let label = format!("Item {ix}");
        assert_eq!(highlighted(cx).as_deref(), Some(label.as_str()));
        assert!(row(&built, &label).is_some_and(seen), "{label}");
        assert!(built.borrow().len() < 40);
    }
    // Para cima com a linha já à vista, a lista não anda.
    let before = row(&built, "Item 25").unwrap();
    keys(cx, "up up");
    assert_eq!(row(&built, "Item 25").unwrap(), before);

    // Clique e Enter escolhem a linha certa.
    let target = row(&built, "Item 24").unwrap().center();
    cx.simulate_click(target, Modifiers::default());
    settle(cx);
    assert_eq!(*chosen.borrow(), "Item 24");
}

#[gpui::test]
fn more_rows_keep_the_place_and_another_search_starts_over(cx: &mut TestAppContext) {
    let (count, built, chosen) = (Rc::new(Cell::new(100)), Rows::default(), Rc::default());
    let (state, cx) = long(cx, &count, &built, &chosen);
    for _ in 0..40 {
        cx.simulate_keystrokes("down");
    }
    settle(cx);
    let place = row(&built, "Item 40").expect("à vista");
    // A página seguinte entra embaixo.
    count.set(200);
    settle(cx);
    assert_eq!(row(&built, "Item 40"), Some(place));
    // Encolher para poucas linhas e voltar.
    count.set(10);
    settle(cx);
    assert_eq!(built.borrow().len(), 10);
    count.set(200);
    settle(cx);
    assert!(row(&built, "Item 0").is_some_and(seen));

    for _ in 0..60 {
        cx.simulate_keystrokes("down");
    }
    settle(cx);
    assert!(row(&built, "Item 0").is_none());
    cx.simulate_input("1");
    settle(cx);
    // "1", "10"…: 1, 10–19, 21, 31… e 100–199.
    assert!(row(&built, "Item 1").is_some_and(seen));
    assert!(row(&built, "Item 0").is_none());
    let first = state.read_with(cx, |state, _| state.highlighted().unwrap().label.clone());
    assert_eq!(first, "Item 1");
    keys(cx, "enter");
    assert_eq!(*chosen.borrow(), "Item 1");
}

struct Steps {
    popup: Boxes,
    footer: Boxes,
    back: Rc<Cell<usize>>,
}

/// O Command num Dialog de altura fixa, com `rows` linhas.
fn steps<'a>(
    cx: &'a mut TestAppContext,
    rows: &Rc<Cell<usize>>,
    tall: bool,
) -> (Entity<CommandState>, Steps, &'a mut VisualTestContext) {
    let seen = Steps {
        popup: Rc::default(),
        footer: Rc::default(),
        back: Rc::default(),
    };
    let (footer, back, rows) = (seen.footer.clone(), seen.back.clone(), rows.clone());
    let (state, cx) = open(cx, move |state, window, cx| {
        let dialog = CommandDialogHandle::new("steps", window, cx);
        window.use_keyed_state("opened", cx, |window, cx| dialog.open(window, cx));
        let (state, footer, back, rows) = (state.clone(), footer.clone(), back.clone(), rows.get());
        CommandDialog::new(&dialog)
            .popup(move |_, _, _| {
                let back = back.clone();
                let button = Button::new("voltar").size(ButtonSize::Xs).label("Voltar");
                let foot = CommandFooter::new();
                let foot = if tall {
                    foot.child(marked(&footer, div().h(px(60.)).w(px(60.))))
                } else {
                    foot.action(marked(&footer, button))
                };
                CommandDialogPopup::new().height(420.).child(
                    Command::new("steps", &state)
                        .items(items(rows))
                        .empty("Nada")
                        .start_button(IconName::ArrowLeft, "Passo anterior", move |_, _| {
                            back.set(back.get() + 1)
                        })
                        .footer(foot),
                )
            })
            .into_any_element()
    });
    settle(cx);
    (state, seen, cx)
}

/// O popup, pela borda de 576 px.
fn popup(cx: &mut VisualTestContext) -> Bounds<f32> {
    cx.update(|window, _| {
        let scale = window.scale_factor();
        let quads = window.painted_quads();
        let boxes = quads
            .iter()
            .map(|quad| quad.bounds.map(|value| value.as_f32() / scale));
        boxes
            .filter(|bounds| bounds.size.width == 576.)
            .max_by(|a, b| a.size.height.total_cmp(&b.size.height))
            .expect("o popup")
    })
}

#[gpui::test]
fn the_height_stays_and_the_footer_sits_at_the_bottom(cx: &mut TestAppContext) {
    let rows = Rc::new(Cell::new(0));
    let (_, seen, cx) = steps(cx, &rows, false);
    let _ = &seen.popup;
    for count in [0, 3, 12, 500] {
        rows.set(count);
        settle(cx);
        let popup = popup(cx);
        assert_eq!(popup.size.height, 420., "{count}");
        // O botão de 24 px centrado num rodapé de 45, sem aumentá-lo.
        let button = seen.footer.get();
        assert_eq!(button.size.height, px(24.));
        let below = popup.origin.y + 420. - 1. - button.bottom().as_f32();
        assert_eq!(below, 10., "{count}");
    }
    // Numa janela baixa, a altura cede.
    cx.simulate_resize(size(px(900.), px(300.)));
    settle(cx);
    assert_eq!(popup(cx).size.height, 240.);
    let below = popup(cx).origin.y + 239. - seen.footer.get().bottom().as_f32();
    assert_eq!(below, 10.);
}

#[gpui::test]
fn a_taller_footer_takes_the_room_of_the_list(cx: &mut TestAppContext) {
    let rows = Rc::new(Cell::new(500));
    let (_, seen, cx) = steps(cx, &rows, true);
    let popup = popup(cx);
    assert_eq!(popup.size.height, 420.);
    assert_eq!(seen.footer.get().size.height, px(60.));
    let below = popup.origin.y + 419. - seen.footer.get().bottom().as_f32();
    assert_eq!(below, 12.);
}

#[gpui::test]
fn the_start_button_keeps_the_focus_in_the_field(cx: &mut TestAppContext) {
    let rows = Rc::new(Cell::new(5));
    let (state, seen, cx) = steps(cx, &rows, false);
    let input = state.read_with(cx, |state, _| state.input().clone());
    let focused = |cx: &mut VisualTestContext| {
        use coss_gpui::kit::Focusable as _;
        cx.update(|window, cx| input.read(cx).focus_handle(cx).is_focused(window))
    };
    // O Dialog abre com o foco no campo, e não no botão do rodapé.
    assert!(focused(cx));
    let popup = popup(cx);
    // O centro do ícone: borda, `px-2.5`, o complemento.
    let at = point(
        px(popup.origin.x + 1. + 10. + 18.),
        px(popup.origin.y + 1. + 23.),
    );
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
    settle(cx);
    assert!(focused(cx));
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
    settle(cx);
    assert_eq!(seen.back.get(), 1);
    assert!(focused(cx));
    let tree = cx
        .update(|window, _| window.debug_a11y_tree_json())
        .unwrap();
    assert!(tree.contains("Passo anterior"), "{tree}");
    // Pelo teclado: Tab chega nele primeiro, e o foco volta ao campo.
    cx.update(|window, cx| window.focus_next(cx));
    settle(cx);
    assert!(!focused(cx));
    // O botão age ao soltar a tecla; o aperto não pode escolher a linha destacada.
    keys(cx, "enter");
    cx.simulate_event(gpui::KeyUpEvent {
        keystroke: gpui::Keystroke::parse("enter").unwrap(),
    });
    settle(cx);
    let value = state.read_with(cx, |state, cx| state.value(cx));
    assert_eq!(value, "", "escolheu a linha");
    assert_eq!(seen.back.get(), 2);
    assert!(focused(cx));
}

#[gpui::test]
fn the_field_takes_only_what_fits(cx: &mut TestAppContext) {
    let heard: Rc<RefCell<Vec<String>>> = Rc::default();
    let log = heard.clone();
    let (state, cx) = open(cx, move |state, _, _| {
        let log = log.clone();
        Command::new("limit", state)
            .items(items(3))
            .max_length(5)
            .on_value_change(move |value, _, _| log.borrow_mut().push(value.to_string()))
            .into_any_element()
    });
    let input = state.read_with(cx, |state, _| state.input().clone());
    cx.update(|window, cx| input.update(cx, |input, cx| input.focus(window, cx)));
    settle(cx);
    let paste = |cx: &mut VisualTestContext, text: String| {
        cx.update(|_, cx| cx.write_to_clipboard(ClipboardItem::new_string(text)));
        keys(
            cx,
            if cfg!(target_os = "macos") {
                "cmd-v"
            } else {
                "ctrl-v"
            },
        );
    };
    let value = |cx: &mut VisualTestContext| {
        (
            state.read_with(cx, |state, cx| state.value(cx).to_string()),
            { input.read_with(cx, |input, _| input.cursor()) },
        )
    };
    paste(cx, "ação".repeat(30_000));
    assert_eq!(value(cx), ("açãoa".to_string(), 7));
    assert_eq!(heard.borrow().last().unwrap(), "açãoa");
    cx.simulate_input("x");
    settle(cx);
    assert_eq!(value(cx).0, "açãoa");
    // No meio, corta o que entrou, e não o que já estava.
    keys(cx, "backspace backspace home right");
    assert_eq!(value(cx), ("açã".to_string(), 1));
    paste(cx, "1234".to_string());
    assert_eq!(value(cx), ("a12çã".to_string(), 3));
}

#[gpui::test]
fn a_long_autocomplete_is_as_wide_as_its_widest_row(cx: &mut TestAppContext) {
    let widths: Vec<f32> = [39, 400]
        .into_iter()
        .map(|count| {
            let mut cx = cx.new_app();
            let (state, cx) = open(&mut cx, move |state, _, _| {
                let state: &Entity<AutocompleteState> = state;
                let items = (0..count).map(|ix| {
                    // A mais larga está fora da vista.
                    let tail = if ix == 38 {
                        " com um nome bem mais comprido"
                    } else {
                        ""
                    };
                    AutocompleteItem::new(format!("{ix}"), format!("Item {ix}{tail}"))
                });
                div()
                    .w(px(120.))
                    .child(Autocomplete::new("popup", state).items(items))
                    .into_any_element()
            });
            let input = state.read_with(cx, |state, _| state.input().clone());
            cx.update(|window, cx| input.update(cx, |input, cx| input.focus(window, cx)));
            settle(cx);
            keys(cx, "down");
            assert!(state.read_with(cx, |state, _| state.is_open()));
            cx.update(|window, _| {
                let scale = window.scale_factor();
                let quads = window.painted_quads();
                let boxes = quads
                    .iter()
                    .map(|quad| quad.bounds.map(|value| value.as_f32() / scale));
                let popup = boxes
                    .filter(|bounds| (360.0..=372.).contains(&bounds.size.height))
                    .max_by(|a, b| a.size.width.total_cmp(&b.size.width));
                popup.expect("o popup").size.width
            })
        })
        .collect();
    assert!(widths[0] > 200., "{widths:?}");
    assert!((widths[0] - widths[1]).abs() <= 4., "{widths:?}");
}

#[gpui::test]
fn choosing_can_clear_the_field_for_the_next_step(cx: &mut TestAppContext) {
    let (state, cx) = open(cx, |state, _, _| {
        let (select, change) = (state.clone(), state.clone());
        Command::new("next", state)
            .items(items(3))
            .on_select(move |_, window, cx| {
                select.update(cx, |state, cx| state.set_value("", window, cx))
            })
            .on_value_change(move |value, window, cx| {
                if value == "x" {
                    change.update(cx, |state, cx| state.set_value("2", window, cx));
                }
            })
            .into_any_element()
    });
    let input = state.read_with(cx, |state, _| state.input().clone());
    cx.update(|window, cx| input.update(cx, |input, cx| input.focus(window, cx)));
    settle(cx);
    cx.simulate_input("x");
    settle(cx);
    let value = |cx: &mut VisualTestContext| state.read_with(cx, |state, cx| state.value(cx));
    assert_eq!(value(cx), "2");
    keys(cx, "enter");
    assert_eq!(value(cx), "");
}

fn focus(state: &Entity<CommandState>, cx: &mut VisualTestContext) {
    let input = state.read_with(cx, |state, _| state.input().clone());
    cx.update(|window, cx| input.update(cx, |input, cx| input.focus(window, cx)));
    settle(cx);
}

fn highlighted(state: &Entity<CommandState>, cx: &mut VisualTestContext) -> Option<String> {
    state.read_with(cx, |state, _| {
        state.highlighted().map(|item| item.value.to_string())
    })
}

fn paste(cx: &mut VisualTestContext, text: &str) {
    cx.update(|_, cx| cx.write_to_clipboard(ClipboardItem::new_string(text.into())));
    keys(
        cx,
        if cfg!(target_os = "macos") {
            "cmd-v"
        } else {
            "ctrl-v"
        },
    );
}

type Names = Rc<RefCell<Vec<&'static str>>>;

/// 1: Enter e o clique valem para o item que a pessoa viu, e não para o lugar dele.
#[gpui::test]
fn a_changing_list_never_runs_another_item(cx: &mut TestAppContext) {
    let names: Names = Rc::new(RefCell::new(vec!["a", "b", "c", "b"]));
    let chosen: Rc<RefCell<Vec<String>>> = Rc::default();
    let (shown, log) = (names.clone(), chosen.clone());
    let (state, cx) = open(cx, move |state, _, _| {
        let log = log.clone();
        let items = shown.borrow().clone();
        Command::new("changing", state)
            .filter(coss_gpui::AutocompleteFilter::None)
            .items(items.into_iter().map(|name| CommandItem::new(name, name)))
            .on_select(move |item, _, _| log.borrow_mut().push(item.value.to_string()))
            .into_any_element()
    });
    focus(&state, cx);
    let show = |cx: &mut VisualTestContext, now: &[&'static str]| {
        *names.borrow_mut() = now.to_vec();
        settle(cx);
    };
    // O destaque automático fica no primeiro; o das setas segue o item.
    show(cx, &["x", "a", "b", "c", "b"]);
    assert_eq!(highlighted(&state, cx).as_deref(), Some("x"));
    keys(cx, "down down down down");
    show(cx, &["b", "c", "b"]);
    keys(cx, "up");
    assert_eq!(highlighted(&state, cx).as_deref(), Some("c"), "o segundo b");
    show(cx, &["x", "y", "b", "c"]);
    assert_eq!(highlighted(&state, cx).as_deref(), Some("c"));
    keys(cx, "enter");
    assert_eq!(chosen.borrow_mut().pop().as_deref(), Some("c"));
    // Sumiu: volta ao automático, e não ao que ficou no lugar.
    cx.update(|window, cx| state.update(cx, |state, cx| state.set_value("", window, cx)));
    show(cx, &["x", "y", "c", "b"]);
    keys(cx, "down");
    assert_eq!(highlighted(&state, cx).as_deref(), Some("b"));
    show(cx, &["x", "y", "c", "d"]);
    assert_eq!(highlighted(&state, cx).as_deref(), Some("x"));

    // A lista muda entre apertar e soltar: nada é escolhido.
    let third = point(px(60.), px(46. + 1. + 8. + 2.5 * 32.));
    let none = Modifiers::default();
    cx.simulate_mouse_move(third, None, none);
    cx.simulate_mouse_down(third, MouseButton::Left, none);
    assert_eq!(highlighted(&state, cx).as_deref(), Some("c"));
    show(cx, &["novo", "x", "y", "c", "d"]);
    cx.simulate_mouse_up(third, MouseButton::Left, none);
    settle(cx);
    assert!(chosen.borrow().is_empty(), "{:?}", chosen.borrow());
    // Parada, o clique vale.
    cx.simulate_click(third, none);
    settle(cx);
    assert_eq!(*chosen.borrow(), ["y"]);
}

/// 2: o limite não apaga o que já estava, nem o desfazer (no campo do fork).
#[gpui::test]
fn the_limit_never_removes_older_text(cx: &mut TestAppContext) {
    let (state, cx) = open(cx, |state, _, _| {
        Command::new("limit", state)
            .max_length(3)
            .into_any_element()
    });
    focus(&state, cx);
    let value = |cx: &mut VisualTestContext| state.read_with(cx, |s, cx| s.value(cx).to_string());
    let set = |cx: &mut VisualTestContext, text: &'static str| {
        cx.update(|window, cx| state.update(cx, |state, cx| state.set_value(text, window, cx)));
        settle(cx);
        keys(cx, "end");
    };
    set(cx, "abcdef");
    cx.simulate_input("x");
    settle(cx);
    assert_eq!(value(cx), "abcdef");
    keys(cx, "home");
    paste(cx, "123");
    assert_eq!(value(cx), "abcdef");
    keys(cx, "end backspace");
    assert_eq!(value(cx), "abcde");
    // Trocar uma seleção por mais do que cabe.
    set(cx, "abc");
    keys(cx, "shift-left shift-left");
    paste(cx, "1234");
    assert_eq!(value(cx), "a12");
    // Um emoji de sete letras não entra pela metade no campo do fork.
    if cfg!(feature = "headless") {
        set(cx, "");
        paste(cx, "👨\u{200d}👩\u{200d}👧\u{200d}👦");
        assert_eq!(value(cx), "");
    }
    // Sem o fork, cortar recomeça o desfazer.
    if cfg!(feature = "headless") {
        set(cx, "");
        cx.simulate_input("abc");
        settle(cx);
        cx.simulate_input("d");
        settle(cx);
        assert_eq!(value(cx), "abc");
        keys(
            cx,
            if cfg!(target_os = "macos") {
                "cmd-z"
            } else {
                "ctrl-z"
            },
        );
        assert_ne!(value(cx), "abc");
    }
}

/// 3: o app ouve o que o campo mostra, com uma validação própria.
#[gpui::test]
fn the_app_hears_what_the_field_shows(cx: &mut TestAppContext) {
    let heard: Rc<RefCell<Option<String>>> = Rc::default();
    let log = heard.clone();
    let even = |input: InputState| input.validate(|text, _| text.chars().count() % 2 == 0);
    let (state, cx) = open_with(cx, even, move |state, _, _| {
        let log = log.clone();
        Command::new("valid", state)
            .max_length(3)
            .on_value_change(move |value, _, _| *log.borrow_mut() = Some(value.to_string()))
            .into_any_element()
    });
    focus(&state, cx);
    for text in ["1234", "12", "34"] {
        paste(cx, text);
        let (value, query) = state.read_with(cx, |state, cx| {
            (state.value(cx).to_string(), state.query().to_string())
        });
        assert_eq!(value, query, "{text}");
        assert!(value.chars().count() <= 3, "{text}: {value}");
        if let Some(heard) = heard.borrow().as_ref() {
            assert_eq!(*heard, value, "{text}");
        }
    }
}

/// 4: fechar a janela no aviso do texto não cala o da escolha.
#[gpui::test]
fn closing_the_window_on_the_text_still_tells_the_choice(cx: &mut TestAppContext) {
    let log: Rc<RefCell<Vec<&'static str>>> = Rc::default();
    let heard = log.clone();
    let (state, cx) = open(cx, move |state, _, _| {
        let (text, choice) = (heard.clone(), heard.clone());
        Command::new("closing", state)
            .items(items(3))
            .on_value_change(move |_, window, _| {
                text.borrow_mut().push("texto");
                window.remove_window();
            })
            .on_select(move |_, _, _| choice.borrow_mut().push("escolha"))
            .into_any_element()
    });
    focus(&state, cx);
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert_eq!(*log.borrow(), ["texto", "escolha"]);
}

/// 5: saltos longos, com grupos e linhas altas (também no GPUI oficial, que não
/// guarda as alturas do que não apareceu).
#[gpui::test]
fn far_jumps_land_on_the_highlighted_row(cx: &mut TestAppContext) {
    let built = Rows::default();
    let rows = built.clone();
    let (state, cx) = open(cx, move |state, _, _| {
        rows.borrow_mut().clear();
        let rows = rows.clone();
        let group = |name: &'static str, from: usize| {
            let items = (from..from + 300)
                .map(|ix| CommandItem::new(format!("{ix}"), format!("Item {ix}")));
            CommandGroup::new(name, items).separator(true)
        };
        Command::new("far", state)
            .groups([group("Um", 0), group("Dois", 300)])
            .item_content(move |item, _, _| {
                let (rows, label) = (rows.clone(), item.label.to_string());
                let tall = item.value.ends_with('7');
                let mark = canvas(
                    move |bounds, _, _| rows.borrow_mut().push((label, bounds)),
                    |_, _, _, _| {},
                );
                div()
                    .w_full()
                    .h(px(if tall { 60. } else { 20. }))
                    .child(mark.size_full())
                    .into_any_element()
            })
            .into_any_element()
    });
    focus(&state, cx);
    let check = |cx: &mut VisualTestContext, keys_: &str, value: &str| {
        keys(cx, keys_);
        assert_eq!(highlighted(&state, cx).as_deref(), Some(value));
        let at = row(&built, &format!("Item {value}"));
        assert!(at.is_some_and(seen), "{keys_}: {value} em {at:?}");
    };
    check(cx, "up", "599");
    check(cx, "up up up", "596");
    check(cx, "down down down", "599");
    check(cx, "down", "0");
    check(cx, "up", "599");
    for value in (580..599).rev() {
        check(cx, "up", &value.to_string());
    }
    for value in 581..600 {
        check(cx, "down", &value.to_string());
    }
    check(cx, "down", "0");
    for value in 1..40 {
        check(cx, "down", &value.to_string());
    }
}

/// 6: linhas que entram e saem não tiram do lugar o que se via.
#[gpui::test]
fn the_place_survives_common_updates(cx: &mut TestAppContext) {
    let (count, built, chosen) = (Rc::new(Cell::new(41)), Rows::default(), Rc::default());
    let (_, cx) = long(cx, &count, &built, &chosen);
    for _ in 0..25 {
        cx.simulate_keystrokes("down");
    }
    settle(cx);
    let place = row(&built, "Item 20").expect("à vista");
    for now in [40, 41, 39, 60, 40] {
        count.set(now);
        settle(cx);
        assert_eq!(row(&built, "Item 20"), Some(place), "{now}");
    }

    // Da lista curta para a comprida, já rolada.
    count.set(18);
    settle(cx);
    count.set(38);
    settle(cx);
    let before = built.borrow().clone();
    let (first, top) = before
        .iter()
        .find(|row| row.1.top() >= px(56.))
        .cloned()
        .expect("uma linha");
    count.set(80);
    settle(cx);
    let after = row(&built, &first).expect("continua à vista").top();
    assert!(
        (after - top.top()).abs() <= px(1.),
        "{first}: {top:?} {after:?}"
    );
}

/// 6: as duas pontas mudam ao mesmo tempo.
#[gpui::test]
fn rows_at_both_ends_keep_the_place(cx: &mut TestAppContext) {
    let extra = Rc::new(Cell::new(0));
    let built = Rows::default();
    let (more, rows) = (extra.clone(), built.clone());
    let (state, cx) = open(cx, move |state, _, _| {
        rows.borrow_mut().clear();
        let rows = rows.clone();
        let new = |side: &'static str| {
            (0..more.get())
                .map(move |ix| CommandItem::new(format!("{side}-{ix}"), format!("{side} {ix}")))
        };
        Command::new("ends", state)
            .items(new("antes").chain(items(100)).chain(new("depois")))
            .item_content(move |item, _, _| {
                let (rows, label) = (rows.clone(), item.label.to_string());
                let mark = canvas(
                    move |bounds, _, _| rows.borrow_mut().push((label, bounds)),
                    |_, _, _, _| {},
                );
                div()
                    .w_full()
                    .h(px(20.))
                    .child(mark.size_full())
                    .into_any_element()
            })
            .into_any_element()
    });
    focus(&state, cx);
    // No alto, o que entra no alto aparece.
    extra.set(1);
    settle(cx);
    assert!(row(&built, "antes 0").is_some_and(seen));
    for _ in 0..50 {
        cx.simulate_keystrokes("down");
    }
    settle(cx);
    let place = row(&built, "Item 45").expect("à vista");
    for now in [2, 30, 0, 5] {
        extra.set(now);
        settle(cx);
        assert_eq!(row(&built, "Item 45"), Some(place), "{now}");
    }
}

thread_local! {
    static LAST: RefCell<Option<gpui::WeakEntity<CommandState>>> = const { RefCell::new(None) };
}

/// Mostra ou não um Command cujos avisos guardam o próprio estado.
struct Held(bool);

impl Render for Held {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().size_full().children(self.0.then(|| {
            let state = window.use_keyed_state("held", cx, |window, cx| {
                CommandState::new(window, cx, |input| input)
            });
            LAST.with(|last| *last.borrow_mut() = Some(state.downgrade()));
            let (choice, text) = (state.clone(), state.clone());
            Command::new("held-command", &state)
                .items(items(1000))
                .on_select(move |_, window, cx| {
                    choice.update(cx, |state, cx| state.set_value("", window, cx))
                })
                .on_value_change(move |_, _, cx| text.update(cx, |_, cx| cx.notify()))
        }))
    }
}

/// 7: fora da tela, nada segura o estado.
#[gpui::test]
fn a_listener_with_its_own_state_does_not_leak(cx: &mut TestAppContext) {
    cx.update(|cx| {
        coss_gpui::kit::init(cx);
        coss_gpui::init(cx);
    });
    let (view, cx) = cx.add_window_view(|_, _| Held(true));
    settle(cx);
    let alive = || LAST.with(|last| last.borrow().as_ref().unwrap().upgrade().is_some());
    assert!(alive());
    view.update(cx, |held, cx| {
        held.0 = false;
        cx.notify();
    });
    settle(cx);
    assert!(!alive());
}

/// 8: o conteúdo das linhas fora da tela não é montado, nem com a janela parada.
#[gpui::test]
fn hidden_rows_are_never_built(cx: &mut TestAppContext) {
    let calls = Rc::new(Cell::new(0));
    let count = calls.clone();
    let (_, cx) = open(cx, move |state, _, _| {
        let count = count.clone();
        Command::new("calls", state)
            .items(items(1000))
            .item_content(move |item, _, _| {
                count.set(count.get() + 1);
                div()
                    .h(px(40.))
                    .child(item.label.clone())
                    .into_any_element()
            })
            .into_any_element()
    });
    calls.set(0);
    for _ in 0..500 {
        cx.executor().advance_clock(Duration::from_millis(4));
        cx.run_until_parked();
    }
    assert_eq!(calls.get(), 0);
    cx.update(|window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
    });
    assert!((1..40).contains(&calls.get()), "{}", calls.get());
}

/// 9: a largura é a da linha mais larga, com conteúdo próprio e fora da vista.
#[gpui::test]
fn a_long_popup_measures_its_rows(cx: &mut TestAppContext) {
    let widths: Vec<f32> = [40, 41, 300]
        .into_iter()
        .map(|count| {
            let mut cx = cx.new_app();
            let (state, cx) = open(&mut cx, move |state, _, _| {
                let items = (0..count)
                    .map(|ix| AutocompleteItem::new(format!("{ix}"), format!("Item {ix}")));
                div()
                    .w(px(120.))
                    .child(Autocomplete::new("popup", state).items(items).item_content(
                        |item, _, _| {
                            let wide = item.value == "38";
                            div()
                                .w(px(if wide { 300. } else { 50. }))
                                .h(px(20.))
                                .into_any_element()
                        },
                    ))
                    .into_any_element()
            });
            focus(&state, cx);
            keys(cx, "down");
            cx.update(|window, _| {
                let scale = window.scale_factor();
                let quads = window.painted_quads();
                let boxes = quads
                    .iter()
                    .map(|quad| quad.bounds.map(|value| value.as_f32() / scale));
                boxes
                    .filter(|bounds| (360.0..=372.).contains(&bounds.size.height))
                    .map(|bounds| bounds.size.width)
                    .fold(0., f32::max)
            })
        })
        .collect();
    assert_eq!(widths, [336.; 3]);
}

/// O campo com uma linha destacada: o texto mascarado não se lê, e o nome continua
/// sendo o placeholder.
#[gpui::test]
fn a_highlight_keeps_the_name_and_the_secret_of_the_field(cx: &mut TestAppContext) {
    let secret = |input: InputState| input.placeholder("Chave de acesso").masked(true);
    let (state, cx) = open_with(cx, secret, |state, _, _| {
        Command::new("secret", state)
            .filter(coss_gpui::AutocompleteFilter::None)
            .items(items(3))
            .into_any_element()
    });
    focus(&state, cx);
    cx.simulate_input("segredo");
    settle(cx);
    keys(cx, "down");
    let tree = cx
        .update(|window, _| window.debug_a11y_tree_json())
        .unwrap();
    assert!(!tree.contains("segredo"), "{tree}");
    assert!(tree.contains("\"label\": \"Chave de acesso\""), "{tree}");
    assert!(tree.contains("\"label\": \"Item 1\""), "{tree}");
}

/// Dois itens com o mesmo `value` trocam de lugar entre apertar e soltar.
#[gpui::test]
fn a_click_does_not_reach_a_twin(cx: &mut TestAppContext) {
    let swapped = Rc::new(Cell::new(false));
    let chosen: Rc<RefCell<Vec<String>>> = Rc::default();
    let (order, log) = (swapped.clone(), chosen.clone());
    let (_, cx) = open(cx, move |state, _, _| {
        let log = log.clone();
        let mut names = ["Projeto A", "Projeto B"];
        if order.get() {
            names.reverse();
        }
        Command::new("twins", state)
            .items(names.map(|name| CommandItem::new("open", name)))
            .on_select(move |item, _, _| log.borrow_mut().push(item.label.to_string()))
            .into_any_element()
    });
    let first = point(px(60.), px(46. + 1. + 8. + 16.));
    let none = Modifiers::default();
    cx.simulate_mouse_move(first, None, none);
    cx.simulate_mouse_down(first, MouseButton::Left, none);
    swapped.set(true);
    settle(cx);
    cx.simulate_mouse_up(first, MouseButton::Left, none);
    settle(cx);
    assert!(chosen.borrow().is_empty(), "{:?}", chosen.borrow());
    cx.simulate_click(first, none);
    settle(cx);
    assert_eq!(*chosen.borrow(), ["Projeto B"]);
}

/// Compõe `text` no campo, como um teclado japonês, e termina sem o texto final:
/// saindo do campo ou só encerrando a composição.
fn compose(state: &Entity<CommandState>, text: &str, leave: bool, cx: &mut VisualTestContext) {
    let input = state.read_with(cx, |state, _| state.input().clone());
    cx.update(|window, cx| {
        input.update(cx, |input, cx| {
            input.replace_and_mark_text_in_range(None, text, None, window, cx)
        })
    });
    settle(cx);
    // Compondo, o texto pode passar: a pessoa ainda está escolhendo as letras.
    cx.update(|window, cx| match leave {
        true => window.blur(cx),
        false => input.update(cx, |input, cx| input.unmark_text(window, cx)),
    });
    settle(cx);
}

/// O limite vale para o que se compõe, também sem a confirmação do teclado.
#[gpui::test]
fn a_composition_ends_within_the_limit(cx: &mut TestAppContext) {
    for leave in [false, true] {
        let mut cx = cx.new_app();
        let heard: Rc<RefCell<Vec<String>>> = Rc::default();
        let log = heard.clone();
        let (state, cx) = open(&mut cx, move |state, _, _| {
            let log = log.clone();
            Command::new("ime", state)
                .max_length(3)
                .on_value_change(move |value, _, _| log.borrow_mut().push(value.to_string()))
                .into_any_element()
        });
        let value =
            |cx: &mut VisualTestContext| state.read_with(cx, |s, cx| s.value(cx).to_string());
        focus(&state, cx);
        cx.simulate_input("ab");
        settle(cx);
        heard.borrow_mut().clear();
        compose(&state, "XYZ", leave, cx);
        assert_eq!(value(cx), "abX");
        assert_eq!(*heard.borrow(), ["abX"]);
        // Sem o fork, cortar recomeça o desfazer.
        if cfg!(feature = "headless") {
            focus(&state, cx);
            let (undo, redo) = match cfg!(target_os = "macos") {
                true => ("cmd-z", "cmd-shift-z"),
                false => ("ctrl-z", "ctrl-y"),
            };
            keys(cx, undo);
            assert_eq!(value(cx), "ab");
            keys(cx, redo);
            assert_eq!(value(cx), "abX");
        }
        // Cheio: nada entra, e o app não ouve nada.
        focus(&state, cx);
        keys(cx, "end");
        heard.borrow_mut().clear();
        compose(&state, "YZ", leave, cx);
        assert_eq!(value(cx), "abX");
        assert!(heard.borrow().is_empty(), "{:?}", heard.borrow());
        // O que cabe entra inteiro.
        keys(cx, "backspace");
        focus(&state, cx);
        keys(cx, "backspace");
        let kept = value(cx);
        compose(&state, "W", leave, cx);
        assert_eq!(value(cx), format!("{kept}W"));
    }
}

/// O que cabe da composição não passa na validação do app: volta o texto de antes.
#[gpui::test]
fn a_composition_the_app_refuses_goes_away(cx: &mut TestAppContext) {
    let even = |input: InputState| input.validate(|text, _| text.chars().count() % 2 == 0);
    let (state, cx) = open_with(cx, even, |state, _, _| {
        Command::new("refused", state)
            .max_length(3)
            .into_any_element()
    });
    let value = |cx: &mut VisualTestContext| state.read_with(cx, |s, cx| s.value(cx).to_string());
    focus(&state, cx);
    paste(cx, "ab");
    compose(&state, "XY", false, cx);
    assert_eq!(value(cx), "ab");
    let input = state.read_with(cx, |state, _| state.input().clone());
    assert!(!input.read_with(cx, |input, _| input.is_composing()));
    // E o campo continua a funcionar.
    keys(cx, "ctrl-a");
    paste(cx, "cd");
    assert_eq!(value(cx), "cd");
}

/// A largura do popup não custa a lista inteira a cada busca, nem antes de abrir.
#[gpui::test]
fn a_long_popup_measures_each_row_once(cx: &mut TestAppContext) {
    let calls = Rc::new(Cell::new(0));
    let count = calls.clone();
    let (state, cx) = open(cx, move |state, _, _| {
        let count = count.clone();
        let items = (0..800).map(|ix| AutocompleteItem::new(format!("{ix}"), format!("Item {ix}")));
        div()
            .w(px(120.))
            .child(Autocomplete::new("popup", state).items(items).item_content(
                move |item, _, _| {
                    count.set(count.get() + 1);
                    // A mais larga não é a de texto mais comprido.
                    let wide = item.value == "38";
                    div()
                        .w(px(if wide { 300. } else { 50. }))
                        .h(px(20.))
                        .into_any_element()
                },
            ))
            .into_any_element()
    });
    let draw = |cx: &mut VisualTestContext| {
        calls.set(0);
        cx.update(|window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
        });
        calls.get()
    };
    focus(&state, cx);
    assert_eq!(calls.get(), 0, "fechado");
    keys(cx, "down");
    assert!(state.read_with(cx, |state, _| state.is_open()));
    assert!(calls.get() > 800, "aberto, mede: {}", calls.get());
    let frame = draw(cx);
    assert!(frame < 60, "{frame}");
    // Cada busca monta só o que se vê, em cada um dos poucos quadros dela.
    for text in ["i", "t", "e", "m"] {
        calls.set(0);
        cx.simulate_input(text);
        settle(cx);
        assert!(state.read_with(cx, |state, _| state.is_open()));
        assert!(calls.get() < 300, "{text}: {}", calls.get());
    }
}
