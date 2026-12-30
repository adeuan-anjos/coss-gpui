//! StatusSpinner: o giro que vira ✓ (ou ✕) quando o trabalho termina.
//! **Não existe no coss ui** (extensão, ver [`super`]).
//!
//! O desenho é o dos ícones da Lucide que o coss usa, na mesma caixa de
//! 24 × 24: o `loader-circle` do [`crate::Spinner`], o `circle-check` e o
//! `circle-x`. A troca é contínua: o arco continua girando enquanto se fecha
//! num círculo, e só então o ✓ é traçado. Por isso é pintado como caminho e
//! não como três SVGs que se substituem.

use std::time::{Duration, Instant};

use crate::icon::{Icon, IconName};
use crate::kit::{
    App, Bounds, ElementId, Hsla, InteractiveElement as _, IntoElement, LineCap, LineJoin,
    ParentElement as _, PathBuilder, PathStyle, Pixels, Point, RenderOnce, Role, SharedString,
    StatefulInteractiveElement as _, StrokeOptions, Styled as _, Transformation, Window, canvas,
    div, point, px, radians,
};
use crate::style::ease;
use crate::theme::ActiveTheme;

use super::AgentStatus;

/// O lado da caixa dos ícones da Lucide.
const VIEW: f32 = 24.;
/// Uma volta por segundo, como o `animate-spin`.
const TURN: Duration = Duration::from_secs(1);
/// O arco do `loader-circle`: de 0° a −72°, no sentido do relógio.
const ARC: f32 = 0.8;
/// O arco se fecha no círculo.
const CLOSE: Duration = Duration::from_millis(280);
/// O ✓ começa um pouco antes de o círculo fechar.
const MARK_DELAY: Duration = Duration::from_millis(180);
const MARK: Duration = Duration::from_millis(240);

type Stroke = &'static [(f32, f32)];

/// `m9 12 2 2 4-4`.
const CHECK: &[Stroke] = &[&[(9., 12.), (11., 14.), (15., 10.)]];
/// `m15 9-6 6` e `m9 9 6 6`.
const CROSS: &[Stroke] = &[&[(15., 9.), (9., 15.)], &[(9., 9.), (15., 15.)]];

/// O indicador de um passo do agente.
#[derive(IntoElement)]
pub struct StatusSpinner {
    id: ElementId,
    status: AgentStatus,
    size: f32,
    color: Option<Hsla>,
    toned: bool,
    label: Option<SharedString>,
    was_running: bool,
}

impl StatusSpinner {
    pub fn new(id: impl Into<ElementId>, status: AgentStatus) -> Self {
        Self {
            id: id.into(),
            status,
            size: crate::icon::DEFAULT_SIZE,
            color: None,
            toned: true,
            label: None,
            was_running: false,
        }
    }

    /// Entra no lugar de outra coisa que girava: nasce girando e já termina, em
    /// vez de aparecer pronto.
    pub(super) fn was_running(mut self) -> Self {
        self.was_running = true;
        self
    }

    /// O lado, em px (padrão: 16).
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// A cor de quando gira (padrão: a do texto em volta).
    pub fn color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }

    /// Termina em verde ou vermelho (padrão). Desligado, fica na cor de antes:
    /// numa lista de passos, o que deu certo não precisa chamar atenção.
    pub fn toned(mut self, toned: bool) -> Self {
        self.toned = toned;
        self
    }

    /// O nome lido pelo leitor de tela. Sem ele, o desenho é decorativo: o
    /// texto ao lado já diz o estado.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
}

#[derive(Clone, Copy)]
struct State {
    status: AgentStatus,
    /// O desenho e a cor de que a troca partiu, e quando (`None`: já nasceu
    /// assim, sem animar).
    from: Option<(Pose, Hsla, Instant)>,
    /// O estado de antes, para a marca dele sair de cena.
    before: AgentStatus,
}

impl State {
    /// O desenho e a cor em `now`, e se a troca ainda anda. `end`: a cor do
    /// estado de agora.
    fn at(&self, now: Instant, end: Hsla) -> (Pose, Hsla, bool) {
        match self.from {
            Some((pose, color, at)) => {
                let elapsed = now.saturating_duration_since(at);
                let (pose, moving) = Pose::between(pose, self.status, elapsed);
                let t = ease((elapsed.as_secs_f32() / CLOSE.as_secs_f32()).min(1.));
                (pose, super::mix(color, end, t), moving)
            }
            None => (Pose::resting(self.status), end, false),
        }
    }
}

/// O que se pinta num quadro.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Pose {
    /// Quanto do círculo aparece (0 a 1).
    arc: f32,
    /// Raio na caixa de 24.
    radius: f32,
    /// Quanto do ✓ ou ✕ já foi traçado (0 a 1).
    mark: f32,
    /// Quanto resta da marca do estado anterior.
    old_mark: f32,
}

