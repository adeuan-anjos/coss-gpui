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
    AbsoluteLength, App, ClickEvent, DefiniteLength, ElementId, InteractiveElement as _,
    IntoElement, Length, ParentElement as _, RenderOnce, SharedString, StyleRefinement, Styled,
    Window, base::StyledExt as _, div, prelude::FluentBuilder as _, px,
};
use crate::style::{TRANSITION, Transition, ease, focus_visible_shadows, ring_2};
use crate::theme::{ActiveTheme, radius};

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
