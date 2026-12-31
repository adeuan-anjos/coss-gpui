//! AgentQuestions: o agente pergunta antes de decidir sozinho. Uma ou várias
//! perguntas, uma por vez, com setas entre elas.
//! **Não existe no coss ui** (extensão, ver [`super`]).
//!
//! Toda pergunta tem um campo livre: as opções são o palpite do agente, e quem
//! responde pode não concordar com nenhuma, ou escolher uma e explicar. Nada é
//! enviado antes do fim, e dá para voltar e mudar.
//!
//! A pergunta fica num [`crate::Frame`], e as opções são os cartões dele
//! ([`crate::Item`]): com um cartão por fora, seria cartão sobre cartão da mesma
//! cor. O campo é o [`crate::Composer`], que cresce com o texto. Respondidas, viram
//! uma linha que abre as respostas.

use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;
use std::time::Instant;

use crate::button::{Button, ButtonSize, ButtonVariant};
use crate::composer::{Composer, ComposerInput, ComposerState};
use crate::frame::{Frame, FrameDescription, FrameTitle};
use crate::icon::{Icon, IconName};
use crate::item::{Item, ItemSize, ItemVariant};
use crate::kbd::Kbd;
use crate::kit::{
    AnyElement, App, AppContext as _, Context, ElementId, Entity, FocusHandle,
    InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce, SharedString,
    Styled as _, WeakEntity, Window, div, prelude::FluentBuilder as _, px,
};
use crate::style::tabular_nums;
use crate::theme::ActiveTheme;

use super::motion::{HeightHandle, frame_now, smooth_height};
use super::slide::{Slider, arrows, slide};
use super::{AiText, TraceCollapsible, TraceLine};

/// Uma pergunta com as opções que o agente propõe.
#[derive(Clone, Debug)]
pub struct AgentQuestion {
    title: SharedString,
    options: Vec<(SharedString, Option<SharedString>)>,
    multiple: bool,
    note: bool,
    placeholder: Option<SharedString>,
}

impl AgentQuestion {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            options: Vec::new(),
            multiple: false,
            note: true,
            placeholder: None,
        }
    }

    pub fn option(mut self, label: impl Into<SharedString>) -> Self {
        self.options.push((label.into(), None));
        self
    }

    /// Uma opção com o que ela quer dizer.
    pub fn option_with(
        mut self,
        label: impl Into<SharedString>,
        description: impl Into<SharedString>,
    ) -> Self {
        self.options.push((label.into(), Some(description.into())));
        self
    }

    /// Dá para escolher mais de uma.
    pub fn multiple(mut self, multiple: bool) -> Self {
        self.multiple = multiple;
        self
    }

    /// O texto do campo livre vazio. `None` tira o campo: só quando as opções cobrem
    /// mesmo tudo.
    pub fn note(mut self, placeholder: Option<SharedString>) -> Self {
        self.note = placeholder.is_some();
        self.placeholder = placeholder;
        self
    }
}

/// O que a pessoa respondeu a uma pergunta. Vazia, ela pulou.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct QuestionAnswer {
    /// As posições das opções escolhidas, em ordem.
    pub chosen: Vec<usize>,
    /// O que ela escreveu, junto de uma opção ou no lugar delas.
    pub note: Option<SharedString>,
}

impl QuestionAnswer {
    pub fn is_empty(&self) -> bool {
        self.chosen.is_empty() && self.note.is_none()
    }

    /// A resposta por escrito, para mostrar ou mandar ao modelo; vazia se a pessoa pulou.
    pub fn text(&self, question: &AgentQuestion) -> SharedString {
        let labels = self
            .chosen
            .iter()
            .filter_map(|ix| question.options.get(*ix))
            .map(|(label, _)| label.to_string());
        labels
            .chain(self.note.iter().map(|note| note.to_string()))
            .collect::<Vec<_>>()
            .join(", ")
            .into()
    }
}

type OnSubmit = Rc<dyn Fn(&[QuestionAnswer], &mut Window, &mut App)>;

/// As perguntas do agente.
#[derive(IntoElement)]
pub struct AgentQuestions {
    id: ElementId,
    questions: Rc<[AgentQuestion]>,
    answers: Option<Vec<QuestionAnswer>>,
    on_submit: Option<OnSubmit>,
    state: Option<Entity<AgentQuestionsState>>,
}

