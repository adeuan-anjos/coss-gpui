//! A seleção que passa por vários `StreamingText` numa lista virtual, os trechos com
//! cara de link e o marca-texto da busca.

use std::cell::RefCell;
use std::ops::Range;
use std::rc::Rc;
use std::time::Duration;

use coss_gpui::kit::{
    Bounds, Context, InteractiveElement as _, IntoElement, ListAlignment, ListOffset, ListState,
    Modifiers, MouseButton, MouseDownEvent, MouseUpEvent, ParentElement as _, Pixels, Point,
    Render, ScrollDelta, ScrollEvent, Styled as _, Window, div, point, px, size,
};
use coss_gpui::{
    ChatMessageText, CodeBlock, ScrollArea, StreamingText, Terminal, TextLinkStyle, TextSelection,
};
use gpui::{TestAppContext, VisualTestContext};

type Log = Rc<RefCell<Vec<String>>>;

const LINK: &str = "src/ai/streaming_text.rs";
const COUNT: usize = 60;

struct View {
    list: ListState,
    selection: Option<TextSelection>,
    style: TextLinkStyle,
    width: f32,
    matches: (Vec<Range<usize>>, Option<usize>),
    log: Log,
}

fn paragraph(ix: usize) -> String {
    format!(
        "Paragraph {ix} says that ação happens in {LINK} and then goes on for long enough to need a second line, or even a third one."
    )
}

impl Render for View {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let selection = TextSelection::new("selection", window, cx);
        self.selection = Some(selection.clone());
        let (style, width, matches) = (self.style, self.width, self.matches.clone());
        let log = self.log.clone();
        let own = selection.clone();
        div()
            .size_full()
            .text_size(px(14.))
            .line_height(px(20.))
            .child(
                selection.area().w_full().h(px(300.)).child(
                    ScrollArea::new("list").size_full().variable_list(
                        &self.list,
                        move |ix, _, _| {
                            let text = paragraph(ix);
                            let at = text.find(LINK).unwrap();
                            let (click, menu) = (log.clone(), log.clone());
                            let text = StreamingText::new(("text", ix), text)
                                .links(Some(at..at + LINK.len()), move |link, _, _, _| {
                                    click.borrow_mut().push(format!("click {ix}.{link}"))
                                })
                                .link_style(move |_| style)
                                .on_context_menu(move |link, _, _| {
                                    if let Some(link) = link {
                                        menu.borrow_mut().push(format!("menu {ix}.{link}"));
                                    }
                                })
                                .matches(matches.0.clone(), matches.1)
                                .selectable(&own, ix as i64);
                            div()
                                .pb(px(12.))
                                .child(div().w(px(width)).child(text))
                                .into_any_element()
                        },
                    ),
                ),
            )
            .child(selection.keep(div().id("bar").size(px(50.))))
            .child(div().size(px(50.)))
    }
}

type Opened<'a> = (gpui::Entity<View>, Log, &'a mut VisualTestContext);

fn open(cx: &mut TestAppContext, style: TextLinkStyle, width: f32) -> Opened<'_> {
    start(cx);
    let log = Log::default();
    let own = log.clone();
    let (view, cx) = cx.add_window_view(move |_, _| View {
        list: ListState::new(COUNT, ListAlignment::Top, px(200.)),
        selection: None,
        style,
        width,
        matches: (Vec::new(), None),
        log: own,
    });
    cx.simulate_resize(size(px(400.), px(500.)));
    frames(cx, 3);
    (view, log, cx)
}

fn start(cx: &mut TestAppContext) {
    cx.update(coss_gpui::init);
    let executor = cx.executor();
    coss_gpui::clock::set_source(Some(Box::new(move || executor.now())));
    coss_gpui::probe::enable();
}

fn frames(cx: &mut VisualTestContext, count: usize) {
    for _ in 0..count {
        cx.executor().advance_clock(Duration::from_millis(16));
        coss_gpui::probe::clear();
        cx.update(|window, cx| {
            window.simulate_next_frame(cx);
            window.refresh();
            window.draw(cx).clear(cx);
        });
        cx.run_until_parked();
    }
}

