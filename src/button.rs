//! Button — `apps/ui/registry/default/ui/button.tsx` do coss ui.
//!
//! Mesmas variantes e tamanhos do original, com as medidas de tela de desktop
//! (as classes `sm:` do Tailwind). O comportamento — foco, teclado (Enter e
//! Espaço), acessibilidade e bloqueio quando desabilitado — vem do
//! `Button` sem estilo do `gpui-base`, o equivalente ao Base UI.
//!
//! Diferenças conhecidas em relação ao CSS original:
//! - o reflexo `before:shadow` das variantes de contorno é desenhado como
//!   sombra interna de 1 px (no CSS ele fica sobre a faixa da borda);
//! - o anel de foco (`ring-2 ring-offset-1`) é feito com sombras externas.
//!
//! Extensão (não existe no coss ui): [`Button::corners`], um raio por canto,
//! para o botão de tocar encostado no balão de um áudio do chat (cantos
//! concêntricos com o balão, `crate::chat_media`).

use std::rc::Rc;

use crate::icon::{Icon, IconName};
use crate::kit::{
    AnyElement, App, BoxShadow, ClickEvent, ElementId, FontWeight, Hsla, InteractiveElement,
    IntoElement, ParentElement, RenderOnce, Role, SharedString, StatefulInteractiveElement, Styled,
    Window, div, hsla, point, prelude::FluentBuilder as _, px,
};
use crate::spinner::Spinner;
use crate::theme::{ActiveTheme, Theme, group_opacity, over, radius};

/// `disabled:opacity-64`.
const DISABLED_OPACITY: f32 = 0.64;
/// `[&_svg:not([class*='opacity-'])]:opacity-80`.
const ICON_OPACITY: f32 = 0.8;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonVariant {
    #[default]
    Default,
    Destructive,
    DestructiveOutline,
    Ghost,
    Link,
    Outline,
    Secondary,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonSize {
    Xs,
    Sm,
    #[default]
    Default,
    Lg,
    Xl,
    IconXs,
    IconSm,
    Icon,
    IconLg,
    IconXl,
}

/// Medidas de um tamanho, em px.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ButtonMetrics {
    pub height: f32,
    /// `None` nos tamanhos de ícone: largura igual à altura.
    pub padding_x: Option<f32>,
    pub gap: f32,
    pub radius: f32,
    pub text_size: f32,
    pub icon_size: f32,
}

impl ButtonSize {
    /// Classes do `buttonVariants` com o prefixo `sm:` aplicado. O padding é
    /// `calc(--spacing(n) - 1px)`, descontando a borda de 1 px.
    pub const fn metrics(self) -> ButtonMetrics {
        const fn text(height: f32, padding_x: f32, gap: f32) -> ButtonMetrics {
            ButtonMetrics {
                height,
                padding_x: Some(padding_x),
                gap,
                radius: radius::LG,
                text_size: 14.,
                icon_size: 16.,
            }
        }
        const fn icon(height: f32) -> ButtonMetrics {
            ButtonMetrics {
                height,
                padding_x: None,
                gap: 8.,
                radius: radius::LG,
                text_size: 14.,
                icon_size: 16.,
            }
        }
        match self {
            Self::Xs => ButtonMetrics {
                radius: radius::MD,
                text_size: 12.,
                icon_size: 14.,
                ..text(24., 7., 4.)
            },
            Self::Sm => text(28., 9., 6.),
            Self::Default => text(32., 11., 8.),
            Self::Lg => text(36., 13., 8.),
            Self::Xl => ButtonMetrics {
                text_size: 16.,
                icon_size: 18.,
                ..text(40., 15., 8.)
            },
            Self::IconXs => ButtonMetrics {
                radius: radius::MD,
                icon_size: 14.,
                ..icon(24.)
            },
            Self::IconSm => icon(28.),
            Self::Icon => icon(32.),
            Self::IconLg => icon(36.),
            Self::IconXl => ButtonMetrics {
                icon_size: 18.,
                ..icon(40.)
            },
        }
    }
}

/// Cores resolvidas de uma variante.
struct VariantStyle {
    bg: Option<Hsla>,
    border: Hsla,
    fg: Hsla,
    hover_bg: Option<Hsla>,
    hover_border: Option<Hsla>,
    active_bg: Option<Hsla>,
    /// `shadow-xs` (0 1px 2px) na cor indicada.
    shadow: Option<Hsla>,
    /// Reflexo interno de 1 px: (deslocamento vertical, cor) em repouso e pressionado.
    highlight: Option<(f32, Hsla)>,
    active_highlight: Option<(f32, Hsla)>,
    underline_on_hover: bool,
}

