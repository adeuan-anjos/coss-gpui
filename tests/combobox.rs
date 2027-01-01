//! O [`Combobox`] com a janela ativa (o portão sem janela roda com ela
//! inativa, e nela o GPUI não avisa quando o foco sai), em janelas pequenas e
//! com quem usa mexendo no estado de dentro dos avisos.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use coss_gpui::kit::{
    AnyElement, App, AppContext as _, Bounds, Context, Entity, FocusHandle, Focusable as _,
    InteractiveElement as _, IntoElement, Modifiers, MouseButton, ParentElement as _, Pixels,
    Render, Styled as _, Window, base::Root, div, point, px, size,
};
use coss_gpui::{
    Align, AutoHighlight, AutocompleteFilter, Button, Combobox, ComboboxGroup, ComboboxItem,
    ComboboxState, Form, SelectButton, probe,
};
use gpui::{TestAppContext, VisualTestContext};

type Build = Rc<dyn Fn(&Entity<ComboboxState>, &mut Window, &mut App) -> AnyElement>;

struct View {
    state: Entity<ComboboxState>,
    build: Build,
}

impl Render for View {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .p(px(20.))
            .child((self.build)(&self.state.clone(), window, cx))
    }
}

fn items(count: usize) -> Vec<ComboboxItem> {
    (0..count)
        .map(|ix| ComboboxItem::new(format!("v{ix}"), format!("Item {ix}")).detail(ix.to_string()))
        .collect()
}

fn open(
    cx: &mut TestAppContext,
    (width, height): (f32, f32),
    build: impl Fn(&Entity<ComboboxState>, &mut Window, &mut App) -> AnyElement + 'static,
) -> (Entity<ComboboxState>, &mut VisualTestContext) {
    cx.update(coss_gpui::init);
    probe::enable();
    let executor = cx.executor();
    coss_gpui::clock::set_source(Some(Box::new(move || executor.now())));
    let (view, cx) = cx.add_window_view(move |window, cx| View {
        state: cx.new(|cx| ComboboxState::new(window, cx, |input| input.placeholder("Search"))),
        build: Rc::new(build),
    });
    cx.update(|window, _| window.activate_window());
    cx.simulate_resize(size(px(width), px(height)));
    frames(cx);
    assert!(cx.update(|window, _| window.is_window_active()));
    let state = cx.update(|_, cx| view.read(cx).state.clone());
    (state, cx)
}

fn frames(cx: &mut VisualTestContext) {
    for _ in 0..3 {
        cx.executor().advance_clock(Duration::from_millis(16));
        cx.update(|window, cx| {
            probe::clear();
            window.simulate_next_frame(cx);
            window.refresh();
            window.draw(cx).clear(cx);
        });
        cx.run_until_parked();
    }
}

fn part(key: &str) -> Option<Bounds<Pixels>> {
    probe::parts()
        .into_iter()
        .find(|part| part.key == key)
        .map(|part| part.bounds)
}

fn click(cx: &mut VisualTestContext, key: &str) {
    let bounds = part(key).unwrap_or_else(|| panic!("{key} não está na tela"));
    cx.simulate_click(bounds.center(), Modifiers::default());
    frames(cx);
}

fn keys(cx: &mut VisualTestContext, keys: &str) {
    for key in keys.split(' ') {
        cx.simulate_keystrokes(key);
        frames(cx);
    }
}

fn labels(state: &Entity<ComboboxState>, cx: &mut VisualTestContext) -> Vec<String> {
    cx.update(|_, cx| {
        let selected = state.read(cx).selected();
        selected.iter().map(|item| item.label.to_string()).collect()
    })
}

fn is_open(state: &Entity<ComboboxState>, cx: &mut VisualTestContext) -> bool {
    cx.update(|_, cx| state.read(cx).is_open())
}

fn text(state: &Entity<ComboboxState>, cx: &mut VisualTestContext) -> String {
    cx.update(|_, cx| state.read(cx).input().read(cx).value().to_string())
}

#[gpui::test]
fn the_list_closes_when_the_focus_goes_elsewhere(cx: &mut TestAppContext) {
    let other: FocusHandle = cx.update(|cx| cx.focus_handle());
    for inside in [false, true] {
        let (state, cx) = open(cx, (400., 500.), {
            let other = other.clone();
            move |state, _, _| {
                let combobox = Combobox::new("box", state).items(items(5));
                div()
                    .child(if inside {
                        combobox.trigger(SelectButton::new("open"))
                    } else {
                        combobox
                    })
                    .child(div().track_focus(&other).size(px(10.)))
                    .into_any_element()
            }
        });
        click(cx, "box/input");
        assert!(is_open(&state, cx), "não abriu (busca dentro: {inside})");
        cx.update(|window, cx| window.focus(&other, cx));
        frames(cx);
        assert!(
            !is_open(&state, cx),
            "ficou aberta (busca dentro: {inside})"
        );
        assert!(
            cx.update(|window, _| other.is_focused(window)),
            "fechar tomou o foco de quem o tinha (busca dentro: {inside})"
        );
    }
}

