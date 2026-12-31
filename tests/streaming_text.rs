//! O `StreamingText` com trechos clicáveis, negrito, títulos e listas: onde a linha
//! quebra, o que se move quando um trecho aparece, o clique e o Tab durante a
//! escrita, e o que o leitor de tela ouve.

use std::cell::RefCell;
use std::ops::Range;
use std::rc::Rc;
use std::time::Duration;

use coss_gpui::kit::{
    Bounds, Context, IntoElement, KeyUpEvent, Keystroke, Modifiers, ParentElement as _, Pixels,
    Render, Styled as _, Window, div, px, size,
};
use coss_gpui::{ScrollArea, StreamingText, TextBlock};
use gpui::{TestAppContext, VisualTestContext};

type Log = Rc<RefCell<Vec<usize>>>;

struct View {
    text: String,
    names: Vec<&'static str>,
    blocks: Vec<(usize, TextBlock)>,
    active: Option<usize>,
    streaming: bool,
    width: f32,
    log: Log,
}

/// Os lugares de cada nome, em ordem; um que chega pela metade vai até o fim do texto.
fn ranges(text: &str, names: &[&str]) -> Vec<Range<usize>> {
    let mut at = 0;
    let mut found = Vec::new();
    for name in names {
        if let Some(ix) = text[at..].find(name) {
            found.push(at + ix..at + ix + name.len());
            at += ix + name.len();
        } else if let Some(cut) = (1..name.len())
            .rev()
            .find(|cut| text[at..].ends_with(&name[..*cut]))
        {
            found.push(text.len() - cut..text.len());
            break;
        }
    }
    found
}

impl Render for View {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let log = self.log.clone();
        let text = StreamingText::new("answer", self.text.clone())
            .streaming(self.streaming)
            .links(ranges(&self.text, &self.names), move |ix, _, _, _| {
                log.borrow_mut().push(ix)
            })
            .active_link(self.active)
            .blocks(self.blocks.clone());
        ScrollArea::new("scroll").size_full().child(
            div()
                .w(px(self.width))
                .text_size(px(14.))
                .line_height(px(20.))
                .child(text),
        )
    }
}

const NAMES: &[&str] = &["12. Nf3", "12... d5", "13. exd5", "14. O-O"];
const TEXT: &str = "White should play 12. Nf3, and not hurry. If Black answers 12... d5, then 13. exd5 opens the file for the rook, and after 14. O-O! the king is safe.";

fn open<'a>(
    cx: &'a mut TestAppContext,
    text: &str,
    width: f32,
) -> (gpui::Entity<View>, Log, &'a mut VisualTestContext) {
    cx.update(coss_gpui::init);
    let executor = cx.executor();
    coss_gpui::clock::set_source(Some(Box::new(move || executor.now())));
    coss_gpui::probe::enable();
    let log = Log::default();
    let (kept, text) = (log.clone(), text.to_string());
    let (view, cx) = cx.add_window_view(move |_, _| View {
        text,
        names: NAMES.to_vec(),
        blocks: Vec::new(),
        active: None,
        streaming: false,
        width,
        log: kept,
    });
    cx.simulate_resize(size(px(600.), px(400.)));
    frame(cx);
    (view, log, cx)
}

fn press(cx: &mut VisualTestContext, key: &'static str) {
    cx.simulate_keystrokes(key);
    cx.simulate_event(KeyUpEvent {
        keystroke: Keystroke::parse(key).unwrap(),
    });
}

fn frame(cx: &mut VisualTestContext) {
    cx.executor().advance_clock(Duration::from_millis(16));
    coss_gpui::probe::clear();
    cx.update(|window, cx| {
        window.refresh();
        window.draw(cx).clear(cx)
    });
    cx.run_until_parked();
}

fn link(name: &str) -> Option<Bounds<Pixels>> {
    let at = TEXT.find(name).unwrap();
    place(at)
}

fn find(key: &str) -> Option<coss_gpui::probe::Part> {
    coss_gpui::probe::parts()
        .into_iter()
        .find(|part| part.key == key)
}

