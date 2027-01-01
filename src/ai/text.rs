//! Os textos fixos da família: o que aparece e o que o leitor de tela ouve.
//! **Não existe no coss ui** (extensão, ver [`super`]).

use std::sync::LazyLock;
use std::time::Duration;

use crate::kit::{App, Global, SharedString};

use super::code_diff::{DiffLine, DiffSide};
use super::test_results::format_test_time;
use super::{ToolStatus, VoiceState, format_elapsed, format_tokens};

/// Os textos fixos dos componentes de agentes. O padrão é em inglês, como no coss; o
/// app troca os que quiser, uma vez, para todas as peças:
///
/// ```ignore
/// cx.set_global(AiText {
///     thinking: "Pensando".into(),
///     sources: |count| match count {
///         1 => "Usou 1 fonte".into(),
///         _ => format!("Usou {count} fontes").into(),
///     },
///     ..AiText::default()
/// });
/// ```
///
/// Onde entra um número ou um nome, o campo é uma função: o plural e a ordem das
/// palavras são de cada língua. Para trocar a língua com o app aberto, chame também
/// `cx.refresh_windows()`. O texto dado a uma peça (`label`, `title`, `labels`) vale
/// mais do que o daqui.
#[derive(Clone, Debug)]
pub struct AiText {
    // Pensar e trabalhar.
    /// Enquanto pensa ([`super::Reasoning`], [`super::ThinkingStates`]).
    pub thinking: SharedString,
    /// "Thought for 5 seconds".
    pub thought_for: fn(Duration) -> SharedString,
    /// Pensou, e o app não disse quanto.
    pub thought_briefly: SharedString,
    /// Um tempo curto: "1m 05s".
    pub elapsed: fn(Duration) -> SharedString,
    pub chain_of_thought: SharedString,
    pub tool_status: fn(ToolStatus) -> SharedString,
    pub tool_input: SharedString,
    pub tool_output: SharedString,
    pub tool_error: SharedString,
    /// Prontas e o total: "2 of 5 done".
    pub tasks_done: fn(usize, usize) -> SharedString,
    pub queue_to_do: fn(usize) -> SharedString,
    pub queue_completed: fn(usize) -> SharedString,
    pub terminal_running: SharedString,
    pub terminal_failed: SharedString,
    pub terminal_finished: SharedString,
    /// O código de saída de um comando que falhou: "exit 1".
    pub terminal_exit: fn(i32) -> SharedString,
    pub tests: SharedString,
    pub tests_passed: fn(usize) -> SharedString,
    pub tests_failed: fn(usize) -> SharedString,
    pub tests_skipped: fn(usize) -> SharedString,
    /// "12ms", "1.4s".
    pub test_time: fn(Duration) -> SharedString,
    pub show_library_frames: fn(usize) -> SharedString,
    pub hide_library_frames: SharedString,

    // Perguntar.
    pub approve: SharedString,
    pub always_allow: SharedString,
    pub deny: SharedString,
    pub approved: SharedString,
    pub always_allowed: SharedString,
    pub denied: SharedString,
    /// O campo livre, vazio.
    pub question_note: SharedString,
    /// O nome do campo livre.
    pub question_answer: SharedString,
    pub question_multiple: SharedString,
    /// A pergunta (a partir de 1) e o total.
    pub question_place: fn(usize, usize) -> SharedString,
    pub previous_question: SharedString,
    pub next_question: SharedString,
    pub question_skip: SharedString,
    pub question_next: SharedString,
    /// Uma pergunta só.
    pub question_send: SharedString,
    /// Várias.
    pub question_send_all: SharedString,
    /// Uma pergunta sem resposta.
    pub question_skipped: SharedString,
    /// Quantas têm resposta; com 0, a pessoa pulou todas.
    pub questions_answered: fn(usize) -> SharedString,

    // Responder.
    pub copy: SharedString,
    pub copied: SharedString,
    pub sources: fn(usize) -> SharedString,
    /// Voltar a um [`super::Checkpoint`].
    pub restore: SharedString,
    pub previous_version: SharedString,
    pub next_version: SharedString,
    pub regenerate: SharedString,
    /// O nome de um diff sem título.
    pub diff_changes: SharedString,
    /// O nome, as linhas novas e as tiradas.
    pub diff_summary: fn(&str, usize, usize) -> SharedString,
    pub diff_endings: SharedString,
    /// O número da linha e o código.
    pub diff_added: fn(usize, &str) -> SharedString,
    pub diff_removed: fn(usize, &str) -> SharedString,
    pub diff_line: fn(usize, &str) -> SharedString,
    /// As linhas dobradas.
    pub diff_unchanged: fn(usize) -> SharedString,
    pub diff_show_unchanged: fn(usize) -> SharedString,
    /// O botão que comenta uma linha.
    pub diff_comment: fn(DiffLine) -> SharedString,
    pub diff_accept: SharedString,
    pub diff_reject: SharedString,
    pub diff_accepted: SharedString,
    pub diff_rejected: SharedString,
    pub artifact_open: fn(&str) -> SharedString,
    pub artifact_close: fn(&str) -> SharedString,
    /// O seletor entre as vistas.
    pub artifact_view: SharedString,
    pub artifact_panel: SharedString,