fn text(view: &gpui::Entity<View>, cx: &mut VisualTestContext) -> Option<String> {
    view.read_with(cx, |view, cx| view.selection.as_ref().unwrap().text(cx))
        .map(|text| text.to_string())
}

fn around(view: &gpui::Entity<View>, cx: &mut VisualTestContext) -> Option<Bounds<Pixels>> {
    view.read_with(cx, |view, cx| view.selection.as_ref().unwrap().bounds(cx))
}

fn down(cx: &mut VisualTestContext, at: Point<Pixels>, clicks: usize, shift: bool) {
    cx.simulate_event(MouseDownEvent {
        position: at,
        button: MouseButton::Left,
        click_count: clicks,
        modifiers: Modifiers {
            shift,
            ..Default::default()
        },
        ..Default::default()
    });
    frames(cx, 1);
}

fn up(cx: &mut VisualTestContext, at: Point<Pixels>, clicks: usize) {
    cx.simulate_event(MouseUpEvent {
        position: at,
        button: MouseButton::Left,
        click_count: clicks,
        ..Default::default()
    });
    frames(cx, 1);
}

fn go(cx: &mut VisualTestContext, at: Point<Pixels>) {
    cx.simulate_mouse_move(at, MouseButton::Left, Modifiers::default());
    frames(cx, 1);
}

fn at(x: f32, y: f32) -> Point<Pixels> {
    point(px(x), px(y))
}

fn part(key: &str) -> Option<Bounds<Pixels>> {
    let parts = coss_gpui::probe::parts();
    let found = parts.into_iter().find(|part| part.key == key);
    found.map(|part| part.bounds)
}

/// Os pedaços de um trecho, um por linha.
fn pieces(ix: usize) -> Vec<Bounds<Pixels>> {
    let start = paragraph(ix).find(LINK).unwrap();
    let first = part(&format!("text-{ix}/link-{start}"));
    let rest = (1..5).map_while(|n| part(&format!("text-{ix}/link-{start}-{n}")));
    first.into_iter().chain(rest).collect()
}

#[gpui::test]
fn a_drag_goes_from_one_paragraph_to_another(cx: &mut TestAppContext) {
    let (view, _, cx) = open(cx, TextLinkStyle::Badge, 380.);
    // Da primeira letra do primeiro ao começo do terceiro, e de volta.
    let third = view.read_with(cx, |view, _| view.list.item_top(2).unwrap());
    down(cx, at(0.5, 5.), 1, false);
    go(cx, at(100., 30.));
    go(cx, point(px(0.5), third + px(5.)));
    let both = format!("{}\n\n{}", paragraph(0), paragraph(1));
    assert_eq!(text(&view, cx).unwrap(), both);
    assert!(view.read_with(cx, |view, cx| {
        view.selection.as_ref().unwrap().is_selecting(cx)
    }));
    up(cx, point(px(0.5), third + px(5.)), 1);
    assert!(!view.read_with(cx, |view, cx| {
        view.selection.as_ref().unwrap().is_selecting(cx)
    }));
    let seen = around(&view, cx).unwrap();
    assert_eq!(seen.top(), px(0.));
    assert!(seen.bottom() < third && seen.bottom() > third - px(40.));

    cx.simulate_keystrokes("ctrl-c");
    let copied = cx.read_from_clipboard().and_then(|item| item.text());
    assert_eq!(copied.as_deref(), Some(both.as_str()));

    // A linha sai da tela, e até deixa de existir: a seleção continua inteira.
    view.read_with(cx, |view, _| {
        view.list.scroll_to(ListOffset {
            item_ix: 40,
            offset_in_item: px(0.),
        })
    });
    frames(cx, 3);
    assert_eq!(around(&view, cx), None);
    assert_eq!(text(&view, cx).unwrap(), both);
    cx.simulate_keystrokes("ctrl-c");
    let copied = cx.read_from_clipboard().and_then(|item| item.text());
    assert_eq!(copied.as_deref(), Some(both.as_str()));

    // Um clique solta.
    down(cx, at(60., 5.), 1, false);
    up(cx, at(60., 5.), 1);
    assert_eq!(text(&view, cx), None);
    view.update(cx, |view, cx| view.selection.as_ref().unwrap().clear(cx));
}

