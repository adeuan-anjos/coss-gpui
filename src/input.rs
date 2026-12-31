//! Input — `apps/ui/registry/default/ui/input.tsx` do coss ui.
//!
//! O texto, o cursor, a seleção, o teclado, a área de transferência e a
//! acessibilidade vêm do `InputState` do `gpui-base` (o equivalente ao
//! `Input` do Base UI); este módulo põe por cima o visual do coss ui.
//!
//! ```ignore
//! let email = window.use_keyed_state("email", cx, |window, cx| {
//!     InputState::new(window, cx).placeholder("Email")
//! });
//! Input::new(&email).size(InputSize::Sm);
//! ```

#[allow(unused_imports)]
use crate::engine::prelude::*;
use crate::field::{FrameState, frame, placeholder_color, selection_color};
use crate::kit::base::input::{InputAccessibility, InputEditorStyle, InputState};
use crate::kit::{
    App, Entity, Focusable as _, InteractiveElement, IntoElement, MouseButton, ParentElement,
    RenderOnce, Role, SharedString, Styled, Window, div, prelude::FluentBuilder as _, px,
};
use crate::theme::{ActiveTheme, Theme};

/// Tamanhos do Input (`size` do original), com as medidas de desktop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum InputSize {
    Sm,
    #[default]
    Default,
    Lg,
}

/// Medidas de um tamanho, em px.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InputMetrics {
    /// Altura da área de texto (`sm:h-7.5`), sem a borda de 1 px da moldura.
    pub height: f32,
    /// `px-[calc(--spacing(3)-1px)]`: o −1 px desconta a borda.
    pub padding_x: f32,
}

impl InputSize {
    pub const fn metrics(self) -> InputMetrics {
        match self {
            // `h-7.5 px-[calc(--spacing(2.5)-1px)] sm:h-6.5`
            Self::Sm => InputMetrics {
                height: 26.,
                padding_x: 9.,
            },
            // `h-8.5 px-[calc(--spacing(3)-1px)] sm:h-7.5`
            Self::Default => InputMetrics {
                height: 30.,
                padding_x: 11.,
            },
            // `h-9.5 sm:h-8.5`
            Self::Lg => InputMetrics {
                height: 34.,
                padding_x: 11.,
            },
        }
    }
}

/// Largura de conteúdo de um `<input>` sem largura definida no Chrome
/// (`size="20"`), medida no coss ui com Cal Sans a 14 px. Vale quando o campo
/// fica num pai que se ajusta ao conteúdo, como o [`crate::Group`].
pub const FIT_CONTENT_WIDTH: f32 = 172.;

/// Cores do texto, do placeholder, do cursor e da seleção do tema atual,
/// aplicadas a um estado de texto do `gpui-base`.
pub(crate) fn editor_style(theme: &Theme) -> InputEditorStyle {
    InputEditorStyle {
        foreground: theme.foreground,
        muted_foreground: placeholder_color(theme),
        background: theme.background,
        border: theme.input,
        selection: selection_color(theme),
        // `caret-color: auto` segue a cor do texto.
        caret: theme.foreground,
        ..Default::default()
    }
}

/// Campo de texto de uma linha do coss ui.
#[derive(IntoElement)]
pub struct Input {
    state: Entity<InputState>,
    size: InputSize,
    disabled: bool,
    invalid: bool,
    accessibility_label: Option<SharedString>,
    /// Dentro do Input Group: sem moldura e com o padding decidido pelo grupo.
    pub(crate) unstyled: bool,
    pub(crate) padding: Option<(f32, f32)>,
    pub(crate) padding_y: (f32, f32),
    pub(crate) padding_left: Option<f32>,
    pub(crate) padding_right: Option<f32>,
    segment: Option<crate::group::Segment>,
    pub(crate) fit_content: bool,
    sensitive: bool,
    /// `border-transparent! bg-transparent! shadow-none before:hidden
    /// has-focus-visible:ring-0` (o `CommandInput`): a moldura sem desenho.
    bare: bool,
    /// `rounded-md before:rounded-[calc(var(--radius-md)-1px)]` no `className`.
    radius: Option<f32>,
    /// `has-disabled:opacity-100` (o `ComboboxInput`, que esmaece por fora).
    keep_opacity: bool,
    /// O campo de um popup: o anel cresce quando ele aparece já com o foco.
    grow_ring: bool,
    /// O papel do campo (o Combobox troca).
    access: InputAccess,
}