    // Escrever ao agente.
    pub model: SharedString,
    pub effort: SharedString,
    /// O campo de busca do [`super::ModelSelector`].
    pub search_models: SharedString,
    pub no_models: SharedString,
    pub favorites: SharedString,
    pub no_favorites: SharedString,
    pub add_favorite: SharedString,
    pub remove_favorite: SharedString,
    /// O atalho que escolhe uma das nove primeiras linhas.
    pub model_shortcut: fn(usize) -> SharedString,
    /// Os modelos que o app pôs em segundo plano.
    pub show_more_models: fn(usize) -> SharedString,
    pub show_less_models: SharedString,
    /// A marca do nível padrão do modelo.
    pub default_effort: SharedString,
    pub speed: SharedString,
    pub speed_standard: SharedString,
    pub speed_fast: SharedString,
    pub context_used: SharedString,
    pub context_summary: fn(&str) -> SharedString,
    /// Uma contagem curta: "12.4k".
    pub tokens: fn(u64) -> SharedString,

    // Voz.
    pub voice_state: fn(VoiceState) -> SharedString,
    pub mute: SharedString,
    pub unmute: SharedString,
    pub end_call: SharedString,
    pub call_again: SharedString,
    pub start_dictation: SharedString,
    pub stop_dictation: SharedString,
    pub cancel_dictation: SharedString,
    pub finish_dictation: SharedString,
    pub transcribing: SharedString,
    /// Ouvir a amostra de uma voz.
    pub voice_listen: fn(&str) -> SharedString,
    pub voice_stop: fn(&str) -> SharedString,
    pub microphone: SharedString,
    pub no_microphone: SharedString,
    pub transcript: SharedString,
    /// A hora de uma fala: "0:12".
    pub play_from: fn(&str) -> SharedString,
}

impl Default for AiText {
    fn default() -> Self {
        Self {
            thinking: "Thinking".into(),
            thought_for,
            thought_briefly: "Thought for a few seconds".into(),
            elapsed: format_elapsed,
            chain_of_thought: "Chain of thought".into(),
            tool_status,
            tool_input: "Input".into(),
            tool_output: "Output".into(),
            tool_error: "Error".into(),
            tasks_done: |done, count| format!("{done} of {count} done").into(),
            queue_to_do: |count| format!("{count} to do").into(),
            queue_completed: |count| format!("{count} completed").into(),
            terminal_running: "Running".into(),
            terminal_failed: "Failed".into(),
            terminal_finished: "Finished".into(),
            terminal_exit: |code| format!("exit {code}").into(),
            tests: "Tests".into(),
            tests_passed: |count| format!("{count} passed").into(),
            tests_failed: |count| format!("{count} failed").into(),
            tests_skipped: |count| format!("{count} skipped").into(),
            test_time: format_test_time,
            show_library_frames: |count| format!("Show {count} library frame{}", s(count)).into(),
            hide_library_frames: "Hide library frames".into(),
            approve: "Approve".into(),
            always_allow: "Always allow".into(),
            deny: "Deny".into(),
            approved: "Approved".into(),
            always_allowed: "Always allowed".into(),
            denied: "Denied".into(),
            question_note: "Something else? Write it here…".into(),
            question_answer: "Your own answer".into(),
            question_multiple: "Choose as many as you like.".into(),
            question_place: |step, count| format!("Question {step} of {count}").into(),
            previous_question: "Previous question".into(),
            next_question: "Next question".into(),
            question_skip: "Skip".into(),
            question_next: "Next".into(),
            question_send: "Send".into(),
            question_send_all: "Send answers".into(),
            question_skipped: "Skipped".into(),
            questions_answered,
            copy: "Copy".into(),
            copied: "Copied".into(),
            sources: |count| format!("Used {count} source{}", s(count)).into(),
            restore: "Restore".into(),
            previous_version: "Previous version".into(),
            next_version: "Next version".into(),
            regenerate: "Generate again".into(),
            diff_changes: "Changes".into(),
            diff_summary: |name, added, removed| {
                format!("{name}: {added} added, {removed} removed").into()
            },
            diff_endings: "Only line endings changed".into(),
            diff_added: |line, code| format!("Added line {line}: {code}").into(),
            diff_removed: |line, code| format!("Removed line {line}: {code}").into(),
            diff_line: |line, code| format!("Line {line}: {code}").into(),
            diff_unchanged: |count| format!("{count} unchanged line{}", s(count)).into(),
            diff_show_unchanged: |count| format!("Show {count} unchanged line{}", s(count)).into(),
            diff_comment: |at| match at.side {
                DiffSide::New => format!("Comment on line {}", at.line).into(),
                DiffSide::Old => format!("Comment on removed line {}", at.line).into(),
            },
            diff_accept: "Accept".into(),
            diff_reject: "Reject".into(),
            diff_accepted: "Accepted".into(),
            diff_rejected: "Rejected".into(),
            artifact_open: |title| format!("Open {title}").into(),
            artifact_close: |title| format!("Close {title}").into(),
            artifact_view: "View".into(),
            artifact_panel: "Panel".into(),
            model: "Model".into(),
            effort: "Effort".into(),
            search_models: "Search models".into(),
            no_models: "No models found.".into(),
            favorites: "Favorites".into(),
            no_favorites: "Star a model to keep it here.".into(),
            add_favorite: "Add to favorites".into(),
            remove_favorite: "Remove from favorites".into(),
            model_shortcut: |number| match cfg!(target_os = "macos") {
                true => format!("⌘{number}").into(),
                false => format!("Ctrl+{number}").into(),
            },
            show_more_models: |count| format!("Show {count} more").into(),
            show_less_models: "Show less".into(),
            default_effort: "Default".into(),
            speed: "Speed".into(),
            speed_standard: "Standard".into(),
            speed_fast: "Fast".into(),
            context_used: "Context used".into(),
            context_summary: |percent| format!("Context: {percent} used").into(),
            tokens: format_tokens,
            voice_state,
            mute: "Mute".into(),
            unmute: "Unmute".into(),
            end_call: "End call".into(),
            call_again: "Call again".into(),
            start_dictation: "Start dictation".into(),
            stop_dictation: "Stop dictation".into(),
            cancel_dictation: "Cancel dictation".into(),
            finish_dictation: "Finish dictation".into(),
            transcribing: "Transcribing".into(),
            voice_listen: |name| format!("Listen to {name}").into(),
            voice_stop: |name| format!("Stop {name}").into(),
            microphone: "Microphone".into(),
            no_microphone: "No microphone".into(),
            transcript: "Transcript".into(),
            play_from: |time| format!("Play from {time}").into(),
        }
    }
}

