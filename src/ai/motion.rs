//! O movimento da família: a hora do quadro, o seguidor que não dá tranco e a
//! altura que desliza. **Não existe no coss ui** (extensão, ver [`super`]).
//!
//! Três regras, cada uma medida (`tools/dev.ps1 bench-ai` e o passo `smooth`
//! dos roteiros):
//!
//! - **a hora é a do monitor** ([`Window::frame_time`]), não a de quando o
//!   quadro começou a ser montado: os quadros começam em momentos desiguais e
//!   aparecem em momentos iguais, e o movimento calculado pelo começo treme;
//! - **quem muda de alvo no meio não para** ([`Glide`]): uma transição que
//!   recomeça a cada linha nova sai do zero toda vez, e o texto anda aos
//!   soluços; o seguidor guarda a velocidade;
//! - **o que cresce não empurra de uma vez** ([`smooth_height`]): uma linha
//!   nova soma 22 px à altura, e tudo embaixo dela saltava 22 px num quadro.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::{Duration, Instant};

#[allow(unused_imports)] // só sem o recurso `gpui-anjos`
use crate::engine::prelude::*;
use crate::kit::{
    AnyElement, App, ElementId, InteractiveElement as _, IntoElement, ParentElement, RenderOnce,
    ScrollHandle, Styled as _, Task, Window, canvas, div, prelude::FluentBuilder as _, px,
};

/// A hora em que o quadro que se desenha aparece.
pub(super) fn frame_now(window: &Window, cx: &App) -> Instant {
    window.frame_time(cx)
}

/// A pressa do [`Glide`]: 99% do caminho em 0,3 s.
const OMEGA: f64 = 22.;

/// Um valor que segue outro sem dar tranco: uma mola no amortecimento crítico
/// (chega sem passar do ponto). A conta é a exata, então 60 e 1000 quadros por
/// segundo passam pelos mesmos lugares.
#[derive(Clone, Copy, Debug)]
pub(super) struct Glide {
    // `f64`: a altura de um log de dezenas de milhares de linhas não cabe num
    // `f32` com a sobra que a mola precisa para chegar, e ela nunca parava.
    at: f64,
    speed: f64,
    /// O alvo e a hora da última conta.
    target: f64,
    last: Instant,
}

impl Glide {
    pub(super) fn new(at: f32, now: Instant) -> Self {
        Self {
            at: at.into(),
            speed: 0.,
            target: at.into(),
            last: now,
        }
    }

    /// Anda até `now` na direção de `target`.
    pub(super) fn toward(&mut self, target: f32, now: Instant) -> f32 {
        // Parado, o tempo desde a última conta não é movimento.
        let dt = if self.moving() {
            now.saturating_duration_since(self.last).as_secs_f64()
        } else {
            0.
        };
        let target = f64::from(target);
        // O alvo passou para trás: o embalo na outra direção não vale mais.
        if target != self.target && (target - self.at) * self.speed < 0. {
            self.speed = 0.;
        }
        self.last = now;
        self.target = target;
        let away = self.at - target;
        let pull = self.speed + OMEGA * away;
        let decay = (-OMEGA * dt).exp();
        self.at = target + (away + pull * dt) * decay;
        self.speed = (self.speed - OMEGA * pull * dt) * decay;
        // Um alvo que recua no meio do caminho encontra a mola embalada: ela para
        // nele, em vez de passar e voltar.
        let crossed = away != 0. && (self.at - target) * away < 0.;
        if crossed || (self.at - target).abs() < 0.1 && self.speed.abs() < 4. {
            self.at = target;
            self.speed = 0.;
        }
        self.at as f32
    }

    /// Já passou de `target`.
    pub(super) fn is_past(&self, target: f32) -> bool {
        self.at > f64::from(target) + 0.5
    }

    /// Onde está agora.
    pub(super) fn value(&self) -> f32 {
        self.at as f32
    }

    pub(super) fn moving(&self) -> bool {
        self.at != self.target || self.speed != 0.
    }
}

/// Uma mola que passa um pouco do ponto e volta: o corpo do
/// [`super::AgentBot`]. A conta é a exata (oscilador amortecido), então o passo
/// do quadro não muda o caminho, e um alvo novo no meio guarda a velocidade.
#[derive(Clone, Copy, Debug)]
pub(super) struct Spring {
    pub(super) at: f64,
    speed: f64,
}

impl Spring {
    pub(super) fn new(at: f32) -> Self {
        Self {
            at: at.into(),
            speed: 0.,
        }
    }

