//! ToolCall: uma ferramenta que o agente chamou, do pedido ao resultado.
//! **Não existe no coss ui** (extensão, ver [`super`]).
//!
//! Por padrão é uma linha do [`super::Trace`], para ficar entre os outros
//! passos. Com [`ToolCall::card`], é um cartão com o estado escrito, para a
//! chamada que merece destaque. Os dois abrem os mesmos blocos: o que entrou, o
//! que saiu ou o erro.

use std::time::Duration;

use crate::badge::{Badge, BadgeVariant};
use crate::collapsible::Collapsible;
use crate::frame::{PANEL_RADIUS, panel_surface};
use crate::icon::IconName;
use crate::kit::{
    AnyElement, App, ElementId, FontWeight, IntoElement, ParentElement, RenderOnce, SharedString,
    Styled as _, Window, div, prelude::FluentBuilder as _, px,
};
use crate::style::focus_ring;
use crate::theme::ActiveTheme;

use super::trace::{Body, Row, chevron, leading};
use super::{AgentStatus, AiText, CodeBlock, Shimmer, TraceCollapsible, TraceLine};

/// Em que ponto está a chamada.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToolStatus {
    /// O modelo ainda escreve o pedido.
    Pending,
    Running,
    /// Espera a pessoa deixar (ver [`super::Confirmation`]).
    AwaitingApproval,
    #[default]
    Complete,
    /// A pessoa não deixou.
    Denied,
    Error,
}

impl ToolStatus {
    /// O nome do estado.
    pub fn label(self, cx: &App) -> SharedString {
        (AiText::current(cx).tool_status)(self)
    }

    fn agent(self) -> AgentStatus {
        match self {
            Self::Pending => AgentStatus::Pending,
            Self::Running => AgentStatus::Running,
            // O ícone e o texto dizem o que houve; apagada, a linha que espera
            // a pessoa passaria despercebida.
            Self::AwaitingApproval | Self::Denied | Self::Complete => AgentStatus::Complete,
            Self::Error => AgentStatus::Error,
        }
    }

    /// O ícone dos estados que o giro não sabe mostrar.
    fn icon(self) -> Option<IconName> {
        match self {
            Self::AwaitingApproval => Some(IconName::Clock),
            Self::Denied => Some(IconName::Ban),
            _ => None,
        }
    }

    fn badge(self) -> BadgeVariant {
        match self {
            Self::Pending => BadgeVariant::Outline,
            Self::Running => BadgeVariant::Info,
            Self::AwaitingApproval => BadgeVariant::Warning,
            Self::Complete => BadgeVariant::Success,
            Self::Denied => BadgeVariant::Secondary,
            Self::Error => BadgeVariant::Error,
        }
    }
}

/// Uma chamada de ferramenta.
#[derive(IntoElement)]
pub struct ToolCall {
    id: ElementId,
    title: SharedString,
    status: ToolStatus,
    icon: Option<IconName>,
    input: Option<SharedString>,
    output: Option<SharedString>,
    error: Option<SharedString>,
    duration: Option<Duration>,
    default_open: bool,
    card: bool,
    children: Vec<AnyElement>,
}

impl ToolCall {
    /// `title` é o que a pessoa lê: "Read src/main.rs", não `read_file`.
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            status: ToolStatus::default(),
            icon: None,
            input: None,
            output: None,
            error: None,
            duration: None,
            default_open: false,
            card: false,
            children: Vec::new(),
        }
    }

    pub fn status(mut self, status: ToolStatus) -> Self {
        self.status = status;
        self
    }

    /// Um ícone no lugar do giro que vira ✓.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Os parâmetros, já em texto (JSON formatado).
    pub fn input(mut self, input: impl Into<SharedString>) -> Self {
        self.input = Some(input.into());
        self
    }

    /// O resultado em texto. Um resultado com desenho próprio entra por
    /// `child`.
    pub fn output(mut self, output: impl Into<SharedString>) -> Self {
        self.output = Some(output.into());
        self
    }

    pub fn error(mut self, error: impl Into<SharedString>) -> Self {
        self.error = Some(error.into());
        self
    }

    /// Quanto levou.
    pub fn duration(mut self, duration: Duration) -> Self {
        self.duration = Some(duration);
        self
    }

    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// Um cartão com o estado escrito, em vez de uma linha.
    pub fn card(mut self, card: bool) -> Self {
        self.card = card;
        self
    }
}

impl ParentElement for ToolCall {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

/// Um bloco com o nome dele em cima.
fn section(label: SharedString, block: CodeBlock) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .w_full()
        .min_w_0()
        .gap(px(6.))
        .child(
            div()
                .text_size(px(12.))
                .line_height(px(16.))
                .font_weight(FontWeight::MEDIUM)
                .child(label),
        )
        .child(block)
        .into_any_element()
}

