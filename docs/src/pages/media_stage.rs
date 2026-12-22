//! Página Media Stage — extensão do coss-gpui (não existe no coss ui).

use std::cell::Cell;

use coss_gpui::kit::{
    AnyElement, Context, IntoElement, ObjectFit, ParentElement as _, Styled as _, StyledImage as _,
    Window, div, img, px,
};
use coss_gpui::{MediaStage, media_stage::pan_zoom};

use crate::app::DocsApp;
use crate::mock_chat;
use crate::page::{Block, Preview};

const PHOTOS: usize = 4;

thread_local! {
    static INDEX: Cell<usize> = const { Cell::new(1) };
}

fn demo(_: &DocsApp, _: &mut Window, _: &mut Context<DocsApp>) -> AnyElement {
    let index = INDEX.with(Cell::get);
    let id = coss_gpui::kit::ElementId::from("media-stage-demo");
    let source = mock_chat::file_source(format!("photo-{}.png", index * 3));
    let picture = pan_zoom(&id, 1., move |w, h| {
        img(source)
            .w(w)
            .h(h)
            .aspect_ratio(w / h.max(px(1.)))
            .object_fit(ObjectFit::Contain)
            .into_any_element()
    });
    let go = |to: usize| {
        move |window: &mut Window, _: &mut coss_gpui::kit::App| {
            INDEX.with(|i| i.set(to));
            window.refresh();
        }
    };
    div()
        .flex()
        .flex_col()
        .w_full()
        .h(px(360.))
        .child(
            MediaStage::new(id, div().absolute().inset_0().child(picture))
                .value(index as f32)
                .arrows(true)
                .on_previous((index > 0).then(|| go(index - 1)))
                .on_next((index + 1 < PHOTOS).then(|| go(index + 1))),
        )
        .into_any_element()
}

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Media Stage",
        description: "Not part of coss ui. The area that shows the media, with the previous and next attachment arrows.",
    },
    Block::Text(
        "A coss-gpui extension: the app's element centered, and outline icon Buttons with Tooltips 16 px from each side, at half the stage height. The stage takes the same size for every kind of attachment, so the arrows never move when the content changes; an arrow without a handler stays in place, disabled. `pan_zoom` fits an image in the stage with 16 px around it, times the zoom, and lets a larger image be dragged or wheeled up to each edge. `pan_zoom_wheel` also zooms with the mouse wheel and the touchpad pinch, anchored on the pointer, and hands the new zoom to the app. `pan_zoom_natural` does the same and shows an image smaller than the stage at its own size instead of enlarging it.",
    ),
    Block::H2("Layout rules"),
    Block::Text(
        "Wheel zoom (`pan_zoom_wheel`): one wheel notch (the lines per notch set in Windows, 3 by default), with or without Ctrl, or 60 px of precise Ctrl scrolling is one 1.25× step, from 1× to 8× (the Zoom Controls limits and step; a whole step gives the same value as the buttons). Fractions of a step (touchpad) add up; zooming out within 1% of 1× snaps to 1×. A pinch multiplies the zoom by 1 + delta. With the media aspect known (`pan_zoom_fit`, `pan_zoom_wheel`), the box is the fitted media, and it moves until its own edge is 16 px from the stage edge; along an axis where it fits, it stays centered. The point of the media under the pointer stays under it (±0.5 px) along each axis where the media is larger than the stage and does not reach an edge. Precise scrolling without Ctrl and Shift+wheel move a zoomed media, as with `pan_zoom`; dragging moves it up to each edge. A zoom from outside (buttons, keyboard) re-centers the media. With the media size known (`pan_zoom_natural`, logical pixels), 1× is the fitted size or the media's own size, whichever is smaller. The element takes the given width and height: an `img` also needs `aspect_ratio(w / h)`, or it grows by the image's ratio and the stage cuts it (the `contracts` step reports it).",
    ),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::{MediaStage, media_stage::pan_zoom};"),
    Block::Code(
        "MediaStage::new(\"stage\", pan_zoom(&id, zoom, |w, h| {\n    img(source)\n        .w(w)\n        .h(h)\n        .aspect_ratio(w / h.max(px(1.)))\n        .object_fit(ObjectFit::Contain)\n        .into_any_element()\n}))\n.arrows(true)\n.on_previous(previous)\n.on_next(next)",
    ),
    Block::H2("Examples"),
    Block::H3("Photos"),
    Block::Preview(Preview {
        id: "media-stage-demo",
        width: None,
        code: "MediaStage::new(\"stage\", picture).arrows(true).on_previous(prev).on_next(next)",
        render: demo,
    }),
    Block::H2("API Reference"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "new",
                "impl Into<ElementId>, impl IntoElement",
                "-",
                "The id and the content",
            ],
            &[
                "arrows",
                "bool",
                "false",
                "Show the previous and next arrows",
            ],
            &[
                "on_previous / on_next",
                "Option<Fn(&mut Window, &mut App)>",
                "None",
                "None leaves the arrow disabled in place",
            ],
            &["labels", "StageLabels", "English", "The arrows' texts"],
            &["value", "f32", "-", "The stage probe value (scripts)"],
        ],
    },
];
