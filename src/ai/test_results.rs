//! TestResults: os testes que o agente rodou.
//! **Não existe no coss ui** (extensão, ver [`super`]).
//!
//! O resumo em cima, um grupo por conjunto. O conjunto com falha já nasce
//! aberto, e a falha mostra a mensagem.

use std::time::Duration;

use crate::badge::{Badge, BadgeVariant};
use crate::icon::IconName;
use crate::kit::{
    App, ElementId, IntoElement, ParentElement as _, RenderOnce, SharedString, Window,
    prelude::FluentBuilder as _,
};

use super::{AgentStatus, AiText, CodeBlock, Trace, TraceCollapsible, TraceLine};

/// Um teste. `Pending` é o que foi pulado.
#[derive(Clone, Debug)]
pub struct TestCase {
    name: SharedString,
    status: AgentStatus,
    duration: Option<Duration>,
    error: Option<SharedString>,
}

impl TestCase {
    pub fn new(name: impl Into<SharedString>, status: AgentStatus) -> Self {
        Self {
            name: name.into(),
            status,
            duration: None,
            error: None,
        }
    }

    pub fn duration(mut self, duration: Duration) -> Self {
        self.duration = Some(duration);
        self
    }

    /// A mensagem da falha.
    pub fn error(mut self, error: impl Into<SharedString>) -> Self {
        self.error = Some(error.into());
        self
    }
}

/// Um conjunto de testes (um arquivo).
#[derive(Clone, Debug)]
pub struct TestSuite {
    name: SharedString,
    cases: Vec<TestCase>,
}

impl TestSuite {
    pub fn new(name: impl Into<SharedString>, cases: impl IntoIterator<Item = TestCase>) -> Self {
        Self {
            name: name.into(),
            cases: cases.into_iter().collect(),
        }
    }

    fn count(&self, status: AgentStatus) -> usize {
        self.cases.iter().filter(|c| c.status == status).count()
    }

    fn status(&self) -> AgentStatus {
        if self.count(AgentStatus::Error) > 0 {
            AgentStatus::Error
        } else if self.count(AgentStatus::Running) > 0 {
            AgentStatus::Running
        } else if self.count(AgentStatus::Pending) == self.cases.len() {
            AgentStatus::Pending
        } else {
            AgentStatus::Complete
        }
    }
}

/// O resultado inteiro.
#[derive(IntoElement)]
pub struct TestResults {
    id: ElementId,
    suites: Vec<TestSuite>,
    duration: Option<Duration>,
    default_open: bool,
}

impl TestResults {
    pub fn new(id: impl Into<ElementId>, suites: impl IntoIterator<Item = TestSuite>) -> Self {
        Self {
            id: id.into(),
            suites: suites.into_iter().collect(),
            duration: None,
            default_open: true,
        }
    }

    pub fn duration(mut self, duration: Duration) -> Self {
        self.duration = Some(duration);
        self
    }

    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }
}

/// Testes são rápidos: `42ms`, `1.3s`.
pub(super) fn format_test_time(duration: Duration) -> SharedString {
    if duration < Duration::from_secs(1) {
        format!("{}ms", duration.as_millis()).into()
    } else {
        format!("{:.1}s", duration.as_secs_f32()).into()
    }
}

impl RenderOnce for TestResults {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let words = AiText::current(cx);
        let test_time = words.test_time;
        let id = self.id;
        let total = |status| self.suites.iter().map(|s| s.count(status)).sum::<usize>();
        let (passed, failed, skipped) = (
            total(AgentStatus::Complete),
            total(AgentStatus::Error),
            total(AgentStatus::Pending),
        );
        let running = total(AgentStatus::Running) > 0;
        let badge = |part: &'static str, label: SharedString, variant: BadgeVariant| {
            Badge::new((id.clone(), part)).variant(variant).label(label)
        };
        let summary = TraceLine::new((id.clone(), "line"), words.tests.clone())
            .icon(IconName::FlaskConical)
            .when(running, |this| this.status(AgentStatus::Running))
            .when(passed > 0, |this| {
                this.end(badge(
                    "passed",
                    (words.tests_passed)(passed),
                    BadgeVariant::Success,
                ))
            })
            .when(failed > 0, |this| {
                this.end(badge(
                    "failed",
                    (words.tests_failed)(failed),
                    BadgeVariant::Error,
                ))
            })
            .when(skipped > 0, |this| {
                this.end(badge(
                    "skipped",
                    (words.tests_skipped)(skipped),
                    BadgeVariant::Secondary,
                ))
            })
            .when_some(self.duration, |this, duration| {
                this.description(test_time(duration))
            });
        let (suites, key) = (self.suites, id.clone());
        TraceCollapsible::new(id, summary)
            .default_open(self.default_open)
            .lazy(move |_, _| {
                let id = key;
                let suites = suites.into_iter().enumerate().map(|(ix, suite)| {
                    let status = suite.status();
                    let suite_id = ElementId::from((id.clone(), format!("suite-{ix}")));
                    let line = TraceLine::new((suite_id.clone(), "line"), suite.name.clone())
                        .status(status)
                        .description(format!(
                            "{}/{}",
                            suite.count(AgentStatus::Complete),
                            suite.cases.len()
                        ));
                    let (cases, key) = (suite.cases, suite_id.clone());
                    TraceCollapsible::new(suite_id.clone(), line)
                        .default_open(status == AgentStatus::Error)
                        .lazy(move |_, _| {
                            let suite_id = key;
                            let cases = cases.into_iter().enumerate().map(|(ix, case)| {
                                let id = ElementId::from((suite_id.clone(), format!("case-{ix}")));
                                let line = TraceLine::new((id.clone(), "line"), case.name)
                                    .status(case.status)
                                    .when_some(case.duration, |this, duration| {
                                        this.description(test_time(duration))
                                    });
                                let error = case.error.map(|error| {
                                    CodeBlock::new((id.clone(), "error"), error)
                                        .wrap(true)
                                        .destructive(true)
                                });
                                TraceCollapsible::new(id, line)
                                    .default_open(true)
                                    .children(error)
                            });
                            Trace::new().children(cases)
                        })
                });
                Trace::new().children(suites)
            })
    }
}