/// O foco sai da busca para o botão; o mesmo aperto não pode fechar e abrir.
#[gpui::test]
fn pressing_the_open_trigger_only_closes(cx: &mut TestAppContext) {
    let changes: Rc<RefCell<Vec<bool>>> = Rc::default();
    let (state, cx) = open(cx, (400., 500.), {
        let changes = changes.clone();
        move |state, _, _| {
            let changes = changes.clone();
            Combobox::new("box", state)
                .trigger(Button::new("open").label("Open"))
                .on_open_change(move |open, _, _| changes.borrow_mut().push(open))
                .items(items(5))
                .into_any_element()
        }
    });
    click(cx, "box/input");
    click(cx, "box/input");
    assert!(!is_open(&state, cx));
    assert_eq!(*changes.borrow(), [true, false]);
}

/// Com o rodapé, o popup cabe na janela baixa, e quem rola é a lista.
#[gpui::test]
fn a_short_window_scrolls_the_list_and_keeps_the_footer(cx: &mut TestAppContext) {
    let (state, cx) = open(cx, (400., 260.), |state, _, _| {
        Combobox::new("box", state)
            .trigger(Button::new("open").label("Open"))
            .groups([ComboboxGroup::new("Group", items(40))])
            .footer([div().h(px(28.)).w(px(60.)).child(measured("footer"))])
            .into_any_element()
    });
    click(cx, "box/input");
    assert!(is_open(&state, cx));
    let footer = part("footer").expect("sem rodapé");
    assert!(
        footer.bottom() <= px(260. - 5.),
        "o rodapé saiu da janela: {footer:?}"
    );
    let search = part("box/search").expect("sem busca");
    assert!(
        search.size.height >= px(32.),
        "a busca encolheu: {search:?}"
    );
    // Subir do primeiro ao último rola até ele, acima do rodapé.
    keys(cx, "up");
    let last = part("box/combobox-item-39").expect("sem o último item");
    assert!(
        last.bottom() <= footer.top() && last.top() >= search.bottom(),
        "o último item não está à vista: {last:?}, rodapé {footer:?}"
    );
}

fn measured(key: &'static str) -> impl IntoElement {
    probe::here(move || key.to_string(), "test", probe::square(), None).expect("medidas ligadas")
}

/// A 150%, uma linha de letra da lista aparecia por cima da borda de baixo do
/// popup: a borda da lista caía em 634,00002 pixels, e o recorte ia até 635.
#[gpui::test]
fn no_row_is_painted_over_the_popup_border(cx: &mut TestAppContext) {
    let mut seen = 0;
    for step in 0..30 {
        let top = step as f32 * 3.7;
        let (_, cx) = open(cx, (400., 700.), move |state, _, _| {
            let groups = (0..20).map(|_| ComboboxGroup::new("Group", items(2)).separator(true));
            div()
                .pt(px(top))
                .child(Combobox::new("box", state).groups(groups))
                .into_any_element()
        });
        cx.simulate_scale_factor_change(1.5);
        frames(cx);
        click(cx, "box/input");
        let list = probe::parts()
            .into_iter()
            .find(|part| part.kind == "scroll-viewport")
            .expect("sem lista")
            .bounds;
        let end = (f32::from(list.bottom()) * 1.5).round();
        // Os separadores são pintados com as linhas.
        for quad in cx.update(|window, _| window.painted_quads()) {
            let size = quad.bounds.size;
            if size.height.as_f32() > 2. || size.width.as_f32() < 200. {
                continue;
            }
            seen += 1;
            let mask = quad.content_mask.bounds.bottom().as_f32();
            assert!(mask <= end, "com {top}: {mask} passa de {end}");
        }
    }
    assert!(seen >= 30, "{seen}");
}

/// O cursor de texto fica logo depois das etiquetas (`ps-0.5` do campo): as
/// fotos do portão não o mostram, porque a janela delas é inativa.
#[gpui::test]
fn the_caret_sits_after_the_chips(cx: &mut TestAppContext) {
    let (state, cx) = open(cx, (400., 500.), |state, _, _| {
        Combobox::new("box", state)
            .multiple(true)
            .items(items(5))
            .into_any_element()
    });
    cx.update(|_, cx| state.update(cx, |state, cx| state.set_selected(items(2), cx)));
    frames(cx);
    let chip = part("box/chip-1").expect("sem etiqueta");
    let field = part("box/input").expect("sem campo");
    cx.simulate_click(
        point(field.right() - px(10.), field.center().y),
        Modifiers::default(),
    );
    frames(cx);
    let carets: Vec<_> = cx.update(|window, _| {
        let scale = window.scale_factor();
        window
            .painted_quads()
            .iter()
            .map(|quad| quad.bounds)
            .filter(|b| (b.size.height.as_f32() / scale - 18.).abs() < 0.6)
            .filter(|b| b.size.width.as_f32() / scale <= 2.)
            .map(|b| b.origin.x.as_f32() / scale)
            .collect()
    });
    assert_eq!(carets.len(), 1, "{carets:?}");
    let gap = carets[0] - f32::from(chip.right());
    assert!((gap - 6.).abs() <= 1., "a {gap} px da última etiqueta");
}

/// Num botão estreito, o popup tem a largura da busca, não a do botão.
#[gpui::test]
fn a_narrow_trigger_still_opens_a_usable_popup(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, (400., 500.), |state, _, _| {
        div()
            .flex()
            .child(
                Combobox::new("box", state)
                    .trigger(Button::new("open").label("…"))
                    .items([ComboboxItem::new("a", "A")]),
            )
            .into_any_element()
    });
    let trigger = part("box/input").expect("sem botão");
    assert!(trigger.size.width < px(60.), "o botão esticou: {trigger:?}");
    click(cx, "box/input");
    let search = part("box/search").expect("sem busca");
    assert!(search.size.width >= px(210.), "busca estreita: {search:?}");
}