impl AgentQuestions {
    /// As respostas ficam guardadas por `id` até o envio, enquanto o cartão está na
    /// tela: outras perguntas, outro `id`. Para não perdê-las quando ele sai, veja
    /// [`Self::state`].
    pub fn new(
        id: impl Into<ElementId>,
        questions: impl IntoIterator<Item = AgentQuestion>,
    ) -> Self {
        Self {
            id: id.into(),
            questions: questions.into_iter().collect(),
            answers: None,
            on_submit: None,
            state: None,
        }
    }

    /// As respostas ficam neste estado, que o app guarda: o cartão pode sair da tela
    /// (uma lista virtual, outro painel) e voltar igual. Outras perguntas, outro
    /// estado.
    pub fn state(mut self, state: &Entity<AgentQuestionsState>) -> Self {
        self.state = Some(state.clone());
        self
    }

    /// As respostas já dadas: em vez das perguntas, aparece a linha delas.
    pub fn answers(mut self, answers: Option<Vec<QuestionAnswer>>) -> Self {
        self.answers = answers;
        self
    }

    /// Uma resposta por pergunta, na ordem delas.
    pub fn on_submit(
        mut self,
        handler: impl Fn(&[QuestionAnswer], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_submit = Some(Rc::new(handler));
        self
    }
}

/// O que a pessoa já marcou e escreveu num [`AgentQuestions`], e a pergunta à vista.
/// Crie com `cx.new(AgentQuestionsState::new)`, guarde junto da mensagem e passe em
/// [`AgentQuestions::state`]. Um cartão por estado.
pub struct AgentQuestionsState {
    /// A pergunta à vista, e a que sai.
    step: Slider,
    /// A posição de cada opção escolhida, com o nome dela: se o app muda a lista, a
    /// escolha segue o nome, e não quem ficou no lugar.
    picks: Vec<BTreeMap<usize, SharedString>>,
    /// Os campos, criados quando a pergunta aparece.
    notes: Vec<Option<Entity<ComposerState>>>,
    focus: FocusHandle,
    height: HeightHandle,
    /// A do cartão inteiro: respondido, ele vira uma linha.
    whole: HeightHandle,
    answered: bool,
}

impl AgentQuestionsState {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            step: Slider::new(0),
            picks: Vec::new(),
            notes: Vec::new(),
            focus: cx.focus_handle(),
            height: HeightHandle::default(),
            whole: HeightHandle::default(),
            answered: false,
        }
    }

    /// O foco do cartão, que contém o das opções, dos botões e do campo. Numa lista
    /// virtual, é o que mantém a linha montada enquanto a pessoa responde
    /// (`ListState::splice_focusable`).
    pub fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }

    /// O foco ainda é de uma parte do cartão que vive no estado, o próprio cartão ou um
    /// dos campos.
    fn holds_focus(&self, window: &Window, cx: &App) -> bool {
        let notes = self.notes.iter().flatten();
        self.focus.is_focused(window)
            || notes
                .into_iter()
                .any(|note| note.read(cx).focus_handle(cx).is_focused(window))
    }

    /// O cartão voltou à tela: o que andava quando ele saiu já chegou.
    fn settle(&mut self, answered: bool) {
        self.step = Slider::new(self.step.now());
        self.height = HeightHandle::default();
        self.whole = HeightHandle::default();
        self.answered = answered;
    }

    /// Só o que está na tela: uma opção ou um campo que o app tirou não responde por
    /// ninguém.
    fn answer(&self, ix: usize, asked: &AgentQuestion, cx: &App) -> QuestionAnswer {
        let note = self
            .notes
            .get(ix)
            .and_then(Option::as_ref)
            .filter(|_| asked.note)
            .map(|note| note.read(cx).text().trim().to_string())
            .filter(|note| !note.is_empty());
        QuestionAnswer {
            chosen: self.chosen(ix, asked).into_iter().collect(),
            note: note.map(Into::into),
        }
    }

    /// As opções escolhidas que ainda existem.
    fn chosen(&self, ix: usize, asked: &AgentQuestion) -> BTreeSet<usize> {
        let place = |at: usize, name: &SharedString| {
            let is = |at: usize| {
                asked
                    .options
                    .get(at)
                    .is_some_and(|(label, _)| label == name)
            };
            if is(at) {
                Some(at)
            } else {
                asked.options.iter().position(|(label, _)| label == name)
            }
        };
        self.picks
            .get(ix)
            .into_iter()
            .flatten()
            .filter_map(|(at, name)| place(*at, name))
            .collect()
    }

    fn pick(&mut self, question: usize, option: usize, asked: &AgentQuestion) {
        let mut chosen = self.chosen(question, asked);
        // Escolher de novo desfaz.
        let had = chosen.remove(&option);
        if !asked.multiple {
            chosen.clear();
        }
        if !had {
            chosen.insert(option);
        }
        self.picks[question] = chosen
            .into_iter()
            .map(|at| (at, asked.options[at].0.clone()))
            .collect();
    }

    fn go(&mut self, step: usize, now: Instant) {
        if step < self.picks.len() {
            self.step.to(step, now);
        }
    }
}

