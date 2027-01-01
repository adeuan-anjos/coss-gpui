//! Popover — `apps/ui/registry/default/ui/popover.tsx` do coss ui.
//!
//! Abre ao clicar no gatilho, logo abaixo dele (`side="bottom"`,
//! `sideOffset={4}`). Fechar, Escape, clique fora e a devolução do foco vêm do
//! `Popover` do `gpui-base`. Com [`Popover::open_on_hover`], abre com o
//! ponteiro parado sobre o gatilho (300 ms, o `delay` do Base UI) e não tira o
//! foco de onde ele está.
//!
//! ```ignore
//! Popover::new("feedback", Button::new("open").variant(ButtonVariant::Outline).label("Open"))
//!     .width(320.)
//!     .content(|popover, _, _| div().child(PopoverTitle::new("Send us feedback")));
//! ```

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use crate::base_popup::{Popover as BasePopover, Popup};
use crate::kit::base::actions::{Cancel, Confirm};
use crate::kit::{
    Animation, AnimationExt as _, AnyElement, App, ElementId, Entity, FocusHandle, Focusable as _,
    FontWeight, InteractiveElement, IntoElement, MouseButton, ParentElement, RenderOnce,
    SharedString, StatefulInteractiveElement as _, Styled, Window,
    base::{PopoverState, TestSupportExt as _},
    div,
    prelude::FluentBuilder as _,
    px,
};
use crate::popup::{Align, Side, anchor, focus_visible_within, hover_state};
use crate::scroll_area::ScrollArea;
use crate::style::{TRANSITION, ease, popup_surface, shadow_lg};
use crate::theme::{ActiveTheme, radius};
use crate::tooltip::tooltip_surface;

/// `delay` padrão do `Popover.Trigger` do Base UI com `openOnHover`.
pub const HOVER_DELAY: Duration = Duration::from_millis(300);

type CloseHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// Controle do popover aberto, entregue ao conteúdo (o `PopoverClose`).
#[derive(Clone)]
pub struct PopoverControl {
    close: CloseHandler,
}

impl PopoverControl {
    /// Fecha o popover e devolve o foco a quem o tinha.
    pub fn close(&self, window: &mut Window, cx: &mut App) {
        (self.close)(window, cx);
    }

    fn base(state: Entity<PopoverState>) -> Self {
        Self {
            close: Rc::new(move |window, cx| {
                state.update(cx, |state, cx| state.dismiss(window, cx));
            }),
        }
    }
}

type ContentBuilder = Rc<dyn Fn(&PopoverControl, &mut Window, &mut App) -> AnyElement>;

#[derive(IntoElement)]
pub struct Popover {
    id: ElementId,
    trigger: AnyElement,
    content: Option<ContentBuilder>,
    side: Side,
    align: Align,
    side_offset: f32,
    open_on_hover: bool,
    open_on_focus_visible: bool,
    default_open: bool,
    delay: Duration,
    tooltip_style: bool,
    width: Option<f32>,
    radius: Option<f32>,
    padding: Option<f32>,
    pin_on_click: bool,
    on_open_change: Vec<OpenChange>,
    anchor_to: Option<crate::base_popup::PopupReference>,
    handle: Option<crate::base_popup::PopoverHandle>,
}

type OpenChange = Rc<dyn Fn(bool, &mut Window, &mut App)>;

impl Popover {
    pub fn new(id: impl Into<ElementId>, trigger: impl IntoElement) -> Self {
        Self {
            id: id.into(),
            trigger: trigger.into_any_element(),
            content: None,
            side: Side::Bottom,
            align: Align::Center,
            side_offset: 4.,
            open_on_hover: false,
            open_on_focus_visible: false,
            default_open: false,
            delay: HOVER_DELAY,
            tooltip_style: false,
            width: None,
            radius: None,
            padding: None,
            pin_on_click: true,
            on_open_change: Vec::new(),
            anchor_to: None,
            handle: None,
        }
    }

