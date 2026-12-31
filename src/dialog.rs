//! Dialog — `apps/ui/registry/default/ui/dialog.tsx` do coss ui.
//!
//! O [`crate::AlertDialog`] (`apps/ui/registry/default/ui/alert-dialog.tsx`)
//! usa esta mesma superfície (backdrop, viewport e popup têm as mesmas
//! classes).
//!
//! O estado modal (abrir e fechar, `onOpenChange` com `cancel()`, `open`
//! controlado, foco preso, foco inicial e final, aninhamento) é o mesmo do
//! [`crate::Drawer`]: [`DialogHandle`] é o [`crate::DrawerHandle`] com as
//! durações do Dialog. Muda a superfície: centrada, com opacidade.
//!
//! | Parte | Classes do coss | Aqui |
//! |---|---|---|
//! | `DialogBackdrop` | `fixed inset-0 z-50 bg-black/32 backdrop-blur-sm transition-all duration-200 data-ending-style:opacity-0 data-starting-style:opacity-0` | o mesmo fundo da gaveta ([`crate::drawer::backdrop_color`], desfoque de 8 px), com a opacidade da transição; só no Dialog de fora |
//! | `DialogViewport` | `fixed inset-0 z-50 grid grid-rows-[1fr_auto_3fr] justify-items-center p-4` | coluna com `p` 16: espaço flexível 1, o popup, espaço flexível 3 |
//! | `DialogPopup` | `relative row-start-2 flex max-h-full min-h-0 w-full min-w-0 max-w-lg origin-center flex-col rounded-2xl border bg-popover text-popover-foreground shadow-lg/5` | largura até 512, cantos 16, borda, `popover` |
//! | | `opacity-[calc(1-var(--nested-dialogs))]` | some enquanto um Dialog aninhado está aberto por cima |
//! | | `transition-[scale,opacity,translate] duration-200 ease-in-out data-ending-style:opacity-0 data-starting-style:opacity-0` | opacidade em 200 ms, `ease-in-out`; o fundo (`transition-all`) na curva padrão do Tailwind |
//! | | `motion-reduce:transition-opacity` | com movimento reduzido, aparece de uma vez (como a gaveta) |
//! | | `before:pointer-events-none` | o reflexo não recebe o mouse (não tem ouvintes) |
//! | | `before:absolute before:inset-0 before:rounded-[calc(var(--radius-2xl)-1px)] before:shadow-[0_1px_--theme(--color-black/4%)] dark:before:shadow-[0_-1px_--theme(--color-white/6%)]` | o reflexo de 1 px ([`crate::style::edge_highlight`]) |
//! | `DialogPopup` (close) | `absolute end-2 top-2` + `Button size="icon" variant="ghost"` | o X |
//! | `DialogHeader` | `flex flex-col gap-2 p-6 in-[[data-slot=dialog-popup]:has([data-slot=dialog-panel])]:pb-3` | o `DrawerHeader` (mesmas classes) |
//! | `DialogFooter` | `flex flex-col-reverse gap-2 px-6 sm:flex-row sm:justify-end sm:rounded-b-[calc(var(--radius-2xl)-1px)]` | o `DrawerFooter`, cantos de baixo 15 |
//! | | `border-t bg-muted/72 py-4` (default); `in-[[data-slot=dialog-popup]:has([data-slot=dialog-panel])]:pt-3 pt-4 pb-6` (bare) | as mesmas variantes da gaveta |
//! | `DialogTitle` | `font-bold font-heading text-xl leading-none` | o `DrawerTitle` |
//! | `DialogDescription` | `text-muted-foreground text-sm` | o `DrawerDescription` |
//! | `DialogPanel` | `p-6 in-[[data-slot=dialog-popup]:has([data-slot=dialog-header])]:pt-1 in-[[data-slot=dialog-popup]:has([data-slot=dialog-footer]:not(.border-t))]:pb-1` + `ScrollArea overscrollContain scrollFade` | o `DrawerPanel` |
//!
//! `not-dark:bg-clip-padding`: o fundo num filho dentro da borda, no claro.
//! `outline-none`, `will-change-transform`,
//! `origin-center` e `supports-[-webkit-touch-callout:none]:absolute`: sem
//! efeito no GPUI.
//!
//! - Not ported: a escala (`sm:scale-[calc(1-0.1*var(--nested-dialogs))]`, `motion-safe:sm:data-ending-style:scale-98 motion-safe:sm:data-starting-style:scale-98`); como no Tooltip e no Toast, só a opacidade anima.
//! - Not ported: `bottomStickOnMobile` (`max-sm:grid-rows-[1fr_auto] max-sm:p-0 max-sm:pt-12`, `max-sm:max-w-none max-sm:origin-bottom max-sm:rounded-none max-sm:border-x-0 max-sm:border-t max-sm:border-b-0 motion-safe:max-sm:data-ending-style:translate-y-4 motion-safe:max-sm:data-starting-style:translate-y-4 max-sm:before:hidden max-sm:before:rounded-none`) e `max-sm:pb-4` do cabeçalho: só abaixo de `sm`; a documentação é de desktop.
//! - Not ported: `portalProps`, `closeProps`, `DialogOverlay`/`DialogContent` (apelidos).