fn place(at: usize) -> Option<Bounds<Pixels>> {
    find(&format!("answer/link-{at}")).map(|part| part.bounds)
}

/// Como o modelo manda: de 5 em 5 letras, com um quadro no meio.
fn write(
    view: &gpui::Entity<View>,
    cx: &mut VisualTestContext,
    text: &str,
    mut each: impl FnMut(&mut VisualTestContext),
) {
    let mut to = 0;
    for _ in 0..text.len() * 4 {
        to = (to + 5).min(text.len());
        view.update(cx, |view, _| {
            view.text = text[..to].to_string();
            view.streaming = to < text.len();
        });
        frame(cx);
        each(cx);
        if to == text.len() {
            break;
        }
    }
    for _ in 0..120 {
        frame(cx);
        each(cx);
    }
}

#[gpui::test]
fn nothing_moves_when_a_link_appears(cx: &mut TestAppContext) {
    for width in [140., 200., 260., 333., 500.] {
        let mut cx = cx.clone();
        let (view, _, cx) = open(&mut cx, "", width);
        view.update(cx, |view, _| view.streaming = true);
        frame(cx);
        let mut seen: Vec<Option<Bounds<Pixels>>> = vec![None; NAMES.len()];
        write(&view, cx, TEXT, |_| {
            for (ix, name) in NAMES.iter().enumerate() {
                match (seen[ix], link(name)) {
                    (None, now) => seen[ix] = now,
                    (before, now) => assert_eq!(before, now, "{name} em {width}"),
                }
            }
        });
        // Chegando aos poucos ou de uma vez, o desenho é o mesmo.
        let after: Vec<_> = NAMES.iter().map(|name| link(name)).collect();
        assert_eq!(after, seen);
        assert!(after.iter().all(Option::is_some));
        for bounds in after.iter().flatten() {
            assert!(bounds.right() <= px(width + 0.5), "{bounds:?} em {width}");
        }
        let mut whole = cx.cx.clone();
        let (_, _, _) = open(&mut whole, TEXT, width);
        assert_eq!(
            NAMES.iter().map(|name| link(name)).collect::<Vec<_>>(),
            after
        );
    }
}

/// O trecho e a pontuação dele descem juntos: para toda largura, ele cabe com ela.
#[gpui::test]
fn the_line_breaks_before_the_link_and_not_after_it(cx: &mut TestAppContext) {
    let (view, _, cx) = open(cx, "Then play 12. Nf3, now", 400.);
    let at = "Then play ".len();
    let first = place(at).unwrap();
    let width = f32::from(first.right() - px(0.));
    // Cabe o trecho, mas não a vírgula: os dois vão para a segunda linha.
    view.update(cx, |view, _| view.width = width + 1.);
    frame(cx);
    let below = place(at).unwrap();
    assert_eq!(below.left(), px(0.));
    assert_eq!(below.top() - first.top(), px(20.));
    view.update(cx, |view, _| view.width = width + 9.);
    frame(cx);
    assert_eq!(place(at).unwrap(), first);
}

#[gpui::test]
fn a_half_link_waits_for_the_rest(cx: &mut TestAppContext) {
    let (view, _, cx) = open(cx, "", 500.);
    let start = "White should play ".len();
    view.update(cx, |view, _| {
        view.text = TEXT[..start + 4].to_string();
        view.streaming = true;
    });
    for _ in 0..200 {
        frame(cx);
    }
    let shown = || find("answer/text").unwrap().value;
    assert_eq!(shown(), Some(start as f32));
    assert!(place(start).is_none());
    view.update(cx, |view, _| view.text = TEXT[..start + 9].to_string());
    for _ in 0..200 {
        frame(cx);
    }
    assert_eq!(shown(), Some((start + 9) as f32));
    assert!(place(start).is_some());
}

