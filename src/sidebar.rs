//! Sidebar — `apps/ui/registry/default/ui/sidebar.tsx` do coss ui.
//!
//! Por enquanto só o `SidebarMenuAction`: o botão de ação de uma linha de
//! menu (o "…" ou a seta que abre o menu da linha). O resto do Sidebar
//! (provider, painel recolhível, menu, grupos) ainda não foi portado.
//!
//! `flex aspect-square w-5 items-center justify-center rounded-lg p-0
//! text-sidebar-foreground ring-sidebar-ring transition-transform
//! hover:bg-sidebar-accent hover:text-sidebar-accent-foreground
//! focus-visible:ring-2 [&>svg:not([class*='size-'])]:size-4`.
//!
//! Com 20 px, ele cabe numa linha de texto `text-sm` (20 px) sem mudar a
//! altura dela. O `absolute top-1.5 right-1` do original é a posição dentro
//! do `SidebarMenuItem`; aqui quem usa decide onde ele fica, e os métodos de
//! estilo fazem o papel do `className` (por exemplo `-me-0.5`, a margem
//! negativa que o coss usa para alinhar ícones de tamanhos diferentes).
//!
//! - [`SidebarMenuAction::show_on_hover`] é o `showOnHover` do coss
//!   (`group-hover/menu-item:opacity-100 group-focus-within/menu-item:opacity-100
//!   data-[state=open]:opacity-100 md:opacity-0`): aparece e some sem
//!   transição (o original só tem `transition-transform`).
//! - Gatilho de um Menu aberto: o Base UI marca o botão
//!   (`data-popup-open`) e, no navegador, o ponteiro continua sobre ele, então
//!   o `hover:bg-sidebar-accent` fica à vista enquanto o menu está aberto. No
//!   GPUI o fundo do menu tira o hover; o botão lê a marca do Menu e mantém o
//!   mesmo visual de hover.
//! - [`SidebarMenuAction::slide_in`] **não existe no coss** (extensão do
//!   coss-gpui): em vez de só aparecer, o botão abre o próprio espaço,
//!   empurrando o que está antes dele (o horário de uma conversa), em 150 ms
//!   com a curva do `transition` do Tailwind.

use std::rc::Rc;
use std::time::Duration;

use crate::hover_group::HoverGroup;
use crate::icon::{Icon, IconName};
use crate::kit::{
    AbsoluteLength, AnyElement, App, ClickEvent, DefiniteLength, Div, ElementId,
    InteractiveElement as _, IntoElement, Length, ParentElement, RenderOnce, SharedString,
    StatefulInteractiveElement as _, StyleRefinement, Styled, Window, base::StyledExt as _, div,
    prelude::FluentBuilder as _, px,
};
use crate::style::{TRANSITION, Transition, ease, focus_visible_shadows, ring_2};
use crate::theme::{ActiveTheme, radius};

/// `SIDEBAR_WIDTH` (`16rem`).
pub const SIDEBAR_WIDTH: f32 = 256.;

/// Lado do botão (`w-5`).
pub const MENU_ACTION_SIZE: f32 = 20.;

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// SidebarMenuAction.
#[derive(IntoElement)]
pub struct SidebarMenuAction {
    id: ElementId,
    icon: IconName,
    accessibility_label: Option<SharedString>,
    on_click: Option<ClickHandler>,
    show_on_hover: Option<HoverGroup>,
    slide_in: bool,
    style: StyleRefinement,
}

impl SidebarMenuAction {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            icon: IconName::Ellipsis,
            accessibility_label: None,
            on_click: None,
            show_on_hover: None,
            slide_in: false,
            style: StyleRefinement::default(),
        }
    }

    /// Ícone de 16 px (`size-4`).
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = icon;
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

    /// `showOnHover`: só aparece com o hover ou o foco do teclado na linha
    /// `group` ou com um menu dela aberto. Escondido, continua no lugar e
    /// alcançável pelo Tab, como o `opacity-0` do original.
    pub fn show_on_hover(mut self, group: &HoverGroup) -> Self {
        self.show_on_hover = Some(group.clone());
        self
    }

    /// Extensão (não existe no coss): com [`Self::show_on_hover`], em vez de
    /// só aparecer, abre o próprio espaço (largura de 0 até o botão com as
    /// margens) em 150 ms. Com movimento reduzido, aparece sem deslizar.
    pub fn slide_in(mut self) -> Self {
        self.slide_in = true;
        self
    }
}

