//! Página AI Agent: uma conversa inteira com um agente, montada só com as
//! peças da família e com o compositor. O agente é de mentira: cada resposta é
//! um roteiro no tempo.

use std::time::{Duration, Instant};

use coss_gpui::kit::{
    AnyElement, App, Div, Entity, IntoElement, ParentElement as _, ScrollHandle, SharedString,
    Styled as _, Window, div, prelude::FluentBuilder as _, px,
};
use coss_gpui::{
    ActiveTheme as _, AgentQuestions, AgentStatus, AnswerVersions, Appear, ArtifactCard,
    ArtifactSplit, Button, ButtonSize, ButtonVariant, ChatMessage, ChatSide, CodeDiff, Composer,
    ComposerActionGroup, ComposerActions, ComposerInput, ComposerLayout, ComposerState,
    ComposerSubmit, ComposerVoice, ComposerVoiceMode, Confirmation, ConfirmationAnswer,
    ContextUsage, DictationButton, DictationState, IconName, LiveTranscript, QuestionAnswer,
    Reasoning, ScrollArea, Sources, StreamingText, Suggestions, Terminal, ThinkingStates, ToolCall,
    ToolStatus, Trace, VoiceCaption, VoiceLevel, VoiceState, composer_text, follow_end,
};

use super::reply::{sample_questions, sample_sources, selector};
use super::result::overview;
use super::steps::THOUGHT;
use super::voice::{dictate, hearing, speech as voice_level, spoken_in};
use crate::page::{Block, Preview};
use crate::pages::util::col;

const ANSWER: &str = "The last commit raised a version in the manifest and left the lockfile behind, so the frozen install in the pipeline stopped.\n\nI ran the install and the lockfile is up to date again. Commit it with the manifest and the pipeline will pass.";
const REFUSED: &str = "All right, I did not run anything. To fix it yourself, run the install once and commit the new lockfile together with the manifest.";
const INSTALL: [&str; 4] = [
    "Lockfile is out of date, resolving…\n",
    "Packages: \u{1b}[32m+2\u{1b}[0m \u{1b}[31m-1\u{1b}[0m\n",
    "Progress: resolved 412, reused 410, added 2\n",
    "\u{1b}[32mDone\u{1b}[0m in 2.1s",
];

/// O lockfile antes e depois.
const LOCK: (&str, &str) = (
    "react:\n  specifier: ^19.1.0\n  version: 19.1.0\n",
    "react:\n  specifier: ^19.2.0\n  version: 19.2.0\n",
);
/// As outras respostas, para quem pede de novo.
const AGAIN: [&str; 2] = [
    "In short: the manifest changed and the lockfile did not. I updated the lockfile. Commit both files together.",
    "The pipeline installs with a frozen lockfile, and yours was one step behind the manifest. It is up to date now.\n\nTo avoid it next time, run the install after you change a version, and before you commit.",
];

/// E para quem não deixou instalar.
const REFUSED_AGAIN: [&str; 2] = [
    "In short: nothing changed. Run the install yourself, and commit the new lockfile with the manifest.",
    "I left everything as it was. The lockfile is one step behind the manifest: one install fixes it, whenever you want.",
];

/// Entre os blocos de uma resposta.
const GAP: f32 = 16.;

/// O que o agente faz com uma mensagem.
#[derive(Clone, Copy)]
enum Kind {
    /// Pensa, usa ferramentas, pergunta e responde.
    Task,
    /// Só conversa.
    Chat(&'static str),
    /// Pergunta antes de começar.
    Ask,
    /// Escreve um documento, que abre ao lado da conversa.
    Explain,
}

struct Turn {
    /// Vazia, é o agente que puxa conversa.
    question: SharedString,
    kind: Kind,
    /// Dita numa chamada: desde quando a pessoa fala. O agente só começa depois.
    speaking: Option<Instant>,
    /// Veio pela voz: a mensagem continua a mesma peça depois de dita.
    voice: bool,
    started: Instant,
    answer: Option<(ConfirmationAnswer, Instant)>,
    /// O "sim" dito em voz alta, e desde quando ainda se fala.
    reply: Option<Option<Instant>>,
    /// As respostas às perguntas do agente.
    given: Option<(Vec<QuestionAnswer>, Instant)>,
    /// Quando cada nova versão da resposta começou, e a que se vê.
    again: Vec<Instant>,
    version: usize,
    /// O documento já se abriu sozinho uma vez.
    shown: bool,
}

impl Turn {
    fn new(question: SharedString, kind: Kind) -> Self {
        Self {
            question,
            kind,
            speaking: None,
            voice: false,
            started: coss_gpui::clock::instant(),
            answer: None,
            reply: None,
            given: None,
            again: Vec::new(),
            version: 0,
            shown: false,
        }
    }

