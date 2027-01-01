//! O seletor de modelos com provedores: busca, teclado, favoritos e tamanho fixo.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use coss_gpui::kit::{
    Bounds, Context, IntoElement, Modifiers, MouseButton, ParentElement as _, Render, SharedString,
    Styled as _, Window, canvas, div, point, px, size,
};
use coss_gpui::{
    ModelOption, ModelProvider, ModelSelector, PopoverHandle, PopupReference, Side, Textarea,
};
use gpui::{AppContext as _, TestAppContext, VisualTestContext};

struct App {
    model: SharedString,
    effort: SharedString,
    favorites: Vec<SharedString>,
    fast: bool,
    disabled: bool,
    /// Muda o catálogo antes de cada quadro.
    change: Option<fn(Vec<ModelOption>) -> Vec<ModelOption>>,
    only_basalt: bool,
    stars: Vec<(String, bool)>,
    /// Os logos de 16 px montados neste quadro.
    logos: Vec<(&'static str, Bounds<f32>)>,
}

type Shared = Rc<RefCell<App>>;

struct View {
    app: Shared,
    compact: bool,
}

fn models() -> Vec<ModelOption> {
    let none = Vec::<SharedString>::new;
    let mut all = vec![
        ModelOption::new("a1", "Aurora Um")
            .provider("aurora")
            .default_effort("high")
            .fast(true),
        ModelOption::new("a2", "Aurora Dois")
            .provider("aurora")
            .efforts(["low"]),
        ModelOption::new("a3", "Aurora Três")
            .provider("aurora")
            .efforts(none())
            .secondary(true),
        ModelOption::new("a4", "Aurora Quatro")
            .provider("aurora")
            .secondary(true)
            .disabled(true),
    ];
    all.extend((0..300).map(|ix| {
        ModelOption::new(format!("b{ix}"), format!("Basalto {ix}"))
            .provider("basalt")
            .note(if ix % 2 == 0 { "Porto" } else { "Cais" })
            .efforts(none())
    }));
    all
}

impl Render for View {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.app.borrow_mut().logos.clear();
        let logo = |name: &'static str| {
            let app = self.app.clone();
            move |side: f32| {
                let app = app.clone();
                let mark = canvas(
                    move |bounds, _, _| {
                        let bounds = bounds.map(|value| value.as_f32());
                        app.borrow_mut().logos.push((name, bounds));
                    },
                    |_, _, _, _| {},
                );
                div().size(px(side)).child(mark.size_full())
            }
        };
        let app = self.app.borrow();
        let (model, effort) = (self.app.clone(), self.app.clone());
        let (favorite, speed) = (self.app.clone(), self.app.clone());
        let models = match app.change {
            Some(change) => change(models()),
            None => models(),
        };
        let aurora = ModelProvider::new("aurora", "Aurora SA").logo(logo("aurora"));
        let basalt = ModelProvider::new("basalt", "Basalto SA").logo(logo("basalt"));
        let providers = match app.only_basalt {
            true => vec![basalt],
            false => vec![aurora, basalt],
        };
        // Centrado: quando o texto do botão muda, o botão anda.
        div().size_full().flex().items_end().justify_center().child(
            ModelSelector::new("selector")
                .side(Side::Top)
                .disabled(app.disabled)
                .compact(self.compact)
                .providers(providers)
                .models(app.model.clone(), models, move |value, _, _| {
                    model.borrow_mut().model = value.clone()
                })
                .efforts(
                    app.effort.clone(),
                    [
                        ModelOption::new("low", "Baixo"),
                        ModelOption::new("high", "Alto"),
                    ],
                    move |value, _, _| effort.borrow_mut().effort = value.clone(),
                )
                .favorites(app.favorites.clone(), move |value, on, _, _| {
                    let mut app = favorite.borrow_mut();
                    app.stars.push((value.to_string(), on));
                    app.favorites.retain(|it| it != value);
                    if on {
                        app.favorites.push(value.clone());
                    }
                })
                .speed(app.fast, move |fast, _, _| speed.borrow_mut().fast = fast),
        )
    }
}