#[gpui::test]
fn a_click_counts_while_the_text_arrives(cx: &mut TestAppContext) {
    let (view, log, cx) = open(cx, "", 300.);
    view.update(cx, |view, _| view.streaming = true);
    let mut pressed = 0;
    let clicks = log.clone();
    write(&view, cx, TEXT, |cx| {
        // Aperta num quadro e solta no outro, com texto novo no meio.
        if let Some(bounds) = link("12. Nf3") {
            let at = bounds.center();
            match pressed {
                0 => cx.simulate_mouse_down(at, gpui::MouseButton::Left, Modifiers::default()),
                2 => cx.simulate_mouse_up(at, gpui::MouseButton::Left, Modifiers::default()),
                _ => {}
            }
            pressed += 1;
        }
    });
    assert_eq!(*clicks.borrow(), [0]);
    cx.simulate_click(link("13. exd5").unwrap().center(), Modifiers::default());
    assert_eq!(*log.borrow(), [0, 2]);
}

#[gpui::test]
fn tab_goes_from_link_to_link(cx: &mut TestAppContext) {
    let (view, log, cx) = open(cx, "", 300.);
    view.update(cx, |view, _| view.streaming = true);
    write(&view, cx, TEXT, |_| {});
    let next = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| window.focus_next(cx));
        frame(cx);
    };
    // A área de rolagem pode ter a parada dela antes.
    for _ in 0..3 {
        next(cx);
        press(cx, "enter");
        frame(cx);
        if !log.borrow().is_empty() {
            break;
        }
    }
    for key in ["space", "enter", "space"] {
        next(cx);
        press(cx, key);
        frame(cx);
    }
    assert_eq!(*log.borrow(), [0, 1, 2, 3]);
}

/// Numa resposta comprida só o que está perto da vista ganha botão, e mesmo assim o
/// Tab passa por todos.
#[gpui::test]
fn tab_reaches_links_far_away(cx: &mut TestAppContext) {
    let far = "\nfiller".repeat(200);
    let text = format!("12. Nf3 {far}\n12... d5 {far}\n13. exd5 {far}\n14. O-O");
    let (_, log, cx) = open(cx, &text, 300.);
    for _ in 0..8 {
        cx.update(|window, cx| window.focus_next(cx));
        frame(cx);
        press(cx, "enter");
        frame(cx);
    }
    let mut seen = log.borrow().clone();
    seen.dedup();
    assert!(seen.starts_with(&[0, 1, 2, 3]), "{seen:?}");
}

/// O Tab de verdade: a área anda até o trecho com o foco, para a frente e para trás.
#[gpui::test]
fn tab_brings_the_link_into_view(cx: &mut TestAppContext) {
    let far = "\nfiller".repeat(200);
    let text = format!("12. Nf3 {far}\n12... d5 {far}\n13. exd5 {far}\n14. O-O");
    let (view, log, cx) = open(cx, &text, 300.);
    cx.update(|window, cx| {
        window.replace_root(cx, |window, cx| {
            coss_gpui::kit::base::Root::new(view, window, cx)
        })
    });
    frame(cx);
    let places: Vec<_> = NAMES.iter().map(|name| text.find(name).unwrap()).collect();
    let go = |cx: &mut VisualTestContext, key: &'static str, ix: usize| {
        for _ in 0..2 {
            press(cx, key);
            frame(cx);
            frame(cx);
            log.borrow_mut().clear();
            press(cx, "enter");
            frame(cx);
            // A própria área é uma parada do Tab, antes do primeiro.
            if !log.borrow().is_empty() {
                break;
            }
        }
        assert_eq!(*log.borrow(), [ix]);
        let bounds = place(places[ix]).unwrap();
        assert!(
            bounds.top() >= px(0.) && bounds.bottom() <= px(400.),
            "{key} até {ix}: {bounds:?}"
        );
    };
    for ix in 0..4 {
        go(cx, "tab", ix);
    }
    for ix in (0..3).rev() {
        go(cx, "shift-tab", ix);
    }
}

