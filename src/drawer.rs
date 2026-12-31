//! Drawer — `apps/ui/registry/default/ui/drawer.tsx` do coss ui.
//!
//! O cabeçalho, o rodapé, o painel, o título e a descrição daqui são também
//! os do [`crate::Dialog`] (`apps/ui/registry/default/ui/dialog.tsx`) e do
//! [`crate::AlertDialog`] (`apps/ui/registry/default/ui/alert-dialog.tsx`):
//! as classes são as mesmas, e o estado modal ([`DrawerHandle`]) também.
//!
//! Painel que entra por uma borda da janela, sobre um fundo escurecido. O
//! comportamento é o do `Drawer` do Base UI (o mesmo do Dialog): modal (nada
//! por baixo reage), foco preso dentro dele (`focus_trap` do `gpui-base`),
//! Escape e clique fora fecham, o foco volta ao gatilho e a entrada e a saída
//! animam (`transition-[transform,…] duration-450
//! ease-[cubic-bezier(0.32,0.72,0,1)]`; a saída, com
//! `data-ending-style:duration-[calc(var(--drawer-swipe-strength)*400ms)]`,
//! leva 400 ms sem gesto). Gavetas abertas dentro de outra empilham: a de
//! trás fica com a altura da da frente, aparece 23 px acima dela
//! (`--peek`) e escurece.
//!
//! ```ignore
//! let drawer = DrawerHandle::new("notifications", window, cx);
//! Drawer::new(&drawer)
//!     .child(DrawerTrigger::new(&drawer, Button::new("open").variant(ButtonVariant::Outline).label("Open drawer")))
//!     .popup(|drawer, _, _| {
//!         DrawerPopup::new()
//!             .show_bar(true)
//!             .header(DrawerHeader::new().child(DrawerTitle::new("Notifications")))
//!             .footer(DrawerFooter::new().child(DrawerClose::new(drawer, Button::new("close").label("Close"))))
//!     })
//! ```
//!
//! ## Registro de conversão
//!
//! Partes com as classes do original (`drawer.tsx`) e onde cada uma está:
//!
//! | Parte | Classes | Aqui |
//! |---|---|---|
//! | `DrawerBackdrop` | `fixed inset-0 z-50 bg-black/32 transition-opacity duration-450 ease-[cubic-bezier(0.32,0.72,0,1)] data-ending-style:opacity-0 data-starting-style:opacity-0 data-ending-style:duration-[calc(var(--drawer-swipe-strength)*400ms)]` | fundo da camada; a opacidade segue o progresso da entrada (450 ms) e da saída (400 ms) |
//! | | `opacity-[calc(1-var(--drawer-swipe-progress))] data-swiping:duration-0` | sem gesto de arrastar o progresso do gesto é 0 (Not ported: o gesto) |
//! | | `supports-[-webkit-touch-callout:none]:absolute` | só no Safari do iOS (sem efeito) |
//! | `DrawerViewport` | `fixed inset-0 z-50 [--bleed:--spacing(12)] [--inset:0px] touch-none` | a camada inteira; `--bleed` = 48 px, `--inset` = 0 |
//! | | `grid grid-rows-[1fr_auto] pt-[max(--spacing(2),env(safe-area-inset-top,0px))]` (bottom) | coluna com o popup embaixo, `pt` 8 |
//! | | `after:pointer-events-none after:fixed after:inset-x-0 after:bottom-0 after:h-(--bleed) after:bg-popover data-closed:after:opacity-0 has-[[data-swiping]]:after:opacity-0` (bottom) | faixa `bg-popover` de 48 px no pé da janela enquanto aberto |
//! | | `grid-rows-[auto_1fr] pb-12` (top), `flex justify-start` (left), `flex justify-end` (right) | coluna/linha com o popup no lado certo |
//! | | `px-(--inset) sm:[--inset:--spacing(4)]`, `pt-(--inset)`, `pb-(--inset)`, `sm:after:hidden` (inset) | `--inset` = 16 px nos lados indicados; sem a faixa |
//! | `DrawerPopup` | `relative flex max-h-full min-h-0 w-full min-w-0 flex-col bg-popover not-dark:bg-clip-padding text-popover-foreground shadow-lg/5 outline-none` | a superfície (no claro, o fundo dentro da borda) |
//! | | `transition-[transform,box-shadow,height,background-color] duration-450 ease-[cubic-bezier(0.32,0.72,0,1)] will-change-transform` | deslocamento, sombra, altura e fundo animados juntos |
//! | | `data-ending-style:shadow-transparent data-starting-style:shadow-transparent` | a sombra entra e sai com o progresso |
//! | | `before:pointer-events-none before:absolute before:inset-0 before:shadow-[0_1px_--theme(--color-black/4%)] dark:before:shadow-[0_-1px_--theme(--color-white/6%)]` | [`edge`] (o reflexo com os cantos de cada lado) |
//! | | `after:pointer-events-none after:absolute after:bg-popover` com `after:inset-x-0 after:top-full after:h-(--bleed)` (bottom), `after:bottom-full` (top), `after:inset-y-0 after:end-full after:w-(--bleed)` (left), `after:start-full` (right) | a sobra de 48 px do lado de fora da borda |
//! | | `data-swiping:select-none` | sem efeito (texto de div não é selecionável no GPUI) |
//! | | `[--peek:calc(--spacing(6)-1px)] [--stack-step:0.05] [--stack-progress:clamp(0,var(--drawer-swipe-progress),1)] [--stack-peek-offset:max(0px,calc((var(--nested-drawers)-var(--stack-progress))*var(--peek)))] data-nested-drawer-open:overflow-hidden` | gaveta aninhada aberta: 23 px de deslocamento vezes o progresso da da frente |
//! | | `data-nested-drawer-open:bg-[color-mix(in_srgb,var(--popover),var(--color-black)_calc(2%*(var(--nested-drawers)-var(--stack-progress))))] dark:data-nested-drawer-open:bg-[color-mix(in_srgb,var(--popover),var(--color-black)_calc(6%*(var(--nested-drawers)-var(--stack-progress))))]` | fundo misturado com 2 % (6 % no escuro) de preto |
//! | | `h-(--drawer-height,auto) [--height:max(0px,calc(var(--drawer-frontmost-height,var(--drawer-height))))] data-nested-drawer-open:h-(--height)` (bottom e top) | [`DrawerPopup::height`]; aninhada aberta: a altura da da frente |
//! | | `z-1 row-start-2 border-t data-starting-style:transform-[translateY(calc(100%+env(safe-area-inset-bottom,0px)+var(--inset)))] data-ending-style:transform-[translateY(calc(100%+env(safe-area-inset-bottom,0px)+var(--inset)))] has-data-[slot=drawer-bar]:pt-2` (bottom) | entra de baixo (altura + inset); com a barra, `pt` 8 |
//! | | `data-starting-style:transform-[translateY(calc(-100%-var(--inset)))] data-ending-style:transform-[translateY(calc(-100%-var(--inset)))] border-b has-data-[slot=drawer-bar]:pb-2` (top) | entra de cima |
//! | | `data-starting-style:transform-[translateX(calc(-100%-var(--inset)))] data-ending-style:transform-[translateX(calc(-100%-var(--inset)))] w-[calc(100%-(--spacing(12)))] max-w-md border-e has-data-[slot=drawer-bar]:pe-2` (left) | largura `min(janela − 48, 448)` |
//! | | `data-ending-style:transform-[translateX(calc(100%+var(--inset)))] data-starting-style:transform-[translateX(calc(100%+var(--inset)))] col-start-2 border-s has-data-[slot=drawer-bar]:ps-2` (right) | entra da direita |
//! | | `rounded-t-2xl`, `rounded-b-2xl`, `rounded-e-2xl`, `rounded-s-2xl` (variantes com canto) | raio 16 nos cantos do lado de dentro |
//! | | `before:rounded-t-[calc(var(--radius-2xl)-1px)]`, `before:rounded-b-[calc(var(--radius-2xl)-1px)]`, `before:rounded-e-[calc(var(--radius-2xl)-1px)]`, `before:rounded-s-[calc(var(--radius-2xl)-1px)]` (default) | o reflexo com raio 15 |
//! | | `**:data-[slot=drawer-footer]:rounded-b-[calc(var(--radius-2xl)-1px)]`, `**:data-[slot=drawer-footer]:rounded-ee-[calc(var(--radius-2xl)-1px)]`, `**:data-[slot=drawer-footer]:rounded-es-[calc(var(--radius-2xl)-1px)]` | o fundo do rodapé com raio 15 nos cantos de baixo |
//! | | `before:hidden sm:rounded-2xl sm:border sm:after:bg-transparent sm:before:rounded-[calc(var(--radius-2xl)-1px)] sm:**:data-[slot=drawer-footer]:rounded-b-[calc(var(--radius-2xl)-1px)]` (inset) | borda inteira, raio 16 nos quatro cantos, sem reflexo nem sobra |
//! | | `[--stack-step:0]` (straight) | sem efeito aqui (a escala não existe; ver Not ported) |
//! | | `[--scale-base:calc(max(0,1-(var(--nested-drawers)*var(--stack-step))))] [--scale:clamp(0,calc(var(--scale-base)+(var(--stack-step)*var(--stack-progress))),1)] [--shrink:calc(1-var(--scale))]` | Not ported: a escala de 95 % da gaveta de trás (o GPUI não escala caixas) |
//! | | `data-nested-drawer-open:transform-[translateY(calc(var(--drawer-swipe-movement-y)-var(--stack-peek-offset)-(var(--shrink)*var(--height))))_scale(var(--scale))] origin-[50%_calc(100%-var(--inset))]`, `data-nested-drawer-open:transform-[translateY(calc(var(--drawer-swipe-movement-y)+var(--stack-peek-offset)+(var(--shrink)*var(--height))))_scale(var(--scale))] origin-[50%_var(--inset)]`, `data-nested-drawer-open:transform-[translateX(calc(var(--drawer-swipe-movement-x)+var(--stack-peek-offset)))_scale(var(--scale))] origin-right`, `data-nested-drawer-open:transform-[translateX(calc(var(--drawer-swipe-movement-x)-var(--stack-peek-offset)))_scale(var(--scale))] origin-left` | o deslocamento de 23 px (`--stack-peek-offset`); a escala, Not ported |
//! | | `transform-[translateY(calc(var(--keyboard-snap-offset)+var(--drawer-swipe-movement-y)))]`, `transform-[translateY(var(--drawer-swipe-movement-y))]`, `transform-[translateX(var(--drawer-swipe-movement-x))]` | parado no lugar: sem gesto nem teclado virtual (Not ported) |
//! | `DrawerPopup` (close) | `absolute end-2 top-2 z-1` | o botão `ghost`/`icon` com o X |
//! | `DrawerHeader` | `flex flex-col gap-2 p-6 in-[[data-slot=drawer-popup]:has([data-slot=drawer-panel])]:pb-3 max-sm:pb-4 cursor-default` | `pb` 12 quando o popup tem painel |
//! | `DrawerFooter` | `flex flex-col-reverse gap-2 px-6 pb-(--safe-area-inset-bottom,0px) sm:flex-row sm:justify-end cursor-default` | linha alinhada ao fim |
//! | | `border-t bg-muted/72 pt-4 pb-[calc(env(safe-area-inset-bottom,0px)+--spacing(4))]` (default) | borda, fundo, `pt`/`pb` 16 |
//! | | `in-[[data-slot=drawer-popup]:has([data-slot=drawer-panel])]:pt-3 pt-4 pb-[calc(env(safe-area-inset-bottom,0px)+--spacing(6))]` (bare) | `pt` 16 (12 com painel), `pb` 24 |
//! | `DrawerTitle` | `font-bold font-heading text-xl leading-none` | 20 px, linha de 20 |
//! | `DrawerDescription` | `text-muted-foreground text-sm` | |
//! | `DrawerPanel` | `p-6 in-[[data-slot=drawer-popup]:has([data-slot=drawer-header])]:pt-1 in-[[data-slot=drawer-popup]:has([data-slot=drawer-footer]:not(.border-t))]:pb-1 cursor-default` | `pt` 4 com cabeçalho, `pb` 4 com rodapé `bare` |
//! | | `touch-auto *:data-[slot=scroll-area-viewport]:pb-0!` (rolável) | a [`ScrollArea`] com `scroll_fade` |
//! | `DrawerBar` | `absolute flex touch-none items-center justify-center p-3 before:rounded-full before:bg-input` | a alça |
//! | | `inset-x-0 before:h-1 before:w-12` com `top-0` (bottom) ou `bottom-0` (top); `inset-y-0 before:h-12 before:w-1` com `right-0` (left) ou `left-0` (right) | traço de 48 × 4 (4 × 48 nos lados) |
//!
//! `touch-none`, `touch-auto`, `select-none`, `cursor-default`,
//! `outline-none` e `will-change-transform`: sem efeito no GPUI.
//!
//! `not-dark:bg-clip-padding`: no claro, o fundo num filho absoluto dentro
//! da borda, com o raio de dentro de cada canto (canto − 1 px; num canto com
//! borda só de um lado o navegador faz uma elipse de 16 × 15, aqui 15), como
//! no [`crate::Dialog`]; no escuro, o fundo no próprio popup.
//!
//! Not ported (registrado também na página Drawer):
//!
//! - Not ported: `DrawerSwipeArea` (`fixed z-50 touch-none`, `inset-x-0 bottom-0 h-8`, `inset-y-0 left-0 w-8`) e o gesto de arrastar para fechar (`--drawer-swipe-movement-*`, `data-swiping`).
//! - Not ported: pontos de parada (`snapPoints`, `--drawer-snap-point-offset`, `--keyboard-snap-offset`) e o teclado virtual (`VirtualKeyboardProvider`, `--drawer-keyboard-inset`, `-mb-[max(0px,calc(var(--keyboard-snap-offset)+clamp(0,1,var(--keyboard-snap-offset)/1px)*var(--drawer-swipe-movement-y,0px)))]`, `pb-[max(0px,calc(max(env(safe-area-inset-bottom,0px),var(--drawer-keyboard-inset,0px))+var(--keyboard-snap-offset)+clamp(0,1,var(--keyboard-snap-offset)/1px)*var(--drawer-swipe-movement-y,0px)))]`, `[--keyboard-snap-offset:max(0px,calc(var(--drawer-snap-point-offset,0px)-var(--drawer-keyboard-inset,0px)))]`, `not-data-starting-style:not-data-ending-style:transition-[transform,box-shadow,height,background-color,margin,padding]`, `data-ending-style:mb-0 data-starting-style:mb-0 data-ending-style:pb-0 data-starting-style:pb-0`).
//! - Not ported: a escala de 95 % das gavetas de trás (`scale(var(--scale))`).
//! - `backdrop-blur-sm`: `backdrop_blur(px(8.))` no fundo (GPUI do fork, correção 26); só o renderer do Windows desenha o desfoque, nas outras plataformas fica só o `bg-black/32`.
//! - Not ported: `DrawerMenu` e as peças dele (só aparecem abaixo de `md`; a documentação é de desktop): `-m-2 flex flex-col`; `flex min-h-9 w-full cursor-default select-none items-center gap-2 rounded-sm px-2 py-1 text-base text-foreground outline-none hover:bg-accent hover:text-accent-foreground disabled:pointer-events-none disabled:opacity-64 data-[variant=destructive]:text-destructive-foreground sm:min-h-8 sm:text-sm [&>svg:not([class*='opacity-'])]:opacity-80 [&>svg:not([class*='size-'])]:size-4.5 sm:[&>svg:not([class*='size-'])]:size-4 [&>svg]:pointer-events-none [&>svg]:-mx-0.5 [&>svg]:shrink-0`;
//!   Not ported: `mx-2 my-1 h-px bg-border`; `px-2 py-1.5 font-medium text-muted-foreground text-xs`; `[&_svg:not(:last-child)]:-mx-0.5 [&_svg:not([class*='size-'])]:size-4.5 sm:[&_svg:not([class*='size-'])]:size-4 [&_svg]:pointer-events-none [&_svg]:shrink-0`; `ms-auto -me-0.5 opacity-80`;
//!   Not ported: `grid data-disabled:pointer-events-none data-disabled:opacity-64 [&_svg:not([class*='opacity-'])]:opacity-80 [&_svg]:-mx-0.5`; `grid-cols-[minmax(0,1fr)_auto] gap-4 pe-1.5`; `grid-cols-[1rem_minmax(0,1fr)] pe-4`; `wrap-anywhere col-start-1 min-w-0`;
//!   Not ported: `inset-shadow-[0_1px_--theme(--color-black/4%)] inline-flex h-[calc(var(--thumb-size)+2px)] w-[calc(var(--thumb-size)*2-2px)] shrink-0 rounded-full p-px transition-[background-color,box-shadow] duration-200 [--thumb-size:--spacing(4)] focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-1 focus-visible:ring-offset-background data-checked:bg-primary data-unchecked:bg-input sm:[--thumb-size:--spacing(3)]`;
//!   Not ported: `pointer-events-none block aspect-square h-full in-[[data-slot=drawer-menu-checkbox-item][data-checked]]:origin-[var(--thumb-size)_50%] in-[[data-slot=drawer-menu-checkbox-item][data-checked]]:translate-x-[calc(var(--thumb-size)-4px)] in-[[data-slot=drawer-menu-checkbox-item]:active]:not-data-disabled:scale-x-110 in-[[data-slot=drawer-menu-checkbox-item]:active]:rounded-[var(--thumb-size)/calc(var(--thumb-size)*1.10)] rounded-(--thumb-size) bg-background shadow-sm/5 [transition:translate_.15s,border-radius_.15s,scale_.1s_.1s,transform-origin_.15s]`.
//! - Not ported: `allowSelection` (`DrawerContent`), `portalProps`, `swipeDirection`.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use crate::button::{Button, ButtonSize, ButtonVariant};
#[allow(unused_imports)]
use crate::engine::prelude::*;
use crate::icon::IconName;
use crate::kit::base::FocusTrapElement as _;
use crate::kit::base::actions::Cancel;
use crate::kit::{
    AnyElement, App, AppContext as _, Div, ElementId, Entity, FocusHandle, FontWeight, Hsla,
    InteractiveElement as _, IntoElement, KeyBinding, MouseButton, ParentElement, RenderOnce, Role,
    SharedString, StatefulInteractiveElement as _, StyleRefinement, Styled, Task, WeakEntity,
    Window, anchored, base::StyledExt as _, canvas, deferred, div, hsla, point,
    prelude::FluentBuilder as _, px, relative,
};
use crate::scroll_area::ScrollArea;
use crate::style::{Transition, cubic_bezier, shadow_lg};
use crate::theme::{ActiveTheme, Theme, with_alpha};