/// O estado do cartão que está na tela.
struct Shown(Option<WeakEntity<AgentQuestionsState>>);

/// O que os botões de uma pergunta fazem.
#[derive(Clone)]
struct Moves {
    id: ElementId,
    state: Entity<AgentQuestionsState>,
    questions: Rc<[AgentQuestion]>,
    on_submit: Option<OnSubmit>,
}

impl Moves {
    fn go(&self, step: usize, window: &mut Window, cx: &mut App) {
        let now = frame_now(window, cx);
        self.state.update(cx, |state, cx| {
            state.go(step, now);
            cx.notify();
        });
    }

    /// Para a seguinte; da última, envia.
    fn next(&self, window: &mut Window, cx: &mut App) {
        let step = self.state.read(cx).step.now();
        if step + 1 < self.questions.len() {
            self.go(step + 1, window, cx);
            return;
        }
        let state = self.state.read(cx);
        let answers: Vec<_> = (0..self.questions.len())
            .map(|ix| state.answer(ix, &self.questions[ix], cx))
            .collect();
        if let Some(on_submit) = &self.on_submit {
            on_submit(&answers, window, cx);
        }
    }

    /// Enter no campo: como o botão, só com uma resposta. Quem escreve continua
    /// escrevendo, agora no campo da pergunta seguinte.
    fn enter(&self, window: &mut Window, cx: &mut App) {
        let state = self.state.read(cx);
        let step = state.step.now();
        let filled = |ix: usize| !state.answer(ix, &self.questions[ix], cx).is_empty();
        let last = step + 1 == self.questions.len();
        let ready = if last {
            (0..self.questions.len()).any(filled)
        } else {
            filled(step)
        };
        if !ready {
            return;
        }
        if !last {
            let next = step + 1;
            match self.note(next, window, cx) {
                Some(note) => note.update(cx, |note, cx| note.focus(window, cx)),
                None => {
                    let focus = self.state.read(cx).focus.clone();
                    window.focus(&focus, cx);
                }
            }
        }
        self.next(window, cx);
    }

    /// O campo da pergunta, criado na primeira vez.
    fn note(&self, ix: usize, window: &mut Window, cx: &mut App) -> Option<Entity<ComposerState>> {
        self.questions.get(ix).filter(|asked| asked.note)?;
        if let Some(note) = self.state.read(cx).notes[ix].clone() {
            return Some(note);
        }
        let note = cx.new(|cx| ComposerState::new(window, cx));
        let state = self.state.downgrade();
        cx.observe(&note, move |_, cx| {
            state.update(cx, |_, cx| cx.notify()).ok();
        })
        .detach();
        self.state
            .update(cx, |state, _| state.notes[ix] = Some(note.clone()));
        Some(note)
    }

    /// Sem resposta para esta: apaga o que havia nela e segue.
    fn skip(&self, window: &mut Window, cx: &mut App) {
        let note = self.state.update(cx, |state, _| {
            let step = state.step.now();
            state.picks[step].clear();
            state.notes[step].clone()
        });
        if let Some(note) = note {
            note.update(cx, |note, cx| note.clear(window, cx));
        }
        self.next(window, cx);
    }

    /// Um clique numa opção, ou o número dela. No começo da passagem, o que se lê ali ainda é a pergunta
    /// anterior: o gesto não era para esta.
    fn click(&self, question: usize, option: usize, window: &mut Window, cx: &mut App) {
        let now = frame_now(window, cx);
        let seen = self
            .state
            .update(cx, |state, _| state.step.step(now, false).entering.0);
        if seen >= 0.5 || cx.reduce_motion() {
            self.pick(question, option, cx);
        }
    }

    fn pick(&self, question: usize, option: usize, cx: &mut App) {
        let Some(asked) = self.questions.get(question) else {
            return;
        };
        if option < asked.options.len() {
            self.state.update(cx, |state, cx| {
                // Um clique na que está saindo não conta.
                if state.step.now() == question {
                    state.pick(question, option, asked);
                    cx.notify();
                }
            });
        }
    }
}