    /// Abre e fecha por código ([`crate::PopoverHandle`]). Não vale com
    /// [`Self::open_on_hover`].
    pub fn handle(mut self, handle: &crate::base_popup::PopoverHandle) -> Self {
        self.handle = Some(handle.clone());
        self
    }

    /// `anchor` do Base UI: o popup se posiciona contra a caixa de outro
    /// elemento (registrada com [`crate::base_popup::PopupReference::measure`]),
    /// não contra o gatilho. O seletor de reação usa a barra de ações inteira.
    pub fn anchor(mut self, reference: crate::base_popup::PopupReference) -> Self {
        self.anchor_to = Some(reference);
        self
    }

    /// `onOpenChange`: avisa quando o popover abre ou fecha. Vários ouvintes
    /// podem ser registrados; o aviso nunca sai durante o desenho.
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change.push(Rc::new(handler));
        self
    }

    /// Raio do popup no lugar do `rounded-lg` (`className="rounded-full"`).
    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = Some(radius);
        self
    }

    /// Padding do conteúdo no lugar do `p-4`
    /// (`**:data-[slot=popover-viewport]:p-1`).
    pub fn padding(mut self, padding: f32) -> Self {
        self.padding = Some(padding);
        self
    }

    /// Com [`Self::open_on_hover`], se o clique no gatilho fixa o popover
    /// aberto (padrão). `false` é o `details.cancel()` do `trigger-press` do
    /// `ChatReactionChip`: o clique é do gatilho, não do popover.
    pub fn pin_on_click(mut self, pin: bool) -> Self {
        self.pin_on_click = pin;
        self
    }

    /// Conteúdo do popover, criado quando ele abre.
    pub fn content<E: IntoElement>(
        mut self,
        content: impl Fn(&PopoverControl, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.content = Some(Rc::new(move |control, window, cx| {
            content(control, window, cx).into_any_element()
        }));
        self
    }

    pub fn side(mut self, side: Side) -> Self {
        self.side = side;
        self
    }

    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }

    pub fn side_offset(mut self, offset: f32) -> Self {
        self.side_offset = offset;
        self
    }

    /// Começa aberto (`defaultOpen`).
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// Abre com o ponteiro sobre o gatilho (`openOnHover`).
    pub fn open_on_hover(mut self, open_on_hover: bool) -> Self {
        self.open_on_hover = open_on_hover;
        self
    }

    /// Com [`Self::open_on_hover`]: o foco do teclado no gatilho também abre,
    /// e sair do gatilho e do popup fecha (o `onFocus` com `:focus-visible`
    /// e o `onBlur` do chip de reação do coss).
    pub fn open_on_focus_visible(mut self, open: bool) -> Self {
        self.open_on_focus_visible = open;
        self
    }

    /// Tempo de espera do `open_on_hover` (padrão 300 ms).
    pub fn delay(mut self, delay: Duration) -> Self {
        self.delay = delay;
        self
    }

    /// Visual de tooltip (`tooltipStyle`): texto pequeno, `rounded-md`, `px-2 py-1`.
    pub fn tooltip_style(mut self, tooltip_style: bool) -> Self {
        self.tooltip_style = tooltip_style;
        self
    }

    /// Largura fixa do popup, como `className="w-80"`.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }
}

/// Moldura do popup: `rounded-lg border bg-popover shadow-lg/5` com `p-4`, ou
/// o balão de tooltip.
#[allow(clippy::too_many_arguments)]
fn surface(
    id: &ElementId,
    theme: &crate::Theme,
    tooltip_style: bool,
    width: Option<f32>,
    max_height: Option<f32>,
    radius_override: Option<f32>,
    padding: Option<f32>,
    content: AnyElement,
) -> crate::kit::Div {
    if tooltip_style {
        return tooltip_surface(theme, content).when_some(width, |this, w| this.w(px(w)));
    }
    // `max-h-(--available-height)` com rolagem quando não cabe na janela; a
    // rolagem usa a Scroll Area (o GPUI não tem barra nativa).
    popup_surface(
        theme,
        radius_override.unwrap_or(radius::LG),
        shadow_lg(0.05),
    )
    .when_some(width, |this, w| this.w(px(w)))
    .child(
        ScrollArea::new((id.clone(), "viewport"))
            // `overflow-y-auto`: só vertical; o texto quebra na largura.
            .vertical(true)
            .scrollbar_gutter(true)
            // Divergência intencional: o original rola com `overflow-y-auto`
            // sem desbotado; seguimos Dialog e Drawer do coss, que usam a
            // Scroll Area com `scrollFade`.
            .scroll_fade(true)
            .content_padding(padding.unwrap_or(16.))
            .max_height((max_height.unwrap_or(f32::MAX) - 2.).max(0.))
            .surface(theme.popover)
            .child(content),
    )
}

