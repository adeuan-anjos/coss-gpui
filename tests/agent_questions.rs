//! O estado do `AgentQuestions` guardado pelo app: o cartão sai da tela, volta igual e
//! envia o que a pessoa já tinha marcado e escrito.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use coss_gpui::kit::{
    AppContext as _, Bounds, Context, Entity, IntoElement, Modifiers, ParentElement as _, Pixels,
    Render, Styled as _, Window, div, px, size,
};
use coss_gpui::{AgentQuestion, AgentQuestions, AgentQuestionsState, QuestionAnswer};
use gpui::{TestAppContext, VisualTestContext};

type Sent = Rc<RefCell<Vec<Vec<QuestionAnswer>>>>;

struct View {
    state: Option<Entity<AgentQuestionsState>>,
    mounted: bool,
    answers: Option<Vec<QuestionAnswer>>,
    sent: Sent,
}

impl Render for View {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let sent = self.sent.clone();
        let mut card = AgentQuestions::new(
            "ask",
            [
                AgentQuestion::new("Which?")
                    .option("Unit")
                    .option("End to end"),
                AgentQuestion::new("What?")
                    .multiple(true)
                    .option("Login")
                    .option("Payments")
                    .option_with("Errors", "What the person reads when it goes wrong."),
            ],
        )
        .answers(self.answers.clone())
        .on_submit(move |answers, _, _| sent.borrow_mut().push(answers.to_vec()));
        if let Some(state) = &self.state {
            card = card.state(state);
        }
        div()
            .size_full()
            .children(self.mounted.then(|| div().w(px(420.)).child(card)))
    }
}

fn open(cx: &mut TestAppContext, kept: bool) -> (Entity<View>, Sent, &mut VisualTestContext) {
    cx.update(coss_gpui::init);
    let executor = cx.executor();
    coss_gpui::clock::set_source(Some(Box::new(move || executor.now())));
    coss_gpui::probe::enable();
    let sent = Sent::default();
    let log = sent.clone();
    let (view, cx) = cx.add_window_view(move |_, cx| View {
        state: kept.then(|| cx.new(AgentQuestionsState::new)),
        mounted: true,
        answers: None,
        sent: log,
    });
    cx.simulate_resize(size(px(600.), px(700.)));
    settle(cx);
    (view, sent, cx)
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

fn settle(cx: &mut VisualTestContext) {
    for _ in 0..60 {
        frame(cx);
    }
}

/// Cada parte do cartão: o nome, o lugar e o valor.
fn parts() -> Vec<(String, Bounds<Pixels>, Option<f32>)> {
    let mut parts: Vec<_> = coss_gpui::probe::parts()
        .into_iter()
        .filter(|part| part.key.starts_with("ask"))
        .map(|part| (part.key.to_string(), part.bounds, part.value))
        .collect();
    parts.sort_by(|a, b| a.0.cmp(&b.0));
    parts
}

fn click(cx: &mut VisualTestContext, part: &str) {
    let key = format!("ask/{part}");
    let found = parts().into_iter().find(|(name, ..)| *name == key);
    let (_, bounds, _) = found.unwrap_or_else(|| panic!("sem {key}: {:?}", parts()));
    cx.simulate_click(bounds.center(), Modifiers::default());
    settle(cx);
}

fn mount(view: &Entity<View>, cx: &mut VisualTestContext, mounted: bool) {
    view.update(cx, |view, _| view.mounted = mounted);
}

/// Escolhe na primeira, vai para a segunda, marca duas e escreve em três linhas.
fn fill(cx: &mut VisualTestContext) {
    click(cx, "option-0-1");
    click(cx, "next");
    click(cx, "option-1-0");
    click(cx, "option-1-2");
    click(cx, "note-1");
    cx.simulate_input("only the login page");
    settle(cx);
    cx.simulate_keystrokes("shift-enter");
    cx.simulate_input("and the way back");
    settle(cx);
}

#[gpui::test]
fn the_draft_survives_leaving_the_screen(cx: &mut TestAppContext) {
    let (view, sent, cx) = open(cx, true);
    fill(cx);
    let before = parts();
    assert!(before.iter().any(|(key, ..)| key == "ask/note-1"));
    mount(&view, cx, false);
    for _ in 0..5 {
        frame(cx);
    }
    assert!(parts().is_empty());
    mount(&view, cx, true);
    // Já no primeiro quadro, e em todos os seguintes: nada entra nem muda de altura.
    for ix in 0..40 {
        frame(cx);
        assert_eq!(parts(), before, "quadro {ix}");
    }
    let state = view.read_with(cx, |view, _| view.state.clone().unwrap());
    let focused = cx.update(|window, cx| {
        let focus = state.read(cx).focus_handle(cx);
        focus.contains_focused(window, cx)
    });
    assert!(!focused, "o cartão roubou o foco ao voltar");
    click(cx, "next");
    let expected = [
        QuestionAnswer {
            chosen: vec![1],
            note: None,
        },
        QuestionAnswer {
            chosen: vec![0, 2],
            note: Some("only the login page\nand the way back".into()),
        },
    ];
    assert_eq!(sent.borrow().as_slice(), [expected.to_vec()]);
}

/// Sem o estado, é como sempre foi: o que saiu da tela se perde.
#[gpui::test]
fn without_a_state_nothing_changes(cx: &mut TestAppContext) {
    let (view, _, cx) = open(cx, false);
    let empty = parts();
    fill(cx);
    mount(&view, cx, false);
    settle(cx);
    mount(&view, cx, true);
    frame(cx);
    assert_eq!(parts(), empty);
}

/// O foco do cartão contém o do campo: é o que a lista virtual pergunta.
#[gpui::test]
fn the_card_knows_when_it_has_the_focus(cx: &mut TestAppContext) {
    let (view, _, cx) = open(cx, true);
    let state = view.read_with(cx, |view, _| view.state.clone().unwrap());
    let has = |cx: &mut VisualTestContext| {
        let state = state.clone();
        cx.update(|window, cx| state.read(cx).focus_handle(cx).contains_focused(window, cx))
    };
    assert!(!has(cx));
    click(cx, "note-0");
    assert!(has(cx));
}

/// Respondido fora da vista, ele volta como a linha das respostas, sem encolher à vista.
#[gpui::test]
fn answered_off_screen_it_comes_back_as_the_line(cx: &mut TestAppContext) {
    let (view, _, cx) = open(cx, true);
    fill(cx);
    mount(&view, cx, false);
    settle(cx);
    view.update(cx, |view, _| {
        view.mounted = true;
        view.answers = Some(vec![QuestionAnswer::default(); 2]);
    });
    frame(cx);
    let first = parts();
    assert!(!first.is_empty());
    settle(cx);
    assert_eq!(parts(), first);
}
