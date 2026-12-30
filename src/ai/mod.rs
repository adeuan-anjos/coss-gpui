//! Componentes para apps com agentes de IA: o que o agente está fazendo, o que
//! ele pensou, as ferramentas que chamou e a resposta que chega aos poucos.
//!
//! **Não existe no coss ui** (extensão do coss-gpui). A anatomia segue o AI
//! Elements só como referência; nada aqui desenha superfície própria. Cada
//! peça vem de um componente já portado:
//!
//! | Parte | De onde vem |
//! |---|---|
//! | abrir e fechar | [`crate::Collapsible`] |
//! | linha vertical, linha do checkpoint | [`crate::Separator`] |
//! | fundo do código | [`crate::frame::frame_background`] (o fundo do Frame) |
//! | cartão da ferramenta | [`crate::frame::panel_surface`] (o FramePanel) |
//! | pedido de confirmação, opções de uma pergunta | [`crate::Item`] `outline` |
//! | perguntas | [`crate::Frame`] |
//! | fontes, sugestões, copiar, arquivos | [`crate::Button`] |
//! | citação, código de saída, contagens | [`crate::Badge`] |
//! | detalhes da citação e do contexto | [`crate::Popover`] |
//! | modelo e esforço, microfone | [`crate::Menu`] |
//! | vozes, chamada numa linha | [`crate::ConversationRow`] |
//! | texto que rola | [`crate::ScrollArea`] |
//!
//! Quatro peças da família servem de base às outras: [`StatusSpinner`] (o giro
//! que vira ✓), [`Shimmer`] (o brilho que corre no texto), [`Trace`] (a linha
//! de cada passo) e [`CodeBlock`]. Peça nova se monta com elas.
//!
//! Os componentes não chamam modelo nenhum: o app entrega o texto e o estado a
//! cada quadro, e eles cuidam do desenho e do movimento.

use std::cell::Cell;
use std::time::{Duration, Instant};

use crate::kit::{App, Hsla, SharedString, Window};

mod agent_bot;
mod ansi;
mod artifact;
mod caret;
mod chain_of_thought;
mod checkpoint;
mod code_block;
mod code_diff;
mod composer_voice;
mod confirmation;
mod context_usage;
mod dictation;
mod file_tree;
mod live_transcript;
mod matrix_loader;
mod model_selector;
mod motion;
mod plan;
mod questions;
mod reasoning;
mod shimmer;
mod slide;
mod sources;
mod stack_trace;
mod status_spinner;
mod streaming_text;
mod subagent;
mod suggestions;
mod swap_text;
mod terminal;
mod test_results;
mod thinking_states;
mod tinted_text;
mod tool_call;
mod trace;
mod transcript;
mod versions;
mod voice;
mod voice_call;
mod voice_caption;
mod voice_orb;
mod voice_selector;
mod voice_wave;

pub use agent_bot::{AgentBot, BotMood, BotShape};
pub use artifact::{ArtifactCard, ArtifactPanel, ArtifactSplit};
pub use chain_of_thought::{ChainOfThought, ChainStep};
pub use checkpoint::Checkpoint;
pub use code_block::{CodeBlock, FONT_MONO};
pub use code_diff::CodeDiff;
pub use composer_voice::{ComposerVoice, ComposerVoiceMode};
pub use confirmation::{Confirmation, ConfirmationAnswer};
pub use context_usage::{ContextUsage, format_tokens};
pub use dictation::{DictationButton, DictationState};
pub use file_tree::{FileTree, FileTreeNode};
pub use live_transcript::LiveTranscript;
pub(crate) use live_transcript::Progress;
pub use matrix_loader::{MatrixLoader, MatrixPattern};
pub use model_selector::{ModelOption, ModelSelector};
pub use motion::{Appear, follow_end};
pub use plan::{AgentPlan, AgentQueue, AgentTask};
pub use questions::{AgentQuestion, AgentQuestions, QuestionAnswer};
pub use reasoning::Reasoning;
pub use shimmer::Shimmer;
pub use sources::{InlineCitation, Source, Sources};
pub use stack_trace::{StackFrame, StackTrace};
pub use status_spinner::StatusSpinner;
pub use streaming_text::StreamingText;
pub use subagent::Subagent;
pub use suggestions::Suggestions;
pub use terminal::Terminal;
pub use test_results::{TestCase, TestResults, TestSuite};
pub use thinking_states::{ThinkingIndicator, ThinkingStates};
pub use tool_call::{ToolCall, ToolStatus};
pub use trace::{Trace, TraceCollapsible, TraceLine};
pub use transcript::{Transcript, TranscriptLine};
pub use versions::AnswerVersions;
pub use voice::{VoiceLevel, VoiceState};
pub use voice_call::{VoiceCall, VoiceCallBar};
pub use voice_caption::VoiceCaption;
pub use voice_orb::VoiceOrb;
pub use voice_selector::{MicSelector, VoiceOption, VoiceSelector};
pub use voice_wave::{VoiceWave, VoiceWaveKind};

