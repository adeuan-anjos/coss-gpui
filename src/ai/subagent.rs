//! Subagent: um agente que outro agente pôs para trabalhar.
//! **Não existe no coss ui** (extensão, ver [`super`]).
//!
//! Uma linha com o nome e a tarefa; aberta, os passos dele (outras peças da
//! família) e o que ele devolveu.

use std::time::Duration;

use crate::icon::IconName;
use crate::kit::{
    AnyElement, App, ElementId, IntoElement, ParentElement, RenderOnce, SharedString, Styled as _,
    Window, div, prelude::FluentBuilder as _,
};
use crate::theme::ActiveTheme;

use super::{AgentStatus, AiText, Trace, TraceCollapsible, TraceLine};

/// O trabalho de um subagente.
#[derive(IntoElement)]
pub struct Subagent {
    id: ElementId,
    name: SharedString,
    status: AgentStatus,
    icon: IconName,
    duration: Option<Duration>,
    result: Option<SharedString>,
    default_open: bool,
    children: Vec<AnyElement>,
}

impl Subagent {
    /// `name` diz quem e o quê: "Explore: find the auth flow".
    pub fn new(id: impl Into<ElementId>, name: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            status: AgentStatus::default(),
            icon: IconName::Bot,
            duration: None,
            result: None,
            default_open: false,
            children: Vec::new(),
        }
    }

    pub fn status(mut self, status: AgentStatus) -> Self {
        self.status = status;
        self
    }

    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = icon;
        self
    }

    /// Quanto levou (ou está levando).
    pub fn duration(mut self, duration: Duration) -> Self {
        self.duration = Some(duration);
        self
    }

    /// O que ele devolveu, depois dos passos.
    pub fn result(mut self, result: impl Into<SharedString>) -> Self {
        self.result = Some(result.into());
        self
    }

    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }
}

/// Os passos: [`super::ToolCall`], [`super::Reasoning`], outra [`Subagent`].
impl ParentElement for Subagent {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Subagent {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let foreground = cx.theme().foreground;
        let line = TraceLine::new((self.id.clone(), "line"), self.name)
            .icon(self.icon)
            .status(self.status)
            .when_some(self.duration, |this, duration| {
                this.description((AiText::current(cx).elapsed)(duration))
            });
        TraceCollapsible::new(self.id, line)
            .default_open(self.default_open)
            .when(!self.children.is_empty(), |this| {
                this.child(Trace::new().children(self.children))
            })
            .when_some(self.result, |this, result| {
                this.child(
                    div()
                        .w_full()
                        .min_w_0()
                        .text_color(foreground)
                        .child(result),
                )
            })
    }
}
