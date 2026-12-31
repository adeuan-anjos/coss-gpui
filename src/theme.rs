//! Cores e raios do coss ui (`packages/ui/src/styles/globals.css`), claro e escuro.
//!
//! As cores base são as do Tailwind CSS v4 usadas pelo coss; misturas
//! `color-mix(in srgb, …)` e transparências `--alpha(…)` foram calculadas
//! para valores fixos.

use crate::kit::{App, Global, Hsla, Rgba, WindowAppearance, hsla, rgb};

/// Tokens de cor do coss ui. Cada campo corresponde à variável CSS indicada.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Theme {
    pub is_dark: bool,
    /// `--background`
    pub background: Hsla,
    /// `--foreground`
    pub foreground: Hsla,
    /// `--card`
    pub card: Hsla,
    /// `--card-foreground`
    pub card_foreground: Hsla,
    /// `--popover`
    pub popover: Hsla,
    /// `--popover-foreground`
    pub popover_foreground: Hsla,
    /// `--primary`
    pub primary: Hsla,
    /// `--primary-foreground`
    pub primary_foreground: Hsla,
    /// `--secondary`
    pub secondary: Hsla,
    /// `--secondary-foreground`
    pub secondary_foreground: Hsla,
    /// `--muted`
    pub muted: Hsla,
    /// `--muted-foreground`
    pub muted_foreground: Hsla,
    /// `--accent` (fundo de hover)
    pub accent: Hsla,
    /// `--accent-foreground`
    pub accent_foreground: Hsla,
    /// `--destructive`
    pub destructive: Hsla,
    /// `--destructive-foreground`
    pub destructive_foreground: Hsla,
    /// `--info`
    pub info: Hsla,
    /// `--info-foreground`
    pub info_foreground: Hsla,
    /// `--success`
    pub success: Hsla,
    /// `--success-foreground`
    pub success_foreground: Hsla,
    /// `--warning`
    pub warning: Hsla,
    /// `--warning-foreground`
    pub warning_foreground: Hsla,
    /// `--border`
    pub border: Hsla,
    /// `--input`
    pub input: Hsla,
    /// `--ring`
    pub ring: Hsla,
    /// `--sidebar`
    pub sidebar: Hsla,
    /// `--sidebar-foreground`
    pub sidebar_foreground: Hsla,
    /// `--sidebar-accent`
    pub sidebar_accent: Hsla,
    /// `--sidebar-accent-foreground`
    pub sidebar_accent_foreground: Hsla,
    /// `--sidebar-border`
    pub sidebar_border: Hsla,
    /// `--sidebar-ring` (`neutral-400` nos dois temas)
    pub sidebar_ring: Hsla,
    /// `--code`
    pub code: Hsla,
    /// As séries de um gráfico, na ordem (extensão: ver [`crate::chart`]). Não
    /// são os `--chart-N` do coss, que não se distinguem: no claro, o 4 e o 5
    /// são dois âmbares, e cada um muda de matiz de um tema para o outro. Aqui
    /// a mesma série tem o mesmo matiz nos dois temas, as quatro primeiras se
    /// separam duas a duas e as vizinhas também nos dois daltonismos comuns
    /// (vermelho e verde).
    pub series: [Hsla; 6],
}

impl Global for Theme {}

/// Raios: `--radius` = 0,625 rem = 10 px.
pub mod radius {
    /// `--radius-sm` (`--radius` − 4 px)
    pub const SM: f32 = 6.;
    /// `--radius-md` (`--radius` − 2 px)
    pub const MD: f32 = 8.;
    /// `--radius-lg` (`--radius`)
    pub const LG: f32 = 10.;
    /// `--radius-xl` (`--radius` + 4 px)
    pub const XL: f32 = 14.;
}