impl RenderOnce for AgentQuestions {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let count = self.questions.len();
        let answered = self.answers.is_some();
        let state = match self.state {
            Some(state) => {
                crate::style::watch(&state, window, cx);
                state
            }
            None => window.use_keyed_state((self.id.clone(), "asking"), cx, |_, cx| {
                AgentQuestionsState::new(cx)
            }),
        };
        // Um cartão que nasce ou volta aparece pronto, sem entrada.
        let shown = window.use_keyed_state((self.id.clone(), "shown"), cx, |window, cx| {
            // Fora da tela, o campo que vive no estado seguraria o foco, e o tomaria de
            // volta com o cartão.
            cx.on_release_in(window, |shown: &mut Shown, window, cx| {
                if let Some(state) = shown.0.as_ref().and_then(WeakEntity::upgrade)
                    && state.read(cx).holds_focus(window, cx)
                {
                    window.blur(cx);
                }
            })
            .detach();
            Shown(None)
        });
        let here = Some(state.downgrade());
        if shown.read(cx).0 != here {
            shown.update(cx, |shown, _| shown.0 = here);
            state.update(cx, |state, _| state.settle(answered));
        }
        // Uma pergunta que chega depois ganha o lugar dela, e a que se via pode não
        // existir mais.
        state.update(cx, |state, _| {
            // Uma que sai leva a resposta dela: outra no mesmo lugar começa vazia.
            state.notes.resize(count, None);
            state.picks.resize(count, BTreeMap::new());
            state.step.keep(count);
        });
        let changed = state.read(cx).answered != answered;
        if changed {
            state.update(cx, |state, _| state.answered = answered);
        }
        let whole = state.read(cx).whole.clone();
        let content = match self.answers {
            _ if count == 0 => div().into_any_element(),
            Some(answers) => summary(self.id, &self.questions, &answers, AiText::current(cx)),
            None => {
                let moves = Moves {
                    id: self.id,
                    state,
                    questions: self.questions,
                    on_submit: self.on_submit,
                };
                asking(moves, window, cx)
            }
        };
        smooth_height(&whole, changed, false, content, window, cx).0
    }
}

/// Respondidas: uma linha, com as respostas dentro.
fn summary(
    id: ElementId,
    questions: &[AgentQuestion],
    answers: &[QuestionAnswer],
    words: &AiText,
) -> AnyElement {
    // As respostas de perguntas que o app já tirou não aparecem, nem contam.
    let given = questions
        .iter()
        .zip(answers)
        .filter(|(_, answer)| !answer.is_empty())
        .count();
    let title = (words.questions_answered)(given);
    let rows: Vec<_> = questions
        .iter()
        .zip(answers)
        .map(|(question, answer)| {
            let text = Some(answer.text(question)).filter(|text| !text.is_empty());
            div()
                .flex()
                .flex_col()
                .min_w_0()
                .gap(px(2.))
                .child(FrameDescription::new(question.title.clone()))
                .child(text.unwrap_or_else(|| words.question_skipped.clone()))
        })
        .collect();
    let line = TraceLine::new((id.clone(), "line"), title).icon(IconName::ListChecks);
    TraceCollapsible::new((id, "answers"), line)
        .child(
            div()
                .flex()
                .flex_col()
                .w_full()
                .min_w_0()
                .gap(px(12.))
                .text_size(px(14.))
                .line_height(px(20.))
                .children(rows),
        )
        .into_any_element()
}

fn control(moves: &Moves, part: &'static str, button: Button, value: Option<f32>) -> AnyElement {
    let key = moves.id.clone();
    crate::probe::wrap(
        button,
        move || crate::probe::key(&key, part),
        "question-control",
        value,
        true,
    )
}

