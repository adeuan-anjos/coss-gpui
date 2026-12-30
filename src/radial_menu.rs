//! RadialMenu — **Não existe no coss ui**: extensão do coss-gpui.
//!
//! Uma roda de opções em volta do ponteiro, como o seletor de armas de um
//! jogo: aparece onde a pessoa clicou, a direção do ponteiro escolhe e o meio
//! pode ter um botão de remover.
//!
//! | parte | componente portado |
//! |---|---|
//! | a roda | a superfície do Menu (`style::floating_surface`), redonda |
//! | cada fatia (`separated`) | a mesma superfície, no formato da opção apontada |
//! | a versão translúcida | o fundo com desfoque da pílula de data do chat |
//! | a opção apontada | as cores do item do Menu (`menu::row_colors`) |
//! | o nome, com o botão no meio | o balão do [`crate::Tooltip`] |
//! | o meio | [`Button`] `DestructiveOutline`, `IconXl`, `rounded-full` |
//! | abrir, fechar, foco, Esc | o popover do Menu, com o fundo modal dele |
//!
//! Os dois jeitos de usar, sem opção para ligar:
//!
//! - **clicar e clicar**: o clique abre a roda e ela fica; outro clique
//!   escolhe. Um clique duplo só abre;
//! - **segurar e soltar**: apertar, levar o ponteiro para o lado da opção e
//!   soltar. Vale a direção a partir do centro da roda, mesmo com o ponteiro já
//!   fora dela. Se o gatilho também se arrasta (`on_drag`), o arraste ganha e a
//!   roda fecha: o clique abre, o arraste arrasta.
//!
//! O gatilho recebe o foco como um botão: para o teclado, ele (ou algo dentro
//! dele) precisa ser focável.
//!
//! ```ignore
//! RadialMenu::new("cell", trigger)
//!     .item(RadialMenuItem::new("Star").icon(IconName::Star).on_click(|_, _| {}))
//!     .item(RadialMenuItem::new("Pin").icon(IconName::Pin).on_click(|_, _| {}))
//!     .when(occupied, |menu| menu.on_remove(|_, _| {}));
//! ```
//!
//! Medidas, cores e entrada mudam por [`RadialMenuStyle`]. Um valor que não cabe
//! na roda é levado ao mais próximo que cabe.

use std::cell::{Cell, RefCell};
use std::f32::consts::TAU;
use std::rc::Rc;
use std::time::Duration;

use crate::base_popup::Popover as BasePopover;
use crate::button::{Button, ButtonSize, ButtonVariant};
use crate::icon::{Icon, IconName};
use crate::kit::{
    AccessibleAction, Animation, AnimationExt as _, AnyElement, App, Bounds, ClickEvent, Context,
    DispatchPhase, ElementId, Entity, FocusHandle, FontWeight, Hsla, InteractiveElement as _,
    IntoElement, KeyBinding, MouseButton, MouseMoveEvent, MouseUpEvent, ParentElement as _, Path,
    PathBuilder, Pixels, Point, RenderOnce, Role, SharedString, Size,
    StatefulInteractiveElement as _, Styled as _, WeakEntity, Window,
    base::{A11yDisabledExt as _, PopoverState, TestSupportExt as _},
    canvas, div, point,
    prelude::FluentBuilder as _,
    px,
};
use crate::menu::{CONTEXT_TRIGGER_CONTEXT, ContextPoint, OpenContext, modal_backdrop, row_colors};
use crate::popup::{Align, COLLISION_PADDING, Side, anchor};
use crate::style::{
    FloatingPaint, FloatingShape, TRANSITION, TRANSLUCENT, TRANSLUCENT_BLUR, blur_behind, ease,
    floating_surface,
};
use crate::theme::{ActiveTheme as _, Theme, radius, with_alpha};

pub(crate) const CONTEXT: &str = "CossRadialMenu";

crate::kit::actions!(
    coss_radial_menu,
    [
        /// A próxima opção, no sentido do relógio.
        SelectNext,
        /// A opção anterior.
        SelectPrevious,
        /// A primeira opção (a de cima).
        SelectFirst,
        /// A última opção.
        SelectLast,
        /// Escolhe a opção destacada.
        Activate,
        /// O botão do meio, sem passar por ele.
        Remove,
        /// Tab: sai da roda.
        Leave
    ]
);

/// Atalhos da roda. Chamado por [`crate::init`].
pub(crate) fn init(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("right", SelectNext, Some(CONTEXT)),
        KeyBinding::new("down", SelectNext, Some(CONTEXT)),
        KeyBinding::new("left", SelectPrevious, Some(CONTEXT)),
        KeyBinding::new("up", SelectPrevious, Some(CONTEXT)),
        KeyBinding::new("home", SelectFirst, Some(CONTEXT)),
        KeyBinding::new("end", SelectLast, Some(CONTEXT)),
        KeyBinding::new("pageup", SelectFirst, Some(CONTEXT)),
        KeyBinding::new("pagedown", SelectLast, Some(CONTEXT)),
        KeyBinding::new("tab", Leave, Some(CONTEXT)),
        KeyBinding::new("shift-tab", Leave, Some(CONTEXT)),
        KeyBinding::new("enter", Activate, Some(CONTEXT)),
        KeyBinding::new("space", Activate, Some(CONTEXT)),
        KeyBinding::new("delete", Remove, Some(CONTEXT)),
        KeyBinding::new("backspace", Remove, Some(CONTEXT)),
    ]);
}

/// Diâmetro padrão da roda.
const SIZE: f32 = 256.;
/// Raio padrão do vão do meio: dentro dele nenhuma opção é apontada.
const HOLE: f32 = 36.;
/// O menor vão: maior que [`TRAVEL`], para apertar no meio não escolher nada.
const MIN_HOLE: f32 = 16.;
/// O menor anel em volta do vão.
const MIN_RING: f32 = 24.;
/// Da borda da roda à opção destacada, e dos lados do conteúdo à fatia (o `p-1`
/// do Menu).
const PADDING: f32 = 4.;
/// O vão entre duas opções, e entre elas e o miolo.
const GAP: f32 = 4.;
/// Do botão de remover à beira do miolo, quando ele encolhe num vão pequeno.
const REMOVE_INSET: f32 = 4.;
/// O ponteiro precisa andar isto, e sair da parte em que apertou, para que
/// soltar o botão escolha.
const TRAVEL: f32 = 8.;
/// O lugar que uma opção pede, na largura e na altura: um ícone ou desenho
/// (até 40 px), ou o ícone com um nome curto embaixo.
const DRAWING: (f32, f32) = (40., 40.);
const NAMED: (f32, f32) = (72., 40.);
/// O ícone numa roda sem nomes.
const ICON: f32 = 24.;
/// Do balão do nome à roda.
const NAME_GAP: f32 = 6.;
/// `data-disabled:opacity-64` do Menu.
const DISABLED_OPACITY: f32 = 0.64;
/// `[&>svg]:opacity-80` do Menu.
const ICON_OPACITY: f32 = 0.8;

pub(crate) type Handler = Rc<dyn Fn(&mut Window, &mut App)>;
type CenterOn = Rc<dyn Fn(Option<Point<Pixels>>, &App) -> Point<Pixels>>;
pub(crate) type OpenChangeHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;

// ------------------------------------------------------------------ itens

/// O que cada parte faz.
#[derive(Default)]
struct Actions {
    labels: Vec<SharedString>,
    /// `None`: desabilitada.
    items: Vec<Option<Handler>>,
    remove: Option<Handler>,
    selected: Option<usize>,
}

impl Actions {
    fn new(items: &[RadialMenuItem], remove: Option<Handler>) -> Self {
        Self {
            labels: items.iter().map(|item| item.label.clone()).collect(),
            items: items
                .iter()
                .map(|item| {
                    (!item.disabled).then(|| {
                        item.on_click
                            .clone()
                            .unwrap_or_else(|| Rc::new(|_: &mut Window, _: &mut App| {}))
                    })
                })
                .collect(),
            remove,
            selected: items.iter().position(|item| item.selected),
        }
    }
}

/// Uma opção da roda.
pub struct RadialMenuItem {
    pub(crate) label: SharedString,
    pub(crate) icon: Option<IconName>,
    pub(crate) content: Option<AnyElement>,
    pub(crate) selected: bool,
    pub(crate) disabled: bool,
    pub(crate) on_click: Option<Handler>,
}

impl RadialMenuItem {
    /// `label`: o nome da opção, à vista e para o leitor de tela.
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            icon: None,
            content: None,
            selected: false,
            disabled: false,
            on_click: None,
        }
    }

    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Outro desenho no lugar do ícone (uma imagem, um Avatar), com o tamanho
    /// que ele mesmo tiver.
    pub fn child(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }

    /// A opção em uso: fica acesa até a pessoa apontar outra.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Escolhida; a roda já fechou.
    pub fn on_click(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

// ------------------------------------------------------------------ geometria

/// Onde o ponteiro está, ou o que o teclado destacou.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Zone {
    Item(usize),
    Remove,
}