/// Apertar um trecho e soltar depois que o texto é outro não aciona o que ficou ali.
#[gpui::test]
fn a_press_does_not_land_on_another_link(cx: &mut TestAppContext) {
    let set =
        |view: &gpui::Entity<View>, cx: &mut VisualTestContext, text: &str, name: &'static str| {
            view.update(cx, |view, _| {
                view.text = text.to_string();
                view.names = vec![name];
            });
            for _ in 0..40 {
                frame(cx);
            }
        };
    // Outro nome no mesmo lugar, e o mesmo nome no mesmo lugar de outro texto.
    for (after, name) in [("See b.rs now", "b.rs"), ("Try a.rs now", "a.rs")] {
        let mut cx = cx.clone();
        let (view, log, cx) = open(&mut cx, "", 300.);
        set(&view, cx, "See a.rs now", "a.rs");
        let at = place(4).unwrap().center();
        cx.simulate_mouse_down(at, gpui::MouseButton::Left, Modifiers::default());
        frame(cx);
        set(&view, cx, after, name);
        cx.simulate_mouse_up(at, gpui::MouseButton::Left, Modifiers::default());
        frame(cx);
        assert!(log.borrow().is_empty(), "mouse, {after}");
        // Só mais texto no fim não solta o que estava apertado.
        set(&view, cx, "See a.rs now", "a.rs");
        cx.simulate_mouse_down(at, gpui::MouseButton::Left, Modifiers::default());
        set(&view, cx, "See a.rs now and then", "a.rs");
        cx.simulate_mouse_up(at, gpui::MouseButton::Left, Modifiers::default());
        assert_eq!(*log.borrow(), [0]);
        // Com o teclado.
        cx.simulate_keystrokes("enter");
        set(&view, cx, after, name);
        cx.simulate_event(KeyUpEvent {
            keystroke: Keystroke::parse("enter").unwrap(),
        });
        frame(cx);
        assert!(log.borrow().len() <= 2, "teclado, {after}");
        cx.simulate_keystrokes("space");
        cx.simulate_event(KeyUpEvent {
            keystroke: Keystroke::parse("space").unwrap(),
        });
        assert!(log.borrow().len() <= 2, "o foco passou para outro, {after}");
    }
}

/// Com movimento reduzido o texto aparece de uma vez, mas um trecho pela metade não.
#[gpui::test]
fn with_reduced_motion_a_half_link_still_waits(cx: &mut TestAppContext) {
    let (view, _, cx) = open(cx, "", 500.);
    cx.update(|_, cx| cx.set_reduce_motion(true));
    let start = "White should play ".len();
    let set = |cx: &mut VisualTestContext, to: usize| {
        view.update(cx, |view, _| {
            view.text = TEXT[..to].to_string();
            view.streaming = to < TEXT.len();
        });
        frame(cx);
        frame(cx);
        place(start)
    };
    for to in [start + 1, start + 4, start + 7] {
        assert_eq!(set(cx, to), None, "{}", &TEXT[..to]);
    }
    let whole = set(cx, start + 9);
    assert!(whole.is_some());
    assert_eq!(set(cx, TEXT.len()), whole);
}

/// O intervalo leva o espaço do fim do texto, que não aparece.
#[gpui::test]
fn a_link_at_the_end_keeps_its_button(cx: &mut TestAppContext) {
    let (view, log, cx) = open(cx, "", 300.);
    for (text, name) in [
        ("See a.rs ", "a.rs "),
        ("See a.rs\t", "a.rs\t"),
        ("See a.rs  \n", "a.rs  \n"),
    ] {
        view.update(cx, |view, _| {
            view.text = text.to_string();
            view.names = vec![name];
            view.streaming = false;
        });
        for _ in 0..40 {
            frame(cx);
        }
        let bounds = place(4).unwrap_or_else(|| panic!("sem botão: {text:?}"));
        cx.simulate_click(bounds.center(), Modifiers::default());
        assert_eq!(log.borrow_mut().pop(), Some(0));
    }
}