    /// A pessoa fala agora: a pergunta, ou a resposta ao pedido.
    fn is_heard(&self) -> bool {
        self.speaking.is_some() || matches!(self.reply, Some(Some(_)))
    }
}

#[derive(Default)]
struct Talk {
    turns: Vec<Turn>,
    scroll: ScrollHandle,
    call: Option<Call>,
    /// O documento está aberto; e o jeito de vê-lo, que fica quando ele fecha.
    panel: bool,
    view: Option<SharedString>,
}

/// Uma chamada com a conversa.
struct Call {
    started: Instant,
    muted: bool,
    level: VoiceLevel,
    /// O agente já cumprimentou.
    greeted: bool,
    /// Quantas frases já foram ditas, e desde quando o agente espera a próxima.
    said: usize,
    waiting: Option<Instant>,
}

impl Call {
    fn new() -> Self {
        Self {
            started: coss_gpui::clock::instant(),
            muted: false,
            greeted: false,
            level: VoiceLevel::new(),
            said: 0,
            waiting: None,
        }
    }
}

/// O que a pessoa diz numa chamada, e o que o agente faz com isso.
const SAID: [(&str, Kind); 2] = [
    (
        "The pipeline failed again last night. Can you find out why?",
        Kind::Task,
    ),
    (
        "Great, thank you. That is all for now.",
        Kind::Chat(
            "You're welcome! I'll keep an eye on the next run, and tell you if it fails again.",
        ),
    ),
];
/// O pedido que faz o agente perguntar antes.
const TESTS: &str = "Write the missing tests";
/// O que faz o agente escrever um documento.
const EXPLAIN: &str = "Explain this project";
/// A largura do documento ao lado da conversa.
const PANEL: f32 = 340.;
/// O que o agente diz: ao atender, antes de começar, ao pedir licença e no fim.
const HELLO: &str = "Hi! I have your project open. What are we working on?";
const START: &str =
    "Sure, let me take a look. I'll compare the last commits first, and then check the pipeline.";
const ASK: &str = "I found it: the lockfile is out of date. Can I run the install and fix it?";
const YES: &str = "Yes, go ahead.";
const DONE: &str = "All done! The lockfile is up to date again. Commit it together with the manifest, and the pipeline will pass.";
/// Quantas letras ele diz por segundo.
const PACE: u64 = 17;
/// A largura de uma mensagem falada.
const SPOKEN_WIDTH: f32 = 340.;

impl Talk {
    fn send(&mut self, question: SharedString) {
        // Escrever no meio de uma fala a encerra: só a última pergunta tem resposta.
        self.interrupt();
        let kind = match question.as_ref() {
            TESTS => Kind::Ask,
            EXPLAIN => Kind::Explain,
            _ => Kind::Task,
        };
        self.turns.push(Turn::new(question, kind));
        self.scroll.scroll_to_bottom();
    }

    /// Uma frase pela metade fica como foi dita.
    fn interrupt(&mut self) {
        // Um "sim" pela metade não vale: o pedido continua de pé.
        if let Some(turn) = self.turns.last_mut()
            && let Some(Some(_)) = turn.reply
        {
            turn.reply = None;
        }
        if let Some(turn) = self.turns.last_mut()
            && let Some(from) = turn.speaking.take()
        {
            let heard = hearing(&turn.question, coss_gpui::clock::since(from)).0;
            turn.started = coss_gpui::clock::instant();
            if heard.is_empty() {
                self.turns.pop();
            } else {
                turn.question = heard;
            }
        }
    }