/// O que um campo diz ao leitor de tela. Sem papel, ele não aparece na árvore.
#[derive(Clone, Copy)]
pub(crate) struct InputAccess {
    pub role: Option<Role>,
    /// `aria-expanded`: se a lista do campo está aberta.
    pub expanded: Option<bool>,
}

impl From<Role> for InputAccess {
    fn from(role: Role) -> Self {
        Self {
            role: Some(role),
            expanded: None,
        }
    }
}

impl Input {
    pub fn new(state: &Entity<InputState>) -> Self {
        Self {
            state: state.clone(),
            size: InputSize::Default,
            disabled: false,
            invalid: false,
            accessibility_label: None,
            unstyled: false,
            padding: None,
            padding_y: (0., 0.),
            padding_left: None,
            padding_right: None,
            segment: None,
            fit_content: false,
            sensitive: false,
            bare: false,
            radius: None,
            keep_opacity: false,
            grow_ring: false,
            access: Role::TextInput.into(),
        }
    }

    pub fn size(mut self, size: InputSize) -> Self {
        self.size = size;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Valor inválido (`aria-invalid`): borda e anel de foco vermelhos.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Largura própria em vez de ocupar a linha toda: o texto ganha
    /// [`FIT_CONTENT_WIDTH`] px, como um `<input>` num pai que se ajusta ao
    /// conteúdo. O [`crate::Group`] liga isso sozinho.
    pub fn fit_content(mut self, fit: bool) -> Self {
        self.fit_content = fit;
        self
    }

    /// Posição dentro de um [`crate::Group`] (o grupo define sozinho).
    pub fn segment(mut self, segment: crate::group::Segment) -> Self {
        self.segment = Some(segment);
        self
    }

    /// Padding à esquerda do texto, no lugar do padrão do tamanho. No Input
    /// Group, `padding_left(0.)` cola o texto num prefixo (`*:[input]:ps-0!`).
    pub fn padding_left(mut self, padding: f32) -> Self {
        self.padding_left = Some(padding);
        self
    }

    /// Padding à direita do texto, no lugar do padrão do tamanho.
    pub fn padding_right(mut self, padding: f32) -> Self {
        self.padding_right = Some(padding);
        self
    }

    /// Conteúdo sensível (senha, código): o valor nunca é entregue aos leitores
    /// de tela, nem quando o texto é mostrado sem máscara.
    pub fn sensitive(mut self, sensitive: bool) -> Self {
        self.sensitive = sensitive;
        self
    }

    /// Nome lido por leitores de tela. Sem ele, vale o placeholder.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// A moldura sem borda, fundo, sombra, reflexo nem anel (o `className`
    /// do `CommandInput`).
    pub(crate) fn bare(mut self, bare: bool) -> Self {
        self.bare = bare;
        self
    }

    /// Raio dos cantos no lugar do `rounded-lg` (`className="rounded-md
    /// before:rounded-[calc(var(--radius-md)-1px)]"`).
    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = Some(radius);
        self
    }

    /// `has-disabled:opacity-100`: desabilitado sem esmaecer (quem está em
    /// volta esmaece).
    pub(crate) fn keep_opacity(mut self) -> Self {
        self.keep_opacity = true;
        self
    }

    /// O campo de um popup que abre com o foco nele: o anel cresce ao abrir.
    pub(crate) fn grow_ring(mut self) -> Self {
        self.grow_ring = true;
        self
    }

    pub(crate) fn access(mut self, access: InputAccess) -> Self {
        self.access = access;
        self
    }

    pub(crate) fn current_size(&self) -> InputSize {
        self.size
    }

    pub(crate) fn is_disabled(&self) -> bool {
        self.disabled
    }

    pub(crate) fn is_invalid(&self) -> bool {
        self.invalid
    }

    pub(crate) fn state(&self) -> &Entity<InputState> {
        &self.state
    }
}