impl RenderOnce for Popover {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let flip = crate::popup::Flip::state(self.id.clone(), window, cx);
        let side = flip.side(self.side);
        let anchor = anchor(side, self.align);
        let observer = flip.observer(side, self.side_offset, window.viewport_size());
        let max_height = flip.available_height();
        let id = self.id.clone();
        let tooltip_style = self.tooltip_style;
        let width = self.width;
        let enter = (self.id.clone(), "enter");
        let (radius_override, padding) = (self.radius, self.padding);
        let listeners = self.on_open_change;

        if self.open_on_hover {
            let state = hover_state(self.id.clone(), self.default_open, window, cx);
            // `open_on_focus_visible`: o foco do teclado no gatilho (ou dentro
            // do popup, para onde o Tab leva) também abre.
            let (focus, focus_visible) = focus_visible_within(self.id.clone(), window, cx);
            let open = state.read(cx).is_open() || (self.open_on_focus_visible && focus_visible);
            // `data-pressed` no gatilho só quando um clique abriu o popover.
            let pressed = state.read(cx).opened_by_press();
            let focus_manager = window
                .use_keyed_state((self.id.clone(), "focus-manager"), cx, |_, cx| {
                    Rc::new(HoverFocus {
                        popup: cx.focus_handle(),
                        managed: Cell::new(false),
                        previous: Default::default(),
                    })
                })
                .read(cx)
                .clone();
            let managed = state.read(cx).is_open() && !state.read(cx).opened_by_hover();
            focus_manager.sync(managed, window, cx);
            if !open {
                flip.reset();
            }
            // O estado de hover não avisa sozinho: compara com o quadro
            // anterior e avisa depois do desenho.
            if !listeners.is_empty() {
                let last = window.use_keyed_state((self.id.clone(), "last-open"), cx, |_, _| open);
                if *last.read(cx) != open {
                    last.update(cx, |last, _| *last = open);
                    let listeners = listeners.clone();
                    window.defer(cx, move |window, cx| {
                        for listener in &listeners {
                            listener(open, window, cx);
                        }
                    });
                }
            }

            let delay = self.delay;
            let pin_on_click = self.pin_on_click;
            let trigger = div()
                .id((self.id.clone(), "trigger"))
                .track_focus(&focus)
                .flex()
                // Enter e Espaço alternam, Escape fecha, como no popover de
                // clique (os atalhos do contexto "Popover" do `gpui-base`).
                .key_context("Popover")
                .when(pin_on_click, |this| {
                    this.on_action({
                        let state = state.clone();
                        move |_: &Confirm, _, cx| {
                            state.update(cx, |state, cx| state.toggle_pinned_from_keyboard(cx))
                        }
                    })
                })
                .on_action({
                    let state = state.clone();
                    move |_: &Cancel, _, cx| state.update(cx, |state, cx| state.close(cx))
                })
                .on_hover({
                    let state = state.clone();
                    move |hovered, _, cx| {
                        state.update(cx, |state, cx| state.hover_trigger(*hovered, delay, cx));
                    }
                })
                .when(pin_on_click, |this| {
                    this.on_mouse_down(MouseButton::Left, {
                        let state = state.clone();
                        move |_, _, cx| state.update(cx, |state, cx| state.toggle_pinned(cx))
                    })
                })
                .child(crate::button::PressedScope {
                    pressed,
                    child: self.trigger,
                });
            let popup = Popup::new(self.id.clone(), trigger)
                .flex()
                .when_some(self.anchor_to.clone(), |this, reference| {
                    this.reference(reference)
                })
                .anchor(anchor)
                .offset(px(self.side_offset))
                .margin(px(crate::popup::COLLISION_PADDING))
                .on_position(observer);
            let (true, Some(content)) = (open, self.content) else {
                return popup.into_any_element();
            };
            let control = PopoverControl {
                close: Rc::new({
                    let state = state.clone();
                    move |_, cx| state.update(cx, |state, cx| state.close(cx))
                }),
            };
            let body = surface(
                &id,
                &theme,
                tooltip_style,
                width,
                max_height,
                radius_override,
                padding,
                content(&control, window, cx),
            )
            .child(flip.probe())
            .id((self.id.clone(), "popup"))
            .tab_group()
            .track_focus(&focus_manager.popup)
            .test_support()
            // Com o foco dentro do popup (Tab, um campo), o Escape também
            // fecha: o popup fica fora da árvore do gatilho.
            .key_context("Popover")
            .on_action({
                let state = state.clone();
                move |_: &Cancel, _, cx| state.update(cx, |state, cx| state.close(cx))
            })
            .on_hover({
                let state = state.clone();
                move |hovered, _, cx| {
                    state.update(cx, |state, cx| state.hover_content(*hovered, cx));
                }
            })
            .on_mouse_down_out({
                let state = state.clone();
                move |_, _, cx| state.update(cx, |state, cx| state.close_from_outside(cx))
            })
            .with_animation(
                enter,
                Animation::new(TRANSITION).with_easing(ease),
                |this, delta| this.opacity(delta),
            );
            return popup.content(body).into_any_element();
        }

