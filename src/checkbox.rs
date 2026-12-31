//! Checkbox — `apps/ui/registry/default/ui/checkbox.tsx` do coss ui.
//!
//! Caixa de 16 px (`sm:size-4`), `rounded-[.25rem] border border-input
//! bg-background shadow-xs/5` com o reflexo de 1 px do `before:`; marcada, o
//! indicador (`absolute -inset-px bg-primary`) cobre a caixa inteira com o "✓"
//! de 12 px (`sm:size-3`, traço de 3 px); indeterminada, um traço na cor do
//! texto, sem fundo. O foco, o Espaço e o bloqueio vêm do `Button` do
//! `gpui-base`; o Enter não alterna, como no Base UI.
//!
//! O desenho da caixa é uma função só, [`CheckboxMark::paint`], que pinta
//! direto na janela: a [`crate::DataTable`] a chama para cada linha à vista,
//! sem criar um elemento por caixa.
//!
//! | Classe do coss | Aqui |
//! |---|---|
//! | `sm:size-4`, `sm:size-3`, `-inset-px` | a caixa, a marca e o indicador do tamanho da caixa |
//! | `relative inline-flex size-4.5 shrink-0 items-center justify-center sm:size-4` | [`SIZE`] |
//! | `before:pointer-events-none before:absolute before:inset-0 before:rounded-[3px]` | o reflexo, por dentro da borda |
//! | `not-data-disabled:not-data-checked:not-aria-invalid:before:shadow-[0_1px_--theme(--color-black/4%)]`, `dark:not-data-disabled:not-data-checked:not-aria-invalid:before:shadow-[0_-1px_--theme(--color-white/6%)]` | [`crate::style::edge_shadows`] |
//! | `[[data-disabled],[data-checked],[aria-invalid]]:shadow-none` | sem `shadow-xs/5` nesses estados |
//! | `dark:not-data-checked:bg-input/32` | fundo do escuro, enquanto não marcada |
//! | `focus-visible:ring-2 focus-visible:ring-offset-1 focus-visible:ring-offset-background`, `ring-ring` | [`crate::style::focus_ring`] |
//! | `aria-invalid:border-destructive/36 focus-visible:aria-invalid:border-destructive/64 focus-visible:aria-invalid:ring-destructive/48 dark:aria-invalid:ring-destructive/24` | [`Checkbox::invalid`] |
//! | `data-disabled:cursor-not-allowed data-disabled:opacity-64` | [`Checkbox::disabled`] |
//! | `absolute -inset-px flex items-center justify-center rounded-[.25rem] text-primary-foreground data-unchecked:hidden data-checked:bg-primary data-indeterminate:text-foreground` | o indicador |
//! | `size-3.5 sm:size-3` | [`MARK_SIZE`] |
//! | `outline-none`, `not-dark:bg-clip-padding` | o GPUI não tem contorno próprio e pinta o fundo por baixo da borda |
//!
//! `transition-shadow`: a sombra some e volta em 150 ms ao marcar. O anel de
//! foco troca na hora, como nos outros componentes.
//!
//! ```ignore
//! Checkbox::new("terms").label("Accept terms").on_change(|on, _, cx| { ... });
//! ```

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use crate::icon::IconName;
use crate::kit::{
    AnyElement, App, Bounds, ClickEvent, Corners, CursorStyle, Edges, ElementId, Hsla, IntoElement,
    KeyboardButton, ParentElement, Pixels, RenderOnce, Role, SharedString,
    StatefulInteractiveElement, Styled, TransformationMatrix, Window, accesskit, canvas, div,
    point, prelude::FluentBuilder as _, px, size,
};
use crate::style::{TRANSITION, Transition, ease};
use crate::switch::{SwitchLabel, Toggle};
use crate::theme::{ActiveTheme, Theme, group_opacity, with_alpha};

/// `sm:size-4`.
pub const SIZE: f32 = 16.; // size-4
/// `sm:size-3` do "✓" e do traço.
pub const MARK_SIZE: f32 = 12.; // size-3
/// `rounded-[.25rem]`.
const RADIUS: f32 = 4.;
/// `data-disabled:opacity-64`.
const DISABLED_OPACITY: f32 = 0.64;

/// O estado de um Checkbox.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CheckState {
    #[default]
    Unchecked,
    Checked,
    /// Só parte do que ele representa está marcada (`indeterminate`).
    Indeterminate,
}

impl From<bool> for CheckState {
    fn from(checked: bool) -> Self {
        if checked {
            Self::Checked
        } else {
            Self::Unchecked
        }
    }
}

/// O que o rótulo de um Checkbox recebe (ver [`Checkbox::label_layout`]).
pub type CheckboxLabel = SwitchLabel;

/// O desenho da caixa, sem comportamento.
#[derive(Clone, Copy, Debug)]
pub struct CheckboxMark {
    pub state: CheckState,
    pub disabled: bool,
    pub invalid: bool,
    /// Foco pelo teclado (`focus-visible:`).
    pub focused: bool,
    /// Quanto da sombra está à vista, de 0 a 1 (`transition-shadow`).
    pub shadow: f32,
    /// Cor por trás, para a opacidade de grupo quando desabilitada.
    pub surface: Hsla,
}