fn asking(moves: Moves, window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    let now = frame_now(window, cx);
    let reduce = cx.reduce_motion();
    let count = moves.questions.len();
    let words = AiText::current(cx).clone();
    let passage = moves
        .state
        .update(cx, |state, _| state.step.step(now, reduce));
    if passage.moving {
        window.request_animation_frame();
    }
    let step = passage.now;
    let note = moves.note(step, window, cx);
    let state = moves.state.read(cx);
    let (focus, height) = (state.focus.clone(), state.height.clone());
    let filled = |ix: usize| !state.answer(ix, &moves.questions[ix], cx).is_empty();
    let empty = !filled(step);
    let any = (0..count).any(filled);
    let last = step + 1 == count;

    let shown = question(&moves, step, cx);
    let gone = passage.old.map(|old| question(&moves, old, cx));
    // O anel de foco do campo cabe aqui embaixo.
    let body = slide(passage, shown, gone, window).pb(px(4.));
    // Cada pergunta tem a sua altura, e o campo cresce: o que está embaixo desliza.
    let (body, _) = smooth_height(&height, true, false, body.into_any_element(), window, cx);

    let header = (count > 1).then(|| {
        div()
            .flex()
            .items_center()
            .justify_between()
            .w_full()
            .h(px(28.))
            .text_size(px(12.))
            .line_height(px(16.))
            .text_color(theme.muted_foreground)
            .font_features(tabular_nums())
            .child((words.question_place)(step + 1, count))
            .child(arrows(
                &moves.id,
                (step, count),
                (words.previous_question, words.next_question),
                None,
                "question-control",
                Rc::new({
                    let moves = moves.clone();
                    move |to, window: &mut Window, cx: &mut App| moves.go(to, window, cx)
                }),
            ))
    });
    let (skip, next) = (moves.clone(), moves.clone());
    let footer = div()
        .flex()
        .justify_between()
        .w_full()
        .gap(px(8.))
        .child(control(
            &moves,
            "skip",
            Button::new((moves.id.clone(), "skip"))
                .size(ButtonSize::Sm)
                .variant(ButtonVariant::Ghost)
                .label(words.question_skip)
                .on_click(move |_, window, cx| skip.skip(window, cx)),
            None,
        ))
        .child(control(
            &moves,
            "next",
            Button::new((moves.id.clone(), "next"))
                .size(ButtonSize::Sm)
                // Na última, basta alguma ter resposta: a de agora pode ficar vazia.
                .disabled(if last { !any } else { empty })
                .label(match (last, count) {
                    (true, 1) => words.question_send,
                    (true, _) => words.question_send_all,
                    _ => words.question_next,
                })
                .on_click(move |_, window, cx| next.next(window, cx)),
            Some(if last { 1. } else { 0. }),
        ));
    let keys = moves.clone();
    let key = moves.id.clone();
    div()
        .track_focus(&focus)
        .on_key_down(move |event, window, cx| {
            // Escrevendo, as teclas são do texto.
            if note
                .as_ref()
                .is_some_and(|note| note.read(cx).focus_handle(cx).is_focused(window))
                || event.keystroke.modifiers.modified()
            {
                return;
            }
            let step = keys.state.read(cx).step.now();
            let name = event.keystroke.key.as_str();
            let to = match name {
                "left" => step.checked_sub(1),
                "right" => Some(step + 1).filter(|to| *to < keys.questions.len()),
                _ => {
                    let digit = name.parse::<usize>().ok().filter(|_| name.len() == 1);
                    if let Some(option) = digit.and_then(|digit| digit.checked_sub(1)) {
                        keys.click(step, option, window, cx);
                        cx.stop_propagation();
                    }
                    return;
                }
            };
            if let Some(to) = to {
                // A opção com o foco sai de cena; o cartão fica com ele.
                window.focus(&focus, cx);
                keys.go(to, window, cx);
            }
            cx.stop_propagation();
        })
        .relative()
        .w_full()
        .min_w_0()
        .child(
            Frame::new().child(
                div()
                    .flex()
                    .flex_col()
                    .w_full()
                    .min_w_0()
                    // Com os 4 px da moldura, 12 em volta.
                    .p(px(8.))
                    .gap(px(8.))
                    .children(header)
                    .child(body)
                    .child(footer),
            ),
        )
        .children(crate::probe::here(
            || crate::probe::key(&key, "card"),
            "question-card",
            crate::probe::square(),
            Some(step as f32),
        ))
        .into_any_element()
}

