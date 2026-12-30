//! Uma coisa dá lugar a outra, de lado: a pergunta seguinte, a outra versão de
//! uma resposta. E as setas que levam de uma à outra.
//! **Não existe no coss ui** (extensão, ver [`super`]).

use std::rc::Rc;
use std::time::{Duration, Instant};

use crate::button::{Button, ButtonSize, ButtonVariant};
use crate::icon::IconName;
use crate::kit::{
    AnyElement, App, Div, ElementId, ParentElement as _, SharedString, Styled as _, Window, div,
    prelude::FluentBuilder as _, px,
};

use super::swap_text::Swap;

/// Quanto dura a passagem.
const SLIDE: Duration = Duration::from_millis(280);
/// Quanto ela anda para o lado.
const SHIFT: f32 = 20.;

/// Várias coisas numeradas, uma por vez no mesmo lugar. A seguinte vem da direita, e
/// a anterior, da esquerda.
pub(super) struct Slider {
    swap: Swap<usize>,
    /// De onde cada uma partiu, em px. Trocada no meio do caminho, ela continua do
    /// lugar em que está.
    entering_from: f32,
    leaving_from: f32,
    leaving_to: f32,
}

/// Um quadro da passagem.
#[derive(Clone, Copy, Debug)]
pub(super) struct Passage {
    pub now: usize,
    /// A que ainda sai, enquanto se vê.
    pub old: Option<usize>,
    pub moving: bool,
    /// Opacidade e lugar da que entra e da que sai.
    pub entering: (f32, f32),
    pub leaving: (f32, f32),
}

impl Slider {
    pub(super) fn new(now: usize) -> Self {
        Self {
            swap: Swap::new(now, SLIDE),
            entering_from: 0.,
            leaving_from: 0.,
            leaving_to: 0.,
        }
    }

    pub(super) fn now(&self) -> usize {
        self.swap.now
    }

    fn places(&self, now: Instant) -> (f32, f32) {
        let (entered, left) = self.swap.progress(now);
        (
            self.entering_from * (1. - entered),
            self.leaving_from + (self.leaving_to - self.leaving_from) * left,
        )
    }

    pub(super) fn to(&mut self, next: usize, now: Instant) {
        if next == self.swap.now {
            return;
        }
        let side = if next > self.swap.now { SHIFT } else { -SHIFT };
        let (entering, leaving) = self.places(now);
        let back = self.swap.old == Some(next);
        let took = self.swap.to(next, now);
        self.entering_from = if back { leaving } else { side };
        self.leaving_from = if took { entering } else { leaving };
        self.leaving_to = -side;
    }

    /// Só há `count` agora: o que não existe mais não tem para onde sair.
    pub(super) fn keep(&mut self, count: usize) {
        let last = count.saturating_sub(1);
        if self.swap.now > last || self.swap.old.is_some_and(|old| old > last) {
            *self = Self::new(self.swap.now.min(last));
        }
    }

    pub(super) fn step(&mut self, now: Instant, reduce: bool) -> Passage {
        self.swap.step(now, reduce);
        let moving = self.swap.moving(now);
        let (shown, gone) = self.swap.opacities(now);
        let (entering, leaving) = self.places(now);
        Passage {
            now: self.swap.now,
            old: self.swap.old.filter(|_| moving && gone > 0.),
            moving,
            entering: (shown, entering),
            leaving: (gone, leaving),
        }
    }
}

/// As duas no lugar delas. A altura é a de quem entra: quem chama a desliza com
/// [`super::motion::smooth_height`].
pub(super) fn slide(
    passage: Passage,
    shown: AnyElement,
    gone: Option<AnyElement>,
    window: &Window,
) -> Div {
    let scale = window.scale_factor();
    // Em pixels inteiros da tela: fora deles, o texto borraria no caminho.
    let at = |shift: f32| px((shift * scale).round() / scale);
    let (opacity, place) = passage.entering;
    div()
        .relative()
        .w_full()
        .min_w_0()
        .children(gone.map(|gone| {
            let (opacity, place) = passage.leaving;
            div()
                .absolute()
                .top_0()
                .left(at(place))
                .w_full()
                .opacity(opacity)
                .child(gone)
        }))
        .child(
            div()
                .relative()
                .left(at(place))
                .w_full()
                .when(opacity < 1., |this| this.opacity(opacity))
                .child(shown),
        )
}

/// Vai para a posição.
pub(super) type Go = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// As setas de voltar e avançar entre `count`. `between` fica no meio delas.
pub(super) fn arrows(
    id: &ElementId,
    (step, count): (usize, usize),
    labels: (SharedString, SharedString),
    between: Option<AnyElement>,
    kind: &'static str,
    go: Go,
) -> Div {
    let arrow = |part: &'static str, label: SharedString, icon, to: Option<usize>| {
        let go = go.clone();
        let key = id.clone();
        crate::probe::wrap(
            Button::new((id.clone(), part))
                .size(ButtonSize::IconSm)
                .variant(ButtonVariant::Ghost)
                .icon(icon)
                .accessibility_label(label)
                .disabled(to.is_none())
                .on_click(move |_, window, cx| {
                    if let Some(to) = to {
                        go(to, window, cx);
                    }
                }),
            move || crate::probe::key(&key, part),
            kind,
            None,
            true,
        )
    };
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(4.))
        .child(arrow(
            "back",
            labels.0,
            IconName::ChevronLeft,
            step.checked_sub(1),
        ))
        .children(between)
        .child(arrow(
            "forward",
            labels.1,
            IconName::ChevronRight,
            Some(step + 1).filter(|to| *to < count),
        ))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Avançar e voltar em qualquer momento: nenhuma muda de lugar nem de opacidade
    /// de uma vez.
    #[test]
    fn nothing_jumps_however_fast_you_go() {
        for gap in [20, 60, 100, 140, 180, 240, 400] {
            let start = Instant::now();
            let mut slider = Slider::new(0);
            let order = [1, 2, 1, 0, 1, 2, 3];
            let mut before: Vec<(usize, (f32, f32))> = vec![(0, (1., 0.))];
            for ms in 1..4000u64 {
                let now = start + Duration::from_millis(ms);
                if ms % gap == 0
                    && let Some(next) = order.get((ms / gap) as usize - 1)
                {
                    slider.to(*next, now);
                    // A troca marca a hora de verdade: a do teste é outra.
                    slider.swap.restart_at(now);
                }
                let passage = slider.step(now, false);
                let mut seen = vec![(passage.now, passage.entering)];
                seen.extend(passage.old.map(|old| (old, passage.leaving)));
                for (ix, (opacity, place)) in &seen {
                    if let Some((_, (was, at))) = before.iter().find(|(old, _)| old == ix) {
                        assert!((opacity - was).abs() < 0.06, "{ix} a {gap} em {ms}");
                        // Quem mal se vê pode mudar de lado.
                        assert!(
                            (place - at).abs() < 0.8 || *opacity < 0.05,
                            "{ix} a {gap} em {ms}: {at} → {place}"
                        );
                    }
                }
                before = seen;
            }
            assert_eq!(before, [(3, (1., 0.))]);
        }
    }

    #[test]
    fn what_no_longer_exists_does_not_leave() {
        let now = Instant::now();
        let mut slider = Slider::new(0);
        slider.to(2, now);
        slider.keep(1);
        let passage = slider.step(now, false);
        assert_eq!(
            (passage.now, passage.old, passage.entering),
            (0, None, (1., 0.))
        );
    }
}
