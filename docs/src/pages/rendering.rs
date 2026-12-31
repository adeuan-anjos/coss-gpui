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
        "coss-gpui paints the background of a disabled button at 64%, which is right on any surface: a dialog, a field, a card. The text, the icon and the border go over it, so their colors are computed to give the same result. That math assumes `--background` behind the button; on another color only the ink is slightly off, and `Button::surface` makes it exact.",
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
        "The coss ui docs use Cal Sans, in its `calsans-cossui` build (`CalSansVF`). The `@coss/style` preset for apps uses Inter. coss-gpui embeds the same Cal Sans file (v2.010, the version coss.com serves; v2.020 spaces some letters differently, up to 1 px per word) and registers it in `coss_gpui::init`; apply `coss_gpui::FONT_SANS` at the root of the window.",
    ),
    Block::Text(
        "Cal Sans is a variable font. Chrome sets its axes from CSS: `opsz` follows the text size in pixels (8 to 32), the other axes stay at their defaults and `wght` is the requested weight. Stock GPUI cannot set axes, so DirectWrite picked one of the named instances by itself: the default button label measured 40.06 px instead of 46.11 px.",
    ),
    Block::Text(
        "With the `gpui-anjos` feature, coss-gpui builds against a modified GPUI (see the README) that adds `FontVariations`, the counterpart of `font-variation-settings` and `font-optical-sizing`. Apply `coss_gpui::font_variations()` at the root with `FONT_SANS`. Three fixes were needed on Windows, each measured against Chrome:",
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
    Block::H2("Line height and line breaks"),
    Block::Text(
        "Two more fixes in the modified GPUI, found by the pixel comparison of the chat page (`tools/parity/inkdiff.mjs`). GPUI rounded the line height of text to the device pixel (21.7 px became 21.5 px at 200%), so a ten-line message ended 2 px above Chrome's; now each line advances by the exact height and only the glyphs land on whole pixels. And GPUI counted the space after the last word of a line toward its width, so a word that fit by less than a space moved to the next line; CSS lets that space hang past the edge, and so does GPUI now.",
    ),
    Block::Text(
        "Measured sizes stay exact too. GPUI rounded the measured size of every text up to the device pixel on both axes, so a text would not wrap inside its own width. A two-line message is 43.4 px, not 43.5 px, so a conversation no longer ends up taller than Chrome's; and a row of texts aligned to the end or centered (the composer hint, a tab list) no longer moves up to 1 px. Line breaking gets one device pixel of slack instead, which pixel snapping can take off the box.",
    ),
    Block::Text(
        "Where the baseline sits in a fractional line height: Chrome rounds the font's ascent and descent to device pixels and rounds the half-leading ((line height − ascent − descent) / 2) down, while GPUI centers the glyphs with the exact values. With a whole line height both agree; at `leading-[1.55]` (21.7 px, chat messages) GPUI's text sat about 1 px below Chrome's. `ChatMessageText` computes the difference from the font metrics and the scale factor (`chat::chrome_baseline_shift`) and moves only the painted text up; the line box keeps its height.",
    ),
    Block::Text(
        "`text-balance` (`text-wrap: balance`) is a style of the modified GPUI: `.text_balance()` keeps the number of lines of a wrapping text and narrows the width until the lines come out about the same length, as browsers do for texts up to six lines. Empty, Tooltip and the tooltip-style Popover use it, like their coss originals.",
    ),
    Block::Text(
        "GPUI rounds lengths written in code to the device pixel (`max_w(px(434.664))` becomes 434.5 at 200%). A text that fits its box by a fraction of a pixel in Chrome can then break one word earlier. The chat page compares its blocks at a site width where the grid gives whole pixels.",
    ),
    Block::Text(
        "A box narrower than a word: the browser never breaks inside a word, and a centered item of width 0 (`w-0 items-center`, the scale under the Slider in Form Integration) shows its number on one line, overflowing on both sides. GPUI broke the text between characters (\"10\" on two lines); those labels use `whitespace_nowrap`.",
    ),
    Block::H2("Icons and `currentColor`"),
    Block::Text(
        "Lucide icons are drawn with `stroke=\"currentColor\"`: in the browser an icon takes the text color of its parent, so the arrow of a primary button is dark. GPUI painted an SVG only with an explicit color; the modified GPUI now uses the surrounding text color when the SVG has none, and `Icon` without `color` follows it. Inside a `Button`, icons go through `Button::icon` or `Button::icon_sized`, which also apply the 80% opacity of `[&_svg]:opacity-80`.",
    ),
    Block::H2("Pseudo-elements"),
    Block::Text(
        "coss ui surfaces draw a 1 px reflection with a `before:` pseudo-element: an outer shadow `0 1px` (light) or `0 -1px` (dark) of a box inside the border, which only shows where it leaves that box, on top of the bottom or top border row. GPUI has no pseudo-elements.",
    ),
    Block::Bullets(&[
        "Every component draws the pseudo-element literally (`style::reflection`): an absolute `inset-0` child without background, with radius `r - 1` and the same unblurred outer shadow. The modified GPUI clips outer shadows to the outside of the element (below), so only the 1 px crescent past the box shows, tapering at the corners as in Chrome. Inside a Group the child loses the joined corners and reaches half a pixel past the joined side, as `before:-end-[0.5px]` does.",
        "Filled buttons keep their `inset-shadow-[0_1px_white/16%]` on the button itself, as in the original.",
        "The Slider thumb has only the light-theme shadow (`before:shadow-[0_1px_--theme(--color-black/4%)]`, no dark variant), so both themes draw the bottom crescent (`style::edge_shadow`).",
    ]),
    Block::H2("Shadows under translucent surfaces"),
    Block::Text(
        "CSS clips an outer `box-shadow` to the outside of the element. GPUI paints the whole shadow shape under the element, so with a translucent background (the `bg-input/32` of dark-theme fields) a spread shadow would show through the inside. For a focused dark input, `ring-[3px] ring-ring/24` as a shadow would tint the whole field by about 20 levels per channel.",
    ),
    Block::Text(
        "The modified GPUI draws a shadow with spread but no blur or offset (every `ring-*`) as a hollow border outside the element, with the corner radius grown by the spread as CSS does (a 10 px radius with a 3 px ring gives a 13 px outer corner). Before, GPUI kept the element's radius, so rings looked tighter, and filled the inside. The small `shadow-xs/5` (black at 5%, 2 px blur) stays a regular shadow, clipped to the outside of the field like any outer shadow.",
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
        "Avatar Group cuts a transparent gap out of each covered avatar with `mask-composite`. Here the avatar on top gets a ring in the surface color (`AvatarGroup::surface`). Same result on a plain surface; on images or gradients the ring shows.",
    ]),
    Block::H2("Gradients"),
    Block::Bullets(&[
        "Skeleton's shine is a three-stop gradient (transparent, highlight, transparent) on a background fixed to the window. GPUI gradients have two stops, so the band is two layers, the rise and the fall, each clipped to its side of the band's middle line. GPUI clips to rectangles and the line is diagonal, so where it crosses the block the clip goes one physical pixel row at a time. Each layer is the whole block with its own corners: the result does not depend on what is behind the skeleton.",
    ]),
    Block::H2("Clipping to rounded corners"),
    Block::Text(
        "`overflow: hidden` with `border-radius` clips to the rounded shape in the browser. GPUI clips to the rectangle, so a Scroll Area's content can reach into the corners by a pixel; content usually has padding and never gets there.",
    ),
    Block::Text(
        "The Progress indicator is a square bar clipped by its fully rounded track (`overflow-hidden rounded-full`). It is painted with the clip already applied: the track's radius on the left end, and on the right only as much radius as the bar reaches into the track's right curve (none until the last 3 px, the full radius at 100%). Exact at both ends; in the last 3 px the curve is a rounded corner instead of the arc of the track.",
    ),
    Block::H2("Animations"),
    Block::Text(
        "Tooltip and Popover fade with Tailwind's `duration-150` and `cubic-bezier(0.4, 0, 0.2, 1)` (`style::ease`, solved like the browser); the Tooltip also fades out. The original also scales from 98%; GPUI cannot scale elements, so only the opacity animates. The Menu popup has no transition in the original and appears at once. Switch thumbs follow `[transition:translate_.15s,…]` with CSS `ease`. Scroll Area scrollbars use the original timings: 100 ms to show, 150 ms to hide after a 300 ms delay.",
    ),
    Block::Text(
        "`ChatCollapsibleMessage` opens differently on purpose. In coss, the preview turns invisible on the click and the panel grows from zero, so the text you were reading disappears and comes back. Here the text stays still: the height goes from the preview to the full text over the same 200 ms, and the fade leaves with it. At rest, open or closed, it matches the site.",
    ),
    Block::H2("Native controls"),
    Block::Bullets(&[
        "Textarea: Tailwind's preflight gives `<textarea>` `resize: vertical`, so Chrome draws its resize grip. coss-gpui draws the same two lines (measured in Chrome) and handles the drag; inside an Input Group there is none (`resize-none`).",
        "Menu and Popover use Scroll Area for `overflow-y-auto`. The Menu overlays its scrollbar to match the measured popup width. The Popover reserves a gutter.",
    ]),
    Block::H2("Underline offset"),
    Block::Text(
        "coss ui links in text use `underline-offset-4` (the line 4 px below the baseline). GPUI places the underline itself, from the font's descent, with no offset: links in ChatMessageText keep the underline, the color and the hover of the original, but the line sits closer to the letters.",
    ),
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
        "Chrome animates each mouse-wheel notch: 100 px per notch (three 33.3 px lines), along an ease-in-out curve that lasts 200 ms up to 120 px and shrinks to 100 ms from 480 px, and a notch that arrives mid-animation continues from the current position at the current speed. Stock GPUI jumped three line heights (about 78 px with the default text) in a single frame, which reads as stutter. Our fork ports Chromium's `ScrollOffsetAnimationCurve` behind `smooth_wheel_scroll()`; Scroll Area turns it on, and so do the panes of this site; GPUI's `List` has it too (`List::smooth_wheel_scroll`). Keyboard scrolling uses the same curve with Chrome's constant 150 ms (`ScrollHandle::animate_offset_to`). Touchpad deltas stay immediate. On the official GPUI, `SmoothWheel` gives Scroll Area the same wheel animation from the outside; keyboard scrolling still jumps there.",
    ),
    Block::H2("Virtual lists"),
    Block::Text(
        "In the browser a thousand rows in an `overflow-y-auto` are cheap; in GPUI every child is built and measured each frame, so long lists use GPUI's virtual lists: `uniform_list` for rows of one height (`ScrollArea::virtualized`) and `list` for rows of different heights (`ScrollArea::variable_list`, the chat history). The second only knows the height of rows it has measured, so the scrollbar thumb settles as rows appear, as in Zed. Its `scroll_by` starts from the logical anchor, which for a bottom-aligned list resting at the end is past the last row: scrolling up from there landed beyond the end and snapped back. coss-gpui scrolls it from the real offset instead (`scroll_area::scroll_list_by`). GPUI's default image cache keeps every decoded image, at full size, forever; the chat history uses a cache with a memory budget that decodes photos at display size (`MediaImageCache`).",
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
    Block::H2("Caret inside a scroll area"),
    Block::Text(
        "A focused contenteditable inside an `overflow` box is scrolled by the browser so the caret stays visible. The Composer's draft grows inside a ScrollArea; GPUI's editor only scrolls itself, so the Composer reads the caret from the editor's last prepaint and scrolls the area when the caret moves out of view.",
    ),
    Block::H2("Inline tokens"),
    Block::Text(
        "Composer mentions are atomic inline elements of `gpui-base`'s editor, one line tall. A chip at the end of a line moves whole to the next line instead of breaking across it (`box-decoration-clone`), and its background is the font box plus 1 px (`py-px`), 20 px for 14 px Cal Sans.",
    ),
    Block::H2("Rotated and scaled boxes"),
    Block::Text(
        "GPUI cannot rotate or scale an element. The two tilted cards behind the Empty icon (`-rotate-10 scale-84` from a bottom corner) are painted as paths with the same transform (translate, then rotate, then scale around the origin): fill, a scaled 1 px border and the 1 px highlight. Scale animations have no equivalent: the chat bubble entrance spring, the attention pulse of a quoted message, the emoji pop of a reaction chip and `active:scale-95` are not drawn; the highlight ring, opacity and height animations are. Circles are the exception: the typing dots scale by changing their size around the center.",
    ),
    Block::Text(
        "The Slider thumb grows the same way while dragged (`data-dragging:scale-120` with `transition-[box-shadow,scale]`): its size, border, highlight and focus ring grow by 20% around the same center in 150 ms.",
    ),
    Block::H2("Sticky, masks and backdrop blur"),
    Block::Text(
        "GPUI has no `position: sticky` and no `mask-image`. `coss_gpui::Sticky` emulates sticky: the element keeps its place in the layout (invisible) and a copy is drawn on top, clipped by the scroll area, where the browser would put it (the chat date pills stick 16 px below the top until their day ends). The fade at the end of a collapsed long message (a mask from black to transparent over the last 48 px) is a gradient of the bubble's final color (its translucent fill over `--popover`) drawn on top of the text.",
    ),
    Block::Text(
        "`backdrop-filter: blur()` comes from the modified GPUI (`Styled::backdrop_blur`): what is already drawn under the element is copied, blurred with a Gaussian whose standard deviation is the `blur()` length (two passes), mirrored at the element's edges as in Chrome, and drawn back inside the element's rounded box before its own background; the element's opacity mixes it with the sharp backdrop. The date pill and the jump-to-latest button (`backdrop-blur-xs`, 4 px) and the focused reply (`ChatReplyPreview`, `backdrop-blur-sm`, 8 px) use it. Only the DirectX renderer (Windows) draws it for now: on macOS and Linux the elements are drawn over a sharp backdrop, with only their translucent background.",
    ),
    Block::H2("Shadow blur"),
    Block::Text(
        "CSS blurs a shadow with a Gaussian whose standard deviation is half the blur radius. GPUI's shaders took the radius itself as the standard deviation, so every blurred shadow spread twice as far as in the browser: the `shadow-xs` of a primary button (2 px blur) reached 6 px past its side instead of 2 to 3 px. The modified GPUI halves it, so `blur_radius` means the same as in CSS.",
    ),
    Block::H2("Shadows under translucent boxes"),
    Block::Text(
        "In CSS an outer `box-shadow` is never drawn under its own box. The modified GPUI clips it the same way: every outer shadow is cut to the outside of the element's border box, rounded corners included, with the same antialiased edge as the background, in the shadow shaders of every platform (HLSL, Metal, WGSL). Before, GPUI drew the shadow under the box too, so it showed through a translucent background: the hover of a default button (`hover:bg-primary/90` over its `shadow-primary/24`) was 228 instead of 223 in the dark theme and 55 instead of 60 in the light one. Both now match Chrome.",
    ),
    Block::H2("Alignment of wrapped lines"),
    Block::Text(
        "Spaces at the end of a wrapped line hang, as in CSS: they do not count when a line is centered or right-aligned. Before, a centered line that ended in a space sat half a space to the left (1.7 px at 14 px in an empty state description).",
    ),
    Block::H2("Emoji with a variation selector"),
    Block::Text(
        "Chrome draws `❤️` (U+2764 followed by U+FE0F) with the color emoji font. GPUI picks the fallback font from the base character and can land on a monochrome symbol font, so reaction chips and the reaction picker ask for the system emoji font (Segoe UI Emoji, Apple Color Emoji, Noto Color Emoji).",
    ),
    Block::Text(
        "The emoji must still sit on the text's baseline. Chrome measures a line box with the first font of the stack and only borrows the emoji glyph from the fallback font; GPUI measures it with the font of the box, so an emoji box set in Segoe UI Emoji placed the glyph about 1 px lower than the number next to it. `coss_gpui::style::emoji` draws the emoji in the emoji font and moves it by the difference between the two baselines, measured by GPUI itself.",
    ),
];