#[gpui::test]
fn words_paragraphs_and_shift(cx: &mut TestAppContext) {
    let (view, _, cx) = open(cx, TextLinkStyle::Underline, 380.);
    let x = |view: &gpui::Entity<View>, cx: &mut VisualTestContext, word: &str| {
        // Procura a palavra pelo que o duplo clique pega.
        (0..380).step_by(4).find_map(|x| {
            down(cx, at(x as f32, 5.), 2, false);
            up(cx, at(x as f32, 5.), 2);
            (text(view, cx).as_deref() == Some(word)).then_some(x as f32)
        })
    };
    let ate = x(&view, cx, "ação").expect("a palavra inteira, com acentos");
    // Arrastar depois do duplo clique cresce por palavras.
    let says = x(&view, cx, "says").unwrap();
    down(cx, at(ate, 5.), 2, false);
    go(cx, at(says, 5.));
    assert_eq!(text(&view, cx).unwrap(), "says that ação");
    up(cx, at(says, 5.), 2);
    down(cx, at(ate, 5.), 3, false);
    up(cx, at(ate, 5.), 3);
    assert_eq!(text(&view, cx).unwrap(), paragraph(0));
    // Shift estende a partir do primeiro aperto.
    down(cx, at(0.5, 5.), 1, false);
    up(cx, at(0.5, 5.), 1);
    assert_eq!(text(&view, cx), None);
    let second = view.read_with(cx, |view, _| view.list.item_top(1).unwrap());
    down(cx, point(px(0.5), second + px(5.)), 1, true);
    up(cx, point(px(0.5), second + px(5.)), 1);
    assert_eq!(text(&view, cx).unwrap(), paragraph(0));
}

#[gpui::test]
fn what_lets_go_and_what_does_not(cx: &mut TestAppContext) {
    let (view, _, cx) = open(cx, TextLinkStyle::Badge, 300.);
    let select = |cx: &mut VisualTestContext| {
        down(cx, at(0.5, 5.), 1, false);
        go(cx, at(120., 5.));
        up(cx, at(120., 5.), 1);
    };
    select(cx);
    let chosen = text(&view, cx).unwrap();
    // Na barra do app, fica.
    down(cx, at(10., 320.), 1, false);
    up(cx, at(10., 320.), 1);
    assert_eq!(text(&view, cx).as_ref(), Some(&chosen));
    // Ao lado dos textos, um arraste (a barra de rolagem) fica; um clique solta.
    down(cx, at(350., 100.), 1, false);
    go(cx, at(350., 140.));
    up(cx, at(350., 140.), 1);
    assert_eq!(text(&view, cx).as_ref(), Some(&chosen));
    down(cx, at(350., 100.), 1, false);
    up(cx, at(350., 100.), 1);
    assert_eq!(text(&view, cx), None);
    // No vão entre dois parágrafos, começa no mais perto.
    let second = view.read_with(cx, |view, _| view.list.item_top(1).unwrap());
    down(cx, point(px(0.5), second - px(3.)), 1, false);
    go(cx, point(px(290.), second + px(5.)));
    up(cx, point(px(290.), second + px(5.)), 1);
    assert!(paragraph(1).starts_with(&text(&view, cx).unwrap()));
    // Fora da área, solta no aperto.
    select(cx);
    down(cx, at(10., 380.), 1, false);
    assert_eq!(text(&view, cx), None);
}