/// O que o app pediu para as medidas da roda.
#[derive(Clone, Copy)]
struct Request {
    size: f32,
    hole: f32,
    show_labels: bool,
    style: RadialMenuStyle,
}

/// `value` entre `min` e `max`; o que não é número vira `default`.
fn within(value: f32, default: f32, min: f32, max: f32) -> f32 {
    let value = if value.is_nan() { default } else { value };
    value.min(max).max(min)
}

/// As medidas da roda, já nos limites do que cabe nela e na janela.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Geometry {
    /// Raio da roda.
    outer: f32,
    /// Raio do vão do meio.
    hole: f32,
    /// Raio do miolo, com o botão de remover ou o nome.
    hub: f32,
    /// Raio do botão de remover.
    remove: f32,
    count: usize,
    /// O ângulo do meio da primeira opção, a partir do alto.
    start: f32,
    /// Da borda da roda às fatias.
    inset: f32,
    /// Metade do vão entre duas fatias.
    half_gap: f32,
    corner: f32,
    border: f32,
    /// O raio em que fica o meio do conteúdo de cada opção.
    middle: f32,
    /// Da roda à borda da janela.
    margin: f32,
}

impl Geometry {
    fn new(request: Request, count: usize, viewport: Size<Pixels>) -> Self {
        let style = request.style;
        let view = f32::from(viewport.width.min(viewport.height));
        // Menor que isto, o anel não teria lugar para as opções.
        let least = HOLE + MIN_RING;
        let margin = within(style.window_margin, COLLISION_PADDING, 0., f32::MAX);
        let margin = margin.min((view / 2. - least).max(COLLISION_PADDING.min(margin)));
        let wanted = within(request.size, SIZE, 2. * least, 1e4) / 2.;
        let outer = wanted.min(view / 2. - margin).max(least).floor();
        // Numa janela pequena, o vão encolhe com a roda, até o padrão.
        let hole = within(request.hole, HOLE, MIN_HOLE, 1e4);
        let hole = (hole * (outer / wanted).min(1.))
            .max(hole.min(HOLE))
            .min(outer - MIN_RING);
        let hub = hole - within(style.hub_gap, GAP, 0., hole / 2.);
        let inset = within(style.inset, PADDING, 0., (outer - hole) / 2.);
        let ring = outer - inset - hole;
        let mut geometry = Self {
            outer,
            hole,
            hub,
            remove: (ButtonSize::IconXl.metrics().height / 2.).min(hub - REMOVE_INSET),
            count,
            start: within(style.start_angle % 360., 0., -360., 360.).to_radians(),
            inset,
            half_gap: 0.,
            corner: within(style.corner_radius, radius::SM, 0., ring / 2.),
            border: 0.,
            middle: hole + ring / 2. + 4.,
            margin,
        };
        // Vizinhas afastadas demais não teriam onde começar.
        let half = geometry.step() / 2.;
        let widest = if half < TAU / 4. { half.sin() } else { 1. };
        geometry.half_gap = within(
            style.gap / 2.,
            GAP / 2.,
            0.,
            (hole * widest * 0.8).max(GAP / 2.),
        );
        // O traço cabe na ponta de dentro da fatia e no miolo.
        let tip = hole * widest - geometry.half_gap;
        let thickest = (ring / 4.).min(hub / 2.).min(tip / 2.).max(1.);
        geometry.border = within(style.border_width, 1., 0., thickest);
        if let Some(offset) = style.content_offset {
            // O ícone inteiro dentro do anel: no vão, ele não responderia.
            let room = (ring / 2. - ICON / 2.).max(0.);
            geometry.middle += within(offset, 0., (-room - 4.).min(0.), (room - 4.).max(0.));
            return geometry;
        }
        // As opções ficam no meio do anel. Quando são tantas que o conteúdo não
        // teria o lugar que pede, elas vão para fora, onde a fatia é mais larga,
        // até ele caber ou chegar à borda.
        let (wanted, height) = if request.show_labels { NAMED } else { DRAWING };
        while geometry.content_width() < wanted {
            let further = Self {
                middle: geometry.middle + 1.,
                ..geometry
            };
            if !further.holds(height) {
                break;
            }
            geometry = further;
        }
        geometry
    }

    /// O conteúdo de toda opção, com `height` de altura, fica dentro da roda.
    fn holds(self, height: f32) -> bool {
        let width = self.content_width();
        (0..self.count).all(|ix| {
            let (x, y) = self.center_of(ix);
            (x.abs() + width / 2.).hypot(y.abs() + height / 2.) <= self.outer - self.inset
        })
    }

    /// O centro da roda aberta em `at`, dentro da janela.
    fn fit(self, at: Point<Pixels>, viewport: Size<Pixels>) -> Point<Pixels> {
        let edge = px(self.outer + self.margin);
        point(
            at.x.min(viewport.width - edge).max(edge),
            at.y.min(viewport.height - edge).max(edge),
        )
    }

    /// O ângulo de cada opção.
    fn step(self) -> f32 {
        TAU / self.count.max(1) as f32
    }

    /// O ângulo do meio da opção `ix`, a partir do alto.
    fn angle_of(self, ix: usize) -> f32 {
        self.start + ix as f32 * self.step()
    }

    /// A opção na direção `offset` a partir do centro; `None` no vão do meio.
    fn item_at(self, offset: Point<Pixels>) -> Option<usize> {
        let (x, y) = (f32::from(offset.x), f32::from(offset.y));
        if self.count == 0 || x.hypot(y) < self.hole {
            return None;
        }
        let turn = (x.atan2(-y) - self.start).rem_euclid(TAU);
        Some((turn / self.step()).round() as usize % self.count)
    }

    /// O meio da opção `ix`, a partir do centro da roda.
    fn center_of(self, ix: usize) -> (f32, f32) {
        let (sin, cos) = self.angle_of(ix).sin_cos();
        (sin * self.middle, -cos * self.middle)
    }

    /// A largura livre para o conteúdo de uma opção.
    fn content_width(self) -> f32 {
        let half = (self.step() / 2.).min(TAU / 4.);
        (2. * self.middle * half.sin() - 2. * (self.half_gap + PADDING)).clamp(8., 88.)
    }

    /// O contorno da opção `ix`: a fatia do anel com os cantos do item do Menu
    /// (`rounded-sm`) e o mesmo vão reto entre vizinhas.
    /// `inset` a encolhe por igual.
    fn outline(self, ix: usize, inset: f32) -> Vec<(f32, f32)> {
        let (inner, outer) = (self.hole + inset, self.outer - self.inset - inset);
        let gap = self.half_gap + inset;
        let middle = self.angle_of(ix);
        // Uma opção só ocupa a volta quase toda.
        let half = (self.step() / 2.).min(TAU / 2. - 0.001);
        // O raio do canto cede numa fatia estreita demais, por dentro e por fora.
        let (gap, room) = if half < TAU / 4. {
            let sin = half.sin();
            let gap = gap.min(inner * sin);
            let near = (inner * sin - gap) / (1. - sin);
            (gap, near.min((outer * sin - gap) / (1. + sin)))
        } else {
            (gap, f32::INFINITY)
        };
        let corner = (self.corner - inset)
            .min(room)
            .min((outer - inner) / 2.)
            .max(0.);
        // O centro de cada canto fica a `corner` da lateral da fatia.
        let turn = |r: f32| ((gap + corner) / r).clamp(0., 1.).asin();
        let (far, near) = (outer - corner, inner + corner);
        let (far_angle, near_angle) = (half - turn(far), half - turn(near));
        let mut points = Vec::new();
        let mut arc = |center: (f32, f32), r: f32, from: f32, to: f32| {
            let steps = ((to - from).abs() / 0.05).ceil().max(2.) as usize;
            // Um canto é pequeno; os arcos em volta do centro dão a volta toda.
            let steps = match center {
                (0., 0.) => steps,
                _ if r <= 16. => steps.min(8),
                _ => steps.min(16),
            };
            for i in 0..=steps {
                let angle = from + (to - from) * i as f32 / steps as f32;
                points.push((center.0 + angle.sin() * r, center.1 - angle.cos() * r));
            }
        };
        let polar = |r: f32, angle: f32| (angle.sin() * r, -angle.cos() * r);
        let (start, end) = (middle - half, middle + half);
        let quarter = TAU / 4.;
        // Por fora, no sentido do relógio; de volta por dentro.
        arc(
            polar(far, middle - far_angle),
            corner,
            start - quarter,
            middle - far_angle,
        );
        arc((0., 0.), outer, middle - far_angle, middle + far_angle);
        arc(
            polar(far, middle + far_angle),
            corner,
            middle + far_angle,
            end + quarter,
        );
        arc(
            polar(near, middle + near_angle),
            corner,
            end + quarter,
            middle + near_angle + TAU / 2.,
        );
        arc((0., 0.), inner, middle + near_angle, middle - near_angle);
        arc(
            polar(near, middle - near_angle),
            corner,
            middle - near_angle + TAU / 2.,
            start + TAU - quarter,
        );
        points
    }
}

