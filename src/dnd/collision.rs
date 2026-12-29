//! Qual alvo está sob o arraste — port de `packages/collision` e
//! `packages/geometry` do dnd kit (MIT, Claudéric Demers).

use std::rc::Rc;

use crate::kit::{Bounds, Pixels, Point, point, px};

/// `CollisionPriority`: entre alvos atingidos do mesmo jeito, vale o de maior
/// prioridade. Um contêiner fica com `Low` para os itens dele virem antes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum CollisionPriority {
    Lowest,
    Low,
    Normal,
    High,
    Highest,
}

/// `CollisionType`, do mais fraco para o mais forte.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum CollisionKind {
    Collision,
    ShapeIntersection,
    PointerIntersection,
}

/// Um alvo atingido. Vale o de maior prioridade; no empate, o tipo mais forte
/// e, depois, o maior valor.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Collision {
    pub priority: CollisionPriority,
    pub kind: CollisionKind,
    pub value: f32,
}

impl Collision {
    pub fn new(kind: CollisionKind, value: f32) -> Self {
        Self {
            priority: if kind == CollisionKind::PointerIntersection {
                CollisionPriority::High
            } else {
                CollisionPriority::Normal
            },
            kind,
            value,
        }
    }

    /// `sortCollisions`: se este vem antes do outro.
    pub(crate) fn beats(&self, other: &Self) -> bool {
        self.priority
            .cmp(&other.priority)
            .then(self.kind.cmp(&other.kind))
            .then(self.value.total_cmp(&other.value))
            .is_gt()
    }
}

/// Para onde o ponteiro andou por último (`position.direction`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

/// O que um detector recebe.
#[derive(Clone, Copy, Debug)]
pub struct CollisionInput {
    pub pointer: Point<Pixels>,
    /// A caixa do que está sendo arrastado, onde ele está agora.
    pub shape: Bounds<Pixels>,
    pub direction: Option<Direction>,
    /// A caixa inteira do alvo.
    pub target: Bounds<Pixels>,
    /// A parte dele que se vê (recortada pelas rolagens em volta).
    pub visible: Bounds<Pixels>,
}

type Custom = Rc<dyn Fn(&CollisionInput) -> Option<Collision>>;
type CustomModifier = Rc<dyn Fn(&ModifierInput) -> Point<Pixels>>;

/// Como um alvo é atingido (`collisionDetector`).
#[derive(Clone, Default)]
pub enum CollisionDetector {
    /// Sob o ponteiro (o menor ganha); sem nenhum, o que a caixa arrastada
    /// cobre, mais perto do ponteiro.
    #[default]
    Default,
    /// Sob o ponteiro.
    PointerIntersection,
    /// Coberto pela caixa arrastada.
    ShapeIntersection,
    /// Como o `Default` e, sem nenhum, o de centro mais perto.
    ClosestCenter,
    /// O de cantos mais perto dos da caixa arrastada.
    ClosestCorners,
    /// O de centro mais perto do ponteiro.
    PointerDistance,
    /// Só os que ficam para o lado em que o ponteiro anda.
    DirectionBiased,
    Custom(Custom),
}

fn xy(p: Point<Pixels>) -> (f32, f32) {
    (f32::from(p.x), f32::from(p.y))
}

pub(crate) fn distance(a: Point<Pixels>, b: Point<Pixels>) -> f32 {
    let ((ax, ay), (bx, by)) = (xy(a), xy(b));
    (ax - bx).hypot(ay - by)
}

fn inverse(distance: f32) -> f32 {
    1. / distance.max(1e-6)
}

fn pointer_intersection(input: &CollisionInput, rank_by_area: bool) -> Option<Collision> {
    input.visible.contains(&input.pointer).then(|| {
        let value = if rank_by_area {
            let size = input.target.size;
            1. / (1. + f32::from(size.width) * f32::from(size.height))
        } else {
            inverse(distance(input.target.center(), input.pointer))
        };
        Collision::new(CollisionKind::PointerIntersection, value)
    })
}

fn shape_intersection(input: &CollisionInput) -> Option<Collision> {
    let cover = input.shape.intersect(&input.visible);
    if cover.size.width <= px(0.) || cover.size.height <= px(0.) {
        return None;
    }
    let (t, p) = (input.target, input.pointer);
    let near = point(
        p.x.max(t.left()).min(t.right()),
        p.y.max(t.top()).min(t.bottom()),
    );
    Some(Collision::new(
        CollisionKind::ShapeIntersection,
        1. / (1. + distance(near, p)),
    ))
}