/// Tailwind CSS v4 (`neutral-*`, `red-*`, `blue-*`, `emerald-*`, `amber-*`,
/// `sky-*`, `white`, `black`) em sRGB.
pub mod palette {
    /// Cor nativa de hover do botão Fechar do Windows 11.
    pub const WINDOW_CLOSE_HOVER: u32 = 0xc42b1c;
    pub const WHITE: u32 = 0xffffff;
    pub const BLACK: u32 = 0x000000;
    pub const NEUTRAL_50: u32 = 0xfafafa;
    pub const NEUTRAL_100: u32 = 0xf5f5f5;
    pub const NEUTRAL_400: u32 = 0xa1a1a1;
    pub const NEUTRAL_500: u32 = 0x737373;
    pub const NEUTRAL_800: u32 = 0x262626;
    pub const NEUTRAL_950: u32 = 0x0a0a0a;
    pub const RED_400: u32 = 0xff6467;
    pub const RED_500: u32 = 0xfb2c36;
    pub const RED_700: u32 = 0xc10007;
    pub const SKY_400: u32 = 0x00bcff;
    pub const SKY_600: u32 = 0x0084d1;
    pub const BLUE_400: u32 = 0x51a2ff;
    pub const BLUE_500: u32 = 0x2b7fff;
    pub const BLUE_700: u32 = 0x1447e6;
    pub const EMERALD_400: u32 = 0x00d492;
    pub const EMERALD_500: u32 = 0x00bc7d;
    pub const EMERALD_700: u32 = 0x007a55;
    pub const AMBER_400: u32 = 0xffb900;
    pub const AMBER_500: u32 = 0xfe9a00;
    pub const AMBER_700: u32 = 0xbb4d00;
    pub const AMBER_600: u32 = 0xe17100;
    pub const BLUE_600: u32 = 0x155dfc;
    pub const ORANGE_500: u32 = 0xff6900;
    pub const ORANGE_600: u32 = 0xf54900;
    pub const PINK_500: u32 = 0xf6339a;
    pub const TEAL_600: u32 = 0x009689;
    pub const VIOLET_400: u32 = 0xa684ff;
}

/// [`Theme::series`]; só o laranja muda de passo entre os temas.
fn series(orange: u32) -> [Hsla; 6] {
    use palette::*;
    [BLUE_600, orange, TEAL_600, VIOLET_400, PINK_500, AMBER_600].map(solid)
}