/// Os métodos de estilo fazem o papel do `className` (margens de
/// alinhamento, por exemplo).
impl Styled for SidebarMenuAction {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// Uma margem em px (as outras unidades contam como zero).
fn margin_px(length: Option<Length>) -> f32 {
    match length {
        Some(Length::Definite(DefiniteLength::Absolute(AbsoluteLength::Pixels(value)))) => {
            f32::from(value)
        }
        _ => 0.,
    }
}

impl RenderOnce for SidebarMenuAction {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let hover_bg = theme.sidebar_accent;
        let hover_fg = theme.sidebar_accent_foreground;
        let on_click = self.on_click;
        // Gatilho de um Menu aberto: fica com o visual de hover.
        let open = crate::button::take_trigger_pressed();
        let visible = self
            .show_on_hover
            .as_ref()
            .is_none_or(|group| group.active(window, cx));
        let span = MENU_ACTION_SIZE
            + margin_px(self.style.margin.left)
            + margin_px(self.style.margin.right);
        let button = crate::kit::base::Button::new(self.id.clone())
            .when_some(self.accessibility_label, |this, label| {
                this.accessibility_label(label)
            })
            .flex()
            .flex_shrink_0()
            .items_center()
            .justify_center()
            .size(px(MENU_ACTION_SIZE))
            .rounded(px(radius::LG))
            .text_color(theme.sidebar_foreground)
            .when(open, |this| this.bg(hover_bg).text_color(hover_fg))
            .cursor_pointer()
            .hover(move |s| s.bg(hover_bg).text_color(hover_fg))
            .when_some(on_click, |this, on_click| {
                this.on_click(move |event, window, cx| on_click(event, window, cx))
            })
            .refine_style(&self.style)
            .child(Icon::new(self.icon).size(16.));
        let button = focus_visible_shadows(button, ring_2(theme.sidebar_ring));

        if self.show_on_hover.is_none() || !self.slide_in {
            // `opacity-0` / `opacity-100`, sem transição.
            return button
                .when(!visible, |this| this.opacity(0.))
                .into_any_element();
        }

        let target = if visible { 1. } else { 0. };
        let slide = window
            .use_keyed_state((self.id.clone(), "slide"), cx, move |_, _| {
                Rc::new(std::cell::RefCell::new(Transition::at(
                    target,
                    TRANSITION,
                    Duration::ZERO,
                    ease,
                )))
            })
            .read(cx)
            .clone();
        let now = crate::clock::instant();
        let t = {
            let mut slide = slide.borrow_mut();
            if cx.reduce_motion() {
                *slide = Transition::at(target, TRANSITION, Duration::ZERO, ease);
            }
            slide.set(target, now);
            if slide.running(now) {
                window.request_animation_frame();
            }
            slide.value(now)
        };
        // A largura cresce de 0 até o botão com as margens; cortado só
        // enquanto anda, para o anel de foco aparecer inteiro.
        div()
            .flex_none()
            .flex()
            .justify_end()
            .w(px(span * t))
            .when(t < 1., |this| this.overflow_hidden())
            .opacity(t)
            .child(button)
            .into_any_element()
    }
}

/// SidebarGroupLabel: o título de um grupo de linhas
/// (`flex h-8 shrink-0 items-center rounded-lg px-2 font-medium
/// text-sidebar-foreground text-xs`).
///
/// Não portados: `group-data-[collapsible=icon]:` (não há Sidebar
/// recolhível), o anel de foco (o rótulo do original não é focável sem
/// `render`) e `[&>svg]:size-4` (o texto vem de fora, sem ícone).
#[derive(IntoElement)]
pub struct SidebarGroupLabel {
    text: SharedString,
}

impl SidebarGroupLabel {
    /// Altura (`h-8`).
    pub const HEIGHT: f32 = 32.;

    pub fn new(text: impl Into<SharedString>) -> Self {
        Self { text: text.into() }
    }
}

impl RenderOnce for SidebarGroupLabel {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        div()
            .flex()
            .h(px(Self::HEIGHT))
            .flex_shrink_0()
            .items_center()
            .rounded(px(radius::LG))
            .px(px(8.))
            .font_weight(crate::kit::FontWeight::MEDIUM)
            .text_color(theme.sidebar_foreground)
            .text_size(px(12.))
            .line_height(px(16.))
            .child(self.text)
    }
}

/// O fundo da Sidebar (`data-slot="sidebar-inner"`: `flex h-full w-full
/// flex-col bg-sidebar`, com `text-sidebar-foreground` do `Sidebar`). Quem
/// põe uma coluna de Sidebar dentro de outra superfície (o
/// [`crate::DialogPopup::sidebar`]) pinta com esta função.
pub(crate) fn surface(element: Div, cx: &App) -> Div {
    let theme = cx.theme();
    element
        .flex()
        .flex_col()
        .bg(theme.sidebar)
        .text_color(theme.sidebar_foreground)
}