fn open(cx: &mut TestAppContext, compact: bool) -> (Shared, &mut VisualTestContext) {
    cx.update(|cx| {
        coss_gpui::kit::init(cx);
        coss_gpui::init(cx);
    });
    let executor = cx.executor();
    coss_gpui::clock::set_source(Some(Box::new(move || executor.now())));
    let app = Rc::new(RefCell::new(App {
        model: "a1".into(),
        effort: "low".into(),
        favorites: vec!["b250".into(), "a2".into()],
        fast: true,
        disabled: false,
        change: None,
        only_basalt: false,
        stars: Vec::new(),
        logos: Vec::new(),
    }));
    let view = View {
        app: app.clone(),
        compact,
    };
    let (_, cx) = cx.add_window_view(move |_, _| view);
    cx.simulate_resize(size(px(900.), px(700.)));
    cx.update(|window, _| window.activate_window());
    cx.simulate_accessibility_activation();
    settle(cx);
    // Pelo teclado: Tab no botão e Enter.
    cx.update(|window, cx| window.focus_next(cx));
    press(cx, "enter");
    (app, cx)
}

fn settle(cx: &mut VisualTestContext) {
    for _ in 0..8 {
        cx.executor().advance_clock(Duration::from_millis(50));
        cx.update(|window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
        });
        cx.run_until_parked();
    }
}

fn press(cx: &mut VisualTestContext, keys: &str) {
    for key in keys.split(' ') {
        cx.simulate_keystrokes(key);
        cx.simulate_event(gpui::KeyUpEvent {
            keystroke: gpui::Keystroke::parse(key.to_string().leak()).unwrap(),
        });
        settle(cx);
    }
}

fn type_in(cx: &mut VisualTestContext, text: &str) {
    cx.simulate_input(text);
    settle(cx);
}

fn tree(cx: &mut VisualTestContext) -> String {
    settle(cx);
    cx.update(|window, _| window.debug_a11y_tree_json())
        .unwrap()
}

/// Os nomes das linhas montadas.
fn rows(cx: &mut VisualTestContext) -> Vec<String> {
    let tree = tree(cx);
    let nodes = tree.split("\"accesskit_id\"");
    let options =
        nodes.filter(|node| node.contains("\"ListBoxOption\"") && !node.contains("active-"));
    options
        .filter_map(|node| {
            Some(
                node.split("\"label\": \"")
                    .nth(1)?
                    .split('"')
                    .next()?
                    .to_string(),
            )
        })
        .collect()
}

/// A linha que o leitor de tela lê com o foco no campo.
fn current(cx: &mut VisualTestContext) -> Option<String> {
    let tree = tree(cx);
    let node = tree
        .split("\"accesskit_id\"")
        .find(|node| node.contains("\"ListBoxOption\"") && node.contains("active-"))?;
    Some(
        node.split("\"label\": \"")
            .nth(1)?
            .split('"')
            .next()?
            .to_string(),
    )
}

fn is_open(cx: &mut VisualTestContext) -> bool {
    tree(cx).contains("Search models")
}

/// A caixa do popup, a maior de 576 px de largura.
fn popup(cx: &mut VisualTestContext) -> Bounds<f32> {
    settle(cx);
    cx.update(|window, _| {
        let scale = window.scale_factor();
        let quads = window.painted_quads();
        let boxes = quads
            .iter()
            .map(|quad| quad.bounds.map(|value| value.as_f32() / scale));
        boxes
            .filter(|bounds| (574. ..=578.).contains(&bounds.size.width))
            .max_by(|a, b| a.size.height.total_cmp(&b.size.height))
            .expect("o popup")
    })
}