fn distance(a: Point<Pixels>, b: Point<Pixels>) -> f32 {
    f32::from(a.x - b.x).hypot(f32::from(a.y - b.y))
}

// ------------------------------------------------------------------ estado

struct Wheel {
    focus: FocusHandle,
    highlighted: Option<Zone>,
    /// O destaque veio do teclado.
    by_keyboard: bool,
    /// Onde o ponteiro apertou para abrir, até o botão ser solto.
    held: Option<Point<Pixels>>,
    /// Com o botão seguro, o ponteiro já andou [`TRAVEL`] e saiu da parte em
    /// que apertou. Perto da borda da janela a roda vai para dentro, e o aperto
    /// cai numa fatia: sem isto, puxar para a direita escolheria a da esquerda.
    left: bool,
    /// A opção sob o ponteiro, mesmo desabilitada.
    pointed: Option<usize>,
    /// Onde começou um clique dentro da roda aberta.
    pressed: Option<Zone>,
    /// O centro da roda no último quadro (perto da borda da janela, não é o
    /// ponto do clique).
    center: Rc<Cell<Option<Point<Pixels>>>>,
    /// Os traçados do último quadro. Apagados ao fechar.
    shapes: Rc<RefCell<Option<Shapes>>>,
    /// Quantos ícones já estão prontos para a primeira abertura ([`warm_up`]).
    warm: usize,
    /// As ações do último quadro. Apagadas ao fechar.
    actions: Rc<Actions>,
}

impl Wheel {
    fn new(cx: &mut App) -> Self {
        Self {
            focus: cx.focus_handle(),
            highlighted: None,
            by_keyboard: false,
            held: None,
            left: false,
            pointed: None,
            pressed: None,
            center: Rc::default(),
            shapes: Rc::default(),
            warm: 0,
            actions: Rc::default(),
        }
    }

    /// Fechada: sem destaque nem as ações do app.
    fn reset(&mut self, cx: &mut Context<Self>) {
        self.highlighted = None;
        self.by_keyboard = false;
        self.held = None;
        self.left = false;
        self.pointed = None;
        self.pressed = None;
        self.center.set(None);
        *self.shapes.borrow_mut() = None;
        self.actions = Rc::default();
        cx.notify();
    }

    fn highlight(&mut self, zone: Option<Zone>, by_keyboard: bool, cx: &mut Context<Self>) {
        if self.highlighted != zone || self.by_keyboard != by_keyboard {
            self.highlighted = zone;
            self.by_keyboard = by_keyboard;
            cx.notify();
        }
    }

    fn handler(&self, zone: Zone) -> Option<Handler> {
        match zone {
            Zone::Item(ix) => self.actions.items.get(ix).cloned().flatten(),
            Zone::Remove => self.actions.remove.clone(),
        }
    }

    /// Por onde as setas passam: as opções na ordem do relógio e, no fim, o
    /// botão do meio.
    fn stops(&self) -> Vec<Zone> {
        (0..self.actions.items.len())
            .map(Zone::Item)
            .chain([Zone::Remove])
            .filter(|zone| self.handler(*zone).is_some())
            .collect()
    }

    fn step(&mut self, forward: bool, cx: &mut Context<Self>) {
        let stops = self.stops();
        if stops.is_empty() {
            return;
        }
        let from = self.highlighted.or(self.actions.selected.map(Zone::Item));
        let next = match from.and_then(|zone| stops.iter().position(|stop| *stop == zone)) {
            None if forward => 0,
            None => stops.len() - 1,
            Some(at) if forward => (at + 1) % stops.len(),
            Some(at) => (at + stops.len() - 1) % stops.len(),
        };
        self.highlight(Some(stops[next]), true, cx);
    }

    /// O que está sob `position`. Com o botão seguro vale só a direção; solto,
    /// o ponteiro precisa estar na roda.
    fn zone_at(&self, position: Point<Pixels>, geometry: Geometry) -> Option<Zone> {
        let center = self.center.get()?;
        let away = distance(position, center);
        if away <= geometry.remove {
            return self.actions.remove.is_some().then_some(Zone::Remove);
        }
        if self.held.is_none() && away > geometry.outer {
            return None;
        }
        geometry
            .item_at(position - center)
            .map(Zone::Item)
            .filter(|zone| self.handler(*zone).is_some())
    }

    /// A opção na direção de `position`, ou o vão do meio.
    fn direction(&self, position: Point<Pixels>, geometry: Geometry) -> Option<usize> {
        geometry.item_at(position - self.center.get()?)
    }

    fn pointer_moved(&mut self, position: Point<Pixels>, geometry: Geometry) {
        if let Some(from) = self.held {
            let out = |at| self.center.get().map_or(0., |center| distance(at, center));
            // Com o centro longe do aperto (`center_on`), o gesto já pode começar
            // na fatia da opção: ir para fora também escolhe.
            self.left |= distance(position, from) >= TRAVEL
                && (self.direction(position, geometry) != self.direction(from, geometry)
                    || out(position) - out(from) >= TRAVEL);
        }
    }
}

/// Fecha a roda e faz o que a zona manda, nessa ordem, como o item do Menu.
fn choose(
    wheel: &WeakEntity<Wheel>,
    popover: &WeakEntity<PopoverState>,
    zone: Zone,
    window: &mut Window,
    cx: &mut App,
) {
    let Some(handler) = wheel
        .upgrade()
        .and_then(|wheel| wheel.read(cx).handler(zone))
    else {
        return;
    };
    close(popover, window, cx);
    handler(window, cx);
}

fn close(popover: &WeakEntity<PopoverState>, window: &mut Window, cx: &mut App) {
    if let Some(popover) = popover.upgrade() {
        popover.update(cx, |state, cx| state.dismiss(window, cx));
    }
}

// ------------------------------------------------------------------ RadialMenu

/// A aparência da [`RadialMenu`]: medidas em px, cores e entrada. Cada campo tem
/// o valor de sempre no `Default`:
///
/// ```ignore
/// RadialMenuStyle { gap: 6., corner_radius: 12., ..Default::default() }
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RadialMenuStyle {
    /// Raio dos cantos de cada fatia (padrão 6).
    pub corner_radius: f32,
    /// O vão entre duas fatias (padrão 4).
    pub gap: f32,
    /// O vão entre as fatias e o círculo do meio (padrão 4).
    pub hub_gap: f32,
    /// Da borda de fora da roda às fatias (padrão 4).
    pub inset: f32,
    /// O conteúdo de cada opção a partir do lugar dele no meio do anel: positivo
    /// vai para fora, negativo para dentro. `None` (padrão): no meio, ou mais
    /// para fora quando as opções são muitas.
    pub content_offset: Option<f32>,
    /// Quantos graus a primeira opção fica do alto, no sentido do relógio
    /// (padrão 0). Meia fatia põe uma divisão exatamente no alto.
    pub start_angle: f32,
    /// O tema da roda, no lugar do tema do app: a roda clara num app escuro. O
    /// gatilho e o que vai em [`RadialMenuItem::child`] seguem com o do app.
    pub theme: Option<Theme>,
    /// O fundo das fatias, ou da roda inteira sem `separated` (padrão: o do Menu).
    pub background: Option<Hsla>,
    /// O fundo do círculo do meio (padrão: o mesmo das fatias). Sem `separated`,
    /// é pintado por cima do fundo da roda.
    pub hub_background: Option<Hsla>,
    /// O fundo da opção apontada, por cima do dela (padrão: o do Menu).
    pub highlight: Option<Hsla>,
    /// A cor da borda (padrão: a do Menu).
    pub border: Option<Hsla>,
    /// A espessura da borda (padrão 1; 0 tira).
    pub border_width: f32,
    /// Com `translucent`, quanto os fundos cobrem o que está atrás, de 0 a 1
    /// (padrão 0,66). Com menos, confira se o conteúdo ainda se lê.
    pub opacity: f32,
    /// Com `translucent`, o desfoque do que está atrás (padrão 8; 0 tira).
    pub blur: f32,
    /// Quanto dura a entrada (padrão 150 ms). `Duration::ZERO`, ou o movimento
    /// reduzido do sistema: a roda aparece de uma vez.
    pub enter: Duration,
    /// A menor distância da borda da janela (padrão 5).
    pub window_margin: f32,
}

impl Default for RadialMenuStyle {
    fn default() -> Self {
        Self {
            corner_radius: radius::SM,
            gap: GAP,
            hub_gap: GAP,
            inset: PADDING,
            content_offset: None,
            start_angle: 0.,
            theme: None,
            background: None,
            hub_background: None,
            highlight: None,
            border: None,
            border_width: 1.,
            opacity: TRANSLUCENT,
            blur: TRANSLUCENT_BLUR,
            enter: TRANSITION,
            window_margin: COLLISION_PADDING,
        }
    }
}