/// Um botão na ponta direita, com a lista mais larga que ele: pelo fim, ela cresce para
/// dentro. O padrão continua pelo começo.
#[gpui::test]
fn the_list_can_follow_the_end_of_the_trigger(cx: &mut TestAppContext) {
    for (align, end) in [(None, false), (Some(Align::End), true)] {
        let (_, cx) = open(cx, (900., 500.), move |state, _, _| {
            let combobox = Combobox::new("box", state)
                .trigger(Button::new("open").label("main"))
                .items([ComboboxItem::new("a", "A")]);
            let combobox = match align {
                Some(align) => combobox.align(align),
                None => combobox,
            };
            div().pl(px(400.)).flex().child(combobox).into_any_element()
        });
        click(cx, "box/input");
        let trigger = part("box/input").unwrap();
        let search = part("box/search").unwrap();
        assert_eq!(
            search.left() < trigger.left(),
            end,
            "{trigger:?} {search:?}"
        );
        assert_eq!(
            search.right() > trigger.right(),
            !end,
            "{trigger:?} {search:?}"
        );
    }
}

/// Quem ouve a mudança pode ler e mudar o próprio estado.
#[gpui::test]
fn a_listener_can_use_the_state(cx: &mut TestAppContext) {
    let seen: Rc<RefCell<Vec<String>>> = Rc::default();
    let (state, cx) = open(cx, (400., 500.), {
        let seen = seen.clone();
        move |state, _, _| {
            let (own, seen) = (state.clone(), seen.clone());
            Combobox::new("box", state)
                .items(items(5))
                .on_value_change(move |selected, _, cx| {
                    let label = own.read(cx).label().unwrap_or_default();
                    seen.borrow_mut().push(label.to_string());
                    assert_eq!(selected.len(), 1);
                    own.update(cx, |state, cx| {
                        state.set_selected([ComboboxItem::new("x", "Changed")], cx)
                    });
                })
                .into_any_element()
        }
    });
    click(cx, "box/input");
    click(cx, "box/combobox-item-2");
    assert_eq!(*seen.borrow(), ["Item 2"]);
    assert_eq!(labels(&state, cx), ["Changed"]);
    assert_eq!(text(&state, cx), "Changed");
}

#[gpui::test]
fn a_disabled_item_cannot_be_chosen(cx: &mut TestAppContext) {
    let (state, cx) = open(cx, (400., 500.), |state, _, _| {
        Combobox::new("box", state)
            .items([
                ComboboxItem::new("a", "A").disabled(true),
                ComboboxItem::new("b", "B"),
            ])
            .into_any_element()
    });
    click(cx, "box/input");
    click(cx, "box/combobox-item-0");
    assert!(is_open(&state, cx), "clicar no desabilitado fechou");
    assert!(labels(&state, cx).is_empty());
    let focused = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| {
            let input = state.read(cx).input().clone();
            input.read(cx).focus_handle(cx).is_focused(window)
        })
    };
    assert!(focused(cx), "o campo perdeu o foco");
    keys(cx, "down");
    let highlighted = cx.update(|_, cx| state.read(cx).highlighted().map(|i| i.label.clone()));
    assert_eq!(highlighted.as_deref(), Some("A"));
    keys(cx, "enter");
    assert!(is_open(&state, cx), "Enter no desabilitado fechou");
    assert!(labels(&state, cx).is_empty());
    keys(cx, "down enter");
    assert_eq!(labels(&state, cx), ["B"]);
}

/// O ponteiro parado sobre a lista não atrapalha as setas; sair dela tira o
/// destaque.
#[gpui::test]
fn the_arrows_work_with_the_pointer_over_the_list(cx: &mut TestAppContext) {
    let (state, cx) = open(cx, (400., 500.), |state, _, _| {
        Combobox::new("box", state)
            .items(items(5))
            .into_any_element()
    });
    let highlighted = |cx: &mut VisualTestContext| {
        cx.update(|_, cx| {
            state
                .read(cx)
                .highlighted()
                .map(|item| item.label.to_string())
        })
    };
    click(cx, "box/input");
    let item = part("box/combobox-item-1").expect("não abriu").center();
    cx.simulate_mouse_move(item, None, Modifiers::default());
    frames(cx);
    assert_eq!(highlighted(cx).as_deref(), Some("Item 1"));
    keys(cx, "down");
    assert_eq!(highlighted(cx).as_deref(), Some("Item 2"));
    keys(cx, "down");
    assert_eq!(highlighted(cx).as_deref(), Some("Item 3"));
    cx.simulate_mouse_move(item, None, Modifiers::default());
    frames(cx);
    cx.simulate_mouse_move(point(px(390.), px(490.)), None, Modifiers::default());
    frames(cx);
    assert_eq!(highlighted(cx), None);
}