impl Global for AiText {}

impl AiText {
    /// Os textos em uso (os do app, ou o padrão).
    pub fn current(cx: &App) -> &Self {
        static ENGLISH: LazyLock<AiText> = LazyLock::new(AiText::default);
        cx.try_global::<Self>().unwrap_or_else(|| &ENGLISH)
    }
}

/// O "s" do plural em inglês.
fn s(count: usize) -> &'static str {
    if count == 1 { "" } else { "s" }
}

fn thought_for(elapsed: Duration) -> SharedString {
    match elapsed.as_secs() {
        0 | 1 => "Thought for a second".into(),
        secs if secs < 60 => format!("Thought for {secs} seconds").into(),
        _ => format!("Thought for {}", format_elapsed(elapsed)).into(),
    }
}

fn questions_answered(count: usize) -> SharedString {
    match count {
        0 => "Skipped the questions".into(),
        count => format!("Answered {count} question{}", s(count)).into(),
    }
}

fn tool_status(status: ToolStatus) -> SharedString {
    match status {
        ToolStatus::Pending => "Pending",
        ToolStatus::Running => "Running",
        ToolStatus::AwaitingApproval => "Awaiting approval",
        ToolStatus::Complete => "Completed",
        ToolStatus::Denied => "Denied",
        ToolStatus::Error => "Error",
    }
    .into()
}

fn voice_state(state: VoiceState) -> SharedString {
    match state {
        VoiceState::Connecting => "Connecting",
        VoiceState::Listening => "Listening",
        VoiceState::Thinking => "Thinking",
        VoiceState::Speaking => "Speaking",
        VoiceState::Muted => "Muted",
        VoiceState::Ended => "Call ended",
    }
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(feature = "headless")]
    #[gpui::test]
    fn the_app_changes_the_words(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| {
            assert_eq!(ToolStatus::Denied.label(cx), "Denied");
            assert_eq!(AiText::current(cx).thinking, "Thinking");
            cx.set_global(AiText {
                thinking: "Pensando".into(),
                tool_status: |_| "Negado".into(),
                ..AiText::default()
            });
            assert_eq!(ToolStatus::Denied.label(cx), "Negado");
            assert_eq!(AiText::current(cx).thinking, "Pensando");
            // O que o app não trocou continua no padrão.
            assert_eq!(VoiceState::Ended.label(cx), "Call ended");
        });
    }

    #[test]
    fn english_counts() {
        let text = AiText::default();
        let thought = |ms| (text.thought_for)(Duration::from_millis(ms));
        assert_eq!(thought(400), "Thought for a second");
        assert_eq!(thought(5_000), "Thought for 5 seconds");
        assert_eq!(thought(65_000), "Thought for 1m 05s");
        assert_eq!((text.questions_answered)(0), "Skipped the questions");
        assert_eq!((text.questions_answered)(1), "Answered 1 question");
        assert_eq!((text.questions_answered)(3), "Answered 3 questions");
        assert_eq!((text.sources)(1), "Used 1 source");
        assert_eq!((text.sources)(4), "Used 4 sources");
    }
}