/// A luminância relativa do WCAG de uma cor opaca.
pub(crate) fn luminance(color: Hsla) -> f32 {
    let color = crate::kit::Rgba::from(color);
    let [r, g, b] = [color.r, color.g, color.b].map(|c| {
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    });
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

/// O texto que mais se lê sobre `color`, opaca: preto ou branco, nos dois temas,
/// porque a cor de baixo é de quem usa. Preto de verdade: com o quase preto do
/// coss, um cinza médio não teria nenhum com 4,5:1.
pub(crate) fn text_on(color: Hsla) -> Hsla {
    let bottom = luminance(color);
    let (dark, light) = (crate::kit::black(), solid(palette::WHITE));
    let ratio = |text: Hsla| {
        let text = luminance(text);
        (text.max(bottom) + 0.05) / (text.min(bottom) + 0.05)
    };
    if ratio(dark) >= ratio(light) {
        dark
    } else {
        light
    }
}

/// `color-mix(in srgb, a p, b)` com cores opacas.
fn mix(a: Hsla, p: f32, b: Hsla) -> Hsla {
    let (a, b): (Rgba, Rgba) = (a.into(), b.into());
    Rgba {
        r: a.r * p + b.r * (1. - p),
        g: a.g * p + b.g * (1. - p),
        b: a.b * p + b.b * (1. - p),
        a: 1.,
    }
    .into()
}

/// Cor no ponto `t` de uma transição de `from` para `to`, como o navegador
/// interpola `background-color`: em sRGB com alfa pré-multiplicado.
pub(crate) fn lerp_color(from: Hsla, to: Hsla, t: f32) -> Hsla {
    let (a, b): (Rgba, Rgba) = (from.into(), to.into());
    let alpha = a.a + (b.a - a.a) * t;
    if alpha <= 0. {
        return hsla(0., 0., 0., 0.);
    }
    let channel = |ca: f32, cb: f32| (ca * a.a + (cb * b.a - ca * a.a) * t) / alpha;
    Rgba {
        r: channel(a.r, b.r),
        g: channel(a.g, b.g),
        b: channel(a.b, b.b),
        a: alpha,
    }
    .into()
}

/// Composição alfa (`top` sobre `bottom`) em sRGB, como os navegadores fazem.
pub fn over(top: Hsla, bottom: Hsla) -> Hsla {
    let (t, b): (Rgba, Rgba) = (top.into(), bottom.into());
    let a = t.a + b.a * (1. - t.a);
    if a <= 0. {
        return hsla(0., 0., 0., 0.);
    }
    let channel = |tc: f32, bc: f32| (tc * t.a + bc * b.a * (1. - t.a)) / a;
    Rgba {
        r: channel(t.r, b.r),
        g: channel(t.g, b.g),
        b: channel(t.b, b.b),
        a,
    }
    .into()
}

/// Opacidade de grupo (`opacity` do CSS) pré-calculada: a camada já composta
/// `color`, com opacidade `opacity`, sobre a superfície opaca `surface`.
///
/// O GPUI aplica `opacity` a cada camada (fundo, borda, texto) separadamente,
/// e camadas sobrepostas ficam mais fortes que no navegador, que compõe o
/// elemento inteiro e só então aplica a opacidade uma vez.
pub fn group_opacity(color: Hsla, opacity: f32, surface: Hsla) -> Hsla {
    let flat = over(color, surface);
    mix(flat, opacity, surface)
}

/// A menor opacidade de uma tinta: abaixo disso não se vê.
const FAINT: f32 = 1. / 64.;

/// Um texto, um ícone ou uma borda num elemento com opacidade de grupo, sobre o fundo
/// dele (`bg`) já pintado com a mesma opacidade: `with_alpha(bg, opacity)`, que é exato
/// sobre qualquer superfície. Para a tinta, a cor de trás ainda conta: sobre `surface` o
/// resultado é o do navegador, e noutra superfície o erro é o menor que dá, no máximo o
/// que a opacidade deixa passar da diferença entre as duas.
pub(crate) fn faded_ink(ink: Hsla, bg: Hsla, opacity: f32, surface: Hsla) -> Hsla {
    if ink.a <= 0. {
        return ink;
    }
    let own = bg.a;
    let flat = over(bg, surface);
    let (ink, flat, surface): (Rgba, Rgba, Rgba) = (ink.into(), flat.into(), surface.into());
    let channels = |f: &dyn Fn(f32, f32, f32) -> f32| {
        [
            f(ink.r, flat.r, surface.r),
            f(ink.g, flat.g, surface.g),
            f(ink.b, flat.b, surface.b),
        ]
    };
    // O que está pintado embaixo, e quanto a tinta tem de mudar nele.
    let under = channels(&|_, flat, surface| flat * opacity + surface * (1. - opacity));
    let change = channels(&|ink_c, flat, _| (ink_c - flat) * ink.a * opacity);
    // Quanto da tinta deixa passar o mesmo que no navegador; mais que isso, só se a cor
    // não existir com tão pouco.
    let through = opacity * (1. - own);
    // Uma borda da cor do próprio fundo não muda nada, mas continua lá.
    let least = (ink.a * through / (through + 1. - opacity)).max(FAINT.min(ink.a));
    let alpha = under
        .iter()
        .zip(&change)
        .map(|(under, change)| match *change > 0. {
            true => change / (1. - under).max(f32::EPSILON),
            false => -change / under.max(f32::EPSILON),
        })
        .fold(least, f32::max)
        .min(1.);
    let [r, g, b] = std::array::from_fn(|ix| (under[ix] + change[ix] / alpha).clamp(0., 1.));
    Rgba { r, g, b, a: alpha }.into()
}

/// A mesma cor com a opacidade multiplicada: `bg-primary/90` é
/// `with_alpha(theme.primary, 0.9)`.
pub fn with_alpha(color: Hsla, factor: f32) -> Hsla {
    Hsla {
        a: color.a * factor,
        ..color
    }
}

pub(crate) fn solid(color: u32) -> Hsla {
    rgb(color).into()
}

/// `--alpha(var(--color-white | --color-black) / N%)`.
fn alpha(white: bool, opacity: f32) -> Hsla {
    hsla(0., 0., if white { 1. } else { 0. }, opacity)
}

impl Theme {
    /// `:root`
    pub fn light() -> Self {
        use palette::*;
        let sidebar = solid(NEUTRAL_50);
        Self {
            is_dark: false,
            background: solid(WHITE),
            foreground: solid(NEUTRAL_800),
            card: solid(WHITE),
            card_foreground: solid(NEUTRAL_800),
            popover: solid(WHITE),
            popover_foreground: solid(NEUTRAL_800),
            primary: solid(NEUTRAL_800),
            primary_foreground: solid(NEUTRAL_50),
            secondary: alpha(false, 0.04),
            secondary_foreground: solid(NEUTRAL_800),
            muted: alpha(false, 0.04),
            muted_foreground: mix(solid(NEUTRAL_500), 0.9, solid(BLACK)),
            accent: alpha(false, 0.04),
            accent_foreground: solid(NEUTRAL_800),
            destructive: solid(RED_500),
            destructive_foreground: solid(RED_700),
            info: solid(BLUE_500),
            info_foreground: solid(BLUE_700),
            success: solid(EMERALD_500),
            success_foreground: solid(EMERALD_700),
            warning: solid(AMBER_500),
            warning_foreground: solid(AMBER_700),
            border: alpha(false, 0.08),
            input: alpha(false, 0.10),
            ring: solid(NEUTRAL_400),
            sidebar,
            sidebar_foreground: mix(solid(NEUTRAL_800), 0.64, sidebar),
            sidebar_accent: alpha(false, 0.04),
            sidebar_accent_foreground: solid(NEUTRAL_800),
            sidebar_border: alpha(false, 0.06),
            sidebar_ring: solid(NEUTRAL_400),
            code: solid(WHITE),
            series: series(ORANGE_600),
        }
    }

    /// `.dark`
    pub fn dark() -> Self {
        use palette::*;
        let white = solid(WHITE);
        let background = mix(solid(NEUTRAL_950), 0.96, white);
        let sidebar = mix(solid(NEUTRAL_950), 0.97, white);
        Self {
            is_dark: true,
            background,
            foreground: solid(NEUTRAL_100),
            card: mix(background, 0.98, white),
            card_foreground: solid(NEUTRAL_100),
            popover: mix(background, 0.96, white),
            popover_foreground: solid(NEUTRAL_100),
            primary: solid(NEUTRAL_100),
            primary_foreground: solid(NEUTRAL_800),
            secondary: alpha(true, 0.04),
            secondary_foreground: solid(NEUTRAL_100),
            muted: alpha(true, 0.04),
            muted_foreground: mix(solid(NEUTRAL_500), 0.9, white),
            accent: alpha(true, 0.04),
            accent_foreground: solid(NEUTRAL_100),
            destructive: mix(solid(RED_500), 0.9, white),
            destructive_foreground: solid(RED_400),
            info: solid(BLUE_500),
            info_foreground: solid(BLUE_400),
            success: solid(EMERALD_500),
            success_foreground: solid(EMERALD_400),
            warning: solid(AMBER_500),
            warning_foreground: solid(AMBER_400),
            border: alpha(true, 0.06),
            input: alpha(true, 0.08),
            ring: solid(NEUTRAL_500),
            sidebar,
            sidebar_foreground: mix(solid(NEUTRAL_100), 0.64, sidebar),
            sidebar_accent: alpha(true, 0.04),
            sidebar_accent_foreground: solid(NEUTRAL_100),
            sidebar_border: alpha(true, 0.05),
            sidebar_ring: solid(NEUTRAL_400),
            code: mix(background, 0.98, white),
            series: series(ORANGE_500),
        }
    }

    pub fn for_appearance(appearance: WindowAppearance) -> Self {
        match appearance {
            WindowAppearance::Dark | WindowAppearance::VibrantDark => Self::dark(),
            WindowAppearance::Light | WindowAppearance::VibrantLight => Self::light(),
        }
    }

    /// Define o tema global conforme a aparência (claro/escuro).
    pub fn apply(appearance: WindowAppearance, cx: &mut App) {
        cx.set_global(Self::for_appearance(appearance));
    }

    /// Define o tema global claro ou escuro, independente do sistema.
    pub fn set_dark(dark: bool, cx: &mut App) {
        cx.set_global(if dark { Self::dark() } else { Self::light() });
    }
}

/// Acesso ao tema atual: `cx.theme()`.
pub trait ActiveTheme {
    fn theme(&self) -> &Theme;
}

impl ActiveTheme for App {
    fn theme(&self) -> &Theme {
        self.global::<Theme>()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: Hsla, b: Hsla, limit: f32) -> bool {
        let (a, b): (Rgba, Rgba) = (a.into(), b.into());
        let far = [a.r - b.r, a.g - b.g, a.b - b.b];
        far.iter().all(|d| d.abs() * 255. <= limit)
    }

    /// Fundo, borda e tinta de botões de verdade, nos dois temas.
    fn looks(theme: &Theme) -> Vec<(Hsla, Hsla, Hsla)> {
        let clear = with_alpha(theme.border, 0.);
        vec![
            (theme.primary, theme.primary, theme.primary_foreground),
            (theme.secondary, clear, theme.secondary_foreground),
            (theme.destructive, theme.destructive, solid(0xffffff)),
            (with_alpha(theme.input, 0.32), theme.input, theme.foreground),
            (theme.popover, theme.input, theme.foreground),
            (clear, theme.input, with_alpha(theme.foreground, 0.8)),
        ]
    }

    /// Exata sobre a superfície dada; noutra, o erro fica só na tinta, e nunca passa do
    /// que o elemento inteiro errava com a cor pronta.
    #[test]
    fn a_faded_element_hardly_depends_on_the_surface() {
        const OPACITY: f32 = 0.64;
        for theme in [Theme::light(), Theme::dark()] {
            for (bg, border, text) in looks(&theme) {
                for ink in [border, text] {
                    let own = faded_ink(ink, bg, OPACITY, theme.background);
                    let field = over(theme.input, theme.popover);
                    let blue = solid(0x3b82f6);
                    for surface in [theme.background, theme.popover, theme.card, field, blue] {
                        let faded = over(with_alpha(bg, OPACITY), surface);
                        assert!(close(faded, group_opacity(bg, OPACITY, surface), 0.6));
                        let whole = over(ink, over(bg, surface));
                        let want = group_opacity(whole, OPACITY, surface);
                        let (a, b): (Rgba, Rgba) = (surface.into(), theme.background.into());
                        let far = [a.r - b.r, a.g - b.g, a.b - b.b];
                        let far = far.iter().fold(0f32, |far, d| far.max(d.abs())) * 255.;
                        let limit = (1. - OPACITY) * far + 0.6;
                        assert!(
                            close(over(own, faded), want, limit),
                            "{bg:?} {ink:?} sobre {surface:?}"
                        );
                    }
                }
            }
        }
    }
}