/// Repassa cores, estado desabilitado e acessibilidade ao estado do texto.
pub(crate) fn sync_state<M: crate::kit::base::input::InputModeKind>(
    state: &Entity<crate::kit::base::input::InputBaseState<M>>,
    disabled: bool,
    label: Option<SharedString>,
    access: impl Into<InputAccess>,
    sensitive: bool,
    cx: &mut App,
) {
    let mut style = editor_style(cx.theme());
    style.muted_foreground = crate::engine::undimmed(style.muted_foreground, disabled);
    let access = access.into();
    state.update(cx, |state, cx| {
        state.set_editor_style(style);
        state.set_caret_height(Some(px(crate::field::CARET_HEIGHT)));
        // O campo inteiro fica com 64% de opacidade, como o `opacity-64` do
        // original; o texto não esmaece de novo.
        state.set_dim_when_disabled(false);
        state.set_disabled(disabled, cx);
        let placeholder = state.presentation().placeholder().clone();
        let placeholder = (!placeholder.is_empty()).then_some(placeholder);
        state.set_accessibility(
            InputAccessibility::new(access.role)
                .with_expanded(access.expanded)
                .with_label(label.or_else(|| placeholder.clone()))
                .with_placeholder(placeholder)
                .with_value_exposed(!sensitive),
        );
    });
}

impl RenderOnce for Input {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let metrics = self.size.metrics();
        sync_state(
            &self.state,
            self.disabled,
            self.accessibility_label.clone(),
            self.access,
            self.sensitive,
            cx,
        );
        let focus = self.state.read(cx).focus_handle(cx);
        let focused = focus.is_focused(window);
        let (padding_left, padding_right) = self.padding.unwrap_or((
            self.padding_left.unwrap_or(metrics.padding_x),
            self.padding_right.unwrap_or(metrics.padding_x),
        ));

        // `leading-7.5`: a altura da linha é a altura do campo, e o texto fica
        // centralizado como no navegador.
        let control = div()
            .when(!self.fit_content, |this| this.flex_1().min_w_0())
            .when(self.fit_content, |this| {
                this.flex_none()
                    .w(px(FIT_CONTENT_WIDTH + padding_left + padding_right))
            })
            .pl(px(padding_left))
            .pr(px(padding_right))
            .pt(px(self.padding_y.0))
            .pb(px(self.padding_y.1))
            .line_height(px(metrics.height))
            .text_color(crate::engine::undimmed(theme.foreground, self.disabled))
            .child(div().h(px(metrics.height)).child(self.state.clone()));

        if self.unstyled {
            return control.into_any_element();
        }

        let state = self.state.clone();
        if self.bare {
            // Sem `:focus-visible` desenhado e sem reflexo (só existe em
            // repouso): a moldura do foco, com borda, fundo e sombra
            // trocados por nada.
            return frame(
                &theme,
                FrameState {
                    focused: true,
                    invalid: false,
                    disabled: self.disabled,
                    ring: 0.,
                },
                None,
            )
            .border_color(crate::kit::transparent_black())
            .bg(crate::kit::transparent_black())
            .shadow(Vec::new())
            .map(|this| crate::field::blur_on_outside_click(this, focus))
            .when(!self.disabled, |this| {
                this.cursor_text()
                    .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                        state.update(cx, |state, cx| state.focus(window, cx));
                        window.prevent_default();
                    })
            })
            .child(control)
            .into_any_element();
        }
        crate::field::frame_with_radius(
            &theme,
            FrameState {
                focused,
                invalid: self.invalid,
                disabled: self.disabled,
                ring: crate::field::focus_progress_from(
                    crate::kit::ElementId::NamedInteger(
                        "coss-input-ring".into(),
                        self.state.entity_id().as_u64(),
                    ),
                    focused && !self.grow_ring,
                    focused,
                    window,
                    cx,
                ),
            },
            self.radius.unwrap_or(crate::theme::radius::LG),
            self.segment,
        )
        .when(self.keep_opacity, |this| this.opacity(1.))
        .when(self.fit_content, |this| this.w_auto())
        .map(|this| crate::field::blur_on_outside_click(this, focus))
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