#[gpui::test]
fn it_opens_on_the_model_in_use_and_never_changes_size(cx: &mut TestAppContext) {
    let (app, cx) = open(cx, false);
    assert!(is_open(cx));
    assert_eq!(current(cx).as_deref(), Some("Aurora Um, Aurora SA"));
    let names = rows(cx);
    assert_eq!(names.len(), 3, "{names:?}");
    assert_eq!(names[1], "Aurora Dois, Aurora SA, Favorites");
    assert_eq!(names[2], "Show 2 more");
    let first = popup(cx);

    // Mostrar mais e menos.
    press(cx, "down down enter");
    assert_eq!(rows(cx).len(), 5);
    assert_eq!(popup(cx), first);
    press(cx, "up enter");
    assert!(is_open(cx), "mostrar não fecha");
    // Buscar em todos, também pelo provedor e pela nota.
    type_in(cx, "sa porto 29");
    let names = rows(cx);
    assert!(
        names.contains(&"Basalto 298, Basalto SA, Porto".into()),
        "{names:?}"
    );
    assert!(names.iter().all(|name| name.contains("Porto")));
    assert_eq!(popup(cx), first);
    type_in(cx, "zzz");
    assert!(rows(cx).is_empty());
    assert_eq!(popup(cx), first);
    let _ = app;
}

#[gpui::test]
fn picking_keeps_it_open_and_the_same_again_closes(cx: &mut TestAppContext) {
    let (app, cx) = open(cx, false);
    let model = |app: &Shared| app.borrow().model.to_string();
    // Continua aberto, para ajustar o esforço e a velocidade.
    press(cx, "down enter");
    assert_eq!(model(&app), "a2");
    assert!(is_open(cx));
    // De novo o mesmo: fecha, e o foco volta ao botão.
    press(cx, "enter");
    assert!(!is_open(cx));
    press(cx, "enter");
    assert!(is_open(cx), "o foco voltou ao botão");
    // Também num modelo sem nada a ajustar: não fecha umas vezes sim e outras não.
    type_in(cx, "basalto 12");
    press(cx, "enter");
    assert_eq!(model(&app), "b12");
    assert!(is_open(cx));
    press(cx, "enter");
    assert!(!is_open(cx));
    // Aberto num modelo no meio de 300: ele está à vista e destacado.
    app.borrow_mut().model = "b180".into();
    settle(cx);
    press(cx, "enter");
    assert_eq!(
        current(cx).as_deref(),
        Some("Basalto 180, Basalto SA, Porto")
    );
    let names = rows(cx);
    assert!(names.len() < 40, "{}", names.len());
    assert!(
        names.contains(&"Basalto 180, Basalto SA, Porto".into()),
        "{names:?}"
    );
}

#[gpui::test]
fn the_shortcuts_pick_and_star(cx: &mut TestAppContext) {
    let secondary = if cfg!(target_os = "macos") {
        "cmd"
    } else {
        "ctrl"
    };
    let (app, cx) = open(cx, false);
    // O 3 seria "mostrar mais": nada acontece.
    press(cx, &format!("{secondary}-3"));
    assert!(is_open(cx));
    press(cx, &format!("{secondary}-2"));
    assert_eq!(app.borrow().model, "a2");
    assert!(!is_open(cx));

    press(cx, "enter");
    press(cx, &format!("{secondary}-d"));
    assert_eq!(app.borrow().favorites, ["b250"]);
    press(cx, &format!("up {secondary}-d"));
    assert_eq!(app.borrow().favorites, ["b250", "a1"]);
    assert!(is_open(cx));
    // Na busca, o número vale para o que está à mostra.
    type_in(cx, "cais");
    press(cx, &format!("{secondary}-9"));
    assert_eq!(app.borrow().model, "b17");
}

