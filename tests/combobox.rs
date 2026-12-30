//! O [`Combobox`] com a janela ativa (o portão sem janela roda com ela
//! inativa, e nela o GPUI não avisa quando o foco sai), em janelas pequenas e
//! com quem usa mexendo no estado de dentro dos avisos.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use coss_gpui::kit::{
    AnyElement, App, AppContext as _, Bounds, Context, Entity, FocusHandle, Focusable as _,
    InteractiveElement as _, IntoElement, Modifiers, MouseButton, ParentElement as _, Pixels,
    Render, Styled as _, Window, div, point, px, size,
};
use coss_gpui::{
    Button, Combobox, ComboboxGroup, ComboboxItem, ComboboxState, Form, SelectButton, probe,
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
