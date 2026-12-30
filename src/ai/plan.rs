//! AgentPlan e AgentQueue: o que o agente vai fazer e até onde chegou.
//! **Não existe no coss ui** (extensão, ver [`super`]).
//!
//! As duas mostram os mesmos [`AgentTask`]. O plano os deixa na ordem, com a
//! conta no título. A fila os separa em "a fazer" e "feitos", para uma lista
//! que muda durante o trabalho.

use std::rc::Rc;

use crate::icon::IconName;
use crate::kit::{
    AnyElement, App, ElementId, IntoElement, ParentElement as _, RenderOnce, SharedString, Window,
};

use super::{AgentStatus, AiText, Trace, TraceCollapsible, TraceLine};

/// Uma tarefa do plano ou da fila.
#[derive(Clone, Debug)]
pub struct AgentTask {
    title: SharedString,
    detail: Option<SharedString>,
    status: AgentStatus,
}

impl AgentTask {
    pub fn new(title: impl Into<SharedString>, status: AgentStatus) -> Self {
        Self {
            title: title.into(),
            detail: None,
            status,
        }
    }

    /// Um detalhe curto depois do título.
    pub fn detail(mut self, detail: impl Into<SharedString>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    /// `ix` é a posição na lista inteira: a tarefa que passa de "a fazer" para
    /// "feitas" continua a mesma, e o giro dela vira ✓.
    fn line(&self, id: &ElementId, ix: usize) -> AnyElement {
        let line = TraceLine::new((id.clone(), format!("task-{ix}")), self.title.clone())
            .status(self.status);
        match &self.detail {
            Some(detail) => line.description(detail.clone()),
            None => line,
        }
        .into_any_element()
    }
}

fn count(tasks: &[AgentTask], status: AgentStatus) -> usize {
    tasks.iter().filter(|task| task.status == status).count()
}

/// O estado do conjunto: um erro aparece, e só está pronto com tudo pronto.
fn overall(tasks: &[AgentTask]) -> AgentStatus {
    if count(tasks, AgentStatus::Running) > 0 {
        AgentStatus::Running
    } else if count(tasks, AgentStatus::Error) > 0 {
        AgentStatus::Error
    } else if count(tasks, AgentStatus::Pending) > 0 {
        AgentStatus::Pending
    } else {
        AgentStatus::Complete
    }
}

/// Um plano: os passos na ordem.
#[derive(IntoElement)]
pub struct AgentPlan {
    id: ElementId,
    title: SharedString,
    tasks: Vec<AgentTask>,
    default_open: bool,
}

impl AgentPlan {
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            tasks: Vec::new(),
            default_open: true,
        }
    }

    pub fn task(mut self, task: AgentTask) -> Self {
        self.tasks.push(task);
        self
    }

    pub fn tasks(mut self, tasks: impl IntoIterator<Item = AgentTask>) -> Self {
        self.tasks.extend(tasks);
        self
    }

    /// Nasce aberto (padrão: sim).
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }
}

impl RenderOnce for AgentPlan {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let done = count(&self.tasks, AgentStatus::Complete);
        let line = TraceLine::new((self.id.clone(), "line"), self.title)
            .icon(IconName::Route)
            .status(match overall(&self.tasks) {
                // O título só brilha e só fica vermelho; quem espera são os
                // passos.
                AgentStatus::Pending => AgentStatus::Complete,
                status => status,
            })
            .description((AiText::current(cx).tasks_done)(done, self.tasks.len()));
        let (id, tasks) = (self.id.clone(), self.tasks);
        TraceCollapsible::new(self.id, line)
            .default_open(self.default_open)
            .lazy(move |_, _| {
                let lines = tasks.iter().enumerate();
                Trace::new().children(lines.map(|(ix, task)| task.line(&id, ix)))
            })
    }
}

/// Uma fila: o que falta e o que já foi.
#[derive(IntoElement)]
pub struct AgentQueue {
    id: ElementId,
    tasks: Vec<AgentTask>,
    default_open: bool,
}

impl AgentQueue {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            tasks: Vec::new(),
            default_open: true,
        }
    }

    pub fn task(mut self, task: AgentTask) -> Self {
        self.tasks.push(task);
        self
    }

    pub fn tasks(mut self, tasks: impl IntoIterator<Item = AgentTask>) -> Self {
        self.tasks.extend(tasks);
        self
    }

    /// Os dois grupos nascem abertos (padrão: sim).
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }
}

impl RenderOnce for AgentQueue {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let words = AiText::current(cx);
        let tasks = Rc::new(self.tasks);
        let group =
            |part: &'static str, icon: IconName, name: fn(usize) -> SharedString, done: bool| {
                let belongs =
                    move |task: &AgentTask| (task.status == AgentStatus::Complete) == done;
                let count = tasks.iter().filter(|task| belongs(task)).count();
                if count == 0 {
                    return None;
                }
                let id = ElementId::from((self.id.clone(), part));
                let line = TraceLine::new((id.clone(), "line"), name(count)).icon(icon);
                let (list, tasks) = (self.id.clone(), tasks.clone());
                Some(
                    TraceCollapsible::new(id, line)
                        .default_open(self.default_open)
                        .lazy(move |_, _| {
                            let lines = tasks.iter().enumerate().filter(|(_, task)| belongs(task));
                            Trace::new().children(lines.map(|(ix, task)| task.line(&list, ix)))
                        }),
                )
            };
        Trace::new()
            .children(group("todo", IconName::ListTodo, words.queue_to_do, false))
            .children(group(
                "done",
                IconName::ListChecks,
                words.queue_completed,
                true,
            ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use AgentStatus::*;

    #[test]
    fn the_whole_follows_its_tasks() {
        let of = |statuses: &[AgentStatus]| {
            overall(
                &statuses
                    .iter()
                    .map(|status| AgentTask::new("t", *status))
                    .collect::<Vec<_>>(),
            )
        };
        assert_eq!(of(&[Complete, Running, Pending]), Running);
        assert_eq!(of(&[Complete, Error, Pending]), Error);
        assert_eq!(of(&[Pending, Pending]), Pending);
        assert_eq!(of(&[Complete, Pending]), Pending);
        assert_eq!(of(&[Complete, Complete]), Complete);
    }
}