/// `cancel` desfaz tudo o que mudou com o popup aberto e avisa.
#[gpui::test]
fn cancel_brings_back_the_choice(cx: &mut TestAppContext) {
    let counts: Rc<RefCell<Vec<usize>>> = Rc::default();
    let (state, cx) = open(cx, (400., 500.), {
        let counts = counts.clone();
        move |state, _, _| {
            let counts = counts.clone();
            Combobox::new("box", state)
                .multiple(true)
                .trigger(Button::new("open").label("Open"))
                .items(items(5))
                .on_value_change(move |selected, _, _| counts.borrow_mut().push(selected.len()))
                .into_any_element()
        }
    });
    cx.update(|_, cx| state.update(cx, |state, cx| state.set_selected(items(1), cx)));
    click(cx, "box/input");
    click(cx, "box/combobox-item-0");
    click(cx, "box/combobox-item-3");
    click(cx, "box/combobox-item-4");
    assert_eq!(labels(&state, cx), ["Item 3", "Item 4"]);
    cx.update(|window, cx| state.update(cx, |state, cx| state.cancel(window, cx)));
    frames(cx);
    assert!(!is_open(&state, cx));
    assert_eq!(labels(&state, cx), ["Item 0"]);
    assert_eq!(*counts.borrow(), [0, 1, 2, 1]);
}

/// Enter sem destaque fecha a lista e envia o formulário; vazio, não envia.
#[gpui::test]
fn enter_in_the_field_submits_the_form(cx: &mut TestAppContext) {
    let sent = Rc::new(Cell::new(0));
    let (state, cx) = open(cx, (400., 500.), {
        let sent = sent.clone();
        move |state, _, _| {
            let sent = sent.clone();
            Form::new("form")
                .control(state)
                .on_submit(move |_, _| sent.set(sent.get() + 1))
                .child(Combobox::new("box", state).required(true).items(items(5)))
                .submit(Button::new("send").label("Send"))
                .into_any_element()
        }
    });
    click(cx, "box/input");
    keys(cx, "enter");
    assert!(!is_open(&state, cx));
    assert_eq!(sent.get(), 0, "enviou vazio");
    assert!(cx.update(|_, cx| state.read(cx).is_invalid()));
    keys(cx, "down down enter");
    assert_eq!(labels(&state, cx), ["Item 1"]);
    assert_eq!(sent.get(), 0, "escolher um item enviou");
    assert!(!cx.update(|_, cx| state.read(cx).is_invalid()));
    keys(cx, "enter");
    assert_eq!(sent.get(), 1);
}

/// Soltar o botão do mouse sobre a lista, com o aperto começado no gatilho,
/// escolhe uma vez só.
#[gpui::test]
fn a_press_on_the_trigger_can_end_on_an_item(cx: &mut TestAppContext) {
    let changes = Rc::new(Cell::new(0));
    let (state, cx) = open(cx, (400., 500.), {
        let changes = changes.clone();
        move |state, _, _| {
            let changes = changes.clone();
            Combobox::new("box", state)
                .multiple(true)
                .trigger(Button::new("open").label("Open"))
                .on_value_change(move |_, _, _| changes.set(changes.get() + 1))
                .items(items(5))
                .into_any_element()
        }
    });
    let trigger = part("box/input").expect("sem botão").center();
    cx.simulate_mouse_down(trigger, MouseButton::Left, Modifiers::default());
    frames(cx);
    let item = part("box/combobox-item-1").expect("não abriu").center();
    cx.simulate_mouse_move(item, MouseButton::Left, Modifiers::default());
    frames(cx);
    cx.simulate_mouse_up(item, MouseButton::Left, Modifiers::default());
    frames(cx);
    assert_eq!(labels(&state, cx), ["Item 1"]);
    assert_eq!(changes.get(), 1);
    // Um clique inteiro no item também conta uma vez.
    click(cx, "box/combobox-item-2");
    assert_eq!(changes.get(), 2);
}

/// Uma chave que o teste vira e a tela lê no quadro seguinte.
fn switch() -> (Rc<Cell<bool>>, Rc<Cell<bool>>) {
    let cell = Rc::new(Cell::new(false));
    (cell.clone(), cell)
}

fn choose(state: &Entity<ComboboxState>, items: Vec<ComboboxItem>, cx: &mut VisualTestContext) {
    cx.update(|_, cx| state.update(cx, |state, cx| state.set_selected(items, cx)));
    frames(cx);
}

fn highlighted(state: &Entity<ComboboxState>, cx: &mut VisualTestContext) -> Option<String> {
    cx.update(|_, cx| {
        let item = state.read(cx).highlighted();
        item.map(|item| item.label.to_string())
    })
}

fn input_focused(state: &Entity<ComboboxState>, cx: &mut VisualTestContext) -> bool {
    cx.update(|window, cx| {
        let input = state.read(cx).input().clone();
        input.read(cx).focus_handle(cx).is_focused(window)
    })
}

/// O `Root` do GPUI Kit é quem anda com o Tab.
fn with_root(cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        let view = window.root::<View>().flatten().expect("sem a janela");
        window.replace_root(cx, |window, cx| Root::new(view, window, cx));
    });
    frames(cx);
}

fn tree(cx: &mut VisualTestContext) -> String {
    cx.simulate_accessibility_activation();
    frames(cx);
    cx.update(|window, _| window.debug_a11y_tree_json())
        .expect("sem árvore")
}