const CONTEXT: &str = "Drawer";

/// Escape fecha a gaveta da frente.
pub fn init(cx: &mut App) {
    cx.bind_keys([KeyBinding::new("escape", Cancel, Some(CONTEXT))]);
}

/// `duration-450`.
const OPEN_DURATION: Duration = Duration::from_millis(450);
/// `data-ending-style:duration-[calc(var(--drawer-swipe-strength)*400ms)]`:
/// sem gesto, a força é 1.
const CLOSE_DURATION: Duration = Duration::from_millis(400);
/// `[--bleed:--spacing(12)]`.
const BLEED: f32 = 48.;
/// `[--peek:calc(--spacing(6)-1px)]`.
const PEEK: f32 = 23.;
/// Abaixo dos popups (`base::POPUP_PRIORITY`, 100): menus, seletores e dicas
/// abertos de dentro da gaveta ficam por cima dela.
pub(crate) const PRIORITY: usize = 50;

/// `ease-[cubic-bezier(0.32,0.72,0,1)]`.
fn curve(t: f32) -> f32 {
    cubic_bezier(0.32, 0.72, 0., 1., t)
}

/// `position` do `Drawer`: a borda de onde a gaveta entra.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DrawerPosition {
    Right,
    Left,
    Top,
    #[default]
    Bottom,
}