/// SidebarGroup (`relative flex w-full min-w-0 flex-col p-2`).
#[derive(IntoElement, Default)]
pub struct SidebarGroup {
    children: Vec<AnyElement>,
}

impl SidebarGroup {
    pub fn new() -> Self {
        Self::default()
    }
}

impl ParentElement for SidebarGroup {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for SidebarGroup {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .relative()
            .flex()
            .w_full()
            .min_w_0()
            .flex_col()
            .p(px(8.))
            .children(self.children)
    }
}

/// SidebarMenu (`flex w-full min-w-0 flex-col gap-1`); cada filho é um
/// `SidebarMenuItem` (`group/menu-item relative`).
#[derive(IntoElement, Default)]
pub struct SidebarMenu {
    children: Vec<AnyElement>,
}

impl SidebarMenu {
    pub fn new() -> Self {
        Self::default()
    }
}

impl ParentElement for SidebarMenu {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for SidebarMenu {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .flex()
            .w_full()
            .min_w_0()
            .flex_col()
            .gap(px(4.))
            .children(
                self.children
                    .into_iter()
                    .map(|child| div().relative().child(child)),
            )
    }
}

/// `size` do `SidebarMenuButton`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SidebarMenuButtonSize {
    /// `h-8 text-sm`.
    #[default]
    Default,
    /// `h-12 text-sm`.
    Lg,
    /// `h-7 text-xs`.
    Sm,
}

/// SidebarMenuButton, variante `default`: `flex w-full items-center gap-2
/// overflow-hidden rounded-lg p-2 text-left text-sm ring-sidebar-ring
/// hover:bg-sidebar-accent hover:text-sidebar-accent-foreground
/// focus-visible:ring-2 active:bg-sidebar-accent
/// active:text-sidebar-accent-foreground data-[active=true]:bg-sidebar-accent
/// data-[active=true]:font-medium
/// data-[active=true]:text-sidebar-accent-foreground [&>span:last-child]:truncate
/// [&>svg:not([class*='size-'])]:size-4 [&>svg]:shrink-0`.
///
/// Não portados: a variante `outline`, o `tooltip` (só aparece com a Sidebar
/// recolhida, que não existe aqui), `group-data-[collapsible=icon]:`,
/// `group-has-data-[sidebar=menu-action]/menu-item:pe-8` e
/// `transition-[width,height,padding]` (sem Sidebar recolhível).
#[derive(IntoElement)]
pub struct SidebarMenuButton {
    id: ElementId,
    icon: Option<IconName>,
    label: SharedString,
    active: bool,
    size: SidebarMenuButtonSize,
    on_click: Option<ClickHandler>,
}

impl SidebarMenuButton {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            icon: None,
            label: label.into(),
            active: false,
            size: SidebarMenuButtonSize::Default,
            on_click: None,
        }
    }

    /// Ícone de 16 px antes do texto.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// `isActive`.
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    pub fn size(mut self, size: SidebarMenuButtonSize) -> Self {
        self.size = size;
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

impl RenderOnce for SidebarMenuButton {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let accent = theme.sidebar_accent;
        let accent_fg = theme.sidebar_accent_foreground;
        let (height, text, line) = match self.size {
            SidebarMenuButtonSize::Default => (32., 14., 20.),
            SidebarMenuButtonSize::Lg => (48., 14., 20.),
            SidebarMenuButtonSize::Sm => (28., 12., 16.),
        };
        let on_click = self.on_click;
        let id = self.id.clone();
        let active = self.active;
        let button = crate::kit::base::Button::new(self.id)
            .relative()
            .children(crate::probe::here_interactive(
                || crate::probe::key(&id, "sidebar-menu-button"),
                "sidebar-menu-button",
                crate::probe::square(),
                Some(if active { 1. } else { 0. }),
            ))
            .flex()
            .w_full()
            .h(px(height))
            .items_center()
            .justify_start() // text-left
            .gap(px(8.))
            .overflow_hidden()
            .rounded(px(radius::LG))
            .p(px(8.))
            .text_size(px(text))
            .line_height(px(line))
            .cursor_pointer()
            .when(self.active, |this| {
                this.bg(accent)
                    .font_weight(crate::kit::FontWeight::MEDIUM)
                    .text_color(accent_fg)
            })
            .hover(move |s| s.bg(accent).text_color(accent_fg))
            .active(move |s| s.bg(accent).text_color(accent_fg))
            .when_some(on_click, |this, on_click| {
                this.on_click(move |event, window, cx| on_click(event, window, cx))
            })
            .when_some(self.icon, |this, icon| {
                this.child(div().flex_shrink_0().child(Icon::new(icon).size(16.)))
            })
            .child(div().flex_1().min_w_0().truncate().child(self.label));
        focus_visible_shadows(button, ring_2(theme.sidebar_ring))
    }
}
