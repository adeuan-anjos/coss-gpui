//! A moldura comum do Input, do Textarea e do Input Group do coss ui: borda
//! `border-input`, fundo, `shadow-xs/5`, o reflexo de 1 px e os estados de
//! foco, inválido e desabilitado.
//!
//! As três usam as mesmas classes no original (`input.tsx`, `textarea.tsx`,
//! `input-group.tsx`); aqui elas moram num lugar só.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use crate::group::Segment;
use crate::kit::{
    App, BoxShadow, Div, ElementId, FocusHandle, Hsla, InteractiveElement, ParentElement, Styled,
    Window, div, point, prelude::FluentBuilder as _, px,
};
use crate::style::{TRANSITION, Transition, ease, edge_highlight, shadow_xs};
use crate::theme::{Theme, radius, with_alpha};

/// Ordem do anel de um campo focado dentro de um Group: pintado depois dos
/// itens vizinhos (`*:has-focus-visible:z-1`) e abaixo do separador (`z-2`)
/// e dos popups.
pub(crate) const GROUP_RING_PRIORITY: usize = 1;

/// `has-disabled:opacity-64`.
pub(crate) const DISABLED_OPACITY: f32 = 0.64;
/// `placeholder:text-muted-foreground/72`.
pub(crate) const PLACEHOLDER_ALPHA: f32 = 0.72;

/// Estado visual da moldura.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct FrameState {
    pub focused: bool,
    pub invalid: bool,
    pub disabled: bool,
    /// Andamento do `transition-shadow` (150 ms) entre sem foco (0) e com
    /// foco (1); ver [`focus_progress`].
    pub ring: f32,
}

/// O `transition-shadow` da moldura: o anel de 3 px cresce de 0 (e a
/// `shadow-xs` some) em 150 ms com a curva do Tailwind, guardado entre os
/// quadros com a chave `key`.
pub(crate) fn focus_progress(
    key: impl Into<ElementId>,
    focused: bool,
    window: &mut Window,
    cx: &mut App,
) -> f32 {
    focus_progress_from(key, focused, focused, window, cx)
}

/// [`focus_progress`] de um campo que aparece agora: `start` diz se o anel já
/// começa inteiro (`false`: o campo de um popup, que o navegador monta sem foco
/// e foca em seguida).
pub(crate) fn focus_progress_from(
    key: impl Into<ElementId>,
    start: bool,
    focused: bool,
    window: &mut Window,
    cx: &mut App,
) -> f32 {
    let on = if focused { 1. } else { 0. };
    let start = if start { 1. } else { 0. };
    let transition = window
        .use_keyed_state(key, cx, move |_, _| {
            Rc::new(RefCell::new(Transition::at(
                start,
                TRANSITION,
                Duration::ZERO,
                ease,
            )))
        })
        .read(cx)
        .clone();
    let now = crate::clock::instant();
    let mut transition = transition.borrow_mut();
    transition.set(on, now);
    if transition.running(now) {
        window.request_animation_frame();
    }
    transition.value(now)
}

/// Cor do texto digitado e do placeholder.
/// Altura do cursor de texto: o Chrome o desenha da altura da fonte (ascendente
/// mais descendente), não da linha. Medido em coss.com/ui com texto de 14 px:
/// 18 px, nos campos de uma linha (`leading` igual à altura) e no Textarea.
pub(crate) const CARET_HEIGHT: f32 = 18.;

/// Clique fora do campo tira o foco dele, como no navegador (um `mousedown`
/// num lugar que não recebe foco leva o foco para o `body`). No GPUI o foco
/// ficaria no campo. A decisão espera o fim do evento: um elemento focável
/// clicado fora foca a si mesmo, e quem chama `prevent_default` no
/// `mousedown` (uma barra de ferramentas, a barra de rolagem) mantém o foco
/// no campo, como o `preventDefault` do navegador.
pub(crate) fn blur_on_outside_click<E: InteractiveElement>(element: E, focus: FocusHandle) -> E {
    element.on_mouse_down_out(move |_, window, cx| {
        let focus = focus.clone();
        window.defer(cx, move |window, cx| {
            if !window.default_prevented() && focus.contains_focused(window, cx) {
                window.blur(cx);
            }
        });
    })
}

pub(crate) fn placeholder_color(theme: &Theme) -> Hsla {
    with_alpha(theme.muted_foreground, PLACEHOLDER_ALPHA)
}

/// Cor da seleção de texto. O coss ui não define `::selection`, então o
/// Chrome usa a cor de destaque do sistema; aqui fica o azul `--info` a 32%,
/// que mantém o texto legível nos dois temas.
pub(crate) fn selection_color(theme: &Theme) -> Hsla {
    with_alpha(theme.info, 0.32)
}

/// `rounded-lg border border-input bg-background dark:bg-input/32 shadow-xs/5`
/// com os estados de `input.tsx`.
pub(crate) fn frame(theme: &Theme, state: FrameState, segment: Option<Segment>) -> Div {
    frame_with_radius(theme, state, radius::LG, segment)
}