/// O trecho da árvore de cada elemento.
fn nodes(tree: &str) -> impl Iterator<Item = &str> {
    tree.split("\"accesskit_id\"").skip(1)
}

#[gpui::test]
fn a_disabled_field_keeps_its_choice(cx: &mut TestAppContext) {
    for multiple in [false, true] {
        let (disabled, set) = switch();
        let (state, cx) = open(cx, (400., 500.), move |state, _, _| {
            Combobox::new("box", state)
                .multiple(multiple)
                .disabled(disabled.get())
                .items(items(5))
                .into_any_element()
        });
        click(cx, "box/input");
        click(cx, "box/combobox-item-1");
        keys(cx, "escape");
        choose(&state, items(1), cx);
        assert!(input_focused(&state, cx));
        set.set(true);
        frames(cx);
        keys(cx, "backspace escape left backspace");
        assert_eq!(labels(&state, cx), ["Item 0"], "várias: {multiple}");
    }
}

#[gpui::test]
fn a_disabled_required_field_does_not_block_the_form(cx: &mut TestAppContext) {
    let sent = Rc::new(Cell::new(0));
    let (state, cx) = open(cx, (400., 500.), {
        let sent = sent.clone();
        move |state, _, _| {
            let sent = sent.clone();
            Form::new("form")
                .control(state)
                .on_submit(move |_, _| sent.set(sent.get() + 1))
                .child(
                    Combobox::new("box", state)
                        .required(true)
                        .disabled(true)
                        .items(items(5)),
                )
                .child(measured("above"))
                .submit(Button::new("send").label("Send"))
                .into_any_element()
        }
    });
    let field = part("box/input").expect("sem campo");
    cx.simulate_click(
        point(field.left() + px(20.), field.bottom() + px(16.)),
        Modifiers::default(),
    );
    frames(cx);
    assert_eq!(sent.get(), 1);
    assert!(!cx.update(|_, cx| state.read(cx).is_invalid()));
}

#[gpui::test]
fn a_disabled_select_button_does_not_open(cx: &mut TestAppContext) {
    let (state, cx) = open(cx, (400., 500.), |state, _, _| {
        Combobox::new("box", state)
            .trigger(SelectButton::new("open").disabled(true))
            .items(items(5))
            .into_any_element()
    });
    click(cx, "box/input");
    assert!(!is_open(&state, cx));
    // A borda é da moldura, fora do botão.
    let edge = part("box/input").expect("sem botão");
    cx.simulate_click(
        point(edge.left() + px(20.), edge.top() + px(0.5)),
        Modifiers::default(),
    );
    frames(cx);
    assert!(!is_open(&state, cx), "a borda abriu");
}

/// Outro item no lugar do que foi apertado não herda o clique.
#[gpui::test]
fn a_list_that_changes_under_the_press_chooses_nothing(cx: &mut TestAppContext) {
    let (changed, set) = switch();
    let (state, cx) = open(cx, (400., 500.), move |state, _, _| {
        let list = if changed.get() {
            vec![ComboboxItem::new("b", "B"), ComboboxItem::new("a", "A")]
        } else {
            vec![ComboboxItem::new("a", "A")]
        };
        Combobox::new("box", state).items(list).into_any_element()
    });
    click(cx, "box/input");
    let first = part("box/combobox-item-0").expect("não abriu").center();
    cx.simulate_mouse_move(first, None, Modifiers::default());
    cx.simulate_mouse_down(first, MouseButton::Left, Modifiers::default());
    frames(cx);
    set.set(true);
    frames(cx);
    cx.simulate_mouse_up(first, MouseButton::Left, Modifiers::default());
    frames(cx);
    assert!(labels(&state, cx).is_empty(), "{:?}", labels(&state, cx));
    // O próximo clique vale.
    click(cx, "box/combobox-item-0");
    assert_eq!(labels(&state, cx), ["B"]);
}

#[gpui::test]
fn disabling_while_open_closes_like_any_other_way(cx: &mut TestAppContext) {
    let (disabled, set) = switch();
    let changes: Rc<RefCell<Vec<bool>>> = Rc::default();
    let (state, cx) = open(cx, (400., 500.), {
        let changes = changes.clone();
        move |state, _, _| {
            let changes = changes.clone();
            Combobox::new("box", state)
                .disabled(disabled.get())
                .on_open_change(move |open, _, _| changes.borrow_mut().push(open))
                .items(items(5))
                .into_any_element()
        }
    });
    choose(&state, items(1), cx);
    click(cx, "box/input");
    cx.simulate_input("zz");
    frames(cx);
    assert_eq!(text(&state, cx), "Item 0zz");
    set.set(true);
    frames(cx);
    set.set(false);
    frames(cx);
    assert!(!is_open(&state, cx));
    assert_eq!(text(&state, cx), "Item 0");
    assert_eq!(*changes.borrow(), [true, false]);
}

#[gpui::test]
fn a_controlled_change_shows_with_the_list_open(cx: &mut TestAppContext) {
    let (state, cx) = open(cx, (400., 500.), |state, _, _| {
        Combobox::new("box", state)
            .items(items(5))
            .into_any_element()
    });
    choose(&state, items(1), cx);
    click(cx, "box/input");
    choose(&state, items(3).split_off(2), cx);
    assert!(is_open(&state, cx));
    assert_eq!(text(&state, cx), "Item 2");
    assert!(part("box/combobox-item-4").is_some(), "a escolha filtrou");
    // A mesma escolha a cada quadro não atrapalha quem digita.
    cx.simulate_input("9");
    choose(&state, items(3).split_off(2), cx);
    assert_eq!(text(&state, cx), "Item 29");
}