use std::rc::Rc;
use std::time::Duration;

use crate::button::{Button, ButtonSize, ButtonVariant};
use crate::drawer::{
    BUILDING, DrawerFooterVariant, LayerScope, OpenChange, OpenChangeComplete, PRIORITY, Timing,
    backdrop_color, edge,
};
#[allow(unused_imports)]
use crate::engine::prelude::*;
use crate::icon::IconName;
use crate::kit::base::FocusTrapElement as _;
use crate::kit::base::actions::Cancel;
use crate::kit::{
    AnyElement, App, Div, InteractiveElement as _, IntoElement, KeyBinding, MouseButton,
    ParentElement, RenderOnce, Role, SharedString, Stateful, StatefulInteractiveElement as _,
    StyleRefinement, Styled, Window, anchored, base::StyledExt as _, deferred, div, point,
    prelude::FluentBuilder as _, px,
};
use crate::style::shadow_lg;
use crate::theme::ActiveTheme;

pub use crate::drawer::{
    DrawerChangeReason as DialogChangeReason, DrawerClose as DialogClose,
    DrawerDescription as DialogDescription, DrawerFooter as DialogFooter,
    DrawerFooterVariant as DialogFooterVariant, DrawerHandle as DialogHandle,
    DrawerHeader as DialogHeader, DrawerOpenChange as DialogOpenChange, DrawerPanel as DialogPanel,
    DrawerTitle as DialogTitle, DrawerTrigger as DialogTrigger,
};

const CONTEXT: &str = "Dialog";

/// Escape fecha o Dialog da frente.
pub fn init(cx: &mut App) {
    cx.bind_keys([KeyBinding::new("escape", Cancel, Some(CONTEXT))]);
}

/// O popup: `ease-in-out` do Tailwind v4 (`--ease-in-out`), que é a mesma
/// curva padrão das transições (`cubic-bezier(0.4, 0, 0.2, 1)`).
fn ease_in_out(t: f32) -> f32 {
    crate::style::ease(t)
}

/// O andamento fica linear no estado; cada parte aplica a própria curva
/// (o popup `ease-in-out`, o fundo a padrão do Tailwind).
fn linear(t: f32) -> f32 {
    t
}

/// `duration-200`.
const TIMING: Timing = Timing {
    open: Duration::from_millis(200),
    close: Duration::from_millis(200),
    curve: linear,
};

/// O valor de uma transição CSS no andamento linear `t` (0 fechado, 1
/// aberto): abrindo, a curva sobe de 0; fechando, desce de 1 pela mesma
/// curva no tempo que passou.
fn eased(t: f32, opening: bool, curve: fn(f32) -> f32) -> f32 {
    if opening {
        curve(t)
    } else {
        1. - curve(1. - t)
    }
}