impl DrawerPosition {
    fn vertical(self) -> bool {
        matches!(self, Self::Top | Self::Bottom)
    }
}

/// `variant` do `DrawerPopup`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DrawerVariant {
    #[default]
    Default,
    /// Sem cantos arredondados.
    Straight,
    /// Afastada 16 px das bordas, com borda e cantos em volta.
    Inset,
}

/// `variant` do `DrawerFooter`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DrawerFooterVariant {
    /// Borda em cima e fundo `bg-muted/72`.
    #[default]
    Default,
    /// Sem borda nem fundo.
    Bare,
}

/// O que pediu para abrir ou fechar (`details.reason` do Base UI).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DrawerChangeReason {
    TriggerPress,
    ClosePress,
    EscapeKey,
    OutsidePress,
    Imperative,
}

/// Os detalhes de `onOpenChange`: o motivo e o `cancel()`.
pub struct DrawerOpenChange {
    pub reason: DrawerChangeReason,
    cancelled: Cell<bool>,
}

impl DrawerOpenChange {
    /// `details.cancel()`: a gaveta fica como estava.
    pub fn cancel(&self) {
        self.cancelled.set(true);
    }
}

pub(crate) type OpenChange = Rc<dyn Fn(bool, &DrawerOpenChange, &mut Window, &mut App)>;
pub(crate) type OpenChangeComplete = Rc<dyn Fn(bool, &mut Window, &mut App)>;
/// O `onClick` do gatilho.
pub(crate) type ClickExtra = Rc<dyn Fn(&mut Window, &mut App)>;
type PopupBuilder = Rc<dyn Fn(&DrawerHandle, &mut Window, &mut App) -> DrawerPopup>;

/// Durações e curva de abrir e fechar: a gaveta e o [`crate::Dialog`]
/// dividem o mesmo estado modal (foco, aninhamento, `onOpenChange`) e
/// mudam só isto e a superfície.
#[derive(Clone, Copy)]
pub(crate) struct Timing {
    pub open: Duration,
    pub close: Duration,
    pub curve: fn(f32) -> f32,
}

const DRAWER_TIMING: Timing = Timing {
    open: OPEN_DURATION,
    close: CLOSE_DURATION,
    curve,
};

thread_local! {
    /// Prioridade de desenho da camada que está sendo preparada.
    static LAYER: Cell<usize> = const { Cell::new(0) };
}

