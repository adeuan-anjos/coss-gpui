//! O [`Resizable`] com o mouse e o teclado de verdade numa janela de teste.
//! Cada teste daqui nasceu de um defeito achado na auditoria de 29/12/2026.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::time::Duration;

use coss_gpui::kit::{
    AnyElement, App, Context, FocusHandle, InteractiveElement as _, IntoElement, Modifiers,
    MouseButton, MouseDownEvent, MouseUpEvent, ParentElement as _, Pixels, PlatformInput, Point,
    Render, ScrollHandle, Styled as _, Window, canvas, div, point, px, size,
};
use coss_gpui::{
    Dialog, DialogHandle, DialogPanel, DialogPopup, Resizable, ResizableLayout, ResizablePanel,
    ResizablePanelLayout, ResizableState, ScrollArea, Slider,
};
use gpui::{TestAppContext, VisualTestContext};

type Build = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;

struct View(Build);

impl Render for View {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child((self.0)(window, cx))
    }
}

/// Os tamanhos desenhados, pelo nome do painel.
#[derive(Clone, Default)]
struct Sizes(Rc<RefCell<HashMap<&'static str, f32>>>);

impl Sizes {
    fn mark(&self, name: &'static str) -> impl IntoElement + use<> {
        let sizes = self.0.clone();
        canvas(
            move |bounds, _, _| {
                sizes.borrow_mut().insert(name, bounds.size.width.into());
            },
            |_, _, _, _| {},
        )
        .size_full()
    }

    #[track_caller]
    fn are(&self, expected: [f32; 3]) {
        let sizes = self.0.borrow();
        let now = ["a", "b", "c"].map(|name| sizes[name]);
        for (now, expected) in now.iter().zip(expected) {
            assert!((now - expected).abs() <= 1., "{sizes:?} != {expected:?}");
        }
    }
}

fn open(
    width: f32,
    cx: &mut TestAppContext,
    build: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
) -> &mut VisualTestContext {
    cx.update(coss_gpui::init);
    let executor = cx.executor();
    coss_gpui::clock::set_source(Some(Box::new(move || executor.now())));
    let (_, cx) = cx.add_window_view(move |_, _| View(Rc::new(build)));
    cx.simulate_resize(size(px(width), px(300.)));
    frame(cx);
    frame(cx);
    cx
}

fn frame(cx: &mut VisualTestContext) {
    cx.executor().advance_clock(Duration::from_millis(16));
    cx.update(|window, cx| {
        window.refresh();
        window.draw(cx).clear(cx)
    });
    cx.run_until_parked();
}

fn state(cx: &mut TestAppContext) -> ResizableState {
    cx.update(|cx| ResizableState::create("panels", ResizableLayout::default(), cx))
}

fn at(x: f32) -> Point<Pixels> {
    point(px(x), px(150.))
}

fn drag(cx: &mut VisualTestContext, from: Point<Pixels>, to: Point<Pixels>) {
    let none = Modifiers::default();
    cx.simulate_mouse_move(from, None, none);
    cx.simulate_mouse_down(from, MouseButton::Left, none);
    frame(cx);
    cx.simulate_mouse_move(to, Some(MouseButton::Left), none);
    frame(cx);
    cx.simulate_mouse_up(to, MouseButton::Left, none);
    frame(cx);
}

fn press(position: Point<Pixels>, clicks: usize) -> [PlatformInput; 2] {
    [
        PlatformInput::MouseDown(MouseDownEvent {
            button: MouseButton::Left,
            position,
            click_count: clicks,
            ..Default::default()
        }),
        PlatformInput::MouseUp(MouseUpEvent {
            button: MouseButton::Left,
            position,
            click_count: clicks,
            modifiers: Modifiers::default(),
        }),
    ]
}

/// Três painéis `a`, `b` e `c`.
fn three(
    state: &ResizableState,
    sizes: &Sizes,
    panel: impl Fn(usize, ResizablePanel) -> ResizablePanel + 'static,
) -> impl Fn(&mut Window, &mut App) -> AnyElement + 'static {
    let (state, sizes) = (state.clone(), sizes.clone());
    move |_, _| {
        ["a", "b", "c"]
            .into_iter()
            .enumerate()
            .fold(Resizable::horizontal(&state), |group, (ix, name)| {
                group.panel(panel(ix, ResizablePanel::new()).child(sizes.mark(name)))
            })
            .into_any_element()
    }
}