/// `rounded-2xl`.
const RADIUS: f32 = 16.;
/// Desempate do arredondamento ao pixel físico. As linhas `1fr`/`3fr`
/// deixam o popup em quartos de pixel (o `p-dialog-1`: 16 + (868 − 327) / 4 =
/// 151,25, ou 302,5 px físicos a 200 %). O Chrome arredonda o meio para cima
/// (303) e o GPUI para zero (302, `round_half_toward_zero` do `taffy.rs`): o
/// popup inteiro ficava meio pixel acima. Um padding não serve (o GPUI
/// arredonda as medidas escritas ao pixel físico); a fração a mais vai no
/// espaço de cima (`1fr` vira `1 + TIE_BREAK`), que o leva ~0,19 × TIE_BREAK
/// do espaço livre para baixo: 0,006 px físico no exemplo, menos que 1/32
/// (a unidade de layout do Chrome a 200 %) até 4000 px livres. Só decide os
/// empates.
const TIE_BREAK: f32 = 1. / 32768.;
/// `max-w-lg`.
const MAX_WIDTH: f32 = 512.;

type PopupBuilder = Rc<dyn Fn(&DialogHandle, &mut Window, &mut App) -> DialogPopup>;
/// Esc dentro do popup antes de fechar: `true` se já tratou (voltar uma
/// página da [`crate::DialogNavigation`]).
pub(crate) type EscapeHook = Rc<dyn Fn(&mut Window, &mut App) -> bool>;

/// Dialog: o estado ([`DialogHandle`]), os filhos (normalmente o
/// [`DialogTrigger`]) e o popup, montado só enquanto aparece.
#[derive(IntoElement)]
pub struct Dialog {
    handle: DialogHandle,
    open: Option<bool>,
    children: Vec<AnyElement>,
    popup: Option<PopupBuilder>,
    on_open_change: Vec<OpenChange>,
    on_open_change_complete: Vec<OpenChangeComplete>,
}

impl Dialog {
    pub fn new(handle: &DialogHandle) -> Self {
        Self {
            handle: handle.clone(),
            open: None,
            children: Vec::new(),
            popup: None,
            on_open_change: Vec::new(),
            on_open_change_complete: Vec::new(),
        }
    }

    /// `open` controlado: o Dialog segue este valor; os pedidos de abrir e
    /// fechar chegam só por [`Self::on_open_change`].
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// `onOpenChange(open, details)`; `details.cancel()` impede a mudança.
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &DialogOpenChange, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change.push(Rc::new(handler));
        self
    }

    /// `onOpenChangeComplete`: chamado quando a saída termina (`false`).
    pub fn on_open_change_complete(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change_complete.push(Rc::new(handler));
        self
    }

    /// `DialogPopup`: montado a cada quadro em que o Dialog aparece.
    /// Aceita também o [`crate::AlertDialogPopup`].
    pub fn popup<P: Into<DialogPopup>>(
        mut self,
        popup: impl Fn(&DialogHandle, &mut Window, &mut App) -> P + 'static,
    ) -> Self {
        self.popup = Some(Rc::new(move |handle, window, cx| {
            popup(handle, window, cx).into()
        }));
        self
    }
}

impl ParentElement for Dialog {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Dialog {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let handle = self.handle.clone();
        handle.sync(
            Some(TIMING),
            self.open,
            self.on_open_change.clone(),
            self.on_open_change_complete.clone(),
            window,
            cx,
        );
        let root = if self.children.is_empty() {
            div().absolute().size_0()
        } else {
            div().flex().children(self.children)
        };
        let (progress, running) = handle.progress(cx);
        if !(handle.is_open(cx) || running) {
            return root;
        }
        if running {
            window.request_animation_frame();
        }
        let Some(builder) = self.popup else {
            return root;
        };
        BUILDING.with(|b| b.borrow_mut().push(handle.clone()));
        let popup = builder(&handle, window, cx);
        BUILDING.with(|b| b.borrow_mut().pop());
        let depth = handle.depth(cx);
        let layer = layer(&handle, popup, progress, depth, window, cx);
        let priority = PRIORITY + 10 * depth;
        root.child(
            deferred(LayerScope {
                priority,
                child: layer,
            })
            .with_priority(priority),
        )
    }
}

