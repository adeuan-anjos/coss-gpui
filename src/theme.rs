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
    /// `--popover`
    pub popover: Hsla,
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
    /// `--code`
    pub code: Hsla,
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

/// Tailwind CSS v4 (`neutral-*`, `red-*`, `white`, `black`) em sRGB.
mod palette {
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

fn solid(color: u32) -> Hsla {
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
            popover: solid(WHITE),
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
            border: alpha(false, 0.08),
            input: alpha(false, 0.10),
            ring: solid(NEUTRAL_400),
            sidebar,
            sidebar_foreground: mix(solid(NEUTRAL_800), 0.64, sidebar),
            sidebar_accent: alpha(false, 0.04),
            sidebar_accent_foreground: solid(NEUTRAL_800),
            sidebar_border: alpha(false, 0.06),
            code: solid(WHITE),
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
            popover: mix(background, 0.96, white),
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
            border: alpha(true, 0.06),
            input: alpha(true, 0.08),
            ring: solid(NEUTRAL_500),
            sidebar,
            sidebar_foreground: mix(solid(NEUTRAL_100), 0.64, sidebar),
            sidebar_accent: alpha(true, 0.04),
            sidebar_accent_foreground: solid(NEUTRAL_100),
            sidebar_border: alpha(true, 0.05),
            code: mix(background, 0.98, white),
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
