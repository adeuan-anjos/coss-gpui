//! Clicar, focar e passar o mouse refazem só a view em que a peça está: as
//! vizinhas, guardadas em cache, são reaproveitadas. E quem mostra o foco
//! continua atualizado, também guardado em cache.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use coss_gpui::kit::{
    AnyElement, App, AppContext as _, Context, Entity, FocusHandle, InteractiveElement as _,
    IntoElement, Modifiers, MouseButton, ParentElement as _, Pixels, Point, Render,
    StatefulInteractiveElement as _, StyleRefinement, Styled as _, Window, div, point,
    prelude::FluentBuilder as _, px, rgb, size,
};
use coss_gpui::{
    Button, DataTable, DataTableState, Menu, MenuItem, RadialMenu, RadialMenuItem, ScrollArea,
    SegmentedControl, SegmentedControlItem, Switch, TableColumn, Tooltip, probe,
};
use gpui::{TestAppContext, VisualTestContext};

type Build = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;

/// Uma view que conta quantas vezes foi desenhada.
struct Counted {
    build: Build,
    drawn: usize,
}

impl Render for Counted {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.drawn += 1;
        div().size_full().child((self.build)(window, cx))
    }
}

/// Uma linha de views em cache, cada uma com 300 px de largura.
struct Row(Vec<Entity<Counted>>);

impl Render for Row {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().flex().children(self.0.iter().map(|view| {
            let full = StyleRefinement::default().size_full();
            div()
                .w(px(WIDTH))
                .h_full()
                .flex_shrink_0()
                .child(view.clone().cached(full))
        }))
    }
}

const WIDTH: f32 = 300.;

struct Page<'a> {
    views: Vec<Entity<Counted>>,
    cx: &'a mut VisualTestContext,
}

fn open(cx: &mut TestAppContext, builds: Vec<Build>) -> Page<'_> {
    cx.update(coss_gpui::init);
    let executor = cx.executor();
    coss_gpui::clock::set_source(Some(Box::new(move || executor.now())));
    probe::enable();
    probe::clear();
    let views: Vec<_> = builds
        .into_iter()
        .map(|build| cx.new(|_| Counted { build, drawn: 0 }))
        .collect();
    let row = views.clone();
    let (_, cx) = cx.add_window_view(move |_, _| Row(row));
    cx.simulate_resize(size(px(1200.), px(600.)));
    let mut page = Page { views, cx };
    page.move_to(point(px(1190.), px(590.)));
    page.settle();
    page
}

impl Page<'_> {
    /// Meio segundo de quadros, sem forçar nenhum: só o que a janela pede.
    fn settle(&mut self) {
        for _ in 0..32 {
            self.cx.executor().advance_clock(Duration::from_millis(16));
            // Fim de uma atualização: a janela que pediu um quadro o desenha.
            self.cx.update(|_, _| {});
            self.cx.run_until_parked();
        }
    }

    fn move_to(&mut self, at: Point<Pixels>) {
        self.cx.simulate_mouse_move(at, None, Modifiers::none());
        self.settle();
    }

    fn press(&mut self, at: Point<Pixels>, button: MouseButton) {
        self.cx.simulate_mouse_down(at, button, Modifiers::none());
        self.settle();
    }

    fn release(&mut self, at: Point<Pixels>, button: MouseButton) {
        self.cx.simulate_mouse_up(at, button, Modifiers::none());
        self.settle();
    }

    /// O ponteiro chega, aperta, solta e vai embora.
    fn click(&mut self, at: Point<Pixels>) {
        self.move_to(at);
        self.press(at, MouseButton::Left);
        self.release(at, MouseButton::Left);
    }

    fn focus(&mut self, handle: &FocusHandle) {
        self.cx.update(|window, cx| handle.focus(window, cx));
        self.settle();
    }

    /// Quantas vezes cada view foi desenhada em `act`.
    fn drawn(&mut self, act: impl FnOnce(&mut Self)) -> Vec<usize> {
        let count = |page: &Self| {
            let of = |view: &Entity<Counted>| view.read_with(page.cx, |view, _| view.drawn);
            page.views.iter().map(of).collect::<Vec<_>>()
        };
        let before = count(self);
        act(self);
        (count(self).into_iter().zip(before))
            .map(|(now, before)| now - before)
            .collect()
    }

    /// `act` refaz a primeira view, e nenhuma vizinha.
    #[track_caller]
    fn only_the_first(&mut self, what: &str, act: impl FnOnce(&mut Self)) {
        let drawn = self.drawn(act);
        assert!(drawn[0] > 0, "{what}: a view não mudou");
        assert!(drawn[1..].iter().all(|n| *n == 0), "{what}: {drawn:?}");
    }
}