#[gpui::test]
fn tab_reaches_the_providers_the_effort_and_the_speed(cx: &mut TestAppContext) {
    let (app, cx) = open(cx, false);
    let next = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| window.focus_next(cx));
        settle(cx);
    };
    // Os provedores: setas andam, Espaço escolhe.
    next(cx);
    press(cx, "home space");
    let names = rows(cx);
    assert_eq!(
        names,
        [
            "Basalto 250, Basalto SA, Porto, Favorites",
            "Aurora Dois, Aurora SA, Favorites"
        ],
        "na ordem em que foram marcados"
    );
    press(cx, "down down space");
    assert!(rows(cx)[0].starts_with("Basalto 0,"));
    // O nível.
    next(cx);
    press(cx, "down");
    assert_eq!(app.borrow().effort, "high");
    assert!(is_open(cx));
    // A marca de padrão se ouve com o nível.
    let now = tree(cx);
    assert!(now.contains("Default"), "{now}");
    // A velocidade.
    next(cx);
    press(cx, "home space");
    assert!(!app.borrow().fast);
    press(cx, "escape");
    assert!(!is_open(cx));
}

/// O centro da estrela da linha `row` (0 é a primeira).
fn star(cx: &mut VisualTestContext, row: usize) -> gpui::Point<gpui::Pixels> {
    let popup = popup(cx);
    let y = popup.origin.y + 1. + 42. + 1. + 4. + 28. * row as f32 + 14.;
    // A coluna do esforço e a linha dela ocupam 173; a lista tem 4 de respiro.
    let x = popup.origin.x + popup.size.width - 1. - 173. - 4. - 18.;
    point(px(x), px(y))
}

fn frame(cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
    });
}

#[gpui::test]
fn the_star_marks_and_never_picks(cx: &mut TestAppContext) {
    let (app, cx) = open(cx, false);
    let none = Modifiers::default();
    let stars = |app: &Shared| std::mem::take(&mut app.borrow_mut().stars);
    let at = star(cx, 0);
    cx.simulate_mouse_move(at, None, none);
    settle(cx);
    // Devagar, com quadros entre apertar e soltar, e o ponteiro tremendo.
    cx.simulate_mouse_down(at, MouseButton::Left, none);
    settle(cx);
    assert_eq!(stars(&app), [("a1".to_string(), true)], "já no aperto");
    let near = at + point(px(1.), px(1.));
    cx.simulate_mouse_move(near, Some(MouseButton::Left), none);
    frame(cx);
    cx.simulate_mouse_up(near, MouseButton::Left, none);
    settle(cx);
    assert!(stars(&app).is_empty(), "uma vez só");
    assert_eq!(app.borrow().favorites, ["b250", "a2", "a1"]);

    // Rápido, sem nenhum quadro no meio: cada aperto inverte o anterior.
    for _ in 0..3 {
        cx.simulate_mouse_down(at, MouseButton::Left, none);
        cx.simulate_mouse_up(at, MouseButton::Left, none);
    }
    settle(cx);
    let on: Vec<bool> = stars(&app).into_iter().map(|star| star.1).collect();
    assert_eq!(on, [false, true, false]);

    // Os cantos do alvo também são da estrela, e nada disso escolhe o modelo.
    let at = star(cx, 1);
    for (x, y) in [(-16., -12.), (16., -12.), (-16., 12.), (16., 12.)] {
        cx.simulate_click(at + point(px(x), px(y)), none);
        settle(cx);
        assert_eq!(stars(&app).len(), 1, "{x} {y}");
    }
    assert_eq!(app.borrow().model, "a1");
    // Na linha, escolhe.
    cx.simulate_click(at - point(px(200.), px(0.)), none);
    settle(cx);
    assert_eq!(app.borrow().model, "a2");
    assert!(stars(&app).is_empty());
}

/// As caixas pintadas do popup, sem as cores: é o que não pode se mexer.
fn frames(cx: &mut VisualTestContext) -> Vec<(i32, i32)> {
    let popup = popup(cx);
    cx.update(|window, _| {
        let scale = window.scale_factor();
        let quads = window.painted_quads();
        let boxes = quads
            .iter()
            .map(|quad| quad.bounds.map(|value| value.as_f32() / scale));
        // Os separadores e os rádios.
        let mut boxes: Vec<_> = boxes
            .filter(|b| {
                let side = b.size.width == 16. && b.size.height == 16.;
                // O cursor do campo, que pisca, também é uma linha, mas curta.
                let line =
                    b.size.width.min(b.size.height) <= 1. && b.size.width.max(b.size.height) > 40.;
                let inside = b.origin.x >= popup.origin.x && b.origin.y >= popup.origin.y;
                inside && b.origin.y < popup.origin.y + popup.size.height && (side || line)
            })
            .map(|b| (b.origin.x.round() as i32, b.origin.y.round() as i32))
            .collect();
        boxes.sort();
        boxes.dedup();
        boxes
    })
}