        let content = self.content;
        let trigger = self.trigger;
        let probe = flip.clone();
        // `initialFocus` padrão do `Popover.Popup` do Base UI
        // (`createDefaultInitialFocus`: `true` fora do toque): ao abrir, o
        // foco vai ao primeiro elemento focável do popup (o campo do
        // exemplo), não ao popup. Aberto de início (`defaultOpen`), o
        // popup monta aberto e o foco inicial vale do mesmo jeito.
        let default_open = self.default_open;
        let initial_focus = window
            .use_keyed_state((self.id.clone(), "initial-focus"), cx, |_, _| {
                Rc::new(Cell::new(default_open))
            })
            .read(cx)
            .clone();
        let opening = initial_focus.clone();
        BasePopover::new(self.id)
            .default_open(self.default_open)
            .flex()
            .when_some(self.anchor_to, |this, reference| this.reference(reference))
            .when_some(self.handle, |this, handle| this.handle(handle))
            .anchor(anchor)
            .offset(px(self.side_offset))
            .margin(px(crate::popup::COLLISION_PADDING))
            .on_position(observer)
            .on_open_change(move |open, window, cx| {
                opening.set(*open);
                if !*open {
                    flip.reset();
                }
                for listener in &listeners {
                    listener(*open, window, cx);
                }
            })
            // `data-pressed` no botão do gatilho enquanto o popover está
            // aberto (aberto por clique, como no Base UI).
            .trigger_with(move |open, _, _| {
                crate::button::PressedScope {
                    pressed: open,
                    child: trigger,
                }
                .into_any_element()
            })
            .content(move |state, window, cx| {
                if initial_focus.replace(false) {
                    // O próximo depois do popup é o primeiro focável dele;
                    // sem nenhum, o foco fica no popup (o `gpui-base` já o
                    // pôs ali).
                    focus_first_after_frame(state.focus_handle(cx), window, cx);
                }
                let control = PopoverControl::base(cx.entity());
                let inner = content
                    .as_ref()
                    .map(|content| content(&control, window, cx))
                    .unwrap_or_else(|| div().into_any_element());
                surface(
                    &id,
                    &theme,
                    tooltip_style,
                    width,
                    max_height,
                    radius_override,
                    padding,
                    inner,
                )
                .child(probe.probe())
                .with_animation(
                    enter,
                    Animation::new(TRANSITION).with_easing(ease),
                    |this, delta| this.opacity(delta),
                )
            })
            .into_any_element()
    }
}