impl RenderOnce for ToolCall {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let id = self.id.clone();
        let (input, output, error, children) = (self.input, self.output, self.error, self.children);
        let has_body =
            input.is_some() || output.is_some() || error.is_some() || !children.is_empty();
        let body: Option<Body> = has_body.then(|| -> Body {
            let id = id.clone();
            Box::new(move |_, cx| {
                let words = AiText::current(cx);
                let block = |part: &'static str, text| CodeBlock::new((id.clone(), part), text);
                let mut body: Vec<AnyElement> = Vec::new();
                body.extend(input.map(|text| {
                    section(words.tool_input.clone(), block("input", text).wrap(true))
                }));
                body.extend(output.map(|text| {
                    section(words.tool_output.clone(), block("output", text).wrap(true))
                }));
                body.extend(error.map(|text| {
                    section(
                        words.tool_error.clone(),
                        block("error", text).wrap(true).destructive(true),
                    )
                }));
                body.extend(children);
                body
            })
        });

        let status = self.status;
        let icon = self.icon.or(status.icon());
        let elapsed = self.duration.map(AiText::current(cx).elapsed);
        if !self.card {
            // O giro e a cor já dizem o estado; escrito, só o que eles não
            // dizem.
            let detail = match status {
                ToolStatus::AwaitingApproval | ToolStatus::Denied => Some(status.label(cx)),
                _ => elapsed,
            };
            let line = TraceLine::new((id.clone(), "line"), self.title)
                .status(status.agent())
                .when_some(icon, |this, icon| this.icon(icon))
                .when_some(detail, |this, detail| this.description(detail));
            return TraceCollapsible::new(id, line)
                .default_open(self.default_open)
                .body(body)
                .into_any_element();
        }

        let title = self.title;
        let state = status.label(cx);
        let head = move |id: &ElementId| {
            let running = status == ToolStatus::Running;
            div()
                .flex()
                .flex_1()
                .min_w_0()
                .items_center()
                .gap(px(8.))
                .children(leading(
                    id,
                    Some(icon.unwrap_or(IconName::Wrench)),
                    None,
                    theme.muted_foreground,
                ))
                .child(
                    div()
                        .min_w_0()
                        .truncate()
                        .font_weight(FontWeight::MEDIUM)
                        .child(Shimmer::new(title).active(running).color(if running {
                            theme.muted_foreground
                        } else {
                            theme.foreground
                        })),
                )
                .child(
                    Badge::new((id.clone(), "status"))
                        .variant(status.badge())
                        .label(state),
                )
                .when_some(elapsed, |this, elapsed| {
                    this.child(
                        div()
                            .flex_none()
                            .text_color(theme.muted_foreground)
                            .child(elapsed),
                    )
                })
        };
        let card = panel_surface(div(), &theme, PANEL_RADIUS)
            .w_full()
            .min_w_0()
            .text_size(px(14.))
            .line_height(px(20.))
            .text_color(theme.foreground);
        let Some(body) = body else {
            return card
                .flex()
                .items_center()
                .px(px(12.))
                .py(px(10.))
                .child(head(&id))
                .into_any_element();
        };
        card.child(
            Collapsible::new(id.clone())
                .default_open(self.default_open)
                .w_full()
                .content(move |state, window, cx| {
                    let open = state.is_open();
                    let row = Row::of(&id, open, window, cx);
                    let arrow = chevron(&row, open, theme.muted_foreground, window, cx);
                    let body = if state.is_mounted() {
                        body(window, cx)
                    } else {
                        Vec::new()
                    };
                    div()
                        .flex()
                        .flex_col()
                        .w_full()
                        .child(
                            state
                                .trigger("trigger")
                                .relative()
                                .flex()
                                .items_center()
                                .gap(px(8.))
                                .w_full()
                                .px(px(12.))
                                .py(px(10.))
                                .rounded(px(PANEL_RADIUS - 1.))
                                .cursor_pointer()
                                .focus_visible_ring(focus_ring(&theme))
                                .children(crate::probe::here_interactive(
                                    || crate::probe::key(&id, "trigger"),
                                    "tool-trigger",
                                    crate::probe::square(),
                                    Some(if open { 1. } else { 0. }),
                                ))
                                .child(head(&id))
                                .child(arrow),
                        )
                        .child(
                            state.panel().child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .w_full()
                                    .gap(px(12.))
                                    .px(px(12.))
                                    .pb(px(12.))
                                    .text_color(theme.muted_foreground)
                                    .children(body),
                            ),
                        )
                }),
        )
        .into_any_element()
    }
}
