//! StackTrace: um erro e por onde ele passou.
//! **Não existe no coss ui** (extensão, ver [`super`]).
//!
//! O erro na linha; aberto, os quadros do código do app. Os das bibliotecas
//! ficam recolhidos, porque quase nunca é ali que se conserta.

use std::rc::Rc;

use crate::button::{Button, ButtonSize, ButtonVariant};
use crate::kit::{
    App, ElementId, IntoElement, ParentElement as _, RenderOnce, SharedString, Styled as _, Window,
    div, prelude::FluentBuilder as _, px,
};
use crate::theme::ActiveTheme;

use super::code_block::{FONT_MONO, mono};
use super::{AgentStatus, TraceCollapsible, TraceLine};

/// Uma chamada da pilha.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StackFrame {
    function: SharedString,
    file: SharedString,
    line: u32,
    internal: bool,
}

impl StackFrame {
    pub fn new(
        function: impl Into<SharedString>,
        file: impl Into<SharedString>,
        line: u32,
    ) -> Self {
        Self {
            function: function.into(),
            file: file.into(),
            line,
            internal: false,
        }
    }

    /// É de uma biblioteca, não do app.
    pub fn internal(mut self, internal: bool) -> Self {
        self.internal = internal;
        self
    }

    pub fn file(&self) -> &SharedString {
        &self.file
    }

    pub fn line(&self) -> u32 {
        self.line
    }
}

type OnOpen = Rc<dyn Fn(&StackFrame, &mut Window, &mut App)>;

/// Um erro com a pilha.
#[derive(IntoElement)]
pub struct StackTrace {
    id: ElementId,
    message: SharedString,
    frames: Vec<StackFrame>,
    default_open: bool,
    font_family: SharedString,
    on_open_file: Option<OnOpen>,
}

impl StackTrace {
    /// `message` é a linha do erro: "TypeError: x is undefined".
    pub fn new(
        id: impl Into<ElementId>,
        message: impl Into<SharedString>,
        frames: impl IntoIterator<Item = StackFrame>,
    ) -> Self {
        Self {
            id: id.into(),
            message: message.into(),
            frames: frames.into_iter().collect(),
            default_open: false,
            font_family: FONT_MONO.into(),
            on_open_file: None,
        }
    }

    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    pub fn font_family(mut self, family: impl Into<SharedString>) -> Self {
        self.font_family = family.into();
        self
    }

    /// Abrir o arquivo na linha: sem isto, o lugar é só texto.
    pub fn on_open_file(
        mut self,
        handler: impl Fn(&StackFrame, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_file = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for StackTrace {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let id = self.id;
        let expanded = window.use_keyed_state((id.clone(), "internal"), cx, |_, _| false);
        let show_all = *expanded.read(cx);
        let hidden = self.frames.iter().filter(|frame| frame.internal).count();
        let on_open = self.on_open_file;
        let family = self.font_family;
        let (frames, key) = (self.frames, id.clone());
        TraceCollapsible::new(
            id.clone(),
            TraceLine::new((id, "line"), self.message).status(AgentStatus::Error),
        )
        .default_open(self.default_open)
        .lazy(move |_, _| {
            let id = key;
            let rows: Vec<_> = frames
                .into_iter()
                .enumerate()
                .filter(|(_, frame)| show_all || !frame.internal)
                .map(|(ix, frame)| {
                    let place = SharedString::from(format!("{}:{}", frame.file, frame.line));
                    let function = if frame.function.is_empty() {
                        "<anonymous>".into()
                    } else {
                        frame.function.clone()
                    };
                    let color = if frame.internal {
                        theme.muted_foreground
                    } else {
                        theme.foreground
                    };
                    let place = match on_open.clone() {
                        Some(on_open) => Button::new((id.clone(), format!("frame-{ix}")))
                            .variant(ButtonVariant::Link)
                            .size(ButtonSize::Xs)
                            .padding_x(0.)
                            .label(place)
                            .on_click(move |_, window, cx| on_open(&frame, window, cx))
                            .into_any_element(),
                        None => div()
                            .text_color(theme.muted_foreground)
                            .child(place)
                            .into_any_element(),
                    };
                    // O nome comprido desce o lugar para a linha de baixo; os dois
                    // são o que se procura, nenhum se corta.
                    mono(div(), family.clone())
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .min_w_0()
                        .gap_x(px(8.))
                        .child(div().min_w_0().text_color(color).child(function))
                        .child(place)
                })
                .collect();
            let toggle = (hidden > 0).then(|| {
                let label = if show_all {
                    "Hide library frames".to_string()
                } else {
                    format!(
                        "Show {hidden} library frame{}",
                        if hidden == 1 { "" } else { "s" }
                    )
                };
                let key = id.clone();
                crate::probe::wrap(
                    Button::new((id.clone(), "toggle"))
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Xs)
                        .label(label)
                        .on_click(move |_, _, cx| {
                            expanded.update(cx, |state, cx| {
                                *state = !*state;
                                cx.notify();
                            })
                        }),
                    move || crate::probe::key(&key, "toggle"),
                    "stack-toggle",
                    Some(if show_all { 1. } else { 0. }),
                    true,
                )
            });
            div()
                .flex()
                .flex_col()
                .w_full()
                .min_w_0()
                .gap(px(4.))
                .children(rows)
                .when_some(toggle, |this, toggle| {
                    this.child(div().flex().mt(px(4.)).ml(px(-6.)).child(toggle))
                })
        })
    }
}