/// Em chinês e japonês, a pontuação que chega depois não leva a última letra para a
/// outra linha: a altura do que já se via não muda por causa dela.
#[gpui::test]
fn late_punctuation_moves_nothing(cx: &mut TestAppContext) {
    let (view, _, cx) = open(cx, "", 300.);
    let shown = || find("answer/text").unwrap().value.unwrap() as usize;
    for (first, then) in [("texto 你", "。 "), ("走你", "）吗 "), ("走（", "你 ")] {
        view.update(cx, |view, _| {
            view.names = Vec::new();
            view.streaming = true;
            view.text = String::new();
        });
        frame(cx);
        view.update(cx, |view, _| view.text = first.to_string());
        for _ in 0..200 {
            frame(cx);
        }
        // O que ainda pode descer espera.
        let last = first.chars().next_back().unwrap().len_utf8();
        assert_eq!(shown(), first.len() - last, "{first}");
        view.update(cx, |view, _| view.text = format!("{first}{then}"));
        for _ in 0..200 {
            frame(cx);
        }
        assert_eq!(shown(), first.len() + then.len());
    }
}

/// Uma "palavra" sem fim, cheia de lugares de quebrar, custa o que o tamanho dela
/// custa: quatro vezes maior, bem menos que as dezesseis de antes.
#[gpui::test]
fn an_endless_word_does_not_freeze(cx: &mut TestAppContext) {
    let (view, _, cx) = open(cx, "", 300.);
    let mut time = |count: usize| {
        let word = "a/".repeat(count) + "a";
        (0..3)
            .map(|_| {
                view.update(cx, |view, _| view.text = String::new());
                frame(cx);
                view.update(cx, |view, _| view.text = word.clone());
                let start = std::time::Instant::now();
                frame(cx);
                start.elapsed()
            })
            .min()
            .unwrap()
    };
    let (small, large) = (time(10_000), time(40_000));
    assert!(large < small * 9, "{small:?} e {large:?}");
}

#[gpui::test]
fn a_list_item_hangs_from_its_text(cx: &mut TestAppContext) {
    let text = "Plans\nPlay 12. Nf3 and then, once the rook is out, 12... d5 again";
    let (view, _, cx) = open(cx, text, 150.);
    let item = text.find("Play").unwrap();
    let height = |cx: &mut VisualTestContext| {
        frame(cx);
        frame(cx);
        f32::from(find("answer/text").unwrap().bounds.size.height)
    };
    let plain = height(cx);
    view.update(cx, |view, _| {
        view.blocks = vec![(0, TextBlock::Heading(1)), (item, TextBlock::number(3))];
        view.width = 174.;
    });
    // O título tem 26 px, e o item quebra igual, 24 px para dentro.
    assert_eq!(height(cx), plain + 6.);
    let second = place(text.find("12... d5").unwrap()).unwrap();
    assert!(second.left() >= px(24.), "{second:?}");
}

#[gpui::test]
fn the_screen_reader_hears_the_text_and_the_buttons(cx: &mut TestAppContext) {
    let (view, _, cx) = open(cx, TEXT, 300.);
    cx.simulate_accessibility_activation();
    let tree = |cx: &mut VisualTestContext| {
        frame(cx);
        frame(cx);
        cx.update(|window, _| window.debug_a11y_tree_json().unwrap())
    };
    let plain = tree(cx);
    assert!(plain.contains(TEXT), "{plain}");
    assert_eq!(plain.matches("Button").count(), 4, "{plain}");
    for name in NAMES {
        assert!(plain.contains(&format!("\"{name}\"")), "{name}: {plain}");
    }
    let text = "Plans\nPlay 12. Nf3\nWait\n\nThe end";
    view.update(cx, |view, _| {
        view.text = text.to_string();
        view.blocks = vec![
            (0, TextBlock::Heading(2)),
            (6, TextBlock::bullet()),
            (19, TextBlock::bullet()),
        ];
        view.active = Some(0);
    });
    let outlined = tree(cx);
    for (role, count) in [("\"Heading\"", 1), ("\"List\"", 1), ("\"ListItem\"", 2)] {
        assert_eq!(outlined.matches(role).count(), count, "{role}: {outlined}");
    }
    assert!(!outlined.contains("Plans\\n"), "{outlined}");
}
