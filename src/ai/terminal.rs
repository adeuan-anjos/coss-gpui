//! Terminal: um comando que o agente roda, com a saída enquanto ela chega.
//! **Não existe no coss ui** (extensão, ver [`super`]).
//!
//! É um [`CodeBlock`] com o comando no título, o estado no fim dele e a saída
//! embaixo. As cores que o programa escreveu viram as do tema, e a área
//! acompanha o fim, a menos que a pessoa tenha rolado para cima.

use crate::badge::{Badge, BadgeVariant};
use crate::icon::{Icon, IconName};
use crate::kit::{
    App, ElementId, Hsla, IntoElement, ParentElement as _, RenderOnce, ScrollHandle, SharedString,
    Styled as _, Window, div, prelude::FluentBuilder as _, px,
};
use crate::theme::ActiveTheme;
use std::ops::Range;

use super::ansi::Output;
use super::code_block::{CodeBlock, FONT_MONO, mono};
use super::matches::Matches;
use super::{AgentStatus, AiText, StatusSpinner};

/// Um comando e a saída dele.
#[derive(IntoElement)]
pub struct Terminal {
    id: ElementId,
    command: SharedString,
    output: SharedString,
    running: bool,
    exit_code: Option<i32>,
    max_height: f32,
    font_family: SharedString,
    surface: Option<Hsla>,
    matches: Matches,
}

impl Terminal {
    pub fn new(id: impl Into<ElementId>, command: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            command: command.into(),
            output: SharedString::default(),
            running: false,
            exit_code: None,
            max_height: 220.,
            font_family: FONT_MONO.into(),
            surface: None,
            matches: Matches::default(),
        }
    }

    /// O que aparece de uma saída, sem os códigos de cor: é nele que uma busca procura.
    pub fn visible_text(output: impl Into<SharedString>, cx: &App) -> SharedString {
        let mut read = Output::default();
        read.feed(&output.into(), cx.theme());
        read.text().clone()
    }

    /// Os trechos achados por uma busca, em bytes do que aparece
    /// ([`Self::visible_text`]), como no [`CodeBlock::matches`].
    pub fn matches(
        mut self,
        ranges: impl IntoIterator<Item = Range<usize>>,
        current: Option<usize>,
    ) -> Self {
        self.matches = Matches::new(ranges, current);
        self
    }

    /// Tudo o que o programa escreveu até agora, com os códigos de cor.
    pub fn output(mut self, output: impl Into<SharedString>) -> Self {
        self.output = output.into();
        self
    }

    pub fn running(mut self, running: bool) -> Self {
        self.running = running;
        self
    }

    /// O código de saída: 0 é ✓; outro aparece escrito, em vermelho.
    pub fn exit_code(mut self, code: i32) -> Self {
        self.exit_code = Some(code);
        self
    }

    /// A altura da saída até começar a rolar (padrão: 220 px).
    pub fn max_height(mut self, height: f32) -> Self {
        self.max_height = height;
        self
    }

    pub fn font_family(mut self, family: impl Into<SharedString>) -> Self {
        self.font_family = family.into();
        self
    }

    /// A cor atrás do bloco ([`CodeBlock::surface`]).
    pub fn surface(mut self, color: Hsla) -> Self {
        self.surface = Some(color);
        self
    }
}

impl RenderOnce for Terminal {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let state = window.use_keyed_state((self.id.clone(), "output"), cx, |_, _| {
            (Output::default(), ScrollHandle::default())
        });
        let (output, colors, scroll) = state.update(cx, |(output, scroll), _| {
            output.feed(&self.output, &theme);
            (output.text().clone(), output.runs().clone(), scroll.clone())
        });
        let failed = self.exit_code.filter(|code| *code != 0 && !self.running);
        let status = if self.running {
            Some(AgentStatus::Running)
        } else {
            self.exit_code.map(|code| match code {
                0 => AgentStatus::Complete,
                _ => AgentStatus::Error,
            })
        };
        let title = div()
            .flex()
            .items_center()
            .gap(px(8.))
            .min_w_0()
            .child(Icon::new(IconName::Terminal).size(14.))
            .child(
                mono(div(), self.font_family.clone())
                    .min_w_0()
                    .truncate()
                    .text_color(theme.foreground)
                    .child(self.command),
            );
        CodeBlock::new(self.id.clone(), output)
            .title(title)
            .shared_highlights(colors)
            .shared_matches(self.matches)
            .max_height(self.max_height)
            .font_family(self.font_family)
            .follow(&scroll, self.running)
            .when_some(self.surface, |this, color| this.surface(color))
            .when_some(failed, |this, code| {
                this.title_end(
                    Badge::new((self.id.clone(), "exit"))
                        .variant(BadgeVariant::Error)
                        .label((AiText::current(cx).terminal_exit)(code)),
                )
            })
            .when_some(status, |this, status| {
                let words = AiText::current(cx);
                this.title_end(
                    StatusSpinner::new((self.id.clone(), "status"), status)
                        .size(14.)
                        .accessibility_label(match status {
                            AgentStatus::Running => words.terminal_running.clone(),
                            AgentStatus::Error => words.terminal_failed.clone(),
                            _ => words.terminal_finished.clone(),
                        }),
                )
            })
    }
}
