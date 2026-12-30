//! ChainOfThought: os passos do raciocínio, ligados por uma linha.
//! **Não existe no coss ui** (extensão, ver [`super`]).
//!
//! Diferente do [`super::Reasoning`], que mostra o texto do modelo, aqui cada
//! passo tem ícone, título, detalhe e o que quiser embaixo (os sites que leu,
//! uma imagem). A linha vertical liga um passo ao seguinte.

use crate::badge::{Badge, BadgeVariant};
use crate::icon::IconName;
use crate::kit::{
    AnyElement, App, ElementId, IntoElement, ParentElement, RenderOnce, SharedString, Styled as _,
    Window, div, prelude::FluentBuilder as _, px,
};
use crate::separator::Separator;
use crate::theme::{ActiveTheme, Theme, with_alpha};

use super::trace::leading;
use super::{AgentStatus, AiText, Shimmer, TraceCollapsible, TraceLine};

/// Um passo.
pub struct ChainStep {
    title: SharedString,
    description: Option<SharedString>,
    icon: Option<IconName>,
    status: AgentStatus,
    results: Vec<SharedString>,
    children: Vec<AnyElement>,
}

impl ChainStep {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            description: None,
            icon: None,
            status: AgentStatus::default(),
            results: Vec::new(),
            children: Vec::new(),
        }
    }

    pub fn description(mut self, text: impl Into<SharedString>) -> Self {
        self.description = Some(text.into());
        self
    }

    /// Um ícone no lugar do estado.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn status(mut self, status: AgentStatus) -> Self {
        self.status = status;
        self
    }

    /// O que a busca achou, em etiquetas.
    pub fn results(mut self, results: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.results = results.into_iter().map(Into::into).collect();
        self
    }
}

impl ParentElement for ChainStep {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

/// A sequência de passos, com um resumo que a abre.
#[derive(IntoElement)]
pub struct ChainOfThought {
    id: ElementId,
    title: Option<SharedString>,
    icon: IconName,
    default_open: bool,
    steps: Vec<ChainStep>,
}

impl ChainOfThought {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            title: None,
            icon: IconName::Brain,
            default_open: false,
            steps: Vec::new(),
        }
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = icon;
        self
    }

    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    pub fn step(mut self, step: ChainStep) -> Self {
        self.steps.push(step);
        self
    }

    pub fn steps(mut self, steps: impl IntoIterator<Item = ChainStep>) -> Self {
        self.steps.extend(steps);
        self
    }
}

fn step_row(id: ElementId, step: ChainStep, last: bool, theme: &Theme) -> AnyElement {
    let running = step.status == AgentStatus::Running;
    let color = match step.status {
        AgentStatus::Running => theme.muted_foreground,
        AgentStatus::Complete => theme.foreground,
        AgentStatus::Pending => with_alpha(theme.muted_foreground, 0.64),
        AgentStatus::Error => theme.destructive_foreground,
    };
    let results = step.results.into_iter().enumerate().map(|(ix, text)| {
        Badge::new((id.clone(), format!("result-{ix}")))
            .variant(BadgeVariant::Secondary)
            .label(text)
    });
    let results: Vec<_> = results.collect();
    div()
        .flex()
        .w_full()
        .min_w_0()
        .gap(px(8.))
        .child(
            div()
                .flex()
                .flex_none()
                .flex_col()
                .items_center()
                .gap(px(4.))
                .w(px(16.))
                // O ícone de 16 px no meio da linha de 20 px.
                .pt(px(2.))
                .children(leading(&id, step.icon, Some(step.status), color))
                .when(!last, |this| this.child(Separator::vertical().flex_1())),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .gap(px(6.))
                .when(!last, |this| this.pb(px(14.)))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .min_w_0()
                        .text_size(px(14.))
                        .line_height(px(20.))
                        .child(
                            div()
                                .min_w_0()
                                .child(Shimmer::new(step.title).active(running).color(color)),
                        )
                        .when_some(step.description, |this, text| {
                            this.child(
                                div()
                                    .text_size(px(12.))
                                    .line_height(px(18.))
                                    .text_color(theme.muted_foreground)
                                    .child(text),
                            )
                        }),
                )
                .when(!results.is_empty(), |this| {
                    this.child(div().flex().flex_wrap().gap(px(6.)).children(results))
                })
                .children(step.children),
        )
        .into_any_element()
}

impl RenderOnce for ChainOfThought {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let running = self
            .steps
            .iter()
            .any(|step| step.status == AgentStatus::Running);
        let title = self
            .title
            .unwrap_or_else(|| AiText::current(cx).chain_of_thought.clone());
        let line = TraceLine::new((self.id.clone(), "line"), title)
            .icon(self.icon)
            .status(if running {
                AgentStatus::Running
            } else {
                AgentStatus::Complete
            });
        let count = self.steps.len();
        let id = self.id.clone();
        let steps = self.steps;
        // Os passos têm a própria linha: o recuo da `TraceCollapsible` daria
        // duas.
        TraceCollapsible::new(self.id, line)
            .default_open(self.default_open)
            .flush(true)
            .lazy(move |_, _| {
                let steps = steps.into_iter().enumerate().map(|(ix, step)| {
                    let id = ElementId::from((id.clone(), format!("step-{ix}")));
                    step_row(id, step, ix + 1 == count, &theme)
                });
                div().flex().flex_col().w_full().min_w_0().children(steps)
            })
    }
}