    /// Anda um passo até `target`.
    pub(super) fn step(&mut self, target: f32, step: &SpringStep) -> f32 {
        let SpringStep {
            omega,
            zeta,
            wave,
            sin,
            cos,
            decay,
        } = *step;
        let target = f64::from(target);
        let away = self.at - target;
        self.at = target + decay * (away * cos + (self.speed + zeta * omega * away) / wave * sin);
        self.speed = decay
            * (self.speed * cos - (omega * omega * away + zeta * omega * self.speed) / wave * sin);
        self.at as f32
    }

    /// Já está em `target`, sem se mexer.
    pub(super) fn is_at(&self, target: f32) -> bool {
        (self.at - f64::from(target)).abs() < 1e-3 && self.speed.abs() < 1e-3
    }
}

/// O passo de `dt` segundos de uma mola: `omega` é a pressa, `zeta` (abaixo de 1)
/// o quanto ela segura o balanço. Serve para todas as que andam juntas.
#[derive(Clone, Copy, Debug)]
pub(super) struct SpringStep {
    omega: f64,
    zeta: f64,
    wave: f64,
    sin: f64,
    cos: f64,
    decay: f64,
}

impl SpringStep {
    pub(super) fn new(omega: f64, zeta: f64, dt: f64) -> Self {
        let wave = omega * (1. - zeta * zeta).sqrt();
        let (sin, cos) = (wave * dt).sin_cos();
        Self {
            omega,
            zeta,
            wave,
            sin,
            cos,
            decay: (-zeta * omega * dt).exp(),
        }
    }
}

/// O tempo desde `last`, em segundos, para uma mola. Depois de uma pausa (a janela
/// minimizada, uma peça que tinha parado) o alvo é novo, mas o tempo passado não é
/// movimento: inteiro, ele levaria a mola ao fim num quadro só.
pub(super) fn spring_time(last: &mut f64, now: f64) -> f64 {
    const PAUSE: f64 = 0.25;
    let dt = (now - *last).max(0.);
    *last = now;
    if dt > PAUSE { 0.05 } else { dt }
}

/// A altura de um conteúdo que cresce, guardada por quem o desenha.
#[derive(Default)]
pub(super) struct Height {
    glide: Option<Glide>,
    /// Largura e altura do conteúdo no último quadro.
    measured: Rc<Cell<Option<(f32, f32)>>>,
    width: f32,
    /// Do momento em que pode crescer até a altura parar. Fora disso, o que muda
    /// de tamanho lá dentro (um passo que a pessoa abre) já tem o movimento
    /// dele.
    active: bool,
}

pub(super) type HeightHandle = Rc<RefCell<Height>>;

/// O conteúdo com a altura deslizando até a dele. `live`: ele pode crescer a
/// qualquer quadro. Fora disso, e parado, é o conteúdo no lugar dele, sem nada
/// em volta que o corte. Com `enter`, a primeira aparição parte do zero. Devolve
/// também quanto da altura já se vê (0 a 1).
pub(super) fn smooth_height(
    height: &HeightHandle,
    live: bool,
    enter: bool,
    child: AnyElement,
    window: &mut Window,
    cx: &mut App,
) -> (AnyElement, f32) {
    let now = frame_now(window, cx);
    let mut state = height.borrow_mut();
    let measured = state.measured.get();
    let reduce = cx.reduce_motion();
    let known = measured.map(|(_, height)| height);
    let entering = enter && state.glide.is_none() && known.is_none();
    let settled = state
        .glide
        .is_none_or(|glide| !glide.moving() && known.map(f64::from) == Some(glide.target));
    if live || entering {
        state.active = true;
    } else if settled {
        state.active = false;
    }
    if reduce || (known.is_none() && !entering) || !state.active {
        // No lugar dele. A medida segue, para a próxima vez que crescer.
        state.glide = known.map(|height| Glide::new(height, now));
        state.width = measured.map_or(0., |(width, _)| width);
        let probe = measure(state.measured.clone(), None);
        let element = div()
            .relative()
            .w_full()
            .min_w_0()
            .child(child)
            .child(probe)
            .into_any_element();
        return (element, 1.);
    }
    let target = known.unwrap_or(0.);
    let start = if entering { 0. } else { target };
    let glide = state.glide.get_or_insert(Glide::new(start, now));
    let mut shown = glide.toward(target, now);
    let moving = glide.moving();
    // Outra largura (a janela mudou de tamanho): o texto quebra de novo, e a
    // altura vai junto na hora.
    if let Some((width, _)) = measured {
        if state.width != 0. && state.width != width {
            state.glide = Some(Glide::new(target, now));
            shown = target;
        }
        state.width = width;
    }
    if moving || known.is_none() {
        window.request_animation_frame();
    }
    // Em pixels inteiros da tela: fora deles, o texto embaixo borraria no
    // caminho.
    let scale = window.scale_factor();
    let snapped = (shown * scale).round() / scale;
    let probe = measure(state.measured.clone(), Some(target));
    let element = div()
        .relative()
        .w_full()
        .min_w_0()
        .h(px(snapped))
        // Também parado: a linha que nasce neste quadro ainda não foi medida, e
        // sem o corte ela apareceria inteira, sumiria e só então deslizaria.
        .when(snapped <= target, |this| this.overflow_y_hidden())
        .child(
            div()
                .absolute()
                .top_0()
                .left_0()
                .w_full()
                .child(child)
                .child(probe),
        )
        .into_any_element();
    let progress = if target > 0. {
        (shown / target).clamp(0., 1.)
    } else {
        0.
    };
    (element, progress)
}

