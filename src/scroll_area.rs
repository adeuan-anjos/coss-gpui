//! Scroll Area — `apps/ui/registry/default/ui/scroll-area.tsx` do coss ui.
//!
//! A rolagem é a do próprio GPUI (roda do mouse, touchpad, `ScrollHandle`); as
//! barras são as do Base UI com o visual do coss ui: trilha de 6 px a 4 px da
//! borda (`m-1 w-1.5`), polegar `rounded-full bg-foreground/20` com tamanho
//! proporcional (mínimo de 16 px), escondidas até o ponteiro entrar na área ou
//! o conteúdo rolar. Aparecem em 100 ms e somem em 150 ms depois de 300 ms
//! (`transition-opacity delay-300`, `data-hovering:duration-100`).
//!
//! ```ignore
//! ScrollArea::new("tags")
//!     .h(px(256.))
//!     .rounded(px(10.))
//!     .border_1()
//!     .border_color(theme.border)
//!     .child(div().px(px(16.)).py(px(8.)).children(tags));
//! ```
//!
//! Diferenças conhecidas, registradas na página "Browser vs GPUI":
//! - `scrollFade` usa `mask-image` no CSS; o GPUI não tem máscara, então o
//!   desbotado é um degradê da cor da superfície ([`ScrollArea::surface`])
//!   por cima do conteúdo. Numa superfície lisa o resultado é o mesmo.
//! - O conteúdo é recortado num retângulo; o CSS recorta no canto arredondado
//!   (`rounded-[inherit]`).
//!
//! [`ScrollArea::virtualized`] **não existe no coss** (extensão do
//! coss-gpui): no navegador, mil linhas num `overflow-y-auto` custam pouco; no
//! GPUI, cada filho é montado e medido a cada quadro. Na lista virtual, a
//! viewport é o `uniform_list` do GPUI, que só monta as linhas visíveis (todas
//! da mesma altura), com as mesmas barras, roda e teclado da área comum.
//!
//! [`ScrollArea::variable_list`] (também extensão) faz o mesmo com linhas de
//! alturas diferentes: a viewport é o `list` do GPUI (o que o Zed usa nas
//! conversas), guiado por um `ListState` da aplicação. Só as linhas à vista
//! (e uma margem acima e abaixo) são montadas; as outras guardam a altura
//! medida. As barras leem a posição do `ListState`: a altura total é a das
//! linhas já medidas, como no Zed, e o polegar se ajusta conforme elas
//! aparecem. As teclas rolam sem a animação de 150 ms do teclado (o
//! `ListState` não anima `scroll_by`).

use std::cell::{Cell, RefCell};
use std::ops::Range;
use std::rc::Rc;
use std::time::{Duration, Instant};

#[allow(unused_imports)]
use crate::engine::prelude::*;
use crate::kit::base::{
    Scrollbar, ScrollbarAxis, ScrollbarHandle, StyledExt as _, TestSupportExt as _,
};
use crate::kit::{
    AnyElement, App, Bounds, BoxShadow, DispatchPhase, Element, ElementId, EntityId, FocusHandle,
    GlobalElementId, Hitbox, HitboxBehavior, Hsla, InspectorElementId, InteractiveElement,
    IntoElement, KeyBinding, LayoutId, ListOffset, ListSizingBehavior, ListState, MouseButton,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement, Pixels, Point, Position,
    RenderOnce, ScrollEvent, ScrollHandle, Size, StatefulInteractiveElement as _, Style,
    StyleRefinement, Styled, Task, UniformListScrollHandle, Window, div, fill, linear_color_stop,
    linear_gradient, list, point, prelude::FluentBuilder as _, px, relative, size, uniform_list,
};
use crate::smooth_wheel::RowScroll;
use crate::style::ease;
use crate::theme::{ActiveTheme, with_alpha};

/// `w-1.5` / `h-1.5`.
pub const SCROLLBAR_SIZE: f32 = 6.;
/// `m-1`.
pub const SCROLLBAR_MARGIN: f32 = 4.;
/// Tamanho mínimo do polegar no Base UI.
pub const MIN_THUMB_SIZE: f32 = 16.;
/// `[--fade-size:1.5rem]`.
pub const FADE_SIZE: f32 = 24.;
/// Numa lista de alturas variáveis, as linhas fora da tela medidas de carona
/// num quadro que outra coisa pediu, no máximo uma vez a cada [`MEASURE_IDLE`].
const MEASURE_PER_FRAME: usize = 8;
/// E o tempo delas: depois disso nenhuma outra começa. Um quadro a 240 Hz
/// dura 4,2 ms; oito linhas da conversa (~0,3 ms cada) o estouravam sozinhas.
const MEASURE_TIME: Duration = Duration::from_micros(800);
/// Sem nenhum quadro alheio por este tempo, a janela está parada: a medição pede
/// os próprios quadros, com um lote maior em cada.
const MEASURE_IDLE: Duration = Duration::from_millis(100);
const IDLE_PER_FRAME: usize = 64;
const IDLE_TIME: Duration = Duration::from_millis(2);
/// A pausa entre dois lotes com a janela parada.
const MEASURE_NEXT: Duration = Duration::from_millis(1);
/// Até tantas linhas sem nem uma altura estimada (uma página que entrou numa
/// conversa), a medição não espera folga: acaba em poucos quadros, antes de o
/// ponteiro chegar à barra.
const MEASURE_NOW: usize = 300;
/// Lotes seguidos sem mudar nada até a medição desistir.
const MEASURE_STALLS: usize = 3;
/// Acima disto, medir todas as linhas não compensa: as que ainda não apareceram
/// ficam com a altura média de uma amostra.
const MEASURE_LIMIT: usize = 2_000;
const MEASURE_SAMPLE: usize = 64;
/// `data-has-overflow-y:pe-2.5`.
pub const GUTTER: f32 = 10.;

/// `data-hovering:duration-100 data-hovering:delay-0`.
const SHOW: Duration = Duration::from_millis(100);
/// `transition-opacity delay-300` com a duração padrão de 150 ms.
const HIDE: Duration = Duration::from_millis(150);
const HIDE_DELAY: Duration = Duration::from_millis(300);
/// Quanto tempo a área conta como "rolando" depois do último movimento.
const SCROLL_TIMEOUT: Duration = Duration::from_millis(500);
/// `ScrollAreaViewport`: 100 ms sem rolagem ("scroll end") e a rolagem volta
/// a contar como programática (`programmaticScrollRef`).
const SCROLL_END: Duration = Duration::from_millis(100);

const CONTEXT: &str = "CossScrollArea";
/// Passo das setas, como no Chrome.
const LINE_STEP: f32 = 40.;
/// Fração da altura (ou largura) rolada por Page Up/Down, como no Chrome.
const PAGE_FRACTION: f32 = 0.875;

crate::kit::actions!(
    coss_scroll_area,
    [
        ScrollLineUp,
        ScrollLineDown,
        ScrollLineLeft,
        ScrollLineRight,
        ScrollPageUp,
        ScrollPageDown,
        /// Shift+Espaço: como Page Up, mas só com o foco na própria área.
        SpacePageUp,
        /// Espaço: como Page Down, mas só com o foco na própria área; num
        /// botão ou campo dentro dela, o Espaço é deles.
        SpacePageDown,
        ScrollToStart,
        ScrollToEnd
    ]
);

/// Teclas de uma área focada, como as de um elemento rolável no navegador.
pub(crate) fn init(cx: &mut App) {
    let context = Some(CONTEXT);
    cx.bind_keys([
        KeyBinding::new("up", ScrollLineUp, context),
        KeyBinding::new("down", ScrollLineDown, context),
        KeyBinding::new("left", ScrollLineLeft, context),
        KeyBinding::new("right", ScrollLineRight, context),
        KeyBinding::new("pageup", ScrollPageUp, context),
        KeyBinding::new("pagedown", ScrollPageDown, context),
        KeyBinding::new("shift-space", SpacePageUp, context),
        KeyBinding::new("space", SpacePageDown, context),
        KeyBinding::new("home", ScrollToStart, context),
        KeyBinding::new("end", ScrollToEnd, context),
    ]);
}

/// Desloca a rolagem em `delta` (positivo desce ou vai para a direita),
/// dentro dos limites, com a animação de teclado do Chrome (150 ms,
/// ease-in-out); teclas seguidas somam ao destino da animação em curso.
/// Devolve se andou.
fn scroll_by(handle: &ScrollHandle, delta: Point<Pixels>, view: EntityId, cx: &mut App) -> bool {
    let target = handle.target_offset();
    animate_to(
        handle,
        point(target.x - delta.x, target.y - delta.y),
        view,
        cx,
    )
}