/// As cores com que a roda é pintada.
#[derive(Clone, Copy)]
struct Look {
    separated: bool,
    slices: FloatingPaint,
    hub: FloatingPaint,
    highlight: Hsla,
    /// O desfoque atrás dela; 0 sem `translucent`.
    blur: f32,
}

impl Look {
    fn new(
        style: &RadialMenuStyle,
        theme: &Theme,
        geometry: Geometry,
        (separated, translucent): (bool, bool),
    ) -> Self {
        let opacity = if translucent {
            within(style.opacity, TRANSLUCENT, 0., 1.)
        } else {
            1.
        };
        let base = FloatingPaint::new(theme);
        let slices = FloatingPaint {
            fill: with_alpha(style.background.unwrap_or(base.fill), opacity),
            border: style.border.unwrap_or(base.border),
            border_width: geometry.border,
        };
        Self {
            separated,
            slices,
            hub: FloatingPaint {
                fill: style
                    .hub_background
                    .map_or(slices.fill, |color| with_alpha(color, opacity)),
                ..slices
            },
            highlight: style.highlight.unwrap_or(theme.accent),
            blur: if translucent {
                within(style.blur, TRANSLUCENT_BLUR, 0., 200.)
            } else {
                0.
            },
        }
    }
}

/// O botão do meio.
struct RemoveButton {
    label: SharedString,
    icon: IconName,
    variant: ButtonVariant,
}

impl Default for RemoveButton {
    fn default() -> Self {
        Self {
            label: "Remove".into(),
            icon: IconName::Trash,
            variant: ButtonVariant::DestructiveOutline,
        }
    }
}

/// A roda de opções em volta do ponteiro.
#[derive(IntoElement)]
pub struct RadialMenu {
    id: ElementId,
    trigger: AnyElement,
    items: Vec<RadialMenuItem>,
    size: f32,
    hole: f32,
    show_labels: bool,
    show_caption: bool,
    separated: bool,
    translucent: bool,
    style: RadialMenuStyle,
    center_on: Option<CenterOn>,
    button: MouseButton,
    accessibility_label: Option<SharedString>,
    remove: RemoveButton,
    on_remove: Option<Handler>,
    on_open_change: Option<OpenChangeHandler>,
}

impl RadialMenu {
    /// `trigger`: onde clicar (um Button, uma casa de um tabuleiro).
    pub fn new(id: impl Into<ElementId>, trigger: impl IntoElement) -> Self {
        Self {
            id: id.into(),
            trigger: trigger.into_any_element(),
            items: Vec::new(),
            size: SIZE,
            hole: HOLE,
            show_labels: true,
            show_caption: true,
            separated: false,
            translucent: false,
            style: RadialMenuStyle::default(),
            center_on: None,
            button: MouseButton::Left,
            accessibility_label: None,
            remove: RemoveButton::default(),
            on_remove: None,
            on_open_change: None,
        }
    }

    /// Mais uma opção; a primeira fica em cima e as outras seguem o relógio.
    pub fn item(mut self, item: RadialMenuItem) -> Self {
        self.items.push(item);
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item = RadialMenuItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// Põe o botão de remover no meio. Chame só quando houver o que remover:
    /// sem ele, o meio fica vazio.
    pub fn on_remove(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_remove = Some(Rc::new(handler));
        self
    }

    /// O nome da roda para o leitor de tela ("Mark slot 3").
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// O nome do botão do meio para o leitor de tela (padrão: "Remove").
    pub fn remove_label(mut self, label: impl Into<SharedString>) -> Self {
        self.remove.label = label.into();
        self
    }

    /// O ícone do botão do meio (padrão: a lixeira).
    pub fn remove_icon(mut self, icon: IconName) -> Self {
        self.remove.icon = icon;
        self
    }

    /// As cores do botão do meio (padrão: `DestructiveOutline`).
    pub fn remove_variant(mut self, variant: ButtonVariant) -> Self {
        self.remove.variant = variant;
        self
    }

    /// Diâmetro em px (padrão 256). Numa janela menor, a roda encolhe.
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// Raio do vão do meio em px (padrão 36). Maior, deixa as fatias mais
    /// curtas e largas. Numa janela menor que a roda, encolhe com ela.
    pub fn hole(mut self, radius: f32) -> Self {
        self.hole = radius;
        self
    }

    /// Onde fica o centro da roda, na janela (padrão: no ponteiro ou, pelo
    /// teclado, no meio do gatilho). Recebe o ponto do clique, ou `None` pelo
    /// teclado: num gatilho com várias casas, a roda abre no meio de uma. Perto
    /// da borda da janela, ela continua indo para dentro.
    pub fn center_on(
        mut self,
        center: impl Fn(Option<Point<Pixels>>, &App) -> Point<Pixels> + 'static,
    ) -> Self {
        self.center_on = Some(Rc::new(center));
        self
    }

    /// Medidas, cores e entrada.
    pub fn style(mut self, style: RadialMenuStyle) -> Self {
        self.style = style;
        self
    }

    /// Sem os nomes embaixo dos ícones, mostra o da opção apontada (padrão:
    /// sim): no meio, ou num balão fora da roda quando o meio está com o botão
    /// de remover. O leitor de tela lê os nomes de qualquer jeito.
    pub fn show_caption(mut self, show: bool) -> Self {
        self.show_caption = show;
        self
    }

    /// O nome embaixo de cada ícone (padrão: sim). Com muitas opções, só os
    /// ícones cabem; ver então [`Self::show_caption`].
    pub fn show_labels(mut self, show: bool) -> Self {
        self.show_labels = show;
        self
    }

    /// Cada opção é uma fatia solta, com borda própria e um vão até a vizinha,
    /// no lugar de um disco só.
    pub fn separated(mut self, separated: bool) -> Self {
        self.separated = separated;
        self
    }

    /// O que está atrás aparece um pouco, desfocado.
    pub fn translucent(mut self, translucent: bool) -> Self {
        self.translucent = translucent;
        self
    }

    /// O botão do mouse que abre (padrão: o esquerdo). Com o direito, o
    /// teclado abre pela tecla Menu ou Shift+F10, como no
    /// [`crate::ContextMenu`], e Enter fica com o conteúdo.
    pub fn mouse_button(mut self, button: MouseButton) -> Self {
        self.button = button;
        self
    }

    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }
}

/// Segue o ponteiro na janela inteira: com o botão seguro, a direção vale
/// também fora da roda. Fica no gatilho, e não na roda, para já ouvir o que
/// acontece entre o aperto e o primeiro quadro dela.
fn follow_pointer(
    wheel: WeakEntity<Wheel>,
    popover: WeakEntity<PopoverState>,
    geometry: Geometry,
    button: MouseButton,
) -> impl IntoElement {
    let is_open = |popover: &WeakEntity<PopoverState>, cx: &App| {
        popover
            .upgrade()
            .is_some_and(|popover| popover.read(cx).is_open())
    };
    canvas(
        |_, _, _| {},
        move |_, _, window, _| {
            let (moving, state) = (wheel.clone(), popover.clone());
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                if phase != DispatchPhase::Capture || !is_open(&state, cx) {
                    return;
                }
                let Some(wheel) = moving.upgrade() else {
                    return;
                };
                // O gatilho também se arrasta: o arraste ganha.
                if wheel.read(cx).held.is_some() && cx.has_active_drag() {
                    close(&state, window, cx);
                    return;
                }
                wheel.update(cx, |wheel, cx| {
                    // Solto fora da janela: a roda fica aberta, à espera de um
                    // clique. Com dois botões, o Windows só diz um deles.
                    if event.pressed_button.is_none() {
                        wheel.held = None;
                    }
                    wheel.pointer_moved(event.position, geometry);
                    let away = wheel
                        .center
                        .get()
                        .map_or(0., |center| distance(event.position, center));
                    let waiting = wheel.held.is_some() && !wheel.left;
                    let outside = wheel.held.is_none() && away > geometry.outer;
                    let pointed = wheel
                        .direction(event.position, geometry)
                        .filter(|_| !waiting && !outside);
                    if wheel.pointed != pointed {
                        wheel.pointed = pointed;
                        cx.notify();
                    }
                    let zone = wheel.zone_at(event.position, geometry).filter(|_| !waiting);
                    wheel.highlight(zone, false, cx);
                });
            });
            window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
                if phase != DispatchPhase::Capture
                    || event.button != button
                    || !is_open(&popover, cx)
                {
                    return;
                }
                let Some(entity) = wheel.upgrade() else {
                    return;
                };
                let dragging = cx.has_active_drag();
                let released = entity.update(cx, |wheel, _| {
                    wheel.held?;
                    wheel.pointer_moved(event.position, geometry);
                    let zone = wheel.zone_at(event.position, geometry);
                    let in_hole = wheel.direction(event.position, geometry).is_none();
                    wheel.held = None;
                    // Um clique parado só abre.
                    (wheel.left || dragging).then_some((zone, in_hole))
                });
                match released {
                    Some(_) if dragging => close(&popover, window, cx),
                    Some((Some(zone), _)) => choose(&wheel, &popover, zone, window, cx),
                    // De volta ao meio sem nada ali: desistiu.
                    Some((None, true)) => close(&popover, window, cx),
                    // Numa opção desabilitada: a roda fica.
                    _ => {}
                }
            });
        },
    )
    .absolute()
    .size_full()
}