fn build(f: impl Fn(&mut Window, &mut App) -> AnyElement + 'static) -> Build {
    Rc::new(f)
}

/// Uma vizinha com o que mais lê o foco e o clique: um botão, uma área que rola
/// e uma caixa com estilo de foco.
fn neighbor(focus: FocusHandle) -> Build {
    build(move |_, _| {
        let rows = (0..40).map(|ix| div().h(px(30.)).child(ix.to_string()));
        div()
            .size_full()
            .child(Button::new("neighbor").label("Neighbor"))
            .child(
                div()
                    .id("box")
                    .track_focus(&focus)
                    .focus(|style| style.bg(rgb(0xff0000)))
                    .size(px(40.)),
            )
            .child(
                div()
                    .h(px(200.))
                    .child(ScrollArea::new("rows").child(div().children(rows))),
            )
            .into_any_element()
    })
}

fn beside(cx: &mut TestAppContext, first: Build) -> Page<'_> {
    let focus = cx.update(|cx| cx.focus_handle());
    open(cx, vec![first, neighbor(focus)])
}

fn at(x: f32, y: f32) -> Point<Pixels> {
    point(px(x), px(y))
}

/// O meio de uma parte medida.
fn part(key: &str) -> Point<Pixels> {
    let found = probe::parts().into_iter().find(|part| part.key == key);
    let part = found.unwrap_or_else(|| panic!("sem a parte {key}"));
    part.bounds.center()
}

/// Um elemento com id e sem estilo para o clique não muda nada na tela.
#[gpui::test]
fn a_press_without_an_active_style_draws_nothing(cx: &mut TestAppContext) {
    let mut page = beside(
        cx,
        build(|_, _| {
            div()
                .id("plain")
                .size(px(100.))
                .on_mouse_move(|_, _, _| {})
                .into_any_element()
        }),
    );
    page.move_to(at(50., 50.));
    let drawn = page.drawn(|page| {
        page.press(at(50., 50.), MouseButton::Left);
        page.release(at(50., 50.), MouseButton::Left);
    });
    assert_eq!(drawn, [0, 0]);
}

#[gpui::test]
fn an_active_style_still_shows(cx: &mut TestAppContext) {
    let mut page = beside(
        cx,
        build(|_, _| {
            div()
                .id("pressed")
                .size(px(100.))
                .bg(rgb(0x00ff00))
                .active(|style| style.bg(rgb(0x0000ff)))
                .on_click(|_, _, _| {})
                .into_any_element()
        }),
    );
    let blue = |page: &mut Page| {
        let color: coss_gpui::kit::Hsla = rgb(0x0000ff).into();
        let quads = page.cx.update(|window, _| window.painted_quads());
        quads
            .iter()
            .any(|quad| quad.background.as_solid() == Some(color))
    };
    page.move_to(at(50., 50.));
    page.only_the_first("apertar", |page| {
        page.press(at(50., 50.), MouseButton::Left)
    });
    assert!(blue(&mut page));
    page.only_the_first("soltar", |page| {
        page.release(at(50., 50.), MouseButton::Left)
    });
    assert!(!blue(&mut page));
}