fn white(alpha: f32) -> Hsla {
    hsla(0., 0., 1., alpha)
}

fn black(alpha: f32) -> Hsla {
    hsla(0., 0., 0., alpha)
}

fn scale_alpha(color: Hsla, factor: f32) -> Hsla {
    Hsla {
        a: color.a * factor,
        ..color
    }
}

impl ButtonVariant {
    fn style(self, t: &Theme) -> VariantStyle {
        let transparent = hsla(0., 0., 0., 0.);
        let base = VariantStyle {
            bg: None,
            border: transparent,
            fg: t.foreground,
            hover_bg: None,
            hover_border: None,
            active_bg: None,
            shadow: None,
            highlight: None,
            active_highlight: None,
            underline_on_hover: false,
        };
        // Contornos: `bg-popover` no claro, `bg-input/32` no escuro.
        let outline_bg = if t.is_dark {
            scale_alpha(t.input, 0.32)
        } else {
            t.popover
        };
        let outline_highlight = if t.is_dark {
            (1., white(0.06))
        } else {
            (-1., black(0.04))
        };
        match self {
            Self::Default => VariantStyle {
                bg: Some(t.primary),
                border: t.primary,
                fg: t.primary_foreground,
                hover_bg: Some(scale_alpha(t.primary, 0.9)),
                active_bg: Some(scale_alpha(t.primary, 0.9)),
                shadow: Some(scale_alpha(t.primary, 0.24)),
                highlight: Some((1., white(0.16))),
                active_highlight: Some((1., black(0.08))),
                ..base
            },
            Self::Destructive => VariantStyle {
                bg: Some(t.destructive),
                border: t.destructive,
                fg: white(1.),
                hover_bg: Some(scale_alpha(t.destructive, 0.9)),
                active_bg: Some(scale_alpha(t.destructive, 0.9)),
                shadow: Some(scale_alpha(t.destructive, 0.24)),
                highlight: Some((1., white(0.16))),
                active_highlight: Some((1., black(0.08))),
                ..base
            },
            Self::Outline => VariantStyle {
                bg: Some(outline_bg),
                border: t.input,
                fg: t.foreground,
                hover_bg: Some(if t.is_dark {
                    scale_alpha(t.input, 0.64)
                } else {
                    scale_alpha(t.accent, 0.5)
                }),
                active_bg: Some(if t.is_dark {
                    scale_alpha(t.input, 0.64)
                } else {
                    scale_alpha(t.accent, 0.5)
                }),
                shadow: Some(black(0.05)),
                highlight: Some(outline_highlight),
                ..base
            },
            Self::DestructiveOutline => VariantStyle {
                bg: Some(outline_bg),
                border: t.input,
                fg: t.destructive_foreground,
                // `hover:bg-destructive/4 … dark:bg-input/32`: no escuro o
                // `dark:` vence (o site mede o fundo neutro no hover e
                // apertado; achado da comparação numérica).
                hover_bg: Some(if t.is_dark {
                    outline_bg
                } else {
                    scale_alpha(t.destructive, 0.04)
                }),
                hover_border: Some(scale_alpha(t.destructive, 0.32)),
                active_bg: Some(if t.is_dark {
                    outline_bg
                } else {
                    scale_alpha(t.destructive, 0.04)
                }),
                shadow: Some(black(0.05)),
                highlight: Some(outline_highlight),
                ..base
            },
            Self::Secondary => VariantStyle {
                bg: Some(t.secondary),
                fg: t.secondary_foreground,
                hover_bg: Some(scale_alpha(t.secondary, 0.9)),
                active_bg: Some(scale_alpha(t.secondary, 0.8)),
                ..base
            },
            Self::Ghost => VariantStyle {
                hover_bg: Some(t.accent),
                active_bg: Some(t.accent),
                ..base
            },
            Self::Link => VariantStyle {
                underline_on_hover: true,
                ..base
            },
        }
    }
}

/// Partes do conteúdo, na ordem em que foram adicionadas.
enum Part {
    /// O ícone e, se o `className` do ícone der outro, o tamanho
    /// (`size-3.5`); sem tamanho, o do botão.
    Icon(IconName, Option<f32>),
    Spinner,
    Label(SharedString),
    /// Outro componente dentro do botão, como o `<Badge>` do exemplo
    /// "With Popup" do Group.
    Element(AnyElement),
}

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

