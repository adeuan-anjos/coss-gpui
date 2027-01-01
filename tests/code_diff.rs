//! Comentar uma linha do `CodeDiff`: o botão que segue o ponteiro e o teclado, e a nota
//! de altura livre embaixo da linha.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use coss_gpui::kit::{
    Bounds, Context, IntoElement, KeyUpEvent, Keystroke, Modifiers, ParentElement as _, Pixels,
    Point, Render, ScrollDelta, ScrollEvent, Styled as _, Window, div, point,
    prelude::FluentBuilder as _, px, size,
};
use coss_gpui::{CodeDiff, DiffLine};
use gpui::{TestAppContext, VisualTestContext};

type Log = Rc<RefCell<Vec<DiffLine>>>;

struct View {
    old: String,
    new: String,
    comments: bool,
    notes: Vec<(DiffLine, f32)>,
    log: Log,
}

/// 100 linhas; a 50 trocada, e uma linha comprida que obriga a rolar para o lado.
fn texts() -> (String, String) {
    let old: String = (1..=100).map(|ix| format!("line {ix}\n")).collect();
    let new = old.replace("line 50\n", &format!("line fifty {}\n", "x".repeat(200)));
    (old, new)
}

const NOTE: f32 = 55.;

impl Render for View {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let log = self.log.clone();
        let mut diff = CodeDiff::new("diff", self.old.clone(), self.new.clone())
            .max_height(200.)
            .when(self.comments, |this| {
                this.on_comment(move |at, _, _| log.borrow_mut().push(at))
            });
        for (at, tall) in &self.notes {
            // Marcada por uma largura de borda que ninguém mais tem.
            let color = gpui::rgb(0xff00ff);
            diff = diff.note(*at, div().w_full().h(px(*tall)).bg(color));
        }
        div().w(px(400.)).child(diff)
    }
}