/// O foco anda dentro de uma view, passa para a vizinha e sai: só quem ganha ou
/// perde o foco é refeito.
#[gpui::test]
fn the_focus_draws_only_the_views_that_show_it(cx: &mut TestAppContext) {
    let handles: Vec<FocusHandle> = cx.update(|cx| (0..4).map(|_| cx.focus_handle()).collect());
    let boxes = |handles: Vec<FocusHandle>| {
        build(move |_, _| {
            let boxes = handles.iter().enumerate().map(|(ix, handle)| {
                div()
                    .id(ix)
                    .track_focus(handle)
                    .focus(|style| style.bg(rgb(0xff0000)))
                    .size(px(40.))
            });
            div().children(boxes).into_any_element()
        })
    };
    let mut page = open(
        cx,
        vec![
            boxes(handles[..2].to_vec()),
            boxes(vec![handles[2].clone()]),
            boxes(vec![handles[3].clone()]),
        ],
    );
    let red = |page: &mut Page| {
        let color: coss_gpui::kit::Hsla = rgb(0xff0000).into();
        let quads = page.cx.update(|window, _| window.painted_quads());
        let scale = page.cx.update(|window, _| window.scale_factor());
        let mut at: Vec<_> = quads
            .iter()
            .filter(|quad| quad.background.as_solid() == Some(color))
            .map(|quad| (quad.bounds.origin.x.as_f32() / scale / WIDTH) as usize)
            .collect();
        at.dedup();
        at
    };
    let drawn = page.drawn(|page| page.focus(&handles[0]));
    assert_eq!(drawn, [1, 0, 0]);
    let drawn = page.drawn(|page| page.focus(&handles[1]));
    assert_eq!(drawn, [1, 0, 0]);
    assert_eq!(red(&mut page), [0]);
    let drawn = page.drawn(|page| page.focus(&handles[2]));
    assert_eq!(drawn, [1, 1, 0]);
    assert_eq!(red(&mut page), [1]);
    let drawn = page.drawn(|page| {
        page.cx.update(|window, cx| window.blur(cx));
        page.settle();
    });
    assert_eq!(drawn, [0, 1, 0]);
    assert_eq!(red(&mut page), [0; 0]);
}

/// Uma view em cache que só pergunta quem tem o foco, ou se ele está dentro de
/// outra parte da janela, ouve a mudança.
#[gpui::test]
fn a_cached_view_that_asks_about_the_focus_is_told(cx: &mut TestAppContext) {
    let (outer, inner) = cx.update(|cx| (cx.focus_handle(), cx.focus_handle()));
    let present = Rc::new(Cell::new(false));
    let seen = Rc::new(RefCell::new((false, false)));
    let panel = {
        let (outer, inner, present) = (outer.clone(), inner.clone(), present.clone());
        build(move |_, _| {
            div()
                .id("outer")
                .track_focus(&outer)
                .size(px(200.))
                .children(
                    present
                        .get()
                        .then(|| div().id("inner").track_focus(&inner).size(px(50.))),
                )
                .into_any_element()
        })
    };
    let status = {
        let (outer, seen) = (outer.clone(), seen.clone());
        build(move |window, cx| {
            let any = window.focused(cx).is_some();
            *seen.borrow_mut() = (any, outer.contains_focused(window, cx));
            div().into_any_element()
        })
    };
    let still = build(|_, _| div().into_any_element());
    let mut page = open(cx, vec![panel, status, still]);
    assert_eq!(*seen.borrow(), (false, false));
    page.focus(&outer);
    assert_eq!(*seen.borrow(), (true, true));
    page.cx.update(|window, cx| window.blur(cx));
    page.settle();
    assert_eq!(*seen.borrow(), (false, false));
    // Focado antes de ser desenhado pela primeira vez, como o campo de um popup.
    present.set(true);
    let first = page.views[0].clone();
    let drawn = page.drawn(|page| {
        page.cx.update(|window, cx| {
            inner.focus(window, cx);
            first.update(cx, |_, cx| cx.notify());
        });
        page.settle();
    });
    assert_eq!(*seen.borrow(), (true, true));
    assert_eq!(drawn[2], 0, "{drawn:?}");
}

