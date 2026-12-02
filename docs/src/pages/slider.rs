//! Página Slider — mesmo roteiro de coss.com/ui/docs/components/slider.

use coss_gpui::kit::{
    ElementId, FontWeight, IntoElement, ParentElement as _, Styled as _, div,
    prelude::FluentBuilder as _, px,
};
use coss_gpui::{ActiveTheme as _, Label, Slider, SliderValue, theme::with_alpha};

use crate::page::{Block, Preview};

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Slider",
        description: "An input where the user selects a value from within a given range.",
    },
    Block::Preview(Preview {
        id: "slider-hero",
        width: Some(256.),
        code: r#"// p-slider-1
Slider::uncontrolled("value", 50.).accessibility_label("Value")"#,
        render: |_, _, _| {
            Slider::uncontrolled("slider-hero-slider", 50.)
                .accessibility_label("Value")
                .into_any_element()
        },
    }),
    Block::H2("Installation"),
    Block::Text("Part of `coss-gpui`; see the Button page for the dependency."),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::{Slider, SliderValue};"),
    Block::Code(r#"Slider::uncontrolled("volume", 0.).accessibility_label("Volume")"#),
    Block::Code(
        r#"// Controlled: the application owns the value.
Slider::new("seek", position)
    .max(duration)
    .on_value_change(|value, _, cx| { /* while dragging */ })
    .on_value_committed(|value, _, cx| { /* pointer up, each key */ })"#,
    ),
    Block::H2("API Reference"),
    Block::H3("Slider"),
    Block::Text(
        "Root component, after `Slider.Root` from Base UI with default min/max values and edge-aligned thumbs.",
    ),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "new",
                "impl Into<ElementId>, f32",
                "-",
                "Controlled slider: the value comes from the application",
            ],
            &[
                "uncontrolled",
                "impl Into<ElementId>, f32",
                "-",
                "Slider that keeps its own value, from defaultValue",
            ],
            &["min", "f32", "0.", "Minimum value of the slider"],
            &["max", "f32", "100.", "Maximum value of the slider"],
            &["step", "f32", "1.", "Values move in steps counted from min"],
            &[
                "large_step",
                "f32",
                "10.",
                "Page Up, Page Down and Shift with the arrows",
            ],
            &[
                "accessibility_label",
                "impl Into<SharedString>",
                "-",
                "Accessible name for the thumb (getAriaLabel)",
            ],
            &[
                "on_value_change",
                "Fn(f32, &mut Window, &mut App)",
                "-",
                "Each new value: track press, drag, key",
            ],
            &[
                "on_value_committed",
                "Fn(f32, &mut Window, &mut App)",
                "-",
                "The value on pointer up (when it changed) and on each key",
            ],
            &["disabled", "bool", "false", "64% opacity, no interaction"],
            &[
                "focus_handle",
                "FocusHandle",
                "-",
                "The thumb focus; give the same to Label::html_for",
            ],
            &[
                "surface",
                "Hsla",
                "--background",
                "Color behind the slider, for the disabled group opacity",
            ],
            &[
                "hit_slop",
                "f32",
                "0.",
                "Extension (not in coss ui): invisible press and drag area this many px above and below the 4 px track; no box changes. Not used by `waveform`, whose control is already the waveform height",
            ],
            &[
                "Styled, ParentElement",
                "-",
                "w-full",
                "className and children above the control",
            ],
        ],
    },
    Block::Text(
        "Note: The thumbs are aligned to the edge of the track (`thumbAlignment=\"edge\"`): at the ends the thumb stays inside it. A press on the control moves the value to the pointer; a press on the thumb keeps the value and drags from where it was grabbed, following the pointer anywhere in the window until the button is released. The press belongs to the slider: it does not reach the elements around it.",
    ),
    Block::H3("SliderValue"),
    Block::Text(
        "Displays the current value (`Slider.Value`), read from the `Slider` around it: `flex justify-end text-sm`, or the text returned by `format(|formatted, value| …)`.",
    ),
    Block::H2("Examples"),
    Block::Text(
        "For accessible labelling and validation, the original wraps the slider in a `Field` with a `FieldLabel`, which are not ported yet. Use `accessibility_label` when there is no associated label.",
    ),
    Block::H3("With Label and Value"),
    Block::Preview(Preview {
        id: "slider-label-value",
        width: Some(256.),
        code: r#"// p-slider-2 (FieldLabel → Label, without the Field around it)
let focus = /* a FocusHandle kept between frames */;
Slider::uncontrolled("opacity", 50.)
    .accessibility_label("Opacity")
    .focus_handle(focus.clone())
    .child(div().mb(px(8.)).flex().items_center().justify_between().gap(px(4.))
        .child(Label::new("Opacity").id("opacity-label").html_for(focus)
            .font_weight(FontWeight::MEDIUM).text_size(px(14.)))
        .child(SliderValue::new()))"#,
        render: |_, window, cx| {
            let focus = window
                .use_keyed_state(
                    ElementId::Name("slider-label-value-focus".into()),
                    cx,
                    |_, cx| cx.focus_handle(),
                )
                .read(cx)
                .clone();
            Slider::uncontrolled("slider-label-value-slider", 50.)
                .accessibility_label("Opacity")
                .focus_handle(focus.clone())
                .child(
                    div()
                        .mb(px(8.))
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(4.))
                        .child(
                            Label::new("Opacity")
                                .id("slider-label-value-label")
                                .html_for(focus)
                                .font_weight(FontWeight::MEDIUM)
                                .text_size(px(14.)),
                        )
                        .child(SliderValue::new()),
                )
                .into_any_element()
        },
    }),
    Block::H3("Range Slider"),
    Block::Preview(Preview {
        id: "slider-disabled",
        width: Some(256.),
        code: r#"// p-slider-3
Slider::uncontrolled("disabled", 50.).disabled(true)"#,
        render: |_, _, _| {
            Slider::uncontrolled("slider-disabled-slider", 50.)
                .disabled(true)
                .into_any_element()
        },
    }),
    Block::H3("Vertical"),
    Block::Preview(Preview {
        id: "slider-reference",
        width: Some(256.),
        code: r#"// p-slider-4
div()
    .child(Slider::uncontrolled("storage", 15.).min(5.).max(35.)
        .accessibility_label("Storage size in GB"))
    .child(div().mt(px(16.)).flex().w_full().items_center().justify_between().gap(px(4.))
        .font_weight(FontWeight::MEDIUM).text_color(muted).text_size(px(12.))
        .line_height(px(16.))
        .child("5 GB").child("20 GB").child("35 GB"))"#,
        render: |_, _, cx| {
            let muted = cx.theme().muted_foreground;
            div()
                .child(
                    Slider::uncontrolled("slider-reference-slider", 15.)
                        .min(5.)
                        .max(35.)
                        .accessibility_label("Storage size in GB"),
                )
                .child(
                    div()
                        .mt(px(16.))
                        .flex()
                        .w_full()
                        .items_center()
                        .justify_between()
                        .gap(px(4.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(muted)
                        .text_size(px(12.))
                        .line_height(px(16.)) // text-xs
                        .child("5 GB")
                        .child("20 GB")
                        .child("35 GB"),
                )
                .into_any_element()
        },
    }),
    Block::H3("Form Integration"),
    Block::Preview(Preview {
        id: "slider-ticks",
        width: Some(256.),
        code: r#"// p-slider-5: 13 marcas, o número só nas pares.
div()
    .child(Slider::uncontrolled("scale", 5.).max(12.).accessibility_label("Value selector"))
    .child(div().mt(px(12.)).flex().w_full().items_center().justify_between().gap(px(4.))
        .px(px(10.)).font_weight(FontWeight::MEDIUM).text_color(muted).text_size(px(12.))
        .line_height(px(16.))
        .children((0..=12).map(|i| div().flex().w(px(0.)).flex_col().items_center()
            .justify_center().gap(px(8.))
            .child(div().h(px(if i % 2 != 0 { 2. } else { 4. })).w(px(1.)).bg(tick))
            .child(div().whitespace_nowrap().when(i % 2 != 0, |this| this.opacity(0.))
                .child(i.to_string())))))"#,
        render: |_, _, cx| {
            let muted = cx.theme().muted_foreground;
            // `bg-muted-foreground/72`
            let tick = with_alpha(muted, 0.72);
            div()
                .child(
                    Slider::uncontrolled("slider-ticks-slider", 5.)
                        .max(12.)
                        .accessibility_label("Value selector"),
                )
                .child(
                    div()
                        .mt(px(12.))
                        .flex()
                        .w_full()
                        .items_center()
                        .justify_between()
                        .gap(px(4.))
                        .px(px(10.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(muted)
                        .text_size(px(12.))
                        .line_height(px(16.)) // text-xs
                        .children((0..=12).map(|i| {
                            div()
                                .flex()
                                .w(px(0.))
                                .flex_col()
                                .items_center()
                                .justify_center()
                                .gap(px(8.))
                                .child(
                                    div()
                                        .h(px(if i % 2 != 0 { 2. } else { 4. })) // h-1, h-0.5 nas ímpares
                                        .w(px(1.)) // w-px
                                        .bg(tick),
                                )
                                .child(
                                    div()
                                        // gpui: num item de largura 0 o GPUI quebraria "10"
                                        // entre os algarismos; o navegador não quebra palavra.
                                        .whitespace_nowrap()
                                        .when(i % 2 != 0, |this| this.opacity(0.))
                                        .child(i.to_string()),
                                )
                        })),
                )
                .into_any_element()
        },
    }),
    Block::H2("Not ported"),
    Block::Bullets(&[
        "`Field` and `FieldLabel` (field.tsx) are not ported yet: the label of With Label and Value is the ported `Label` (the same 14 px, medium, 16 px line), focusing the thumb through `focus_handle`, and the `Field` around the slider (which draws nothing) is left out.",
        "Range sliders (two thumbs, `defaultValue={[20, 80]}`, `getAriaLabel(index)` per thumb, `minStepsBetweenValues`, `thumbCollisionBehavior`, the `a – b` text of `SliderValue`): no example of this page uses them.",
        "`orientation=\"vertical\"`: no example of this page uses it (the Vertical example is horizontal).",
        "`format` and `locale` (`Intl.NumberFormat` options), `getAriaValueText`, and the hidden `<input>` of forms (`name`, `form`).",
        "Right-to-left layout and touch drags.",
    ]),
];
