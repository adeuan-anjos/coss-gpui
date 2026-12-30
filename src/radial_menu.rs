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

use std::cell::Cell;
use std::f32::consts::TAU;
use std::rc::Rc;

use crate::base_popup::Popover as BasePopover;
use crate::button::{Button, ButtonSize, ButtonVariant};
use crate::icon::{Icon, IconName};
use crate::kit::{
    AccessibleAction, Animation, AnimationExt as _, AnyElement, App, Bounds, ClickEvent, Context,
    DispatchPhase, ElementId, Entity, FocusHandle, FontWeight, Hsla, InteractiveElement as _,
    IntoElement, KeyBinding, MouseButton, MouseMoveEvent, MouseUpEvent, ParentElement as _,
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
    TRANSITION, ease, floating_surface, paint_floating_shape, translucent_blur, translucent_surface,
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
/// Raio do vão do meio: dentro dele nenhuma opção é apontada.
const HOLE: f32 = 36.;
/// Raio do miolo da roda em fatias: o mesmo vão que há entre elas.
const HUB: f32 = HOLE - 2. * HALF_GAP;
/// Da borda da roda à opção destacada (o `p-1` do Menu).
const PADDING: f32 = 4.;
/// Metade do vão entre duas opções.
const HALF_GAP: f32 = 2.;
/// O ponteiro precisa andar isto, e sair da parte em que apertou, para que
/// soltar o botão escolha.
const TRAVEL: f32 = 8.;
/// `data-disabled:opacity-64` do Menu.
const DISABLED_OPACITY: f32 = 0.64;
/// `[&>svg]:opacity-80` do Menu.
const ICON_OPACITY: f32 = 0.8;

pub(crate) type Handler = Rc<dyn Fn(&mut Window, &mut App)>;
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

#[derive(Clone, Copy)]
struct Geometry {
    /// Raio da roda.
    outer: f32,
    count: usize,
}

impl Geometry {
    /// O centro da roda aberta em `at`, dentro da janela.
    fn fit(self, at: Point<Pixels>, viewport: Size<Pixels>) -> Point<Pixels> {
        let edge = px(self.outer + COLLISION_PADDING);
        point(
            at.x.min(viewport.width - edge).max(edge),
            at.y.min(viewport.height - edge).max(edge),
        )
    }

    /// O ângulo de cada opção; a primeira fica em cima.
    fn step(self) -> f32 {
        TAU / self.count.max(1) as f32
    }

    /// O raio em que fica o meio de cada opção.
    fn middle(self) -> f32 {
        (HOLE + self.outer - PADDING) / 2. + 4.
    }

    /// A opção na direção `offset` a partir do centro; `None` no vão do meio.
    fn item_at(self, offset: Point<Pixels>) -> Option<usize> {
        let (x, y) = (f32::from(offset.x), f32::from(offset.y));
        if self.count == 0 || x.hypot(y) < HOLE {
            return None;
        }
        let turn = x.atan2(-y).rem_euclid(TAU);
        Some((turn / self.step()).round() as usize % self.count)
    }

    /// O meio da opção `ix`, a partir do centro da roda.
    fn center_of(self, ix: usize) -> (f32, f32) {
        let (sin, cos) = (ix as f32 * self.step()).sin_cos();
        (sin * self.middle(), -cos * self.middle())
    }

    /// A largura livre para o conteúdo de uma opção.
    fn content_width(self) -> f32 {
        let half = (self.step() / 2.).min(TAU / 4.);
        (2. * self.middle() * half.sin() - 2. * (HALF_GAP + PADDING)).clamp(8., 88.)
    }

    /// O contorno da opção `ix`: a fatia do anel com os cantos do item do Menu
    /// (`rounded-sm`) e o mesmo vão reto entre vizinhas.
    /// `inset` a encolhe por igual.
    fn outline(self, ix: usize, inset: f32) -> Vec<(f32, f32)> {
        let (inner, outer) = (HOLE + inset, self.outer - PADDING - inset);
        let gap = HALF_GAP + inset;
        let middle = ix as f32 * self.step();
        // Uma opção só ocupa a volta quase toda.
        let half = (self.step() / 2.).min(TAU / 2. - 0.001);
        // O raio do canto cede numa fatia estreita demais.
        let room = if half < TAU / 4. {
            let sin = half.sin();
            ((inner * sin - gap) / (1. - sin)).max(0.)
        } else {
            f32::INFINITY
        };
        let corner = (radius::SM - inset).min(room).min((outer - inner) / 2.);
        // O centro de cada canto fica a `corner` da lateral da fatia.
        let turn = |r: f32| ((gap + corner) / r).clamp(0., 1.).asin();
        let (far, near) = (outer - corner, inner + corner);
        let (far_angle, near_angle) = (half - turn(far), half - turn(near));
        let mut points = Vec::new();
        let mut arc = |center: (f32, f32), r: f32, from: f32, to: f32| {
            let steps = ((to - from).abs() / 0.05).ceil().max(2.) as usize;
            let steps = if r <= 16. { steps.min(8) } else { steps };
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
        if away <= ButtonSize::IconXl.metrics().height / 2. {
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
            self.left |= distance(position, from) >= TRAVEL
                && self.direction(position, geometry) != self.direction(from, geometry);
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

/// Como a roda é desenhada.
#[derive(Clone, Copy, Default)]
struct Look {
    separated: bool,
    translucent: bool,
}

/// A roda de opções em volta do ponteiro.
#[derive(IntoElement)]
pub struct RadialMenu {
    id: ElementId,
    trigger: AnyElement,
    items: Vec<RadialMenuItem>,
    size: f32,
    show_labels: bool,
    look: Look,
    button: MouseButton,
    accessibility_label: Option<SharedString>,
    remove_label: SharedString,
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
            show_labels: true,
            look: Look::default(),
            button: MouseButton::Left,
            accessibility_label: None,
            remove_label: "Remove".into(),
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
        self.remove_label = label.into();
        self
    }

    /// Diâmetro em px (padrão 256). Numa janela menor, a roda encolhe.
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// O nome embaixo de cada ícone (padrão: sim). Com muitas opções, só os
    /// ícones cabem; o meio mostra então o nome da opção apontada, se não
    /// tiver o botão de remover.
    pub fn show_labels(mut self, show: bool) -> Self {
        self.show_labels = show;
        self
    }

    /// Cada opção é uma fatia solta, com borda própria e um vão até a vizinha,
    /// no lugar de um disco só.
    pub fn separated(mut self, separated: bool) -> Self {
        self.look.separated = separated;
        self
    }

    /// O que está atrás aparece um pouco, desfocado.
    pub fn translucent(mut self, translucent: bool) -> Self {
        self.look.translucent = translucent;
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

/// Pinta as fatias soltas da roda `separated`.
fn slices(geometry: Geometry, look: Look, theme: Theme) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds: Bounds<Pixels>, _, window, _| {
            // O miolo, com o botão de remover ou o nome.
            let hub = |inset| place(circle(HUB - inset), bounds);
            paint_floating_shape(&theme, &[hub(0.)], &[hub(0.5)], look.translucent, window);
            for ix in 0..geometry.count {
                let at = |inset| place(geometry.outline(ix, inset), bounds);
                paint_floating_shape(&theme, &[at(0.)], &[at(0.5)], look.translucent, window);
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

/// Pinta a fatia da opção `ix`.
fn slice(geometry: Geometry, ix: usize, color: Hsla) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds: Bounds<Pixels>, _, window, _| {
            let points = place(geometry.outline(ix, 0.), bounds);
            let mut path = PathBuilder::fill();
            path.add_polygon(&points, true);
            if let Ok(path) = path.build() {
                window.paint_path(path, color);
            }
        },
    )
    .absolute()
    .size_full()
}

/// O que o conteúdo da roda recebe.
struct Content {
    id: ElementId,
    items: Vec<RadialMenuItem>,
    geometry: Geometry,
    show_labels: bool,
    look: Look,
    accessibility_label: Option<SharedString>,
    remove_label: SharedString,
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
        look,
        accessibility_label,
        remove_label,
        on_remove,
    } = content;
    let theme = *cx.theme();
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
        .filter(|_| !show_labels)
        .and_then(|ix| items.get(ix))
        .map(|item| item.label.clone());
    let outer = geometry.outer;
    let width = geometry.content_width();
    let choice = items.iter().any(|item| item.selected);
    // Numa roda cheia o ícone encolhe, para não encostar no vizinho.
    let icon_size: f32 = if show_labels { 20. } else { 24. };
    let icon_size = icon_size.min(width);

    let options = items.into_iter().enumerate().map(|(ix, item)| {
        let disabled = item.disabled;
        let is_lit = lit == Some(Zone::Item(ix));
        let (_, fg) = row_colors(&theme, is_lit, false);
        let (x, y) = geometry.center_of(ix);
        // A altura do anel: um desenho maior que o ícone não espreme o nome.
        let height = outer - PADDING - HOLE;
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
            .left(px(outer + x - width / 2.))
            .top(px(outer + y - height / 2.))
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
            .variant(ButtonVariant::DestructiveOutline)
            .size(ButtonSize::IconXl)
            .radius(f32::INFINITY)
            .icon(IconName::Trash)
            .accessibility_label(remove_label)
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
            .max_w(px(2. * HUB))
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

    let base = if look.separated {
        div()
            .relative()
            .flex()
            .text_color(row_colors(&theme, false, false).1)
            .when(look.translucent, |this| {
                this.child(
                    translucent_blur(outer - PADDING)
                        .absolute()
                        .inset(px(PADDING)),
                )
            })
            .child(slices(geometry, look, theme))
    } else if look.translucent {
        translucent_surface(&theme, outer)
    } else {
        floating_surface(&theme, outer)
    };
    base.id((id.clone(), "wheel"))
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
        .when_some(
            match lit {
                Some(Zone::Item(ix)) => Some(ix),
                _ => None,
            },
            |this, ix| this.child(slice(geometry, ix, theme.accent)),
        )
        .children(options)
        .child(middle)
        .children(crate::probe::here(
            || crate::probe::key(&id, "wheel"),
            "radial-wheel",
            crate::probe::square(),
            None,
        ))
        .with_animation(
            (id.clone(), "enter"),
            Animation::new(TRANSITION).with_easing(ease),
            |this, delta| this.opacity(delta),
        )
        .into_any_element()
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
        let room = f32::from(viewport.width.min(viewport.height)) - 2. * COLLISION_PADDING;
        let geometry = Geometry {
            // Menor que isto, o anel não teria lugar para as opções.
            outer: (self.size.min(room) / 2.).max(HOLE + 24.).floor(),
            count: self.items.len(),
        };
        let button = self.button;
        let content = Content {
            id: self.id.clone(),
            items: self.items,
            geometry,
            show_labels: self.show_labels,
            look: self.look,
            accessibility_label: self.accessibility_label,
            remove_label: self.remove_label,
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
            .margin(px(COLLISION_PADDING))
            .on_position(move |position, _| center.set(Some(position.bounds.center())))
            .track_focus(&focus)
            .on_open_change(move |open, window, cx| {
                if let Some(wheel) = opened.upgrade() {
                    if !*open {
                        wheel.update(cx, |wheel, cx| wheel.reset(cx));
                    } else if wheel.read(cx).held.is_none() {
                        // Pelo teclado: no meio do gatilho, já com um destaque.
                        opened_point.at_center();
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
                        trigger_point.at_pointer(event.position);
                        trigger_wheel.update(cx, |wheel, _| {
                            wheel.held = Some(event.position);
                            wheel.actions = actions.clone();
                            // Até o primeiro quadro medir o centro de verdade.
                            wheel
                                .center
                                .set(Some(geometry.fit(event.position, viewport)));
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

    #[test]
    fn the_direction_picks_the_option() {
        for count in 1..=16 {
            let geometry = Geometry { outer: 128., count };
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
        let empty = Geometry {
            outer: 128.,
            count: 0,
        };
        assert_eq!(empty.item_at(offset(0., 90.)), None);
    }

    /// Cada fatia fica no anel, do lado dela, com o vão até a vizinha.
    #[test]
    fn a_slice_stays_in_its_place() {
        for count in 1..=30 {
            let geometry = Geometry { outer: 128., count };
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
                        assert!(away * side.sin() >= HALF_GAP - 0.1, "{count}/{ix}: vão");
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