impl CheckboxMark {
    /// A caixa em repouso sobre `surface`.
    pub fn new(state: CheckState, surface: Hsla) -> Self {
        Self {
            state,
            disabled: false,
            invalid: false,
            focused: false,
            shadow: if state == CheckState::Checked { 0. } else { 1. },
            surface,
        }
    }

    /// Pinta a caixa em `bounds` (16 px de lado).
    pub fn paint(&self, bounds: Bounds<Pixels>, theme: &Theme, window: &mut Window, cx: &App) {
        let checked = self.state == CheckState::Checked;
        let plain = !self.disabled && !checked && !self.invalid;
        let corners = Corners::all(px(RADIUS));
        if self.focused {
            window.paint_drop_shadows(bounds, corners, &self.ring(theme));
        }
        if self.shadow > 0. {
            let shadow = crate::style::shadow_xs(0.05 * self.shadow);
            window.paint_drop_shadows(bounds, corners, &shadow);
        }
        let fade = |color| {
            if self.disabled {
                group_opacity(color, DISABLED_OPACITY, self.surface)
            } else {
                color
            }
        };
        let border = match (self.invalid, self.focused) {
            (false, _) => theme.input,
            (true, false) => with_alpha(theme.destructive, 0.36),
            (true, true) => with_alpha(theme.destructive, 0.64),
        };
        let background = if theme.is_dark && !checked {
            // `dark:not-data-checked:bg-input/32`.
            with_alpha(theme.input, 0.32)
        } else {
            theme.background
        };
        let alpha = if self.disabled { DISABLED_OPACITY } else { 1. };
        crate::style::paint_box(
            window,
            bounds,
            corners,
            Some(with_alpha(background, alpha)),
            Edges::all(px(1.)),
            with_alpha(border, alpha),
        );
        if plain {
            window.paint_drop_shadows(
                inset(bounds, 1.),
                Corners::all(px(RADIUS - 1.)),
                &crate::style::edge_shadows(theme, 0.04, 0.06),
            );
        }
        let (icon, color) = match self.state {
            CheckState::Unchecked => return,
            CheckState::Checked => {
                // sem efeito: `-inset-px` parte de dentro da borda; aqui é a caixa inteira.
                window.paint_quad(
                    crate::kit::fill(bounds, fade(theme.primary)).corner_radii(corners),
                );
                (IconName::CheckMarkBold, theme.primary_foreground)
            }
            CheckState::Indeterminate => (IconName::MinusMarkBold, theme.foreground),
        };
        let edge = (bounds.size.width - px(MARK_SIZE)) / 2.;
        let mark = Bounds::new(
            bounds.origin + point(edge, edge),
            size(px(MARK_SIZE), px(MARK_SIZE)),
        );
        let path = match icon {
            IconName::CheckMarkBold => "coss-checkbox-check",
            _ => "coss-checkbox-minus",
        };
        window
            .paint_svg(
                mark,
                SharedString::new_static(path),
                Some(icon.svg().as_bytes()),
                TransformationMatrix::unit(),
                fade(color),
                cx,
            )
            .ok();
    }

    fn ring(&self, theme: &Theme) -> Vec<crate::kit::BoxShadow> {
        if !self.invalid {
            return crate::style::focus_ring(theme);
        }
        let alpha = if theme.is_dark { 0.24 } else { 0.48 };
        crate::style::focus_ring(&Theme {
            ring: with_alpha(theme.destructive, alpha),
            ..*theme
        })
    }

    /// A caixa como elemento, do tamanho dela.
    pub(crate) fn element(self) -> crate::kit::Canvas<()> {
        canvas(
            |_, _, _| {},
            move |bounds, _, window, cx| {
                let theme = *cx.theme();
                self.paint(bounds, &theme, window, cx);
            },
        )
        .size(px(SIZE))
        .flex_shrink_0()
    }
}

fn inset(bounds: Bounds<Pixels>, by: f32) -> Bounds<Pixels> {
    Bounds::new(
        bounds.origin + point(px(by), px(by)),
        size(
            bounds.size.width - px(by * 2.),
            bounds.size.height - px(by * 2.),
        ),
    )
}

type ChangeHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type LabelLayout = Box<dyn FnOnce(AnyElement, CheckboxLabel, bool) -> AnyElement>;

#[derive(IntoElement)]
pub struct Checkbox {
    id: ElementId,
    checked: Option<bool>,
    default_checked: bool,
    indeterminate: bool,
    disabled: bool,
    invalid: bool,
    accessibility_label: Option<SharedString>,
    label: Option<SharedString>,
    label_layout: Option<LabelLayout>,
    surface: Option<Hsla>,
    on_change: Option<ChangeHandler>,
}

