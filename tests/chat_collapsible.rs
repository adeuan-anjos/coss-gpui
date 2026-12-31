//! O "Show more" de uma mensagem comprida: abre a partir do que já se lê.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use coss_gpui::kit::{
    Context, IntoElement, ParentElement as _, Render, Styled as _, Window, div, px, rgb,
};
use coss_gpui::{ChatCollapsibleMessage, ChatSide};
use gpui::{Modifiers, TestAppContext, VisualTestContext, point};

/// Linhas da prévia, do texto inteiro, e a altura de cada uma.
const PREVIEW: usize = 10;
const LINES: usize = 40;
const LINE: f32 = 20.;

struct View {
    width: Rc<Cell<f32>>,
    open: Rc<RefCell<Option<bool>>>,
}

impl Render for View {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let line = "nove letr";
        let part = |count| vec![line; count].join("\n");
        let text = format!("{}\n\n{}", part(PREVIEW), part(LINES - PREVIEW - 1));
        let mut message =
            ChatCollapsibleMessage::new("long", text, ChatSide::Incoming, "Show more", "Show less")
                .max_preview_length(PREVIEW * 10 + 5)
                // Cada linha é um quadrado: diz onde está e o que o recorte deixa ver.
                .render_text(|text| {
                    div().flex().flex_col().children(
                        text.split('\n')
                            .map(|_| div().h(px(LINE)).w(px(33.)).bg(rgb(0xff0000))),
                    )
                });
        if let Some(open) = *self.open.borrow() {
            message = message.open(open);
        }
        div()
            .w(px(self.width.get()))
            .child(message)
            // O que vem depois da mensagem.
            .child(div().h(px(5.)).w(px(44.)).bg(rgb(0x00ff00)))
    }
}

/// As linhas visíveis (onde começam e quanto se vê) e onde a mensagem acaba.
fn frame(cx: &mut VisualTestContext) -> (Vec<(f32, f32)>, f32) {
    cx.update(|window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
        let scale = window.scale_factor();
        let mut lines = Vec::new();
        let mut end = 0.;
        for quad in window.painted_quads() {
            let bounds = quad.bounds.map(|value| value.as_f32() / scale);
            let seen = quad.content_mask.bounds.map(|value| value.as_f32() / scale);
            let seen = bounds.intersect(&seen);
            if bounds.size.width == 33. && seen.size.height > 0. {
                lines.push((bounds.origin.y, seen.size.height));
            } else if bounds.size.width == 44. {
                end = bounds.origin.y;
            }
        }
        (lines, end)
    })
}

fn start(
    cx: &mut TestAppContext,
    open: Option<bool>,
) -> (Rc<RefCell<Option<bool>>>, &mut VisualTestContext) {
    cx.update(coss_gpui::init);
    let executor = cx.executor();
    coss_gpui::clock::set_source(Some(Box::new(move || executor.now())));
    let open = Rc::new(RefCell::new(open));
    let own = open.clone();
    let (_, cx) = cx.add_window_view(move |_, _| View {
        width: Rc::new(Cell::new(300.)),
        open: own,
    });
    for _ in 0..4 {
        frame(cx);
    }
    (open, cx)
}

/// Um quadro a cada 10 ms, até parar: a altura de cada um, e o texto sempre no lugar.
fn follow(cx: &mut VisualTestContext) -> Vec<f32> {
    let mut ends = Vec::new();
    for step in 0..30 {
        cx.executor().advance_clock(Duration::from_millis(10));
        let (lines, end) = frame(cx);
        // Cada linha uma vez, no lugar dela, e as da prévia sempre inteiras.
        for (ix, (top, seen)) in lines.iter().enumerate() {
            assert_eq!(*top, ix as f32 * LINE, "passo {step}: {lines:?}");
            assert!(ix >= PREVIEW || *seen == LINE, "passo {step}: {lines:?}");
        }
        assert!(lines.len() >= PREVIEW, "passo {step}: {lines:?}");
        // O que se vê acaba com a mensagem, antes do gatilho (`mt-2` e uma linha).
        let shown: f32 = lines.iter().map(|line| line.1).sum();
        assert!(
            (end - 24. - shown).abs() <= 1.,
            "passo {step}: {end} {shown}"
        );
        ends.push(end);
    }
    ends
}

#[gpui::test]
fn show_more_grows_from_the_preview(cx: &mut TestAppContext) {
    let (_, cx) = start(cx, None);
    let (lines, closed) = frame(cx);
    assert_eq!(lines.len(), PREVIEW);
    let full = closed + (LINES - PREVIEW) as f32 * LINE;
    let click = |cx: &mut VisualTestContext, end: f32| {
        cx.simulate_click(point(px(10.), px(end - 8.)), Modifiers::default());
    };

    click(cx, closed);
    let ends = follow(cx);
    assert!(ends.is_sorted(), "{ends:?}");
    assert!(ends[0] < closed + 60., "começa na prévia: {ends:?}");
    assert_eq!(ends[29], full);
    // Os 200 ms do Collapsible, e um quadro de espera.
    let moving = ends
        .iter()
        .filter(|end| **end > closed && **end < full)
        .count();
    assert!((14..=22).contains(&moving), "{moving}: {ends:?}");

    click(cx, full);
    let ends = follow(cx);
    assert!(ends.is_sorted_by(|a, b| a >= b), "{ends:?}");
    assert!(ends[0] > full - 60., "começa inteira: {ends:?}");
    assert_eq!(ends[29], closed);
}

/// Fechar no meio da abertura volta de onde estava.
#[gpui::test]
fn turning_back_halfway_does_not_jump(cx: &mut TestAppContext) {
    let (open, cx) = start(cx, Some(false));
    let closed = frame(cx).1;
    *open.borrow_mut() = Some(true);
    let mut last = closed;
    for _ in 0..11 {
        cx.executor().advance_clock(Duration::from_millis(10));
        last = frame(cx).1;
    }
    assert!(last > closed + 100. && last < closed + 580., "{last}");
    *open.borrow_mut() = Some(false);
    let ends = follow(cx);
    assert!((ends[0] - last).abs() < 60., "{last} → {ends:?}");
    assert_eq!(ends[29], closed);
}

/// Montada já aberta, fecha sem um quadro fora do lugar; com movimento reduzido, troca.
#[gpui::test]
fn it_closes_well_when_it_starts_open(cx: &mut TestAppContext) {
    let (open, cx) = start(cx, Some(true));
    let full = frame(cx).1;
    assert_eq!(frame(cx).0.len(), LINES);
    *open.borrow_mut() = Some(false);
    let ends = follow(cx);
    assert!(ends[0] > full - 60., "{full} → {ends:?}");
    assert_eq!(ends[29], full - (LINES - PREVIEW) as f32 * LINE);
}
