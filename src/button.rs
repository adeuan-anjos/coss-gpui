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
//!
//! O `className` que os portes passam ao botão vira opção, como no
//! `tailwind-merge` (a classe troca a do componente do mesmo grupo):
//! [`Button::h_auto`] (`h-auto`), [`Button::padding_x`] (`px-5`),
//! [`Button::padding_y`] (`py-2.5`), [`Button::border_x_0`] (`border-x-0`),
//! [`Button::border_color`] (`border-border/60`), [`Button::bg`]
//! (`bg-muted/72`), [`Button::icon_color`] (`text-muted-foreground` nos
//! ícones), [`Button::radius`] (`rounded-none`), [`Button::gap`] (`gap-3`) e
//! [`Button::justify_start`] (`justify-start`), usadas pela barra da mensagem
//! fixada do chat-demo ([`crate::ChatPinnedMessage`]).

use std::rc::Rc;

use crate::icon::{Icon, IconName};
use crate::kit::{
    AccessibleAction, AnyElement, App, BoxShadow, ClickEvent, Edges, ElementId, FontWeight, Hsla,
    InteractiveElement, IntoElement, ParentElement, RenderOnce, Role, SharedString,
    StatefulInteractiveElement, Styled, Text, Window, div, hsla, point,
    prelude::FluentBuilder as _, px,
};
use std::time::Duration;

use crate::kit::MouseButton;
use crate::spinner::Spinner;
use crate::style::{TRANSITION, Transition, ease};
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
    /// Reflexo de 1 px: (deslocamento vertical, cor) em repouso e pressionado.
    /// Nos cheios, o `inset-shadow` do botão; nos contornos, a sombra externa
    /// do `::before` (`style::reflection`).
    highlight: Option<(f32, Hsla)>,
    active_highlight: Option<(f32, Hsla)>,
    underline_on_hover: bool,
    /// O reflexo é o `inset-shadow` do próprio botão (cheios), que anda com o
    /// `transition-shadow`; nos contornos é o `::before`, que troca na hora.
    inset_on_button: bool,
}

fn white(alpha: f32) -> Hsla {
    hsla(0., 0., 1., alpha)
}

fn black(alpha: f32) -> Hsla {
    hsla(0., 0., 0., alpha)
}

pub(crate) fn scale_alpha(color: Hsla, factor: f32) -> Hsla {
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
            inset_on_button: false,
        };
        // Contornos: `bg-popover` no claro, `bg-input/32` no escuro.
        let outline_bg = if t.is_dark {
            scale_alpha(t.input, 0.32)
        } else {
            t.popover
        };
        // O `::before` dos contornos (deslocamento da sombra externa, cor):
        // `before:shadow-[0_1px_black/4%]` e `dark:before:shadow-[0_-1px_white/6%]`.
        let outline_highlight = if t.is_dark {
            (-1., white(0.06))
        } else {
            (1., black(0.04))
        };
        // Apertado: no escuro sobra o `dark:not-disabled:before:shadow-[0_-1px_
        // white/2%]` (o de 6% é `not-active:not-data-pressed:`); no claro, nada.
        let outline_active_highlight = t.is_dark.then(|| (-1., white(0.02)));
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
                inset_on_button: true,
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
                inset_on_button: true,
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
                active_highlight: outline_active_highlight,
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
                active_highlight: outline_active_highlight,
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
type PressHandler = Rc<dyn Fn(&mut Window, &mut App)>;