#[gpui::test]
fn the_screen_reader_follows_the_highlight(cx: &mut TestAppContext) {
    for (multiple, inside) in [(false, false), (true, false), (false, true)] {
        let (_, cx) = open(cx, (400., 500.), move |state, _, _| {
            let combobox = Combobox::new("box", state)
                .multiple(multiple)
                .accessibility_label("Country")
                .items(items(5));
            if inside {
                combobox.trigger(SelectButton::new("open"))
            } else {
                combobox
            }
            .into_any_element()
        });
        let closed = tree(cx);
        let role = if inside {
            "\"ComboBox\""
        } else {
            "\"EditableComboBox\""
        };
        let field = |tree: &str, role: &str| {
            nodes(tree)
                .find(|node| node.contains(role) && node.contains("\"Country\""))
                .unwrap_or_else(|| panic!("sem {role}: {tree}"))
                .to_string()
        };
        assert!(
            field(&closed, role).contains("\"expanded\": false"),
            "{closed}"
        );
        click(cx, "box/input");
        let open = tree(cx);
        assert!(field(&open, role).contains("\"expanded\": true"), "{open}");
        assert!(open.contains("\"active_descendant_focus\": null"), "{open}");
        for ix in 0..3 {
            keys(cx, "down");
            let tree = tree(cx);
            let id = tree
                .split("\"active_descendant_focus\": \"")
                .nth(1)
                .and_then(|rest| rest.split('"').next())
                .unwrap_or_else(|| panic!("sem destaque: {tree}"));
            let node = tree
                .split(&format!("\"{id}\": {{"))
                .nth(1)
                .and_then(|rest| rest.split('}').next())
                .expect("o destaque não está na árvore");
            assert!(node.contains(&format!("\"Item {ix}\"")), "{node}");
            assert!(node.contains("\"ListBoxOption\""), "{node}");
        }
        // O teclado continua no campo.
        keys(cx, "up escape");
        assert!(tree(cx).contains("\"active_descendant_focus\": null"));
    }
}

#[gpui::test]
fn opening_and_closing_at_once_keeps_the_focus(cx: &mut TestAppContext) {
    let (state, cx) = open(cx, (400., 500.), |state, _, _| {
        Combobox::new("box", state)
            .trigger(Button::new("open").label("Open"))
            .items(items(5))
            .into_any_element()
    });
    cx.update(|window, cx| {
        state.update(cx, |state, cx| {
            state.open(window, cx);
            state.close(window, cx);
        })
    });
    frames(cx);
    assert!(!is_open(&state, cx));
    assert!(
        !input_focused(&state, cx),
        "o foco foi para a busca fechada"
    );
}

/// O gatilho é o último da janela: o Tab dá a volta, sem parar na busca que
/// acabou de sumir.
#[gpui::test]
fn tab_skips_the_search_that_just_closed(cx: &mut TestAppContext) {
    let first: FocusHandle = cx.update(|cx| cx.focus_handle().tab_stop(true));
    let (state, cx) = open(cx, (400., 500.), {
        let first = first.clone();
        move |state, _, _| {
            div()
                .child(div().track_focus(&first).size(px(10.)))
                .child(
                    Combobox::new("box", state)
                        .trigger(SelectButton::new("open"))
                        .items(items(5)),
                )
                .into_any_element()
        }
    });
    with_root(cx);
    for key in ["tab", "shift-tab"] {
        click(cx, "box/input");
        assert!(input_focused(&state, cx));
        keys(cx, key);
        assert!(!is_open(&state, cx));
        assert!(
            cx.update(|window, _| first.is_focused(window)),
            "{key} não chegou ao primeiro controle"
        );
    }
}

#[gpui::test]
fn the_buttons_inside_the_field_are_not_tab_stops(cx: &mut TestAppContext) {
    let next: FocusHandle = cx.update(|cx| cx.focus_handle().tab_stop(true));
    for chosen in [0, 1] {
        let (state, cx) = open(cx, (400., 500.), {
            let next = next.clone();
            move |state, _, _| {
                div()
                    .child(Combobox::new("box", state).show_clear(true).items(items(5)))
                    .child(div().track_focus(&next).size(px(10.)))
                    .into_any_element()
            }
        });
        with_root(cx);
        choose(&state, items(chosen), cx);
        cx.update(|window, cx| {
            state
                .read(cx)
                .input()
                .clone()
                .update(cx, |i, cx| i.focus(window, cx))
        });
        frames(cx);
        keys(cx, "tab");
        assert!(cx.update(|window, _| next.is_focused(window)), "{chosen}");
    }
}

#[gpui::test]
fn a_controlled_choice_clears_the_error(cx: &mut TestAppContext) {
    let (state, cx) = open(cx, (400., 500.), |state, _, _| {
        Form::new("form")
            .control(state)
            .child(Combobox::new("box", state).required(true).items(items(5)))
            .submit(Button::new("send").label("Send"))
            .into_any_element()
    });
    click(cx, "box/input");
    keys(cx, "enter");
    assert!(cx.update(|_, cx| state.read(cx).is_invalid()));
    choose(&state, items(1), cx);
    assert!(!cx.update(|_, cx| state.read(cx).is_invalid()));
}