/// Anima até `offset` (já limitado à área); devolve se o destino mudou.
fn animate_to(handle: &ScrollHandle, offset: Point<Pixels>, view: EntityId, cx: &mut App) -> bool {
    let moved = handle.animate_offset_to(offset, ScrollAnimationKind::Keyboard, cx);
    if moved {
        cx.notify(view);
    }
    moved
}

/// Rola pelo teclado; parada na borda, a tecla segue para a área de fora
/// (o encadeamento de rolagem do navegador).
fn scroll_key(moved: bool, cx: &mut App) {
    if !moved {
        cx.propagate();
    }
}

/// Rola a lista de alturas variáveis em `delta` (positivo desce), a partir
/// da posição real e dentro dos limites.
///
/// O `ListState::scroll_by` do GPUI parte da âncora lógica: numa lista
/// alinhada pelo fim e parada no fim, ela é "depois da última linha", e subir
/// 48 px dali cai além do fim (a lista desenha no fim de novo). Aqui a conta
/// parte do deslocamento da barra (o real) e vai pelo mesmo caminho da barra,
/// que limita às bordas e volta a colar no fim quando chega lá.
pub fn scroll_list_by(list: &ListState, delta: Pixels) {
    let max = list.max_offset_for_scrollbar().y;
    let top = -list.scroll_px_offset_for_scrollbar().y;
    let goal = (top.min(max) + delta).max(px(0.)).min(max);
    // Dentro da mesma linha, a conta é a partir dela: a posição desde o começo é um
    // `f32`, e numa lista de centenas de milhares de pixels um passo curto se perde.
    let at = list.logical_scroll_top();
    let inside = at.offset_in_item + delta;
    if goal > px(0.)
        && goal < max
        && let (Some(start), Some(end)) = (list.item_top(at.item_ix), list.item_top(at.item_ix + 1))
        && inside >= px(0.)
        && inside < end - start
    {
        list.scroll_to(ListOffset {
            item_ix: at.item_ix,
            offset_in_item: inside,
        });
        return;
    }
    list.set_offset_from_scrollbar(point(px(0.), -goal));
}

/// Onde a leitura está numa lista de alturas variáveis: a linha do alto e
/// quanto dela já passou, contado do começo e do fim dela.
///
/// A linha cortada pelo alto que muda de altura guarda o fim no lugar
/// (`ListState::anchor_cut_item_end`); as outras, o começo. Uma das duas
/// contas igual é ninguém ter rolado.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ListPlace {
    pub item_ix: usize,
    from_start: Pixels,
    to_end: Pixels,
}

impl ListPlace {
    pub fn of(list: &ListState) -> Self {
        let top = list.logical_scroll_top();
        let height = match (list.item_top(top.item_ix), list.item_top(top.item_ix + 1)) {
            (Some(start), Some(end)) => end - start,
            _ => px(0.),
        };
        Self {
            item_ix: top.item_ix,
            from_start: top.offset_in_item,
            to_end: height - top.offset_in_item,
        }
    }

    /// A mesma linha (a posição dela na lista pode ter mudado) no mesmo
    /// lugar, a meio pixel.
    pub fn same_in_row(self, other: Self) -> bool {
        (self.from_start - other.from_start).abs() <= px(0.5)
            || (self.to_end - other.to_end).abs() <= px(0.5)
    }

    /// A leitura subiu desde `other`.
    pub fn is_above(self, other: Self) -> bool {
        (self.item_ix, self.from_start) < (other.item_ix, other.from_start)
    }

    pub fn same(self, other: Self) -> bool {
        self.item_ix == other.item_ix && self.same_in_row(other)
    }
}

/// De onde a área lê e muda a posição: o `ScrollHandle` (área comum e lista
/// de alturas iguais) ou o `ListState` da lista de alturas variáveis.
#[derive(Clone)]
enum Scroller {
    Handle(ScrollHandle),
    List(ListScroll),
    Rows(RowScroll),
}

/// A área que o Tab faz andar até o controle que ganhou o foco, como o navegador faz.
/// Quem acha o controle e pede é o GPUI Kit.
struct FocusScroll(Scroller);

/// O anel de foco e um respiro, em volta do controle.
const FOCUS_ROOM: f32 = 4.;

impl ScrollbarHandle for FocusScroll {
    fn viewport_bounds(&self) -> Bounds<Pixels> {
        match &self.0 {
            Scroller::Handle(handle) => handle.bounds(),
            Scroller::List(list) => list.viewport_bounds(),
            Scroller::Rows(_) => Bounds::default(),
        }
    }

    fn offset(&self) -> Point<Pixels> {
        self.0.offset()
    }

    fn set_offset(&self, offset: Point<Pixels>) {
        let (before, max) = (self.0.offset(), self.0.max_offset());
        let roomy = |to: Pixels, from: Pixels, max: Pixels| {
            let room = if to < from {
                -FOCUS_ROOM
            } else if to > from {
                FOCUS_ROOM
            } else {
                0.
            };
            (to + px(room)).clamp(-max.max(px(0.)), px(0.))
        };
        self.0.set_offset(point(
            roomy(offset.x, before.x, max.x),
            roomy(offset.y, before.y, max.y),
        ));
    }

    fn content_size(&self) -> Size<Pixels> {
        let (view, max) = (self.0.view(), self.0.max_offset());
        size(view.width + max.x, view.height + max.y)
    }
}

impl Scroller {
    /// O que a rolagem suave da roda anima sem o fork.
    fn wheel_target(&self) -> crate::WheelTarget {
        match self {
            Self::Handle(handle) => handle.into(),
            Self::List(list) => (&list.state).into(),
            Self::Rows(rows) => rows.into(),
        }
    }

    /// Posição atual (`y` negativo: quanto já rolou), como no `ScrollHandle`.
    fn offset(&self) -> Point<Pixels> {
        match self {
            Self::Handle(handle) => handle.offset(),
            Self::List(list) => list.scroll_px_offset_for_scrollbar(),
            Self::Rows(rows) => rows.offset(),
        }
    }

    fn max_offset(&self) -> Point<Pixels> {
        match self {
            Self::Handle(handle) => handle.max_offset(),
            Self::List(list) => list.max_offset_for_scrollbar(),
            Self::Rows(rows) => rows.max_offset(),
        }
    }

    /// Tamanho da parte visível.
    fn view(&self) -> Size<Pixels> {
        match self {
            Self::Handle(handle) => handle.bounds().size,
            Self::List(list) => list.viewport_bounds().size,
            Self::Rows(rows) => rows.view(),
        }
    }

    fn set_offset(&self, offset: Point<Pixels>) {
        match self {
            Self::Handle(handle) => handle.set_offset(offset),
            Self::List(list) => list.set_offset_from_scrollbar(offset),
            Self::Rows(rows) => rows.set_offset(offset),
        }
    }

    /// Arrasto do polegar: a lista congela a altura total enquanto mede as
    /// linhas que vão aparecendo, para o polegar não fugir do ponteiro.
    fn drag_started(&self) {
        if let Self::List(list) = self {
            if list.is_long() {
                list.estimate_unknown_heights();
            } else if !list.known {
                list.measure_unmeasured();
            }
            list.scrollbar_drag_started();
        }
    }

    /// Linhas cuja altura ainda pode mudar a barra (só na lista de alturas
    /// variáveis).
    fn unmeasured(&self) -> usize {
        match self {
            Self::List(list) if !list.known && !list.is_long() => list.unmeasured_count(),
            _ => 0,
        }
    }

    fn drag_ended(&self) {
        if let Self::List(list) = self {
            list.scrollbar_drag_ended();
        }
    }

    /// Tecla de rolagem: `delta` positivo desce. Devolve se andou.
    fn key_by(&self, delta: Point<Pixels>, view: EntityId, cx: &mut App) -> bool {
        match self {
            Self::Handle(handle) => scroll_by(handle, delta, view, cx),
            Self::List(list) => {
                let before = list.scroll_px_offset_for_scrollbar();
                scroll_list_by(list, delta.y);
                let moved = list.scroll_px_offset_for_scrollbar() != before;
                if moved {
                    cx.notify(view);
                }
                moved
            }
            // O teclado é de quem desenha as linhas.
            Self::Rows(_) => false,
        }
    }

