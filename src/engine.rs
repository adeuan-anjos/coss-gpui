//! O que os componentes usam do GPUI modificado (`gpui-anjos`), num lugar só.
//!
//! Com o recurso `gpui-anjos`, vale o que o fork oferece e este módulo só o
//! repassa. Sem ele, o crate compila com o GPUI oficial, e cada recurso tem
//! aqui o seu caminho comum:
//!
//! | Recurso do fork | Sem o fork |
//! |---|---|
//! | ícone sem cor, sombra com o desfoque do CSS | a cor do texto e a metade do raio, dadas daqui |
//! | `backdrop_blur` | sem desfoque; quem precisa usa um fundo mais opaco ([`BLUR`]) |
//! | `smooth_wheel_scroll` | a mesma animação, por fora da área ([`crate::smooth_wheel`]) |
//! | `animate_offset_to` (teclado) | a rolagem do GPUI, sem animação |
//! | `text_balance`, `text_min_content` | a quebra comum do texto |
//! | `loading_delay` | o substituto do `img` aparece depois de 200 ms |
//! | `item_top`, `measure_unmeasured*`, `estimate_unknown_heights`, `anchor_cut_item_end` | só as linhas a partir do alto da tela; a barra se ajusta ao rolar |
//! | `ScrollHandle::target_offset` | onde a rolagem está, no lugar de para onde ela vai |
//! | `frame_time` | a hora de agora, no lugar do relógio do monitor |
//! | mãos aberta e fechada no Windows | a mão de link ([`GRAB`], [`GRABBING`]) |
//! | `set_dim_when_disabled` | as cores do editor desabilitado compensadas ([`undimmed`]) |
//! | `set_caret_height`, `rewrap` | os padrões do GPUI Kit |
//!
//! Os métodos têm os mesmos nomes nos dois casos: um componente importa
//! `crate::engine::prelude::*` e não sabe qual GPUI está por baixo.

use crate::kit::CursorStyle;

/// Se o desfoque de fundo existe.
pub(crate) const BLUR: bool = cfg!(feature = "gpui-anjos");

/// O `cursor: grab` e o `grabbing`. No Windows, o GPUI oficial mostra a seta no
/// lugar das duas mãos; sem o fork, vai a de link.
pub(crate) const GRAB: CursorStyle = if HANDS {
    CursorStyle::OpenHand
} else {
    CursorStyle::PointingHand
};
pub(crate) const GRABBING: CursorStyle = if HANDS {
    CursorStyle::ClosedHand
} else {
    CursorStyle::PointingHand
};
const HANDS: bool = cfg!(any(feature = "gpui-anjos", not(target_os = "windows")));

/// O raio de desfoque de uma sombra, dado em pixels do CSS. O GPUI oficial o usa
/// como desvio padrão, que no CSS é a metade dele: sem o fork, a sombra sairia
/// duas vezes mais espalhada.
pub(crate) fn blur(css: f32) -> crate::kit::Pixels {
    crate::kit::px(if BLUR { css } else { css / 2. })
}

/// A cor de um ícone sem cor própria. O fork o pinta com a do texto em volta (o
/// `currentColor`); o GPUI oficial não o pinta, e a cor vai explícita.
pub(crate) fn icon_color(window: &crate::kit::Window) -> Option<crate::kit::Hsla> {
    (!cfg!(feature = "gpui-anjos")).then(|| window.text_style().color)
}

#[cfg(feature = "gpui-anjos")]
pub(crate) mod prelude {
    pub(crate) use crate::kit::ScrollAnimationKind;
}

/// A cor de um texto do editor do Kit, que no GPUI oficial cai pela metade no
/// campo desabilitado. A moldura já esmaece o campo inteiro, e o texto ficaria
/// apagado duas vezes: aqui vai o dobro, e a metade dele é a cor pedida.
pub(crate) fn undimmed(color: crate::kit::Hsla, disabled: bool) -> crate::kit::Hsla {
    if disabled && cfg!(not(feature = "gpui-anjos")) {
        crate::kit::Hsla {
            a: color.a * 2.,
            ..color
        }
    } else {
        color
    }
}

/// O campo do fork já limita o que entra (`set_max_length`). No GPUI oficial, o
/// Autocomplete corta depois de o texto entrar, e isso recomeça o desfazer.
pub(crate) const FIELD_LIMIT: bool = cfg!(feature = "gpui-anjos");

#[cfg(feature = "gpui-anjos")]
pub(crate) fn smooth_wheel(style: &mut crate::kit::StyleRefinement) {
    style.smooth_wheel_scroll = Some(true);
}

#[cfg(not(feature = "gpui-anjos"))]
pub(crate) fn smooth_wheel(_: &mut crate::kit::StyleRefinement) {}

/// A área com a rolagem suave da roda por fora. Com o fork, a própria área já
/// anima (`smooth_wheel_scroll`).
#[cfg(feature = "gpui-anjos")]
pub(crate) fn wheel_area(
    area: crate::kit::AnyElement,
    _: impl FnOnce() -> crate::WheelTarget,
) -> crate::kit::AnyElement {
    area
}

#[cfg(not(feature = "gpui-anjos"))]
pub(crate) fn wheel_area(
    area: crate::kit::AnyElement,
    target: impl FnOnce() -> crate::WheelTarget,
) -> crate::kit::AnyElement {
    use crate::kit::IntoElement as _;
    crate::SmoothWheel::new("smooth-wheel", target(), area).into_any_element()
}

