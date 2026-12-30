//! SelectButton — parte de `apps/ui/registry/default/ui/select.tsx` do coss ui:
//! o botão com a aparência do gatilho de um Select, usado como gatilho do
//! [`crate::Combobox`] ("With Select-like Button").
//!
//! | Classe | Aqui |
//! |---|---|
//! | `relative inline-flex min-h-9 w-full min-w-36 select-none items-center justify-between gap-2 rounded-lg border border-input bg-background px-[calc(--spacing(3)-1px)] text-left text-base text-foreground shadow-xs/5 sm:min-h-8 sm:text-sm dark:bg-input/32` com `min-w-0` | `field::frame` e [`metrics`] |
//! | `size="lg"`: `min-h-10 sm:min-h-9`; `size="sm"`: `min-h-8 gap-1.5 px-[calc(--spacing(2.5)-1px)] sm:min-h-7` | [`metrics`] |
//! | `transition-shadow ring-ring/24 focus-visible:border-ring focus-visible:ring-[3px]` | `field::frame` com `focus_progress` |
//! | `[[data-disabled],:focus-visible,[aria-invalid],[data-pressed]]:shadow-none` e o `before:pointer-events-none before:absolute before:inset-0 before:rounded-[calc(var(--radius-lg)-1px)]` com `not-data-disabled:not-focus-visible:not-aria-invalid:not-data-pressed:before:shadow-[0_1px_--theme(--color-black/4%)]` (escuro: `dark:not-data-disabled:not-focus-visible:not-aria-invalid:not-data-pressed:before:shadow-[0_-1px_--theme(--color-white/6%)]`) | sem sombra nem reflexo aberto (`data-pressed`), focado ou desabilitado |
//! | `data-disabled:pointer-events-none data-disabled:opacity-64` | `disabled` |
//! | `flex-1 truncate in-data-placeholder:text-muted-foreground/72` | o texto, na cor do placeholder sem valor |
//! | ícone `-me-1 size-4.5 opacity-80 sm:size-4` e `[&_svg]:pointer-events-none [&_svg]:shrink-0 [&_svg:not([class*='opacity-'])]:opacity-80 [&_svg:not([class*='size-'])]:size-4.5 sm:[&_svg:not([class*='size-'])]:size-4` | `ChevronsUpDown` de 16 px a 80% |
//!
//! Classes sem efeito neste arquivo, porque a `field::frame` já as desenha:
//! `rounded-lg`, `bg-background`, `ring-ring/24`; `min-w-36` perde para o
//! `min-w-0`; `sm:min-h-9` e `sm:min-h-7` são as alturas de [`metrics`].
//!
//! - Not ported: `aria-invalid:border-destructive/36 focus-visible:aria-invalid:border-destructive/64
//!   focus-visible:aria-invalid:ring-destructive/16 dark:aria-invalid:ring-destructive/24` (nenhum exemplo do
//!   SelectButton é inválido) e `pointer-coarse:after:absolute pointer-coarse:after:size-full
//!   pointer-coarse:after:min-h-11` (toque).
//! - Not ported: o resto do `select.tsx` (`Select`, `SelectTrigger`, `SelectValue`, `SelectPopup`, `SelectItem`,
//!   `SelectSeparator`, `SelectGroup`, `SelectLabel`, `SelectGroupLabel`), com as classes `z-50
//!   origin-(--transform-origin) top-0 bottom-0 h-6 h-full justify-center before:inset-x-px before:top-px
//!   before:bottom-px before:h-[200%] before:rounded-t-[calc(var(--radius-lg)-1px)]
//!   before:rounded-b-[calc(var(--radius-lg)-1px)] before:bg-linear-to-b before:bg-linear-to-t
//!   before:from-50% before:from-popover min-w-(--anchor-width) bg-popover shadow-lg/5
//!   dark:before:shadow-[0_-1px_--theme(--color-white/6%)] max-h-(--available-height) overflow-y-auto p-1 grid
//!   in-data-[side=none]:min-w-[calc(var(--anchor-width)+1.25rem)] grid-cols-[1rem_minmax(0,1fr)] rounded-sm
//!   py-1 pe-4 data-highlighted:bg-accent data-highlighted:text-accent-foreground col-start-1 col-start-2
//!   wrap-anywhere my-1 h-px not-in-data-[slot=field]:mb-2 font-medium text-base/4.5 text-muted-foreground
//!   text-xs`.

use std::rc::Rc;

