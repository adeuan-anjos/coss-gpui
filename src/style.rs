//! Peças visuais repetidas pelos componentes do coss ui: as sombras do
//! Tailwind CSS v4, o anel de foco e o reflexo de 1 px dos pseudo-elementos
//! `before:`.
//!
//! O GPUI modificado recorta a sombra externa ao lado de fora do elemento,
//! como o CSS: o reflexo é a sombra literal de uma caixa `inset-0`
//! ([`reflection`]). O anel ([`ring`]) continua sendo a borda de um elemento
//! absoluto.

#[allow(unused_imports)] // só sem o recurso `gpui-anjos`
use crate::engine::prelude::*;
use crate::kit::{BoxShadow, Div, Hsla, ParentElement, Styled, div, hsla, point, px};
use crate::theme::Theme;

fn black(alpha: f32) -> Hsla {
    hsla(0., 0., 0., alpha)
}

fn drop(y: f32, blur: f32, spread: f32, color: Hsla) -> BoxShadow {
    BoxShadow {
        color,
        offset: point(px(0.), px(y)),
        blur_radius: crate::engine::blur(blur),
        spread_radius: px(spread),
        inset: false,
    }
}

/// `shadow-xs/<alpha>`: `0 1px 2px 0`.
pub fn shadow_xs(alpha: f32) -> Vec<BoxShadow> {
    vec![drop(1., 2., 0., black(alpha))]
}

/// `shadow-sm/<alpha>`: `0 1px 3px 0, 0 1px 2px -1px`.
pub fn shadow_sm(alpha: f32) -> Vec<BoxShadow> {
    vec![
        drop(1., 3., 0., black(alpha)),
        drop(1., 2., -1., black(alpha)),
    ]
}

/// `shadow-md/<alpha>`: `0 4px 6px -1px, 0 2px 4px -2px`.
pub fn shadow_md(alpha: f32) -> Vec<BoxShadow> {
    vec![
        drop(4., 6., -1., black(alpha)),
        drop(2., 4., -2., black(alpha)),
    ]
}

/// `shadow-lg/<alpha>`: `0 10px 15px -3px, 0 4px 6px -4px`.
pub fn shadow_lg(alpha: f32) -> Vec<BoxShadow> {
    vec![
        drop(10., 15., -3., black(alpha)),
        drop(4., 6., -4., black(alpha)),
    ]
}

/// `ring-[<width>px] ring-<color>` de um elemento com borda de `border` px e
/// raio `radius`: um contorno de `width` px colado do lado de fora da borda.
///
/// Filho absoluto do elemento (as posições absolutas partem de dentro da borda,
/// como no CSS). O raio externo é `radius + width`, o mesmo do `box-shadow`
/// com `spread` que o Tailwind usa.
pub fn ring(width: f32, color: Hsla, radius: f32, border: f32) -> Div {
    let outset = px(-(width + border));
    div()
        .absolute()
        .top(outset)
        .left(outset)
        .right(outset)
        .bottom(outset)
        .rounded(px(radius + width))
        .border(px(width))
        .border_color(color)
}

/// O `::before` das superfícies do coss ui, literal: `before:absolute
/// before:inset-0 before:rounded-[calc(<raio>-1px)]
/// before:shadow-[0_<offset_y>px_<cor>]`. Uma caixa sem fundo dentro da
/// borda, com raio `radius − 1` e uma sombra externa sem desfoque deslocada
/// `offset_y` px. O GPUI modificado recorta a sombra externa ao lado de fora
/// da caixa (página "Browser vs GPUI"), então, como no navegador, só aparece
/// a lua de 1 px que passa da caixa, sobre a borda de baixo (`0_1px`) ou de
/// cima (`0_-1px`), afinando nos cantos como a do Chrome.
///
/// Única cópia: [`edge_highlight`], [`edge_shadow`], o Button, o Toggle, o
/// Group e o Drawer chamam esta função.
pub fn reflection(radius: f32, offset_y: f32, color: Hsla) -> Div {
    div()
        .absolute()
        .inset_0()
        .rounded(px((radius - 1.).max(0.)))
        .shadow(vec![BoxShadow {
            color,
            offset: point(px(0.), px(offset_y)),
            blur_radius: px(0.),
            spread_radius: px(0.),
            inset: false,
        }])
}