/// O gerenciador de foco do popup com `openOnHover` (`FloatingFocusManager`
/// do Base UI, desligado só com a abertura pelo hover).
struct HoverFocus {
    popup: FocusHandle,
    /// Ligado no último quadro.
    managed: Cell<bool>,
    /// Quem tinha o foco quando ele entrou no popup (`returnFocus`).
    previous: std::cell::RefCell<Option<FocusHandle>>,
}

impl HoverFocus {
    /// Ligando (aberto de início, pelo aperto ou fixado por ele), leva o foco
    /// ao popup; fechando com o foco dentro dele, o devolve.
    fn sync(self: &Rc<Self>, managed: bool, window: &mut Window, cx: &mut App) {
        if self.managed.replace(managed) == managed {
            return;
        }
        if managed {
            self.previous.replace(window.focused(cx));
            focus_first_after_frame(self.popup.clone(), window, cx);
        } else if self.popup.contains_focused(window, cx) {
            let previous = self.previous.take();
            window.defer(cx, move |window, cx| match previous {
                Some(previous) => window.focus(&previous, cx),
                None => window.blur(cx),
            });
        }
    }
}

/// [`focus_first`] depois do quadro, quando a ordem do Tab já tem o popup.
/// Aberto de início, o primeiro quadro ainda não a tem: tenta de novo no
/// seguinte.
fn focus_first_after_frame(focus: FocusHandle, window: &mut Window, cx: &mut App) {
    window.defer(cx, move |window, cx| {
        if !focus_first(&focus, window, cx) {
            window.on_next_frame(move |window, cx| {
                focus_first(&focus, window, cx);
            });
        }
    });
}

/// O foco no primeiro elemento focável do popup (o próximo na ordem do Tab
/// depois dele); sem nenhum, no próprio popup. Diz se achou um focável.
pub(crate) fn focus_first(focus: &FocusHandle, window: &mut Window, cx: &mut App) -> bool {
    window.focus(focus, cx);
    window.focus_next(cx);
    let found = focus.contains_focused(window, cx) && !focus.is_focused(window);
    if !focus.contains_focused(window, cx) {
        window.focus(focus, cx);
    }
    found
}

/// PopoverTitle: `font-semibold text-lg leading-none` (use
/// [`PopoverTitle::size`] para `text-base`).
#[derive(IntoElement)]
pub struct PopoverTitle {
    text: SharedString,
    size: f32,
    line_height: f32,
}

impl PopoverTitle {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            size: 18.,
            // `leading-none`
            line_height: 18.,
        }
    }

    /// Outro tamanho da escala do Tailwind, como `className="text-base"`
    /// (16). No original, o `tailwind-merge` troca o `text-lg` e também tira
    /// o `leading-none`, então a linha volta à do tamanho (`text-base` tem
    /// 24 px de linha).
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self.line_height = match size as u32 {
            12 => 16.,
            14 => 20.,
            16 => 24.,
            18 | 20 => 28.,
            24 => 32.,
            _ => size * 1.5,
        };
        self
    }
}

impl RenderOnce for PopoverTitle {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .text_size(px(self.size))
            .line_height(px(self.line_height))
            .font_weight(FontWeight::SEMIBOLD)
            .child(self.text)
    }
}

/// PopoverDescription: `text-muted-foreground text-sm`.
#[derive(IntoElement)]
pub struct PopoverDescription {
    text: SharedString,
}

impl PopoverDescription {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self { text: text.into() }
    }
}

impl RenderOnce for PopoverDescription {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        div()
            .text_size(px(14.))
            .line_height(px(20.))
            .text_color(cx.theme().muted_foreground)
            .child(self.text)
    }
}