    /// Home (`start`) e End.
    fn key_to_edge(&self, start: bool, view: EntityId, cx: &mut App) -> bool {
        match self {
            Self::Handle(handle) => {
                let target = handle.target_offset();
                let y = if start {
                    px(0.)
                } else {
                    -handle.max_offset().y
                };
                animate_to(handle, point(target.x, y), view, cx)
            }
            Self::List(list) => {
                let before = list.scroll_px_offset_for_scrollbar();
                let max = list.max_offset_for_scrollbar().y;
                if start {
                    list.scroll_to(ListOffset::default());
                } else {
                    list.scroll_to_end();
                }
                cx.notify(view);
                if start {
                    before.y < px(0.)
                } else {
                    -before.y < max
                }
            }
            Self::Rows(_) => false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Axis {
    Vertical,
    Horizontal,
}

#[derive(Clone, Copy)]
struct Drag {
    axis: Axis,
    pointer: Point<Pixels>,
    /// Onde o polegar começava na trilha (px) quando o botão desceu: o
    /// arrasto anda a partir dele, não da posição de rolagem, que muda
    /// quando a lista mede linhas ou recebe outras no meio.
    thumb_start: Pixels,
    /// A lista ainda tinha linhas sem medida quando o botão desceu (uma
    /// página acabou de entrar): elas são medidas no quadro seguinte, o
    /// polegar muda de tamanho, e o arrasto recomeça da caixa nova dele e
    /// do ponteiro de agora, sem salto da tela.
    rebase: bool,
}

/// Transição de opacidade como a do CSS: ao mudar o alvo, parte do valor atual.
#[derive(Clone, Copy)]
struct Fade {
    from: f32,
    to: f32,
    start: Instant,
    delay: Duration,
    duration: Duration,
}

impl Fade {
    fn value(&self, now: Instant) -> f32 {
        let elapsed = now.saturating_duration_since(self.start);
        if elapsed < self.delay {
            return self.from;
        }
        let t = (elapsed - self.delay).as_secs_f32() / self.duration.as_secs_f32().max(1e-3);
        if t >= 1. {
            self.to
        } else {
            self.from + (self.to - self.from) * ease(t)
        }
    }

    fn done(&self, now: Instant) -> bool {
        now.saturating_duration_since(self.start) >= self.delay + self.duration
    }
}

struct BarState {
    /// Quando acordar para terminar o "rolando" (sem pedir quadros parados).
    wake_at: Option<Instant>,
    hovering: bool,
    last_scroll: Option<Instant>,
    last_offset: Point<Pixels>,
    /// Último movimento da rolagem, do usuário ou não (o `scrollEndTimeout`).
    last_move: Option<Instant>,
    /// Última interação do usuário com a viewport (`onWheel`,
    /// `onPointerMove`, `onPointerEnter`, `onKeyDown` do Base UI): só a
    /// rolagem depois dela liga o `data-scrolling`; a do programa (trocar o
    /// conteúdo, ir ao fim) não mostra a barra.
    user_at: Option<Instant>,
    drag: Option<Drag>,
    fade: Fade,
    visible: bool,
    measuring: Measuring,
}

impl BarState {
    /// `offset`: a posição inicial, para uma área que já começa rolada não
    /// contar como "rolando".
    fn new(offset: Point<Pixels>) -> Self {
        let now = crate::clock::instant();
        Self {
            wake_at: None,
            hovering: false,
            last_scroll: None,
            last_offset: offset,
            last_move: None,
            user_at: None,
            drag: None,
            // Transição já terminada: nada a animar ao montar.
            fade: Fade {
                from: 0.,
                to: 0.,
                start: now.checked_sub(HIDE).unwrap_or(now),
                delay: Duration::ZERO,
                duration: HIDE,
            },
            visible: false,
            measuring: Measuring::new(),
        }
    }

    /// A rolagem andou: conta como "rolando" só se veio do usuário
    /// (`if (!programmaticScrollRef.current) handleScroll(...)`). O sinal
    /// volta a "programático" `SCROLL_END` depois do movimento anterior, se
    /// nenhuma interação veio depois disso.
    fn moved(&mut self, now: Instant) {
        let restored = self
            .last_move
            .map(|at| at + SCROLL_END)
            .filter(|end| *end <= now);
        let user = self
            .user_at
            .is_some_and(|at| restored.is_none_or(|end| at >= end));
        if !user {
            self.user_at = None;
        }
        self.last_move = Some(now);
        if user {
            self.last_scroll = Some(now);
        }
    }

    /// Atualiza o alvo e devolve a opacidade atual das barras.
    fn opacity(&mut self, now: Instant) -> f32 {
        let scrolling = self
            .last_scroll
            .is_some_and(|at| now.saturating_duration_since(at) < SCROLL_TIMEOUT);
        let visible = self.hovering || scrolling || self.drag.is_some();
        if visible != self.visible {
            let current = self.fade.value(now);
            self.fade = if visible {
                Fade {
                    from: current,
                    to: 1.,
                    start: now,
                    delay: Duration::ZERO,
                    duration: SHOW,
                }
            } else {
                Fade {
                    from: current,
                    to: 0.,
                    start: now,
                    delay: HIDE_DELAY,
                    duration: HIDE,
                }
            };
            self.visible = visible;
        }
        self.fade.value(now)
    }

    /// Transição de opacidade em curso (pede um quadro por vez).
    fn animating(&self, now: Instant) -> bool {
        !self.fade.done(now)
    }

    /// Fim do período "rolando", quando a barra começa a sumir; `None` se já passou.
    fn scrolling_until(&self, now: Instant) -> Option<Instant> {
        self.last_scroll
            .map(|at| at + SCROLL_TIMEOUT)
            .filter(|end| *end > now)
    }
}

/// Estado guardado entre quadros.
struct ScrollAreaState {
    handle: ScrollHandle,
    list: UniformListScrollHandle,
    bars: Rc<RefCell<BarState>>,
    focus: FocusHandle,
}

type RenderRange = Rc<dyn Fn(Range<usize>, &mut Window, &mut App) -> Vec<AnyElement>>;

/// As linhas de [`ScrollArea::virtualized`].
struct VirtualList {
    count: usize,
    render: RenderRange,
}

type RenderItem = Box<dyn FnMut(usize, &mut Window, &mut App) -> AnyElement>;

/// As linhas de [`ScrollArea::variable_list`].
struct VariableList {
    state: ListState,
    render: RenderItem,
}

/// Uma lista guiada por [`ListState`]: `known`, as alturas estimadas já são
/// as finais ([`ScrollArea::known_heights`]).
#[derive(Clone)]
struct ListScroll {
    state: ListState,
    known: bool,
}

impl ListScroll {
    /// Linhas demais para medir todas ([`MEASURE_LIMIT`]).
    fn is_long(&self) -> bool {
        !self.known && self.item_count() > MEASURE_LIMIT
    }
}

/// O que falta medir: as linhas da lista, as que faltam e a largura. Outra
/// largura desfaz as medidas, e um lote que ela desfez não conta como parado.
type Pending = (usize, usize, Pixels);

/// A medição das linhas fora da tela de uma lista de alturas variáveis, das mais
/// perto da tela para fora (correção 31 do fork). A barra chega ao tamanho final
/// sozinha, e não muda quando o ponteiro chega nela nem quando a pessoa pega o
/// polegar. Medir não move o que está na tela.
///
/// Só com folga: enquanto outra coisa redesenha a janela (uma resposta chegando,
/// a largura mudando, uma animação), ela não pede quadros e só pega carona de vez
/// em quando; pede os seus quando a janela para. Poucas linhas sem altura nenhuma
/// não esperam ([`MEASURE_NOW`]).
struct Measuring {
    /// O quadro que vem aí foi pedido pela medição.
    ours: bool,
    /// Como a lista estava quando a última medição foi pedida.
    asked: Option<Pending>,
    /// Medir não mudou nada tantas vezes seguidas (linhas que a lista mantém
    /// provisórias): depois de [`MEASURE_STALLS`], para, até a lista mudar.
    stalled: Option<(Pending, usize)>,
    last: Option<Instant>,
    wake: Option<Task<()>>,
}

impl Measuring {
    fn new() -> Self {
        Self {
            // A lista acabou de aparecer: começa logo.
            ours: true,
            asked: None,
            stalled: None,
            last: None,
            wake: None,
        }
    }

    /// Depois de desenhar a lista: mede de carona, ou marca o próximo lote.
    fn step(bars: &Rc<RefCell<BarState>>, list: &ListScroll, window: &mut Window, cx: &mut App) {
        let mut state = bars.borrow_mut();
        let this = &mut state.measuring;
        let ours = std::mem::take(&mut this.ours);
        let asked = this.asked.take();
        // Um despertador por vez: cada quadro alheio adia o próximo lote.
        this.wake = None;
        // Quem usa já deu as alturas certas: medir montaria cada linha fora da
        // tela (e pediria o que ela mostra, como a foto) sem mudar a barra.
        // Durante o arrasto do polegar, a altura fica congelada.
        if list.known || list.is_scrollbar_dragging() {
            return;
        }
        let left = if list.is_long() {
            let unknown = list.unknown_height_count();
            if unknown > 0 && list.item_count() - unknown >= MEASURE_SAMPLE {
                list.estimate_unknown_heights();
                // A barra deste quadro ainda é a de antes.
                window.request_animation_frame();
                return;
            }
            unknown
        } else {
            list.unmeasured_count()
        };
        if left == 0 {
            return;
        }
        let pending = (list.item_count(), left, list.viewport_bounds().size.width);
        this.stalled = this.stalled.filter(|(at, _)| *at == pending);
        if asked == Some(pending) {
            let times = this.stalled.map_or(0, |(_, times)| times);
            this.stalled = Some((pending, times + 1));
        }
        if (this.stalled).is_some_and(|(_, times)| times >= MEASURE_STALLS) {
            return;
        }
        let now = crate::clock::instant();
        if left <= MEASURE_NOW && list.unknown_height_count() > 0 {
            list.measure_unmeasured_some(MEASURE_PER_FRAME, MEASURE_TIME);
            this.asked = Some(pending);
            this.last = Some(now);
            window.request_animation_frame();
            return;
        }
        let rested = |last| now.saturating_duration_since(last) >= MEASURE_IDLE;
        if !ours && this.last.is_none_or(rested) {
            list.measure_unmeasured_some(MEASURE_PER_FRAME, MEASURE_TIME);
            this.asked = Some(pending);
            this.last = Some(now);
        }
        let wait = if ours { MEASURE_NEXT } else { MEASURE_IDLE };
        let view = window.current_view();
        let (bars, list) = (Rc::downgrade(bars), list.clone());
        this.wake = Some(window.spawn(cx, async move |cx| {
            cx.background_executor().timer(wait).await;
            let Some(bars) = bars.upgrade() else {
                return;
            };
            cx.update(|_, cx| {
                list.measure_unmeasured_some(IDLE_PER_FRAME, IDLE_TIME);
                let this = &mut bars.borrow_mut().measuring;
                this.ours = true;
                this.asked = Some(pending);
                this.last = Some(crate::clock::instant());
                cx.notify(view);
            })
            .ok();
        }));
    }
}

impl std::ops::Deref for ListScroll {
    type Target = ListState;

    fn deref(&self) -> &ListState {
        &self.state
    }
}

#[derive(IntoElement)]
pub struct ScrollArea {
    id: ElementId,
    style: StyleRefinement,
    children: Vec<AnyElement>,
    handle: Option<ScrollHandle>,
    virtual_list: Option<VirtualList>,
    variable_list: Option<VariableList>,
    rows: Option<(RowScroll, AnyElement)>,
    known_heights: bool,
    list_handle: Option<UniformListScrollHandle>,
    scroll_fade: bool,
    /// O desbotado vale também para a esquerda e a direita.
    fade_sides: bool,
    scrollbar_gutter: bool,
    fill: bool,
    clamp_content_min_width: bool,
    surface: Option<Hsla>,
    max_height: Option<f32>,
    list: bool,
    vertical: bool,
    content_padding: f32,
    focus_ring: Option<Vec<BoxShadow>>,
    follows_content: bool,
    gutter_size: f32,
    bar_top: f32,
    no_bar: bool,
}

impl ScrollArea {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            children: Vec::new(),
            handle: None,
            virtual_list: None,
            variable_list: None,
            rows: None,
            known_heights: false,
            list_handle: None,
            scroll_fade: false,
            fade_sides: true,
            scrollbar_gutter: false,
            fill: false,
            clamp_content_min_width: true,
            surface: None,
            max_height: None,
            list: false,
            vertical: false,
            content_padding: 0.,
            focus_ring: None,
            follows_content: false,
            gutter_size: GUTTER,
            bar_top: SCROLLBAR_MARGIN,
            no_bar: false,
        }
    }

    /// Rola sem mostrar a barra nem reservar lugar para ela: a Sidebar
    /// recolhida em ícones, onde a barra ficaria por cima dos botões.
    pub(crate) fn no_bar(mut self, no_bar: bool) -> Self {
        self.no_bar = no_bar;
        self
    }

    /// O espaço da barra com rolagem: `pe-2.5` ([`GUTTER`]) por padrão; o
    /// popup do Command troca por `pe-1`.
    pub(crate) fn gutter_size(mut self, size: f32) -> Self {
        self.gutter_size = size;
        self
    }

    /// A margem de cima da barra vertical: `m-1` por padrão; o painel do
    /// Command troca por `mt-2`.
    pub(crate) fn scrollbar_top(mut self, top: f32) -> Self {
        self.bar_top = top;
        self
    }

    /// A área acompanha o conteúdo sozinha: o fim de uma conversa (a lista
    /// alinhada pelo fim, `ListAlignment::Bottom`) ou o cursor de um campo
    /// de texto. Não muda o desenho: diz ao portão que essa área pode rolar
    /// sem gesto. Nas outras, a regra do começo ([`crate::scroll_start`])
    /// reprova a área que estava no começo e rolou sozinha.
    pub fn follows_content(mut self) -> Self {
        self.follows_content = true;
        self
    }

    /// O `focus-visible:ring-*` da viewport, quando quem usa a área escreve
    /// as classes dela (a `ChatConversation`: `ring-2 ring-ring ring-inset`,
    /// [`crate::style::ring_2_inset`]). Padrão: o anel do `ScrollArea` do
    /// coss ([`crate::style::focus_ring`]).
    pub fn focus_ring(mut self, ring: Vec<BoxShadow>) -> Self {
        self.focus_ring = Some(ring);
        self
    }

    /// Usa um `ScrollHandle` da aplicação (para ler ou mudar a posição).
    pub fn track_scroll(mut self, handle: &ScrollHandle) -> Self {
        self.handle = Some(handle.clone());
        self
    }

    /// Desbota as bordas onde ainda há conteúdo para rolar (`scrollFade`).
    pub fn scroll_fade(mut self, fade: bool) -> Self {
        self.scroll_fade = fade;
        self
    }

    /// O [`Self::scroll_fade`] só em cima e embaixo, para o código: a linha que
    /// continua ao lado aparece até a borda.
    pub(crate) fn fade_y_only(mut self) -> Self {
        self.fade_sides = false;
        self
    }

    /// Reserva 10 px para a barra quando há rolagem (`scrollbarGutter`), para
    /// ela não cobrir o conteúdo.
    pub fn scrollbar_gutter(mut self, gutter: bool) -> Self {
        self.scrollbar_gutter = gutter;
        self
    }

    /// O conteúdo ocupa pelo menos toda a área (`fill`), para layouts flex
    /// que precisam da altura inteira.
    pub fn fill(mut self, fill: bool) -> Self {
        self.fill = fill;
        self
    }

    /// `clampContentMinWidth` (padrão: ligado). Desligado, o conteúdo pode
    /// ficar mais largo que a área conforme a largura máxima do texto.
    pub fn clamp_content_min_width(mut self, clamp: bool) -> Self {
        self.clamp_content_min_width = clamp;
        self
    }

    /// Cor por trás da área, usada pelo desbotado (padrão: `--background`).
    pub fn surface(mut self, color: Hsla) -> Self {
        self.surface = Some(color);
        self
    }

    /// A área acompanha a altura do conteúdo até `height` e rola dali em
    /// diante, como um `max-h-*` com `overflow-y-auto` (listas de menus e
    /// popovers). Sem isso, a área ocupa o tamanho que o pai der.
    pub fn max_height(mut self, height: f32) -> Self {
        self.max_height = Some(height);
        self
    }

    /// Lista vertical: os filhos ficam diretamente na área rolável, um por
    /// linha, para `ScrollHandle::scroll_to_item` achar cada um (navegação
    /// por teclado). Rola só na vertical.
    /// Só a rolagem vertical, como o `overflow-y-auto` do Popover do
    /// original: o conteúdo tem a largura da área e o texto quebra nela.
    pub fn vertical(mut self, vertical: bool) -> Self {
        self.vertical = vertical;
        self
    }

    pub fn list(mut self, list: bool) -> Self {
        self.list = list;
        self
    }

    /// Espaço interno do conteúdo, dentro da rolagem (o `p-*` do elemento que
    /// rola); a barra fica fora dele, na borda da área.
    pub fn content_padding(mut self, padding: f32) -> Self {
        self.content_padding = padding;
        self
    }

    /// Extensão (não existe no coss): lista virtual de `item_count` linhas da
    /// mesma altura. `render` recebe só o intervalo visível (mais o primeiro
    /// item, que o GPUI monta para medir a altura) e devolve uma linha por
    /// índice, na ordem. Todas as linhas com a mesma altura, maior que zero.
    /// Rola só na vertical; os filhos de `child` e o [`Self::track_scroll`]
    /// são ignorados (use [`Self::track_list_scroll`]).
    pub fn virtualized<R: IntoElement>(
        mut self,
        item_count: usize,
        render: impl Fn(Range<usize>, &mut Window, &mut App) -> Vec<R> + 'static,
    ) -> Self {
        self.virtual_list = Some(VirtualList {
            count: item_count,
            render: Rc::new(move |range, window, cx| {
                render(range, window, cx)
                    .into_iter()
                    .map(IntoElement::into_any_element)
                    .collect()
            }),
        });
        self
    }

    /// Extensão (não existe no coss): lista virtual de linhas de **alturas
    /// diferentes**, o `list` do GPUI. A aplicação guarda o `ListState` (quantas
    /// linhas há, onde está a rolagem) e avisa as mudanças por ele
    /// (`splice` ao acrescentar ou tirar linhas, `remeasure_items` quando a
    /// altura de uma linha muda); `render` monta a linha de um índice e só é
    /// chamado para as linhas perto da área visível. Rola só na vertical; os
    /// filhos de `child` e o [`Self::track_scroll`] são ignorados.
    pub fn variable_list(
        mut self,
        state: &ListState,
        render: impl FnMut(usize, &mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        self.variable_list = Some(VariableList {
            state: state.clone(),
            render: Box::new(render),
        });
        self
    }

    /// A [`crate::DataTable`]: `rows` desenha as linhas e cuida da roda e do
    /// teclado; a área põe a barra, que lê e muda a posição de `scroll`.
    pub(crate) fn rows(mut self, scroll: &RowScroll, rows: impl IntoElement) -> Self {
        self.rows = Some((scroll.clone(), rows.into_any_element()));
        self
    }

    /// Com [`Self::variable_list`]: as alturas que o `ListState` recebeu
    /// (`reset_with_uniform_height`) já são as finais. As linhas fora da tela
    /// não são montadas em segundo plano só para acertar a barra.
    pub fn known_heights(mut self) -> Self {
        self.known_heights = true;
        self
    }

    /// Com [`Self::virtualized`]: usa um `UniformListScrollHandle` da
    /// aplicação, para ler a posição ou levar uma linha à vista
    /// (`scroll_to_item`). Ocupa o lugar de [`Self::track_scroll`].
    pub fn track_list_scroll(mut self, handle: &UniformListScrollHandle) -> Self {
        self.list_handle = Some(handle.clone());
        self
    }
}

/// O que uma tecla de rolagem pede.
#[derive(Clone, Copy, Debug, PartialEq)]
enum ScrollKey {
    /// Um passo, em (x, y).
    Line(f32, f32),
    /// Uma página: -1 sobe, 1 desce.
    Page(f32),
    Start,
    End,
}

impl ScrollKey {
    /// Rola; devolve se andou.
    fn scroll(self, scroller: &Scroller, view: EntityId, cx: &mut App) -> bool {
        match self {
            Self::Line(x, y) => {
                scroller.key_by(point(px(x * LINE_STEP), px(y * LINE_STEP)), view, cx)
            }
            Self::Page(sign) => {
                let height = scroller.view().height;
                scroller.key_by(point(px(0.), height * PAGE_FRACTION * sign), view, cx)
            }
            Self::Start => scroller.key_to_edge(true, view, cx),
            Self::End => scroller.key_to_edge(false, view, cx),
        }
    }
}

/// Tab, anel de foco e as teclas de rolagem do Chrome numa viewport com
/// rolagem (`tabIndex=0` do Base UI).
///
/// Com o foco na própria viewport, as teclas são ações. Com o foco num filho,
/// a tecla é primeiro dele: o GPUI despacha as ações antes do `on_key_down`, e
/// uma ação daqui tiraria as setas de uma Toolbar. Por isso a ação só anota o
/// que foi pedido e passa adiante; a área rola no `on_key_down`, na volta, se
/// nenhum filho pegou a tecla (no navegador, a rolagem também é o que sobra
/// dela). A tecla vem sempre do atalho, e não do nome dela: um atalho trocado ou
/// desligado pelo app vale também aqui.
fn scroll_keys<E: InteractiveElement + Styled>(
    this: E,
    scroller: &Scroller,
    focus: &FocusHandle,
    (ring, radius): (Vec<BoxShadow>, Pixels),
    view: EntityId,
) -> E {
    let asked = Rc::new(Cell::new(None::<ScrollKey>));
    // `$left`: se a tecla que um filho deixou também rola. O Espaço não: num
    // botão ou campo dentro da área, ele é deles.
    macro_rules! on {
        ($element:expr, $($action:ty => $key:expr, $left:expr);* $(;)?) => {
            $element$(.on_action({
                let (scroller, focus) = (scroller.clone(), focus.clone());
                let asked = asked.clone();
                move |_: &$action, window, cx| {
                    let own = focus.is_focused(window);
                    if !own && $left {
                        asked.set(Some($key));
                        // Vale só para esta tecla.
                        let asked = asked.clone();
                        window.defer(cx, move |_, _| asked.set(None));
                    }
                    let moved = own && $key.scroll(&scroller, view, cx);
                    scroll_key(moved, cx)
                }
            }))*
        };
    }
    let this = this
        .track_focus(&focus.clone().tab_stop(true))
        .key_context(CONTEXT)
        .rounded(radius)
        .focus_visible(move |s| s.shadow(ring));
    let scroller_below = scroller.clone();
    let left = asked.clone();
    on!(this,
        ScrollLineUp => ScrollKey::Line(0., -1.), true;
        ScrollLineDown => ScrollKey::Line(0., 1.), true;
        ScrollLineLeft => ScrollKey::Line(-1., 0.), true;
        ScrollLineRight => ScrollKey::Line(1., 0.), true;
        ScrollPageUp => ScrollKey::Page(-1.), true;
        ScrollPageDown => ScrollKey::Page(1.), true;
        SpacePageUp => ScrollKey::Page(-1.), false;
        SpacePageDown => ScrollKey::Page(1.), false;
        ScrollToStart => ScrollKey::Start, true;
        ScrollToEnd => ScrollKey::End, true;
    )
    .on_key_down(move |_, _, cx| {
        if let Some(key) = left.take()
            && key.scroll(&scroller_below, view, cx)
        {
            cx.stop_propagation();
        }
    })
}

impl Styled for ScrollArea {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for ScrollArea {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ScrollArea {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        // A rolagem e as barras refazem só a view em que a área está.
        let view = window.current_view();
        let ring = self
            .focus_ring
            .take()
            .unwrap_or_else(|| crate::style::focus_ring(&theme));
        let virtual_list = self.virtual_list.is_some();
        let handle_offset = if let Some((rows, _)) = &self.rows {
            Some(rows.offset())
        } else if let Some(variable) = &self.variable_list {
            Some(variable.state.scroll_px_offset_for_scrollbar())
        } else if virtual_list {
            self.list_handle
                .as_ref()
                .map(|list| list.0.borrow().base_handle.offset())
        } else {
            self.handle.as_ref().map(ScrollHandle::offset)
        }
        .unwrap_or_default();
        let state = window.use_keyed_state((self.id.clone(), "scroll-area"), cx, |_, cx| {
            ScrollAreaState {
                handle: ScrollHandle::new(),
                list: UniformListScrollHandle::new(),
                bars: Rc::new(RefCell::new(BarState::new(handle_offset))),
                focus: cx.focus_handle(),
            }
        });
        let focus = state.read(cx).focus.clone();
        // Na lista virtual, a posição é a do `UniformListScrollHandle`.
        let list_handle = virtual_list.then(|| {
            self.list_handle
                .clone()
                .unwrap_or_else(|| state.read(cx).list.clone())
        });
        let handle = match &list_handle {
            Some(list) => list.0.borrow().base_handle.clone(),
            None => self
                .handle
                .clone()
                .unwrap_or_else(|| state.read(cx).handle.clone()),
        };
        let bars = state.read(cx).bars.clone();
        let scroller = match &self.variable_list {
            Some(variable) => Scroller::List(ListScroll {
                state: variable.state.clone(),
                known: self.known_heights,
            }),
            None => Scroller::Handle(handle.clone()),
        };
        // Medido no quadro anterior: o `data-has-overflow-*` do Base UI.
        let max = scroller.max_offset();
        let overflow_x = max.x > px(0.5);
        let overflow_y = max.y > px(0.5);
        let gutter = self.scrollbar_gutter && !self.no_bar;
        let gutter_size = px(self.gutter_size);
        let radius = self
            .style
            .corner_radii
            .top_left
            .map(|r| r.to_pixels(window.rem_size()))
            .unwrap_or(px(0.));
        // Cada canto (`rounded-[inherit]`): o desbotado segue os cantos da
        // área (o painel de um Dialog arredonda só os de baixo).
        let corners = {
            let c = &self.style.corner_radii;
            let rem = window.rem_size();
            let at = |r: Option<crate::kit::AbsoluteLength>| {
                r.map(|r| r.to_pixels(rem)).unwrap_or(px(0.))
            };
            crate::kit::Corners {
                top_left: at(c.top_left),
                top_right: at(c.top_right),
                bottom_right: at(c.bottom_right),
                bottom_left: at(c.bottom_left),
            }
        };
        let border = self
            .style
            .border_widths
            .top
            .map(|w| w.to_pixels(window.rem_size()))
            .unwrap_or(px(0.));

        let padding = px(self.content_padding);
        // Com rolagem, a área entra na ordem do Tab e rola pelo teclado
        // (`tabIndex=0` do Base UI), com o anel de foco do original. Numa
        // lista (menus), quem cuida do teclado é o dono da lista.
        let keys = (overflow_x || overflow_y) && !self.list;

        if let Some((rows, viewport)) = self.rows.take() {
            return self.root(
                viewport,
                Scroller::Rows(rows),
                bars,
                &theme,
                corners,
                border,
            );
        }

        if let Some(variable) = self.variable_list.take() {
            // A lista do GPUI não é interativa: o foco, o anel e as teclas
            // ficam num invólucro do tamanho dela.
            let viewport = div()
                .id((self.id.clone(), "viewport"))
                .test_support()
                .map(|this| match self.max_height {
                    Some(max) => this.w_full().max_h(px(max)),
                    None => this.size_full(),
                })
                .when(gutter && overflow_y, |this| this.pr(gutter_size))
                .child(
                    list(variable.state, variable.render)
                        // A roda anima como a da área comum.
                        .smooth_wheel_scroll()
                        .size_full()
                        // O `content_padding` vai no próprio `list` do GPUI,
                        // que o soma à altura do conteúdo: a primeira e a
                        // última linha não levam a ponta dentro delas (a
                        // altura medida delas não fica velha num `splice`).
                        .p(padding),
                )
                .when(keys, |this| {
                    scroll_keys(this, &scroller, &focus, (ring.clone(), radius), view)
                });
            return self.root(
                viewport.into_any_element(),
                scroller,
                bars,
                &theme,
                corners,
                border,
            );
        }

        if let Some(list) = self.virtual_list.take() {
            let list_handle = list_handle.unwrap_or_default();
            let render = list.render;
            let mut viewport = uniform_list(
                (self.id.clone(), "viewport"),
                list.count,
                move |range, window, cx| render(range, window, cx),
            )
            .track_scroll(&list_handle)
            .map(|this| match self.max_height {
                // Acompanha a altura das linhas (`Infer`) até o limite; no
                // modo padrão a lista não tem altura própria e sumiria.
                Some(max) => this
                    .with_sizing_behavior(ListSizingBehavior::Infer)
                    .w_full()
                    .max_h(px(max)),
                None => this.size_full(),
            })
            // Depois dos métodos próprios da lista: com `test-support`, o
            // embrulho só expõe os traços de estilo e interação.
            .test_support()
            .p(padding)
            .when(gutter && overflow_y, |this| this.pr(padding + gutter_size));
            // A roda anima como a da área comum (o `smooth_wheel_scroll` do
            // div, que a lista não expõe como método).
            crate::engine::smooth_wheel(viewport.style());
            let viewport = viewport.when(keys, |this| {
                scroll_keys(this, &scroller, &focus, (ring.clone(), radius), view)
            });
            return self.root(
                viewport.into_any_element(),
                scroller,
                bars,
                &theme,
                corners,
                border,
            );
        }

        // O conteúdo cresce até a largura da área e não encolhe abaixo da
        // largura mínima dos filhos, como o `min-width: 0` do original com
        // filhos que transbordam. A do texto é a da palavra mais larga: sem
        // isso, um parágrafo solto ficava numa linha só.
        let viewport = div()
            .id((self.id.clone(), "viewport"))
            .test_support()
            .map(|this| match self.max_height {
                Some(max) => this.w_full().max_h(px(max)),
                None => this.size_full(),
            })
            .track_scroll(&handle)
            // A roda anima como a rolagem suave do Chrome (100 px por clique,
            // ease-in-out de 100–200 ms, cliques seguidos emendados).
            .smooth_wheel_scroll()
            .when(gutter && overflow_y, |this| this.pr(gutter_size))
            .when(gutter && overflow_x, |this| this.pb(gutter_size))
            .when(keys, |this| {
                scroll_keys(this, &scroller, &focus, (ring.clone(), radius), view)
            });
        let children = std::mem::take(&mut self.children);
        let viewport = if self.list {
            // Layout de bloco: numa coluna flex que transborda, linhas de 1 px
            // (separadores) encolheriam até sumir.
            viewport
                .overflow_y_scroll()
                .p(padding)
                // O gutter soma ao padding, como na área comum (lá o padding
                // fica no conteúdo e o gutter na viewport).
                .when(gutter && overflow_y, |this| this.pr(padding + gutter_size))
                .when(gutter && overflow_x, |this| this.pb(padding + gutter_size))
                .children(children)
                .into_any_element()
        } else {
            let vertical = self.vertical;
            let content = div()
                .flex()
                .flex_col()
                .flex_grow(1.)
                .p(padding)
                .when(vertical, |this| this.w_full().min_w_0())
                .when(!vertical && self.clamp_content_min_width, |this| {
                    this.flex_shrink(1.).text_min_content()
                })
                .when(!vertical && !self.clamp_content_min_width, |this| {
                    this.flex_shrink_0()
                })
                .when(self.fill, |this| this.min_h_full())
                .children(children);
            viewport
                .flex()
                .items_start()
                .when(vertical, |this| this.overflow_y_scroll())
                .when(!vertical, |this| this.overflow_scroll())
                .child(content)
                .into_any_element()
        };
        self.root(viewport, scroller, bars, &theme, corners, border)
    }
}

impl ScrollArea {
    /// A raiz: a viewport e, por cima, as barras e o desbotado.
    fn root(
        self,
        viewport: AnyElement,
        handle: Scroller,
        bars: Rc<RefCell<BarState>>,
        theme: &crate::theme::Theme,
        corners: crate::kit::Corners<Pixels>,
        border: Pixels,
    ) -> AnyElement {
        // Os eixos com rolagem deste quadro (gutter, Tab e teclado).
        let max = handle.max_offset();
        let probe_id = crate::probe::enabled().then(|| self.id.clone());
        div()
            .id(self.id)
            .relative()
            .map(|this| match self.max_height {
                Some(_) => this.w_full(),
                None => this.size_full(),
            })
            .min_h_0()
            .refine_style(&self.style)
            // `onKeyDown` da viewport: a rolagem pelo teclado é do usuário.
            .capture_key_down({
                let bars = bars.clone();
                move |_, _, _| bars.borrow_mut().user_at = Some(crate::clock::instant())
            })
            .map(|this| match &handle {
                // Quem desenha as linhas leva a ativa à vista.
                Scroller::Rows(_) => this,
                _ => Scrollbar::bind_scroll_parent(
                    this,
                    Rc::new(FocusScroll(handle.clone())),
                    ScrollbarAxis::Both,
                ),
            })
            .child(match &handle {
                Scroller::Rows(_) => viewport,
                _ => crate::engine::wheel_area(viewport, || handle.wheel_target()),
            })
            .child(Overlay {
                probe_id,
                follows_content: self.follows_content,
                overflow: (max.x > px(0.5), max.y > px(0.5)),
                handle,
                bars,
                thumb: with_alpha(theme.foreground, 0.2),
                bar_top: self.bar_top,
                no_bar: self.no_bar,
                fade: self
                    .scroll_fade
                    .then(|| self.surface.unwrap_or(theme.background)),
                fade_sides: self.fade_sides,
                corners: crate::kit::Corners {
                    top_left: (corners.top_left - border).max(px(0.)),
                    top_right: (corners.top_right - border).max(px(0.)),
                    bottom_right: (corners.bottom_right - border).max(px(0.)),
                    bottom_left: (corners.bottom_left - border).max(px(0.)),
                },
            })
            .into_any_element()
    }
}

/// As barras e o desbotado, pintados por cima da área inteira.
struct Overlay {
    /// Com as medidas ligadas ([`crate::probe`]): a chave do polegar e da
    /// trilha (`id/scrollbar`, valor = fração rolada, 0 no alto e 1 no fim).
    probe_id: Option<ElementId>,
    /// [`ScrollArea::follows_content`]: a medida `scroll-viewport` vale 1.
    follows_content: bool,
    handle: Scroller,
    /// Os eixos com rolagem usados no layout deste quadro (gutter, Tab e
    /// teclado dependem deles).
    overflow: (bool, bool),
    bars: Rc<RefCell<BarState>>,
    thumb: Hsla,
    fade: Option<Hsla>,
    fade_sides: bool,
    /// Os cantos de dentro da área (o raio menos a borda), por canto.
    corners: crate::kit::Corners<Pixels>,
    /// A margem de cima da barra vertical ([`ScrollArea::scrollbar_top`]).
    bar_top: f32,
    /// [`ScrollArea::no_bar`].
    no_bar: bool,
}

/// Trilha e polegar de um eixo, em coordenadas da janela.
#[derive(Clone, Copy, Debug)]
struct Track {
    axis: Axis,
    track: Bounds<Pixels>,
    thumb: Bounds<Pixels>,
}

/// Geometria do Base UI: trilha com `m-1`, encurtada pelo canto quando há as
/// duas barras; polegar proporcional à fração visível.
fn tracks(bounds: Bounds<Pixels>, handle: &Scroller, bar_top: f32) -> Vec<Track> {
    let max = handle.max_offset();
    let offset = handle.offset();
    let view = handle.view();
    let overflow_x = max.x > px(0.5);
    let overflow_y = max.y > px(0.5);
    let corner = |other: bool| if other { px(SCROLLBAR_SIZE) } else { px(0.) };
    let margin = px(SCROLLBAR_MARGIN);
    let bar = px(SCROLLBAR_SIZE);
    let mut out = Vec::new();
    let thumb_len = |track: Pixels, view: Pixels, max: Pixels| {
        let ratio = view / (view + max);
        (track * ratio).max(px(MIN_THUMB_SIZE)).min(track)
    };
    let top = px(bar_top);
    if overflow_y && bounds.size.height - margin - top - corner(overflow_x) > px(0.) {
        let height = bounds.size.height - margin - top - corner(overflow_x);
        let track = Bounds::new(
            point(bounds.right() - margin - bar, bounds.top() + top),
            size(bar, height),
        );
        let len = thumb_len(height, view.height, max.y);
        let pos = (-offset.y / max.y).clamp(0., 1.) * (height - len);
        out.push(Track {
            axis: Axis::Vertical,
            track,
            thumb: Bounds::new(point(track.left(), track.top() + pos), size(bar, len)),
        });
    }
    if overflow_x && bounds.size.width - margin * 2. - corner(overflow_y) > px(0.) {
        let width = bounds.size.width - margin * 2. - corner(overflow_y);
        let track = Bounds::new(
            point(bounds.left() + margin, bounds.bottom() - margin - bar),
            size(width, bar),
        );
        let len = thumb_len(width, view.width, max.x);
        let pos = (-offset.x / max.x).clamp(0., 1.) * (width - len);
        out.push(Track {
            axis: Axis::Horizontal,
            track,
            thumb: Bounds::new(point(track.left() + pos, track.top()), size(len, bar)),
        });
    }
    out
}

/// Posição de rolagem para o polegar começar em `thumb_start` (px na trilha).
fn offset_for(track: &Track, handle: &Scroller, thumb_start: Pixels) -> Point<Pixels> {
    let max = handle.max_offset();
    let mut offset = handle.offset();
    match track.axis {
        Axis::Vertical => {
            let room = track.track.size.height - track.thumb.size.height;
            let ratio = if room > px(0.) {
                thumb_start / room
            } else {
                0.
            };
            offset.y = -(max.y * ratio.clamp(0., 1.));
        }
        Axis::Horizontal => {
            let room = track.track.size.width - track.thumb.size.width;
            let ratio = if room > px(0.) {
                thumb_start / room
            } else {
                0.
            };
            offset.x = -(max.x * ratio.clamp(0., 1.));
        }
    }
    offset
}

/// O desbotado do `scrollFade`: um degradê da superfície em cada lado (alto,
/// pé, esquerda, direita), do tamanho do que falta rolar até ele, no máximo
/// [`FADE_SIZE`].
pub(crate) fn paint_fade(
    window: &mut Window,
    bounds: Bounds<Pixels>,
    distances: [Pixels; 4],
    surface: Hsla,
    corners: crate::kit::Corners<Pixels>,
) {
    for (side, (distance, angle)) in distances.into_iter().zip([180., 0., 90., 270.]).enumerate() {
        let length = distance.min(px(FADE_SIZE));
        if length <= px(0.) {
            continue;
        }
        // Mais baixo que o canto redondo, o degradê não caberia na curva dele: o
        // retângulo vai até o fim do canto, e a cor acaba onde acabaria.
        let round = match side {
            0 => corners.top_left.max(corners.top_right),
            1 => corners.bottom_left.max(corners.bottom_right),
            2 => corners.top_left.max(corners.bottom_left),
            _ => corners.top_right.max(corners.bottom_right),
        };
        let reach = length.max(round);
        let area = match side {
            0 => Bounds::new(bounds.origin, size(bounds.size.width, reach)),
            1 => Bounds::new(
                point(bounds.left(), bounds.bottom() - reach),
                size(bounds.size.width, reach),
            ),
            2 => Bounds::new(bounds.origin, size(reach, bounds.size.height)),
            _ => Bounds::new(
                point(bounds.right() - reach, bounds.top()),
                size(reach, bounds.size.height),
            ),
        };
        let mut quad = fill(
            area,
            linear_gradient(
                angle,
                linear_color_stop(surface, 0.),
                linear_color_stop(with_alpha(surface, 0.), length / reach),
            ),
        );
        let r = corners;
        quad.corner_radii = match side {
            0 => crate::kit::Corners {
                top_left: r.top_left,
                top_right: r.top_right,
                ..Default::default()
            },
            1 => crate::kit::Corners {
                bottom_left: r.bottom_left,
                bottom_right: r.bottom_right,
                ..Default::default()
            },
            2 => crate::kit::Corners {
                top_left: r.top_left,
                bottom_left: r.bottom_left,
                ..Default::default()
            },
            _ => crate::kit::Corners {
                top_right: r.top_right,
                bottom_right: r.bottom_right,
                ..Default::default()
            },
        };
        window.paint_quad(quad);
    }
}

impl Element for Overlay {
    type RequestLayoutState = ();
    /// A área e as trilhas, com as áreas de clique registradas no prepaint.
    type PrepaintState = (Hitbox, Vec<Track>, Vec<Hitbox>);

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let mut style = Style {
            position: Position::Absolute,
            ..Style::default()
        };
        style.inset.top = px(0.).into();
        style.inset.left = px(0.).into();
        style.size.width = relative(1.).into();
        style.size.height = relative(1.).into();
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        _: &mut App,
    ) -> Self::PrepaintState {
        // Por onde o ponteiro passa de fato: um popup por cima ou um pai que
        // recorta a área tiram a área do teste, como no navegador.
        let area = window.insert_hitbox(bounds, HitboxBehavior::Normal);
        let tracks = if self.no_bar {
            Vec::new()
        } else {
            tracks(bounds, &self.handle, self.bar_top)
        };
        let track_hitboxes = tracks
            .iter()
            .map(|track| window.insert_hitbox(track.track, HitboxBehavior::Normal))
            .collect();
        (area, tracks, track_hitboxes)
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        (area, tracks, track_hitboxes): &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let view = window.current_view();
        let now = crate::clock::instant();
        // O gutter, o Tab e o teclado foram decididos com a rolagem do quadro
        // anterior; se ela mudou (primeira medida, conteúdo ou janela
        // mudaram), desenha de novo. Durante a pintura o `refresh` não faz
        // nada; o próximo quadro é pedido com `request_animation_frame`.
        {
            let (x, y) = self.overflow;
            let max = self.handle.max_offset();
            if (max.x > px(0.5)) != x || (max.y > px(0.5)) != y {
                window.request_animation_frame();
            }
        }
        let handle = self.handle.clone();
        let offset = handle.offset();
        let max = handle.max_offset();

        // Desbotado: `mask-t-from-[calc(100%-min(var(--fade-size),var(--scroll-area-overflow-y-start)))]`
        // e os demais lados, como degradê da superfície por cima do conteúdo.
        if let Some(surface) = self.fade {
            let [left, right] = match self.fade_sides {
                true => [-offset.x, max.x + offset.x],
                false => [px(0.); 2],
            };
            let distances = [-offset.y, max.y + offset.y, left, right];
            paint_fade(window, bounds, distances, surface, self.corners);
        }

        let tracks = std::mem::take(tracks);
        let track_hitboxes = std::mem::take(track_hitboxes);
        // As linhas sem medida da lista, aos poucos, com ou sem ponteiro:
        // passar o ponteiro não pode mudar o tamanho da barra.
        if let Scroller::List(list) = &self.handle {
            Measuring::step(&self.bars, list, window, cx);
        }
        // O polegar vertical medido: os roteiros o arrastam (`drag-thumb`).
        if let Some(id) = &self.probe_id
            && let Some(track) = tracks.iter().find(|t| t.axis == Axis::Vertical)
        {
            let fraction = if max.y > px(0.) {
                (-offset.y / max.y).clamp(0., 1.)
            } else {
                0.
            };
            crate::probe::record(
                crate::probe::key(id, "scrollbar"),
                "scrollbar",
                track.thumb,
                Some(fraction),
                true,
                window,
            );
            crate::probe::record(
                crate::probe::key(id, "scrollbar-track"),
                "scrollbar-track",
                track.track,
                None,
                false,
                window,
            );
            // A caixa da área: a regra do espaço da barra
            // (`crate::bar_space`) separa o que foi desenhado dentro dela.
            crate::probe::record(
                crate::probe::key(id, "scroll-viewport"),
                "scroll-viewport",
                bounds,
                self.follows_content.then_some(1.),
                false,
                window,
            );
        }
        let opacity = {
            let mut bars = self.bars.borrow_mut();
            if let Scroller::Rows(rows) = &self.handle
                && rows.take_by_key()
            {
                // O foco está em volta da área: a tecla não passou por ela.
                bars.user_at = Some(now);
            }
            if bars.last_offset != offset {
                bars.last_offset = offset;
                bars.moved(now);
            }
            let opacity = bars.opacity(now);
            if bars.animating(now) {
                window.request_animation_frame();
            } else if let Some(end) = bars.scrolling_until(now)
                && bars.wake_at.is_none()
            {
                // Parado no meio do "rolando": acorda uma vez quando ele termina,
                // em vez de pedir quadros o tempo todo. Um despertador por vez:
                // rolando, o fim muda a cada quadro, e um despertador novo a
                // cada quadro redesenhava a janela dezenas de vezes depois.
                // Se a rolagem continuou, o quadro do despertador marca o
                // próximo.
                bars.wake_at = Some(end);
                let wait = end.saturating_duration_since(now);
                let state = self.bars.clone();
                window
                    .spawn(cx, async move |cx| {
                        cx.background_executor().timer(wait).await;
                        state.borrow_mut().wake_at = None;
                        cx.update(|_, cx| cx.notify(view)).ok();
                    })
                    .detach();
            }
            opacity
        };
        if opacity > 0. {
            for track in &tracks {
                window.paint_quad(
                    fill(track.thumb, with_alpha(self.thumb, opacity))
                        .corner_radii(px(SCROLLBAR_SIZE / 2.)),
                );
            }
        }

        // Ponteiro dentro da área: `data-hovering`.
        window.on_mouse_event({
            let bars = self.bars.clone();
            let handle = handle.clone();
            let tracks = tracks.clone();
            let area = area.clone();
            move |event: &MouseMoveEvent, phase, window, cx| {
                if phase != DispatchPhase::Bubble {
                    return;
                }
                let hovering = area.is_hovered(window);
                let mut state = bars.borrow_mut();
                // `onPointerMove` da viewport (e o arrasto do polegar, que no
                // Base UI chama `startScrolling` direto): rolagem do usuário.
                if hovering || state.drag.is_some() {
                    state.user_at = Some(crate::clock::instant());
                }
                // Botão solto fora do nosso alcance (outro elemento consumiu o
                // `mouse up`): o arrasto termina aqui.
                if state.drag.is_some() && event.pressed_button != Some(MouseButton::Left) {
                    state.drag = None;
                    handle.drag_ended();
                    cx.notify(view);
                    return;
                }
                if let Some(mut drag) = state.drag {
                    let Some(track) = tracks.iter().find(|t| t.axis == drag.axis) else {
                        return;
                    };
                    // As linhas que faltavam já foram medidas: recomeça da
                    // caixa nova do polegar e do ponteiro de agora.
                    if drag.rebase && handle.unmeasured() == 0 {
                        drag.rebase = false;
                        drag.pointer = event.position;
                        drag.thumb_start = match drag.axis {
                            Axis::Vertical => track.thumb.top() - track.track.top(),
                            Axis::Horizontal => track.thumb.left() - track.track.left(),
                        };
                        state.drag = Some(drag);
                    }
                    let delta = match drag.axis {
                        Axis::Vertical => event.position.y - drag.pointer.y,
                        Axis::Horizontal => event.position.x - drag.pointer.x,
                    };
                    handle.set_offset(offset_for(track, &handle, drag.thumb_start + delta));
                    cx.notify(view);
                } else if hovering != state.hovering {
                    state.hovering = hovering;
                    cx.notify(view);
                }
            }
        });

        // `onWheel` da viewport: a rolagem que vem dela é do usuário.
        window.on_mouse_event({
            let bars = self.bars.clone();
            let area = area.clone();
            move |_: &ScrollEvent, phase, window, _| {
                if phase == DispatchPhase::Capture && area.is_hovered(window) {
                    bars.borrow_mut().user_at = Some(crate::clock::instant());
                }
            }
        });

        window.on_mouse_event({
            let bars = self.bars.clone();
            let handle = self.handle.clone();
            let tracks = tracks.clone();
            move |event: &MouseDownEvent, phase, window, cx| {
                if phase != DispatchPhase::Bubble || event.button != MouseButton::Left {
                    return;
                }
                let Some(track) = tracks
                    .iter()
                    .zip(&track_hitboxes)
                    .find(|(_, hitbox)| hitbox.is_hovered(window))
                    .map(|(track, _)| track)
                else {
                    return;
                };
                // Clique na trilha: o polegar centraliza no ponteiro, como no
                // Base UI, e o arrasto continua dali.
                if !track.thumb.contains(&event.position) {
                    let (pointer, len) = match track.axis {
                        Axis::Vertical => (
                            event.position.y - track.track.top(),
                            track.thumb.size.height,
                        ),
                        Axis::Horizontal => (
                            event.position.x - track.track.left(),
                            track.thumb.size.width,
                        ),
                    };
                    handle.set_offset(offset_for(track, &handle, pointer - len / 2.));
                }
                let thumb_start = if track.thumb.contains(&event.position) {
                    match track.axis {
                        Axis::Vertical => track.thumb.top() - track.track.top(),
                        Axis::Horizontal => track.thumb.left() - track.track.left(),
                    }
                } else {
                    // Clique na trilha: o polegar foi centralizado no ponteiro
                    // (dentro da trilha).
                    match track.axis {
                        Axis::Vertical => {
                            (event.position.y - track.track.top() - track.thumb.size.height / 2.)
                                .clamp(px(0.), track.track.size.height - track.thumb.size.height)
                        }
                        Axis::Horizontal => {
                            (event.position.x - track.track.left() - track.thumb.size.width / 2.)
                                .clamp(px(0.), track.track.size.width - track.thumb.size.width)
                        }
                    }
                };
                let rebase = handle.unmeasured() > 0;
                handle.drag_started();
                bars.borrow_mut().user_at = Some(crate::clock::instant());
                bars.borrow_mut().drag = Some(Drag {
                    axis: track.axis,
                    pointer: event.position,
                    thumb_start,
                    rebase,
                });
                cx.stop_propagation();
                window.prevent_default();
                cx.notify(view);
            }
        });

        window.on_mouse_event({
            let bars = self.bars.clone();
            let handle = self.handle.clone();
            move |event: &MouseUpEvent, phase, _, cx| {
                if phase == DispatchPhase::Capture
                    && event.button == MouseButton::Left
                    && bars.borrow_mut().drag.take().is_some()
                {
                    handle.drag_ended();
                    cx.notify(view);
                }
            }
        });
    }
}
