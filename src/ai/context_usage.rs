//! ContextUsage: quanto da janela de contexto a conversa já usou.
//! **Não existe no coss ui** (extensão, ver [`super`]).
//!
//! Um anel com a porcentagem, que muda de cor perto do fim. Ao apontar, a conta
//! por tipo e o custo.

use std::rc::Rc;

use crate::button::{Button, ButtonSize, ButtonVariant};
use crate::frame::{FrameDescription, FrameTitle};
use crate::kit::{
    App, ElementId, Hsla, IntoElement, ParentElement as _, RenderOnce, SharedString, Styled as _,
    Window, canvas, div, prelude::FluentBuilder as _, px,
};
use crate::popover::Popover;
use crate::progress::{Progress, format_percentage, percentage};
use crate::separator::Separator;
use crate::style::tabular_nums;
use crate::theme::{ActiveTheme, Theme, with_alpha};

use super::AiText;
use super::status_spinner::paint_arc;

const RING: f32 = 16.;
const STROKE: f32 = 2.5;

/// Uma contagem curta: `950`, `12.4k`, `1.2M`.
pub fn format_tokens(tokens: u64) -> SharedString {
    let short = |value: f64, unit: &str| {
        let text = format!("{value:.1}");
        format!("{}{unit}", text.trim_end_matches('0').trim_end_matches('.'))
    };
    match tokens {
        0..1_000 => tokens.to_string(),
        // 999.950 em diante já se escreve em milhões, não "1000k".
        1_000..999_950 => short(tokens as f64 / 1e3, "k"),
        _ => short(tokens as f64 / 1e6, "M"),
    }
    .into()
}

/// O uso do contexto.
#[derive(IntoElement)]
pub struct ContextUsage {
    id: ElementId,
    used: u64,
    limit: u64,
    rows: Rc<Vec<(SharedString, u64)>>,
    footer: Option<(SharedString, SharedString)>,
    show_label: bool,
    default_open: bool,
}

impl ContextUsage {
    pub fn new(id: impl Into<ElementId>, used: u64, limit: u64) -> Self {
        Self {
            id: id.into(),
            used,
            limit,
            rows: Rc::default(),
            footer: None,
            show_label: true,
            default_open: false,
        }
    }

    /// Uma linha da conta: entrada, saída, raciocínio, cache.
    pub fn row(mut self, label: impl Into<SharedString>, tokens: u64) -> Self {
        Rc::make_mut(&mut self.rows).push((label.into(), tokens));
        self
    }

    /// Uma linha separada no fim (o custo, já em texto).
    pub fn footer(
        mut self,
        label: impl Into<SharedString>,
        value: impl Into<SharedString>,
    ) -> Self {
        self.footer = Some((label.into(), value.into()));
        self
    }

    /// Mostra a porcentagem ao lado do anel (padrão: sim).
    pub fn show_label(mut self, show: bool) -> Self {
        self.show_label = show;
        self
    }

    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }
}

/// A cor do anel: aviso a partir de 80%, erro a partir de 95%.
fn tone(percent: f32, theme: &Theme) -> Hsla {
    if percent >= 95. {
        theme.destructive
    } else if percent >= 80. {
        theme.warning
    } else {
        theme.foreground
    }
}

fn ring(percent: f32, color: Hsla, track: Hsla) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let radius = (bounds.size.width - px(STROKE)) / 2.;
            let mut arc = |sweep: f32, color: Hsla| {
                // Começa no alto.
                paint_arc(
                    bounds.center(),
                    radius,
                    -0.25,
                    sweep,
                    px(STROKE),
                    color,
                    window,
                );
            };
            arc(1., track);
            arc(percent / 100., color);
        },
    )
    .flex_none()
    .size(px(RING))
}

fn line(label: SharedString, value: SharedString) -> impl IntoElement {
    div()
        .flex()
        .justify_between()
        .gap(px(12.))
        .child(FrameDescription::new(label))
        .child(div().font_features(tabular_nums()).child(value))
}

impl RenderOnce for ContextUsage {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let percent =
            percentage(Some(self.used as f32), 0., self.limit.max(1) as f32).unwrap_or_default();
        let text = format_percentage(percent);
        let words = AiText::current(cx);
        let (tokens, used) = (words.tokens, words.context_used.clone());
        let trigger = Button::new((self.id.clone(), "trigger"))
            .variant(ButtonVariant::Ghost)
            .size(if self.show_label {
                ButtonSize::Sm
            } else {
                ButtonSize::IconSm
            })
            .accessibility_label((words.context_summary)(&text))
            .child(ring(
                percent,
                tone(percent, &theme),
                with_alpha(theme.foreground, 0.16),
            ))
            .when(self.show_label, |this| this.label(text.clone()));
        let total = SharedString::from(format!("{} / {}", tokens(self.used), tokens(self.limit)));
        let (rows, footer) = (self.rows, self.footer);
        let progress = ElementId::from((self.id.clone(), "progress"));
        Popover::new(self.id, trigger)
            .open_on_hover(true)
            .open_on_focus_visible(true)
            .default_open(self.default_open)
            .width(240.)
            .padding(12.)
            .content(move |_, _, _| {
                div()
                    .flex()
                    .flex_col()
                    .w_full()
                    .gap(px(10.))
                    .text_size(px(14.))
                    .line_height(px(20.))
                    .child(
                        div()
                            .flex()
                            .justify_between()
                            .gap(px(12.))
                            .child(FrameTitle::new(text.clone()))
                            .child(
                                div()
                                    .font_features(tabular_nums())
                                    .child(FrameDescription::new(total.clone())),
                            ),
                    )
                    .child(
                        Progress::new(Some(percent))
                            .id(progress.clone())
                            .accessibility_label(used.clone()),
                    )
                    .when(!rows.is_empty(), |this| {
                        this.child(
                            div().flex().flex_col().gap(px(4.)).children(
                                rows.iter()
                                    .map(|(label, value)| line(label.clone(), tokens(*value))),
                            ),
                        )
                    })
                    .when_some(footer.clone(), |this, (label, value)| {
                        this.child(Separator::horizontal())
                            .child(line(label, value))
                    })
            })
    }
}

#[cfg(test)]
mod tests {
    use super::format_tokens;

    #[test]
    fn tokens_are_short() {
        for (tokens, text) in [
            (0, "0"),
            (950, "950"),
            (1_000, "1k"),
            (12_449, "12.4k"),
            (200_000, "200k"),
            (999_949, "999.9k"),
            (999_950, "1M"),
            (1_250_000, "1.2M"),
        ] {
            assert_eq!(format_tokens(tokens), text);
        }
    }
}