#[gpui::test]
fn a_hidden_panel_is_out_of_the_tab_order(cx: &mut TestAppContext) {
    let state = state(cx);
    let inside: FocusHandle = cx.update(|cx| cx.focus_handle().tab_stop(true));
    let cx = open(401., cx, {
        let (state, inside) = (state.clone(), inside.clone());
        move |_, _| {
            Resizable::horizontal(&state)
                .panel(
                    ResizablePanel::new()
                        .size(200.)
                        .collapsible(0.)
                        .child(div().size_full().track_focus(&inside)),
                )
                .panel(ResizablePanel::new())
                .into_any_element()
        }
    });
    let reached = |cx: &mut VisualTestContext| {
        (0..4).any(|_| {
            cx.update(|window, cx| window.focus_next(cx));
            frame(cx);
            cx.update(|window, _| inside.is_focused(window))
        })
    };
    assert!(reached(cx), "aberto, o conteúdo recebe o foco");
    cx.update(|window, cx| {
        window.blur(cx);
        state.set_collapsed(0, true, cx)
    });
    frame(cx);
    assert!(!reached(cx), "recolhido a zero, não");
}

#[gpui::test]
fn escape_in_a_dialog_gives_up_the_drag_first(cx: &mut TestAppContext) {
    let state = state(cx);
    let slot: Rc<RefCell<Option<DialogHandle>>> = Rc::default();
    let place = Rc::new(Cell::new(0f32));
    let cx = open(800., cx, {
        let (state, slot, place) = (state.clone(), slot.clone(), place.clone());
        move |window, cx| {
            let dialog = DialogHandle::new("dialog", window, cx);
            *slot.borrow_mut() = Some(dialog.clone());
            let (state, place) = (state.clone(), place.clone());
            Dialog::new(&dialog)
                .popup(move |_, _, _| {
                    let place = place.clone();
                    DialogPopup::new().panel(
                        DialogPanel::new("panel").child(
                            div().h(px(120.)).w_full().child(
                                Resizable::horizontal(&state)
                                    .panel(
                                        ResizablePanel::new().size(150.).child(
                                            canvas(
                                                move |bounds, _, _| {
                                                    place.set(bounds.right().into())
                                                },
                                                |_, _, _, _| {},
                                            )
                                            .size_full(),
                                        ),
                                    )
                                    .panel(ResizablePanel::new()),
                            ),
                        ),
                    )
                })
                .into_any_element()
        }
    });
    let dialog = slot.borrow().clone().unwrap();
    cx.update(|window, cx| dialog.open(window, cx));
    for _ in 0..40 {
        frame(cx);
    }
    let from = at(place.get() + 0.5);
    let none = Modifiers::default();
    cx.simulate_mouse_move(from, None, none);
    cx.simulate_mouse_down(from, MouseButton::Left, none);
    frame(cx);
    cx.simulate_mouse_move(from + point(px(40.), px(0.)), Some(MouseButton::Left), none);
    frame(cx);
    assert_eq!(
        cx.update(|_, cx| state.layout(cx)).panels[0].size,
        Some(190.)
    );
    cx.simulate_keystrokes("escape");
    frame(cx);
    assert!(cx.update(|_, cx| dialog.is_open(cx)), "o diálogo fica");
    assert_eq!(cx.update(|_, cx| state.layout(cx)), Default::default());
    cx.simulate_mouse_up(from, MouseButton::Left, none);
    frame(cx);
    // Sem nada na mão, o Esc é do diálogo.
    cx.simulate_keystrokes("escape");
    frame(cx);
    assert!(!cx.update(|_, cx| dialog.is_open(cx)));
}

#[gpui::test]
fn a_click_between_two_frames_lets_go(cx: &mut TestAppContext) {
    let (state, sizes) = (state(cx), Sizes::default());
    let cx = open(602., cx, three(&state, &sizes, |_, panel| panel));
    cx.simulate_mouse_move(at(200.5), None, Modifiers::default());
    // Apertar e soltar sem um quadro no meio.
    cx.update(|window, cx| {
        for event in press(at(200.5), 1) {
            window.dispatch_event(event, cx);
        }
    });
    frame(cx);
    cx.simulate_mouse_move(at(260.), Some(MouseButton::Left), Modifiers::default());
    frame(cx);
    sizes.are([200., 200., 200.]);
}

#[gpui::test]
fn a_shrunk_window_does_not_move_the_panels_nobody_dragged(cx: &mut TestAppContext) {
    let (state, sizes) = (state(cx), Sizes::default());
    let cx = open(602., cx, three(&state, &sizes, |_, panel| panel.size(200.)));
    sizes.are([200., 200., 200.]);
    cx.simulate_resize(size(px(452.), px(300.)));
    frame(cx);
    frame(cx);
    sizes.are([150., 150., 150.]);
    drag(cx, at(150.5), at(180.5));
    sizes.are([180., 120., 150.]);
}