/// O reflexo de 1 px das superfícies do coss ui:
/// `before:shadow-[0_1px_black/<light_alpha>]` no claro e
/// `dark:before:shadow-[0_-1px_white/6%]` no escuro ([`reflection`]).
pub fn edge_highlight(theme: &Theme, radius: f32, light_alpha: f32) -> Div {
    if theme.is_dark {
        reflection(radius, -1., hsla(0., 0., 1., 0.06))
    } else {
        reflection(radius, 1., black(light_alpha))
    }
}

/// Fundo e borda de uma caixa pintada direto na janela, na ordem e nas camadas
/// em que o GPUI pinta os de um elemento.
pub(crate) fn paint_box(
    window: &mut crate::kit::Window,
    bounds: crate::kit::Bounds<crate::kit::Pixels>,
    corners: crate::kit::Corners<crate::kit::Pixels>,
    background: Option<Hsla>,
    edges: crate::kit::Edges<crate::kit::Pixels>,
    border: Hsla,
) {
    if let Some(background) = background {
        window.paint_quad(crate::kit::fill(bounds, background).corner_radii(corners));
    }
    if edges != Default::default() {
        window.paint_quad(crate::kit::quad(
            bounds,
            corners,
            Hsla { a: 0., ..border },
            edges,
            border,
            crate::kit::BorderStyle::default(),
        ));
    }
}

/// A sombra do reflexo ([`edge_highlight`]), para quem pinta direto na janela:
/// `0 1px black/<light>` no claro e `0 -1px white/<dark>` no escuro. A caixa
/// é a do `::before`.
pub(crate) fn edge_shadows(theme: &Theme, light: f32, dark: f32) -> Vec<BoxShadow> {
    if theme.is_dark {
        vec![drop(-1., 0., 0., hsla(0., 0., 1., dark))]
    } else {
        vec![drop(1., 0., 0., black(light))]
    }
}

/// Só a sombra de baixo do reflexo, nos dois temas: o
/// `before:shadow-[0_1px_--theme(--color-black/<alpha>)]` sem o
/// `dark:before:shadow-[…white…]` (o polegar do Slider, `before:rounded-full`:
/// `radius` é o raio do elemento, o `::before` fica com `radius − 1`).
pub fn edge_shadow(radius: f32, alpha: f32) -> Div {
    reflection(radius, 1., black(alpha))
}

/// Superfície elevada do coss ui, sem padding: `relative rounded-<raio> border
/// bg-<fundo> shadow-xs/5` e o reflexo `before:inset-0
/// before:rounded-[raio-1px] before:shadow-[0_1px_black/4%]` /
/// `dark:before:shadow-[0_-1px_white/6%]` ([`edge_highlight`]).
///
/// Única cópia dessa receita: o FramePanel (`bg-background`, `rounded-xl`) e o
/// Card/CardFrame (`bg-card`, `rounded-2xl`) chamam esta função.
///
/// O `bg-clip-padding` (ou `not-dark:bg-clip-padding`) do original fica de
/// fora: o GPUI pinta o fundo por baixo da borda. Desenhar o fundo num filho
/// dentro da borda não resolve aqui, porque a sombra (que o GPUI pinta inteira
/// por baixo do elemento) apareceria sob a borda translúcida.
pub fn raised_surface<E: Styled + ParentElement>(
    this: E,
    theme: &Theme,
    radius: f32,
    background: Hsla,
) -> E {
    this.relative()
        .rounded(px(radius))
        .border_1()
        .border_color(theme.border)
        .bg(background)
        .shadow(shadow_xs(0.05))
        .child(edge_highlight(theme, radius, 0.04))
}