thread_local! {
    /// `data-pressed` vindo do componente que usa o botão como gatilho
    /// (ver [`PressedScope`]).
    static TRIGGER_PRESSED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Consome a marca de gatilho aberto ([`PressedScope`]): o primeiro botão
/// desenhado dentro do gatilho de um Menu aberto recebe `true`.
pub(crate) fn take_trigger_pressed() -> bool {
    TRIGGER_PRESSED.with(|cell| cell.replace(false))
}

/// Envolve o gatilho de um Menu: enquanto o menu está aberto, o primeiro
/// [`Button`] dentro dele aparece pressionado, como o `data-pressed` que o
/// `Menu.Trigger` do Base UI põe no elemento do `render`.
pub(crate) struct PressedScope {
    pub pressed: bool,
    pub child: AnyElement,
}

impl crate::kit::Element for PressedScope {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&crate::kit::GlobalElementId>,
        _: Option<&crate::kit::InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (crate::kit::LayoutId, ()) {
        // O botão é desenhado (`render`) dentro do layout do filho.
        let previous = TRIGGER_PRESSED.with(|cell| cell.replace(self.pressed));
        let layout = self.child.request_layout(window, cx);
        TRIGGER_PRESSED.with(|cell| cell.set(previous));
        (layout, ())
    }

    fn prepaint(
        &mut self,
        _: Option<&crate::kit::GlobalElementId>,
        _: Option<&crate::kit::InspectorElementId>,
        _: crate::kit::Bounds<crate::kit::Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&crate::kit::GlobalElementId>,
        _: Option<&crate::kit::InspectorElementId>,
        _: crate::kit::Bounds<crate::kit::Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.paint(window, cx);
    }
}

/// Botão do coss ui.
///
/// ```ignore
/// Button::new("save").label("Salvar");
/// Button::new("add").size(ButtonSize::Icon).icon(IconName::Plus).accessibility_label("Add");
/// Button::new("download").icon(IconName::Download).label("Download");
/// Button::new("submit").loading(true).label("Submit");
/// ```
#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    variant: ButtonVariant,
    size: ButtonSize,
    parts: Vec<Part>,
    disabled: bool,
    loading: bool,
    href: Option<SharedString>,
    accessibility_label: Option<SharedString>,
    on_click: Option<ClickHandler>,
    surface: Option<Hsla>,
    radius: Option<f32>,
    corners: Option<crate::kit::Corners<crate::kit::Pixels>>,
    gap: Option<f32>,
    segment: Option<crate::group::Segment>,
    pressed: bool,
    in_input_group: bool,
    justify_start: bool,
}

