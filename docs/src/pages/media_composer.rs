//! Página Media Composer — extensão do coss-gpui (não existe no coss ui).

use std::cell::{Cell, RefCell};

use coss_gpui::icon::IconName;
use coss_gpui::kit::{
    AnyElement, App, Context, IntoElement, ObjectFit, ParentElement as _, Styled as _,
    StyledImage as _, Window, div, img, px,
};
use coss_gpui::media_stage::pan_zoom_wheel;
use coss_gpui::{
    ActiveTheme as _, ComposerState, MediaComposer, ThumbnailItem, ThumbnailStrip, ZoomControls,
    chat_composer::ChatComposer,
};

use crate::app::DocsApp;
use crate::mock_chat;
use crate::page::{Block, Preview};

thread_local! {
    /// As fotos escolhidas (o número de cada uma) e a que está grande.
    static PHOTOS: RefCell<(Vec<usize>, usize)> = RefCell::new(((0..5).map(|i| i * 2).collect(), 0));
    /// O zoom da foto grande (volta a 1 ao trocar de foto).
    static ZOOM: Cell<f32> = const { Cell::new(1.) };
    /// O último gesto: 0 nenhum, 1 enviar, 2 cancelar, 3 editar.
    static LAST: Cell<u8> = const { Cell::new(0) };
}

fn set_last(value: u8, window: &mut Window) {
    LAST.with(|l| l.set(value));
    window.refresh();
}

fn select(index: usize, window: &mut Window) {
    PHOTOS.with(|p| p.borrow_mut().1 = index);
    set_zoom(1., window);
}

fn set_zoom(zoom: f32, window: &mut Window) {
    ZOOM.with(|z| z.set(zoom));
    window.refresh();
}

