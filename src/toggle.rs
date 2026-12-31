//! Toggle — `apps/ui/registry/default/ui/toggle.tsx` do coss ui.
//!
//! Botão de dois estados (`aria-pressed`). Pressionado, ganha o fundo
//! `bg-input/64` (`bg-input` no contorno escuro). O foco, o teclado e o
//! bloqueio quando desabilitado vêm do `Button` do `gpui-base`.
//!
//! ```ignore
//! Toggle::new("bold").icon(IconName::Bold).pressed(bold).on_change(|pressed, _, cx| { ... });
//! Toggle::new("italic").icon(IconName::Italic); // estado próprio, começa solto
//! ```

use std::rc::Rc;

use crate::icon::{Icon, IconName};
use crate::kit::{
    AnyElement, App, BoxShadow, ElementId, FocusHandle, FontWeight, Hsla, InteractiveElement,
    IntoElement, ParentElement, RenderOnce, SharedString, StatefulInteractiveElement as _,
    StyleRefinement, Styled, Window, base::StyledExt as _, div, hsla, prelude::FluentBuilder as _,
    px,
};
use crate::style::{edge_highlight, reflection, shadow_xs};
use crate::theme::{ActiveTheme, radius, with_alpha};

/// `disabled:opacity-64`.
const DISABLED_OPACITY: f32 = 0.64;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToggleVariant {
    /// Sem borda (`border-transparent`).
    #[default]
    Default,
    /// Com borda e sombra, como o botão de contorno.
    Outline,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToggleSize {
    Sm,
    #[default]
    Default,
    Lg,
}

impl ToggleSize {
    /// (altura e largura mínima, padding horizontal) de desktop.
    pub const fn metrics(self) -> (f32, f32) {
        match self {
            // `sm:h-7 sm:min-w-7 px-[calc(--spacing(1.5)-1px)]`
            Self::Sm => (28., 5.),
            // `sm:h-8 sm:min-w-8 px-[calc(--spacing(2)-1px)]`
            Self::Default => (32., 7.),
            // `sm:h-9 sm:min-w-9 px-[calc(--spacing(2.5)-1px)]`
            Self::Lg => (36., 9.),
        }
    }
}

enum Part {
    Icon(IconName),
    Label(SharedString),
    Element(AnyElement),
}

type ChangeHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Toggle {
    id: ElementId,
    variant: ToggleVariant,
    size: ToggleSize,
    parts: Vec<Part>,
    pressed: Option<bool>,
    default_pressed: bool,
    disabled: bool,
    accessibility_label: Option<SharedString>,
    on_change: Option<ChangeHandler>,
    pub(crate) segment: Option<crate::group::Segment>,
    /// Foco dado por quem agrupa (Toggle Group); sem ele, um próprio.
    pub(crate) focus: Option<FocusHandle>,
    /// Entra na ordem do Tab (num Toggle Group, só o item destacado).
    pub(crate) tab_stop: bool,
    style: StyleRefinement,
    pressed_surface: Option<(Hsla, Hsla)>,
    gap: Option<f32>,
    radius: Option<f32>,
}

impl Toggle {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            variant: ToggleVariant::Default,
            size: ToggleSize::Default,
            parts: Vec::new(),
            pressed: None,
            default_pressed: false,
            disabled: false,
            accessibility_label: None,
            on_change: None,
            segment: None,
            focus: None,
            tab_stop: true,
            style: StyleRefinement::default(),
            pressed_surface: None,
            gap: None,
            radius: None,
        }
    }

    /// Um elemento qualquer no conteúdo, depois do ícone e do texto.
    pub fn child(mut self, element: impl IntoElement) -> Self {
        self.parts.push(Part::Element(element.into_any_element()));
        self
    }

    /// `rounded-*` do `className` (com o `before:rounded-*` do reflexo).
    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = Some(radius);
        self
    }

    /// `gap-*` do `className` (padrão `gap-2`).
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = Some(gap);
        self
    }

    /// `data-pressed:border-* data-pressed:bg-*` do `className`: borda e fundo
    /// quando pressionado (o `ChatReactionChip` usa `primary/48` e
    /// `primary/12`).
    pub fn pressed_surface(mut self, border: Hsla, background: Hsla) -> Self {
        self.pressed_surface = Some((border, background));
        self
    }

    pub fn variant(mut self, variant: ToggleVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: ToggleSize) -> Self {
        self.size = size;
        self
    }

    /// Ícone de 16 px a 80%.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.parts.push(Part::Icon(icon));
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.parts.push(Part::Label(label.into()));
        self
    }

    /// Estado controlado pela aplicação.
    pub fn pressed(mut self, pressed: bool) -> Self {
        self.pressed = Some(pressed);
        self
    }

    /// Estado inicial quando o Toggle guarda o próprio estado.
    pub fn default_pressed(mut self, pressed: bool) -> Self {
        self.default_pressed = pressed;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Nome lido por leitores de tela (obrigatório só com ícone).
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Recebe o novo estado a cada clique.
    pub fn on_change(mut self, handler: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Posição dentro de um [`crate::Group`], montada com [`crate::Group::custom`].
    pub fn segment(mut self, segment: crate::group::Segment) -> Self {
        self.segment = Some(segment);
        self
    }
}

impl RenderOnce for Toggle {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let (height, padding) = self.size.metrics();
        let corner = self.radius.unwrap_or(radius::LG).min(height / 2.);
        let own = window.use_keyed_state((self.id.clone(), "pressed"), cx, {
            let default = self.default_pressed;
            move |_, _| default
        });
        let pressed = self.pressed.unwrap_or(*own.read(cx));
        let outline = self.variant == ToggleVariant::Outline;
        let focus = self.focus.clone().unwrap_or_else(|| {
            window
                .use_keyed_state((self.id.clone(), "focus"), cx, |_, cx| cx.focus_handle())
                .read(cx)
                .clone()
        });
        // `focus-visible:ring-2 ring-offset-1` com `transition-shadow`: o anel
        // cresce em 150 ms.
        let focus_visible =
            !self.disabled && focus.is_focused(window) && window.last_input_was_keyboard();
        let ring =
            crate::field::focus_progress((self.id.clone(), "ring"), focus_visible, window, cx);

        let fg = if pressed {
            theme.accent_foreground
        } else {
            theme.foreground
        };
        let pressed_surface = self.pressed_surface.filter(|_| pressed);
        let bg = match (outline, theme.is_dark, pressed) {
            // `dark:data-pressed:bg-input`
            (true, true, true) => Some(theme.input),
            (_, _, true) => Some(with_alpha(theme.input, 0.64)),
            (true, true, false) => Some(with_alpha(theme.input, 0.32)),
            (true, false, false) => Some(theme.background),
            (false, _, false) => None,
        };
        let hover_bg = if outline && theme.is_dark {
            with_alpha(theme.input, 0.64)
        } else {
            theme.accent
        };
        let icon_color = with_alpha(fg, 0.8);
        // O nome vem do texto, como no navegador.
        let name = self.accessibility_label.clone().or_else(|| {
            let texts = self.parts.iter().filter_map(|part| match part {
                Part::Label(text) => Some(text.as_ref()),
                _ => None,
            });
            let name = texts.collect::<Vec<_>>().join(" ");
            (!name.trim().is_empty()).then(|| name.into())
        });
        let parts: Vec<AnyElement> = self
            .parts
            .into_iter()
            .map(|part| match part {
                Part::Icon(icon) => div()
                    .mx(px(-2.))
                    .flex_shrink_0()
                    .child(Icon::new(icon).size(16.).color(icon_color))
                    .into_any_element(),
                Part::Label(text) => div().child(text).into_any_element(),
                Part::Element(element) => element,
            })
            .collect();
        let on_change = self.on_change;
        let controlled = self.pressed.is_some();
        let disabled = self.disabled;
        let segment = self.segment;
        // Contorno: `shadow-xs/5` → `[:disabled,:active,[data-pressed]]:shadow-none`
        // com o `transition-shadow` (150 ms); o reflexo do `::before` troca na
        // hora (a transição é do botão, não do `::before`).
        let press = crate::button::Press::new(&self.id, pressed, disabled, window, cx);
        let shadows: Vec<BoxShadow> = if outline && !disabled {
            shadow_xs(0.05)
                .iter()
                .map(|shadow| {
                    crate::button::lerp_shadow(
                        shadow,
                        &crate::button::no_shadow(shadow.inset),
                        press.t,
                    )
                })
                // A que já sumiu (`shadow-none` no fim da transição) não pinta.
                .filter(|shadow| shadow.color.a > 0.)
                .collect()
        } else {
            Vec::new()
        };
        // O `className` (`shadow-none` do chip de reação) troca o `shadow-xs`
        // também sob o anel do foco.
        let shadows = self.style.box_shadow.clone().unwrap_or(shadows);
        // `not-disabled:not-active:not-data-pressed:before:shadow-[…]` (6% no
        // escuro, 4% preto no claro) e, só no escuro,
        // `dark:not-disabled:not-data-pressed:before:shadow-[0_-1px_white/2%]`,
        // que fica sozinho enquanto o mouse aperta: o mesmo reflexo com 1/3
        // da opacidade.
        let highlight = (outline
            && !disabled
            && !pressed
            && (!press.down || theme.is_dark)
            && segment.is_none_or(|segment| segment.shows_highlight(theme.is_dark)))
        .then(|| {
            let highlight = if press.down {
                reflection(corner, -1., hsla(0., 0., 1., 0.02))
            } else {
                edge_highlight(&theme, corner, 0.04)
            };
            match segment {
                Some(segment) => segment.apply_before(highlight),
                None => highlight,
            }
        });
        // `focus-visible:ring-2`: o anel entra na mesma `box-shadow`, com o
        // `shadow-xs` que continua.
        let ring_only = crate::style::focus_ring_at(&theme, ring);
        let focus_ring: Vec<BoxShadow> = ring_only
            .iter()
            .cloned()
            .chain(shadows.iter().cloned())
            .collect();
        let show_ring = ring > 0.;

        crate::kit::base::Button::new(self.id)
            .track_focus(&focus)
            .tab_stop(self.tab_stop)
            .disabled(disabled)
            .aria_toggled(pressed.into())
            .when_some(name, |this, name| this.accessibility_label(name))
            .relative()
            .flex_shrink_0()
            .h(px(height))
            .min_w(px(height))
            .px(px(padding))
            .gap(px(8.))
            .rounded(px(corner))
            .border_1()
            .border_color(match pressed_surface {
                Some((border, _)) => border,
                None if outline => theme.input,
                None => crate::kit::hsla(0., 0., 0., 0.),
            })
            .when_some(self.segment, |this, segment| segment.apply(this))
            .when_some(pressed_surface.map(|(_, bg)| bg).or(bg), |this, bg| {
                this.bg(bg)
            })
            .text_color(fg)
            .text_size(px(14.))
            .font_weight(FontWeight::MEDIUM)
            .whitespace_nowrap()
            .when(!shadows.is_empty(), |this| this.shadow(shadows))
            .children(highlight)
            .map(|this| press.track(this))
            // O `className` vale por cima (`shadow-none`, `h-6`...).
            .refine_style(&self.style)
            .when(disabled, |this| this.opacity(DISABLED_OPACITY))
            .when(!disabled, |this| {
                this.cursor_pointer()
                    .when(!pressed, |this| this.hover(move |s| s.bg(hover_bg)))
            })
            // Num grupo, o anel vai por cima dos vizinhos (`*:focus-visible:z-10`).
            .when(show_ring, |this| match segment {
                Some(segment) => {
                    // A caixa da borda do item: o grupo tira a borda dos lados
                    // encostados, e o anel acompanha a caixa (sem o -1 px
                    // desses lados).
                    let edge = |joined: bool| px(if joined { 0. } else { -1. });
                    let (top, right, bottom, left) = match segment.orientation {
                        crate::separator::Orientation::Horizontal => (
                            edge(false),
                            edge(segment.has_next),
                            edge(false),
                            edge(segment.has_previous),
                        ),
                        crate::separator::Orientation::Vertical => (
                            edge(segment.has_previous),
                            edge(false),
                            edge(segment.has_next),
                            edge(false),
                        ),
                    };
                    this.child(
                        crate::kit::deferred(
                            div()
                                .absolute()
                                .top(top)
                                .right(right)
                                .bottom(bottom)
                                .left(left)
                                .rounded(px(corner))
                                .map(|this| segment.apply_corners(this))
                                .shadow(ring_only),
                        )
                        .with_priority(crate::field::GROUP_RING_PRIORITY),
                    )
                }
                None => this.shadow(focus_ring),
            })
            .when(!disabled, |this| {
                this.on_click(move |_, window, cx| {
                    // Lido na hora: dois cliques antes de redesenhar alternam duas vezes.
                    let next = if controlled {
                        !pressed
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
                })
            })
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap(px(self.gap.unwrap_or(8.)))
                    .children(parts),
            )
    }
}

impl Styled for Toggle {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}