/// Arrastar para baixo da lista rola, e a seleção vai junto, também depois de o
/// começo dela sair da tela.
#[gpui::test]
fn dragging_past_the_edge_scrolls(cx: &mut TestAppContext) {
    let (view, _, cx) = open(cx, TextLinkStyle::Badge, 380.);
    down(cx, at(0.5, 5.), 1, false);
    go(cx, at(100., 100.));
    go(cx, at(100., 420.));
    frames(cx, 120);
    let top = view.read_with(cx, |view, _| view.list.logical_scroll_top());
    assert!(top.item_ix > 5, "a lista ficou em {top:?}");
    let chosen = text(&view, cx).unwrap();
    for ix in 0..top.item_ix {
        assert!(chosen.contains(&paragraph(ix)), "falta o parágrafo {ix}");
    }
    // Solto, ela para.
    up(cx, at(100., 420.), 1);
    let stopped = view.read_with(cx, |view, _| view.list.logical_scroll_top());
    frames(cx, 20);
    assert_eq!(
        view.read_with(cx, |view, _| view.list.logical_scroll_top()),
        stopped
    );
    let chosen = text(&view, cx).unwrap();

    // A roda, com o botão apertado e o ponteiro parado, também leva a ponta.
    down(cx, at(100., 100.), 1, false);
    go(cx, at(100., 160.));
    let before = text(&view, cx).unwrap();
    assert_ne!(before, chosen);
    cx.simulate_event(ScrollEvent {
        position: at(100., 160.),
        delta: ScrollDelta::Pixels(at(0., -200.)),
        ..Default::default()
    });
    frames(cx, 4);
    assert!(text(&view, cx).unwrap().len() > before.len() + 100);
}

#[gpui::test]
fn a_link_is_clicked_or_dragged_over(cx: &mut TestAppContext) {
    for style in [TextLinkStyle::Badge, TextLinkStyle::Underline] {
        let (view, log, cx) = open(cx, style, 380.);
        let link = pieces(0)[0];
        cx.simulate_click(link.center(), Modifiers::default());
        frames(cx, 1);
        assert_eq!(log.take(), ["click 0.0"], "{style:?}");
        assert_eq!(text(&view, cx), None);
        // O arraste começa e acaba no mesmo trecho: não é um clique.
        let (from, to) = (link.left() + px(3.), link.right() - px(3.));
        down(cx, point(from, link.center().y), 1, false);
        go(cx, point(to, link.center().y));
        up(cx, point(to, link.center().y), 1);
        assert_eq!(log.take(), Vec::<String>::new(), "{style:?}");
        assert!(text(&view, cx).is_some_and(|text| LINK.contains(&text)));
        // O teclado aciona, também com uma seleção.
        cx.update(|window, cx| window.focus_next(cx));
        frames(cx, 1);
        log.take();
        for _ in 0..3 {
            cx.simulate_keystrokes("enter");
            cx.simulate_event(gpui::KeyUpEvent {
                keystroke: gpui::Keystroke::parse("enter").unwrap(),
            });
            if !log.borrow().is_empty() {
                break;
            }
            cx.simulate_keystrokes("tab");
            frames(cx, 1);
        }
        assert!(!log.take().is_empty(), "{style:?}: Enter não aciona");
        // O botão direito diz qual é, e não solta a seleção.
        let chosen = text(&view, cx);
        for ix in [0, 1] {
            let place = pieces(ix)[0].center();
            cx.simulate_mouse_down(place, MouseButton::Right, Modifiers::default());
            assert_eq!(log.take(), [format!("menu {ix}.0")]);
        }
        assert_eq!(text(&view, cx), chosen);
        cx.simulate_mouse_down(at(3., 5.), MouseButton::Right, Modifiers::default());
        assert!(log.take().is_empty());
    }
}

/// O sublinhado quebra no meio, cada pedaço se clica, e ele não muda a medida do texto.
#[gpui::test]
fn an_underlined_link_breaks_between_lines(cx: &mut TestAppContext) {
    let (view, log, cx) = open(cx, TextLinkStyle::Underline, 150.);
    let both = pieces(0);
    assert!(both.len() > 1, "{both:?}");
    assert!(both[1].top() > both[0].bottom() - px(8.) && both[1].left() == px(0.));
    for piece in &both {
        cx.simulate_click(piece.center(), Modifiers::default());
        frames(cx, 1);
    }
    assert_eq!(log.take(), vec!["click 0.0"; both.len()]);
    // As linhas têm sublinhado, e só elas.
    let lines = cx.update(|window, _| window.painted_underlines().len());
    assert!(lines >= both.len());
    let tall = view.read_with(cx, |view, _| view.list.item_top(1).unwrap());
    view.update(cx, |view, cx| {
        view.style = TextLinkStyle::Badge;
        view.list.remeasure();
        cx.notify();
    });
    frames(cx, 2);
    // A etiqueta não quebra: ali o texto fica diferente, e só tem um pedaço.
    assert_eq!(pieces(0).len(), 1);
    assert!(view.read_with(cx, |view, _| view.list.item_top(1).unwrap()) >= tall);
}