/// Backdrop, viewport e popup, na janela inteira.
fn layer(
    handle: &DialogHandle,
    mut popup: DialogPopup,
    progress: f32,
    depth: usize,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let viewport = window.viewport_size();
    let focus = handle.take_initial_focus(window, cx);
    let nested = handle.nested_progress(cx);
    let close = handle.clone();
    let cancel = handle.clone();
    // Aqui, e não no popup: o foco pode estar na própria camada (um clique no
    // vazio, uma página sem nada focável), e o Esc não passaria por ele.
    let escape = popup.escape.take();
    let opening = handle.is_open(cx);
    let backdrop = (depth == 0).then(|| {
        div()
            .absolute()
            .inset_0()
            .opacity(eased(progress, opening, crate::style::ease))
            .bg(backdrop_color()) // bg-black/32
            .backdrop_blur(px(8.)) // backdrop-blur-sm
    });
    // `grid grid-rows-[1fr_auto_3fr] justify-items-center p-4`.
    let grow = |share: f32| {
        let mut spacer = div().flex_basis(px(0.)).min_h_0();
        spacer.style().flex_grow = Some(share);
        spacer.style().flex_shrink = Some(1.);
        spacer
    };
    let dismissible = popup.dismissible;
    let top = popup.top;
    // `opacity-[calc(1-var(--nested-dialogs))]` com a transição do popup.
    let nested = eased(nested, nested > 0., ease_in_out);
    let surface = popup.render(
        eased(progress, opening, ease_in_out) * (1. - nested),
        handle,
        cx,
    );
    let view = if top {
        // `CommandDialogViewport`: `fixed inset-0 flex flex-col items-center
        // px-4 py-[max(--spacing(4),4vh)] sm:py-[10vh]`.
        let padding_y = if viewport.width >= px(640.) {
            viewport.height * 0.1
        } else {
            (viewport.height * 0.04).max(px(16.))
        };
        div()
            .absolute()
            .inset_0()
            .flex()
            .flex_col()
            .items_center()
            .px(px(16.))
            .py(padding_y)
            .child(surface)
    } else {
        div()
            .absolute()
            .inset_0()
            .flex()
            .flex_col()
            .items_center()
            .p(px(16.))
            // gpui: o meio pixel físico vai para baixo, como no Chrome ([`TIE_BREAK`]).
            .child(grow(1. + TIE_BREAK))
            .child(surface)
            .child(grow(3.))
    };
    let id = handle.entity_id();
    let layer = div()
        .id(("coss-dialog-layer", id))
        .w(viewport.width)
        .h(viewport.height)
        .occlude()
        .role(Role::Dialog)
        .key_context(CONTEXT)
        .on_action(move |_: &Cancel, window, cx| {
            if escape.as_ref().is_some_and(|escape| escape(window, cx)) {
                return;
            }
            cancel.request(false, DialogChangeReason::EscapeKey, window, cx);
        })
        .on_scroll(|_, _, cx| cx.stop_propagation())
        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
            if dismissible {
                close.request(false, DialogChangeReason::OutsidePress, window, cx);
            }
        })
        .children(backdrop)
        .child(view)
        .focus_trap(("coss-dialog-trap", id), &focus);
    anchored()
        .position(point(px(0.), px(0.)))
        .child(layer)
        .into_any_element()
}

enum Part {
    Header(DialogHeader),
    Panel(DialogPanel),
    Footer(DialogFooter),
    Element(AnyElement),
}

/// DialogPopup: a superfície, com as partes na ordem em que entram.
pub struct DialogPopup {
    show_close_button: bool,
    close_label: SharedString,
    label: Option<SharedString>,
    parts: Vec<Part>,
    escape: Option<EscapeHook>,
    dismissible: bool,
    /// A viewport do `CommandDialogPopup` (no alto, não centrada).
    top: bool,
    /// Extensão [`Self::sidebar`]: a coluna da Sidebar à esquerda.
    sidebar: Option<AnyElement>,
    /// `--sidebar-width` da coluna (padrão 16rem).
    sidebar_width: f32,
    style: StyleRefinement,
}