impl Pose {
    fn resting(status: AgentStatus) -> Self {
        let (arc, radius, mark) = match status {
            AgentStatus::Pending => (1., 10., 0.),
            AgentStatus::Running => (ARC, 9., 0.),
            AgentStatus::Complete | AgentStatus::Error => (1., 10., 1.),
        };
        Self {
            arc,
            radius,
            mark,
            old_mark: 0.,
        }
    }

    /// O desenho `elapsed` depois de sair de `from`, esteja ele onde estiver (o
    /// estado pode mudar no meio de outra troca), e se ainda anda.
    fn between(from: Self, to: AgentStatus, elapsed: Duration) -> (Self, bool) {
        let target = Self::resting(to);
        let ratio = |elapsed: Duration, total: Duration| {
            (elapsed.as_secs_f32() / total.as_secs_f32()).min(1.)
        };
        let t = ease(ratio(elapsed, CLOSE));
        let lerp = |a: f32, b: f32| a + (b - a) * t;
        let marked = target.mark > 0.;
        let pose = Self {
            arc: lerp(from.arc, target.arc),
            radius: lerp(from.radius, target.radius),
            mark: if marked {
                ease(ratio(elapsed.saturating_sub(MARK_DELAY), MARK))
            } else {
                0.
            },
            // Recolhe pelo caminho em que foi traçada, antes de a nova começar.
            old_mark: from.mark * (1. - ease(ratio(elapsed, MARK_DELAY))),
        };
        let end = if marked { MARK_DELAY + MARK } else { CLOSE };
        (pose, elapsed < end)
    }
}

/// Traço arredondado de `width` px pelos pontos dados.
fn stroke(points: &[Point<Pixels>], width: Pixels, color: Hsla, window: &mut Window) {
    if points.len() < 2 {
        return;
    }
    let mut path = PathBuilder::stroke(width).with_style(PathStyle::Stroke(StrokeOptions {
        line_width: width.into(),
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        ..Default::default()
    }));
    path.move_to(points[0]);
    for point in &points[1..] {
        path.line_to(*point);
    }
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

/// Um arco de `sweep` voltas a partir de `start` voltas (0 é a direita, no
/// sentido do relógio). Com uma volta inteira, um círculo. Também o anel do
/// [`super::ContextUsage`].
pub(super) fn paint_arc(
    center: Point<Pixels>,
    radius: Pixels,
    start: f32,
    sweep: f32,
    width: Pixels,
    color: Hsla,
    window: &mut Window,
) {
    if sweep <= 0. {
        return;
    }
    // Cordas que se afastam do círculo menos de 1/16 de pixel.
    let around = (f32::from(radius) * window.scale_factor()).max(1.);
    let turn_steps = std::f32::consts::PI / (1. - 1. / (16. * around)).acos();
    let steps = (sweep * turn_steps).ceil().max(2.) as usize;
    let points: Vec<_> = (0..=steps)
        .map(|ix| {
            let turn = start + sweep.min(1.) * ix as f32 / steps as f32;
            let (sin, cos) = (turn * std::f32::consts::TAU).sin_cos();
            center + point(radius * cos, radius * sin)
        })
        .collect();
    stroke(&points, width, color, window);
}

/// O começo de uma linha quebrada, até `t` (0 a 1) do comprimento.
fn trim(line: &[(f32, f32)], t: f32) -> Vec<(f32, f32)> {
    let length = |a: (f32, f32), b: (f32, f32)| (b.0 - a.0).hypot(b.1 - a.1);
    let total: f32 = line.windows(2).map(|w| length(w[0], w[1])).sum();
    let mut left = total * t.clamp(0., 1.);
    let mut out = vec![line[0]];
    for w in line.windows(2) {
        let len = length(w[0], w[1]);
        if left >= len {
            out.push(w[1]);
            left -= len;
            continue;
        }
        if left > 0. {
            let k = left / len;
            out.push((
                w[0].0 + (w[1].0 - w[0].0) * k,
                w[0].1 + (w[1].1 - w[0].1) * k,
            ));
        }
        break;
    }
    out
}

/// Fora da troca, o ícone pronto da Lucide: o mesmo desenho, uma imagem já na
/// placa de vídeo. Traçar o caminho a cada quadro custava 23 µs por peça, e uma
/// lista de passos tem dezenas.
fn resting(status: AgentStatus, size: f32, color: Hsla, turn: f32) -> Icon {
    let icon = Icon::new(match status {
        AgentStatus::Pending => IconName::Circle,
        AgentStatus::Running => IconName::LoaderCircle,
        AgentStatus::Complete => IconName::CircleCheck,
        AgentStatus::Error => IconName::CircleX,
    })
    .size(size)
    .color(color);
    if turn == 0. {
        return icon;
    }
    icon.with_transformation(Transformation::rotate(radians(
        turn * std::f32::consts::TAU,
    )))
}

fn paint(
    bounds: Bounds<Pixels>,
    pose: Pose,
    turn: f32,
    (before, status): (AgentStatus, AgentStatus),
    color: Hsla,
    window: &mut Window,
) {
    let unit = bounds.size.width / VIEW;
    let width = unit * 2.;
    paint_arc(
        bounds.center(),
        unit * pose.radius,
        turn,
        pose.arc,
        width,
        color,
        window,
    );
    for (status, mark) in [(before, pose.old_mark), (status, pose.mark)] {
        if mark <= 0. {
            continue;
        }
        let strokes = if status == AgentStatus::Error {
            CROSS
        } else {
            CHECK
        };
        // Os traços saem um depois do outro, cada um na sua parte do tempo.
        let share = 1. / strokes.len() as f32;
        for (ix, line) in strokes.iter().enumerate() {
            let t = ((mark - share * ix as f32) / share).clamp(0., 1.);
            if t > 0. {
                let points: Vec<_> = trim(line, t)
                    .into_iter()
                    .map(|(x, y)| bounds.origin + point(unit * x, unit * y))
                    .collect();
                stroke(&points, width, color, window);
            }
        }
    }
}

impl RenderOnce for StatusSpinner {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let status = self.status;
        let now = super::motion::frame_now(window, cx);
        let base = self.color.unwrap_or_else(|| window.text_style().color);
        let tone = |status| match status {
            AgentStatus::Complete if self.toned => theme.success,
            AgentStatus::Error if self.toned => theme.destructive,
            _ => base,
        };
        let running = Pose::resting(AgentStatus::Running);
        let state = window.use_keyed_state((self.id.clone(), "status"), cx, |_, _| State {
            status,
            from: (self.was_running && status != AgentStatus::Running)
                .then_some((running, base, now)),
            before: AgentStatus::Running,
        });
        let reduce = cx.reduce_motion();
        let (pose, color, moving, before) = state.update(cx, |state, _| {
            if state.status != status {
                let (pose, color, _) = state.at(now, tone(state.status));
                state.from = Some((pose, color, now));
                state.before = std::mem::replace(&mut state.status, status);
            }
            if reduce {
                state.from = None;
            }
            let (pose, color, moving) = state.at(now, tone(status));
            if !moving {
                state.from = None;
            }
            (pose, color, moving, state.before)
        });
        // Gira também enquanto se fecha: parar antes daria um tranco.
        let spinning = status == AgentStatus::Running || (moving && pose.arc < 1.);
        let turn = if spinning {
            super::loop_phase(TURN, window, cx).unwrap_or(0.)
        } else {
            0.
        };
        if moving {
            window.request_animation_frame();
        }

        let key = self.id.clone();
        div()
            .id(self.id)
            .relative()
            .flex_none()
            .size(px(self.size))
            .children(crate::probe::here(
                || crate::probe::key(&key, "status"),
                "agent-status",
                crate::probe::square(),
                Some(match status {
                    AgentStatus::Pending => 0.,
                    AgentStatus::Running => 1.,
                    AgentStatus::Complete => 2.,
                    AgentStatus::Error => 3.,
                }),
            ))
            .child(if moving {
                canvas(
                    |_, _, _| {},
                    move |bounds, _, window, _| {
                        paint(bounds, pose, turn, (before, status), color, window)
                    },
                )
                .size_full()
                .into_any_element()
            } else {
                resting(status, self.size, color, turn).into_any_element()
            })
            .map_label(self.label)
    }
}