pub(crate) fn circle(radius: f32) -> Vec<(f32, f32)> {
    (0..96)
        .map(|i| {
            let (sin, cos) = (i as f32 * TAU / 96.).sin_cos();
            (sin * radius, -cos * radius)
        })
        .collect()
}

/// Os traçados da roda no lugar em que ela está. Refazê-los a cada quadro era o
/// que mais pesava na roda em fatias; eles só mudam com as medidas ou o lugar.
struct Shapes {
    geometry: Geometry,
    bounds: Bounds<Pixels>,
    hub: FloatingShape,
    slices: FloatingShape,
    /// A fatia apontada, feita na primeira vez de cada opção.
    lit: Vec<Option<Path>>,
}

impl Shapes {
    fn new(geometry: Geometry, bounds: Bounds<Pixels>) -> Self {
        // O traço fica todo dentro do contorno.
        let line = geometry.border / 2.;
        let hub = |inset| [place(circle(geometry.hub - inset), bounds)];
        let slices = |inset| -> Vec<_> {
            (0..geometry.count)
                .map(|ix| place(geometry.outline(ix, inset), bounds))
                .collect()
        };
        Self {
            geometry,
            bounds,
            hub: FloatingShape::new(&hub(0.), &hub(line), geometry.border),
            slices: FloatingShape::new(&slices(0.), &slices(line), geometry.border),
            lit: vec![None; geometry.count],
        }
    }

    fn lit(&mut self, ix: usize) -> Option<Path> {
        let (geometry, bounds) = (self.geometry, self.bounds);
        let slot = self.lit.get_mut(ix)?;
        if slot.is_none() {
            let mut path = PathBuilder::fill();
            path.add_polygon(&place(geometry.outline(ix, 0.), bounds), true);
            *slot = path.build().ok();
        }
        slot.clone()
    }
}

/// Pinta o miolo, as fatias soltas da roda `separated` e a opção `lit`.
fn paint_wheel(
    shapes: Rc<RefCell<Option<Shapes>>>,
    geometry: Geometry,
    look: Look,
    own_hub: bool,
    lit: Option<usize>,
) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds: Bounds<Pixels>, _, window, _| {
            let mut shapes = shapes.borrow_mut();
            let shapes = match &mut *shapes {
                Some(shapes) if shapes.geometry == geometry && shapes.bounds == bounds => shapes,
                stale => stale.insert(Shapes::new(geometry, bounds)),
            };
            if look.separated {
                shapes.hub.paint(look.hub, window);
                shapes.slices.paint(look.slices, window);
            } else if own_hub {
                // Num disco só, o miolo é uma mancha de cor, sem borda.
                let hub = FloatingPaint {
                    border: with_alpha(look.hub.border, 0.),
                    ..look.hub
                };
                shapes.hub.paint(hub, window);
            }
            if let Some(path) = lit.and_then(|ix| shapes.lit(ix)) {
                window.paint_path(path, look.highlight);
            }
        },
    )
    .absolute()
    .size_full()
}

/// Os pontos de um contorno, com o centro da roda no meio de `bounds`.
fn place(points: Vec<(f32, f32)>, bounds: Bounds<Pixels>) -> Vec<Point<Pixels>> {
    let center = bounds.center();
    points
        .into_iter()
        .map(|(x, y)| point(center.x + px(x), center.y + px(y)))
        .collect()
}

/// O nome da opção apontada, quando o meio está com o botão de remover: em cima
/// da roda, ou no primeiro lado em que cabe.
fn name_balloon(name: SharedString, key: String, theme: Theme) -> impl IntoElement {
    canvas(
        move |wheel: Bounds<Pixels>, window, cx| {
            let view = window.viewport_size();
            let (gap, edge) = (px(NAME_GAP), px(COLLISION_PADDING));
            let text = div()
                .max_w(wheel.size.width)
                .truncate()
                .relative()
                .font_weight(FontWeight::MEDIUM)
                .child(name)
                .children(crate::probe::here(
                    move || key,
                    "radial-balloon",
                    crate::probe::square(),
                    None,
                ));
            let place = |balloon: Size<Pixels>| {
                let middle = wheel.center();
                let (x, y) = (
                    middle.x - balloon.width / 2.,
                    middle.y - balloon.height / 2.,
                );
                let above = point(x, wheel.top() - gap - balloon.height);
                let below = point(x, wheel.bottom() + gap);
                let right = point(wheel.right() + gap, y);
                let left = point(wheel.left() - gap - balloon.width, y);
                if above.y >= edge {
                    above
                } else if below.y + balloon.height <= view.height - edge {
                    below
                } else if right.x + balloon.width <= view.width - edge {
                    right
                } else if left.x >= edge {
                    left
                } else {
                    // Numa janela justa, no meio da roda: não cobre opção.
                    point(x, y)
                }
            };
            crate::tooltip::defer_balloon(&theme, text.into_any_element(), 1., place, window, cx);
        },
        |_, _, _, _| {},
    )
    .absolute()
    .size_full()
}

/// A entrada da roda, se houver: ela aparece em `duration`.
fn entrance(duration: Duration, reduce_motion: bool) -> Option<Animation> {
    (!duration.is_zero() && !reduce_motion).then(|| Animation::new(duration).with_easing(ease))
}

/// O próximo ícone da roda ainda fechada, transparente: a primeira vez que o
/// GPUI pinta um ícone é cara, e abrir pagaria a de todos num quadro só. Um por
/// quadro ninguém nota; depois do último, não pede mais nenhum.
fn warm_up(
    icons: &[(IconName, f32)],
    wheel: &Entity<Wheel>,
    window: &Window,
    cx: &mut App,
) -> Option<AnyElement> {
    let (icon, size) = *icons.get(wheel.read(cx).warm)?;
    wheel.update(cx, |wheel, _| wheel.warm += 1);
    window.request_animation_frame();
    let icon = Icon::new(icon).size(size).color(Hsla::default());
    Some(div().absolute().size_0().child(icon).into_any_element())
}

/// O que o conteúdo da roda recebe.
struct Content {
    id: ElementId,
    items: Vec<RadialMenuItem>,
    geometry: Geometry,
    show_labels: bool,
    show_caption: bool,
    style: RadialMenuStyle,
    look: (bool, bool),
    accessibility_label: Option<SharedString>,
    remove: RemoveButton,
    on_remove: Option<Handler>,
}