fn open(
    cx: &mut TestAppContext,
    comments: bool,
) -> (gpui::Entity<View>, Log, &mut VisualTestContext) {
    cx.update(coss_gpui::init);
    let executor = cx.executor();
    coss_gpui::clock::set_source(Some(Box::new(move || executor.now())));
    coss_gpui::probe::enable();
    let log = Log::default();
    let own = log.clone();
    let (old, new) = texts();
    let (view, cx) = cx.add_window_view(move |_, _| View {
        old,
        new,
        comments,
        notes: Vec::new(),
        log: own,
    });
    cx.simulate_resize(size(px(500.), px(400.)));
    frames(cx, 3);
    (view, log, cx)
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

fn button() -> Option<(Bounds<Pixels>, f32)> {
    let parts = coss_gpui::probe::parts();
    let found = parts.into_iter().find(|part| part.key == "diff/comment");
    found.map(|part| (part.bounds, part.value.unwrap()))
}

/// As notas à vista.
fn notes(cx: &mut VisualTestContext) -> Vec<Bounds<Pixels>> {
    cx.update(|window, _| {
        let scale = window.scale_factor();
        let mine = |quad: &gpui::Quad| {
            quad.background
                .as_solid()
                .is_some_and(|color| (color.h - 5. / 6.).abs() < 0.01 && color.s > 0.9)
        };
        let mut found: Vec<_> = window
            .painted_quads()
            .into_iter()
            .filter(mine)
            .map(|quad| quad.bounds.map(|value| px(value.as_f32() / scale)))
            .collect();
        found.sort_by(|a, b| a.top().partial_cmp(&b.top()).unwrap());
        found
    })
}

/// As faixas das linhas que mudaram, com o alto de cada uma.
fn bands(cx: &mut VisualTestContext) -> Vec<f32> {
    cx.update(|window, _| {
        let scale = window.scale_factor();
        let quads = window.painted_quads().into_iter();
        quads
            .filter(|quad| {
                let color = quad.background.as_solid().unwrap_or_default();
                (color.a - 0.12).abs() < 0.001 && quad.bounds.size.height.as_f32() == 20. * scale
            })
            .map(|quad| quad.bounds.origin.y.as_f32() / scale)
            .collect()
    })
}

fn at(x: f32, y: f32) -> Point<Pixels> {
    point(px(x), px(y))
}

/// O código começa embaixo do cabeçalho: uma dobra, três iguais, a que saiu, a que
/// entrou, três iguais e outra dobra.
const TOP: f32 = 36.;

fn row(ix: usize) -> Point<Pixels> {
    at(200., TOP + 20. * ix as f32 + 10.)
}

#[gpui::test]
fn the_button_follows_the_pointer(cx: &mut TestAppContext) {
    let (_, log, cx) = open(cx, true);
    let (hidden, line) = button().unwrap();
    assert_eq!(line, 0., "fora do código, não aparece");
    assert_eq!(hidden.size, size(px(18.), px(18.)));
    for (ix, wanted) in [
        (1, DiffLine::new(47)),
        (4, DiffLine::old(50)),
        (5, DiffLine::new(50)),
        (6, DiffLine::new(51)),
    ] {
        cx.simulate_mouse_move(row(ix), None, Modifiers::default());
        frames(cx, 2);
        let (place, line) = button().unwrap();
        assert_eq!(line, wanted.line as f32);
        assert_eq!(place.center().y, row(ix).y);
        cx.simulate_click(place.center(), Modifiers::default());
        assert_eq!(log.take(), [wanted]);
    }
    // Numa dobra não há o que comentar.
    cx.simulate_mouse_move(row(0), None, Modifiers::default());
    frames(cx, 2);
    assert_eq!(button().unwrap().1, 0.);
    // O código anda para os lados; o botão fica na coluna dele.
    cx.simulate_mouse_move(row(5), None, Modifiers::default());
    frames(cx, 2);
    let before = button().unwrap();
    cx.simulate_event(ScrollEvent {
        position: row(5),
        delta: ScrollDelta::Pixels(at(-100., 0.)),
        ..Default::default()
    });
    frames(cx, 3);
    assert_eq!(button().unwrap(), before);
}

#[gpui::test]
fn without_a_handler_there_is_no_button(cx: &mut TestAppContext) {
    let (_, _, cx) = open(cx, false);
    cx.simulate_mouse_move(row(5), None, Modifiers::default());
    frames(cx, 2);
    assert!(button().is_none());
}

fn press(cx: &mut VisualTestContext, key: &'static str) {
    cx.simulate_keystrokes(key);
    cx.simulate_event(KeyUpEvent {
        keystroke: Keystroke::parse(key).unwrap(),
    });
    frames(cx, 2);
}

#[gpui::test]
fn the_keyboard_goes_line_by_line(cx: &mut TestAppContext) {
    let (view, log, cx) = open(cx, true);
    for _ in 0..8 {
        cx.simulate_keystrokes("tab");
        cx.update(|window, cx| window.focus_next(cx));
        frames(cx, 2);
        if button().is_some_and(|(_, line)| line > 0.) {
            break;
        }
    }
    assert_eq!(button().unwrap().1, 47.);
    for wanted in [48., 49., 50., 50., 51., 52., 53.] {
        press(cx, "down");
        assert_eq!(button().unwrap().1, wanted);
    }
    // Não há mais linha embaixo.
    press(cx, "down");
    assert_eq!(button().unwrap().1, 53.);
    press(cx, "enter");
    assert_eq!(log.take(), [DiffLine::new(53)]);
    // Com uma nota alta no caminho, a linha entra na vista.
    view.update(cx, |view, cx| {
        view.notes = vec![(DiffLine::new(50), 300.)];
        cx.notify();
    });
    frames(cx, 3);
    for line in [52., 51., 50., 50., 49.] {
        press(cx, "up");
        assert_eq!(button().unwrap().1, line);
        let place = button().unwrap().0;
        assert!(place.top() >= px(TOP) && place.bottom() <= px(TOP + 200.));
    }
}

#[gpui::test]
fn a_note_opens_room_below_its_line(cx: &mut TestAppContext) {
    let (view, _, cx) = open(cx, true);
    assert_eq!(bands(cx), [TOP + 80., TOP + 100.]);
    // Embaixo da que saiu: a que entrou desce, já no primeiro quadro.
    view.update(cx, |view, cx| {
        view.notes = vec![(DiffLine::old(50), NOTE)];
        cx.notify();
    });
    frames(cx, 1);
    let tall = NOTE + 12.;
    assert_eq!(bands(cx), [TOP + 80., TOP + 100. + tall]);
    frames(cx, 2);
    let note = notes(cx)[0];
    // Na largura do que se vê, apesar da linha comprida.
    assert_eq!((note.left(), note.size.width), (px(10.), px(380.)));
    assert_eq!(note.top(), px(TOP + 100. + 6.));
    // Rolar para o lado não a leva.
    cx.simulate_event(ScrollEvent {
        position: row(1),
        delta: ScrollDelta::Pixels(at(-100., 0.)),
        ..Default::default()
    });
    frames(cx, 3);
    assert_eq!(notes(cx)[0], note);
    // Ela cresce, e o que está embaixo desce junto.
    view.update(cx, |view, cx| {
        view.notes[0].1 = NOTE + 30.;
        cx.notify();
    });
    frames(cx, 1);
    assert_eq!(bands(cx)[1], TOP + 100. + tall + 30.);
    // Em cima da nota não há linha.
    cx.simulate_mouse_move(note.center(), None, Modifiers::default());
    frames(cx, 2);
    assert_eq!(button().unwrap().1, 0.);
    // Sem ela, tudo volta.
    view.update(cx, |view, cx| {
        view.notes.clear();
        cx.notify();
    });
    frames(cx, 2);
    assert_eq!(bands(cx), [TOP + 80., TOP + 100.]);
}

/// Uma nota numa linha longe de uma mudança a deixa à vista, e uma dobra já aberta não
/// se fecha em volta dela.
#[gpui::test]
fn a_noted_line_is_never_folded(cx: &mut TestAppContext) {
    let (view, _, cx) = open(cx, true);
    let folds = |_: &mut VisualTestContext| {
        let parts = coss_gpui::probe::parts();
        let folds = parts.into_iter().filter(|part| part.kind == "diff-fold");
        folds.map(|part| part.value.unwrap()).collect::<Vec<_>>()
    };
    assert_eq!(folds(cx), [46., 47.]);
    view.update(cx, |view, cx| {
        view.notes = vec![(DiffLine::new(20), NOTE), (DiffLine::new(999), NOTE)];
        cx.notify();
    });
    frames(cx, 3);
    // 16 antes das três de cima dela; e uma nota só, porque a linha 999 não existe.
    assert_eq!(folds(cx)[..2], [16., 23.]);
    assert_eq!(notes(cx).len(), 1);
    view.update(cx, |view, cx| {
        view.notes.clear();
        cx.notify();
    });
    frames(cx, 2);
    // Abre a de cima e comenta no meio dela.
    cx.simulate_click(at(110., TOP + 10.), Modifiers::default());
    frames(cx, 80);
    assert_eq!(folds(cx), Vec::<f32>::new());
    view.update(cx, |view, cx| {
        view.notes = vec![(DiffLine::new(3), NOTE)];
        cx.notify();
    });
    frames(cx, 3);
    assert_eq!(folds(cx), Vec::<f32>::new());
    assert_eq!(notes(cx)[0].top(), px(TOP + 60. + 6.));
    // Longe, a nota não se pinta e as linhas continuam no lugar.
    cx.simulate_event(ScrollEvent {
        position: row(1),
        delta: ScrollDelta::Pixels(at(0., -(49. * 20. + NOTE + 12.))),
        ..Default::default()
    });
    frames(cx, 3);
    // O fim do arquivo: depois das duas há seis linhas de 20 px, numa área de 200.
    assert_eq!(bands(cx), [TOP + 80., TOP + 100.]);
}