    /// Anda a chamada: a pessoa fala, o agente responde, a pessoa fala de novo.
    /// Devolve em que pé ela está.
    fn talk(&mut self, stage: Stage) -> VoiceState {
        let now = coss_gpui::clock::instant();
        let Some(call) = &mut self.call else {
            return VoiceState::Ended;
        };
        if now.saturating_duration_since(call.started) < Duration::from_millis(1100) {
            return VoiceState::Connecting;
        }
        if !std::mem::replace(&mut call.greeted, true) {
            let mut hello = Turn::new("".into(), Kind::Chat(HELLO));
            hello.voice = true;
            self.turns.push(hello);
            self.scroll.scroll_to_bottom();
            return VoiceState::Connecting;
        }
        // A pessoa fala: uma mensagem nova, ou o "sim" ao pedido.
        if let Some(turn) = self.turns.last_mut() {
            if let Some(from) = turn.speaking {
                let at = now.saturating_duration_since(from);
                call.level.set(voice_level(at));
                if at >= spoken_in(&turn.question) {
                    (turn.speaking, turn.started) = (None, now);
                    call.level.set(0.);
                }
                return VoiceState::Listening;
            }
            if let Some(Some(from)) = turn.reply {
                let at = now.saturating_duration_since(from);
                call.level.set(voice_level(at));
                if at >= spoken_in(YES) {
                    turn.reply = Some(None);
                    turn.answer = Some((ConfirmationAnswer::Approved, now));
                    call.level.set(0.);
                }
                return VoiceState::Listening;
            }
        }
        match stage {
            Stage::Working => {
                call.waiting = None;
                call.level.set(0.);
                VoiceState::Thinking
            }
            Stage::Writing => {
                call.waiting = None;
                call.level
                    .set(voice_level(now.saturating_duration_since(call.started)));
                VoiceState::Speaking
            }
            Stage::Asking | Stage::Done => {
                call.level.set(0.);
                let since = *call.waiting.get_or_insert(now);
                let ready = now.saturating_duration_since(since) > Duration::from_millis(1000);
                if !ready || call.muted {
                    return VoiceState::Listening;
                }
                if stage == Stage::Asking {
                    if let Some(turn) = self.turns.last_mut()
                        && matches!(turn.kind, Kind::Task)
                    {
                        turn.reply = Some(Some(now));
                    }
                } else if let Some((line, kind)) = SAID.get(call.said) {
                    call.said += 1;
                    let mut turn = Turn::new((*line).into(), *kind);
                    (turn.voice, turn.speaking) = (true, Some(now));
                    self.turns.push(turn);
                } else {
                    return VoiceState::Listening;
                }
                call.waiting = None;
                self.scroll.scroll_to_bottom();
                VoiceState::Listening
            }
        }
    }
}

/// O que o agente diz em voz alta: o texto e até que byte já disse.
type Spoken = Option<(&'static str, usize)>;

/// Até onde `text` já foi dito depois de `ms`, e se acabou.
fn told(text: &str, ms: u64) -> (usize, bool) {
    let count = (ms * PACE / 1000) as usize;
    let upto = text
        .char_indices()
        .nth(count)
        .map_or(text.len(), |(ix, _)| ix);
    // Um respiro depois da última palavra.
    (upto, ms > told_in(text))
}

/// Quanto o agente leva para dizer `text`, com o respiro do fim.
fn told_in(text: &str) -> u64 {
    text.chars().count() as u64 * 1000 / PACE + 600
}

/// Uma fala do agente, na conversa: as palavras no passo da voz.
fn line(id: SharedString, text: &str, upto: usize) -> AnyElement {
    div()
        .w_full()
        .text_size(px(14.))
        .line_height(px(22.))
        .child(
            StreamingText::new(id, text[..upto].to_string())
                .streaming(upto < text.len())
                .caret(true),
        )
        .into_any_element()
}

/// Uma mensagem dita pela pessoa: a mesma peça durante e depois da fala, e nada pula
/// quando ela termina.
fn heard(
    id: SharedString,
    text: &SharedString,
    from: Option<Instant>,
    level: Option<&VoiceLevel>,
) -> AnyElement {
    let (heard, settled) = match from {
        Some(from) => hearing(text, coss_gpui::clock::since(from)),
        None => (text.clone(), text.len()),
    };
    let mut live = LiveTranscript::new(SharedString::from(format!("{id}-said")), heard)
        .settled(settled)
        .hug(SPOKEN_WIDTH);
    if let (Some(_), Some(level)) = (from, level) {
        live = live.caret(level);
    }
    ChatMessage::new(id, ChatSide::Outgoing)
        .child(live)
        .into_any_element()
}

/// O começo de `text` depois de `ms`, em blocos.
fn arrived(text: &str, ms: u64) -> SharedString {
    text.chars()
        .take((ms / 180 * 21) as usize)
        .collect::<String>()
        .into()
}

/// Em que pé está uma resposta.
#[derive(Clone, Copy, PartialEq)]
enum Stage {
    Working,
    /// Escreve a resposta (ou a fala, numa chamada).
    Writing,
    /// Espera a pessoa: nada muda até ela responder.
    Asking,
    Done,
}

/// Uma resposta no momento `at`, e em que pé ela está.
fn answer(
    ix: usize,
    turn: &Turn,
    talk: &Entity<Talk>,
    level: Option<&VoiceLevel>,
    open: bool,
) -> (AnyElement, Stage, Spoken) {
    let mut at = coss_gpui::clock::since(turn.started).as_millis() as u64;
    let id = |part: &str| SharedString::from(format!("agent-{ix}-{part}"));
    let mut column = col(GAP).w_full().min_w_0();
    // Cada bloco desliza para dentro; o que está embaixo não salta.
    let block = |part: &str, element: AnyElement| {
        Appear::new(id(&format!("{part}-in")))
            .gap(GAP)
            .child(element)
    };
    if let Kind::Chat(text) = turn.kind {
        // Quem só conversa responde logo; quem atende, na hora.
        let wait = if turn.question.is_empty() { 0 } else { 700 };
        if at < wait {
            return (column.into_any_element(), Stage::Working, None);
        }
        let (upto, done) = told(text, at - wait);
        let row = line(id("text"), text, upto);
        return if done {
            (row, Stage::Done, None)
        } else {
            (row, Stage::Writing, Some((text, upto)))
        };
    }
    if turn.voice {
        // Antes de trabalhar, ele responde.
        const PAUSE: u64 = 700;
        if at < PAUSE {
            return (column.into_any_element(), Stage::Working, None);
        }
        let (upto, done) = told(START, at - PAUSE);
        column = column.child(line(id("start"), START, upto));
        if !done {
            return (
                column.into_any_element(),
                Stage::Writing,
                Some((START, upto)),
            );
        }
        at = at - PAUSE - told_in(START) + 1200;
    }
    if at < 1200 {
        return (
            column
                .child(ThinkingStates::new(id("thinking")).state("Reading your message"))
                .into_any_element(),
            Stage::Working,
            None,
        );
    }

    if matches!(turn.kind, Kind::Ask) {
        return ask_first(ix, turn, talk, column, at - 1200);
    }

    if matches!(turn.kind, Kind::Explain) {
        return explain(ix, talk, open, column, at - 1200);
    }

    let thought = arrived(THOUGHT, at - 1200);
    let thinking = thought.len() < THOUGHT.len();
    let mut trace = Trace::growing(id("trace"))
        .child(Reasoning::new(id("reasoning"), thought).streaming(thinking));
    let tools = 1200 + (THOUGHT.len() as u64 / 21 + 1) * 180;
    let tool = |part: &str, doing: &'static str, did: &'static str, from: u64| {
        (at >= from).then(|| {
            let done = at >= from + 1100;
            let call = ToolCall::new(id(part), if done { did } else { doing });
            if done {
                call.status(ToolStatus::Complete)
                    .output("package.json | 2 +-\n1 file changed, 1 insertion(+), 1 deletion(-)")
            } else {
                call.status(ToolStatus::Running)
            }
        })
    };
    trace = trace
        .children(tool(
            "diff",
            "Comparing the last two commits",
            "Compared the last two commits",
            tools,
        ))
        .children(tool(
            "docs",
            "Reading the documentation",
            "Read the documentation",
            tools + 1100,
        ));
    column = if turn.voice {
        column.child(block("trace", trace.into_any_element()))
    } else {
        column.child(trace)
    };
    let ask = tools + 2300;
    if at < ask {
        return (column.into_any_element(), Stage::Working, None);
    }

    let versions = talk.clone();
    let talk = talk.clone();
    column = column.child(block(
        "confirm",
        Confirmation::new(id("confirm"), "Install the packages?")
            .description("It runs in this project and changes the lockfile.")
            .icon(IconName::Terminal)
            .answer(turn.answer.map(|(answer, _)| answer))
            .on_answer(move |answer, _, cx| {
                talk.update(cx, |talk, cx| {
                    // Um clique vale mais que o "sim" pela metade.
                    talk.interrupt();
                    talk.turns[ix].answer = Some((answer, coss_gpui::clock::instant()));
                    talk.scroll.scroll_to_bottom();
                    cx.notify();
                })
            })
            .into_any_element(),
    ));
    if let Some(from) = turn.reply {
        column = column.child(block("yes", heard(id("yes"), &YES.into(), from, level)));
    }
    let Some((given, answered)) = turn.answer else {
        // Numa chamada, ele também pergunta em voz alta.
        let (upto, done) = told(ASK, at - ask);
        return if turn.voice && !done && turn.reply.is_none() {
            (column.into_any_element(), Stage::Writing, Some((ASK, upto)))
        } else {
            (column.into_any_element(), Stage::Asking, None)
        };
    };
    let at = coss_gpui::clock::since(answered).as_millis() as u64;
    let approved = given != ConfirmationAnswer::Denied;
    let mut write = 300;
    if approved {
        let lines = (at / 550) as usize;
        let running = lines <= INSTALL.len();
        let mut terminal = Terminal::new(id("terminal"), "pnpm install")
            .output(INSTALL.iter().take(lines).copied().collect::<String>())
            .running(running);
        if !running {
            terminal = terminal.exit_code(0);
        }
        column = column.child(block("terminal", terminal.into_any_element()));
        write = 550 * (INSTALL.len() as u64 + 2);
        // O que ele mudou.
        if !running {
            column = column.child(block(
                "diff",
                CodeDiff::new(id("changes"), LOCK.0, LOCK.1)
                    .title("pnpm-lock.yaml")
                    .into_any_element(),
            ));
        }
    }
    if at < write {
        return (column.into_any_element(), Stage::Working, None);
    }
    let full = if approved { ANSWER } else { REFUSED };
    let aloud = turn.voice && approved;
    let (full, text, streaming) = if aloud {
        let (upto, done) = told(DONE, at - write);
        (DONE, SharedString::from(&DONE[..upto]), !done)
    } else {
        let text = arrived(full, at - write);
        let streaming = text.len() < full.len();
        (full, text, streaming)
    };
    let upto = text.len();
    // Numa chamada a resposta é uma só: já foi dita.
    let mut streaming = streaming;
    let reply = if aloud {
        line(id("text"), full, upto)
    } else {
        let mut texts = vec![(text, streaming)];
        texts.extend(turn.again.iter().enumerate().map(|(ix, started)| {
            let texts = if approved { AGAIN } else { REFUSED_AGAIN };
            let full = texts[ix % texts.len()];
            let text = arrived(full, coss_gpui::clock::since(*started).as_millis() as u64);
            let writing = text.len() < full.len();
            (text, writing)
        }));
        let version = turn.version;
        let (now, writing) = texts[version].clone();
        // Ver outra versão não muda o que o agente faz: ele acaba quando todas acabam.
        streaming = texts.iter().any(|(_, writing)| *writing);
        let (change, again) = (versions.clone(), versions);
        let part = id("text");
        AnswerVersions::new(id("versions"), texts.len(), version, move |ix, _, _| {
            let (text, streaming) = texts[ix].clone();
            // A primeira guarda o id de sempre.
            let id = match ix {
                0 => part.clone(),
                ix => SharedString::from(format!("{part}-{ix}")),
            };
            div()
                .w_full()
                .text_size(px(14.))
                .line_height(px(22.))
                .child(
                    StreamingText::new(id, text)
                        .streaming(streaming)
                        .caret(true),
                )
        })
        .busy(writing)
        .copy(now)
        .on_change(move |to, _, cx| {
            change.update(cx, |talk, cx| {
                talk.turns[ix].version = to;
                cx.notify();
            })
        })
        .on_regenerate(move |_, cx| {
            again.update(cx, |talk, cx| {
                let turn = &mut talk.turns[ix];
                turn.again.push(coss_gpui::clock::instant());
                turn.version = turn.again.len();
                cx.notify();
            })
        })
        .into_any_element()
    };
    column = column.child(block("text", reply));
    if streaming {
        return (
            column.into_any_element(),
            Stage::Writing,
            aloud.then_some((full, upto)),
        );
    }
    column = column.child(block(
        "sources",
        Sources::new(id("sources"), sample_sources()).into_any_element(),
    ));
    (column.into_any_element(), Stage::Done, None)
}

/// O agente pergunta, e só começa com as respostas.
fn ask_first(
    ix: usize,
    turn: &Turn,
    talk: &Entity<Talk>,
    mut column: Div,
    at: u64,
) -> (AnyElement, Stage, Spoken) {
    const WHY: &str = "Happy to. A few questions first, so I write the ones you need.";
    let id = |part: &str| SharedString::from(format!("agent-{ix}-{part}"));
    let why = arrived(WHY, at);
    column = column.child(line(id("why"), WHY, why.len()));
    if why.len() < WHY.len() {
        return (column.into_any_element(), Stage::Writing, None);
    }
    let talk = talk.clone();
    let given = turn.given.as_ref();
    column = column.child(
        Appear::new(id("questions-in")).gap(GAP).child(
            AgentQuestions::new(id("questions"), sample_questions())
                .answers(given.map(|(answers, _)| answers.clone()))
                .on_submit(move |answers, _, cx| {
                    let given = Some((answers.to_vec(), coss_gpui::clock::instant()));
                    talk.update(cx, |talk, cx| {
                        talk.turns[ix].given = given;
                        talk.scroll.scroll_to_bottom();
                        cx.notify();
                    })
                }),
        ),
    );
    let Some((answers, since)) = given else {
        return (column.into_any_element(), Stage::Asking, None);
    };
    let at = coss_gpui::clock::since(*since).as_millis() as u64;
    if at < 900 {
        return (column.into_any_element(), Stage::Working, None);
    }
    let plan: Vec<String> = sample_questions()
        .iter()
        .zip(answers)
        .filter(|(_, answer)| !answer.is_empty())
        .map(|(question, answer)| answer.text(question).to_lowercase())
        .collect();
    let full = if plan.is_empty() {
        "No problem, I will use my own judgment and show you the result.".to_string()
    } else {
        format!(
            "Got it: {}. I will start now, and show you each file as it is ready.",
            plan.join("; ")
        )
    };
    let text = arrived(&full, at - 900);
    let streaming = text.len() < full.len();
    column = column.child(Appear::new(id("text-in")).gap(GAP).child(line(
        id("text"),
        &full,
        text.len(),
    )));
    let stage = if streaming {
        Stage::Writing
    } else {
        Stage::Done
    };
    (column.into_any_element(), stage, None)
}

/// O agente escreve um documento, e um cartão o abre ao lado da conversa.
fn explain(
    ix: usize,
    talk: &Entity<Talk>,
    open: bool,
    mut column: Div,
    at: u64,
) -> (AnyElement, Stage, Spoken) {
    const WHY: &str = "I read the code and wrote an overview: the parts, how they talk to each other, and where to start.";
    let id = |part: &str| SharedString::from(format!("agent-{ix}-{part}"));
    let why = arrived(WHY, at);
    column = column.child(line(id("why"), WHY, why.len()));
    if why.len() < WHY.len() {
        return (column.into_any_element(), Stage::Writing, None);
    }
    let writing = at < 3400;
    let talk = talk.clone();
    let mut card = ArtifactCard::new(id("overview"), "Project overview")
        .description(if writing { "Writing…" } else { "Document" })
        .open(open && !writing);
    card = if writing {
        card.status(AgentStatus::Running)
    } else {
        card.on_click(move |_, cx| {
            talk.update(cx, |talk, cx| {
                talk.panel = !talk.panel;
                cx.notify();
            })
        })
    };
    column = column.child(Appear::new(id("overview-in")).gap(GAP).child(card));
    let stage = if writing { Stage::Working } else { Stage::Done };
    (column.into_any_element(), stage, None)
}

/// A conversa inteira, também a da página Voice Call.
pub(super) fn conversation(window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    let talk = window.use_keyed_state("agent-talk", cx, |_, _| Talk::default());
    let draft = window.use_keyed_state("agent-draft", cx, ComposerState::new);
    let scroll = talk.read(cx).scroll.clone();

    let mut rows: Vec<AnyElement> = Vec::new();
    let mut stage = Stage::Done;
    let mut aloud: Spoken = None;
    let count = {
        let state = talk.read(cx);
        for (ix, turn) in state.turns.iter().enumerate() {
            let id = SharedString::from(format!("agent-{ix}"));
            let level = state.call.as_ref().map(|call| &call.level);
            if turn.voice && !turn.question.is_empty() {
                rows.push(heard(id, &turn.question, turn.speaking, level));
            } else if !turn.question.is_empty() {
                rows.push(
                    ChatMessage::new(id, ChatSide::Outgoing)
                        .text(turn.question.clone())
                        .into_any_element(),
                );
            }
            if turn.speaking.is_some() {
                stage = Stage::Done;
                continue;
            }
            let (reply, now, spoken) = answer(ix, turn, &talk, level, state.panel);
            rows.push(reply);
            stage = now;
            aloud = spoken;
        }
        state.turns.len()
    };
    // O documento pronto se abre sozinho, uma vez.
    if stage == Stage::Done {
        talk.update(cx, |talk, _| {
            if let Some(turn) = talk.turns.last_mut()
                && matches!(turn.kind, Kind::Explain)
                && !std::mem::replace(&mut turn.shown, true)
            {
                talk.panel = true;
            }
        });
    }
    let voice = talk.update(cx, |talk, _| talk.talk(stage));
    // Depois de andar a chamada: a fala pode ter começado agora.
    let speaking = talk.read(cx).turns.last().is_some_and(Turn::is_heard);
    let calling = voice != VoiceState::Ended;
    if calling {
        window.request_animation_frame();
    }
    let idle = stage == Stage::Done && !speaking;
    // A sugestão é sobre o conserto do pipeline.
    let task = talk
        .read(cx)
        .turns
        .last()
        .is_some_and(|turn| matches!(turn.kind, Kind::Task));
    // Acompanha o fim, a menos que a pessoa tenha rolado para cima; também por um
    // instante depois de cada etapa, enquanto o que entrou nela desliza. Esperando
    // a pessoa, nada se redesenha.
    let settling = window.use_keyed_state("agent-settling", cx, |_, _| (stage, None::<Instant>));
    let now = coss_gpui::clock::instant();
    let following = settling.update(cx, |(last, until), _| {
        if speaking || matches!(stage, Stage::Working | Stage::Writing) || *last != stage {
            *last = stage;
            *until = Some(now + Duration::from_millis(700));
        }
        until.is_some_and(|until| now < until)
    });
    // A legenda se abrindo e se fechando também muda a altura da conversa.
    if following || calling {
        window.request_animation_frame();
        follow_end(&scroll);
    }
    let send = {
        let talk = talk.clone();
        move |text: SharedString, cx: &mut App| {
            talk.update(cx, |talk, cx| {
                talk.send(text);
                cx.notify();
            })
        }
    };

    let body = if count == 0 {
        let send = send.clone();
        div()
            .flex()
            .flex_1()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(20.))
            .px(px(24.))
            .child(
                div()
                    .text_size(px(20.))
                    .line_height(px(28.))
                    .font_weight(coss_gpui::kit::FontWeight::SEMIBOLD)
                    .child("What are we building?"),
            )
            .child(
                div().max_w(px(460.)).child(
                    Suggestions::new("agent-start")
                        .centered(true)
                        .icon_item(IconName::Wrench, "Fix the failing pipeline")
                        .icon_item(IconName::FlaskConical, TESTS)
                        .icon_item(IconName::FileText, EXPLAIN)
                        .on_select(move |text, _, cx| send(text.clone(), cx)),
                ),
            )
            .into_any_element()
    } else {
        ScrollArea::new("agent-scroll")
            .vertical(true)
            .scroll_fade(true)
            .follows_content()
            .surface(theme.background)
            .track_scroll(&scroll)
            .flex_1()
            .min_h_0()
            .child(col(20.).w_full().p(px(20.)).children(rows).when(
                idle && !calling && task,
                |this| {
                    let send = send.clone();
                    this.child(
                        Appear::new(SharedString::from(format!("agent-next-{count}-in")))
                            .gap(20.)
                            .child(
                                Suggestions::new(SharedString::from(format!("agent-next-{count}")))
                                    .stacked(true)
                                    .icon_item(
                                        IconName::CornerDownRight,
                                        "Why did it only fail in the pipeline?",
                                    )
                                    .on_select(move |text, _, cx| send(text.clone(), cx)),
                            ),
                    )
                },
            ))
            .into_any_element()
    };

    let dictated = dictate(
        "agent-mic",
        "Write the missing tests for the settings page, and keep the old address working.",
        true,
        &draft,
        window,
        cx,
    );
    let (level, elapsed, muted) = match &talk.read(cx).call {
        Some(call) => (
            call.level.clone(),
            coss_gpui::clock::since(call.started),
            call.muted,
        ),
        None => (dictated.level.clone(), dictated.elapsed, false),
    };
    let mode: ComposerVoiceMode = if calling {
        voice.into()
    } else {
        dictated.state.into()
    };
    let on_call = |change: fn(&mut Talk)| {
        let talk = talk.clone();
        move |_: &mut Window, cx: &mut App| {
            talk.update(cx, |talk, cx| {
                change(talk);
                cx.notify();
            })
        }
    };
    let start_call = on_call(|talk| talk.call = Some(Call::new()));
    let bar = ComposerVoice::new("agent-voice", mode, &level)
        .elapsed(elapsed)
        .focus_back(draft.read(cx).focus_handle(cx))
        .muted(muted)
        .start(selector("agent-model", window, cx))
        .end(
            ContextUsage::new("agent-context", 12_400 + 18_600 * count as u64, 200_000)
                .row("Input", 9_800 + 14_100 * count as u64)
                .row("Output", 2_600 + 4_500 * count as u64)
                .show_label(false),
        )
        .end(
            DictationButton::new("agent-dictate", DictationState::Idle)
                .on_click(dictated.go(DictationState::Listening)),
        )
        .end(coss_gpui::probe::wrap(
            Button::new("agent-talk")
                .size(ButtonSize::Icon)
                .variant(ButtonVariant::Ghost)
                .icon(IconName::AudioLines)
                .accessibility_label("Talk to the agent")
                .on_click(move |_, window, cx| start_call(window, cx)),
            || "agent-talk/button".into(),
            "dictation-action",
            None,
            true,
        ))
        .end(ComposerSubmit::new(
            &draft,
            Button::new("agent-send")
                .size(ButtonSize::Icon)
                .icon(IconName::ArrowUp)
                .accessibility_label("Send message"),
        ))
        .on_cancel(dictated.go(DictationState::Idle))
        .on_done(dictated.go(DictationState::Transcribing))
        .on_mute(on_call(|talk| {
            if let Some(call) = &mut talk.call {
                call.muted = !call.muted;
            }
            // O microfone desligou no meio da frase: ela acaba ali.
            talk.interrupt();
        }))
        .on_end(on_call(|talk| {
            talk.call = None;
            talk.interrupt();
        }));
    let mut composer = Composer::new(&draft)
        .layout(ComposerLayout::Stacked)
        .submit_disabled(!idle)
        .on_submit({
            let draft = draft.clone();
            move |value, window, cx| {
                send(composer_text(value).trim().to_string().into(), cx);
                draft.update(cx, |draft, cx| draft.clear(window, cx));
            }
        })
        .input(
            ComposerInput::new()
                .placeholder(if calling {
                    "Talk, or type here…"
                } else {
                    "Ask the agent…"
                })
                .accessibility_label("Message to the agent"),
        )
        .actions(ComposerActions::new().group(ComposerActionGroup::new().fill().child(bar)));
    if let Some((text, settled)) = dictated.live.clone() {
        composer = composer.speech(text, settled, &dictated.level);
    }
    let mut caption = VoiceCaption::new("agent-caption", voice, &level);
    if let Some((text, spoken)) = aloud {
        caption = caption.text(text, spoken);
    }
    let clear = (count > 0).then(|| {
        let talk = talk.clone();
        let stop = dictated.go(DictationState::Idle);
        Button::new("agent-new")
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Sm)
            .icon(IconName::Plus)
            .label("New conversation")
            .on_click(move |_, window, cx| {
                // A chamada e o ditado eram da outra conversa.
                stop(window, cx);
                talk.update(cx, |talk, cx| {
                    talk.call = None;
                    talk.panel = false;
                    talk.turns.clear();
                    cx.notify();
                })
            })
    });
    let chat = div()
        .flex()
        .flex_col()
        .size_full()
        .min_w_0()
        .children(clear.map(|clear| {
            div()
                .flex()
                .flex_none()
                .justify_end()
                .px(px(12.))
                .pt(px(12.))
                .child(clear)
        }))
        .child(body)
        .child(
            // A legenda encosta no compositor: as ondas nascem da borda dele.
            div()
                .flex_none()
                .px(px(16.))
                .pb(px(16.))
                .child(caption)
                .child(composer),
        );
    let panel = talk.read(cx).panel;
    let view = talk
        .read(cx)
        .view
        .clone()
        .unwrap_or_else(|| "preview".into());
    let (on_view, on_close) = (talk.clone(), talk.clone());
    div()
        .w_full()
        .h(px(640.))
        .bg(theme.background)
        .child(
            ArtifactSplit::new("agent-split", panel, chat)
                .width(PANEL)
                .gap(0.)
                .panel(move |_, cx| {
                    div().size_full().p(px(12.)).child(overview(
                        "agent-overview",
                        view,
                        move |view, _, cx| {
                            on_view.update(cx, |talk, cx| {
                                talk.view = Some(view.clone());
                                cx.notify();
                            })
                        },
                        move |_, cx| {
                            on_close.update(cx, |talk, cx| {
                                talk.panel = false;
                                cx.notify();
                            })
                        },
                        600.,
                        cx,
                    ))
                }),
        )
        .into_any_element()
}