impl Button {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            variant: ButtonVariant::Default,
            size: ButtonSize::Default,
            parts: Vec::new(),
            disabled: false,
            loading: false,
            href: None,
            accessibility_label: None,
            on_click: None,
            surface: None,
            radius: None,
            corners: None,
            gap: None,
            segment: None,
            pressed: false,
            in_input_group: false,
            justify_start: false,
        }
    }

    /// `className="justify-start"`: o conteúdo no começo do botão, não no
    /// centro (os links de menu do `p-drawer-11`, num botão esticado).
    pub fn justify_start(mut self) -> Self {
        self.justify_start = true;
        self
    }

    /// `data-pressed`: o visual de pressionado fixo, como o de um gatilho de
    /// menu aberto (o Menu já faz isso sozinho com o botão que recebe).
    /// Botão dentro de um Input Group (`in-data-[slot=input-group]`): o
    /// `icon-xs` mantém o ícone de 16 px em vez de 14. O `InputGroupAddon`
    /// aplica sozinho; chame à mão quando o botão vai dentro de um Tooltip ou
    /// Menu no complemento.
    pub fn in_input_group(mut self) -> Self {
        self.in_input_group = true;
        self
    }

    pub fn pressed(mut self, pressed: bool) -> Self {
        self.pressed = pressed;
        self
    }

    /// Espaço entre ícone e texto no lugar do padrão do tamanho, como
    /// `className="gap-2"`.
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = Some(gap);
        self
    }

    /// Raio dos cantos no lugar do padrão do tamanho, como
    /// `className="rounded-full"` (`radius(f32::INFINITY)`).
    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = Some(radius);
        self
    }

    /// Extensão: um raio por canto (o anel do foco acompanha).
    pub fn corners(mut self, corners: crate::kit::Corners<crate::kit::Pixels>) -> Self {
        self.corners = Some(corners);
        self
    }

    /// Posição dentro de um [`crate::Group`]: tira o canto e a borda dos lados
    /// que encostam no vizinho. O Group faz isso sozinho; use direto só ao
    /// montar um item com [`crate::Group::custom`].
    pub fn segment(mut self, segment: crate::group::Segment) -> Self {
        self.segment = Some(segment);
        self
    }

    /// Cor da superfície onde o botão está (padrão: `--background`). Usada
    /// para calcular o estado desabilitado igual ao navegador; veja
    /// [`crate::theme::group_opacity`].
    pub fn surface(mut self, surface: Hsla) -> Self {
        self.surface = Some(surface);
        self
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    /// Texto do botão.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.parts.push(Part::Label(label.into()));
        self
    }

    /// Ícone Lucide, no tamanho do botão e com 80% de opacidade
    /// (`[&_svg:not([class*='size-'])]:size-4` e
    /// `[&_svg:not([class*='opacity-'])]:opacity-80`). Ícone dentro de botão
    /// entra sempre por aqui, nunca como filho solto (trava
    /// `icons_in_buttons_use_button_icon`).
    pub fn icon(mut self, icon: IconName) -> Self {
        self.parts.push(Part::Icon(icon, None));
        self
    }

    /// Ícone com o tamanho do `className` dele (`<SmilePlusIcon
    /// className="size-3.5" />` = 14), ainda com 80% de opacidade.
    pub fn icon_sized(mut self, icon: IconName, size: f32) -> Self {
        self.parts.push(Part::Icon(icon, Some(size)));
        self
    }

    /// Outro elemento como conteúdo, na ordem em que foi adicionado (os
    /// filhos do `<Button>` do original), como um [`crate::Badge`].
    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.parts.push(Part::Element(child.into_any_element()));
        self
    }

    /// Spinner como conteúdo (composição manual de carregamento).
    pub fn spinner(mut self) -> Self {
        self.parts.push(Part::Spinner);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Mostra o spinner por cima, esconde o conteúdo sem mudar a largura e
    /// desabilita o botão.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// Faz o botão funcionar como link: o clique abre o endereço.
    pub fn href(mut self, href: impl Into<SharedString>) -> Self {
        self.href = Some(href.into());
        self
    }

    /// Nome lido por leitores de tela (obrigatório em botões só com ícone).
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

fn inset_line(offset_y: f32, color: Hsla) -> BoxShadow {
    BoxShadow {
        color,
        offset: point(px(0.), px(offset_y)),
        blur_radius: px(0.),
        spread_radius: px(0.),
        inset: true,
    }
}

impl RenderOnce for Button {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let mut metrics = self.size.metrics();
        if self.in_input_group && self.size == ButtonSize::IconXs {
            metrics.icon_size = 16.;
        }
        let gap = self.gap.unwrap_or(metrics.gap);
        let style = self.variant.style(&theme);
        let disabled = self.disabled || self.loading;
        let loading = self.loading;
        let pressed = self.pressed || take_trigger_pressed();
        // O reflexo (`::before`) some nos itens de dentro de um grupo vertical.
        let highlight = self
            .segment
            .is_none_or(|segment| segment.shows_highlight(theme.is_dark));

        let mut shadows = Vec::new();
        if !disabled {
            if let Some(color) = style.shadow {
                shadows.push(BoxShadow {
                    color,
                    offset: point(px(0.), px(1.)),
                    blur_radius: px(2.),
                    spread_radius: px(0.),
                    inset: false,
                });
            }
            if let Some((offset, color)) = style.highlight
                && highlight
            {
                shadows.push(inset_line(offset, color));
            }
        }
        let pressed_shadows: Vec<BoxShadow> = style
            .active_highlight
            .filter(|_| highlight)
            .map(|(offset, color)| inset_line(offset, color))
            .into_iter()
            .collect();
        let active_shadows: Vec<BoxShadow> = style
            .active_highlight
            .filter(|_| highlight)
            .map(|(offset, color)| inset_line(offset, color))
            .into_iter()
            .collect();
        // `focus-visible:ring-*`: no CSS o anel entra na mesma `box-shadow`
        // junto do `inset-shadow` e do `shadow-xs`, que continuam (achado da
        // comparação numérica: o foco tirava as duas sombras do botão).
        let focus_shadows: Vec<BoxShadow> = crate::style::focus_ring(&theme)
            .into_iter()
            .chain(shadows.iter().cloned())
            .collect();

        // `disabled:opacity-64` é opacidade de grupo; o GPUI aplicaria 64% a
        // cada camada e a borda e o texto ficariam claros demais. Por isso as
        // cores finais são calculadas aqui, já opacas, sem `opacity`.
        let (bg, border, content_color, icon_color) = if disabled {
            let surface = over(self.surface.unwrap_or(theme.background), theme.background);
            let bg_flat = over(style.bg.unwrap_or(hsla(0., 0., 0., 0.)), surface);
            let paint =
                |color: Hsla| group_opacity(over(color, bg_flat), DISABLED_OPACITY, surface);
            (
                style.bg.map(|_| paint(hsla(0., 0., 0., 0.))),
                paint(style.border),
                paint(style.fg),
                paint(scale_alpha(style.fg, ICON_OPACITY)),
            )
        } else {
            (
                style.bg,
                style.border,
                style.fg,
                scale_alpha(style.fg, ICON_OPACITY),
            )
        };
        let parts: Vec<AnyElement> = self
            .parts
            .into_iter()
            .map(|part| match part {
                Part::Icon(name, size) => div()
                    .mx(px(-2.))
                    .flex_shrink_0()
                    .child(
                        Icon::new(name)
                            .size(size.unwrap_or(metrics.icon_size))
                            .color(icon_color),
                    )
                    .into_any_element(),
                Part::Spinner => div()
                    .mx(px(-2.))
                    .flex_shrink_0()
                    .child(Spinner::new().size(metrics.icon_size).color(icon_color))
                    .into_any_element(),
                Part::Label(text) => div().child(text).into_any_element(),
                Part::Element(element) => element,
            })
            .collect();

        let href = self.href.clone();
        let on_click = self.on_click;
        let is_link = href.is_some();
        let hover_bg = style.hover_bg;
        let hover_border = style.hover_border;
        let active_bg = style.active_bg;
        let underline = style.underline_on_hover;
        let justify_start = self.justify_start;

        crate::kit::base::Button::new(self.id)
            .disabled(disabled)
            .when(is_link, |this| this.role(Role::Link))
            .when_some(self.accessibility_label, |this, label| {
                this.accessibility_label(label)
            })
            .relative()
            .flex_shrink_0()
            .h(px(metrics.height))
            .map(|this| match metrics.padding_x {
                Some(padding) => this.px(px(padding)),
                None => this.w(px(metrics.height)),
            })
            .gap(px(gap))
            .rounded(px(self
                .radius
                .unwrap_or(metrics.radius)
                .min(metrics.height / 2.)))
            .when_some(self.corners, |this, c| {
                this.rounded_tl(c.top_left)
                    .rounded_tr(c.top_right)
                    .rounded_br(c.bottom_right)
                    .rounded_bl(c.bottom_left)
            })
            .border_1()
            .when_some(self.segment, |this, segment| segment.apply(this))
            .border_color(border)
            .when_some(bg, |this, bg| this.bg(bg))
            .text_color(content_color)
            .text_size(px(metrics.text_size))
            .font_weight(FontWeight::MEDIUM)
            .whitespace_nowrap()
            .when(!disabled, |this| this.cursor_pointer())
            .shadow(shadows)
            .when(justify_start, |this| this.justify_start())
            .hover(move |s| {
                let s = match hover_bg {
                    Some(bg) => s.bg(bg),
                    None => s,
                };
                let s = match hover_border {
                    Some(border) => s.border_color(border),
                    None => s,
                };
                if underline { s.text_decoration_1() } else { s }
            })
            .active(move |s| {
                let s = match active_bg {
                    Some(bg) => s.bg(bg),
                    None => s,
                };
                let s = s.shadow(active_shadows);
                if underline { s.text_decoration_1() } else { s }
            })
            .focus_visible(move |s| s.shadow(focus_shadows))
            // `data-pressed`: os mesmos estilos do `:active`.
            .when(pressed, |this| {
                let this = match active_bg {
                    Some(bg) => this.bg(bg),
                    None => this,
                };
                let this = this.shadow(pressed_shadows);
                if underline {
                    this.text_decoration_1()
                } else {
                    this
                }
            })
            .when(!disabled, |this| {
                this.on_click(move |event, window, cx| {
                    if let Some(href) = &href {
                        cx.open_url(href);
                    }
                    if let Some(on_click) = &on_click {
                        on_click(event, window, cx);
                    }
                })
            })
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .when(justify_start, |this| this.justify_start())
                    .gap(px(gap))
                    .when(loading, |this| this.invisible())
                    .children(parts),
            )
            .when(loading, |this| {
                this.child(
                    div()
                        .absolute()
                        .inset_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(Spinner::new().size(metrics.icon_size).color(content_color)),
                )
            })
    }
}