impl Default for DialogPopup {
    fn default() -> Self {
        Self::new()
    }
}

impl DialogPopup {
    pub fn new() -> Self {
        Self {
            show_close_button: true,
            close_label: "Close".into(),
            label: None,
            parts: Vec::new(),
            escape: None,
            dismissible: true,
            top: false,
            sidebar: None,
            sidebar_width: crate::sidebar::SIDEBAR_WIDTH,
            style: StyleRefinement::default(),
        }
    }

    /// **Extensão** (não existe no coss ui; pedido do usuário de 12/12/2026
    /// para o modal de configurações do Zapzap): uma coluna de Sidebar à
    /// esquerda do popup, com o fundo da Sidebar portada (`bg-sidebar
    /// text-sidebar-foreground`, `w-(--sidebar-width)` = 256 px, `border-r`),
    /// o cabeçalho e o painel na coluna da direita, sobre o fundo do popup, e
    /// o rodapé embaixo das duas colunas, de ponta a ponta. O conteúdo da
    /// coluna são peças da Sidebar ([`crate::SidebarGroup`],
    /// [`crate::SidebarMenu`], [`crate::SidebarMenuButton`]). A largura e a
    /// altura do popup vêm do chamador (`.max_w(..)`, `.h(..)`), como o
    /// `className` do original; um cabeçalho com uma ação ao lado do título
    /// é o próprio `DialogHeader` em linha (`.flex_row().items_center()`).
    pub fn sidebar(mut self, sidebar: impl IntoElement) -> Self {
        self.sidebar = Some(sidebar.into_any_element());
        self
    }

    /// A largura da coluna do [`Self::sidebar`]: o `--sidebar-width` que o
    /// `SidebarProvider` do coss recebe no `style` (padrão 16rem = 256 px).
    pub fn sidebar_width(mut self, width: f32) -> Self {
        self.sidebar_width = width;
        self
    }

    /// `showCloseButton` (padrão `true`): o X no canto de cima.
    pub fn show_close_button(mut self, show: bool) -> Self {
        self.show_close_button = show;
        self
    }

    /// O nome acessível do X (padrão "Close").
    pub fn close_label(mut self, label: impl Into<SharedString>) -> Self {
        self.close_label = label.into();
        self
    }

    /// `aria-label` do Dialog (sem título).
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn header(mut self, header: DialogHeader) -> Self {
        self.parts.push(Part::Header(header));
        self
    }

    pub fn panel(mut self, panel: DialogPanel) -> Self {
        self.parts.push(Part::Panel(panel));
        self
    }

    pub fn footer(mut self, footer: DialogFooter) -> Self {
        self.parts.push(Part::Footer(footer));
        self
    }