pub const AGENT: &[Block] = &[
    Block::Title {
        title: "AI Agent",
        description: "A whole conversation with an agent, made of the components of this section.",
    },
    Block::Showcase(Preview {
        id: "ai-agent",
        width: None,
        code: r#"col(16.)
    .child(Trace::new()
        .child(Reasoning::new("reasoning", reasoning).streaming(thinking))
        .children(tools.map(|tool| ToolCall::new(tool.id, tool.title).status(tool.status))))
    .child(Confirmation::new("install", "Install the packages?").answer(answer).on_answer(on_answer))
    .child(Terminal::new("terminal", "pnpm install").output(output).running(running))
    .child(StreamingText::new("answer", text).streaming(streaming).caret(true))
    .child(Sources::new("sources", sources))"#,
        render: |_, window, cx| conversation(window, cx),
    }),
    Block::Text(
        "Not part of coss ui: coss-gpui extensions, built from the ported components. The agent here is a script: the components call no model. The app hands them the text and the state on every frame, and they take care of the drawing and the motion.",
    ),
    Block::H2("The components"),
    Block::Table {
        head: &["Moment", "Components"],
        rows: &[
            &[
                "Waiting",
                "Status Spinner, Matrix Loader, Shimmer, Thinking States",
            ],
            &["Thinking", "Reasoning, Chain of Thought"],
            &[
                "Working",
                "Trace, Tool Call, Agent Plan, Subagent, Terminal",
            ],
            &["Asking", "Agent Questions, Confirmation"],
            &[
                "Answering",
                "Streaming Text, Answer Versions, Sources, Code Block",
            ],
            &[
                "Showing the work",
                "Code Diff, Artifact, File Tree, Test Results, Stack Trace, Checkpoint",
            ],
            &[
                "Talking",
                "Dictation (Composer Voice, Live Transcript), Voice Call, Voice Caption, Voice Orb, Voice Wave, Voice Selector, Transcript",
            ],
            &["Showing who it is", "Agent Bot"],
            &[
                "Writing to the agent",
                "Composer, Suggestions, Model Selector, Context Usage",
            ],
        ],
    },
    Block::H2("Your own language"),
    Block::Text(
        "The fixed words, on the screen and for a screen reader, come from `AiText`. They are in English until your app sets its own, once, for every component. Words that carry a number or a name are functions, because plurals and word order change with the language.",
    ),
    Block::Code(
        r#"cx.set_global(AiText {
    thinking: "Pensando".into(),
    sources: |count| match count {
        1 => "Usou 1 fonte".into(),
        _ => format!("Usou {count} fontes").into(),
    },
    ..AiText::default()
});"#,
    ),
    Block::H2("How they fit together"),
    Block::Bullets(&[
        "Status Spinner, Shimmer, Trace and Code Block are the base; the others are made of them. A step of your own should start from Trace.",
        "Keep the same id for the same piece while its state changes: that is what lets a spinner close into a check.",
        "Steps go inside a Trace. A question (Confirmation) and an answer (Streaming Text) stay out of it.",
        "In a long conversation, put each message in a virtual list (Chat History): only what is on the screen moves.",
    ]),
];