/// `cubic-bezier(x1, y1, x2, y2)` do CSS: devolve o progresso para o tempo `t`
/// (0 a 1), resolvendo a curva como o navegador.
pub fn cubic_bezier(x1: f32, y1: f32, x2: f32, y2: f32, t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    // Coeficientes de B(s) = 3(1-s)²s·p1 + 3(1-s)s²·p2 + s³.
    let curve = |p1: f32, p2: f32, s: f32| {
        let c = 3. * p1;
        let b = 3. * (p2 - p1) - c;
        let a = 1. - c - b;
        ((a * s + b) * s + c) * s
    };
    let slope = |p1: f32, p2: f32, s: f32| {
        let c = 3. * p1;
        let b = 3. * (p2 - p1) - c;
        let a = 1. - c - b;
        (3. * a * s + 2. * b) * s + c
    };
    // Newton a partir de s = t, com bisseção se a derivada sumir.
    let mut s = t;
    for _ in 0..8 {
        let error = curve(x1, x2, s) - t;
        if error.abs() < 1e-5 {
            return curve(y1, y2, s);
        }
        let d = slope(x1, x2, s);
        if d.abs() < 1e-6 {
            break;
        }
        s -= error / d;
    }
    let (mut lo, mut hi) = (0., 1.);
    s = t;
    for _ in 0..20 {
        let x = curve(x1, x2, s);
        if (x - t).abs() < 1e-5 {
            break;
        }
        if x < t {
            lo = s;
        } else {
            hi = s;
        }
        s = (lo + hi) / 2.;
    }
    curve(y1, y2, s)
}

/// A curva padrão das transições do Tailwind: `cubic-bezier(0.4, 0, 0.2, 1)`.
pub fn ease(t: f32) -> f32 {
    cubic_bezier(0.4, 0., 0.2, 1., t)
}

/// A queda de fonte do Chrome no Windows para os símbolos de tecla (`⌘`,
/// `⌃`, `⇧`, `⌥`), que não existem na Cal Sans nem na Arial do
/// `fontSans Fallback` do coss: o Chrome desenha com a Cambria Math
/// (avanços medidos no site a 12 px: 13,16, 6,65 e 7,13 px, os da Cambria),
/// e a queda do sistema do DirectWrite escolheria a Segoe UI Symbol (9,67 px
/// para o `⌘`).
pub fn symbol_fallbacks() -> crate::kit::FontFallbacks {
    crate::kit::FontFallbacks::from_fonts(vec!["Cambria Math".into()])
}

/// `duration-150`, a duração padrão das transições do Tailwind.
pub const TRANSITION: std::time::Duration = std::time::Duration::from_millis(150);

/// `ease`, a curva padrão do CSS quando a transição não diz qual
/// (`[transition:translate_.15s]`): `cubic-bezier(0.25, 0.1, 0.25, 1)`.
pub fn css_ease(t: f32) -> f32 {
    cubic_bezier(0.25, 0.1, 0.25, 1., t)
}

/// Uma propriedade com `transition` do CSS: ao mudar o alvo, parte do valor
/// em que está (uma troca no meio volta dali), espera o `delay` e anda pela
/// curva em `duration`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Transition {
    from: f32,
    to: f32,
    start: std::time::Instant,
    delay: std::time::Duration,
    duration: std::time::Duration,
    curve: fn(f32) -> f32,
}

impl Transition {
    /// Parada em `value`, sem animar (a primeira aparição).
    pub(crate) fn at(
        value: f32,
        duration: std::time::Duration,
        delay: std::time::Duration,
        curve: fn(f32) -> f32,
    ) -> Self {
        Self {
            from: value,
            to: value,
            start: crate::clock::instant(),
            delay,
            duration,
            curve,
        }
    }

    pub(crate) fn value(&self, now: std::time::Instant) -> f32 {
        let elapsed = now.saturating_duration_since(self.start);
        if elapsed < self.delay {
            return self.from;
        }
        let t = (elapsed - self.delay).as_secs_f32() / self.duration.as_secs_f32().max(1e-3);
        if t >= 1. {
            self.to
        } else {
            self.from + (self.to - self.from) * (self.curve)(t)
        }
    }

    /// Muda o alvo; não faz nada se já é este.
    pub(crate) fn set(&mut self, to: f32, now: std::time::Instant) {
        if self.to != to {
            self.from = self.value(now);
            self.to = to;
            self.start = now;
        }
    }