#[gpui::test]
fn a_fixed_panel_never_passes_its_largest_size(cx: &mut TestAppContext) {
    let (state, sizes) = (state(cx), Sizes::default());
    // Sem elástico, quem não tem máximo ocupa o resto.
    let cx = open(
        802.,
        cx,
        three(&state, &sizes, |ix, panel| match ix {
            1 => panel.size(150.),
            _ => panel.size(150.).max(180.),
        }),
    );
    sizes.are([150., 500., 150.]);
    drag(cx, at(150.5), at(300.));
    sizes.are([180., 470., 150.]);
}

#[gpui::test]
fn every_panel_with_a_largest_size_keeps_it(cx: &mut TestAppContext) {
    let (state, sizes) = (state(cx), Sizes::default());
    open(
        802.,
        cx,
        three(&state, &sizes, |_, panel| panel.size(150.).max(180.)),
    );
    sizes.are([180., 180., 180.]);
}

#[gpui::test]
fn a_collapsing_panel_gives_its_space_to_the_side_of_the_drag(cx: &mut TestAppContext) {
    let (state, sizes) = (state(cx), Sizes::default());
    let cx = open(
        602.,
        cx,
        three(&state, &sizes, |ix, panel| match ix {
            0 => panel.size(200.),
            1 => panel.collapsible(0.),
            _ => panel,
        }),
    );
    drag(cx, at(200.5), at(360.5));
    sizes.are([400., 0., 200.]);
}

#[gpui::test]
fn a_double_click_brings_the_first_sizes_back(cx: &mut TestAppContext) {
    let (state, sizes) = (state(cx), Sizes::default());
    let cx = open(
        602.,
        cx,
        three(&state, &sizes, |ix, panel| {
            if ix == 0 { panel.size(200.) } else { panel }
        }),
    );
    drag(cx, at(200.5), at(250.5));
    sizes.are([250., 150., 200.]);
    for clicks in [1, 2] {
        for event in press(at(250.5), clicks) {
            cx.update(|window, cx| window.dispatch_event(event, cx));
            frame(cx);
        }
    }
    sizes.are([200., 200., 200.]);
}

/// Uma área que rola, com `child` no alto.
fn scrolling(handle: &ScrollHandle, child: impl IntoElement) -> AnyElement {
    div()
        .size_full()
        .child(
            ScrollArea::new("area")
                .vertical(true)
                .track_scroll(handle)
                .child(div().h(px(300.)).w_full().flex_none().child(child))
                .child(div().h(px(900.)).w_full().flex_none()),
        )
        .into_any_element()
}

#[gpui::test]
fn the_arrows_move_the_divider_inside_a_scroll_area(cx: &mut TestAppContext) {
    let (state, handle) = (state(cx), ScrollHandle::new());
    let cx = open(400., cx, {
        let (state, handle) = (state.clone(), handle.clone());
        move |_, _| {
            scrolling(
                &handle,
                Resizable::vertical(&state)
                    .panel(ResizablePanel::new().size(120.).min(60.))
                    .panel(ResizablePanel::new().min(60.)),
            )
        }
    });
    let line = point(px(200.), px(120.5));
    drag(cx, line, line);
    let height = |cx: &mut VisualTestContext| {
        cx.update(|_, cx| state.layout(cx).panels.first().and_then(|p| p.size))
    };
    for (key, expected) in [
        ("down", 130.),
        ("shift-down", 180.),
        ("home", 60.),
        ("end", 239.),
    ] {
        cx.simulate_keystrokes(key);
        frame(cx);
        assert_eq!(height(cx), Some(expected), "{key}");
        assert_eq!(f32::from(handle.offset().y), 0., "{key} rolou a área");
    }
}

#[gpui::test]
fn the_arrows_move_a_slider_inside_a_scroll_area(cx: &mut TestAppContext) {
    let handle = ScrollHandle::new();
    let value = Rc::new(Cell::new(50f32));
    let cx = open(400., cx, {
        let (handle, value) = (handle.clone(), value.clone());
        move |_, _| {
            let value = value.clone();
            scrolling(
                &handle,
                Slider::uncontrolled("slider", 50.)
                    .on_value_change(move |now, _, _| value.set(now)),
            )
        }
    });
    cx.update(|window, cx| window.focus_next(cx));
    frame(cx);
    let mut tries = 0;
    while value.get() == 50. && tries < 3 {
        cx.simulate_keystrokes("down");
        frame(cx);
        if value.get() == 50. {
            cx.update(|window, cx| window.focus_next(cx));
            handle.set_offset(point(px(0.), px(0.)));
            frame(cx);
        }
        tries += 1;
    }
    assert_eq!(value.get(), 49.);
    assert_eq!(f32::from(handle.offset().y), 0.);
}