impl Checkbox {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            checked: None,
            default_checked: false,
            indeterminate: false,
            disabled: false,
            invalid: false,
            accessibility_label: None,
            label: None,
            label_layout: None,
            surface: None,
            on_change: None,
        }
    }

    /// Estado controlado pela aplicação.
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = Some(checked);
        self
    }

    /// Estado inicial quando o Checkbox guarda o próprio estado.
    pub fn default_checked(mut self, checked: bool) -> Self {
        self.default_checked = checked;
        self
    }

    /// Mostra o traço no lugar do "✓": só parte está marcada.
    pub fn indeterminate(mut self, indeterminate: bool) -> Self {
        self.indeterminate = indeterminate;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// `aria-invalid`.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Rótulo ao lado, clicável como o `<Label><Checkbox />…</Label>`.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Monta o Checkbox com rótulos próprios, como
    /// [`crate::Switch::label_layout`].
    pub fn label_layout(
        mut self,
        layout: impl FnOnce(AnyElement, CheckboxLabel, bool) -> AnyElement + 'static,
    ) -> Self {
        self.label_layout = Some(Box::new(layout));
        self
    }

    /// Cor por trás (padrão: `--background`), para a opacidade de grupo
    /// quando desabilitado.
    pub fn surface(mut self, color: Hsla) -> Self {
        self.surface = Some(color);
        self
    }

    pub fn on_change(mut self, handler: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Checkbox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let default = self.default_checked;
        let own = window.use_keyed_state((self.id.clone(), "checked"), cx, move |_, _| default);
        let checked = self.checked.unwrap_or(*own.read(cx));
        let controlled = self.checked.is_some();
        let state = if self.indeterminate {
            CheckState::Indeterminate
        } else {
            checked.into()
        };
        let focus = window
            .use_keyed_state((self.id.clone(), "focus"), cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone();
        let disabled = self.disabled;
        let shadow = {
            let on = state != CheckState::Checked && !disabled && !self.invalid;
            let on = if on { 1. } else { 0. };
            let motion = window
                .use_keyed_state((self.id.clone(), "shadow"), cx, move |_, _| {
                    Rc::new(RefCell::new(Transition::at(
                        on,
                        TRANSITION,
                        Duration::ZERO,
                        ease,
                    )))
                })
                .read(cx)
                .clone();
            let mut motion = motion.borrow_mut();
            let now = crate::clock::instant();
            motion.set(on, now);
            if motion.running(now) {
                window.request_animation_frame();
            }
            motion.value(now)
        };
        let mark = CheckboxMark {
            state,
            shadow,
            disabled,
            invalid: self.invalid,
            focused: !disabled && focus.is_focused(window) && window.last_input_was_keyboard(),
            surface: self.surface.unwrap_or(theme.background),
        };
        let on_change = self.on_change;
        let toggle: Toggle = Rc::new(move |window: &mut Window, cx: &mut App| {
            let next = if controlled {
                !checked
            } else {
                own.update(cx, |value, cx| {
                    *value = !*value;
                    cx.notify();
                    *value
                })
            };
            if let Some(on_change) = &on_change {
                on_change(next, window, cx);
            }
        });
        let bounds: Rc<Cell<Option<Bounds<Pixels>>>> = Rc::default();
        let control = crate::kit::base::Button::new(self.id.clone())
            .track_focus(&focus)
            .disabled(disabled)
            .role(Role::CheckBox)
            .aria_toggled(match state {
                CheckState::Unchecked => accesskit::Toggled::False,
                CheckState::Checked => accesskit::Toggled::True,
                CheckState::Indeterminate => accesskit::Toggled::Mixed,
            })
            .when_some(
                self.accessibility_label.or_else(|| self.label.clone()),
                |this, label| this.accessibility_label(label),
            )
            // O GPUI não tem `aria-invalid`: o leitor de tela ouve a descrição.
            .when(self.invalid, |this| this.aria_description("Invalid"))
            .relative()
            .flex_shrink_0()
            .size(px(SIZE))
            .when(disabled, |this| {
                this.cursor(CursorStyle::OperationNotAllowed)
            })
            .when(!disabled, |this| {
                let toggle = toggle.clone();
                this.on_click(move |event, window, cx| {
                    // Só o Espaço alterna; o Enter segue para o formulário.
                    let enter = matches!(
                        event,
                        ClickEvent::Keyboard(key) if key.button == KeyboardButton::Enter
                    );
                    if !enter {
                        toggle(window, cx);
                    }
                })
            })
            .child(mark.element())
            .child({
                let bounds = bounds.clone();
                canvas(move |b, _, _| bounds.set(Some(b)), |_, _, _, _| {})
                    .absolute()
                    .size_full()
            });
        let wrapper = SwitchLabel {
            id: (self.id, "label").into(),
            toggle: (!disabled).then_some(toggle),
            focus,
            control: bounds,
            motion: None,
            count: Rc::default(),
        };
        match (self.label_layout, self.label) {
            (Some(layout), _) => layout(control.into_any_element(), wrapper, checked),
            (None, Some(label)) => {
                wrapper.wrap(crate::label::Label::empty().child(control).child(label))
            }
            (None, None) => div().flex_shrink_0().child(control).into_any_element(),
        }
    }
}