fn demo(_: &DocsApp, window: &mut Window, cx: &mut Context<DocsApp>) -> AnyElement {
    let (photos, selected) = PHOTOS.with(|p| p.borrow().clone());
    let caption = window.use_keyed_state("media-composer-caption", cx, ComposerState::new);
    let focus = window.use_keyed_state("media-composer-focus", cx, |_, cx| cx.focus_handle());
    let surface = cx.theme().background;
    let id = coss_gpui::kit::ElementId::from("media-composer-demo");
    let count = photos.len();
    let zoom = ZOOM.with(Cell::get);
    let stage = photos.get(selected).map(|&photo| {
        let source = mock_chat::file_source(format!("photo-{photo}.png"));
        pan_zoom_wheel(
            &id,
            zoom,
            None,
            |to, window, _| set_zoom(to, window),
            move |w, h| {
                img(source)
                    .w(w)
                    .h(h)
                    .aspect_ratio(w / h.max(px(1.)))
                    .object_fit(ObjectFit::Contain)
                    .into_any_element()
            },
        )
    });
    let items = photos
        .iter()
        .enumerate()
        .map(|(i, &photo)| ThumbnailItem {
            icon: IconName::Image,
            name: format!("Photo {}", i + 1).into(),
            thumbnail: Some(mock_chat::file_source(format!("photo-{photo}.png"))),
        })
        .collect();
    let strip = ThumbnailStrip::new("media-composer-strip", items, selected)
        .on_select(|i, window, _| select(i, window))
        .on_remove("Remove", |i, window, _| {
            PHOTOS.with(|p| {
                let mut p = p.borrow_mut();
                if i < p.0.len() {
                    p.0.remove(i);
                }
                p.1 = p.1.min(p.0.len().saturating_sub(1));
            });
            set_zoom(1., window);
        })
        .on_add("Add photos", |window, _| {
            PHOTOS.with(|p| {
                let mut p = p.borrow_mut();
                let next = p.0.len() * 2 % 12;
                p.0.push(next);
                p.1 = p.0.len() - 1;
            });
            set_zoom(1., window);
        });
    let clear = caption.clone();
    let composer = ChatComposer::new("media-composer-caption")
        .placeholder("Add a caption")
        .allow_empty(true)
        .render(&caption, surface, window, cx, move |_, window, cx| {
            clear.update(cx, |state, cx| state.clear(window, cx));
            set_last(1, window);
        });
    let last = LAST.with(Cell::get);
    div()
        .flex()
        .flex_col()
        .w_full()
        .h(px(560.))
        .child(
            MediaComposer::new(id.clone())
                .focus(focus.read(cx))
                .title(
                    format!("Photo {}", selected + 1),
                    format!("{} of {count}", selected + 1),
                )
                .stage(div().absolute().inset_0().children(stage))
                .controls(
                    ZoomControls::new(id.clone(), zoom)
                        .disabled(count == 0)
                        .on_change(|to, window, _| set_zoom(to, window)),
                )
                .caption(composer)
                .strip(strip)
                .on_cancel(|window, _| set_last(2, window))
                .on_edit(Some(|window: &mut Window, _: &mut App| set_last(3, window)))
                .on_previous((selected > 0).then_some({
                    move |window: &mut Window, _: &mut App| select(selected - 1, window)
                }))
                .on_next((selected + 1 < count).then_some({
                    move |window: &mut Window, _: &mut App| select(selected + 1, window)
                })),
        )
        .children(coss_gpui::probe::here(
            || "media-composer-last".into(),
            "demo-last",
            coss_gpui::probe::square(),
            Some(last as f32),
        ))
        .children(coss_gpui::probe::here(
            || "media-composer-count".into(),
            "demo-count",
            coss_gpui::probe::square(),
            Some(count as f32),
        ))
        .into_any_element()
}

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Media Composer",
        description: "Not part of coss ui. The screen before sending photos and videos: the chosen one large, its caption and every item below.",
    },
    Block::Text(
        "A coss-gpui extension made of ported components: the Media Viewer Header without the avatar (name, position, Edit for photos and Cancel), the Media Stage with its arrows, optional controls for the large item (Zoom Controls), a Chat Composer for the caption with the round send button, and a Thumbnail Strip that removes the selected item and adds more. It keeps nothing: the app builds the stage, the caption composer and the strip, and receives the gestures.",
    ),
    Block::H2("Layout rules"),
    Block::Text(
        "A 56 px header (or the app's title bar), the stage with the rest of the height, the optional controls centered in a 56 px area of their own (the Media Viewer's), which keeps the large item away from the field, the caption at most 576 px wide (the max-w-xl of the Composer examples) and centered, and the 80 px strip at the bottom.",
    ),
    Block::H2("Keyboard"),
    Block::Text(
        "Escape cancels (before the caption field, which also uses it), Alt+Left and Alt+Right change the item and Ctrl+E opens the editor.",
    ),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::{MediaComposer, ThumbnailStrip, ChatComposer};"),
    Block::Code(
        "MediaComposer::new(\"preview\")\n    .focus(&focus)\n    .title(name, \"2 of 5\")\n    .stage(picture)\n    .controls(ZoomControls::new(\"preview\", zoom).on_change(set_zoom))\n    .caption(ChatComposer::new(\"caption\").placeholder(\"Add a caption\").render(&caption, surface, window, cx, send))\n    .strip(ThumbnailStrip::new(\"strip\", items, selected).on_select(show).on_remove(\"Remove\", remove).on_add(\"Add\", pick))\n    .on_cancel(close)\n    .on_edit(Some(edit))\n    .on_previous(previous)\n    .on_next(next)",
    ),
    Block::H2("Examples"),
    Block::H3("Default"),
    Block::Showcase(Preview {
        id: "media-composer-demo",
        width: None,
        code: "MediaComposer::new(\"preview\").title(name, detail).stage(picture).controls(zoom).caption(caption).strip(strip)",
        render: demo,
    }),
    Block::H2("API Reference"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "new",
                "impl Into<ElementId>",
                "-",
                "Names the parts: -composer, -header, -edit, -cancel, -stage, -previous, -next, -controls",
            ],
            &[
                "focus",
                "&FocusHandle",
                "-",
                "The shortcuts work with it or something inside focused",
            ],
            &[
                "title",
                "name, detail",
                "-",
                "The chosen item and its position",
            ],
            &["stage", "impl IntoElement", "-", "The large item"],
            &[
                "controls",
                "impl IntoElement",
                "-",
                "The large item's controls (Zoom Controls), between the stage and the caption; without it there is no area",
            ],
            &[
                "caption",
                "impl IntoElement",
                "-",
                "The caption Chat Composer",
            ],
            &["strip", "impl IntoElement", "-", "The Thumbnail Strip"],
            &[
                "on_cancel",
                "Fn(&mut Window, &mut App)",
                "-",
                "Cancel and Escape",
            ],
            &[
                "on_edit",
                "Option<Fn(&mut Window, &mut App)>",
                "None",
                "Edit and Ctrl+E; without it there is no Edit button",
            ],
            &[
                "on_previous / on_next",
                "Option<Fn(&mut Window, &mut App)>",
                "None",
                "The arrows and Alt+Left/Right; None disables the arrow",
            ],
            &["labels", "MediaComposerLabels", "English", "The texts"],
            &[
                "header_height / drag_region",
                "f32 / bool",
                "56 / false",
                "The app's title bar",
            ],
        ],
    },
];
