//! Badge — `apps/ui/registry/default/ui/badge.tsx` do coss ui.
//!
//! Mesmas variantes e tamanhos, medidas de desktop. Um Badge com
//! [`Badge::href`] ou [`Badge::on_click`] vira interativo (o `[button&,a&]` do
//! original): ganha cursor, hover e anel de foco.

use std::rc::Rc;

use crate::icon::{Icon, IconName};
use crate::kit::{
    AnyElement, App, ClickEvent, ElementId, FontWeight, Hsla, InteractiveElement, IntoElement,
    ParentElement, RenderOnce, Role, SharedString, StatefulInteractiveElement as _,
    StyleRefinement, Styled, Window, base::StyledExt as _, div, hsla, prelude::FluentBuilder as _,
    px,
};
use crate::theme::{ActiveTheme, Theme, group_opacity, over, radius, with_alpha};

/// `[&_svg:not([class*='opacity-'])]:opacity-80`.
const ICON_OPACITY: f32 = 0.8;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BadgeVariant {
    #[default]
    Default,
    Destructive,
    Error,
    Info,
    Outline,
    Secondary,
    Success,
    Warning,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BadgeSize {
    Sm,
    #[default]
    Default,
    Lg,
}

/// Medidas de um tamanho, em px.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BadgeMetrics {
    /// Altura e largura mínima.
    pub height: f32,
    /// `px-[calc(--spacing(n)-1px)]`, descontando a borda transparente.
    pub padding_x: f32,
    pub radius: f32,
    pub text_size: f32,
    /// A altura da linha que o tamanho define; `None` herda a de fora (o
    /// `text-[.625rem]` do `sm` só muda a fonte, como no CSS).
    pub line_height: Option<f32>,
    pub icon_size: f32,
}

impl BadgeSize {
    pub const fn metrics(self) -> BadgeMetrics {
        match self {
            // `rounded-[.25rem] px-[calc(--spacing(1)-1px)] sm:h-4 sm:min-w-4 sm:text-[.625rem]`
            Self::Sm => BadgeMetrics {
                height: 16.,
                padding_x: 3.,
                radius: 4.,
                text_size: 10.,
                line_height: None,
                icon_size: 12.,
            },
            // `rounded-sm px-[calc(--spacing(1)-1px)] sm:h-4.5 sm:min-w-4.5 sm:text-xs`
            Self::Default => BadgeMetrics {
                height: 18.,
                padding_x: 3.,
                radius: radius::SM,
                text_size: 12.,
                line_height: Some(16.), // text-xs
                icon_size: 12.,
            },
            // `px-[calc(--spacing(1.5)-1px)] sm:h-5.5 sm:min-w-5.5 sm:text-sm`
            Self::Lg => BadgeMetrics {
                height: 22.,
                padding_x: 5.,
                radius: radius::SM,
                text_size: 14.,
                line_height: Some(20.), // text-sm
                icon_size: 12.,
            },
        }
    }
}

struct VariantStyle {
    bg: Hsla,
    border: Hsla,
    fg: Hsla,
    /// Fundo no hover quando o Badge é link ou botão.
    hover_bg: Option<Hsla>,
}

impl BadgeVariant {
    fn style(self, t: &Theme) -> VariantStyle {
        let transparent = hsla(0., 0., 0., 0.);
        // `bg-<cor>/8 dark:bg-<cor>/16`
        let tint = |color: Hsla| with_alpha(color, if t.is_dark { 0.16 } else { 0.08 });
        match self {
            Self::Default => VariantStyle {
                bg: t.primary,
                border: transparent,
                fg: t.primary_foreground,
                hover_bg: Some(with_alpha(t.primary, 0.9)),
            },
            Self::Destructive => VariantStyle {
                bg: t.destructive,
                border: transparent,
                fg: hsla(0., 0., 1., 1.),
                hover_bg: Some(with_alpha(t.destructive, 0.9)),
            },
            Self::Error => VariantStyle {
                bg: tint(t.destructive),
                border: transparent,
                fg: t.destructive_foreground,
                hover_bg: None,
            },
            Self::Info => VariantStyle {
                bg: tint(t.info),
                border: transparent,
                fg: t.info_foreground,
                hover_bg: None,
            },
            Self::Success => VariantStyle {
                bg: tint(t.success),
                border: transparent,
                fg: t.success_foreground,
                hover_bg: None,
            },
            Self::Warning => VariantStyle {
                bg: tint(t.warning),
                border: transparent,
                fg: t.warning_foreground,
                hover_bg: None,
            },
            Self::Outline => VariantStyle {
                bg: if t.is_dark {
                    with_alpha(t.input, 0.32)
                } else {
                    t.background
                },
                border: t.input,
                fg: t.foreground,
                hover_bg: Some(if t.is_dark {
                    with_alpha(t.input, 0.48)
                } else {
                    with_alpha(t.accent, 0.5)
                }),
            },
            Self::Secondary => VariantStyle {
                bg: t.secondary,
                border: transparent,
                fg: t.secondary_foreground,
                hover_bg: Some(with_alpha(t.secondary, 0.9)),
            },
        }
    }
}

