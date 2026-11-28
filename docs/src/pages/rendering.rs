//! Página "Browser vs GPUI": o que o navegador faz diferente e como o
//! coss-gpui compensa. Mantida junto com o código: toda compensação nova
//! entra aqui.

use crate::page::Block;

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Browser vs GPUI",
        description: "Where the browser and GPUI render differently, and how coss-gpui matches coss ui anyway.",
    },
    Block::Text(
        "coss-gpui ports the coss ui source, so sizes and colors come straight from it. Some CSS features have no direct GPUI equivalent or are drawn differently. This page lists each one and what the port does about it.",
    ),
    Block::H2("Measured against coss ui"),
    Block::Text(
        "Values read from the computed styles of coss.com/ui/docs/components/button in Chrome (device pixel ratio 2, dark theme), compared with `ButtonSize::metrics`:",
    ),
    Block::Table {
        head: &["Size", "Height", "Padding x", "Radius / text / icon"],
        rows: &[
            &["Xs", "24", "7", "8 / 12 / 14"],
            &["Sm", "28", "9", "10 / 14 / 16"],
            &["Default", "32", "11", "10 / 14 / 16"],
            &["Lg", "36", "13", "10 / 14 / 16"],
            &["Xl", "40", "15", "10 / 16 / 18"],
            &[
                "IconSm / Icon / IconLg",
                "28 / 32 / 36",
                "square",
                "10 / - / 16",
            ],
        ],
    },
    Block::Text(
        "All of them match. Icons are 16 px at 80% opacity with a -2 px margin, and disabled buttons use 64% opacity, as in the original. Theme colors match Chrome within ±1 per channel, the rounding of converting `lab()` and `oklch()` to 8-bit sRGB.",
    ),
    Block::H2("Opacity"),
    Block::Text(
        "In CSS, `opacity` applies to the element as a whole: the browser composes background, border and text first, then fades the result once. GPUI multiplies the alpha of each layer instead. Where layers overlap, the result is wrong: a disabled button shows a light ring where the border sits on the background, and its text looks washed out.",
    ),
    Block::Text(
        "coss-gpui computes the final colors itself with `theme::group_opacity` and paints them opaque. The math assumes the button sits on `--background`; use `Button::surface` when it sits on another color.",
    ),
    Block::Code(
        r#"// CSS: final = composed(element) * opacity + surface * (1 - opacity)
pub fn group_opacity(color: Hsla, opacity: f32, surface: Hsla) -> Hsla"#,
    ),
    Block::H2("Text antialiasing"),
    Block::Text(
        "Chrome draws the coss ui text with grayscale antialiasing. GPUI follows the Windows ClearType setting, which adds colored fringes to glyph edges. `coss_gpui::init` switches GPUI to grayscale (`TextRenderingMode::Grayscale`); an app can switch back after calling it.",
    ),
    Block::H2("Font"),
    Block::Text(
        "The coss ui docs use Cal Sans, in its `calsans-cossui` build (`CalSansVF`). The `@coss/style` preset for apps uses Inter. coss-gpui embeds the same Cal Sans file and registers it in `coss_gpui::init`; apply `coss_gpui::FONT_SANS` at the root of the window.",
    ),
    Block::Text(
        "Cal Sans is a variable font. Chrome sets its axes from CSS: `opsz` follows the text size in pixels (8 to 32), the other axes stay at their defaults and `wght` is the requested weight. Stock GPUI cannot set axes, so DirectWrite picked one of the named instances by itself: the default button label measured 40.06 px instead of 46.11 px.",
    ),
    Block::Text(
        "coss-gpui currently builds against a modified GPUI (see the README) that adds `FontVariations`, the counterpart of `font-variation-settings` and `font-optical-sizing`. Apply `coss_gpui::font_variations()` at the root with `FONT_SANS`. Three fixes were needed on Windows, each measured against Chrome:",
    ),
    Block::Bullets(&[
        "Instantiate the variable font like CSS: every axis at its default, `wght` from the weight, then explicit values.",
        "Automatic `opsz` in pixels, as browsers do. DirectWrite's own automatic optical sizing uses points (0.75 of the size), which made text about 1.5% wider.",
        "Kerning on by default. GPUI passed DirectWrite a typography with `liga`, `clig` and `calt` only, which turned `kern` off for every font.",
    ]),
    Block::Text(
        "A fourth fix removes a rounding: GPUI rounded every text width up to a whole logical pixel before layout, which already rounds up to device pixels. Result: rendered button widths equal Chrome's after pixel snapping at every size (140, 112, 132, 148 and 168 device pixels at 200%).",
    ),
    Block::Text(
        "What remains is the shaping engine. Chrome shapes with HarfBuzz and GPUI with DirectWrite; they disagree on a few kerning pairs of this font (for example `ut`: +60 units in HarfBuzz, 0 in DirectWrite), so a word can differ by up to 0.28 px before snapping. Run the docs with `COSS_DOCS_MEASURE=1` to print each label next to its Chrome width.",
    ),
    Block::H2("Pseudo-elements"),
    Block::Text(
        "The outline variants draw a 1 px reflection with a `before:` pseudo-element that sits over the border. GPUI has no pseudo-elements, so coss-gpui draws it as a 1 px inset shadow just inside the border. The difference is 4 to 6% opacity on one pixel row.",
    ),
    Block::H2("Focus ring"),
    Block::Text(
        "`ring-2 ring-offset-1` is a CSS box-shadow trick. coss-gpui draws it with two outer shadows: a 3 px ring in `--ring` under a 1 px ring in `--background`.",
    ),
    Block::H2("Edges"),
    Block::Text(
        "GPUI antialiases rounded corners with a signed distance field and a 1 px coverage ramp, close to Skia in Chrome. Corners only looked jagged on disabled buttons, where the border ring from the opacity problem above drew a lighter outline around the edge; computing group opacity fixed it.",
    ),
];