/// A distância média entre os cantos correspondentes.
pub(crate) fn corners(shape: Bounds<Pixels>, target: Bounds<Pixels>) -> f32 {
    let pairs = [
        (shape.origin, target.origin),
        (shape.top_right(), target.top_right()),
        (shape.bottom_left(), target.bottom_left()),
        (shape.bottom_right(), target.bottom_right()),
    ];
    pairs.iter().map(|(a, b)| distance(*a, *b)).sum::<f32>() / 4.
}

impl CollisionDetector {
    pub fn custom(detect: impl Fn(&CollisionInput) -> Option<Collision> + 'static) -> Self {
        Self::Custom(Rc::new(detect))
    }

    pub fn detect(&self, input: &CollisionInput) -> Option<Collision> {
        let plain =
            |distance: f32| Some(Collision::new(CollisionKind::Collision, inverse(distance)));
        match self {
            Self::Default => {
                pointer_intersection(input, true).or_else(|| shape_intersection(input))
            }
            Self::PointerIntersection => pointer_intersection(input, false),
            Self::ShapeIntersection => shape_intersection(input),
            Self::ClosestCenter => pointer_intersection(input, true)
                .or_else(|| shape_intersection(input))
                .or_else(|| plain(distance(input.target.center(), input.shape.center()))),
            Self::ClosestCorners => plain(corners(input.shape, input.target)),
            Self::PointerDistance => plain(distance(input.target.center(), input.pointer)),
            Self::DirectionBiased => {
                let Some(direction) = input.direction else {
                    return Self::Default.detect(input);
                };
                let (t, c) = (input.target, input.shape.center());
                let ahead = match direction {
                    Direction::Down => t.bottom() >= c.y,
                    Direction::Up => t.top() <= c.y,
                    Direction::Left => t.left() <= c.x,
                    Direction::Right => t.right() >= c.x,
                };
                if ahead {
                    plain(distance(t.center(), c))
                } else {
                    None
                }
            }
            Self::Custom(detect) => detect(input),
        }
    }
}

/// O que um [`Modifier`] recebe.
#[derive(Clone, Copy, Debug)]
pub struct ModifierInput {
    /// Quanto o arraste andou até aqui, já com os modificadores anteriores.
    pub transform: Point<Pixels>,
    /// A caixa do item no começo do arraste.
    pub initial: Bounds<Pixels>,
    pub window: Bounds<Pixels>,
    /// A caixa da [`DndArea`](super::DndArea).
    pub area: Bounds<Pixels>,
}

/// Muda por onde o item arrastado pode andar (`modifiers`).
#[derive(Clone)]
pub enum Modifier {
    /// Só na vertical (`RestrictToVerticalAxis`).
    VerticalAxis,
    /// Só na horizontal (`RestrictToHorizontalAxis`).
    HorizontalAxis,
    /// Em passos deste tamanho (`SnapModifier`).
    Snap(Point<Pixels>),
    /// Sem sair da janela (`RestrictToWindow`).
    Window,
    /// Sem sair da [`DndArea`](super::DndArea).
    Area,
    /// Sem sair desta caixa, em coordenadas da janela (`RestrictToElement`).
    Bounds(Bounds<Pixels>),
    Custom(CustomModifier),
}

/// `restrictShapeToBoundingRectangle`.
fn restrict(
    initial: Bounds<Pixels>,
    mut t: Point<Pixels>,
    within: Bounds<Pixels>,
) -> Point<Pixels> {
    if initial.top() + t.y <= within.top() {
        t.y = within.top() - initial.top();
    } else if initial.bottom() + t.y >= within.bottom() {
        t.y = within.bottom() - initial.bottom();
    }
    if initial.left() + t.x <= within.left() {
        t.x = within.left() - initial.left();
    } else if initial.right() + t.x >= within.right() {
        t.x = within.right() - initial.right();
    }
    t
}

impl Modifier {
    pub fn custom(apply: impl Fn(&ModifierInput) -> Point<Pixels> + 'static) -> Self {
        Self::Custom(Rc::new(apply))
    }

    pub fn apply(&self, input: &ModifierInput) -> Point<Pixels> {
        let t = input.transform;
        match self {
            Self::VerticalAxis => point(px(0.), t.y),
            Self::HorizontalAxis => point(t.x, px(0.)),
            Self::Snap(step) => {
                let snap = |v: Pixels, step: Pixels| {
                    if step > px(0.) {
                        step * (v / step).ceil()
                    } else {
                        v
                    }
                };
                point(snap(t.x, step.x), snap(t.y, step.y))
            }
            Self::Window => restrict(input.initial, t, input.window),
            Self::Area => restrict(input.initial, t, input.area),
            Self::Bounds(within) => restrict(input.initial, t, *within),
            Self::Custom(apply) => apply(input),
        }
    }
}