/// A prioridade de desenho (`deferred`) da gaveta em volta do elemento que
/// está sendo preparado, ou 0 fora de uma gaveta. O que é desenhado adiado
/// dentro dela (a pílula grudada da conversa, [`crate::Sticky`]) usa uma
/// acima desta, senão ficaria por baixo da gaveta.
pub fn layer_priority() -> usize {
    LAYER.with(Cell::get)
}

/// Prepara o conteúdo da camada com [`layer_priority`] valendo.
pub(crate) struct LayerScope {
    pub priority: usize,
    pub child: AnyElement,
}

impl crate::kit::Element for LayerScope {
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
        (self.child.request_layout(window, cx), ())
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
        let previous = LAYER.with(|l| l.replace(self.priority));
        self.child.prepaint(window, cx);
        LAYER.with(|l| l.set(previous));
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

thread_local! {
    /// A gaveta cujo conteúdo está sendo montado: uma gaveta criada ali
    /// dentro é aninhada nela (o contexto do Base UI).
    pub(crate) static BUILDING: RefCell<Vec<DrawerHandle>> = const { RefCell::new(Vec::new()) };
}

/// Estado de uma gaveta (aberta, progresso da animação, foco).
pub struct DrawerState {
    open: bool,
    timing: Timing,
    progress: Transition,
    focus: FocusHandle,
    restore: Option<FocusHandle>,
    pending_focus: bool,
    /// Medida do popup no eixo em que ele entra (altura ou largura).
    size: Rc<Cell<Option<f32>>>,
    parent: Option<WeakEntity<DrawerState>>,
    /// A gaveta aninhada aberta (ou fechando) por cima desta.
    nested: Option<WeakEntity<DrawerState>>,
    controlled: bool,
    on_open_change: Vec<OpenChange>,
    on_open_change_complete: Vec<OpenChangeComplete>,
    complete: Option<Task<()>>,
}

impl DrawerState {
    fn new(cx: &mut App) -> Self {
        Self {
            open: false,
            timing: DRAWER_TIMING,
            progress: Transition::at(0., OPEN_DURATION, Duration::ZERO, curve),
            focus: cx.focus_handle(),
            restore: None,
            pending_focus: false,
            size: Rc::new(Cell::new(None)),
            parent: None,
            nested: None,
            controlled: false,
            on_open_change: Vec::new(),
            on_open_change_complete: Vec::new(),
            complete: None,
        }
    }
}

/// `DrawerCreateHandle`: a gaveta, para abrir e fechar de qualquer lugar
/// (gatilhos fora do `Drawer`, como os da vitrine do chat).
#[derive(Clone)]
pub struct DrawerHandle {
    pub(crate) state: Entity<DrawerState>,
}

impl DrawerHandle {
    /// O estado guardado com este id. Criado dentro do conteúdo de outra
    /// gaveta, fica aninhado nela.
    pub fn new(id: impl Into<ElementId>, window: &mut Window, cx: &mut App) -> Self {
        let id: ElementId = id.into();
        let state = window.use_keyed_state((id, "drawer"), cx, |_, cx| DrawerState::new(cx));
        let parent = BUILDING.with(|b| b.borrow().last().map(|p| p.state.downgrade()));
        state.update(cx, |state, _| state.parent = parent);
        Self { state }
    }

    /// `DrawerCreateHandle()`: uma gaveta fora de qualquer outra, guardada por
    /// quem a cria (gatilhos espalhados pela página).
    pub fn create(cx: &mut App) -> Self {
        Self {
            state: cx.new(|cx| DrawerState::new(cx)),
        }
    }

    pub fn is_open(&self, cx: &App) -> bool {
        self.state.read(cx).open
    }

    /// Abre (motivo `Imperative`).
    pub fn open(&self, window: &mut Window, cx: &mut App) {
        self.request(true, DrawerChangeReason::Imperative, window, cx);
    }

    /// Fecha (motivo `Imperative`).
    pub fn close(&self, window: &mut Window, cx: &mut App) {
        self.request(false, DrawerChangeReason::Imperative, window, cx);
    }

    /// Avisa os `on_open_change`; sem `cancel()` e sem `open` controlado,
    /// abre ou fecha.
    pub fn request(
        &self,
        open: bool,
        reason: DrawerChangeReason,
        window: &mut Window,
        cx: &mut App,
    ) {
        let (current, controlled, listeners) = {
            let state = self.state.read(cx);
            (state.open, state.controlled, state.on_open_change.clone())
        };
        if current == open {
            return;
        }
        let details = DrawerOpenChange {
            reason,
            cancelled: Cell::new(false),
        };
        for listener in &listeners {
            listener(open, &details, window, cx);
        }
        if details.cancelled.get() || controlled {
            return;
        }
        self.set_open(open, window, cx);
    }

    pub(crate) fn set_open(&self, open: bool, window: &mut Window, cx: &mut App) {
        let reduce = cx.reduce_motion();
        let now = crate::clock::instant();
        let parent = self.state.read(cx).parent.clone();
        let weak = self.state.downgrade();
        let focused = window.focused(cx);
        self.state.update(cx, |state, cx| {
            if state.open == open {
                return;
            }
            state.open = open;
            let value = state.progress.value(now);
            let timing = state.timing;
            let duration = match (reduce, open) {
                (true, _) => Duration::ZERO,
                (false, true) => timing.open,
                (false, false) => timing.close,
            };
            state.progress = Transition::at(value, duration, Duration::ZERO, timing.curve);
            state.progress.set(if open { 1. } else { 0. }, now);
            if open {
                state.restore = focused;
                state.pending_focus = true;
            }
            cx.notify();
        });
        if open {
            if let Some(parent) = parent.as_ref().and_then(|p| p.upgrade()) {
                parent.update(cx, |parent, cx| {
                    parent.nested = Some(weak.clone());
                    cx.notify();
                });
            }
            return;
        }
        // O foco volta para quem o tinha ao abrir (`finalFocus`).
        if let Some(handle) = self.state.update(cx, |state, _| state.restore.take()) {
            window.focus(&handle, cx);
        }
        let duration = if reduce {
            Duration::ZERO
        } else {
            self.state.read(cx).timing.close
        };
        let task = window.spawn(cx, async move |cx| {
            cx.background_executor().timer(duration).await;
            cx.update(|window, cx| {
                let Some(state) = weak.upgrade() else {
                    return;
                };
                let (open, listeners, parent) = {
                    let s = state.read(cx);
                    (s.open, s.on_open_change_complete.clone(), s.parent.clone())
                };
                if open {
                    return;
                }
                if let Some(parent) = parent.and_then(|p| p.upgrade()) {
                    parent.update(cx, |parent, cx| {
                        if parent
                            .nested
                            .as_ref()
                            .is_some_and(|n| n.entity_id() == state.entity_id())
                        {
                            parent.nested = None;
                        }
                        cx.notify();
                    });
                }
                state.update(cx, |_, cx| cx.notify());
                for listener in &listeners {
                    listener(false, window, cx);
                }
            })
            .ok();
        });
        self.state
            .update(cx, |state, _| state.complete = Some(task));
    }