thread_local! {
    /// `data-pressed` vindo do componente que usa o botão como gatilho
    /// (ver [`PressedScope`]).
    static TRIGGER_PRESSED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// Algum botão desenhado dentro de um [`PressedProbe`] está com
    /// `data-pressed`.
    static PRESSED_SEEN: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Envolve um item (sem caixa própria: o layout é o do filho) e conta se o
/// [`Button`] dentro dele está com `data-pressed`, como o
/// `[data-slot][data-pressed]` dos seletores do Group, que muda o separador
/// vizinho. O botão é desenhado depois do separador que vem antes dele: o
/// resultado vale para o quadro seguinte.
pub(crate) struct PressedProbe {
    pub seen: Rc<std::cell::Cell<bool>>,
    pub child: AnyElement,
}

impl crate::kit::Element for PressedProbe {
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
        let previous = PRESSED_SEEN.with(|cell| cell.replace(false));
        let layout = self.child.request_layout(window, cx);
        self.seen
            .set(PRESSED_SEEN.with(|cell| cell.replace(previous)));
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
    justify_between: bool,
    full_width: bool,
    font_weight: Option<FontWeight>,
    icon_end: Option<f32>,
    min_width: Option<f32>,
    auto_height: bool,
    padding_x: Option<f32>,
    padding_y: Option<f32>,
    no_border_x: bool,
    border_color: Option<Hsla>,
    background: Option<Hsla>,
    icon_color: Option<Hsla>,
    scale: f32,
    mouse_only: bool,
    /// O que fazer no aperto e quanto o alvo passa da caixa, por lado.
    on_press: Option<(PressHandler, Edges<f32>)>,
    theme: Option<crate::Theme>,
    combobox: Option<crate::combobox::TriggerAccess>,
    menu_item: Option<(bool, Option<bool>)>,
    expanded: Option<bool>,
    toggled: Option<bool>,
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
            justify_between: false,
            full_width: false,
            font_weight: None,
            icon_end: None,
            min_width: None,
            auto_height: false,
            padding_x: None,
            padding_y: None,
            no_border_x: false,
            border_color: None,
            background: None,
            icon_color: None,
            scale: 1.,
            mouse_only: false,
            on_press: None,
            theme: None,
            combobox: None,
            menu_item: None,
            expanded: None,
            toggled: None,
        }
    }

    /// O botão e o ícone menores (`transform: scale()`), sem mudar a borda: a
    /// seta da [`crate::FolderTabs`], que cresce com a rolagem.
    pub(crate) fn scale(mut self, scale: f32) -> Self {
        self.scale = scale;
        self
    }

    /// Sem foco nenhum, nem ao clicar, para um botão que repete o que o teclado
    /// já faz de outro jeito: o foco fica onde estava. O leitor de tela o aciona
    /// direto, mesmo com o botão escondido por uma rolagem.
    /// Para um botão dentro de uma linha que também se clica (a estrela de um
    /// favorito): age no aperto, e o aperto não chega à linha. O alvo passa da caixa
    /// em `reach`, para um desvio pequeno não cair nela. O leitor de tela e o teclado
    /// o acionam do mesmo jeito.
    pub(crate) fn on_press(
        mut self,
        reach: Edges<f32>,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        let handler: PressHandler = Rc::new(handler);
        let click = handler.clone();
        self.on_press = Some((handler, reach));
        self.on_click(move |event, window, cx| {
            if !matches!(event, ClickEvent::Mouse(_)) {
                click(window, cx);
            }
        })
    }

    pub(crate) fn mouse_only(mut self) -> Self {
        self.mouse_only = true;
        self
    }

    /// Outro tema no lugar do tema do app.
    pub(crate) fn theme(mut self, theme: crate::Theme) -> Self {
        self.theme = Some(theme);
        self
    }

    /// `className="min-w-8"`: largura mínima, com o conteúdo no centro (os
    /// números de página do exemplo "Nested Groups" do Group).
    pub fn min_w(mut self, width: f32) -> Self {
        self.min_width = Some(width);
        self
    }

    /// `className="justify-start"`: o conteúdo no começo do botão, não no
    /// centro (os links de menu do `p-drawer-11`, num botão esticado).
    pub fn justify_start(mut self) -> Self {
        self.justify_start = true;
        self
    }

    /// `className="justify-between"`: o conteúdo nas duas pontas (o gatilho do
    /// Combobox: o valor no começo e o ícone no fim).
    pub fn justify_between(mut self) -> Self {
        self.justify_between = true;
        self
    }

    /// `className="w-full"`.
    pub fn full_width(mut self) -> Self {
        self.full_width = true;
        self
    }

    /// `className="font-normal"`: o peso do texto no lugar do `font-medium`.
    pub fn font_weight(mut self, weight: FontWeight) -> Self {
        self.font_weight = Some(weight);
        self
    }

    /// `className="-me-1!"` no ícone: a margem do fim dos ícones no lugar do
    /// `-mx-0.5` (`-4.`).
    pub fn icon_end_margin(mut self, margin: f32) -> Self {
        self.icon_end = Some(margin);
        self
    }

    /// `className="h-auto"`: a altura sai do conteúdo e do
    /// [`Button::padding_y`] (a barra da mensagem fixada do chat-demo,
    /// [`crate::ChatPinnedMessage`]).
    pub fn h_auto(mut self) -> Self {
        self.auto_height = true;
        self
    }

    /// `className="px-5"`: o espaço dos lados no lugar do padrão do tamanho
    /// (que desconta a borda: `px-[calc(--spacing(3)-1px)]`).
    pub fn padding_x(mut self, padding: f32) -> Self {
        self.padding_x = Some(padding);
        self
    }

    /// `className="py-2.5"`: o espaço de cima e de baixo (com
    /// [`Button::h_auto`]).
    pub fn padding_y(mut self, padding: f32) -> Self {
        self.padding_y = Some(padding);
        self
    }

    /// `className="border-x-0"`: sem a borda da esquerda e da direita.
    pub fn border_x_0(mut self) -> Self {
        self.no_border_x = true;
        self
    }

    /// `className="border-border/60"`: a cor da borda no lugar da da variante
    /// (o hover da variante continua).
    pub fn border_color(mut self, color: Hsla) -> Self {
        self.border_color = Some(color);
        self
    }

    /// `className="bg-muted/72"`: o fundo em repouso no lugar do da variante
    /// (o `hover:` e o `data-pressed:` da variante continuam).
    pub fn bg(mut self, color: Hsla) -> Self {
        self.background = Some(color);
        self
    }

    /// `text-muted-foreground` no `className` dos ícones: a cor deles no
    /// lugar da do texto, ainda com os 80% de opacidade
    /// (`[&_svg:not([class*='opacity-'])]:opacity-80`).
    pub fn icon_color(mut self, color: Hsla) -> Self {
        self.icon_color = Some(color);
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

    /// O gatilho de um [`crate::Combobox`], para o leitor de tela.
    pub(crate) fn combobox(mut self, access: crate::combobox::TriggerAccess) -> Self {
        self.combobox = Some(access);
        self
    }

    /// Um item de menu para o leitor de tela; `current`: o destacado, com o foco
    /// no menu (o botão do meio do [`crate::RadialMenu`]). `checked`: uma escolha
    /// entre as opções, e se é esta.
    pub(crate) fn menu_item(mut self, current: bool, checked: Option<bool>) -> Self {
        self.menu_item = Some((current, checked));
        self
    }

    /// O gatilho de um menu: diz ao leitor de tela se ele está aberto.
    pub(crate) fn expanded(mut self, open: bool) -> Self {
        self.expanded = Some(open);
        self
    }

    /// Um botão que liga e desliga, para o leitor de tela (a legenda de um
    /// gráfico). A aparência é de quem usa.
    pub(crate) fn toggled(mut self, on: bool) -> Self {
        self.toggled = Some(on);
        self
    }

    /// Desabilitado ou carregando (`disabled:pointer-events-none`).
    pub(crate) fn is_disabled(&self) -> bool {
        self.disabled || self.loading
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

    /// Nome lido por leitores de tela, no lugar do texto do botão (obrigatório
    /// em botões só com ícone).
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

/// `:active` do botão e o `transition-shadow` das sombras.
struct PressState {
    down: bool,
    shadow: Transition,
}

/// O `:active` (apertado com o mouse, até soltar em qualquer lugar) de um
/// botão e o andamento do `transition-shadow` (150 ms, `ease`) entre as
/// sombras de solto e de apertado. O `.active()` do GPUI troca o estilo na
/// hora; as sombras precisam saber o tempo. Usado pelo Button e pelo Toggle.
pub(crate) struct Press {
    state: crate::kit::Entity<PressState>,
    /// Apertado com o mouse agora.
    pub down: bool,
    /// 0 (sombras de solto) a 1 (de apertado).
    pub t: f32,
}

impl Press {
    /// `pressed`: o `data-pressed`, que também leva às sombras de apertado.
    pub(crate) fn new(
        id: &ElementId,
        pressed: bool,
        disabled: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        let now = crate::clock::instant();
        let state = window.use_keyed_state((id.clone(), "press"), cx, move |_, _| PressState {
            down: false,
            shadow: Transition::at(
                if pressed { 1. } else { 0. },
                TRANSITION,
                Duration::ZERO,
                ease,
            ),
        });
        let down = state.read(cx).down && !disabled;
        let reduce = cx.reduce_motion();
        let (t, running) = state.update(cx, |state, _| {
            state
                .shadow
                .set_motion(if pressed || down { 1. } else { 0. }, now, reduce);
            (state.shadow.value(now), state.shadow.running(now))
        });
        if running {
            window.request_animation_frame();
        }
        Self { state, down, t }
    }

    /// Liga o mouse do elemento ao `:active`.
    pub(crate) fn track<E: InteractiveElement>(&self, this: E) -> E {
        let down = self.state.clone();
        let up = self.state.clone();
        let out = self.state.clone();
        // O estado avisa só a view em que o botão está.
        this.on_mouse_down(MouseButton::Left, move |_, _, cx| {
            down.update(cx, |press, cx| {
                press.down = true;
                cx.notify();
            });
        })
        .on_mouse_up(MouseButton::Left, move |_, _, cx| release(&up, cx))
        .on_mouse_up_out(MouseButton::Left, move |_, _, cx| release(&out, cx))
    }
}

fn release(press: &crate::kit::Entity<PressState>, cx: &mut App) {
    press.update(cx, |press, cx| {
        if std::mem::replace(&mut press.down, false) {
            cx.notify();
        }
    });
}

/// Sombra nenhuma (`0 0 #0000`), o par de uma sombra que some no
/// `box-shadow` interpolado.
pub(crate) fn no_shadow(inset: bool) -> BoxShadow {
    BoxShadow {
        color: hsla(0., 0., 0., 0.),
        offset: point(px(0.), px(0.)),
        blur_radius: px(0.),
        spread_radius: px(0.),
        inset,
    }
}

/// Uma sombra do `box-shadow` no meio da transição: deslocamento, desfoque
/// e espalhamento lineares; a cor como o navegador mistura (pré-multiplicada
/// pelo alfa: uma sombra que some para `#0000` só perde o alfa).
pub(crate) fn lerp_shadow(from: &BoxShadow, to: &BoxShadow, t: f32) -> BoxShadow {
    if t <= 0. {
        return from.clone();
    }
    if t >= 1. {
        return to.clone();
    }
    let lerp = |a: f32, b: f32| a + (b - a) * t;
    let a = crate::kit::Rgba::from(from.color);
    let b = crate::kit::Rgba::from(to.color);
    let alpha = lerp(a.a, b.a);
    let channel = |x: f32, y: f32| {
        if alpha <= 0. {
            0.
        } else {
            lerp(x * a.a, y * b.a) / alpha
        }
    };
    let color = crate::kit::Rgba {
        r: channel(a.r, b.r),
        g: channel(a.g, b.g),
        b: channel(a.b, b.b),
        a: alpha,
    };
    BoxShadow {
        color: color.into(),
        offset: point(
            px(lerp(from.offset.x.into(), to.offset.x.into())),
            px(lerp(from.offset.y.into(), to.offset.y.into())),
        ),
        blur_radius: px(lerp(from.blur_radius.into(), to.blur_radius.into())),
        spread_radius: px(lerp(from.spread_radius.into(), to.spread_radius.into())),
        inset: to.inset,
    }
}

impl RenderOnce for Button {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = self.theme.unwrap_or(*cx.theme());
        let mut metrics = self.size.metrics();
        metrics.height *= self.scale;
        metrics.icon_size *= self.scale;
        if self.in_input_group && self.size == ButtonSize::IconXs {
            metrics.icon_size = 16.;
        }
        let gap = self.gap.unwrap_or(metrics.gap);
        let mut style = self.variant.style(&theme);
        if let Some(color) = self.border_color {
            style.border = color;
        }
        if let Some(color) = self.background {
            style.bg = Some(color);
        }
        let disabled = self.disabled || self.loading;
        let loading = self.loading;
        let pressed = self.pressed || take_trigger_pressed();
        if pressed {
            PRESSED_SEEN.with(|cell| cell.set(true));
        }
        // O reflexo (`::before`) some nos itens de dentro de um grupo vertical.
        let highlight = self
            .segment
            .is_none_or(|segment| segment.shows_highlight(theme.is_dark));

        // `:active` (o botão apertado, até soltar o mouse em qualquer lugar)
        // e `data-pressed`, com o `transition-shadow` (150 ms, `ease`): a
        // `box-shadow` do botão anda de uma lista para a outra.
        let press = Press::new(&self.id, pressed, disabled, window, cx);
        let active = pressed || press.down;
        let t = press.t;

        let mut shadows = Vec::new();
        if !disabled {
            // `shadow-xs` → `[:active,[data-pressed]]:shadow-none`.
            if let Some(color) = style.shadow {
                let shadow = BoxShadow {
                    color,
                    offset: point(px(0.), px(1.)),
                    blur_radius: crate::engine::blur(2.),
                    spread_radius: px(0.),
                    inset: false,
                };
                shadows.push(lerp_shadow(&shadow, &no_shadow(false), t));
            }
            if style.inset_on_button {
                // `inset-shadow-[0_1px_white/16%]` →
                // `[:active,[data-pressed]]:inset-shadow-[0_1px_black/8%]`, na
                // própria `box-shadow` do botão: anda junto.
                if let (Some((offset, rest)), Some((pressed_offset, pressed))) =
                    (style.highlight, style.active_highlight)
                {
                    shadows.push(lerp_shadow(
                        &inset_line(offset, rest),
                        &inset_line(pressed_offset, pressed),
                        t,
                    ));
                }
            }
        }
        // O reflexo do `::before` (contornos): `before:absolute before:inset-0
        // before:rounded-[calc(r-1px)]` com a sombra de 1 px; o
        // `transition-shadow` é do botão, não do `::before`: troca na hora.
        let line = if active {
            style.active_highlight
        } else {
            style.highlight
        };
        let before = line
            .filter(|_| !disabled && !style.inset_on_button && highlight)
            .map(|(offset, color)| {
                let radius = self
                    .radius
                    .unwrap_or(metrics.radius)
                    .min(metrics.height / 2.);
                let inner = |r: crate::kit::Pixels| px((f32::from(r) - 1.).max(0.));
                crate::style::reflection(radius, offset, color)
                    .when_some(self.corners, |this, c| {
                        this.rounded_tl(inner(c.top_left))
                            .rounded_tr(inner(c.top_right))
                            .rounded_br(inner(c.bottom_right))
                            .rounded_bl(inner(c.bottom_left))
                    })
                    .when_some(self.segment, |this, segment| segment.apply_before(this))
            });
        // A sombra que já sumiu (`shadow-none` no fim da transição) não pinta.
        shadows.retain(|shadow| shadow.color.a > 0.);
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
        let icon_fg = self.icon_color.unwrap_or(style.fg);
        let has_bg = style.bg.is_some_and(|c| c.a > 0.);
        let (bg, border, content_color, icon_color) = if disabled && !has_bg {
            // Sem fundo (ghost, link), as camadas não se sobrepõem: a
            // opacidade de grupo é a própria alfa de cada uma, sobre o que
            // estiver atrás (que pode não ser `surface`, como no InputGroup
            // desabilitado). A borda transparente continua transparente.
            (
                None,
                scale_alpha(style.border, DISABLED_OPACITY),
                scale_alpha(style.fg, DISABLED_OPACITY),
                scale_alpha(icon_fg, ICON_OPACITY * DISABLED_OPACITY),
            )
        } else if disabled {
            let surface = over(self.surface.unwrap_or(theme.background), theme.background);
            let bg_flat = over(style.bg.unwrap_or(hsla(0., 0., 0., 0.)), surface);
            let paint =
                |color: Hsla| group_opacity(over(color, bg_flat), DISABLED_OPACITY, surface);
            (
                style
                    .bg
                    .filter(|c| c.a > 0.)
                    .map(|_| paint(hsla(0., 0., 0., 0.))),
                paint(style.border),
                paint(style.fg),
                paint(scale_alpha(icon_fg, ICON_OPACITY)),
            )
        } else {
            (
                style.bg,
                style.border,
                style.fg,
                scale_alpha(icon_fg, ICON_OPACITY),
            )
        };
        // O nome vem do texto, como no navegador; o de um combobox não.
        // Com outro componente dentro, quem compõe o nome é o AccessKit, a partir
        // dos textos com papel: o do botão vira um deles, para não esconder os
        // de dentro.
        let composed = self.accessibility_label.is_none()
            && self.combobox.is_none()
            && self
                .parts
                .iter()
                .any(|part| matches!(part, Part::Element(_)));
        let name = self.accessibility_label.clone().or_else(|| {
            let texts = self.parts.iter().filter_map(|part| match part {
                Part::Label(text) => Some(text.as_ref()),
                _ => None,
            });
            let name = texts.collect::<Vec<_>>().join(" ");
            (self.combobox.is_none() && !composed && !name.trim().is_empty()).then(|| name.into())
        });
        let parts: Vec<AnyElement> = self
            .parts
            .into_iter()
            .enumerate()
            .map(|(ix, part)| match part {
                Part::Icon(name, size) => div()
                    .mx(px(-2.))
                    .when_some(self.icon_end, |this, margin| this.mr(px(margin)))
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
                Part::Label(text) if composed => div()
                    .child(Text::new(("label", ix).into(), text))
                    .into_any_element(),
                Part::Label(text) => div().child(text).into_any_element(),
                Part::Element(element) => element,
            })
            .collect();

        let href = self.href.clone();
        let on_click = self.on_click;
        let on_press = self.on_press;
        let is_link = href.is_some();
        let hover_bg = style.hover_bg;
        let hover_border = style.hover_border;
        let active_bg = style.active_bg;
        let underline = style.underline_on_hover;
        let justify_between = self.justify_between;
        let justify_start = self.justify_start || justify_between;

        crate::kit::base::Button::new(self.id)
            .disabled(disabled)
            .when(is_link, |this| this.role(Role::Link))
            .when(self.mouse_only, |this| {
                this.focusable(false).when_some(
                    on_click.clone().filter(|_| !disabled),
                    |this, on_click| {
                        this.on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                            on_click(&ClickEvent::default(), window, cx)
                        })
                    },
                )
            })
            .when_some(self.combobox, |this, access| {
                access.apply(this, self.accessibility_label.is_some(), disabled)
            })
            .when_some(self.menu_item, |this, (current, checked)| {
                match checked {
                    Some(checked) => this.role(Role::MenuItemRadio).aria_toggled(checked.into()),
                    None => this.role(Role::MenuItem),
                }
                .when(current, |this| this.aria_active_descendant())
            })
            .when_some(self.expanded, |this, open| this.aria_expanded(open))
            .when_some(self.toggled, |this, on| this.aria_toggled(on.into()))
            .when_some(name, |this, name| this.accessibility_label(name))
            .relative()
            .flex_shrink_0()
            .when(!self.auto_height, |this| this.h(px(metrics.height)))
            .map(|this| match self.padding_x.or(metrics.padding_x) {
                Some(padding) => this.px(px(padding)),
                None => this.w(px(metrics.height)),
            })
            .when(self.full_width, |this| this.w_full())
            .when_some(self.padding_y, |this, padding| this.py(px(padding)))
            .when_some(self.min_width, |this, width| this.min_w(px(width)))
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
            .when(self.no_border_x, |this| this.border_l_0().border_r_0())
            .border_color(border)
            .when_some(bg, |this, bg| this.bg(bg))
            .text_color(content_color)
            .text_size(px(metrics.text_size))
            .font_weight(self.font_weight.unwrap_or(FontWeight::MEDIUM))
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
                if underline { s.text_decoration_1() } else { s }
            })
            .focus_visible(move |s| s.shadow(focus_shadows))
            // O `:active` das sombras (que andam com o tempo, acima).
            .map(|this| press.track(this))
            // `data-pressed`: os mesmos estilos do `:active`.
            .when(pressed, |this| {
                let this = match active_bg {
                    Some(bg) => this.bg(bg),
                    None => this,
                };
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
            .children(before)
            .children(on_press.filter(|_| !disabled).map(|(handler, reach)| {
                // gpui: o alvo passa da caixa; contado da borda de fora do botão, de 1 px.
                div()
                    .absolute()
                    .top(px(-1. - reach.top))
                    .right(px(-1. - reach.right))
                    // gpui: idem, embaixo e à esquerda.
                    .bottom(px(-1. - reach.bottom))
                    .left(px(-1. - reach.left))
                    .cursor_pointer()
                    .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                        window.prevent_default();
                        cx.stop_propagation();
                        handler(window, cx);
                    })
                    .on_mouse_up(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            }))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    // gpui: com `justify-start`, os filhos do `<button>` vão do
                    // começo até o fim do botão (um filho `flex-1 min-w-0`
                    // ocupa o que sobra e trunca); aqui eles vivem neste
                    // invólucro, que então ocupa a largura do botão.
                    .when(justify_start, |this| {
                        this.justify_start().flex_grow(1.).min_w_0()
                    })
                    .when(justify_between, |this| this.justify_between())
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