/// O nome acessível, só quando há um.
trait MapLabel {
    fn map_label(self, label: Option<SharedString>) -> Self;
}

impl MapLabel for crate::kit::Stateful<crate::kit::Div> {
    fn map_label(self, label: Option<SharedString>) -> Self {
        match label {
            Some(label) => self.role(Role::Status).aria_label(label),
            None => self,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_arc_closes_before_the_mark_ends() {
        use AgentStatus::*;
        let running = Pose::resting(Running);
        let at = |ms| Pose::between(running, Complete, Duration::from_millis(ms));
        assert_eq!(at(0).0.arc, ARC);
        assert_eq!(at(0).0.mark, 0.);
        assert!(at(100).0.arc > ARC && at(100).0.mark == 0.);
        assert_eq!(at(300).0.arc, 1.);
        assert!(at(300).0.mark < 1. && at(300).1);
        assert_eq!(at(420), (Pose::resting(Complete), false));
        // Mudar de ideia no meio parte do desenho que está na tela.
        let half = at(140).0;
        assert_eq!(Pose::between(half, Running, Duration::ZERO).0.arc, half.arc);
        // De ✓ para ✕: o ✓ ainda está lá no primeiro quadro, e sai antes do ✕.
        let swap = |ms| Pose::between(Pose::resting(Complete), Error, Duration::from_millis(ms)).0;
        assert_eq!((swap(0).old_mark, swap(0).mark), (1., 0.));
        assert!(swap(90).old_mark > 0. && swap(90).mark == 0.);
        assert_eq!((swap(420).old_mark, swap(420).mark), (0., 1.));
    }

    #[test]
    fn trim_follows_the_length() {
        assert_eq!(trim(CHECK[0], 1.).len(), 3);
        assert_eq!(trim(CHECK[0], 0.), vec![(9., 12.)]);
        let half = trim(&[(0., 0.), (10., 0.)], 0.5);
        assert_eq!(half.last(), Some(&(5., 0.)));
    }
}