/// Se, trocando de lugar com `target`, o item continuaria sob o ponteiro.
///
/// Não existe no dnd kit. Com caixas de tamanhos diferentes, trocar assim que
/// o ponteiro entra na vizinha maior a deixa ainda sob ele, e o próximo
/// movimento desfaz a troca: as duas ficam pulando. Aqui a troca espera o
/// ponteiro chegar aonde o item vai ficar.
pub(crate) fn settles(
    source: Bounds<Pixels>,
    target: Bounds<Pixels>,
    pointer: Point<Pixels>,
) -> bool {
    let (s, t) = (source.center(), target.center());
    let (dx, dy) = (t.x - s.x, t.y - s.y);
    if dy.abs() >= dx.abs() {
        if dy >= px(0.) {
            pointer.y >= target.bottom() - source.size.height
        } else {
            pointer.y <= target.top() + source.size.height
        }
    } else if dx >= px(0.) {
        pointer.x >= target.right() - source.size.width
    } else {
        pointer.x <= target.left() + source.size.width
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::size;

    fn rect(x: f32, y: f32, w: f32, h: f32) -> Bounds<Pixels> {
        Bounds::new(point(px(x), px(y)), size(px(w), px(h)))
    }

    fn input(pointer: (f32, f32), shape: Bounds<Pixels>, target: Bounds<Pixels>) -> CollisionInput {
        CollisionInput {
            pointer: point(px(pointer.0), px(pointer.1)),
            shape,
            direction: None,
            target,
            visible: target,
        }
    }

    #[test]
    fn the_smallest_target_under_the_pointer_wins() {
        let shape = rect(0., 0., 10., 10.);
        let outer = CollisionDetector::Default
            .detect(&input((50., 50.), shape, rect(0., 0., 100., 100.)))
            .unwrap();
        let inner = CollisionDetector::Default
            .detect(&input((50., 50.), shape, rect(40., 40., 20., 20.)))
            .unwrap();
        assert!(inner.beats(&outer));
        assert_eq!(inner.priority, CollisionPriority::High);
    }

    #[test]
    fn a_covered_target_loses_to_one_under_the_pointer() {
        let shape = rect(0., 0., 100., 20.);
        let covered = CollisionDetector::Default
            .detect(&input((90., 10.), shape, rect(0., 0., 20., 20.)))
            .unwrap();
        assert_eq!(covered.kind, CollisionKind::ShapeIntersection);
        assert!((covered.value - 1. / 71.).abs() < 1e-6);
        let under = CollisionDetector::Default
            .detect(&input((90., 10.), shape, rect(80., 0., 20., 20.)))
            .unwrap();
        assert!(under.beats(&covered));
    }

    #[test]
    fn a_target_scrolled_out_of_view_is_not_hit() {
        let target = rect(0., 0., 20., 20.);
        let hidden = CollisionInput {
            visible: rect(0., 0., 0., 0.),
            ..input((10., 10.), rect(0., 0., 20., 20.), target)
        };
        assert!(CollisionDetector::Default.detect(&hidden).is_none());
    }

    #[test]
    fn direction_leaves_out_what_is_behind() {
        let mut args = input((0., 0.), rect(0., 100., 10., 10.), rect(0., 0., 10., 10.));
        args.direction = Some(Direction::Down);
        assert!(CollisionDetector::DirectionBiased.detect(&args).is_none());
        args.direction = Some(Direction::Up);
        assert!(CollisionDetector::DirectionBiased.detect(&args).is_some());
    }

    #[test]
    fn modifiers_limit_the_path() {
        let input = ModifierInput {
            transform: point(px(33.), px(-50.)),
            initial: rect(10., 10., 20., 20.),
            window: rect(0., 0., 60., 60.),
            area: rect(0., 0., 40., 40.),
        };
        let at = |m: Modifier| xy(m.apply(&input));
        assert_eq!(at(Modifier::VerticalAxis), (0., -50.));
        assert_eq!(at(Modifier::HorizontalAxis), (33., 0.));
        assert_eq!(at(Modifier::Snap(point(px(20.), px(20.)))), (40., -40.));
        assert_eq!(at(Modifier::Window), (30., -10.));
        assert_eq!(at(Modifier::Area), (10., -10.));
    }

    #[test]
    fn a_taller_neighbour_waits_for_the_slot() {
        // Um item de 40 px acima de um de 200: só troca quando o ponteiro
        // chega aos últimos 40 px, onde ele vai ficar.
        let (source, target) = (rect(0., 0., 100., 40.), rect(0., 40., 100., 200.));
        assert!(!settles(source, target, point(px(50.), px(60.))));
        assert!(settles(source, target, point(px(50.), px(205.))));
    }
}