/// Anota o tamanho do conteúdo em volta, e pede outro quadro se não é mais o
/// `expected`.
fn measure(cell: Rc<Cell<Option<(f32, f32)>>>, expected: Option<f32>) -> impl IntoElement {
    canvas(
        move |bounds, window, _| {
            let size = (f32::from(bounds.size.width), f32::from(bounds.size.height));
            cell.set(Some(size));
            if expected.is_some_and(|expected| expected != size.1) {
                window.request_animation_frame();
            }
        },
        |_, _, _, _| {},
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

/// Mantém uma área no fim enquanto o conteúdo cresce, a menos que a pessoa tenha
/// rolado para cima. Chame a cada quadro em que ele pode crescer; devolve se está
/// acompanhando. A área usa [`crate::ScrollArea::track_scroll`] e
/// [`crate::ScrollArea::follows_content`].
pub fn follow_end(scroll: &ScrollHandle) -> bool {
    // A roda anima: a área está num lugar e vai para outro. No primeiro quadro de um
    // gesto para cima ela ainda está no fim, e pedir o fim ali o cancelaria. Num
    // gesto para baixo ela já vai para o fim, e pedi-lo cortaria a animação: só
    // no trecho final, porque o conteúdo cresceu desde que ela começou, e sem isto
    // a pessoa nunca alcançaria um texto que chega depressa.
    const LAST_STRETCH: f32 = 48.;
    let max = f32::from(scroll.max_offset().y);
    let left = max + f32::from(scroll.offset().y);
    let going = max + f32::from(scroll.target_offset().y);
    let resting = left <= 0.1 && going <= 0.1;
    let arriving = going < left - 0.1 && left <= LAST_STRETCH;
    let at_end = resting || arriving;
    if at_end {
        scroll.scroll_to_bottom();
    }
    at_end
}

/// Redesenha daqui a `after`, para o que muda de tempos em tempos (um contador)
/// quando nada mais pede quadros.
pub(super) fn wake_in(id: &ElementId, after: Duration, window: &mut Window, cx: &mut App) {
    let task = window.use_keyed_state((id.clone(), "wake"), cx, |_, _| None::<Task<()>>);
    if task.read(cx).is_some() {
        return;
    }
    task.update(cx, |task, cx| {
        *task = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(after).await;
            this.update(cx, |task, cx| {
                *task = None;
                cx.notify();
            })
            .ok();
        }));
    });
}

/// Um bloco que entra na conversa: abre o próprio espaço, deslizando, em vez de
/// empurrar tudo de uma vez.
///
/// O que já estava na conversa quando ela abriu não entra: use
/// [`Appear::animate`] com `false`.
#[derive(IntoElement)]
pub struct Appear {
    id: ElementId,
    gap: f32,
    animate: bool,
    children: Vec<AnyElement>,
}

impl Appear {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            gap: 0.,
            animate: true,
            children: Vec::new(),
        }
    }

    /// O `gap` da coluna em que o bloco entra: sem isto, o espaço entre os
    /// blocos apareceria de uma vez.
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    /// Entra deslizando (padrão). Só vale na primeira aparição.
    pub fn animate(mut self, animate: bool) -> Self {
        self.animate = animate;
        self
    }
}

