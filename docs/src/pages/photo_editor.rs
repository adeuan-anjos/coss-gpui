//! Página Photo Editor — extensão do coss-gpui (não existe no coss ui).

use std::sync::Arc;

use coss_gpui::kit::{
    AnyElement, Context, IntoElement, ParentElement as _, Styled as _, Subscription, Window, div,
    px,
};
use coss_gpui::media::edit::RgbaImage;
use coss_gpui::{PhotoEditor, PhotoEditorEvent, PhotoEditorState};

use crate::app::DocsApp;
use crate::page::{Block, Preview};

/// Uma foto de paisagem gerada: quatro quadrantes de cores diferentes (o
/// giro e o corte aparecem nas cores) e uma grade fina.
fn sample() -> Arc<RgbaImage> {
    Arc::new(RgbaImage::from_fn(640, 400, |x, y| {
        if x % 80 == 0 || y % 80 == 0 {
            return [255, 255, 255, 255].into();
        }
        match (x < 320, y < 200) {
            (true, true) => [220, 60, 60, 255],
            (false, true) => [60, 160, 80, 255],
            (true, false) => [60, 90, 210, 255],
            (false, false) => [230, 190, 50, 255],
        }
        .into()
    }))
}

/// O último aviso do editor (0 nenhum, 1 concluir, 2 cancelar) e o
/// tamanho gerado.
struct Outcome {
    last: u8,
    size: (u32, u32),
    _subscription: Subscription,
}

fn demo(_: &DocsApp, window: &mut Window, cx: &mut Context<DocsApp>) -> AnyElement {
    let editor = window.use_keyed_state("photo-editor-demo", cx, |_, cx| {
        PhotoEditorState::new((640, 400), sample(), None, cx)
    });
    let watched = editor.clone();
    let outcome = window.use_keyed_state("photo-editor-outcome", cx, move |_, cx| Outcome {
        last: 0,
        size: (0, 0),
        _subscription: cx.subscribe(&watched, |this: &mut Outcome, _, event, cx| {
            match event {
                PhotoEditorEvent::Done(edit) => {
                    this.last = 1;
                    this.size = edit.output_size(640, 400);
                }
                PhotoEditorEvent::Cancel => this.last = 2,
            }
            cx.notify();
        }),
    });
    let outcome = outcome.read(cx);
    let line = match outcome.last {
        1 => format!("Done: {} × {}", outcome.size.0, outcome.size.1),
        2 => "Cancelled".to_string(),
        _ => String::new(),
    };
    div()
        .flex()
        .flex_col()
        .w_full()
        .gap(px(8.))
        .child(
            div()
                .w_full()
                .h(px(520.))
                .child(PhotoEditor::new("photo-editor-demo", &editor)),
        )
        .child(line)
        .children(coss_gpui::probe::here(
            || "photo-editor-outcome".into(),
            "demo-outcome",
            coss_gpui::probe::square(),
            Some(outcome.last as f32),
        ))
        .into_any_element()
}

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Photo Editor",
        description: "Not part of coss ui. Rotate and crop a photo before sending it, with undo.",
    },
    Block::Text(
        "A coss-gpui extension made of ported components: the Media Viewer Header (title, the size it will make, Done and Cancel), ghost icon Buttons with Tooltips for rotating, undo and reset (the viewer's buttons), a small Toggle Group for the ratios and vertical Separators between the groups. Outside the crop the photo is covered by the Drawer backdrop; the frame and its handles use the foreground color. The editor never touches a file: Done hands back an `Edit` (quarter turns and a crop), and `media::edit::apply` makes the new image from the original.",
    ),
    Block::H2("Layout rules"),
    Block::Text(
        "The photo fits the stage with 24 px around it. Corner handles are 16 × 3 px L shapes, edge handles 16 × 3 px bars (free ratio only), each with a 24 px hit area; the crop never gets smaller than 48 px on screen. The toolbar below is 56 px tall, like the viewer's controls.",
    ),
    Block::H2("Keyboard"),
    Block::Text(
        "With the editor focused: R rotates left and Shift+R right, the arrow keys move the crop, Ctrl+Z undoes, Enter is Done and Escape is Cancel.",
    ),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::{PhotoEditor, PhotoEditorEvent, PhotoEditorState};"),
    Block::Code(
        "let state = cx.new(|cx| PhotoEditorState::new((width, height), decoded, None, cx));\ncx.subscribe(&state, |this, _, event, cx| match event {\n    PhotoEditorEvent::Done(edit) => this.save(coss_gpui::media::edit::apply(&full, edit, (width, height))),\n    PhotoEditorEvent::Cancel => this.close(),\n});\nPhotoEditor::new(\"editor\", &state)",
    ),
    Block::H2("Examples"),
    Block::H3("Default"),
    Block::Showcase(Preview {
        id: "photo-editor-demo",
        width: None,
        code: "PhotoEditor::new(\"editor\", &state)",
        render: demo,
    }),
    Block::H2("API Reference"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "PhotoEditorState::new",
                "(u32, u32), Arc<RgbaImage>, Option<Edit>",
                "-",
                "The original size, the decoded photo (it may be smaller) and an earlier edit to continue from",
            ],
            &["rotate", "bool", "-", "A quarter turn, left when true"],
            &[
                "set_ratio",
                "Ratio",
                "Free",
                "Free, Original, 1:1, 4:3, 3:4, 16:9 or 9:16",
            ],
            &[
                "undo / reset",
                "-",
                "-",
                "Back one step; back to the original (it can be undone)",
            ],
            &["edit", "-> Edit", "-", "The current turns and crop"],
            &[
                "PhotoEditor::new",
                "impl Into<ElementId>, &Entity<PhotoEditorState>",
                "-",
                "Names the parts: -editor, -stage, -crop, -handle-*, -out-w, -out-h",
            ],
            &["labels", "PhotoEditorLabels", "English", "The texts"],
            &[
                "header_height",
                "f32",
                "56",
                "The height of the header (the app's title bar)",
            ],
        ],
    },
];