    /// Como [`Self::set`], ou já no alvo, sem animar, com `reduce` (o
    /// `motion-reduce:transition-none`).
    pub(crate) fn set_motion(&mut self, to: f32, now: std::time::Instant, reduce: bool) {
        if reduce {
            self.from = to;
            self.to = to;
            self.start = now;
        } else {
            self.set(to, now);
        }
    }

    /// Ainda andando (ou esperando o `delay`) em `now`.
    pub(crate) fn running(&self, now: std::time::Instant) -> bool {
        self.from != self.to
            && now.saturating_duration_since(self.start) < self.delay + self.duration
    }
}

/// Superfície flutuante do coss ui (Tooltip, Popover, Menu): `border
/// bg-popover` com o reflexo de 1 px, no raio indicado.
pub fn popup_surface(theme: &Theme, radius: f32, shadows: Vec<BoxShadow>) -> Div {
    use crate::kit::ParentElement as _;
    div()
        .relative()
        .flex()
        .rounded(px(radius))
        .border_1()
        .border_color(theme.border)
        .bg(theme.popover)
        .text_color(theme.popover_foreground)
        .shadow(shadows)
        .child(edge_highlight(theme, radius, 0.04))
}

/// A superfície do Menu (`rounded-lg border bg-popover shadow-lg/5`), sem o
/// menu: o título de um grupo enquanto é arrastado.
pub(crate) fn menu_surface(theme: &Theme) -> Div {
    floating_surface(theme, crate::theme::radius::LG)
}

/// A mesma superfície com outro raio: a roda do [`crate::RadialMenu`].
pub(crate) fn floating_surface(theme: &Theme, radius: f32) -> Div {
    popup_surface(theme, radius, shadow_lg(0.05))
}

/// A opacidade do fundo de uma superfície flutuante translúcida.
/// O menor passo de 0,02 com contraste de texto (4,5:1) sobre branco e sobre
/// preto, nos dois temas, também na linha destacada (teste abaixo).
pub(crate) const TRANSLUCENT: f32 = 0.66;
/// `backdrop-blur-sm`.
pub(crate) const TRANSLUCENT_BLUR: f32 = 8.;

/// Desfoca o que está atrás de `this`, em px; 0 não desfoca.
pub(crate) fn blur_behind(this: Div, blur: f32) -> Div {
    if blur > 0. {
        this.backdrop_blur(px(blur))
    } else {
        this
    }
}

/// A caixa nos pixels do monitor, com a espessura que ela teria em qualquer lugar.
pub(crate) fn on_pixels(
    bounds: crate::kit::Bounds<crate::kit::Pixels>,
    scale: f32,
) -> crate::kit::Bounds<crate::kit::Pixels> {
    let snap = |v: crate::kit::Pixels| px((f32::from(v) * scale).round() / scale);
    let (left, right) = (snap(bounds.left()), snap(bounds.right()));
    let top = snap(bounds.top());
    crate::kit::Bounds::from_corners(
        point(left, top),
        point(right, top + snap(bounds.size.height)),
    )
}

/// Pinta `bar` ([`on_pixels`]) só entre as colunas `from` e `to`, em pixels do
/// monitor a partir da esquerda dela. O GPUI arredonda um recorte para fora: a
/// borda vai um quarto de pixel para dentro, para ele parar exatamente ali.
pub(crate) fn clip_columns(
    window: &mut crate::kit::Window,
    bar: crate::kit::Bounds<crate::kit::Pixels>,
    (from, to): (f32, f32),
    paint: impl FnOnce(&mut crate::kit::Window),
) {
    let scale = window.scale_factor();
    let bounds = crate::kit::Bounds::from_corners(
        point(bar.left() + px((from + 0.25) / scale), bar.top()),
        point(bar.left() + px((to - 0.25) / scale), bar.bottom()),
    );
    window.with_content_mask(Some(crate::kit::ContentMask { bounds }), paint);
}