    /// Outro elemento entre as partes (uma lista virtual no lugar do painel).
    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.parts.push(Part::Element(child.into_any_element()));
        self
    }

    /// Clique fora fecha (padrão); o [`crate::AlertDialog`] não fecha.
    pub(crate) fn dismissible(mut self, dismissible: bool) -> Self {
        self.dismissible = dismissible;
        self
    }

    /// A viewport do [`crate::CommandDialogPopup`]: o popup no alto da
    /// janela (`py-[max(16px,4vh)] sm:py-[10vh]`), sem os espaços `1fr`/`3fr`.
    pub(crate) fn top(mut self) -> Self {
        self.top = true;
        self
    }

    pub(crate) fn on_escape(mut self, hook: EscapeHook) -> Self {
        self.escape = Some(hook);
        self
    }

    fn render(self, opacity: f32, handle: &DialogHandle, cx: &App) -> Stateful<Div> {
        let theme = *cx.theme();
        let has_header = self.parts.iter().any(|p| matches!(p, Part::Header(_)));
        let has_panel = self.parts.iter().any(|p| matches!(p, Part::Panel(_)));
        let has_bare_footer = self
            .parts
            .iter()
            .any(|p| matches!(p, Part::Footer(f) if f.variant == DrawerFooterVariant::Bare));
        // `sm:rounded-b-[calc(var(--radius-2xl)-1px)]`.
        let footer_corners = [RADIUS - 1., RADIUS - 1.];
        // O painel por último (sem rodapé) encosta nos cantos de baixo.
        let last = self.parts.len().saturating_sub(1);
        let panel_last = matches!(self.parts.last(), Some(Part::Panel(_)));
        let footers: Vec<bool> = self
            .parts
            .iter()
            .map(|p| matches!(p, Part::Footer(_)))
            .collect();
        let parts = self
            .parts
            .into_iter()
            .enumerate()
            .map(|(ix, part)| match part {
                Part::Header(header) => header.into_element(has_panel).into_any_element(),
                Part::Panel(panel) => panel.into_element(
                    has_header,
                    has_bare_footer,
                    if panel_last && ix == last {
                        RADIUS - 1.
                    } else {
                        0.
                    },
                ),
                Part::Footer(footer) => {
                    let footer = if footer.variant == DrawerFooterVariant::Default {
                        footer.py(px(16.)) // py-4
                    } else {
                        footer
                    };
                    footer
                        .into_element(has_panel, footer_corners, &theme)
                        .into_any_element()
                }
                Part::Element(element) => element,
            });
        let id = handle.entity_id();
        let close_label = self.close_label;
        let close = self.show_close_button.then(|| {
            let handle = handle.clone();
            div().absolute().top(px(8.)).right(px(8.)).child(
                Button::new(("coss-dialog-close", id))
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Icon)
                    .icon(IconName::X)
                    .accessibility_label(close_label)
                    .on_click(move |_, window, cx| {
                        handle.request(false, DialogChangeReason::ClosePress, window, cx)
                    }),
            )
        });
        // Extensão `sidebar`: a coluna da Sidebar e a das partes lado a lado;
        // o rodapé embaixo das duas, de ponta a ponta.
        let parts: Vec<AnyElement> = match self.sidebar {
            Some(sidebar) => {
                let (mut side, mut bottom) = (Vec::new(), Vec::new());
                for (part, footer) in parts.zip(footers) {
                    if footer {
                        bottom.push(part);
                    } else {
                        side.push(part);
                    }
                }
                let corner = px(RADIUS - 1.);
                let column = crate::sidebar::surface(div(), cx)
                    .flex_none()
                    .w(px(self.sidebar_width))
                    .min_h_0()
                    .rounded_tl(corner)
                    .when(bottom.is_empty(), |this| this.rounded_bl(corner))
                    .border_r_1()
                    .border_color(theme.border)
                    .child(sidebar);
                let body = div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .child(column)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w_0()
                            .min_h_0()
                            .children(side),
                    )
                    .into_any_element();
                std::iter::once(body).chain(bottom).collect()
            }
            None => parts.collect(),
        };
        let keep = handle.clone();
        div()
            .id(("coss-dialog-popup", id))
            .occlude()
            .on_any_mouse_down(move |_, window, cx| keep.focus_from_press(window, cx))
            .relative()
            .children(crate::drawer::modal_probe(handle, cx))
            // `not-dark:bg-clip-padding`: no claro, o fundo fica dentro da
            // borda (translúcida), que mostra o véu por baixo e não o fundo.
            .when(!theme.is_dark, |this| {
                this.child(
                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_full()
                        .rounded(px(15.)) // gpui: bg-clip-padding, raio de dentro (rounded-2xl 16 − border 1)
                        .bg(theme.popover),
                )
            })
            .flex()
            .flex_col()
            .flex_shrink_0()
            .max_h_full()
            .min_h_0()
            .w_full()
            .min_w_0()
            .max_w(px(MAX_WIDTH))
            .opacity(opacity)
            .rounded(px(16.)) // rounded-2xl
            .border_1()
            .border_color(theme.border)
            .when(theme.is_dark, |this| this.bg(theme.popover))
            .text_color(theme.popover_foreground)
            .shadow(shadow_lg(0.05))
            .when_some(self.label, |this, label| this.aria_label(label))
            .child(edge(&theme, [RADIUS; 4]))
            .children(parts)
            .children(close)
            .refine_style(&self.style)
    }
}

impl Styled for DialogPopup {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}