fn render_wheel(
    content: Content,
    entity: &Entity<Wheel>,
    popover: WeakEntity<PopoverState>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let Content {
        id,
        items,
        geometry,
        show_labels,
        show_caption,
        style,
        look,
        accessibility_label,
        remove,
        on_remove,
    } = content;
    // O tema só entra aqui, já resolvido: o do app não muda.
    let theme = style.theme.unwrap_or(*cx.theme());
    let look = Look::new(&style, &theme, geometry, look);
    let wheel = entity.downgrade();
    entity.update(cx, |wheel, _| {
        let actions = Actions::new(&items, on_remove);
        // Outras opções no meio de um clique: ele não vale para a nova.
        if actions.labels != wheel.actions.labels {
            wheel.pressed = None;
        }
        wheel.actions = Rc::new(actions);
        // A opção pode ter saído ou ficado desabilitada com a roda aberta.
        if let Some(zone) = wheel.highlighted {
            wheel.highlighted = wheel.handler(zone).map(|_| zone);
        } else if wheel.by_keyboard {
            let stops = wheel.stops();
            wheel.highlighted = wheel
                .actions
                .selected
                .map(Zone::Item)
                .filter(|zone| stops.contains(zone))
                .or(stops.first().copied());
        }
    });
    let state = entity.read(cx);
    let (highlighted, by_keyboard, held) =
        (state.highlighted, state.by_keyboard, state.held.is_some());
    let focus = state.focus.clone();
    let removable = state.actions.remove.is_some();
    let focused = focus.is_focused(window);
    // Apontar outra opção apaga a que está em uso.
    let lit = highlighted.or(state.actions.selected.map(Zone::Item));
    // Com os nomes à vista, repetir no meio só pesaria.
    let caption = state
        .pointed
        .filter(|_| !by_keyboard)
        .or(match lit {
            Some(Zone::Item(ix)) => Some(ix),
            _ => None,
        })
        .filter(|_| !show_labels && show_caption)
        .and_then(|ix| items.get(ix))
        .map(|item| item.label.clone());
    // O botão de remover ocupa o meio: o nome vai para fora da roda.
    let (caption, balloon) = if removable {
        (None, caption)
    } else {
        (caption, None)
    };
    let outer = geometry.outer;
    let width = geometry.content_width();
    // O disco põe o que tem dentro a partir da borda dele: mais grossa que a de
    // sempre, ela não empurra as opções.
    let thick = if look.separated {
        0.
    } else {
        geometry.border - 1.
    };
    let choice = items.iter().any(|item| item.selected);
    // Numa roda cheia o ícone encolhe, para não encostar no vizinho.
    let icon_size: f32 = if show_labels { 20. } else { ICON };
    let icon_size = icon_size.min(width);

    let options = items.into_iter().enumerate().map(|(ix, item)| {
        let disabled = item.disabled;
        let is_lit = lit == Some(Zone::Item(ix));
        let (_, fg) = row_colors(&theme, is_lit, false);
        let (x, y) = geometry.center_of(ix);
        // Até a beira do anel: um desenho maior que o ícone não espreme o nome.
        let room = (geometry.middle - geometry.hole).min(outer - geometry.middle);
        let height = 2. * room.max(PADDING);
        let probe = |enabled: bool| {
            let key = format!("{id}/option-{ix}");
            let value = Some(if is_lit { 1. } else { 0. });
            if enabled {
                crate::probe::here_interactive(
                    move || key,
                    "radial-option",
                    crate::probe::square(),
                    value,
                )
            } else {
                crate::probe::here(move || key, "radial-option", crate::probe::square(), value)
            }
        };
        div()
            .id((id.clone(), format!("option-{ix}")))
            .aria_label(item.label.clone())
            // Uma escolha entre as opções, ou uma lista de ações.
            .map(|this| {
                if choice {
                    this.role(Role::MenuItemRadio)
                        .aria_toggled(item.selected.into())
                } else {
                    this.role(Role::MenuItem)
                }
            })
            .when(focused && highlighted == Some(Zone::Item(ix)), |this| {
                this.aria_active_descendant()
            })
            .absolute()
            .left(px(outer + x - width / 2. - thick))
            .top(px(outer + y - height / 2. - thick))
            .w(px(width))
            .h(px(height))
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(4.))
            .text_color(fg)
            .when(item.disabled, |this| this.opacity(DISABLED_OPACITY))
            .when(!item.disabled, |this| {
                let (wheel, popover) = (wheel.clone(), popover.clone());
                this.on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                    choose(&wheel, &popover, Zone::Item(ix), window, cx);
                })
            })
            .when_some(
                item.icon.filter(|_| item.content.is_none()),
                |this, icon| {
                    this.child(
                        Icon::new(icon)
                            .size(icon_size)
                            .color(with_alpha(fg, ICON_OPACITY)),
                    )
                },
            )
            .children(item.content)
            .when(show_labels, |this| {
                this.child(
                    div()
                        .max_w_full()
                        .flex_shrink_0()
                        .truncate()
                        .font_weight(FontWeight::MEDIUM)
                        .text_size(px(12.))
                        .line_height(px(16.))
                        .relative()
                        .child(item.label)
                        .children(crate::probe::here(
                            || crate::probe::key(&id, &format!("name-{ix}")),
                            "radial-name",
                            crate::probe::square(),
                            None,
                        )),
                )
            })
            .children(probe(!item.disabled))
            .test_support()
            .a11y_disabled(disabled)
    });
    let options: Vec<_> = options.collect();

    let middle = if removable {
        let (wheel, popover) = (wheel.clone(), popover.clone());
        let remove = Button::new((id.clone(), "remove"))
            .variant(remove.variant)
            .size(ButtonSize::IconXl)
            .scale(2. * geometry.remove / ButtonSize::IconXl.metrics().height)
            .theme(theme)
            .radius(f32::INFINITY)
            .icon(remove.icon)
            .accessibility_label(remove.label)
            // O foco fica na roda; o Delete e as setas chegam aqui.
            .mouse_only()
            .menu_item(focused && highlighted == Some(Zone::Remove), None)
            .pressed(highlighted == Some(Zone::Remove) && (by_keyboard || held))
            .on_click(move |event, window, cx| {
                // O segundo clique de um clique duplo no gatilho cai aqui; e a
                // caixa do botão tem cantos fora do círculo.
                let on_it = match event {
                    ClickEvent::Mouse(click) => {
                        click.up.button == MouseButton::Left
                            && wheel.upgrade().is_some_and(|wheel| {
                                wheel.read(cx).zone_at(click.up.position, geometry)
                                    == Some(Zone::Remove)
                            })
                    }
                    _ => true,
                };
                if on_it && event.click_count() < 2 {
                    choose(&wheel, &popover, Zone::Remove, window, cx);
                }
            });
        div()
            .relative()
            .child(remove)
            .children(crate::probe::here_interactive(
                || crate::probe::key(&id, "remove"),
                "radial-remove",
                crate::probe::square(),
                Some(if highlighted == Some(Zone::Remove) {
                    1.
                } else {
                    0.
                }),
            ))
            .into_any_element()
    } else {
        div()
            .flex()
            .max_w(px(2. * geometry.hub))
            .items_center()
            .justify_center()
            .text_center()
            .font_weight(FontWeight::MEDIUM)
            .text_size(px(12.))
            .line_height(px(16.))
            .children(caption.map(|name| div().max_w_full().line_clamp(3).child(name)))
            .into_any_element()
    };

    let act = |f: fn(&mut Wheel, &mut Context<Wheel>)| {
        let wheel = wheel.clone();
        move |cx: &mut App| {
            wheel.update(cx, f).ok();
        }
    };
    let next = act(|wheel, cx| wheel.step(true, cx));
    let previous = act(|wheel, cx| wheel.step(false, cx));
    let first = act(|wheel, cx| {
        let first = wheel.stops().first().copied();
        wheel.highlight(first, true, cx);
    });
    let last = act(|wheel, cx| {
        let last = wheel.stops().last().copied();
        wheel.highlight(last, true, cx);
    });

    let shapes = entity.read(cx).shapes.clone();
    let enter_id = id.clone();
    let base = if look.separated {
        div()
            .relative()
            .flex()
            .text_color(row_colors(&theme, false, false).1)
            .when(look.blur > 0., |this| {
                let disc = div()
                    .absolute()
                    .inset(px(geometry.inset))
                    .rounded(px(outer - geometry.inset));
                this.child(blur_behind(disc, look.blur))
            })
    } else {
        let surface = look.slices.apply(floating_surface(&theme, outer));
        blur_behind(surface, look.blur)
    };
    let wheel = base
        .id((id.clone(), "wheel"))
        .test_support()
        .role(Role::Menu)
        .when_some(accessibility_label, |this, label| this.aria_label(label))
        .key_context(CONTEXT)
        // Com a roda aberta, a tecla Menu não chega ao gatilho em volta.
        .on_action(|_: &OpenContext, _, _| {})
        .track_focus(&focus)
        .size(px(2. * outer))
        .items_center()
        .justify_center()
        .on_action(move |_: &SelectNext, _, cx| next(cx))
        .on_action(move |_: &SelectPrevious, _, cx| previous(cx))
        .on_action(move |_: &SelectFirst, _, cx| first(cx))
        .on_action(move |_: &SelectLast, _, cx| last(cx))
        .on_action({
            let (wheel, popover) = (wheel.clone(), popover.clone());
            move |_: &Activate, window, cx| {
                let zone = wheel.upgrade().and_then(|wheel| {
                    let wheel = wheel.read(cx);
                    wheel.highlighted.or(wheel.actions.selected.map(Zone::Item))
                });
                if let Some(zone) = zone {
                    choose(&wheel, &popover, zone, window, cx);
                }
            }
        })
        .on_action({
            let (wheel, popover) = (wheel.clone(), popover.clone());
            move |_: &Remove, window, cx| choose(&wheel, &popover, Zone::Remove, window, cx)
        })
        .on_action({
            let popover = popover.clone();
            move |_: &Leave, window, cx| close(&popover, window, cx)
        })
        .on_mouse_down(MouseButton::Left, {
            let (wheel, popover) = (wheel.clone(), popover.clone());
            move |event, window, cx| {
                window.prevent_default();
                // O segundo aperto de um clique duplo no gatilho.
                if event.click_count > 1 {
                    return;
                }
                let Some(entity) = wheel.upgrade() else {
                    return;
                };
                let outside = entity.update(cx, |wheel, _| {
                    wheel.pressed = wheel.zone_at(event.position, geometry);
                    wheel
                        .center
                        .get()
                        .is_some_and(|center| distance(event.position, center) > geometry.outer)
                });
                // Os cantos da caixa ficam fora da roda.
                if outside {
                    close(&popover, window, cx);
                }
            }
        })
        .on_mouse_up(MouseButton::Left, {
            let (wheel, popover) = (wheel.clone(), popover.clone());
            move |event, window, cx| {
                let Some(entity) = wheel.upgrade() else {
                    return;
                };
                let zone = entity.update(cx, |wheel, _| {
                    let pressed = wheel.pressed.take();
                    pressed.filter(|zone| {
                        // O botão do meio tem o próprio clique.
                        *zone != Zone::Remove
                            && wheel.zone_at(event.position, geometry) == Some(*zone)
                    })
                });
                if let Some(zone) = zone {
                    choose(&wheel, &popover, zone, window, cx);
                }
            }
        })
        .child(paint_wheel(
            shapes,
            geometry,
            look,
            style.hub_background.is_some(),
            match lit {
                Some(Zone::Item(ix)) => Some(ix),
                _ => None,
            },
        ))
        .children(options)
        .child(middle)
        .children(balloon.map(|name| name_balloon(name, format!("{id}/balloon"), theme)))
        .children(crate::probe::here(
            || crate::probe::key(&id, "wheel"),
            "radial-wheel",
            crate::probe::square(),
            None,
        ));
    match entrance(style.enter, cx.reduce_motion()) {
        Some(entrance) => wheel
            .with_animation((enter_id, "enter"), entrance, |this, delta| {
                this.opacity(delta)
            })
            .into_any_element(),
        None => wheel.into_any_element(),
    }
}