/// O conteúdo depende da própria resposta sobre o foco e a desmente: a janela
/// não fica desenhando para sempre.
#[gpui::test]
fn a_contradictory_answer_does_not_loop(cx: &mut TestAppContext) {
    let (outer, inner) = cx.update(|cx| (cx.focus_handle(), cx.focus_handle()));
    let focused = inner.clone();
    let mut page = open(
        cx,
        vec![build(move |window, cx| {
            let inside = outer.contains_focused(window, cx);
            let inner = div().id("inner").track_focus(&inner).size(px(10.));
            div()
                .child(div().id("outer").track_focus(&outer).size(px(50.)))
                .map(|this| match inside {
                    true => this.child(inner),
                    false => this.child(div().id("in").track_focus(&outer).child(inner)),
                })
                .into_any_element()
        })],
    );
    let drawn = page.drawn(|page| page.focus(&focused));
    assert!(drawn[0] <= 4, "{drawn:?}");
}

#[gpui::test]
fn a_button_draws_only_its_view(cx: &mut TestAppContext) {
    let clicks = Rc::new(Cell::new(0));
    let count = clicks.clone();
    let mut page = beside(
        cx,
        build(move |_, _| {
            let count = count.clone();
            div()
                .child(
                    Button::new("save")
                        .label("Save")
                        .on_click(move |_, _, _| count.set(count.get() + 1)),
                )
                .into_any_element()
        }),
    );
    page.only_the_first("botão", |page| {
        page.click(at(20., 10.));
        page.move_to(at(20., 300.));
    });
    assert_eq!(clicks.get(), 1);
}

#[gpui::test]
fn hovering_draws_only_the_view_under_the_pointer(cx: &mut TestAppContext) {
    let mut page = beside(
        cx,
        build(|_, _| {
            let rows = (0..40).map(|ix| div().h(px(30.)).child(ix.to_string()));
            div()
                .child(
                    div().h(px(40.)).child(
                        SegmentedControl::new("segments")
                            .item(SegmentedControlItem::new("a").label("First").grow())
                            .item(SegmentedControlItem::new("b").label("Second").grow()),
                    ),
                )
                .child(
                    div()
                        .h(px(200.))
                        .child(ScrollArea::new("rows").child(div().children(rows))),
                )
                .child(
                    div()
                        .h(px(40.))
                        .child(Tooltip::new("tip", Button::new("t").label("Tip")).content("Text")),
                )
                .child(Switch::new("switch"))
                .into_any_element()
        }),
    );
    for (what, y) in [("segmento", 14.), ("rolagem", 120.), ("dica", 255.)] {
        page.only_the_first(what, |page| page.move_to(at(20., y)));
    }
    page.only_the_first("sair da dica", |page| page.move_to(at(250., 400.)));
    page.only_the_first("segmento", |page| page.click(at(200., 14.)));
    page.only_the_first("switch", |page| page.click(at(10., 288.)));
}

/// Abrir, escolher e remover, as três medidas em que se perdia um quadro.
#[gpui::test]
fn a_wheel_draws_only_its_view(cx: &mut TestAppContext) {
    let picked = Rc::new(Cell::new(0));
    let removed = Rc::new(Cell::new(false));
    let (pick, remove) = (picked.clone(), removed.clone());
    let mut page = beside(
        cx,
        build(move |_, _| {
            let items = (0..4).map(|ix| {
                let pick = pick.clone();
                RadialMenuItem::new(ix.to_string()).on_click(move |_, _| pick.set(ix))
            });
            let remove = remove.clone();
            div()
                .pt(px(200.))
                .pl(px(130.))
                .child(
                    RadialMenu::new("wheel", div().size(px(40.)))
                        .items(items)
                        .on_remove(move |_, _| remove.set(true)),
                )
                .into_any_element()
        }),
    );
    let trigger = at(150., 220.);
    page.only_the_first("abrir", |page| page.click(trigger));
    let option = part("wheel/option-2");
    page.only_the_first("escolher", |page| page.click(option));
    assert_eq!(picked.get(), 2);
    page.move_to(at(20., 500.));
    page.only_the_first("abrir de novo", |page| page.click(trigger));
    let middle = part("wheel/remove");
    page.only_the_first("remover", |page| page.click(middle));
    assert!(removed.get());
}