    pub(crate) fn depth(&self, cx: &App) -> usize {
        let mut depth = 0;
        let mut parent = self.state.read(cx).parent.clone();
        while let Some(p) = parent.and_then(|p| p.upgrade()) {
            depth += 1;
            parent = p.read(cx).parent.clone();
        }
        depth
    }
}

/// Drawer: o estado ([`DrawerHandle`]), os filhos (normalmente o
/// [`DrawerTrigger`]) e o popup, montado só enquanto aparece.
#[derive(IntoElement)]
pub struct Drawer {
    handle: DrawerHandle,
    position: DrawerPosition,
    open: Option<bool>,
    children: Vec<AnyElement>,
    popup: Option<PopupBuilder>,
    on_open_change: Vec<OpenChange>,
    on_open_change_complete: Vec<OpenChangeComplete>,
}

impl Drawer {
    pub fn new(handle: &DrawerHandle) -> Self {
        Self {
            handle: handle.clone(),
            position: DrawerPosition::Bottom,
            open: None,
            children: Vec::new(),
            popup: None,
            on_open_change: Vec::new(),
            on_open_change_complete: Vec::new(),
        }
    }

    /// `position` (padrão `bottom`).
    pub fn position(mut self, position: DrawerPosition) -> Self {
        self.position = position;
        self
    }

    /// `open` controlado: a gaveta segue este valor; os pedidos de abrir e
    /// fechar chegam só por [`Self::on_open_change`].
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// `onOpenChange(open, details)`; `details.cancel()` impede a mudança.
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &DrawerOpenChange, &mut Window, &mut App) + 'static,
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

    /// `DrawerPopup`: montado a cada quadro em que a gaveta aparece.
    pub fn popup(
        mut self,
        popup: impl Fn(&DrawerHandle, &mut Window, &mut App) -> DrawerPopup + 'static,
    ) -> Self {
        self.popup = Some(Rc::new(popup));
        self
    }
}

impl ParentElement for Drawer {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl DrawerHandle {
    /// O que o `Drawer` e o [`crate::Dialog`] fazem a cada quadro: guardam
    /// os ouvintes e o `open` controlado e seguem o valor controlado.
    pub(crate) fn sync(
        &self,
        timing: Option<Timing>,
        open: Option<bool>,
        on_open_change: Vec<OpenChange>,
        on_open_change_complete: Vec<OpenChangeComplete>,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.state.update(cx, |state, _| {
            if let Some(timing) = timing {
                state.timing = timing;
            }
            state.controlled = open.is_some();
            state.on_open_change = on_open_change;
            state.on_open_change_complete = on_open_change_complete;
        });
        if let Some(open) = open
            && open != self.is_open(cx)
        {
            let sync = self.clone();
            window.defer(cx, move |window, cx| sync.set_open(open, window, cx));
        }
    }

    /// Progresso da animação (0 fechado, 1 aberto) e se ainda corre.
    pub(crate) fn progress(&self, cx: &App) -> (f32, bool) {
        let now = crate::clock::instant();
        let state = self.state.read(cx);
        (state.progress.value(now), state.progress.running(now))
    }

    /// Foco inicial do popup (o primeiro focável, ou o próprio popup) na
    /// primeira vez que aparece depois de abrir; devolve o foco do popup.
    pub(crate) fn take_initial_focus(&self, window: &mut Window, cx: &mut App) -> FocusHandle {
        let (focus, pending) = {
            let state = self.state.read(cx);
            (state.focus.clone(), state.pending_focus)
        };
        if pending {
            self.state
                .update(cx, |state, _| state.pending_focus = false);
            let focus = focus.clone();
            window.defer(cx, move |window, cx| {
                window.focus(&focus, cx);
                window.focus_next(cx);
                if !focus.contains_focused(window, cx) {
                    window.focus(&focus, cx);
                }
            });
        }
        focus
    }

    /// O progresso do aninhado aberto por cima (0 sem nenhum).
    pub(crate) fn nested_progress(&self, cx: &App) -> f32 {
        let now = crate::clock::instant();
        self.state
            .read(cx)
            .nested
            .clone()
            .and_then(|n| n.upgrade())
            .map_or(0., |n| n.read(cx).progress.value(now))
    }

    /// Devolve o foco ao popup (o primeiro focável, ou o próprio popup):
    /// a navegação interna do Dialog troca de página e o botão clicado some.
    pub(crate) fn refocus(&self, window: &mut Window, cx: &mut App) {
        let focus = self.state.read(cx).focus.clone();
        window.focus(&focus, cx);
        window.focus_next(cx);
        if !focus.contains_focused(window, cx) {
            window.focus(&focus, cx);
        }
    }

    /// Põe o foco no próprio popup (a camada), sem procurar o primeiro
    /// focável: a página nova ainda não foi desenhada.
    pub(crate) fn focus_popup(&self, window: &mut Window, cx: &mut App) {
        let focus = self.state.read(cx).focus.clone();
        window.focus(&focus, cx);
    }

    /// Um aperto no popup que nada dentro dele tomou dá o foco ao popup (o
    /// `tabindex="-1"` do Base UI). Sem isso, um campo de texto larga o foco
    /// no aperto fora dele ([`crate::field::blur_on_outside_click`]), ninguém
    /// o recebe e o Esc não chega ao modal.
    pub(crate) fn focus_from_press(&self, window: &mut Window, cx: &mut App) {
        if !window.default_prevented() {
            self.focus_popup(window, cx);
        }
    }

    pub(crate) fn entity_id(&self) -> u64 {
        self.state.entity_id().as_u64()
    }
}

impl RenderOnce for Drawer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let handle = self.handle.clone();
        handle.sync(
            None,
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
        let now = crate::clock::instant();
        let (open, progress, running) = {
            let state = handle.state.read(cx);
            (
                state.open,
                state.progress.value(now),
                state.progress.running(now),
            )
        };
        if !(open || running) {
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
        let layer = layer(&handle, self.position, popup, progress, depth, window, cx);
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
    handle: &DrawerHandle,
    position: DrawerPosition,
    popup: DrawerPopup,
    progress: f32,
    depth: usize,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let theme = *cx.theme();
    let viewport = window.viewport_size();
    let (vw, vh) = (f32::from(viewport.width), f32::from(viewport.height));
    let now = crate::clock::instant();
    let (focus, size, pending_focus, nested) = {
        let state = handle.state.read(cx);
        (
            state.focus.clone(),
            state.size.clone(),
            state.pending_focus,
            state.nested.clone().and_then(|n| n.upgrade()),
        )
    };
    // Foco inicial: o primeiro elemento focável do popup, ou o próprio popup.
    if pending_focus {
        handle
            .state
            .update(cx, |state, _| state.pending_focus = false);
        let focus = focus.clone();
        window.defer(cx, move |window, cx| {
            window.focus(&focus, cx);
            window.focus_next(cx);
            if !focus.contains_focused(window, cx) {
                window.focus(&focus, cx);
            }
        });
    }
    // Gaveta aninhada por cima: progresso e medida dela.
    let (stack, front_size) = nested.map_or((0., None), |n| {
        let n = n.read(cx);
        (n.progress.value(now), n.size.get())
    });
    let inset = if popup.variant == DrawerVariant::Inset {
        16. // sm:[--inset:--spacing(4)]
    } else {
        0. // [--inset:0px]
    };
    // `w-[calc(100%-(--spacing(12)))] max-w-md`.
    let side_width = (vw - 2. * inset - 48.).min(448.);
    let own = size
        .get()
        .unwrap_or(if position.vertical() { vh } else { vw });
    let distance = (1. - progress) * (own + inset);
    // `--stack-peek-offset`.
    let peek = PEEK * stack;

    let close = handle.clone();
    let cancel = handle.clone();
    let nested_layer = depth > 0;
    let backdrop = (!nested_layer).then(|| {
        div()
            .absolute()
            .inset_0()
            // A opacidade da camada inteira (`opacity` da transição) mistura
            // o desfoque com o fundo nítido, como no navegador.
            .opacity(progress)
            .bg(backdrop_color()) // bg-black/32
            .backdrop_blur(px(8.)) // backdrop-blur-sm
    });

    // `DrawerViewport`.
    let mut view = div().absolute().inset_0().flex();
    view = match position {
        DrawerPosition::Bottom => view.flex_col().justify_end().pt(px(8.)), // pt-[max(--spacing(2),…)]
        DrawerPosition::Top => view.flex_col().justify_start().pb(px(48.)), // pb-12
        DrawerPosition::Left => view.justify_start(),
        DrawerPosition::Right => view.justify_end(),
    };
    if inset > 0. {
        view = view.px(px(inset)); // px-(--inset)
        if position != DrawerPosition::Bottom {
            view = view.pt(px(inset)); // pt-(--inset)
        }
        if position != DrawerPosition::Top {
            view = view.pb(px(inset)); // pb-(--inset)
        }
    }
    // `after:h-(--bleed) after:bg-popover` do viewport de baixo, só aberto.
    let bleed = (position == DrawerPosition::Bottom
        && popup.variant != DrawerVariant::Inset
        && handle.is_open(cx))
    .then(|| {
        div()
            .absolute()
            .left_0()
            .right_0()
            .bottom_0()
            .h(px(BLEED))
            .bg(theme.popover)
    });

    let mut popup = popup;
    popup.probe = modal_probe(handle, cx);
    let surface = popup.render(
        position, &theme, progress, distance, peek, stack, front_size, side_width, own, &size,
        handle,
    );

    let layer = div()
        .id(("coss-drawer-layer", handle.state.entity_id().as_u64()))
        .w(viewport.width)
        .h(viewport.height)
        .occlude()
        .role(Role::Dialog)
        .key_context(CONTEXT)
        .on_action(move |_: &Cancel, window, cx| {
            cancel.request(false, DrawerChangeReason::EscapeKey, window, cx);
        })
        .on_scroll(|_, _, cx| cx.stop_propagation())
        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
            close.request(false, DrawerChangeReason::OutsidePress, window, cx);
        })
        .children(backdrop)
        .child(view.children(bleed).child(surface))
        .focus_trap(
            ("coss-drawer-trap", handle.state.entity_id().as_u64()),
            &focus,
        );
    anchored()
        .position(point(px(0.), px(0.)))
        .child(layer)
        .into_any_element()
}