impl RenderOnce for RadialMenu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let wheel = window.use_keyed_state((self.id.clone(), "wheel"), cx, |_, cx| Wheel::new(cx));
        let point = window
            .use_keyed_state((self.id.clone(), "point"), cx, |_, _| {
                ContextPoint::default()
            })
            .read(cx)
            .clone();
        // O estado do popover, no lugar em que ele o guarda (como no Menu): o
        // gatilho abre ao apertar, não ao soltar.
        let popover = window.with_id(std::any::type_name::<BasePopover>(), |window| {
            window.use_keyed_state(self.id.clone(), cx, |_, cx| PopoverState::new(false, cx))
        });
        let focus = wheel.read(cx).focus.clone();
        let center = wheel.read(cx).center.clone();
        let viewport = window.viewport_size();
        let geometry = Geometry::new(
            Request {
                size: self.size,
                hole: self.hole,
                show_labels: self.show_labels,
                style: self.style,
            },
            self.items.len(),
            viewport,
        );
        // Um ponto que não é número deixaria a roda sem lugar.
        let center_on = self.center_on.map(|center| {
            move |pointer: Option<Point<Pixels>>, cx: &App| {
                Some(center(pointer, cx))
                    .filter(|at| f32::from(at.x).is_finite() && f32::from(at.y).is_finite())
            }
        });
        let keyboard_center = center_on.clone();
        let button = self.button;
        let icon_size = if self.show_labels { 20. } else { ICON };
        let icons: Vec<_> = if wheel.read(cx).warm <= self.items.len() {
            let size = f32::min(icon_size, geometry.content_width());
            let middle = ButtonSize::IconXl.metrics();
            let remove = middle.icon_size * 2. * geometry.remove / middle.height;
            (self.items.iter())
                .map(|item| (item.icon.unwrap_or(self.remove.icon), size))
                .chain([(self.remove.icon, remove)])
                .collect()
        } else {
            Vec::new()
        };
        let warming = warm_up(&icons, &wheel, window, cx);
        let content = Content {
            id: self.id.clone(),
            items: self.items,
            geometry,
            show_labels: self.show_labels,
            show_caption: self.show_caption,
            style: self.style,
            look: (self.separated, self.translucent),
            accessibility_label: self.accessibility_label,
            remove: self.remove,
            on_remove: self.on_remove,
        };
        let trigger = self.trigger;
        let trigger_id = self.id.clone();
        let trigger_wheel = wheel.clone();
        let trigger_point = point.clone();
        let follow_wheel = wheel.downgrade();
        let popover_state = popover.downgrade();
        let actions = Rc::new(Actions::new(&content.items, content.on_remove.clone()));
        let notify = self.on_open_change;
        let opened = wheel.downgrade();
        let opened_point = point.clone();
        BasePopover::new(self.id)
            .flex()
            .mouse_button(button)
            .reference(point.reference.clone())
            // Contra uma caixa de tamanho zero no ponteiro, com o deslocamento
            // de um raio: o centro da roda cai no ponteiro.
            .anchor(anchor(Side::Bottom, Align::Center))
            .offset(px(-geometry.outer))
            .margin(px(geometry.margin))
            .on_position(move |position, _| center.set(Some(position.bounds.center())))
            .track_focus(&focus)
            .on_open_change(move |open, window, cx| {
                if let Some(wheel) = opened.upgrade() {
                    if !*open {
                        wheel.update(cx, |wheel, cx| wheel.reset(cx));
                    } else if wheel.read(cx).held.is_none() {
                        // Pelo teclado: no meio do gatilho, já com um destaque.
                        match keyboard_center.as_ref().and_then(|center| center(None, cx)) {
                            Some(center) => opened_point.at_pointer(center),
                            None => opened_point.at_center(),
                        }
                        wheel.update(cx, |wheel, _| wheel.by_keyboard = true);
                    }
                }
                if let Some(notify) = &notify {
                    notify(*open, window, cx);
                }
            })
            .trigger_with(move |open, window, _| {
                let (measure, marker) = trigger_point.layers(open);
                let probe = crate::probe::here_interactive(
                    || crate::probe::key(&trigger_id, "radial-trigger"),
                    "radial-trigger",
                    crate::probe::square(),
                    Some(if open { 1. } else { 0. }),
                );
                div()
                    .relative()
                    .flex()
                    .when(button != MouseButton::Left, |this| {
                        let popover = popover.clone();
                        this.key_context(CONTEXT_TRIGGER_CONTEXT).on_action(
                            move |_: &OpenContext, window, cx| {
                                if !popover.read(cx).is_open() {
                                    popover.update(cx, |state, cx| state.show(window, cx));
                                    window.refresh();
                                }
                            },
                        )
                    })
                    .on_mouse_down(button, move |event, window, cx| {
                        cx.stop_propagation();
                        if popover.read(cx).is_open() {
                            return;
                        }
                        let center = center_on
                            .as_ref()
                            .and_then(|center| center(Some(event.position), cx))
                            .unwrap_or(event.position);
                        trigger_point.at_pointer(center);
                        trigger_wheel.update(cx, |wheel, _| {
                            wheel.held = Some(event.position);
                            wheel.actions = actions.clone();
                            // Até o primeiro quadro medir o centro de verdade.
                            wheel.center.set(Some(geometry.fit(center, viewport)));
                        });
                        popover.update(cx, |state, cx| state.toggle_open(window, cx));
                        window.refresh();
                    })
                    .child(measure)
                    .child(follow_pointer(
                        follow_wheel,
                        popover_state,
                        geometry,
                        button,
                    ))
                    // `data-pressed` no gatilho enquanto a roda está aberta.
                    .child(crate::button::PressedScope {
                        pressed: open,
                        child: trigger,
                    })
                    .children(probe)
                    .children(marker)
                    .children(warming)
                    .when(open, |this| this.child(modal_backdrop(window, None)))
                    .into_any_element()
            })
            .content(move |_, window, cx: &mut Context<PopoverState>| {
                let popover = cx.entity().downgrade();
                render_wheel(content, &wheel, popover, window, cx)
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn offset(degrees: f32, away: f32) -> Point<Pixels> {
        let (sin, cos) = degrees.to_radians().sin_cos();
        point(px(sin * away), px(-cos * away))
    }

    /// As medidas de uma roda de `2 * outer` px, numa janela larga.
    fn geometry(outer: f32, count: usize, show_labels: bool) -> Geometry {
        shaped(outer, count, show_labels, HOLE, RadialMenuStyle::default())
    }

    fn shaped(
        outer: f32,
        count: usize,
        show_labels: bool,
        hole: f32,
        style: RadialMenuStyle,
    ) -> Geometry {
        let request = Request {
            size: 2. * outer,
            hole,
            show_labels,
            style,
        };
        Geometry::new(request, count, crate::kit::size(px(2000.), px(2000.)))
    }

    #[test]
    fn the_direction_picks_the_option() {
        for count in 1..=16 {
            let geometry = geometry(128., count, true);
            let step = 360. / count as f32;
            for ix in 0..count {
                for part in [-0.49, 0., 0.49] {
                    for away in [HOLE + 1., 90., 900.] {
                        let at = offset((ix as f32 + part) * step, away);
                        assert_eq!(geometry.item_at(at), Some(ix), "{count} opções");
                    }
                }
            }
            assert_eq!(geometry.item_at(offset(10., HOLE - 1.)), None);
        }
        let empty = geometry(128., 0, true);
        assert_eq!(empty.item_at(offset(0., 90.)), None);
    }

    /// Muitas opções vão para fora, sem sair da roda nem encostar uma na outra;
    /// poucas ficam no meio do anel.
    #[test]
    fn many_options_move_outwards() {
        let base = |outer: f32| (HOLE + outer - PADDING) / 2. + 4.;
        for (count, show_labels) in [(4, true), (6, true), (8, false)] {
            assert_eq!(
                geometry(128., count, show_labels).middle,
                base(128.),
                "{count}"
            );
        }
        for outer in [128., 180.] {
            for show_labels in [true, false] {
                let height = if show_labels { NAMED.1 } else { DRAWING.1 };
                for count in 1..=16 {
                    let geometry = geometry(outer, count, show_labels);
                    let moved = geometry.middle > base(outer);
                    assert!(!moved || geometry.holds(height), "{outer}/{count}: saiu");
                    if count == 12 && (show_labels || outer == 128.) {
                        assert!(geometry.middle >= base(outer) + 10., "{geometry:?}");
                    }
                    if !moved || count > 12 {
                        continue;
                    }
                    // O que se vê de cada uma: o ícone e, embaixo, o nome.
                    let width = geometry.content_width();
                    let ink: &[(f32, f32, f32)] = if show_labels {
                        &[(-10., 20., 20.), (12., width, 16.)]
                    } else {
                        &[(0., 24., 24.)]
                    };
                    for ix in 0..count {
                        let (a, b) = (geometry.center_of(ix), geometry.center_of(ix + 1));
                        for (ay, aw, ah) in ink {
                            for (by, bw, bh) in ink {
                                let across = (a.0 - b.0).abs() - (aw + bw) / 2.;
                                let down = (a.1 + ay - b.1 - by).abs() - (ah + bh) / 2.;
                                assert!(
                                    across.max(down) >= 0.,
                                    "{outer}/{count}/{ix}: encostam {across} {down}"
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    /// Com qualquer medida, cada fatia fica no anel e do lado dela.
    #[test]
    fn a_slice_survives_any_measure() {
        let wild = [0., 3., 30., 1e9, -5., f32::NAN];
        for count in [1, 2, 3, 12, 16, 40] {
            for hole in [0., 36., 72., 1e9] {
                for gap in wild {
                    for corner_radius in wild {
                        for inset in [4., 0., 1e9] {
                            let style = RadialMenuStyle {
                                gap,
                                corner_radius,
                                inset,
                                hub_gap: gap,
                                border_width: gap,
                                start_angle: 15.,
                                ..Default::default()
                            };
                            let geometry = shaped(150., count, false, hole, style);
                            let what = format!("{style:?} {geometry:?}");
                            assert!(geometry.remove > 0. && geometry.remove < geometry.hub);
                            assert!(geometry.hub <= geometry.hole, "{what}");
                            for ix in 0..count {
                                for line in [0., geometry.border / 2.] {
                                    for (x, y) in geometry.outline(ix, line) {
                                        let away = x.hypot(y);
                                        let (near, far) = (geometry.hole, geometry.outer);
                                        assert!(
                                            away >= near - 0.1 && away <= far + 0.1,
                                            "{away} {what}"
                                        );
                                        let at = point(px(x * 1.001), px(y * 1.001));
                                        let turn = (x.atan2(-y) - geometry.angle_of(ix) + TAU / 2.)
                                            .rem_euclid(TAU)
                                            - TAU / 2.;
                                        assert!(
                                            turn.abs() <= geometry.step() / 2. + 0.01,
                                            "{at:?} {what}"
                                        );
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    /// Os vãos e os recuos saem como pedidos quando cabem.
    #[test]
    fn the_measures_are_the_ones_asked_for() {
        let style = RadialMenuStyle {
            gap: 10.,
            hub_gap: 8.,
            inset: 0.,
            corner_radius: 12.,
            border_width: 2.,
            ..Default::default()
        };
        let geometry = shaped(150., 12, false, 72., style);
        assert_eq!((geometry.hub, geometry.half_gap), (64., 5.));
        assert_eq!((geometry.corner, geometry.border), (12., 2.));
        let reach = |ix: usize| {
            let points = geometry.outline(ix, 0.);
            points.iter().map(|(x, y)| x.hypot(*y)).fold(0., f32::max)
        };
        assert!((reach(0) - 150.).abs() < 0.1);
        // Entre a lateral de uma fatia e a da vizinha, 10 px.
        let across = |ix: usize, side: f32| {
            let (sin, cos) = ((ix as f32 + side) * geometry.step()).sin_cos();
            geometry
                .outline(ix, 0.)
                .iter()
                .map(|(x, y)| (x * cos + y * sin) * -side.signum())
                .fold(f32::INFINITY, f32::min)
        };
        assert!((across(0, 0.5) + across(1, -0.5) - 10.).abs() < 0.2);
    }

    /// Sem nada pedido, as medidas são as de sempre.
    #[test]
    fn the_default_wheel_keeps_its_measures() {
        for (view, outer) in [(2000., 128.), (200., 95.), (100., 60.)] {
            let request = Request {
                size: SIZE,
                hole: HOLE,
                show_labels: true,
                style: RadialMenuStyle::default(),
            };
            let geometry = Geometry::new(request, 6, crate::kit::size(px(view), px(900.)));
            assert_eq!(geometry.outer, outer);
            assert_eq!(
                (geometry.hole, geometry.hub, geometry.remove),
                (36., 32., 20.)
            );
            assert_eq!((geometry.half_gap, geometry.corner), (2., 6.));
            assert_eq!(
                (geometry.border, geometry.inset, geometry.margin),
                (1., 4., 5.)
            );
        }
    }

    #[test]
    fn the_entrance_can_change_or_go_away() {
        let slow = Duration::from_millis(400);
        assert_eq!(entrance(slow, false).map(|it| it.duration), Some(slow));
        assert!(entrance(slow, true).is_none(), "movimento reduzido");
        assert!(entrance(Duration::ZERO, false).is_none());
        assert_eq!(RadialMenuStyle::default().enter, TRANSITION);
    }

    #[test]
    fn the_remove_button_keeps_what_the_app_asks() {
        let menu = RadialMenu::new("wheel", div());
        assert!(menu.remove.icon == IconName::Trash);
        assert!(menu.remove.variant == ButtonVariant::DestructiveOutline);
        let menu = menu
            .remove_icon(IconName::Trash2)
            .remove_variant(ButtonVariant::Ghost);
        assert!(menu.remove.icon == IconName::Trash2);
        assert!(menu.remove.variant == ButtonVariant::Ghost);
    }

    #[test]
    fn the_colors_are_the_ones_asked_for() {
        let theme = Theme::dark();
        let shape = geometry(128., 6, true);
        let look = |style: RadialMenuStyle, translucent| {
            Look::new(
                &style,
                &style.theme.unwrap_or(theme),
                shape,
                (true, translucent),
            )
        };
        let base = FloatingPaint::new(&theme);
        let plain = look(RadialMenuStyle::default(), false);
        assert_eq!((plain.slices.fill, plain.hub.fill), (base.fill, base.fill));
        assert_eq!(
            (plain.slices.border, plain.highlight),
            (base.border, theme.accent)
        );
        assert_eq!(plain.blur, 0.);
        let glass = look(RadialMenuStyle::default(), true);
        assert_eq!(glass.slices.fill, with_alpha(base.fill, 0.66));
        assert_eq!(glass.blur, 8.);
        let light = look(
            RadialMenuStyle {
                theme: Some(Theme::light()),
                ..Default::default()
            },
            false,
        );
        assert_eq!(light.slices.fill, FloatingPaint::new(&Theme::light()).fill);
        let (red, green, blue, gray) = (
            theme.destructive,
            theme.success,
            theme.info,
            theme.foreground,
        );
        let own = look(
            RadialMenuStyle {
                background: Some(red),
                hub_background: Some(green),
                highlight: Some(blue),
                border: Some(gray),
                opacity: 0.5,
                blur: 20.,
                ..Default::default()
            },
            true,
        );
        assert_eq!(own.slices.fill, with_alpha(red, 0.5));
        assert_eq!(own.hub.fill, with_alpha(green, 0.5));
        assert_eq!((own.highlight, own.slices.border), (blue, gray));
        assert_eq!((own.hub.border, own.blur), (gray, 20.));
    }

    /// Cada fatia fica no anel, do lado dela, com o vão até a vizinha.
    #[test]
    fn a_slice_stays_in_its_place() {
        for count in 1..=30 {
            let geometry = geometry(128., count, true);
            for ix in 0..count {
                for inset in [0., 0.5] {
                    let points = geometry.outline(ix, inset);
                    let (sin, cos) = (ix as f32 * geometry.step()).sin_cos();
                    for (x, y) in &points {
                        let away = x.hypot(*y);
                        assert!(x.is_finite() && y.is_finite());
                        assert!((HOLE - 0.1..=124.1).contains(&away), "{count}/{ix}: {away}");
                        let turn = x.atan2(-y);
                        let from = (turn - ix as f32 * geometry.step() + TAU / 2.).rem_euclid(TAU)
                            - TAU / 2.;
                        let side = (geometry.step() / 2. - from.abs()).min(TAU / 4.);
                        assert!(away * side.sin() >= GAP / 2. - 0.1, "{count}/{ix}: vão");
                        // O espelho do ponto também é da fatia: ela é simétrica.
                        let along = x * sin - y * cos;
                        let across = x * cos + y * sin;
                        let (mx, my) = (along * sin - across * cos, -along * cos - across * sin);
                        let mirrored = points.iter().any(|(a, b)| (a - mx).hypot(b - my) < 0.1);
                        assert!(mirrored, "{count}/{ix}: torta");
                    }
                }
            }
        }
    }
}
