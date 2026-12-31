//! Textarea — `apps/ui/registry/default/ui/textarea.tsx` do coss ui.
//!
//! O texto vem do `TextareaState` do `gpui-base`. O original usa
//! `field-sizing: content` e cresce com o texto a partir de três linhas; crie o
//! estado com [`textarea_state`] para ter o mesmo comportamento.
//!
//! Como o `<textarea>` com o `resize: vertical` do preflight do Tailwind, o
//! canto de baixo à direita tem a alça do navegador: arrastar fixa a altura
//! (nunca abaixo do `min-h-*`), e o texto que passar dela rola. Dentro do
//! Input Group não há alça (`**:[textarea]:resize-none`).
//!
//! ```ignore
//! let bio = window.use_keyed_state("bio", cx, |window, cx| {
//!     textarea_state(window, cx).placeholder("Type your message here")
//! });
//! Textarea::new(&bio);
//! ```

use std::cell::RefCell;
use std::rc::Rc;

use crate::field::{FrameState, frame};
use crate::input::sync_state;
use crate::kit::base::input::TextareaState;
use crate::kit::{
    App, Bounds, Context, CursorStyle, DispatchPhase, ElementId, Entity, Focusable as _, Hsla,
    InteractiveElement, IntoElement, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
    ParentElement, PathBuilder, Pixels, RenderOnce, Role, SharedString, Styled, Window, canvas,
    div, point, prelude::FluentBuilder as _, px,
};
use crate::theme::{ActiveTheme, with_alpha};

/// Linhas visíveis sem texto: `min-h-17.5` = 3 linhas de 20 px + padding.
pub const MIN_ROWS: usize = 3;
/// Limite do crescimento automático; depois disso o texto rola.
pub const MAX_ROWS: usize = 1_000;
/// `sm:text-sm`: 14 px com linhas de 20 px.
const LINE_HEIGHT: f32 = 20.;

/// Canto que responde ao arraste da alça (a espessura da barra de rolagem
/// do Chrome no Windows).
const RESIZER: f32 = 15.;

/// Altura escolhida pela alça e o arraste em andamento.
#[derive(Default)]
struct Resize {
    /// Altura do texto (sem a borda), como o `style.height` que o navegador
    /// grava ao redimensionar.
    height: Option<f32>,
    /// Arrastando: posição inicial do ponteiro e altura no começo.
    drag: Option<(Pixels, f32)>,
    /// Linhas já passadas ao estado de texto (evita redesenhar à toa).
    applied_rows: Option<usize>,
}

/// A alça do navegador: duas diagonais de 1 px (6,5 e 3,5 px) a 2 px do
/// canto, em preto ou branco a 60%, medidas no Chrome com zoom em coss.com.
fn paint_grip(bounds: Bounds<Pixels>, color: Hsla, window: &mut Window) {
    let corner = bounds.bottom_right();
    let at = |dx: f32, dy: f32| point(corner.x - px(dx), corner.y - px(dy));
    let mut builder = PathBuilder::stroke(px(1.));
    builder.move_to(at(2.25, 9.));
    builder.line_to(at(9., 2.25));
    builder.move_to(at(2.25, 5.75));
    builder.line_to(at(5.75, 2.25));
    if let Ok(path) = builder.build() {
        window.paint_path(path, color);
    }
}

/// Estado de texto com o crescimento do `field-sizing: content`.
pub fn textarea_state(window: &mut Window, cx: &mut Context<TextareaState>) -> TextareaState {
    TextareaState::new(window, cx).auto_grow(MIN_ROWS, MAX_ROWS)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextareaSize {
    Sm,
    #[default]
    Default,
    Lg,
}

/// Medidas de um tamanho, em px.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextareaMetrics {
    /// `min-h-*` sem a borda.
    pub min_height: f32,
    pub padding_x: f32,
    pub padding_y: f32,
}

impl TextareaSize {
    pub const fn metrics(self) -> TextareaMetrics {
        match self {
            // `min-h-16.5 px-[calc(--spacing(2.5)-1px)] py-[calc(--spacing(1)-1px)]`
            Self::Sm => TextareaMetrics {
                min_height: 66.,
                padding_x: 9.,
                padding_y: 3.,
            },
            // `min-h-17.5 px-[calc(--spacing(3)-1px)] py-[calc(--spacing(1.5)-1px)]`
            Self::Default => TextareaMetrics {
                min_height: 70.,
                padding_x: 11.,
                padding_y: 5.,
            },
            // `min-h-18.5 py-[calc(--spacing(2)-1px)]`
            Self::Lg => TextareaMetrics {
                min_height: 74.,
                padding_x: 11.,
                padding_y: 7.,
            },
        }
    }
}

/// Campo de texto de várias linhas do coss ui.
#[derive(IntoElement)]
pub struct Textarea {
    state: Entity<TextareaState>,
    size: TextareaSize,
    disabled: bool,
    invalid: bool,
    accessibility_label: Option<SharedString>,
    /// Dentro do Input Group: sem moldura, `min-h-20.5` e `py-[calc(--spacing(3)-1px)]`.
    pub(crate) unstyled: bool,
}

impl Textarea {
    pub fn new(state: &Entity<TextareaState>) -> Self {
        Self {
            state: state.clone(),
            size: TextareaSize::Default,
            disabled: false,
            invalid: false,
            accessibility_label: None,
            unstyled: false,
        }
    }