/// A superfície flutuante num contorno qualquer (uma ou mais curvas fechadas):
/// `bg-popover` e a borda de 1 px. `edge` é o mesmo contorno meio pixel para dentro, por onde passa a borda.
pub(crate) fn paint_floating_shape(
    paint: FloatingPaint,
    fill: &[Vec<crate::kit::Point<crate::kit::Pixels>>],
    edge: &[Vec<crate::kit::Point<crate::kit::Pixels>>],
    window: &mut crate::kit::Window,
) {
    FloatingShape::new(fill, edge, paint.border_width).paint(paint, window);
}

/// Os traçados prontos de [`paint_floating_shape`], para uma forma que não muda de
/// um quadro para o outro.
pub(crate) struct FloatingShape {
    fill: Option<crate::kit::Path>,
    edge: Option<crate::kit::Path>,
}

impl FloatingShape {
    /// `edge` é o meio do traço, que tem `width` de espessura.
    pub(crate) fn new(
        fill: &[Vec<crate::kit::Point<crate::kit::Pixels>>],
        edge: &[Vec<crate::kit::Point<crate::kit::Pixels>>],
        width: f32,
    ) -> Self {
        use crate::kit::PathBuilder;
        let build = |mut path: PathBuilder, curves: &[Vec<_>]| {
            for points in curves {
                path.add_polygon(points, true);
            }
            path.build().ok().filter(|_| !curves.is_empty())
        };
        Self {
            fill: build(PathBuilder::fill(), fill),
            edge: (width > 0.)
                .then(|| build(PathBuilder::stroke(px(width)), edge))
                .flatten(),
        }
    }

    pub(crate) fn paint(&self, paint: FloatingPaint, window: &mut crate::kit::Window) {
        for (path, color) in [(&self.fill, paint.fill), (&self.edge, paint.border)] {
            if let Some(path) = path {
                window.paint_path(path.clone(), color);
            }
        }
    }
}

/// As cores de uma superfície flutuante: as do Menu, ou as que o app pediu.
#[derive(Clone, Copy)]
pub(crate) struct FloatingPaint {
    pub(crate) fill: Hsla,
    pub(crate) border: Hsla,
    pub(crate) border_width: f32,
}

impl FloatingPaint {
    /// `border bg-popover`.
    pub(crate) fn new(theme: &Theme) -> Self {
        Self {
            fill: theme.popover,
            border: theme.border,
            border_width: 1.,
        }
    }

    /// Estas cores na superfície `this`.
    pub(crate) fn apply(self, this: Div) -> Div {
        this.bg(self.fill)
            .border(px(self.border_width))
            .border_color(self.border)
    }
}

/// A sombra das superfícies flutuantes do coss (`shadow-lg/5` do Menu e do
/// Popover) em volta de um elemento que já tem a superfície dele: o cartão de
/// uma lista enquanto é arrastado.
pub(crate) fn lifted(radius: f32) -> Div {
    div().w_full().rounded(px(radius)).shadow(shadow_lg(0.05))
}

/// O anel de foco do Button (`ring-2 ring-ring ring-offset-1
/// ring-offset-background`): 2 px de `ring` afastados 1 px. Única cópia; o
/// Item usa a mesma.
pub fn focus_ring(theme: &Theme) -> Vec<BoxShadow> {
    focus_ring_at(theme, 1.)
}

/// [`focus_ring`] no meio do `transition-shadow`: em `t` (0 a 1) a sombra
/// tem `t` da largura e da opacidade, como o navegador interpola o
/// `box-shadow` a partir de nenhum.
pub fn focus_ring_at(theme: &Theme, t: f32) -> Vec<BoxShadow> {
    let ring = |color: crate::kit::Hsla, spread: f32| BoxShadow {
        color: crate::theme::with_alpha(color, t),
        offset: point(px(0.), px(0.)),
        blur_radius: px(0.),
        spread_radius: px(spread * t),
        inset: false,
    };
    vec![ring(theme.ring, 3.), ring(theme.background, 1.)]
}

/// `focus-visible:ring-2` sem afastamento (o anel do `SidebarMenuAction`):
/// 2 px na cor `color`, encostados no elemento.
pub fn ring_2(color: crate::kit::Hsla) -> Vec<BoxShadow> {
    ring_2_at(color, 1.)
}