#[gpui::test]
fn a_menu_draws_only_its_view(cx: &mut TestAppContext) {
    let picked = Rc::new(Cell::new(false));
    let pick = picked.clone();
    let mut page = beside(
        cx,
        build(move |_, _| {
            let pick = pick.clone();
            div()
                .child(
                    Menu::new("menu", Button::new("open").label("Open"))
                        .item(MenuItem::new("Pick").on_click(move |_, _| pick.set(true))),
                )
                .into_any_element()
        }),
    );
    page.only_the_first("abrir", |page| page.click(at(20., 10.)));
    let item = part("menu/menu-item-0");
    page.only_the_first("escolher", |page| page.click(item));
    assert!(picked.get());
}

/// O estado da tabela é do app, que aqui não o observa: a tabela em cache
/// atualiza assim mesmo.
#[gpui::test]
fn a_cached_table_follows_its_state(cx: &mut TestAppContext) {
    let state = cx.update(|cx| cx.new(|cx| DataTableState::new(100, cx)));
    let table = state.clone();
    let mut page = beside(
        cx,
        build(move |_, _| {
            DataTable::new("table", &table)
                .column(TableColumn::new("Row"))
                .rows(|ix, row, _| row.push(ix.to_string()))
                .into_any_element()
        }),
    );
    page.move_to(at(100., 100.));
    page.only_the_first("clicar numa linha", |page| page.click(at(100., 100.)));
    page.only_the_first("mudar de fora", |page| {
        page.cx.update(|_, cx| {
            state.update(cx, |state, cx| state.set_active(Some(4), cx));
        });
        page.settle();
    });
}

/// O leitor de tela segue o foco e continua vendo as views reaproveitadas.
#[gpui::test]
fn a_screen_reader_keeps_every_view(cx: &mut TestAppContext) {
    let handles: Vec<FocusHandle> = cx.update(|cx| (0..2).map(|_| cx.focus_handle()).collect());
    let named = |handle: &FocusHandle, name: &'static str| {
        let handle = handle.clone();
        build(move |_, _| {
            div()
                .id(name)
                .track_focus(&handle)
                .role(coss_gpui::kit::Role::Button)
                .aria_label(name)
                .size(px(40.))
                .into_any_element()
        })
    };
    let mut page = open(
        cx,
        vec![named(&handles[0], "first"), named(&handles[1], "second")],
    );
    page.cx.simulate_accessibility_activation();
    page.settle();
    for (handle, name) in [(0, "first"), (1, "second"), (0, "first")] {
        page.focus(&handles[handle]);
        let tree = page
            .cx
            .update(|window, _| window.debug_a11y_tree_json())
            .unwrap();
        for name in ["first", "second"] {
            let label = format!("\"label\": \"{name}\"");
            assert!(tree.contains(&label), "{name} sumiu: {tree}");
        }
        let after = |text: &str| tree.split(text).nth(1).unwrap().to_string();
        let focused = after("\"gpui_focus\": \"");
        let focused = focused.split('"').next().unwrap();
        let node = after(&format!("\"{focused}\": {{"));
        let label = node.split("\"label\": \"").nth(1).unwrap();
        assert!(label.starts_with(name), "{name}: {tree}");
    }
}

/// Uma caixa que o ponteiro acende, sozinha ou pelo grupo em volta, posta em `x`
/// a partir de 0; fora da tela com `None`.
fn lit_by_the_pointer(place: Rc<Cell<Option<f32>>>, group: bool) -> Build {
    build(move |_, _| {
        let content = place.get().map(|x| {
            let lit = div().id("lit").size(px(40.)).bg(rgb(0x00ff00));
            let lit = match group {
                true => lit.group_hover("around", |style| style.bg(rgb(0x0000ff))),
                false => lit.hover(|style| style.bg(rgb(0x0000ff))),
            };
            div()
                .absolute()
                .left(px(x))
                .size(px(40.))
                .when(group, |this| this.group("around"))
                .child(lit)
        });
        div().relative().children(content).into_any_element()
    })
}