impl ParentElement for Appear {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Appear {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let height = window
            .use_keyed_state((self.id.clone(), "appear"), cx, |_, _| {
                HeightHandle::default()
            })
            .read(cx)
            .clone();
        let content = div().w_full().min_w_0().children(self.children);
        let (content, shown) = smooth_height(
            &height,
            false,
            self.animate,
            content.into_any_element(),
            window,
            cx,
        );
        div()
            .id(self.id)
            .w_full()
            .min_w_0()
            .when(shown < 1., |this| {
                this.opacity(shown).mt(px(-self.gap * (1. - shown)))
            })
            .child(content)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn walk(fps: u32, seconds: f32) -> Vec<f32> {
        let start = Instant::now();
        let mut glide = Glide::new(0., start);
        glide.toward(100., start);
        (1..=(fps as f32 * seconds) as u32)
            .map(|frame| {
                let now = start + Duration::from_secs_f64(frame as f64 / fps as f64);
                glide.toward(100., now)
            })
            .collect()
    }

    #[test]
    fn the_glide_is_the_same_at_any_frame_rate() {
        let (slow, fast) = (walk(50, 0.2), walk(1000, 0.2));
        for (ix, at) in slow.iter().enumerate() {
            assert!((at - fast[(ix + 1) * 20 - 1]).abs() < 0.05);
        }
        // Chega, e nunca passa do ponto.
        let path = walk(240, 1.);
        assert!(path.iter().all(|at| *at <= 100.));
        assert_eq!(*path.last().unwrap(), 100.);
    }

    #[test]
    fn the_spring_is_the_same_at_any_frame_rate() {
        let walk = |fps: u32, ms: u32| {
            let mut spring = Spring::new(0.);
            for _ in 0..fps * ms / 1000 {
                spring.step(1., &SpringStep::new(14., 0.6, 1. / f64::from(fps)));
            }
            spring.at
        };
        for ms in [100, 200, 400] {
            assert!((walk(60, ms) - walk(1000, ms)).abs() < 1e-9);
        }
        // Passa do ponto, volta e fica.
        assert!(walk(1000, 280) > 1.02);
        assert!((walk(1000, 2000) - 1.).abs() < 1e-3);
    }

    /// Um log de 50 mil linhas: a última chega ao lugar, e a mola para.
    #[test]
    fn it_arrives_at_any_height() {
        for lines in [5_000., 50_000., 5_000_000.] {
            let start = Instant::now();
            let mut glide = Glide::new(lines * 20., start);
            let target = (lines + 1.) * 20.;
            for frame in 0..1000u32 {
                glide.toward(target, start + Duration::from_millis(1) * frame);
            }
            assert!(!glide.moving(), "{lines}");
        }
    }

    #[test]
    fn a_target_that_comes_back_is_not_passed() {
        let start = Instant::now();
        let mut glide = Glide::new(0., start);
        let mut at = 0.;
        for ms in 0..400u64 {
            let target = if ms < 50 { 100. } else { 31. };
            at = glide.toward(target, start + Duration::from_millis(ms));
            assert!(ms < 50 || at <= 31.01, "{at} aos {ms} ms");
        }
        assert_eq!(at, 31.);
        // E um que recua para trás de onde ela está: nenhum passo na outra direção.
        let mut glide = Glide::new(0., start);
        let mut before = f32::MAX;
        for ms in 0..400u64 {
            let target = if ms < 50 { 100. } else { 20. };
            let at = glide.toward(target, start + Duration::from_millis(ms));
            assert!(ms < 51 || at <= before, "{at} depois de {before}");
            before = at;
        }
        assert_eq!(before, 20.);
    }

    #[test]
    fn a_new_target_keeps_the_speed() {
        let start = Instant::now();
        let mut glide = Glide::new(0., start);
        let mut before = 0.;
        let mut steps = Vec::new();
        for frame in 0..120u32 {
            // Uma linha de 22 px a cada 25 quadros.
            let target = 22. * (1 + frame / 25) as f32;
            let at = glide.toward(target, start + Duration::from_millis(4) * frame);
            steps.push(at - before);
            before = at;
        }
        // Do quarto quadro em diante, nenhum quadro parado no meio do caminho.
        assert!(steps[4..].iter().all(|step| *step > 0.), "{steps:?}");
        assert!(steps.iter().all(|step| *step < 1.5));
    }

    #[test]
    fn resting_time_is_not_movement() {
        let start = Instant::now();
        let mut glide = Glide::new(10., start);
        let later = start + Duration::from_secs(60);
        assert_eq!(glide.toward(30., later), 10.);
        assert!(glide.moving());
    }
}
