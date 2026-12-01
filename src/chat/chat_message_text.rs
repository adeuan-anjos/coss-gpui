//! ChatMessageText — `apps/ui/registry/default/chat/chat-message-text.tsx` do
//! coss ui.
//!
//! `m-0 whitespace-pre-wrap break-words text-sm leading-[1.55]`. O texto é
//! dividido por `/(@[\p{L}\p{N}_.-]+)/u`; um pedaço vira menção
//! (`font-medium`) quando o anterior termina em espaço (ou é vazio) e o nome,
//! com ou sem a pontuação final `.`/`-`, está em `mentions`.

use std::ops::Range;

use crate::kit::{
    App, FontWeight, HighlightStyle, IntoElement, ParentElement, RenderOnce, SharedString, Styled,
    StyledText, Window, div, px,
};

use super::{MESSAGE_LINE_HEIGHT, chrome_baseline_shift};

/// ChatMessageText.
#[derive(IntoElement)]
pub struct ChatMessageText {
    text: SharedString,
    mentions: Vec<SharedString>,
}

impl ChatMessageText {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            mentions: Vec::new(),
        }
    }

    /// `mentions`: os nomes (sem `@`) que podem ser destacados.
    pub fn mentions(mut self, names: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.mentions = names.into_iter().map(Into::into).collect();
        self
    }
}

fn is_handle_char(c: char) -> bool {
    c.is_alphanumeric() || matches!(c, '_' | '.' | '-')
}

/// Faixas (em bytes) das menções, como o `split` + filtro do original.
pub(crate) fn mention_ranges(text: &str, mentions: &[SharedString]) -> Vec<Range<usize>> {
    let mut ranges = Vec::new();
    if mentions.is_empty() {
        return ranges;
    }
    let is_name = |token: &str| {
        token
            .strip_prefix('@')
            .is_some_and(|handle| mentions.iter().any(|name| name.as_ref() == handle))
    };
    // Início do pedaço de texto comum que vem antes de cada `@…`.
    let mut plain_start = 0;
    let mut chars = text.char_indices().peekable();
    while let Some((start, ch)) = chars.next() {
        if ch != '@' {
            continue;
        }
        let mut end = start + 1;
        while let Some(&(ix, c)) = chars.peek() {
            if !is_handle_char(c) {
                break;
            }
            end = ix + c.len_utf8();
            chars.next();
        }
        if end == start + 1 {
            // `@` sozinho não casa com a expressão: segue como texto.
            continue;
        }
        let previous = &text[plain_start..start];
        let boundary = previous.is_empty() || previous.ends_with(char::is_whitespace);
        let part = &text[start..end];
        if boundary {
            let mention = if is_name(part) {
                part
            } else {
                part.trim_end_matches(['.', '-'])
            };
            if is_name(mention) {
                ranges.push(start..start + mention.len());
            }
        }
        plain_start = end;
    }
    ranges
}

impl RenderOnce for ChatMessageText {
    fn render(self, window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let shift = chrome_baseline_shift(window, 14., MESSAGE_LINE_HEIGHT);
        let highlights = mention_ranges(&self.text, &self.mentions)
            .into_iter()
            .map(|range| {
                (
                    range,
                    HighlightStyle {
                        font_weight: Some(FontWeight::MEDIUM),
                        ..Default::default()
                    },
                )
            })
            .collect::<Vec<_>>();
        div()
            .min_w_0()
            .text_size(px(14.))
            .line_height(px(MESSAGE_LINE_HEIGHT))
            // A linha de base onde o Chrome a põe (`chrome_baseline_shift`).
            .child(
                div()
                    .relative()
                    .top(px(-shift))
                    .child(StyledText::new(self.text).with_highlights(highlights)),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::mention_ranges;
    use crate::kit::SharedString;

    fn names() -> Vec<SharedString> {
        vec!["Maya".into(), "Jordan".into(), "Alex".into()]
    }

    #[test]
    fn mentions_need_a_boundary_and_a_known_name() {
        let text = "Looks great, @Maya. The empty state";
        assert_eq!(mention_ranges(text, &names()), vec![13..18]);
        assert!(mention_ranges("mail@Maya", &names()).is_empty());
        assert!(mention_ranges("@Sam hi", &names()).is_empty());
        assert_eq!(mention_ranges("@Alex", &names()), vec![0..5]);
    }

    #[test]
    fn adjacent_mentions_follow_the_split() {
        // `"@Maya@Alex".split(...)` = ["", "@Maya", "", "@Alex", ""]: o
        // pedaço vazio antes de `@Alex` conta como limite.
        assert_eq!(mention_ranges("@Maya@Alex", &names()), vec![0..5, 5..10]);
    }
}