/// Em que pé está um passo do agente.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AgentStatus {
    /// Ainda não começou.
    Pending,
    Running,
    #[default]
    Complete,
    Error,
}

/// Quanto tempo levou, curto: `4s`, `1m 05s`, `2h 03m`.
pub fn format_elapsed(elapsed: Duration) -> SharedString {
    let secs = elapsed.as_secs();
    match (secs / 3600, secs / 60 % 60, secs % 60) {
        (0, 0, s) => format!("{s}s"),
        (0, m, s) => format!("{m}m {s:02}s"),
        (h, m, _) => format!("{h}h {m:02}m"),
    }
    .into()
}

/// O texto completo do tempo, para a frase "Thought for 5 seconds".
fn thought_for(elapsed: Duration) -> SharedString {
    match elapsed.as_secs() {
        0 | 1 => "Thought for a second".into(),
        s if s < 60 => format!("Thought for {s} seconds").into(),
        _ => format!("Thought for {}", format_elapsed(elapsed)).into(),
    }
}

/// Há quanto tempo as animações em loop correm. Um relógio só para todas:
/// duas linhas com brilho andam juntas, e nenhuma recomeça quando outra entra.
fn loop_time(window: &Window, cx: &App) -> Duration {
    thread_local! {
        static EPOCH: Cell<Option<Instant>> = const { Cell::new(None) };
    }
    let now = crate::clock::frozen().unwrap_or_else(|| motion::frame_now(window, cx));
    let epoch = EPOCH.with(|epoch| {
        let at = epoch.get().unwrap_or(now);
        epoch.set(Some(at));
        at
    });
    now.saturating_duration_since(epoch)
}

/// O ponto (0 a 1) de um ciclo de `period`, e pede o próximo quadro. Com
/// movimento reduzido devolve `None`: quem chama desenha o estado parado.
fn loop_phase(period: Duration, window: &mut Window, cx: &App) -> Option<f32> {
    if cx.reduce_motion() {
        return None;
    }
    window.request_animation_frame();
    let period = period.as_secs_f64().max(1e-3);
    Some((loop_time(window, cx).as_secs_f64() / period).fract() as f32)
}

/// Mistura duas cores (`t` de 0 a 1), como o navegador.
fn mix(from: Hsla, to: Hsla, t: f32) -> Hsla {
    crate::theme::lerp_color(from, to, t.clamp(0., 1.))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn elapsed_is_short() {
        let text = |s| format_elapsed(Duration::from_secs(s));
        assert_eq!(text(4), "4s");
        assert_eq!(text(65), "1m 05s");
        assert_eq!(text(7380), "2h 03m");
        assert_eq!(
            thought_for(Duration::from_millis(400)),
            "Thought for a second"
        );
        assert_eq!(thought_for(Duration::from_secs(5)), "Thought for 5 seconds");
        assert_eq!(thought_for(Duration::from_secs(65)), "Thought for 1m 05s");
    }
}
