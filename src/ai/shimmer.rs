//! Shimmer: um brilho que corre pelo texto enquanto o agente trabalha.
//! **Não existe no coss ui** (extensão, ver [`super`]).
//!
//! O texto fica na cor apagada e uma faixa mais forte passa por ele da
//! esquerda para a direita. A faixa vai para a cor do texto, nunca para a do
//! fundo: nenhuma letra some no meio do caminho. Só a cor muda, então o texto
//! não treme nem quebra em outro lugar ([`super::tinted_text`]).

use std::time::Duration;

use crate::kit::{App, Hsla, IntoElement, RenderOnce, SharedString, Window};
use crate::theme::ActiveTheme;

use super::tinted_text::TintedText;

/// Uma passada do brilho.
const PERIOD: Duration = Duration::from_millis(2000);
/// Metade da faixa, em letras.
const SPREAD: f32 = 7.;

/// Texto com brilho. Herda fonte, tamanho e linha de quem está em volta.
#[derive(IntoElement)]
pub struct Shimmer {
    text: SharedString,
    active: bool,
    duration: Duration,
    spread: f32,
    color: Option<Hsla>,
    highlight: Option<Hsla>,
}

impl Shimmer {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            active: true,
            duration: PERIOD,
            spread: SPREAD,
            color: None,
            highlight: None,
        }
    }

    /// Desligado, é o texto comum, no mesmo lugar (padrão: ligado).
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    /// Tempo de uma passada (padrão: 2 s).
    pub fn duration(mut self, duration: Duration) -> Self {
        self.duration = duration;
        self
    }

    /// Metade da largura da faixa, em letras (padrão: 7).
    pub fn spread(mut self, spread: f32) -> Self {
        self.spread = spread.max(1.);
        self
    }

    /// A cor de repouso (padrão: `--muted-foreground`).
    pub fn color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }

    /// A cor da faixa (padrão: `--foreground`).
    pub fn highlight(mut self, color: Hsla) -> Self {
        self.highlight = Some(color);
        self
    }
}

/// A força do brilho (0 a 1) em cada byte em que começa uma letra, com a faixa
/// em `phase` (0 a 1): começa antes da primeira letra e termina depois da última.
fn levels(text: &str, phase: f32, spread: f32) -> Vec<f32> {
    let count = text.chars().count() as f32;
    let center = phase * (count + 2. * spread) - spread;
    let mut out = vec![0.; text.len()];
    for (ix, (start, _)) in text.char_indices().enumerate() {
        let distance = ((ix as f32 + 0.5 - center) / spread).abs().min(1.);
        out[start] = 0.5 + 0.5 * (distance * std::f32::consts::PI).cos();
    }
    out
}

impl RenderOnce for Shimmer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let base = self.color.unwrap_or(theme.muted_foreground);
        let highlight = self.highlight.unwrap_or(theme.foreground);
        let phase = (self.active && !self.text.is_empty())
            .then(|| super::loop_phase(self.duration, window, cx))
            .flatten();
        let levels = phase.map(|phase| levels(&self.text, phase, self.spread));
        TintedText::new(self.text, move |ix| {
            let level = levels.as_ref().and_then(|levels| levels.get(ix));
            Some(match level {
                Some(level) if *level > 0. => super::mix(base, highlight, *level),
                _ => base,
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::levels;

    #[test]
    fn the_band_crosses_the_text_and_rests_at_the_ends() {
        let text = "Lendo código…";
        // No começo do ciclo a faixa ainda está fora: a volta não dá salto.
        for phase in [0., 1.] {
            assert!(levels(text, phase, 5.).iter().all(|level| *level < 0.05));
        }
        let middle = levels(text, 0.5, 5.);
        assert_eq!(middle.len(), text.len());
        assert!(middle.iter().any(|level| *level > 0.95));
        // A 240 quadros por segundo, nenhuma letra muda de tom de uma vez.
        let steps = 480;
        for step in 1..steps {
            let at = |step: usize| levels(text, step as f32 / steps as f32, 7.);
            let jump = at(step)
                .iter()
                .zip(at(step - 1))
                .map(|(a, b)| (a - b).abs())
                .fold(0., f32::max);
            assert!(jump < 0.02, "{jump}");
        }
        assert!(levels("", 0.5, 5.).is_empty());
    }
}