/// Uma pergunta: o título, as opções e o campo.
fn question(moves: &Moves, ix: usize, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    let asked = &moves.questions[ix];
    let state = moves.state.read(cx);
    let picks = state.chosen(ix, asked);
    let note = state.notes[ix].clone();
    let many = asked.multiple;
    let written = note.as_ref().map_or(0, |note| note.read(cx).text().len());
    let options = asked
        .options
        .iter()
        .enumerate()
        .map(|(option, (label, about))| {
            let chosen = picks.contains(&option);
            let pick = moves.clone();
            let id = ElementId::from((
                moves.id.clone(),
                SharedString::from(format!("option-{ix}-{option}")),
            ));
            let key = crate::probe::key(&moves.id, &format!("option-{ix}-{option}"));
            let spoken = match about {
                Some(about) => format!("{label}. {about}"),
                None => label.to_string(),
            };
            let row = Item::new(id)
                .variant(ItemVariant::Outline)
                .size(ItemSize::Xs)
                .choice(chosen, many)
                .accessibility_label(spoken)
                .on_click(move |_, window, cx| pick.click(ix, option, window, cx))
                // No rodapé do Item, e não no título: o texto quebra a linha em vez de ser
                // cortado. Ninguém escolhe o que não consegue ler.
                .footer(
                    div()
                        .flex()
                        .w_full()
                        .min_w_0()
                        .gap(px(10.))
                        .child(div().flex_none().w(px(20.)).when(option < 9, |this| {
                            this.child(Kbd::new((option + 1).to_string()))
                        }))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .flex_1()
                                .min_w_0()
                                .child(FrameTitle::new(label.clone()))
                                .children(about.clone().map(FrameDescription::new)),
                        )
                        .child(
                            // O lugar do ✓ existe em todas: escolher não anda com o texto.
                            div()
                                .flex_none()
                                .size(px(16.))
                                .mt(px(2.))
                                .when(chosen, |this| {
                                    this.child(Icon::new(IconName::Check).size(16.))
                                }),
                        ),
                );
            div()
                .relative()
                .w_full()
                .child(row)
                .children(crate::probe::here_interactive(
                    move || key,
                    "question-option",
                    crate::probe::square(),
                    Some(if chosen { 1. } else { 0. }),
                ))
        });
    // O campo guarda este aviso, e as perguntas guardam o campo: um deles tem de ser
    // fraco, ou os dois ficariam na memória depois de o cartão fechar.
    let enter = (
        moves.id.clone(),
        moves.state.downgrade(),
        moves.questions.clone(),
        moves.on_submit.clone(),
    );
    let words = AiText::current(cx);
    let placeholder = asked
        .placeholder
        .as_ref()
        .unwrap_or(&words.question_note)
        .clone();
    let field = note.filter(|_| asked.note).map(|note| {
        Composer::new(&note)
            .min_rows(1)
            .max_rows(5)
            .radius(crate::theme::radius::LG)
            .padding(4.)
            // Vazio, o Enter ainda serve a quem escolheu uma opção.
            .allow_empty(true)
            .on_submit(move |_, window, cx| {
                let (id, state, questions, on_submit) = enter.clone();
                let Some(state) = state.upgrade() else {
                    return;
                };
                if state.read(cx).step.now() == ix {
                    let moves = Moves {
                        id,
                        state,
                        questions,
                        on_submit,
                    };
                    moves.enter(window, cx);
                }
            })
            .input(
                ComposerInput::new()
                    .placeholder(placeholder)
                    .accessibility_label(words.question_answer.clone()),
            )
    });
    div()
        .flex()
        .flex_col()
        .w_full()
        .min_w_0()
        .gap(px(12.))
        .text_size(px(14.))
        .line_height(px(20.))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(2.))
                .text_color(theme.foreground)
                .child(FrameTitle::new(asked.title.clone()))
                .when(asked.multiple, |this| {
                    this.child(FrameDescription::new(words.question_multiple.clone()))
                }),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .w_full()
                .gap(px(6.))
                .children(options),
        )
        .children(field.map(|field| {
            let key = crate::probe::key(&moves.id, &format!("note-{ix}"));
            div()
                .relative()
                .w_full()
                .min_w_0()
                .child(field)
                .children(crate::probe::here(
                    move || key,
                    "question-note",
                    crate::probe::square(),
                    Some(written as f32),
                ))
        }))
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn answers_read_like_sentences() {
        let question = AgentQuestion::new("Which?")
            .option("Unit")
            .option("End to end");
        let answer = |chosen: &[usize], note: Option<&str>| QuestionAnswer {
            chosen: chosen.to_vec(),
            note: note.map(|note| note.to_string().into()),
        };
        assert_eq!(answer(&[0, 1], None).text(&question), "Unit, End to end");
        assert_eq!(
            answer(&[1], Some("only login")).text(&question),
            "End to end, only login"
        );
        assert_eq!(answer(&[], Some("neither")).text(&question), "neither");
        assert_eq!(answer(&[], None).text(&question), "");
        // Uma opção que não existe mais não derruba nada.
        assert_eq!(answer(&[7], None).text(&question), "");
        assert!(answer(&[], None).is_empty() && !answer(&[], Some("x")).is_empty());
    }
}