/// [`ring_2`] no meio do `transition-[box-shadow]` (o anel do `TabsTab`): em
/// `t` (0 a 1) a sombra tem `t` da largura e da opacidade.
pub fn ring_2_at(color: crate::kit::Hsla, t: f32) -> Vec<BoxShadow> {
    vec![BoxShadow {
        color: crate::theme::with_alpha(color, t),
        offset: point(px(0.), px(0.)),
        blur_radius: px(0.),
        spread_radius: px(2. * t),
        inset: false,
    }]
}

/// `ring-[3px]` sem afastamento (o `has-focus-visible:ring-[3px]
/// ring-ring/24` do polegar do Slider) no meio do `transition-[box-shadow]`:
/// em `t` (0 a 1) a sombra tem `t` da largura e da opacidade. `scale` é o
/// `scale` do elemento, que aumenta a sombra junto.
pub fn ring_3_at(color: crate::kit::Hsla, t: f32, scale: f32) -> Vec<BoxShadow> {
    vec![BoxShadow {
        color: crate::theme::with_alpha(color, t),
        offset: point(px(0.), px(0.)),
        blur_radius: px(0.),
        spread_radius: px(3. * t * scale),
        inset: false,
    }]
}

/// `ring-2 ring-inset`: 2 px na cor `color` por dentro do elemento (o anel
/// da viewport da `ChatConversation`).
pub fn ring_2_inset(color: crate::kit::Hsla) -> Vec<BoxShadow> {
    vec![BoxShadow {
        color,
        offset: point(px(0.), px(0.)),
        blur_radius: px(0.),
        spread_radius: px(2.),
        inset: true,
    }]
}

/// O anel por dentro da borda ([`ring_2_inset`]) numa linha de lista em foco.
pub(crate) fn focused_row<E: Styled>(this: E, theme: &Theme) -> E {
    this.shadow(ring_2_inset(theme.ring))
}

/// Aplica sombras de foco já montadas no foco pelo teclado (`focus-visible:`).
pub fn focus_visible_shadows<E: crate::kit::InteractiveElement>(
    this: E,
    shadows: Vec<BoxShadow>,
) -> E {
    this.focus_visible(move |style| style.shadow(shadows.clone()))
}

/// Aplica [`focus_ring`] no foco pelo teclado (`focus-visible:`).
pub fn focus_visible_ring<E: crate::kit::InteractiveElement>(this: E, theme: &Theme) -> E {
    let ring = focus_ring(theme);
    this.focus_visible(move |style| style.shadow(ring.clone()))
}

/// O anel do foco sempre à vista: o pedaço de um link que continua noutra linha, com o
/// foco no primeiro.
pub(crate) fn ringed<E: Styled>(this: E, theme: &Theme) -> E {
    this.shadow(focus_ring(theme))
}

/// `tabular-nums` do Tailwind (`font-variant-numeric: tabular-nums`): todos
/// os algarismos com a mesma largura (recurso `tnum` da fonte), para contagens
/// e números que mudam não sacudirem o que está ao lado. Use com
/// `.font_features(style::tabular_nums())`.
pub fn tabular_nums() -> crate::kit::FontFeatures {
    crate::kit::FontFeatures(std::sync::Arc::new(vec![("tnum".into(), 1)]))
}