/// Trocar de modelo, de esforço ou de velocidade não mexe em nada: nem no popup, com
/// o botão mudando de largura, nem nas colunas dele.
#[gpui::test]
fn nothing_moves_while_it_is_open(cx: &mut TestAppContext) {
    let (app, cx) = open(cx, false);
    let (first, inside) = (popup(cx), frames(cx));
    assert!(inside.len() > 5, "{inside:?}");
    let trigger = |app: &Shared| {
        let logos = app.borrow().logos.clone();
        let own = logos.iter().filter(|logo| logo.1.origin.y > 640.);
        own.map(|logo| logo.1.origin.x)
            .next()
            .expect("o logo do botão")
    };
    let start = trigger(&app);
    for (model, effort, fast) in [
        ("a2", "low", true),
        ("a1", "high", false),
        ("a3", "high", true),
        ("a1", "low", true),
    ] {
        {
            let mut app = app.borrow_mut();
            (app.model, app.effort, app.fast) = (model.into(), effort.into(), fast);
        }
        assert_eq!(popup(cx), first, "{model} {effort}");
        assert_eq!(frames(cx), inside, "{model} {effort}");
    }
    // O texto mais curto não encolhe o botão, e o logo dele fica onde estava.
    app.borrow_mut().model = "a3".into();
    settle(cx);
    assert!((trigger(&app) - start).abs() <= 1.);
    // A janela mudou: aí sim, acompanha.
    cx.simulate_resize(size(px(1000.), px(700.)));
    assert_ne!(popup(cx).origin.x, first.origin.x);
}

/// O que o modelo não tem fica à vista, apagado, e não se escolhe.
#[gpui::test]
fn missing_levels_and_speed_are_dimmed(cx: &mut TestAppContext) {
    let (app, cx) = open(cx, false);
    app.borrow_mut().model = "a3".into();
    let now = tree(cx);
    for text in ["Baixo", "Alto", "Standard", "Fast"] {
        assert!(now.contains(text), "{text}");
    }
    let radios: Vec<&str> = (now.split("\"accesskit_id\""))
        .filter(|node| node.contains("\"RadioButton\""))
        .collect();
    assert_eq!(radios.len(), 2);
    let popup = popup(cx);
    for y in [48., 72., 360.] {
        let at = point(px(popup.origin.x + 440.), px(popup.origin.y + y));
        cx.simulate_click(at, Modifiers::default());
        settle(cx);
    }
    assert_eq!(app.borrow().effort, "low");
    assert!(app.borrow().fast);
}

/// Um aperto que começa no nível de um modelo não termina no de outro.
#[gpui::test]
fn a_press_on_a_level_does_not_reach_another_model(cx: &mut TestAppContext) {
    let (app, cx) = open(cx, false);
    let popup = popup(cx);
    let none = Modifiers::default();
    // "Alto", o segundo nível: título 16, espaço 12, um nível de 16, espaço 12.
    let at = point(
        px(popup.origin.x + 576. - 173. + 20.),
        px(popup.origin.y + 13. + 16. + 12. + 28. + 8.),
    );
    cx.simulate_mouse_move(at, None, none);
    cx.simulate_mouse_down(at, MouseButton::Left, none);
    settle(cx);
    app.borrow_mut().model = "b1".into();
    app.borrow_mut().change = Some(|mut models| {
        for model in &mut models {
            *model = model.clone().efforts(["low", "high"]);
        }
        models
    });
    settle(cx);
    cx.simulate_mouse_up(at, MouseButton::Left, none);
    settle(cx);
    assert_eq!(app.borrow().effort, "low");
    // Inteiro no mesmo modelo, vale.
    cx.simulate_click(at, none);
    settle(cx);
    assert_eq!(app.borrow().effort, "high");
}