enum Part {
    Icon(IconName),
    Dot(Hsla),
    Label(SharedString),
}

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// Etiqueta curta do coss ui.
///
/// ```ignore
/// Badge::new("new").label("New");
/// Badge::new("ok").variant(BadgeVariant::Success).icon(IconName::Check).label("Verified");
/// Badge::new("docs").href("https://coss.com").label("Link");
/// ```
#[derive(IntoElement)]
pub struct Badge {
    id: ElementId,
    variant: BadgeVariant,
    size: BadgeSize,
    parts: Vec<Part>,
    href: Option<SharedString>,
    on_click: Option<ClickHandler>,
    pressed: Option<bool>,
    radius: Option<f32>,
    /// `opacity-*` de grupo e a superfície opaca por baixo.
    opacity: Option<(f32, Hsla)>,
    style: StyleRefinement,
}

impl Styled for Badge {
    /// O `className` do Badge (posição, `text-*`): aplicado por último, como o
    /// `tailwind-merge`.
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl Badge {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            variant: BadgeVariant::Default,
            size: BadgeSize::Default,
            parts: Vec::new(),
            href: None,
            on_click: None,
            pressed: None,
            radius: None,
            opacity: None,
            style: StyleRefinement::default(),
        }
    }

    /// `className="opacity-N"` (opacidade de grupo) sobre a superfície opaca
    /// `surface`. O GPUI aplicaria a opacidade a cada camada e o texto ficaria
    /// mais claro que no navegador; as cores finais saem prontas de
    /// [`crate::theme::group_opacity`].
    pub fn group_opacity(mut self, opacity: f32, surface: Hsla) -> Self {
        self.opacity = Some((opacity, surface));
        self
    }

    /// Raio dos cantos no lugar do padrão, como `className="rounded-full"`
    /// (`radius(f32::INFINITY)`).
    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = Some(radius);
        self
    }

    pub fn variant(mut self, variant: BadgeVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: BadgeSize) -> Self {
        self.size = size;
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.parts.push(Part::Label(label.into()));
        self
    }

    /// Ícone Lucide de 12 px com 80% de opacidade.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.parts.push(Part::Icon(icon));
        self
    }

    /// A bolinha de estado antes do texto, o `<span className="size-1.5
    /// rounded-full bg-*" />` dos exemplos do coss.
    pub fn dot(mut self, color: Hsla) -> Self {
        self.parts.push(Part::Dot(color));
        self
    }

    /// Faz o Badge funcionar como link (`render={<a />}`).
    pub fn href(mut self, href: impl Into<SharedString>) -> Self {
        self.href = Some(href.into());
        self
    }

    /// O leitor de tela ouve se este, entre vários, é o de agora (`aria-pressed`).
    pub(crate) fn pressed(mut self, pressed: bool) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub(crate) fn is_interactive(&self) -> bool {
        self.href.is_some() || self.on_click.is_some()
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Badge {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let metrics = self.size.metrics();
        let mut style = self.variant.style(&theme);
        // `text-*` do `className` troca a cor do texto antes da opacidade.
        let mut refinement = self.style;
        if let Some(color) = refinement.text.color.take() {
            style.fg = color;
        }
        let mut icon_color = with_alpha(style.fg, ICON_OPACITY);
        if let Some((opacity, surface)) = self.opacity {
            let bg_flat = over(style.bg, surface);
            let paint = |color: Hsla| group_opacity(over(color, bg_flat), opacity, surface);
            icon_color = paint(icon_color);
            style.fg = paint(style.fg);
            style.border = paint(style.border);
            style.bg = group_opacity(style.bg, opacity, surface);
        }
        // Só texto: o texto ocupa a área de conteúdo e se centraliza dentro
        // dela. O GPUI arredonda para cima a largura medida de um texto (7,12
        // → 7,5 px num "2" a 200%) e encaixa a caixa centralizada no pixel, o
        // que deslocava o número ~0,5 px para a esquerda do centro do
        // navegador; centralizado por `text-align`, ele usa a largura exata.
        let text_only = self.parts.len() == 1 && matches!(self.parts[0], Part::Label(_));
        // Um botão sem nome não diz nada ao leitor de tela: o nome é o texto dele.
        let name: Vec<&str> = self
            .parts
            .iter()
            .filter_map(|part| match part {
                Part::Label(text) => Some(text.as_ref()),
                _ => None,
            })
            .collect();
        let name = name.join(" ");
        let parts: Vec<AnyElement> = self
            .parts
            .into_iter()
            .map(|part| match part {
                Part::Icon(name) => Icon::new(name)
                    .size(metrics.icon_size)
                    .color(icon_color)
                    .into_any_element(),
                Part::Dot(color) => div()
                    .flex_shrink_0()
                    // gpui: `size-1.5` dos exemplos (`p-table-1`)
                    .size(px(6.))
                    .rounded_full()
                    .bg(color)
                    .into_any_element(),
                Part::Label(text) => div()
                    .when(text_only, |this| this.flex_grow(1.).text_center())
                    .child(text)
                    .into_any_element(),
            })
            .collect();
        let interactive = self.href.is_some() || self.on_click.is_some();
        let href = self.href;
        let on_click = self.on_click;
        let pressed = self.pressed;
        let hover_bg = style.hover_bg;
        // `focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-1`.
        let focus_ring = crate::style::focus_ring(&theme);
        let corner = self
            .radius
            .unwrap_or(metrics.radius)
            .min(metrics.height / 2.);
        // O visual vale para as duas formas: `<span>` ou link/botão.
        fn badge_style<T: Styled + ParentElement>(
            this: T,
            metrics: BadgeMetrics,
            corner: f32,
            style: &VariantStyle,
            parts: Vec<AnyElement>,
        ) -> T {
            let this = match metrics.line_height {
                Some(height) => this.line_height(px(height)),
                None => this,
            };
            this.flex()
                .flex_shrink_0()
                .items_center()
                .justify_center()
                .gap(px(4.))
                .h(px(metrics.height))
                .min_w(px(metrics.height))
                .px(px(metrics.padding_x))
                .rounded(px(corner))
                .border_1()
                .border_color(style.border)
                .bg(style.bg)
                .text_color(style.fg)
                .text_size(px(metrics.text_size))
                .font_weight(FontWeight::MEDIUM)
                .whitespace_nowrap()
                .children(parts)
        }
        if !interactive {
            return badge_style(div().id(self.id), metrics, corner, &style, parts)
                .refine_style(&refinement)
                .into_any_element();
        }
        // `[button&,a&]`: foco, Tab, Enter e Espaço vêm do `Button` do `gpui-base`.
        badge_style(
            crate::kit::base::Button::new(self.id),
            metrics,
            corner,
            &style,
            parts,
        )
        .when(href.is_some(), |this| this.role(Role::Link))
        .when_some(pressed, |this, pressed| this.aria_toggled(pressed.into()))
        .when(!name.is_empty(), |this| this.accessibility_label(name))
        .cursor_pointer()
        .when_some(hover_bg, |this, bg| this.hover(move |s| s.bg(bg)))
        .focus_visible(move |s| s.shadow(focus_ring))
        .on_click(move |event, window, cx| {
            if let Some(href) = &href {
                cx.open_url(href);
            }
            if let Some(on_click) = &on_click {
                on_click(event, window, cx);
            }
        })
        .refine_style(&refinement)
        .into_any_element()
    }
}