use crate::button::take_trigger_pressed;
use crate::combobox::TriggerAccess;
use crate::field::{FrameState, focus_progress, frame, placeholder_color};
use crate::group::Segment;
use crate::icon::{Icon, IconName};
use crate::input::InputSize;
use crate::kit::{
    App, ClickEvent, ElementId, IntoElement, ParentElement, RenderOnce, SharedString, Styled,
    Window, div, prelude::FluentBuilder as _, px,
};
use crate::style::shadow_xs;
use crate::theme::ActiveTheme;

/// Altura, espaço dos lados (sem a borda) e entre o texto e o ícone.
const fn metrics(size: InputSize) -> (f32, f32, f32) {
    match size {
        InputSize::Sm => (28., 9., 6.),
        InputSize::Default => (32., 11., 8.),
        InputSize::Lg => (36., 11., 8.),
    }
}

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// Botão com a aparência do gatilho de um Select.
#[derive(IntoElement)]
pub struct SelectButton {
    id: ElementId,
    value: Option<SharedString>,
    placeholder: SharedString,
    size: InputSize,
    disabled: bool,
    segment: Option<Segment>,
    accessibility_label: Option<SharedString>,
    on_click: Option<ClickHandler>,
    combobox: Option<TriggerAccess>,
}

impl SelectButton {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            value: None,
            placeholder: SharedString::default(),
            size: InputSize::Default,
            disabled: false,
            segment: None,
            accessibility_label: None,
            on_click: None,
            combobox: None,
        }
    }

    /// O texto do valor. O [`crate::Combobox`] preenche sozinho.
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// O texto sem valor (`data-placeholder`).
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn size(mut self, size: InputSize) -> Self {
        self.size = size;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub(crate) fn is_disabled(&self) -> bool {
        self.disabled
    }

    /// O gatilho de um [`crate::Combobox`], para o leitor de tela.
    pub(crate) fn combobox(mut self, access: TriggerAccess) -> Self {
        self.combobox = Some(access);
        self
    }

    /// Posição dentro de um [`crate::Group`].
    pub fn segment(mut self, segment: Segment) -> Self {
        self.segment = Some(segment);
        self
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for SelectButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let (height, padding, gap) = metrics(self.size);
        let pressed = take_trigger_pressed();
        let focus = window
            .use_keyed_state((self.id.clone(), "focus"), cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone();
        let focused =
            !self.disabled && focus.is_focused(window) && window.last_input_was_keyboard();
        let ring = focus_progress((self.id.clone(), "ring"), focused, window, cx);
        let down = focus_progress((self.id.clone(), "pressed"), pressed, window, cx);
        let text = self.value.clone().unwrap_or(self.placeholder.clone());
        let color = if self.value.is_some() {
            theme.foreground
        } else {
            placeholder_color(&theme)
        };
        let named = self.accessibility_label.is_some();
        let label = self.accessibility_label.unwrap_or_else(|| text.clone());
        let disabled = self.disabled;
        frame(
            &theme,
            FrameState {
                // O reflexo some também aberto; a borda volta abaixo.
                focused: focused || pressed,
                invalid: false,
                disabled: self.disabled,
                ring,
            },
            self.segment,
        )
        .when(!focused, |this| this.border_color(theme.input))
        // `[data-pressed]:shadow-none` com o `transition-shadow`.
        .when(down > 0. && !focused, |this| {
            let rest = 1. - down;
            this.shadow(
                shadow_xs(0.05 * rest)
                    .into_iter()
                    .filter(|_| rest > 0.)
                    .collect(),
            )
        })
        .child(
            crate::kit::base::Button::new(self.id)
                .track_focus(&focus)
                .disabled(self.disabled)
                .accessibility_label(label)
                .when_some(self.combobox, |this, access| {
                    access.apply(this, named, disabled)
                })
                .flex_1()
                .min_w_0()
                .min_h(px(height - 2.)) // gpui: `sm:min-h-8` sem a borda, que é da moldura
                .justify_between()
                .gap(px(gap))
                .px(px(padding))
                .text_size(px(14.))
                .line_height(px(20.))
                .when_some(self.on_click.filter(|_| !self.disabled), |this, click| {
                    this.on_click(move |event, window, cx| click(event, window, cx))
                })
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .text_color(color)
                        .child(text),
                )
                .child(
                    div().flex_shrink_0().mr(px(-4.)).opacity(0.8).child(
                        Icon::new(IconName::ChevronsUpDown)
                            .size(16.)
                            .color(theme.foreground),
                    ),
                ),
        )
    }
}
