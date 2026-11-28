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
        "coss ui surfaces draw a 1 px reflection with a `before:` pseudo-element: an outer shadow `0 1px` (light) or `0 -1px` (dark) of a box inside the border, which only shows where it leaves that box, on top of the bottom or top border row. GPUI has no pseudo-elements.",
    ),
    Block::Bullets(&[
        "Input, Textarea, Input Group, Group text, Toggle, Tooltip, Popover, Menu, Frame panels and outline Items draw it as the top or bottom border of an absolute child shifted by 1 px (`style::edge_highlight`): the same pixel row as the browser, with a corner taper that differs by a fraction of a pixel.",
        "Button still draws it as a 1 px inset shadow just inside the border, one row from where the browser puts it; the difference is 4 to 6% opacity on one pixel row.",
    ]),
    Block::H2("Shadows under translucent surfaces"),
    Block::Text(
        "CSS clips an outer `box-shadow` to the outside of the element. GPUI paints the whole shadow shape under the element, so with a translucent background (the `bg-input/32` of dark-theme fields) a spread shadow would show through the inside. For a focused dark input, `ring-[3px] ring-ring/24` as a shadow would tint the whole field by about 20 levels per channel.",
    ),
    Block::Text(
        "The modified GPUI draws a shadow with spread but no blur or offset (every `ring-*`) as a hollow border outside the element, with the corner radius grown by the spread as CSS does (a 10 px radius with a 3 px ring gives a 13 px outer corner). Before, GPUI kept the element's radius, so rings looked tighter, and filled the inside. The small `shadow-xs/5` (black at 5%, 2 px blur) stays a regular shadow; under the dark fields it darkens the inside by less than one level.",
    ),
    Block::H2("Focus ring"),
    Block::Text(
        "Buttons: `ring-2 ring-offset-1` is drawn with two outer shadows, a 3 px ring in `--ring` under a 1 px ring in `--background`. Fields: `ring-[3px]` with `transition-shadow`, so the ring grows from 0 to 3 px in 150 ms. A text field matches `:focus-visible` whenever it is focused, by mouse or keyboard, so the field ring follows focus alone. Inside a Group the focused field's ring is painted above its neighbours (`z-1`) and below the separator (`z-2`), which GPUI does with deferred drawing since it has no `z-index`.",
    ),
    Block::H2("Group opacity in fields"),
    Block::Text(
        "Disabled fields and groups use GPUI's per-layer `opacity(0.64)` instead of precomputed colors. Their background is almost transparent (white at 2.5% in the dark theme, the page color in the light one), so overlapping layers differ from the browser's group opacity by at most one level per channel; measured on the disabled Input Group.",
    ),
    Block::H2("Masks"),
    Block::Bullets(&[
        "Scroll Area `scrollFade` uses `mask-image`. GPUI has no masks, so the fade is a gradient of the surface color painted over the content (`ScrollArea::surface`). On a plain surface the result is the same.",
        "Skeleton's shine is a three-stop gradient on a background fixed to the window. GPUI gradients have two stops, so the band is two layers: the shine rising to the middle, then the base color covering it again. Over the plain surface given by `Skeleton::surface` the result is identical.",
        "Avatar Group cuts a transparent gap out of each covered avatar with `mask-composite`. Here the avatar on top gets a ring in the surface color (`AvatarGroup::surface`). Same result on a plain surface; on images or gradients the ring shows.",
    ]),
    Block::H2("Clipping to rounded corners"),
    Block::Text(
        "`overflow: hidden` with `border-radius` clips to the rounded shape in the browser. GPUI clips to the rectangle, so a Scroll Area's content can reach into the corners by a pixel; content usually has padding and never gets there.",
    ),
    Block::H2("Animations"),
    Block::Text(
        "Tooltip and Popover fade with Tailwind's `duration-150` and `cubic-bezier(0.4, 0, 0.2, 1)` (`style::ease`, solved like the browser); the Tooltip also fades out. The original also scales from 98%; GPUI cannot scale elements, so only the opacity animates. The Menu popup has no transition in the original and appears at once. Switch thumbs follow `[transition:translate_.15s,…]` with CSS `ease`. Scroll Area scrollbars use the original timings: 100 ms to show, 150 ms to hide after a 300 ms delay.",
    ),
    Block::H2("Native controls"),
    Block::Bullets(&[
        "Textarea: Tailwind's preflight gives `<textarea>` `resize: vertical`, so Chrome draws its resize grip. coss-gpui draws the same two lines (measured in Chrome) and handles the drag; inside an Input Group there is none (`resize-none`).",
        "Menu and Popover scroll with `overflow-y-auto`, which on Windows is the native 15 px scrollbar beside the content. GPUI has none, so they use the Scroll Area with a gutter: the bar sits beside the rows and never covers them.",
    ]),
    Block::H2("Block layout"),
    Block::Text(
        "In a GPUI `div` without flex, a child takes the full width; a browser `<button>` is `inline-flex` and keeps its own size. Examples put buttons in a flex row where the original relies on that.",
    ),
    Block::H2("Letter spacing"),
    Block::Text(
        "GPUI has no `letter-spacing`. MenuShortcut's `tracking-widest` (0.1em) becomes a 1.2 px margin after each character, which keeps the width but places each glyph on its own run, without kerning between characters.",
    ),
    Block::H2("Fallback fonts"),
    Block::Text(
        "Cal Sans has no `⌘`, `⇧` or `⌃`. On Windows, Chrome draws them with Cambria (13.15 px for `⌘` at 12 px) and `⌫` with Segoe UI Symbol; DirectWrite's system fallback in GPUI picks Segoe UI Symbol for all four, so `⌘` is 9.67 px and a `⌘K` key is 3.4 px narrower than in the browser. A fallback list starting with Cambria Math would match these, but DirectWrite would then also send every other character Cal Sans lacks (Cyrillic, for example) to that serif font, so coss-gpui keeps the system fallback. On Windows, prefer `Ctrl`-style shortcuts anyway.",
    ),
    Block::H2("Text selection"),
    Block::Text(
        "coss ui does not style `::selection`, so the browser uses the system highlight color. coss-gpui selects text with `--info` at 32%, readable in both themes.",
    ),
    Block::H2("Nested scrolling"),
    Block::Text(
        "In the browser the wheel scrolls the innermost scrollable element, and only when it reaches its end does the page around it continue. Stock GPUI scrolled every container under the pointer at once. Our GPUI fork clamps the offset in the scroll listener and marks the event as consumed when the container moved, so an inner Scroll Area, Menu or Popover takes the wheel first.",
    ),
    Block::H2("Smooth wheel scrolling"),
    Block::Text(
        "Chrome animates each mouse-wheel notch: 100 px per notch (three 33.3 px lines), along an ease-in-out curve that lasts 200 ms up to 120 px and shrinks to 100 ms from 480 px, and a notch that arrives mid-animation continues from the current position at the current speed. Stock GPUI jumped three line heights (about 78 px with the default text) in a single frame, which reads as stutter. Our fork ports Chromium's `ScrollOffsetAnimationCurve` behind `smooth_wheel_scroll()`; Scroll Area turns it on, and so do the panes of this site; GPUI's `List` has it too (`List::smooth_wheel_scroll`). Keyboard scrolling uses the same curve with Chrome's constant 150 ms (`ScrollHandle::animate_offset_to`). Touchpad deltas stay immediate.",
    ),
    Block::H2("Text caret"),
    Block::Text(
        "Chrome draws the caret as tall as the font (18 px for 14 px Cal Sans), not as tall as the line. The editor in `gpui-base` drew it at 85% of the line height, and coss fields use the whole field height as line height (`leading-7.5`), which gave a 25.5 px caret. Our fork of `gpui-base` adds `set_caret_height`; fields use 18 px. Disabled fields also fade only once (64% for the whole field), and leave the Tab order like a disabled `<input>`.",
    ),
    Block::H2("Focus on outside clicks"),
    Block::Text(
        "A click on something that cannot take focus moves the browser's focus to the page body, so a focused field loses focus. GPUI keeps focus where it was. Input, Textarea and Input Group blur on a press outside them.",
    ),
    Block::H2("Labels"),
    Block::Text(
        "GPUI has no `<label for>` association. `Switch::label` and `Switch::label_layout` build the label with the switch, so clicking the text toggles it as in the browser.",
    ),
    Block::H2("Edges"),
    Block::Text(
        "GPUI antialiases rounded corners with a signed distance field and a 1 px coverage ramp, close to Skia in Chrome. Corners only looked jagged on disabled buttons, where the border ring from the opacity problem above drew a lighter outline around the edge; computing group opacity fixed it.",
    ),
];