#[cfg(not(feature = "gpui-anjos"))]
pub(crate) mod prelude {
    use std::time::{Duration, Instant};

    use crate::kit::base::input::{InputBaseState, InputModeKind};
    use crate::kit::{
        App, Context, List, ListState, Pixels, Point, ScrollHandle, Styled, StyledImage, Window,
        point, px,
    };

    pub(crate) trait StyledFallback: Styled + Sized {
        fn backdrop_blur(self, _: Pixels) -> Self {
            self
        }
        fn text_balance(self) -> Self {
            self
        }
        fn text_min_content(self) -> Self {
            self
        }
    }
    impl<T: Styled> StyledFallback for T {}

    /// Quem anima é o [`super::wheel_area`], por fora.
    pub(crate) trait SmoothWheelFallback: Sized {
        fn smooth_wheel_scroll(self) -> Self {
            self
        }
    }
    impl SmoothWheelFallback for List {}
    impl<E> SmoothWheelFallback for crate::kit::Stateful<E> {}

    pub(crate) trait ImageFallback: StyledImage + Sized {
        fn loading_delay(self, _: Duration) -> Self {
            self
        }
    }
    impl<T: StyledImage> ImageFallback for T {}

    pub(crate) enum ScrollAnimationKind {
        Keyboard,
    }

    pub(crate) trait ScrollHandleFallback {
        fn target_offset(&self) -> Point<Pixels>;
        fn animate_offset_to(&self, to: Point<Pixels>, _: ScrollAnimationKind, _: &App) -> bool;
    }
    impl ScrollHandleFallback for ScrollHandle {
        fn target_offset(&self) -> Point<Pixels> {
            self.offset()
        }
        /// Vai direto ao destino, dentro dos limites; devolve se andou.
        fn animate_offset_to(&self, to: Point<Pixels>, _: ScrollAnimationKind, _: &App) -> bool {
            let max = self.max_offset();
            let to = point(to.x.max(-max.x).min(px(0.)), to.y.max(-max.y).min(px(0.)));
            let moved = to != self.offset();
            if moved {
                self.set_offset(to);
            }
            moved
        }
    }

    pub(crate) trait ListFallback: Sized {
        fn item_top(&self, ix: usize) -> Option<Pixels>;
        fn measure_unmeasured(&self) {}
        fn measure_unmeasured_some(&self, _: usize, _: Duration) {}
        fn unmeasured_count(&self) -> usize {
            0
        }
        fn unknown_height_count(&self) -> usize {
            0
        }
        fn estimate_unknown_heights(&self) {}
        fn anchor_cut_item_end(self) -> Self {
            self
        }
    }
    impl ListFallback for ListState {
        /// Só para as linhas a partir da primeira visível, as únicas de que o
        /// GPUI oficial informa a caixa.
        fn item_top(&self, ix: usize) -> Option<Pixels> {
            let origin = self.viewport_bounds().top() + self.scroll_px_offset_for_scrollbar().y;
            if let Some(bounds) = self.bounds_for_item(ix) {
                return Some(bounds.top() - origin);
            }
            // O fim da linha anterior é o começo desta (a última, ou uma
            // ainda sem medida).
            let before = self.bounds_for_item(ix.checked_sub(1)?)?;
            Some(before.bottom() - origin)
        }
    }

    pub(crate) trait WindowFallback {
        fn frame_time(&self, cx: &App) -> Instant;
    }
    impl WindowFallback for Window {
        fn frame_time(&self, cx: &App) -> Instant {
            cx.background_executor().now()
        }
    }

    pub(crate) trait InputFallback<M: InputModeKind>: Sized {
        fn set_caret_height(&mut self, _: Option<Pixels>) {}
        fn set_dim_when_disabled(&mut self, _: bool) {}
        fn set_max_length(&mut self, _: Option<usize>) {}
        fn rewrap(&mut self, _: Pixels, _: &mut Context<InputBaseState<M>>) {}
    }
    impl<M: InputModeKind> InputFallback<M> for InputBaseState<M> {}
}

/// Quantas linhas o texto do campo teria na largura `width`.
#[cfg(feature = "gpui-anjos")]
pub(crate) fn rows_at(
    input: &crate::kit::Entity<crate::TextareaState>,
    width: crate::kit::Pixels,
    _: &mut crate::kit::Window,
    cx: &mut crate::kit::App,
) -> usize {
    input.update(cx, |input, cx| input.rows_at(width, cx))
}

/// Sem o fork, a conta é a do texto comum, com a fonte herdada: o campo do
/// Kit não informa as linhas noutra largura.
#[cfg(not(feature = "gpui-anjos"))]
pub(crate) fn rows_at(
    input: &crate::kit::Entity<crate::TextareaState>,
    width: crate::kit::Pixels,
    window: &mut crate::kit::Window,
    cx: &mut crate::kit::App,
) -> usize {
    use crate::kit::px;
    /// A folga que o campo do Kit deixa à direita do texto.
    const RIGHT_MARGIN: f32 = 10.;
    let text: crate::kit::SharedString = input.read(cx).value();
    let run = window.text_style().to_run(text.len());
    window
        .text_system()
        .shape_text(
            text,
            px(14.),
            &[run],
            Some((width - px(RIGHT_MARGIN)).max(px(1.))),
            None,
        )
        .map_or(1, |lines| {
            lines
                .iter()
                .map(|line| line.wrap_boundaries().len() + 1)
                .sum()
        })
}