/// Um emoji numa linha de texto, posto como o navegador o põe: desenhado com
/// a fonte colorida de emoji do sistema ([`crate::EMOJI_FONT`]), mas assentado
/// na linha de base da fonte do texto ([`crate::FONT_SANS`]).
///
/// O CSS mede a caixa da linha pela primeira fonte da pilha e só pega o
/// desenho do emoji da fonte de reserva. O GPUI mede pela fonte da própria
/// caixa: com a fonte de emoji na caixa, a linha de base cai em outra altura
/// e o emoji desce (comparação de pixels de 28/11/2026: ~1 px no chip de
/// reação e no seletor). Aqui a diferença entre as duas linhas de base é
/// medida pelo próprio GPUI (`layout_line`, as mesmas medidas que ele usa
/// para pintar) e o emoji sobe ou desce por ela.
pub fn emoji(
    text: impl Into<crate::kit::SharedString>,
    font_size: f32,
    line_height: f32,
    window: &crate::kit::Window,
) -> Div {
    use crate::kit::{TextRun, black, font};
    let text = text.into();
    let size = px(font_size);
    let line = px(line_height);
    let baseline = |family: &'static str, sample: &str| {
        let run = TextRun {
            len: sample.len(),
            font: font(family),
            color: black(),
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let layout = window.text_system().layout_line(sample, size, &[run], None);
        (line - layout.ascent - layout.descent) / 2. + layout.ascent
    };
    let shift = baseline(crate::FONT_SANS, "0") - baseline(crate::EMOJI_FONT, &text);
    div()
        .flex()
        .relative()
        .top(shift)
        // gpui: a fonte colorida na caixa (a de reserva do sistema pode ser
        // monocromática para `❤️`); o deslocamento acima repõe a linha de base.
        .font_family(crate::EMOJI_FONT)
        .text_size(size)
        .line_height(line)
        .child(text)
}

/// Uma mudança num estado que o app guarda (`Entity`) refaz a view em que o
/// componente está, também quando ela fica em cache e não o observa. Um estado do
/// próprio componente (`use_keyed_state`) já faz isso.
pub(crate) fn watch<T: 'static>(
    state: &crate::kit::Entity<T>,
    window: &mut crate::kit::Window,
    cx: &mut crate::kit::App,
) {
    struct Watch {
        _subscription: crate::kit::Subscription,
    }
    let id = crate::kit::ElementId::NamedInteger("coss-watch".into(), state.entity_id().as_u64());
    window.use_keyed_state(id, cx, |_, cx: &mut crate::kit::Context<Watch>| Watch {
        _subscription: cx.observe(state, |_, _, cx| cx.notify()),
    });
}

#[cfg(test)]
mod tests {
    use super::cubic_bezier;

    #[test]
    fn cubic_bezier_matches_css_endpoints_and_linear() {
        assert_eq!(cubic_bezier(0.4, 0., 0.2, 1., 0.), 0.);
        assert!((cubic_bezier(0.4, 0., 0.2, 1., 1.) - 1.).abs() < 1e-4);
        for t in [0.1, 0.25, 0.5, 0.9] {
            assert!((cubic_bezier(0., 0., 1., 1., t) - t).abs() < 1e-3);
        }
        // Valor de referência do Chrome para `ease` (0.25, 0.1, 0.25, 1) em 50%.
        assert!((cubic_bezier(0.25, 0.1, 0.25, 1., 0.5) - 0.8024).abs() < 2e-3);
    }
}

#[cfg(test)]
mod contrast_tests {
    use super::*;
    use crate::kit::Rgba;

    fn over(top: Hsla, alpha: f32, under: [f32; 3]) -> [f32; 3] {
        let top = Rgba::from(top);
        let a = top.a * alpha;
        [top.r, top.g, top.b]
            .into_iter()
            .zip(under)
            .map(|(t, u)| t * a + u * (1. - a))
            .collect::<Vec<_>>()
            .try_into()
            .unwrap()
    }

    fn luminance(color: [f32; 3]) -> f32 {
        let [r, g, b] = color.map(|c| {
            if c <= 0.04045 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        });
        0.2126 * r + 0.7152 * g + 0.0722 * b
    }

    /// O texto de uma superfície translúcida se lê sobre qualquer fundo.
    #[test]
    fn translucent_text_keeps_its_contrast() {
        for theme in [Theme::light(), Theme::dark()] {
            for under in [[0.; 3], [1.; 3]] {
                let surface = over(theme.popover, TRANSLUCENT, under);
                let lit = over(theme.accent, 1., surface);
                for (fg, bg) in [(theme.foreground, surface), (theme.accent_foreground, lit)] {
                    let (a, b) = (luminance(over(fg, 1., bg)), luminance(bg));
                    let ratio = (a.max(b) + 0.05) / (a.min(b) + 0.05);
                    assert!(
                        ratio >= 4.5,
                        "escuro: {}, atrás {under:?}: {ratio}",
                        theme.is_dark
                    );
                }
            }
        }
    }
}
