//! Transcript: o que foi dito, com a hora de cada fala. Com o áudio tocando, as
//! palavras se acendem no tempo dele.
//! **Não existe no coss ui** (extensão, ver [`super`]).

use std::rc::Rc;
use std::time::Duration;

use crate::button::{Button, ButtonSize, ButtonVariant};
use crate::chat_media::format_duration;
use crate::kit::{
    App, ElementId, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _,
    RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled as _, Window, div, px,
};
use crate::style::tabular_nums;
use crate::theme::ActiveTheme;

use super::AiText;
use super::mix;
use super::tinted_text::TintedText;

type OnSeek = Rc<dyn Fn(Duration, &mut Window, &mut App)>;

/// Quantas letras acendem ao mesmo tempo, na ponta do que já foi dito.
const EDGE: f32 = 6.;

/// Uma fala.
#[derive(Clone, Debug)]
pub struct TranscriptLine {
    speaker: SharedString,
    text: SharedString,
    start: Duration,
    end: Duration,
}

impl TranscriptLine {
    pub fn new(
        speaker: impl Into<SharedString>,
        start: Duration,
        end: Duration,
        text: impl Into<SharedString>,
    ) -> Self {
        Self {
            speaker: speaker.into(),
            text: text.into(),
            start,
            end: end.max(start),
        }
    }

    /// Quanto da fala já passou (0 a 1).
    fn progress(&self, at: Duration) -> f32 {
        let total = (self.end - self.start).as_secs_f32();
        let done = at.saturating_sub(self.start).as_secs_f32();
        if total <= 0. {
            return if at >= self.start { 1. } else { 0. };
        }
        (done / total).min(1.)
    }
}

/// O quanto a letra `ix` de `count` já se acendeu.
fn lit(ix: usize, count: usize, progress: f32) -> f32 {
    let front = progress * (count as f32 + EDGE);
    ((front - ix as f32) / EDGE).clamp(0., 1.)
}

/// A conversa escrita.
#[derive(IntoElement)]
pub struct Transcript {
    id: ElementId,
    lines: Vec<TranscriptLine>,
    at: Option<Duration>,
    on_seek: Option<OnSeek>,
}

impl Transcript {
    pub fn new(id: impl Into<ElementId>, lines: impl IntoIterator<Item = TranscriptLine>) -> Self {
        Self {
            id: id.into(),
            lines: lines.into_iter().collect(),
            at: None,
            on_seek: None,
        }
    }

    /// Onde está o áudio. Sem isto, o texto aparece todo aceso.
    pub fn at(mut self, at: Duration) -> Self {
        self.at = Some(at);
        self
    }

    /// Clicar na hora de uma fala leva o áudio até ela.
    pub fn on_seek(mut self, handler: impl Fn(Duration, &mut Window, &mut App) + 'static) -> Self {
        self.on_seek = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Transcript {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let id = self.id;
        let play_from = AiText::current(cx).play_from;
        let (at, on_seek) = (self.at, self.on_seek);
        let rows: Vec<_> = self
            .lines
            .into_iter()
            .enumerate()
            .map(|(ix, line)| {
                let progress = at.map_or(1., |at| line.progress(at));
                // O começo de cada letra, na ordem, para saber a vez dela. Só na fala de
                // agora: as outras têm uma cor só.
                let starts: Vec<usize> = if progress > 0. && progress < 1. {
                    line.text.char_indices().map(|(at, _)| at).collect()
                } else {
                    Vec::new()
                };
                let text = TintedText::new(line.text.clone(), move |byte| {
                    if starts.is_empty() {
                        return Some(mix(theme.muted_foreground, theme.foreground, progress));
                    }
                    let ix = starts.binary_search(&byte).unwrap_or_else(|ix| ix);
                    Some(mix(
                        theme.muted_foreground,
                        theme.foreground,
                        lit(ix, starts.len(), progress),
                    ))
                });
                // O áudio já passou pelo começo dela.
                let said = at.is_none_or(|at| at >= line.start);
                let time = format_duration(line.start);
                let stamp = match &on_seek {
                    Some(on_seek) => {
                        let (on_seek, start) = (on_seek.clone(), line.start);
                        let key = id.clone();
                        let part = format!("seek-{ix}");
                        crate::probe::wrap(
                            Button::new((id.clone(), SharedString::from(part.clone())))
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::Xs)
                                .accessibility_label(play_from(&time))
                                .label(time)
                                .on_click(move |_, window, cx| on_seek(start, window, cx)),
                            move || crate::probe::key(&key, &part),
                            "transcript-seek",
                            Some(if said { 1. } else { 0. }),
                            true,
                        )
                        .into_any_element()
                    }
                    None => time.into_any_element(),
                };
                div()
                    .flex()
                    .items_start()
                    .w_full()
                    .min_w_0()
                    .gap(px(12.))
                    .child(
                        // A hora na altura do nome, que tem uma linha de 24 px.
                        div()
                            .flex()
                            .flex_none()
                            .items_center()
                            .justify_end()
                            .w(px(48.))
                            .h(px(24.))
                            .text_size(px(12.))
                            .text_color(theme.muted_foreground)
                            .font_features(tabular_nums())
                            .child(stamp),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w_0()
                            .child(
                                div()
                                    .line_height(px(24.))
                                    .font_weight(FontWeight::MEDIUM)
                                    .child(line.speaker),
                            )
                            .child(
                                // As letras pintadas uma a uma não têm voz: o leitor de
                                // tela lê daqui.
                                div()
                                    .id((id.clone(), SharedString::from(format!("said-{ix}"))))
                                    .role(Role::Paragraph)
                                    .aria_label(line.text)
                                    .child(text),
                            ),
                    )
            })
            .collect();
        div()
            .id(id)
            .role(Role::List)
            .aria_label(AiText::current(cx).transcript.clone())
            .flex()
            .flex_col()
            .w_full()
            .min_w_0()
            .gap(px(16.))
            .text_size(px(14.))
            .line_height(px(22.))
            .children(rows)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters_light_up_in_order_and_all_of_them() {
        let secs = Duration::from_secs;
        let line = TranscriptLine::new("Ana", secs(2), secs(6), "Hello there");
        assert_eq!(line.progress(secs(1)), 0.);
        assert_eq!(line.progress(secs(4)), 0.5);
        assert_eq!(line.progress(secs(9)), 1.);
        for step in 0..=20 {
            let at = step as f32 / 20.;
            let levels: Vec<f32> = (0..11).map(|ix| lit(ix, 11, at)).collect();
            assert!(levels.windows(2).all(|w| w[0] >= w[1]));
        }
        assert_eq!(lit(0, 11, 0.), 0.);
        assert_eq!(lit(10, 11, 1.), 1.);
        // Uma fala sem duração não divide por zero.
        let instant = TranscriptLine::new("Ana", secs(2), secs(2), "Hi");
        assert_eq!(instant.progress(secs(2)), 1.);
    }
}