/// Dois modelos com o mesmo `value`: só o primeiro existe, em tudo.
#[gpui::test]
fn repeated_values_show_only_the_first(cx: &mut TestAppContext) {
    let (app, cx) = open(cx, false);
    app.borrow_mut().change = Some(|mut models| {
        let twin = ModelOption::new("a2", "Outro nome")
            .provider("basalt")
            .note("gêmeo");
        models.insert(0, ModelOption::new("a9", "Primeiro").provider("basalt"));
        models.push(twin);
        models.push(ModelOption::new("a9", "Segundo").provider("aurora"));
        models
    });
    settle(cx);
    type_in(cx, "outro");
    assert!(rows(cx).is_empty());
    press(cx, "ctrl-a");
    type_in(cx, "segundo");
    assert!(rows(cx).is_empty());
    press(cx, "ctrl-a");
    type_in(cx, "aurora dois");
    assert_eq!(rows(cx), ["Aurora Dois, Aurora SA, Favorites"]);
    press(cx, "enter");
    assert_eq!(app.borrow().model, "a2");
}

/// Desabilitado com o popup aberto: fecha, e nada mais age.
#[gpui::test]
fn disabling_it_closes_and_stops_everything(cx: &mut TestAppContext) {
    let (app, cx) = open(cx, false);
    let at = star(cx, 1);
    app.borrow_mut().disabled = true;
    frame(cx);
    // Antes de o fechamento chegar à tela.
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
    cx.simulate_keystrokes("ctrl-2");
    cx.simulate_keystrokes("ctrl-d");
    settle(cx);
    assert!(!is_open(cx));
    let app = app.borrow();
    assert_eq!((app.model.as_ref(), app.effort.as_ref()), ("a1", "low"));
    assert!(app.stars.is_empty());
}

/// O provedor à vista sumiu do catálogo: mostra outro, e não uma lista vazia.
#[gpui::test]
fn a_provider_that_goes_away_leaves_another_in_view(cx: &mut TestAppContext) {
    let (app, cx) = open(cx, false);
    assert!(rows(cx)[0].starts_with("Aurora"));
    app.borrow_mut().only_basalt = true;
    settle(cx);
    assert!(rows(cx)[0].starts_with("Basalto 0,"), "{:?}", rows(cx));
    // Reaberto com o modelo em uso de um provedor que não existe.
    press(cx, "escape");
    press(cx, "enter");
    assert!(rows(cx)[0].starts_with("Basalto 0,"));
}

/// O AltGr de alguns teclados chega como Ctrl+Alt, e escreve.
#[gpui::test]
fn alt_gr_is_not_a_shortcut(cx: &mut TestAppContext) {
    let (app, cx) = open(cx, false);
    for keys in ["ctrl-alt-2", "ctrl-alt-d", "ctrl-shift-2"] {
        press(cx, keys);
    }
    assert_eq!(app.borrow().model, "a1");
    assert!(app.borrow().stars.is_empty());
    assert!(is_open(cx));
}

#[gpui::test]
fn the_button_says_it_all_even_when_narrow(cx: &mut TestAppContext) {
    let (app, cx) = open(cx, true);
    press(cx, "escape");
    assert!(tree(cx).contains("\"label\": \"Aurora Um · Baixo · Fast\""));
    // O nível e a velocidade que o modelo não tem saem do nome.
    app.borrow_mut().model = "b3".into();
    let now = tree(cx);
    assert!(now.contains("\"label\": \"Basalto 3\""), "{now}");
    let logos = &app.borrow().logos;
    assert_eq!(logos.len(), 1);
    assert_eq!((logos[0].0, logos[0].1.size.width), ("basalt", 16.));
}