#[gpui::test]
fn a_broken_saved_layout_still_fills_the_group(cx: &mut TestAppContext) {
    let (state, sizes) = (state(cx), Sizes::default());
    let cx = open(602., cx, three(&state, &sizes, |_, panel| panel));
    for bad in [-1., 0., f32::NAN, f32::INFINITY] {
        let panel = ResizablePanelLayout {
            size: Some(bad),
            collapsed: false,
        };
        let layout = ResizableLayout {
            // Um painel a mais do que existe também não atrapalha.
            panels: vec![panel; 4],
        };
        cx.update(|_, cx| state.set_layout(layout, cx));
        frame(cx);
        frame(cx);
        sizes.are([200., 200., 200.]);
    }
}

#[gpui::test]
fn nothing_changed_is_not_reported(cx: &mut TestAppContext) {
    let state = state(cx);
    let changes = Rc::new(Cell::new(0));
    let cx = open(501., cx, {
        let (state, changes) = (state.clone(), changes.clone());
        move |_, _| {
            let changes = changes.clone();
            Resizable::horizontal(&state)
                .panel(ResizablePanel::new().size(100.))
                .panel(ResizablePanel::new())
                .on_change(move |_, _, _| changes.set(changes.get() + 1))
                .into_any_element()
        }
    });
    drag(cx, at(100.5), at(100.5));
    cx.simulate_keystrokes("left");
    frame(cx);
    cx.simulate_keystrokes("home");
    frame(cx);
    for clicks in [1, 2] {
        for event in press(at(100.5), clicks) {
            cx.update(|window, cx| window.dispatch_event(event, cx));
            frame(cx);
        }
    }
    assert_eq!(changes.get(), 0);
    cx.simulate_keystrokes("right");
    frame(cx);
    assert_eq!(changes.get(), 1);
}

/// Cada divisória se distingue das outras: o nome do painel que ela controla e
/// a orientação da linha.
#[gpui::test]
fn a_screen_reader_tells_the_dividers_apart(cx: &mut TestAppContext) {
    let (outer, inner) = (state(cx), state(cx));
    let cx = open(900., cx, move |_, _| {
        Resizable::horizontal(&outer)
            .panel(ResizablePanel::new().label("Players"))
            .panel(ResizablePanel::new())
            .panel(
                ResizablePanel::new().child(
                    Resizable::vertical(&inner)
                        .panel(ResizablePanel::new().label("Board"))
                        .panel(ResizablePanel::new().label("Moves")),
                ),
            )
            .into_any_element()
    });
    cx.simulate_accessibility_activation();
    frame(cx);
    frame(cx);
    let tree = cx
        .update(|window, _| window.debug_a11y_tree_json())
        .unwrap();
    let dividers: Vec<&str> = (tree.split("\"accesskit_id\""))
        .filter(|node| node.contains("\"Splitter\""))
        .collect();
    assert_eq!(dividers.len(), 3, "{tree}");
    for (name, orientation) in [
        ("Players", "Vertical"),
        ("Panel 2", "Vertical"),
        ("Board", "Horizontal"),
    ] {
        let found = dividers.iter().filter(|node| {
            node.contains(&format!("\"{name}\"")) && node.contains(&format!("\"{orientation}\""))
        });
        assert_eq!(found.count(), 1, "{name}: {dividers:#?}");
    }
}

/// Depois de um painel de tamanho fixo, a divisória fala do que ela muda.
#[gpui::test]
fn a_divider_after_a_fixed_panel_speaks_of_the_one_it_changes(cx: &mut TestAppContext) {
    let state = state(cx);
    let cx = open(602., cx, move |_, _| {
        Resizable::horizontal(&state)
            .panel(ResizablePanel::new().label("Players"))
            .panel(ResizablePanel::new().label("Clock").size(100.).max(100.))
            .panel(ResizablePanel::new().label("Board"))
            .into_any_element()
    });
    cx.simulate_accessibility_activation();
    let value = |cx: &mut VisualTestContext| {
        frame(cx);
        frame(cx);
        let tree = cx
            .update(|window, _| window.debug_a11y_tree_json())
            .unwrap();
        let node = (tree.split("\"accesskit_id\""))
            .find(|node| node.contains("Players, after Clock"))
            .unwrap_or_else(|| panic!("{tree}"))
            .to_owned();
        let value = node.split("\"numeric_value\": ").nth(1).unwrap();
        let end = value.find([',', '\n']).unwrap();
        value[..end].parse::<f32>().unwrap()
    };
    let before = value(cx);
    drag(cx, at(before + 101.5), at(before + 131.5));
    assert_eq!(value(cx) - before, 30.);
}