/// O que nasce, some ou anda embaixo do ponteiro parado acende e apaga como se o
/// ponteiro tivesse chegado e saído.
#[gpui::test]
fn the_highlight_follows_what_moves_under_a_still_pointer(cx: &mut TestAppContext) {
    for group in [false, true] {
        let place = Rc::new(Cell::new(None));
        let mut page = beside(cx, lit_by_the_pointer(place.clone(), group));
        let blue = |page: &mut Page| {
            let color: coss_gpui::kit::Hsla = rgb(0x0000ff).into();
            let quads = page.cx.update(|window, _| window.painted_quads());
            quads
                .iter()
                .any(|quad| quad.background.as_solid() == Some(color))
        };
        let put = |page: &mut Page, x: Option<f32>| {
            place.set(x);
            let first = page.views[0].clone();
            page.cx
                .update(|_, cx| first.update(cx, |_, cx| cx.notify()));
            page.settle();
        };
        page.move_to(at(20., 20.));
        put(&mut page, Some(0.));
        assert!(blue(&mut page), "nasce aceso, grupo: {group}");
        page.only_the_first("sair", |page| page.move_to(at(200., 20.)));
        assert!(!blue(&mut page), "apaga ao sair, grupo: {group}");

        // Aceso, ele sai de baixo do ponteiro; o ponteiro vai atrás.
        page.move_to(at(20., 20.));
        assert!(blue(&mut page), "acende, grupo: {group}");
        put(&mut page, Some(100.));
        assert!(!blue(&mut page), "apaga ao andar, grupo: {group}");
        page.only_the_first("ir atrás", |page| page.move_to(at(120., 20.)));
        assert!(blue(&mut page), "acende de novo, grupo: {group}");
    }
}

/// Uma view que o app às vezes guarda em cache, e às vezes não, com outra em cache
/// dentro dela.
struct Shell {
    neighbor: Entity<Counted>,
    outer: Entity<Counted>,
    cached: bool,
}

impl Render for Shell {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let full = StyleRefinement::default().size_full();
        let place = || div().w(px(WIDTH)).h_full().flex_shrink_0();
        let outer = self.outer.clone();
        div()
            .size_full()
            .flex()
            .child(place().child(self.neighbor.clone()))
            .child(match self.cached {
                true => place().child(outer.cached(full)),
                false => place().child(outer),
            })
    }
}

/// O que a view de dentro guardou é de um quadro antigo quando a de fora foi
/// reaproveitada: usado depois, ele derrubava a janela.
#[gpui::test]
fn a_view_inside_a_cached_one_survives_without_the_outer_cache(cx: &mut TestAppContext) {
    cx.update(coss_gpui::init);
    let count = Rc::new(Cell::new(60usize));
    let rows = count.clone();
    let clicks = Rc::new(Cell::new(0));
    let clicked = clicks.clone();
    let counted = |cx: &mut TestAppContext, build| cx.new(|_| Counted { build, drawn: 0 });
    let neighbor = counted(
        cx,
        build(move |_, _| {
            let row = |ix| Button::new(("row", ix)).label("Row");
            div().children((0..rows.get()).map(row)).into_any_element()
        }),
    );
    let inner = counted(
        cx,
        build(move |_, _| {
            let clicked = clicked.clone();
            Button::new("inner")
                .label("Inner")
                .on_click(move |_, _, _| clicked.set(clicked.get() + 1))
                .into_any_element()
        }),
    );
    let outer = counted(
        cx,
        build(move |_, _| {
            let full = StyleRefinement::default().size_full();
            let inner = inner.clone().cached(full);
            div().size_full().child(inner).into_any_element()
        }),
    );
    let shell = Shell {
        neighbor: neighbor.clone(),
        outer,
        cached: true,
    };
    let (shell, cx) = cx.add_window_view(move |_, _| shell);
    cx.simulate_resize(size(px(1200.), px(600.)));
    cx.run_until_parked();
    let mut expected = 0;
    for rows in [1, 80, 3] {
        for extra in 0..3 {
            count.set(rows + extra);
            neighbor.update(cx, |_, cx| cx.notify());
            cx.run_until_parked();
        }
        for cached in [false, false, true] {
            shell.update(cx, |shell, cx| {
                shell.cached = cached;
                cx.notify();
            });
            cx.run_until_parked();
            cx.simulate_click(at(WIDTH + 20., 12.), Modifiers::none());
            expected += 1;
            assert_eq!(clicks.get(), expected, "{rows} linhas, em cache: {cached}");
        }
    }
}