#[gpui::test]
fn removing_the_focused_chip_from_outside_keeps_the_keyboard(cx: &mut TestAppContext) {
    let (state, cx) = open(cx, (400., 500.), |state, _, _| {
        Combobox::new("box", state)
            .multiple(true)
            .items(items(5))
            .into_any_element()
    });
    choose(&state, items(3), cx);
    click(cx, "box/input");
    keys(cx, "escape left");
    assert!(!input_focused(&state, cx));
    choose(&state, items(2), cx);
    keys(cx, "delete");
    assert_eq!(labels(&state, cx), ["Item 0"], "a última não tinha o foco");
    choose(&state, Vec::new(), cx);
    assert!(
        input_focused(&state, cx),
        "sem etiquetas, o foco é do campo"
    );
}

#[gpui::test]
fn dragging_from_one_item_to_another_chooses_the_last(cx: &mut TestAppContext) {
    let (state, cx) = open(cx, (400., 500.), |state, _, _| {
        Combobox::new("box", state)
            .items(items(5))
            .into_any_element()
    });
    click(cx, "box/input");
    let from = part("box/combobox-item-0").expect("não abriu").center();
    let to = part("box/combobox-item-2").expect("não abriu").center();
    cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::default());
    frames(cx);
    cx.simulate_mouse_move(to, MouseButton::Left, Modifiers::default());
    frames(cx);
    cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::default());
    frames(cx);
    assert_eq!(labels(&state, cx), ["Item 2"]);
}

#[gpui::test]
fn late_results_still_get_the_first_highlight(cx: &mut TestAppContext) {
    let (arrived, set) = switch();
    let (state, cx) = open(cx, (400., 500.), move |state, _, _| {
        Combobox::new("box", state)
            .auto_highlight(AutoHighlight::InputChange)
            .filter(AutocompleteFilter::None)
            .items(items(if arrived.get() { 3 } else { 0 }))
            .into_any_element()
    });
    click(cx, "box/input");
    cx.simulate_input("it");
    frames(cx);
    assert_eq!(highlighted(&state, cx), None);
    set.set(true);
    frames(cx);
    assert_eq!(highlighted(&state, cx).as_deref(), Some("Item 0"));
}

struct Leaving(Option<Entity<ComboboxState>>);

impl Render for Leaving {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().children(self.0.as_ref().map(|state| {
            let (value, open) = (state.clone(), state.clone());
            Combobox::new("box", state)
                .on_value_change(move |_, _, cx| _ = value.read(cx).is_open())
                .on_open_change(move |_, _, cx| _ = open.read(cx).is_open())
        }))
    }
}

/// Um aviso que captura o próprio estado não o prende na memória.
#[gpui::test]
fn a_listener_with_the_state_does_not_leak_it(cx: &mut TestAppContext) {
    cx.update(coss_gpui::init);
    let (view, cx) = cx.add_window_view(|window, cx| {
        Leaving(Some(
            cx.new(|cx| ComboboxState::new(window, cx, |input| input)),
        ))
    });
    frames(cx);
    let weak = view.update(cx, |view, _| view.0.take().expect("sem estado").downgrade());
    frames(cx);
    assert!(weak.upgrade().is_none(), "o estado ficou na memória");
}

/// Marcar a lista não percorre a escolha inteira a cada item.
#[gpui::test]
fn a_huge_choice_does_not_slow_the_list(cx: &mut TestAppContext) {
    let (state, cx) = open(cx, (400., 500.), |state, _, _| {
        Combobox::new("box", state)
            .multiple(true)
            .trigger(Button::new("open").label("Open"))
            .items(items(400))
            .into_any_element()
    });
    click(cx, "box/input");
    let time = |cx: &mut VisualTestContext| {
        (0..3)
            .map(|_| {
                let start = std::time::Instant::now();
                frames(cx);
                start.elapsed()
            })
            .min()
            .expect("sem medida")
    };
    let few = time(cx);
    let many = (0..100_000)
        .map(|ix| ComboboxItem::new(format!("x{ix}"), "X"))
        .collect();
    choose(&state, many, cx);
    let many = time(cx);
    assert!(
        many < few * 8,
        "{few:?} com nada escolhido, {many:?} com muito"
    );
}

/// Com várias escolhas não há busca por digitação: nada guarda os itens.
#[gpui::test]
fn a_closed_multiple_trigger_keeps_no_items(cx: &mut TestAppContext) {
    // Longo: um texto curto não usa o `Arc`.
    let label: Arc<str> = "Item ".repeat(20).into();
    let (_, cx) = open(cx, (400., 500.), {
        let label = label.clone();
        move |state, _, _| {
            Combobox::new("box", state)
                .multiple(true)
                .trigger(Button::new("open").label("Open"))
                .items([ComboboxItem::new("a", label.clone())])
                .into_any_element()
        }
    });
    frames(cx);
    assert_eq!(Arc::strong_count(&label), 2);
}