/// Quantos fundos pintados têm a cor de um trecho achado, e a do de agora.
fn marks(cx: &mut VisualTestContext) -> (usize, usize) {
    cx.update(|window, _| {
        let amber = |alpha: f32| {
            window
                .painted_quads()
                .iter()
                .filter(|quad| {
                    let color = quad.background.as_solid().unwrap_or_default();
                    (color.a - alpha).abs() < 0.01 && (0.08..0.15).contains(&color.h)
                })
                .count()
        };
        (amber(0.24), amber(0.64))
    })
}

#[gpui::test]
fn marking_does_not_move_the_text(cx: &mut TestAppContext) {
    for style in [TextLinkStyle::Badge, TextLinkStyle::Underline] {
        let (view, _, cx) = open(cx, style, 380.);
        let before = pieces(1);
        assert_eq!(marks(cx), (0, 0));
        let find = |word: &str| {
            let text = paragraph(0);
            let at = text.find(word).unwrap();
            at..at + word.len()
        };
        let ranges = vec![find("says"), find("ai/str"), find("long")];
        for current in [None, Some(0), Some(1)] {
            view.update(cx, |view, cx| {
                view.matches = (ranges.clone(), current);
                cx.notify();
            });
            frames(cx, 1);
            let (found, strong) = marks(cx);
            // Dentro de uma etiqueta, a marca é o fundo dela, e não um quadrado.
            let inside = style == TextLinkStyle::Badge && current == Some(1);
            assert_eq!(
                strong > 0,
                current.is_some() && !inside,
                "{style:?} {current:?}"
            );
            assert!(found > 0, "{style:?} {current:?}");
            assert_eq!(pieces(1), before);
        }
    }
}

struct Texts(Option<usize>);

impl Render for Texts {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let text = "find the word, and then the other word, in a text that breaks";
        let ranges = [9..13, 34..38];
        let code = (0..200)
            .map(|ix| format!("line {ix}\n"))
            .collect::<String>();
        let in_code = |ix: usize| {
            let at = code.find(&format!("line {ix}\n")).unwrap();
            at..at + 6
        };
        let output = "\u{1b}[31mred\u{1b}[0m word";
        let seen = Terminal::visible_text(output, cx);
        assert_eq!(seen, "red word");
        div()
            .w(px(200.))
            .child(
                ChatMessageText::new(text)
                    .id("chat")
                    .matches(ranges.clone(), self.0),
            )
            .child(StreamingText::new("plain", text).matches(ranges, self.0))
            .child(
                CodeBlock::new("code", code.clone())
                    .max_height(100.)
                    .matches([in_code(3), in_code(150)], self.0),
            )
            .child(
                Terminal::new("run", "ls")
                    .output(output)
                    .matches(Some(4..8), Some(0)),
            )
    }
}

/// As outras peças, também sem trechos nem seleção.
#[gpui::test]
fn every_text_can_be_marked(cx: &mut TestAppContext) {
    start(cx);
    let (view, cx) = cx.add_window_view(|_, _| Texts(None));
    cx.simulate_resize(size(px(400.), px(600.)));
    frames(cx, 3);
    // Dois em cada texto, e o do código à vista; o do terminal é o de agora.
    assert_eq!(marks(cx), (5, 1));
    view.update(cx, |view, cx| {
        view.0 = Some(1);
        cx.notify();
    });
    // O código rola até o trecho de agora.
    frames(cx, 3);
    assert_eq!(marks(cx), (2, 4));
}