/// O fundo da moldura: `bg-background`, `dark:bg-input/32` (translúcido no
/// escuro: a cor final depende do que está por baixo).
pub(crate) fn frame_background(theme: &Theme) -> crate::kit::Hsla {
    if theme.is_dark {
        with_alpha(theme.input, 0.32)
    } else {
        theme.background
    }
}

/// A moldura com outro raio (`[--radius-lg:9999px]`).
pub(crate) fn frame_with_radius(
    theme: &Theme,
    state: FrameState,
    corner: f32,
    segment: Option<Segment>,
) -> Div {
    // O `::before` do reflexo dentro de um Group (cantos e o meio pixel além
    // do lado encostado).
    let before = |element: Div| match segment {
        Some(segment) => segment.apply_before(element),
        None => element,
    };
    let border = match (state.focused && !state.disabled, state.invalid) {
        // `has-focus-visible:has-aria-invalid:border-destructive/64`
        (true, true) => with_alpha(theme.destructive, 0.64),
        // `has-focus-visible:border-ring`
        (true, false) => theme.ring,
        // `has-aria-invalid:border-destructive/36`
        (false, true) => with_alpha(theme.destructive, 0.36),
        (false, false) => theme.input,
    };
    let ring_color = if state.invalid {
        // `ring-destructive/16`, `dark:ring-destructive/24`
        with_alpha(theme.destructive, if theme.is_dark { 0.24 } else { 0.16 })
    } else {
        // `ring-ring/24`
        with_alpha(theme.ring, 0.24)
    };
    let bg = frame_background(theme);
    // `has-[:disabled,:focus-visible,[aria-invalid]]:shadow-none` e o mesmo
    // para o reflexo do `::before` (que não tem transição).
    let resting = !(state.disabled || state.focused || state.invalid);
    // `ring-[3px]` com `transition-shadow`: o anel cresce enquanto a
    // `shadow-xs` some. Como `box-shadow`, ele começa na borda da caixa (e não
    // 1 px além, num lado sem borda dentro de um Group). O navegador
    // interpola a partir de `0 0 #0000` (transparente): largura e opacidade
    // crescem juntas.
    let ring = if state.disabled { 0. } else { state.ring };
    let ring_shadow = (ring > 0.).then(|| BoxShadow {
        color: with_alpha(ring_color, ring),
        offset: point(px(0.), px(0.)),
        blur_radius: px(0.),
        spread_radius: px(3. * ring),
        inset: false,
    });
    let mut shadows: Vec<BoxShadow> = Vec::new();
    // Num Group, o item focado fica por cima dos vizinhos (`z-1`): o anel vai
    // num elemento adiado com a forma da caixa, em vez de na própria caixa.
    let group_ring = match (segment, ring_shadow) {
        (Some(segment), Some(shadow)) => Some((segment, shadow)),
        (None, Some(shadow)) => {
            shadows.push(shadow);
            None
        }
        _ => None,
    };
    if !(state.disabled || state.invalid) {
        // `shadow-none` no foco é `0 0 #0000`: o navegador interpola a
        // `shadow-xs` até ela, deslocamento, desfoque e opacidade juntos
        // (medido no site: em 64 ms, y 0,34 px, desfoque 0,67 px, preto 1,7%).
        let rest = 1. - ring;
        shadows.extend(shadow_xs(0.05 * rest).into_iter().map(|mut shadow| {
            shadow.offset.y *= rest;
            shadow.blur_radius *= rest;
            shadow
        }));
    }
    div()
        .relative()
        .flex()
        .w_full()
        .min_w_0()
        .rounded(px(corner))
        .border_1()
        .border_color(border)
        .bg(bg)
        .text_color(theme.foreground)
        .text_size(px(14.))
        // Um campo de texto focado sempre casa com `:focus-visible` no
        // navegador, por mouse ou teclado.
        .shadow(shadows)
        .when_some(group_ring, |this, (segment, shadow)| {
            use crate::separator::Orientation;
            let horizontal = segment.orientation == Orientation::Horizontal;
            // A caixa de borda, descontadas as bordas que o grupo tirou.
            let border = |removed: bool| px(if removed { 0. } else { -1. });
            let overlay = div()
                .absolute()
                .left(border(horizontal && segment.has_previous))
                .right(border(horizontal && segment.has_next))
                .top(border(!horizontal && segment.has_previous))
                .bottom(border(!horizontal && segment.has_next))
                .rounded(px(corner))
                .map(|this| segment.apply_corners(this))
                .shadow(vec![shadow]);
            this.child(crate::kit::deferred(overlay).with_priority(GROUP_RING_PRIORITY))
        })
        .when(
            resting && segment.is_none_or(|segment| segment.shows_highlight(theme.is_dark)),
            |this| this.child(before(edge_highlight(theme, corner, 0.04))),
        )
        .when(state.disabled, |this| this.opacity(DISABLED_OPACITY))
        .when_some(segment, |this, segment| segment.apply(this))
}