#[gpui::test]
fn a_low_window_still_shows_the_popup_inside(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, false);
    cx.simulate_resize(size(px(900.), px(320.)));
    let popup = popup(cx);
    assert!(
        popup.origin.y >= 0. && popup.origin.y + popup.size.height <= 320.,
        "{popup:?}"
    );
}

/// O campo de um compositor, com o seletor embaixo dele, na mesma moldura.
struct Frame {
    field: gpui::Entity<coss_gpui::TextareaState>,
    handle: PopoverHandle,
    frame: PopupReference,
    disabled: bool,
}

impl Render for Frame {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let options = (0..5).map(|ix| ModelOption::new(format!("m{ix}"), format!("M {ix}")));
        let options = options.map(|option| option.provider("one"));
        div().size_full().flex().flex_col().justify_end().child(
            div()
                .relative()
                .w(px(700.))
                .child(self.frame.measure())
                .child(Textarea::new(&self.field))
                .child(
                    div().flex().justify_end().child(
                        ModelSelector::new("selector")
                            .handle(&self.handle)
                            .anchor(self.frame.clone())
                            .disabled(self.disabled)
                            .providers([ModelProvider::new("one", "Um")])
                            .models("m0", options, |_, _, _| {}),
                    ),
                ),
        )
    }
}

/// "/modelo" digitado no campo: abre com a busca no foco, acima da moldura inteira, e
/// ao fechar o foco volta ao campo.
#[gpui::test]
fn it_opens_by_code_above_the_composer(cx: &mut TestAppContext) {
    cx.update(|cx| {
        coss_gpui::kit::init(cx);
        coss_gpui::init(cx);
    });
    let executor = cx.executor();
    coss_gpui::clock::set_source(Some(Box::new(move || executor.now())));
    let (view, cx) = cx.add_window_view(|window, cx| Frame {
        field: cx.new(|cx| coss_gpui::textarea_state(window, cx)),
        handle: PopoverHandle::new(),
        frame: PopupReference::new(),
        disabled: false,
    });
    cx.simulate_resize(size(px(900.), px(700.)));
    cx.update(|window, _| window.activate_window());
    cx.simulate_accessibility_activation();
    settle(cx);
    let handle = view.read_with(cx, |view, _| view.handle.clone());
    let field = view.read_with(cx, |view, _| view.field.clone());
    let value = |cx: &mut VisualTestContext| {
        let text: SharedString = field.read_with(cx, |field, _| field.value());
        text.to_string()
    };
    cx.update(|window, cx| field.update(cx, |field, cx| field.focus(window, cx)));
    settle(cx);
    type_in(cx, "oi");
    assert_eq!(value(cx), "oi");

    for close_by_code in [false, true] {
        cx.update(|window, cx| handle.open(window, cx));
        settle(cx);
        assert!(is_open(cx) && cx.update(|_, cx| handle.is_open(cx)));
        let top = view.read_with(cx, |view, _| view.frame.bounds().unwrap());
        let popup = popup(cx);
        assert!(popup.bottom() <= top.top().as_f32(), "{popup:?} {top:?}");
        // O que se digita vai para a busca.
        type_in(cx, "M 3");
        assert_eq!(rows(cx).len(), 1);
        assert!(!value(cx).contains("M 3"));
        if close_by_code {
            cx.update(|window, cx| handle.close(window, cx));
            settle(cx);
        } else {
            press(cx, "escape");
            // O primeiro Esc pode só limpar a busca.
            if is_open(cx) {
                press(cx, "escape");
            }
        }
        assert!(!is_open(cx) && !cx.update(|_, cx| handle.is_open(cx)));
        type_in(cx, "!");
    }
    assert_eq!(value(cx), "oi!!", "o foco volta ao campo");

    view.update(cx, |view, cx| {
        view.disabled = true;
        cx.notify();
    });
    settle(cx);
    cx.update(|window, cx| handle.open(window, cx));
    settle(cx);
    assert!(!is_open(cx), "desabilitado, não abre");
}