/// A medida do popup de um modal (Drawer, Dialog, AlertDialog), com a
/// profundidade no valor: a camada dele (`occlude`) cobre a janela, e a
/// regra do espaço da barra ([`crate::bar_space`]) só confere as áreas
/// dentro do popup de cima (as de baixo não recebem o ponteiro).
pub(crate) fn modal_probe(handle: &DrawerHandle, cx: &App) -> Option<AnyElement> {
    if !crate::probe::enabled() {
        return None;
    }
    let depth = handle.depth(cx);
    let id = handle.state.entity_id().as_u64();
    crate::probe::here(
        move || format!("coss-modal-{id}/modal-popup"),
        "modal-popup",
        crate::probe::square(),
        Some(depth as f32),
    )
}

/// O reflexo de 1 px (`before:shadow-[0_1px_…]` /
/// `dark:before:shadow-[0_-1px_…]`) com o raio de cada canto, como
/// [`crate::style::edge_highlight`] faz com um raio só.
pub(crate) fn edge(theme: &Theme, corners: [f32; 4]) -> Div {
    let inner = |r: f32| px((r - 1.).max(0.));
    crate::style::edge_highlight(theme, 0., 0.04)
        .rounded_tl(inner(corners[0]))
        .rounded_tr(inner(corners[1]))
        .rounded_br(inner(corners[2]))
        .rounded_bl(inner(corners[3]))
}

enum Part {
    Header(DrawerHeader),
    Panel(DrawerPanel, Option<Div>),
    Footer(DrawerFooter),
    Element(AnyElement),
}

/// DrawerPopup: a superfície, com as partes na ordem em que entram.
pub struct DrawerPopup {
    variant: DrawerVariant,
    show_close_button: bool,
    close_label: SharedString,
    show_bar: bool,
    height: Option<f32>,
    label: Option<SharedString>,
    parts: Vec<Part>,
    style: StyleRefinement,
    /// A medida do popup ([`modal_probe`]), posta pela camada.
    probe: Option<AnyElement>,
}

impl Default for DrawerPopup {
    fn default() -> Self {
        Self::new()
    }
}

impl DrawerPopup {
    pub fn new() -> Self {
        Self {
            variant: DrawerVariant::Default,
            show_close_button: false,
            close_label: "Close".into(),
            show_bar: false,
            height: None,
            label: None,
            parts: Vec::new(),
            style: StyleRefinement::default(),
            probe: None,
        }
    }

    pub fn variant(mut self, variant: DrawerVariant) -> Self {
        self.variant = variant;
        self
    }

    /// `showCloseButton`: o X no canto de cima (`absolute end-2 top-2`).
    pub fn show_close_button(mut self, show: bool) -> Self {
        self.show_close_button = show;
        self
    }

    /// O nome acessível do X (padrão "Close").
    pub fn close_label(mut self, label: impl Into<SharedString>) -> Self {
        self.close_label = label.into();
        self
    }

    /// `showBar`: a alça ([`DrawerBar`]).
    pub fn show_bar(mut self, show: bool) -> Self {
        self.show_bar = show;
        self
    }