    pub fn size(mut self, size: TextareaSize) -> Self {
        self.size = size;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Valor inválido (`aria-invalid`).
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    pub(crate) fn current_size(&self) -> TextareaSize {
        self.size
    }

    pub(crate) fn is_disabled(&self) -> bool {
        self.disabled
    }

    pub(crate) fn is_invalid(&self) -> bool {
        self.invalid
    }

    pub(crate) fn state(&self) -> &Entity<TextareaState> {
        &self.state
    }
}

impl RenderOnce for Textarea {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let metrics = self.size.metrics();
        sync_state(
            &self.state,
            self.disabled,
            self.accessibility_label.clone(),
            Role::MultilineTextInput,
            false,
            cx,
        );
        let focus_handle = self.state.read(cx).focus_handle(cx);
        let focused = focus_handle.is_focused(window);
        // No grupo: `**:[textarea]:min-h-20.5 **:[textarea]:py-[calc(--spacing(3)-1px)]`.
        let (min_height, padding_y) = if self.unstyled {
            (82., 11.)
        } else {
            (metrics.min_height, metrics.padding_y)
        };
        let control = div()
            .w_full()
            .min_h(px(min_height))
            .px(px(metrics.padding_x))
            .py(px(padding_y))
            .line_height(px(LINE_HEIGHT))
            .text_color(crate::engine::undimmed(theme.foreground, self.disabled))
            .child(self.state.clone());
        if self.unstyled {
            return control.into_any_element();
        }
        let resize = window
            .use_keyed_state(
                ElementId::NamedInteger(
                    "coss-textarea-resize".into(),
                    self.state.entity_id().as_u64(),
                ),
                cx,
                |_, _| Rc::new(RefCell::new(Resize::default())),
            )
            .read(cx)
            .clone();
        let min_total = metrics.min_height;
        let fixed = resize.borrow().height;
        // Com a altura fixada, o crescimento para onde a caixa acaba; o resto
        // rola dentro do campo.
        let fit_rows = fixed.map(|height| {
            (((height - 2. * metrics.padding_y) / LINE_HEIGHT).floor() as usize).max(MIN_ROWS)
        });
        if let Some(rows) = fit_rows
            && resize.borrow().applied_rows != Some(rows)
        {
            resize.borrow_mut().applied_rows = Some(rows);
            self.state
                .update(cx, |state, cx| state.set_auto_grow(MIN_ROWS, rows, cx));
        }
        let grip_color = if theme.is_dark {
            with_alpha(crate::kit::white(), 0.6)
        } else {
            with_alpha(crate::kit::black(), 0.6)
        };
        let disabled = self.disabled;
        let grip = canvas(|_, _, _| {}, {
            let resize = resize.clone();
            move |bounds, _, window, _| {
                paint_grip(bounds, grip_color, window);
                if disabled {
                    return;
                }
                let view = window.current_view();
                let hit = Bounds::new(
                    point(bounds.right() - px(RESIZER), bounds.bottom() - px(RESIZER)),
                    crate::kit::size(px(RESIZER), px(RESIZER)),
                );
                let dragging = resize.borrow().drag.is_some();
                if dragging || hit.contains(&window.mouse_position()) {
                    window.set_window_cursor_style(CursorStyle::ResizeUpDown);
                }
                let height = f32::from(bounds.size.height);
                let down = resize.clone();
                window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                    if phase == DispatchPhase::Capture
                        && event.button == MouseButton::Left
                        && hit.contains(&event.position)
                    {
                        down.borrow_mut().drag = Some((event.position.y, height));
                        // Pegar a alça não mexe no texto nem no foco.
                        window.prevent_default();
                        cx.stop_propagation();
                        cx.notify(view);
                    }
                });
                if !dragging {
                    return;
                }
                let moving = resize.clone();
                window.on_mouse_event(move |event: &MouseMoveEvent, _, _, cx| {
                    let mut state = moving.borrow_mut();
                    if let Some((start, from)) = state.drag {
                        let next = (from + f32::from(event.position.y - start)).max(min_total);
                        if state.height != Some(next) {
                            state.height = Some(next);
                            cx.notify(view);
                        }
                    }
                });
                let up = resize.clone();
                window.on_mouse_event(move |event: &MouseUpEvent, _, _, cx| {
                    if event.button == MouseButton::Left {
                        up.borrow_mut().drag = None;
                        cx.notify(view);
                    }
                });
            }
        })
        .absolute()
        .top_0()
        .left_0()
        .size_full();
        let control = control
            .relative()
            .when_some(fixed, |this, height| this.h(px(height)).overflow_hidden())
            .child(grip);
        let state = self.state.clone();
        frame(
            &theme,
            FrameState {
                focused,
                invalid: self.invalid,
                disabled: self.disabled,
                ring: crate::field::focus_progress(
                    ElementId::NamedInteger(
                        "coss-textarea-ring".into(),
                        self.state.entity_id().as_u64(),
                    ),
                    focused,
                    window,
                    cx,
                ),
            },
            None,
        )
        .map(|this| crate::field::blur_on_outside_click(this, focus_handle))
        .when(!self.disabled, |this| {
            this.cursor_text()
                .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    state.update(cx, |state, cx| state.focus(window, cx));
                    // Um contêiner focável em volta (a Scroll Area) não toma
                    // o foco em seguida.
                    window.prevent_default();
                })
        })
        .child(control)
        .into_any_element()
    }
}
