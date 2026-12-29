//! A [`Sidebar`] e a dica com foco, memória e movimento reduzido. Cada teste
//! daqui nasceu de um defeito achado na auditoria de 29/12/2026.

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use coss_gpui::kit::base::{ReduceMotionPreference, set_reduce_motion_preference};
use coss_gpui::kit::{
    AnyElement, App, Context, FocusHandle, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, Styled as _, Window, canvas, div, px, size,
};
use coss_gpui::{Sidebar, SidebarHandle, SidebarInset, SidebarProvider, SidebarTrigger, Tooltip};
use gpui::{TestAppContext, VisualTestContext};

type Build = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;

struct View(Build);

impl Render for View {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child((self.0)(window, cx))
    }
}

fn open(
    cx: &mut TestAppContext,
    build: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
) -> &mut VisualTestContext {
    cx.update(coss_gpui::init);
    let executor = cx.executor();
    coss_gpui::clock::set_source(Some(Box::new(move || executor.now())));
    let (_, cx) = cx.add_window_view(move |_, _| View(Rc::new(build)));
    cx.simulate_resize(size(px(800.), px(400.)));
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

fn frames(cx: &mut VisualTestContext, count: usize) {
    for _ in 0..count {
        frame(cx);
    }
}

#[gpui::test]
fn a_sidebar_out_of_view_is_out_of_the_tab_order(cx: &mut TestAppContext) {
    let inside: FocusHandle = cx.update(|cx| cx.focus_handle().tab_stop(true));
    let cx = open(cx, {
        let inside = inside.clone();
        move |window, cx| {
            let sidebar = SidebarHandle::new("app", window, cx);
            SidebarProvider::new(&sidebar)
                .child(Sidebar::new(&sidebar).child(div().h(px(40.)).track_focus(&inside)))
                .child(SidebarInset::new().child(SidebarTrigger::new(&sidebar)))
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
    assert!(reached(cx), "aberta, o conteúdo recebe o foco");
    cx.simulate_keystrokes("ctrl-b");
    frames(cx, 30);
    assert!(!reached(cx), "fora da vista, não");
    cx.simulate_keystrokes("ctrl-b");
    frames(cx, 30);
    assert!(reached(cx), "de volta, de novo");
}

#[gpui::test]
fn two_triggers_are_two_tab_stops(cx: &mut TestAppContext) {
    let cx = open(cx, |window, cx| {
        let sidebar = SidebarHandle::new("app", window, cx);
        SidebarProvider::new(&sidebar)
            .child(Sidebar::new(&sidebar))
            .child(
                SidebarInset::new()
                    .child(SidebarTrigger::new(&sidebar))
                    .child(SidebarTrigger::new(&sidebar)),
            )
            .into_any_element()
    });
    let mut stops = Vec::new();
    for _ in 0..2 {
        cx.update(|window, cx| window.focus_next(cx));
        frame(cx);
        stops.push(cx.update(|window, cx| window.focused(cx)));
    }
    assert!(stops[0].is_some());
    assert_ne!(stops[0], stops[1]);
}

/// O aviso pode guardar o estado da própria Sidebar sem prendê-la na memória.
#[gpui::test]
fn a_sidebar_that_left_the_screen_ignores_the_shortcut(cx: &mut TestAppContext) {
    let (shown, calls) = (Rc::new(Cell::new(true)), Rc::new(Cell::new(0)));
    let cx = open(cx, {
        let (shown, calls) = (shown.clone(), calls.clone());
        move |window, cx| {
            if !shown.get() {
                return div().into_any_element();
            }
            let sidebar = SidebarHandle::new("app", window, cx);
            let (own, calls) = (sidebar.clone(), calls.clone());
            SidebarProvider::new(&sidebar)
                .on_open_change(move |open, _, cx| {
                    assert_eq!(own.is_open(cx), open);
                    calls.set(calls.get() + 1);
                })
                .child(Sidebar::new(&sidebar))
                .into_any_element()
        }
    });
    cx.simulate_keystrokes("ctrl-b");
    frames(cx, 30);
    assert_eq!(calls.get(), 1);
    shown.set(false);
    frames(cx, 3);
    cx.simulate_keystrokes("ctrl-b");
    frames(cx, 3);
    assert_eq!(calls.get(), 1);
}

#[gpui::test]
fn a_tooltip_does_not_fade_with_reduced_motion(cx: &mut TestAppContext) {
    let paints = Rc::new(Cell::new(0));
    let button: FocusHandle = cx.update(|cx| cx.focus_handle().tab_stop(true));
    let cx = open(cx, {
        let (paints, button) = (paints.clone(), button.clone());
        move |_, _| {
            let paints = paints.clone();
            Tooltip::new("tip", div().size(px(40.)).track_focus(&button))
                .content_element(
                    canvas(|_, _, _| {}, move |_, _, _, _| paints.set(paints.get() + 1))
                        .size(px(20.)),
                )
                .into_any_element()
        }
    });
    cx.update(|_, cx| set_reduce_motion_preference(ReduceMotionPreference::Reduce, cx));
    cx.simulate_keystrokes("tab");
    cx.update(|window, cx| button.focus(window, cx));
    frames(cx, 3);
    assert!(paints.get() > 0, "a dica abre com o foco");
    cx.update(|window, cx| window.blur(cx));
    frame(cx);
    paints.set(0);
    frames(cx, 3);
    assert_eq!(paints.get(), 0, "fechada, some de uma vez");
}