    /// `[--drawer-height:…]`: altura fixa das gavetas de cima e de baixo.
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }

    /// `aria-label` da gaveta (sem título).
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn header(mut self, header: DrawerHeader) -> Self {
        self.parts.push(Part::Header(header));
        self
    }

    pub fn panel(mut self, panel: DrawerPanel) -> Self {
        self.parts.push(Part::Panel(panel, None));
        self
    }

    /// O painel dentro de outro elemento (`<div className="min-h-0 flex-1">`
    /// do exemplo do teclado): continua contando como painel do popup.
    pub fn panel_inside(mut self, wrapper: Div, panel: DrawerPanel) -> Self {
        self.parts.push(Part::Panel(panel, Some(wrapper)));
        self
    }

    pub fn footer(mut self, footer: DrawerFooter) -> Self {
        self.parts.push(Part::Footer(footer));
        self
    }

    /// Outro elemento entre as partes (o compositor, uma barra de aviso).
    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.parts.push(Part::Element(child.into_any_element()));
        self
    }

    #[allow(clippy::too_many_arguments)]
    fn render(
        mut self,
        position: DrawerPosition,
        theme: &Theme,
        progress: f32,
        distance: f32,
        peek: f32,
        stack: f32,
        front_size: Option<f32>,
        side_width: f32,
        own: f32,
        size: &Rc<Cell<Option<f32>>>,
        handle: &DrawerHandle,
    ) -> AnyElement {
        let probe = self.probe.take();
        let variant = self.variant;
        let has_header = self.parts.iter().any(|p| matches!(p, Part::Header(_)));
        let has_panel = self.parts.iter().any(|p| matches!(p, Part::Panel(..)));
        let has_bare_footer = self
            .parts
            .iter()
            .any(|p| matches!(p, Part::Footer(f) if f.variant == DrawerFooterVariant::Bare));
        let r: f32 = 16.; // rounded-t-2xl, rounded-b-2xl, rounded-e-2xl, rounded-s-2xl, sm:rounded-2xl
        // Cantos: [cima-esq, cima-dir, baixo-dir, baixo-esq].
        let corners = match (variant, position) {
            (DrawerVariant::Straight, _) => [0.; 4],
            (DrawerVariant::Inset, _) => [r; 4],
            (_, DrawerPosition::Bottom) => [r, r, 0., 0.],
            (_, DrawerPosition::Top) => [0., 0., r, r],
            (_, DrawerPosition::Left) => [0., r, r, 0.],
            (_, DrawerPosition::Right) => [r, 0., 0., r],
        };
        // O rodapé acompanha os cantos de baixo (`rounded-b-[…-1px]`,
        // `rounded-ee-[…]`, `rounded-es-[…]`), menos na gaveta de baixo.
        let footer_corners = match (variant, position) {
            (DrawerVariant::Inset, _) => [r - 1., r - 1.],
            (DrawerVariant::Straight, _) | (_, DrawerPosition::Bottom) => [0., 0.],
            _ => [(corners[3] - 1.).max(0.), (corners[2] - 1.).max(0.)],
        };
        let parts = self.parts.into_iter().map(|part| match part {
            Part::Header(header) => header.into_element(has_panel).into_any_element(),
            Part::Panel(panel, wrapper) => {
                let panel = panel.into_element(has_header, has_bare_footer, 0.);
                match wrapper {
                    Some(wrapper) => wrapper.child(panel).into_any_element(),
                    None => panel,
                }
            }
            Part::Footer(footer) => footer
                .into_element(has_panel, footer_corners, theme)
                .into_any_element(),
            Part::Element(element) => element,
        });

        // Gaveta aninhada por cima: a altura dela (`data-nested-drawer-open:h-(--height)`)
        // e o fundo misturado com preto.
        let nested_height = front_size
            .filter(|_| stack > 0. && position.vertical())
            .map(|front| own + (front - own) * stack);
        let mix = if theme.is_dark { 0.06 } else { 0.02 } * stack;
        let background = crate::theme::over(hsla(0., 0., 0., mix), theme.popover);
        let offset = match position {
            DrawerPosition::Bottom => distance - peek,
            DrawerPosition::Top => -distance + peek,
            DrawerPosition::Left => -distance + peek,
            DrawerPosition::Right => distance - peek,
        };
        let measure = {
            let size = size.clone();
            let vertical = position.vertical();
            let measuring = stack == 0.;
            canvas(
                move |bounds, _, _| {
                    if measuring {
                        let border = 1.;
                        let value = if vertical {
                            f32::from(bounds.size.height) + border
                        } else {
                            f32::from(bounds.size.width) + border
                        };
                        size.set(Some(value));
                    }
                },
                |_, _, _, _| {},
            )
            .absolute()
            .inset_0()
        };
        let close_label = self.close_label;
        let close = self.show_close_button.then(|| {
            let handle = handle.clone();
            div().absolute().top(px(8.)).right(px(8.)).child(
                Button::new(("coss-drawer-close", handle.state.entity_id().as_u64()))
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Icon)
                    .icon(IconName::X)
                    .accessibility_label(close_label)
                    .on_click(move |_, window, cx| {
                        handle.request(false, DrawerChangeReason::ClosePress, window, cx)
                    }),
            )
        });
        let bar = self.show_bar.then(|| DrawerBar::new(position));
        // `after:` de 48 px do lado de fora da borda (sem ele no `inset`).
        let outside = (variant != DrawerVariant::Inset).then(|| {
            let strip = div().absolute().bg(background);
            match position {
                DrawerPosition::Bottom => strip.left_0().right_0().top(relative(1.)).h(px(BLEED)),
                DrawerPosition::Top => strip.left_0().right_0().bottom(relative(1.)).h(px(BLEED)),
                DrawerPosition::Left => strip.top_0().bottom_0().right(relative(1.)).w(px(BLEED)),
                DrawerPosition::Right => strip.top_0().bottom_0().left(relative(1.)).w(px(BLEED)),
            }
        });

        let keep = handle.clone();
        let mut popup = div()
            .id(("coss-drawer-popup", handle.state.entity_id().as_u64()))
            .occlude()
            .on_any_mouse_down(move |_, window, cx| keep.focus_from_press(window, cx))
            .relative()
            .children(probe)
            // `not-dark:bg-clip-padding`: no claro, o fundo fica dentro da
            // borda (translúcida), que mostra o véu por baixo e não o fundo.
            .when(!theme.is_dark, |this| {
                let inner = |r: f32| px((r - 1.).max(0.));
                this.child(
                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_full()
                        .rounded_tl(inner(corners[0])) // gpui: bg-clip-padding, raio de dentro (canto − borda 1)
                        .rounded_tr(inner(corners[1])) // gpui: bg-clip-padding, raio de dentro (canto − borda 1)
                        .rounded_br(inner(corners[2])) // gpui: bg-clip-padding, raio de dentro (canto − borda 1)
                        .rounded_bl(inner(corners[3])) // gpui: bg-clip-padding, raio de dentro (canto − borda 1)
                        .bg(background),
                )
            })
            .flex()
            .flex_col()
            .max_h_full()
            .min_h_0()
            .min_w_0()
            .when(theme.is_dark, |this| this.bg(background))
            .text_color(theme.popover_foreground)
            .border_color(theme.border)
            .shadow(shadow_lg(0.05 * progress))
            .rounded_tl(px(corners[0]))
            .rounded_tr(px(corners[1]))
            .rounded_br(px(corners[2]))
            .rounded_bl(px(corners[3]))
            .when(stack > 0., |this| this.overflow_hidden());
        popup = match position {
            DrawerPosition::Bottom | DrawerPosition::Top => popup.w_full().top(px(offset)),
            DrawerPosition::Left | DrawerPosition::Right => {
                popup.w(px(side_width)).h_full().left(px(offset))
            }
        };
        popup = if variant == DrawerVariant::Inset {
            popup.border_1()
        } else {
            match position {
                DrawerPosition::Bottom => popup.border_t_1(),
                DrawerPosition::Top => popup.border_b_1(),
                DrawerPosition::Left => popup.border_r_1(),
                DrawerPosition::Right => popup.border_l_1(),
            }
        };
        // `has-data-[slot=drawer-bar]:pt-2` (e `pb-2`, `pe-2`, `ps-2`).
        if self.show_bar {
            popup = match position {
                DrawerPosition::Bottom => popup.pt(px(8.)),
                DrawerPosition::Top => popup.pb(px(8.)),
                DrawerPosition::Left => popup.pr(px(8.)),
                DrawerPosition::Right => popup.pl(px(8.)),
            };
        }
        if let Some(height) = nested_height.or(self.height)
            && position.vertical()
        {
            popup = popup.h(px(height));
        }
        popup
            .when_some(self.label, |this, label| this.aria_label(label))
            .children(outside)
            .when(variant != DrawerVariant::Inset, |this| {
                this.child(edge(theme, corners))
            })
            .child(measure)
            .children(parts)
            .children(close)
            .children(bar)
            .refine_style(&self.style)
            .into_any_element()
    }
}