#[gpui::test]
fn typing_on_the_trigger_respects_the_limit(cx: &mut TestAppContext) {
    let (state, cx) = open(cx, (400., 500.), |state, _, _| {
        fruits(state).limit(1).into_any_element()
    });
    cx.update(|window, cx| state.update(cx, |state, cx| state.focus(window, cx)));
    frames(cx);
    keys(cx, "b");
    assert!(labels(&state, cx).is_empty(), "{:?}", labels(&state, cx));
    keys(cx, "a");
    assert_eq!(labels(&state, cx), ["Apple"]);
}

fn fruits(state: &Entity<ComboboxState>) -> Combobox {
    Combobox::new("box", state)
        .trigger(SelectButton::new("open"))
        .items([
            ComboboxItem::new("a", "Apple"),
            ComboboxItem::new("b", "Banana"),
        ])
}

#[gpui::test]
fn leaving_the_trigger_ends_the_typed_search(cx: &mut TestAppContext) {
    let other: FocusHandle = cx.update(|cx| cx.focus_handle());
    let (state, cx) = open(cx, (400., 500.), {
        let other = other.clone();
        move |state, _, _| {
            div()
                .child(fruits(state))
                .child(div().track_focus(&other).size(px(10.)))
                .into_any_element()
        }
    });
    cx.update(|window, cx| state.update(cx, |state, cx| state.focus(window, cx)));
    frames(cx);
    keys(cx, "a");
    assert_eq!(labels(&state, cx), ["Apple"]);
    cx.update(|window, cx| window.focus(&other, cx));
    frames(cx);
    cx.update(|window, cx| state.update(cx, |state, cx| state.focus(window, cx)));
    frames(cx);
    keys(cx, "b");
    assert_eq!(labels(&state, cx), ["Banana"]);
}

#[gpui::test]
fn enter_with_a_modifier_does_not_choose(cx: &mut TestAppContext) {
    let (state, cx) = open(cx, (400., 500.), |state, _, _| {
        Combobox::new("box", state)
            .items(items(5))
            .into_any_element()
    });
    click(cx, "box/input");
    for enter in ["shift-enter", "ctrl-enter"] {
        keys(cx, "down");
        assert_eq!(highlighted(&state, cx).as_deref(), Some("Item 0"));
        keys(cx, enter);
        assert!(labels(&state, cx).is_empty(), "{enter}");
        assert!(is_open(&state, cx), "{enter}");
    }
    keys(cx, "enter");
    assert_eq!(labels(&state, cx), ["Item 0"]);
}

/// O envio implícito do navegador: sem botão, só com um campo.
#[gpui::test]
fn enter_submits_a_form_without_a_button(cx: &mut TestAppContext) {
    for (fields, expected) in [(1, 1), (2, 0)] {
        let sent = Rc::new(Cell::new(0));
        let (state, cx) = open(cx, (400., 500.), {
            let sent = sent.clone();
            move |state, _, _| {
                let sent = sent.clone();
                (0..fields)
                    .fold(Form::new("form"), |form, _| form.control(state))
                    .on_submit(move |_, _| sent.set(sent.get() + 1))
                    .child(Combobox::new("box", state).items(items(5)))
                    .into_any_element()
            }
        });
        click(cx, "box/input");
        keys(cx, "enter");
        assert!(!is_open(&state, cx));
        assert_eq!(sent.get(), expected, "com {fields} campos");
    }
}

#[gpui::test]
fn a_single_choice_holds_one_item(cx: &mut TestAppContext) {
    for multiple in [false, true] {
        let (state, cx) = open(cx, (400., 500.), move |state, _, _| {
            Combobox::new("box", state)
                .multiple(multiple)
                .items(items(5))
                .into_any_element()
        });
        cx.update(|_, cx| {
            state.update(cx, |state, cx| {
                state.set_selected(items(2), cx);
                assert_eq!(state.selected().len(), if multiple { 2 } else { 1 });
            })
        });
    }
    let (state, cx) = open(cx, (400., 500.), |_, window, cx| {
        let state = window.use_keyed_state("own", cx, |window, cx| {
            ComboboxState::new(window, cx, |input| input).default_value(items(2))
        });
        assert!(state.read(cx).selected().len() <= 2);
        let count = state.read(cx).selected().len();
        div()
            .child(Combobox::new("box", &state).items(items(5)))
            .children(probe::here(
                || "count".to_string(),
                "test",
                probe::square(),
                Some(count as f32),
            ))
            .into_any_element()
    });
    _ = state;
    frames(cx);
    let count = probe::parts().into_iter().find(|part| part.key == "count");
    assert_eq!(count.and_then(|part| part.value), Some(1.));
}

#[gpui::test]
fn the_label_names_the_trigger_and_the_search(cx: &mut TestAppContext) {
    let (state, cx) = open(cx, (400., 500.), |state, _, _| {
        fruits(state)
            .accessibility_label("Country")
            .into_any_element()
    });
    choose(&state, vec![ComboboxItem::new("a", "Apple")], cx);
    click(cx, "box/input");
    let tree = tree(cx);
    let named: Vec<_> = nodes(&tree)
        .filter(|node| node.contains("\"Country\""))
        .collect();
    assert!(
        named
            .iter()
            .any(|node| node.contains("\"ComboBox\"") && node.contains("\"Apple\"")),
        "{tree}"
    );
    assert!(
        named
            .iter()
            .any(|node| node.contains("\"EditableComboBox\"")),
        "{tree}"
    );
}