impl Styled for DrawerPopup {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// DrawerHeader: título e descrição (`flex flex-col gap-2 p-6`).
#[derive(Default)]
pub struct DrawerHeader {
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl DrawerHeader {
    pub fn new() -> Self {
        Self::default()
    }

    pub(crate) fn into_element(self, has_panel: bool) -> Div {
        div()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .gap(px(8.))
            .p(px(24.))
            // `in-[[data-slot=drawer-popup]:has([data-slot=drawer-panel])]:pb-3`.
            .when(has_panel, |this| this.pb(px(12.)))
            .children(self.children)
            .refine_style(&self.style)
    }
}

impl ParentElement for DrawerHeader {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for DrawerHeader {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// DrawerFooter: os botões de ação, alinhados ao fim.
#[derive(Default)]
pub struct DrawerFooter {
    pub(crate) variant: DrawerFooterVariant,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl DrawerFooter {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn variant(mut self, variant: DrawerFooterVariant) -> Self {
        self.variant = variant;
        self
    }

    pub(crate) fn into_element(self, has_panel: bool, corners: [f32; 2], theme: &Theme) -> Div {
        let footer = div()
            .flex()
            .flex_shrink_0()
            .flex_row()
            .justify_end()
            .gap(px(8.))
            .px(px(24.))
            .rounded_bl(px(corners[0]))
            .rounded_br(px(corners[1]));
        let footer = match self.variant {
            DrawerFooterVariant::Default => footer
                .pt(px(16.)) // pt-4
                .pb(px(16.)) // pb-[calc(env(safe-area-inset-bottom,0px)+--spacing(4))]
                .border_t_1()
                .border_color(theme.border)
                .bg(with_alpha(theme.muted, 0.72)), // bg-muted/72
            // `in-[…:has([data-slot=drawer-panel])]:pt-3 pt-4`.
            DrawerFooterVariant::Bare => {
                footer.pt(px(if has_panel { 12. } else { 16. })).pb(px(24.))
            } // pb-[calc(env(safe-area-inset-bottom,0px)+--spacing(6))]
        };
        footer.children(self.children).refine_style(&self.style)
    }
}

impl ParentElement for DrawerFooter {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for DrawerFooter {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// DrawerPanel: o conteúdo, numa [`ScrollArea`] por padrão.
pub struct DrawerPanel {
    id: ElementId,
    scrollable: bool,
    scroll_fade: bool,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl DrawerPanel {
    /// O id guarda a rolagem da [`ScrollArea`].
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            scrollable: true,
            scroll_fade: true,
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// `scrollable` (padrão `true`): dentro de uma [`ScrollArea`].
    pub fn scrollable(mut self, scrollable: bool) -> Self {
        self.scrollable = scrollable;
        self
    }

    /// `scrollFade` (padrão `true`).
    pub fn scroll_fade(mut self, fade: bool) -> Self {
        self.scroll_fade = fade;
        self
    }

    /// `bottom`: o raio dos cantos de baixo quando o painel é a última parte
    /// do popup (o desbotado de baixo segue os cantos dele; no coss a
    /// máscara não pinta, aqui o degradê pinta).
    pub(crate) fn into_element(
        self,
        has_header: bool,
        has_bare_footer: bool,
        bottom: f32,
    ) -> AnyElement {
        let content = div()
            .p(px(24.)) // p-6
            // `in-[…:has([data-slot=drawer-header])]:pt-1`.
            .when(has_header, |this| this.pt(px(4.)))
            // `in-[…:has([data-slot=drawer-footer]:not(.border-t))]:pb-1`.
            .when(has_bare_footer, |this| this.pb(px(4.)))
            .children(self.children)
            .refine_style(&self.style);
        if !self.scrollable {
            return content.into_any_element();
        }
        ScrollArea::new(self.id)
            .vertical(true)
            .scroll_fade(self.scroll_fade)
            .when(bottom > 0., |this| {
                this.rounded_bl(px(bottom)).rounded_br(px(bottom))
            })
            .min_h_0()
            .flex_shrink(1.)
            .child(content)
            .into_any_element()
    }
}

impl ParentElement for DrawerPanel {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for DrawerPanel {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// DrawerTitle: `font-bold font-heading text-xl leading-none`.
#[derive(IntoElement)]
pub struct DrawerTitle {
    text: SharedString,
}

impl DrawerTitle {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self { text: text.into() }
    }
}

impl RenderOnce for DrawerTitle {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .font_weight(FontWeight::BOLD)
            .text_size(px(20.)) // text-xl
            .line_height(px(20.)) // leading-none
            .child(self.text)
    }
}

/// DrawerDescription: `text-muted-foreground text-sm`.
#[derive(IntoElement)]
pub struct DrawerDescription {
    children: Vec<AnyElement>,
}

impl DrawerDescription {
    pub fn new(content: impl IntoElement) -> Self {
        Self {
            children: vec![content.into_any_element()],
        }
    }
}

impl RenderOnce for DrawerDescription {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        div()
            .text_color(cx.theme().muted_foreground)
            .text_size(px(14.)) // text-sm
            .line_height(px(20.))
            .children(self.children)
    }
}

/// DrawerBar: a alça (`absolute flex items-center justify-center p-3` e o
/// traço `before:rounded-full before:bg-input`).
#[derive(IntoElement)]
pub struct DrawerBar {
    position: DrawerPosition,
}

impl DrawerBar {
    pub fn new(position: DrawerPosition) -> Self {
        Self { position }
    }
}

impl RenderOnce for DrawerBar {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let input = cx.theme().input;
        let horizontal = !self.position.vertical();
        let pill = div().rounded_full().bg(input);
        let pill = if horizontal {
            pill.h(px(48.)).w(px(4.)) // before:h-12 before:w-1
        } else {
            pill.h(px(4.)).w(px(48.)) // before:h-1 before:w-12
        };
        let bar = div()
            .absolute()
            .flex()
            .items_center()
            .justify_center()
            .p(px(12.)); // p-3
        let bar = match self.position {
            DrawerPosition::Bottom => bar.left_0().right_0().top_0(),
            DrawerPosition::Top => bar.left_0().right_0().bottom_0(),
            DrawerPosition::Left => bar.top_0().bottom_0().right_0(),
            DrawerPosition::Right => bar.top_0().bottom_0().left_0(),
        };
        bar.child(pill)
    }
}

/// DrawerTrigger: o botão que abre a gaveta (`render={<Button />}`). O
/// clique do botão passa a abrir a gaveta; use [`Self::on_click`] para fazer
/// mais alguma coisa no mesmo clique.
#[derive(IntoElement)]
pub struct DrawerTrigger {
    handle: DrawerHandle,
    button: Button,
    on_click: Option<ClickExtra>,
}

impl DrawerTrigger {
    pub fn new(handle: &DrawerHandle, button: Button) -> Self {
        Self {
            handle: handle.clone(),
            button,
            on_click: None,
        }
    }

    /// `onClick` do gatilho, antes de abrir.
    pub fn on_click(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for DrawerTrigger {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let handle = self.handle;
        let extra = self.on_click;
        self.button.on_click(move |_, window, cx| {
            if let Some(extra) = &extra {
                extra(window, cx);
            }
            handle.request(true, DrawerChangeReason::TriggerPress, window, cx);
        })
    }
}

/// DrawerClose: o botão que fecha a gaveta (`render={<Button />}`).
#[derive(IntoElement)]
pub struct DrawerClose {
    handle: DrawerHandle,
    button: Button,
}

impl DrawerClose {
    pub fn new(handle: &DrawerHandle, button: Button) -> Self {
        Self {
            handle: handle.clone(),
            button,
        }
    }
}

impl RenderOnce for DrawerClose {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let handle = self.handle;
        self.button.on_click(move |_, window, cx| {
            handle.request(false, DrawerChangeReason::ClosePress, window, cx);
        })
    }
}

/// O fundo escurecido atrás do drawer (`bg-black/32` do `DrawerBackdrop`):
/// também o véu das extensões sobre uma imagem (o "+N" do álbum, o que
/// fica fora do corte no editor de fotos).
pub fn backdrop_color() -> Hsla {
    hsla(0., 0., 0., 0.32)
}
