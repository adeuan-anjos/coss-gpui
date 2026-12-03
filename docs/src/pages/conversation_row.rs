//! Conversation Row — extensão do coss-gpui.
use crate::page::{Block, Preview};
use coss_gpui::conversation_row::{ConversationRow, ConversationStatus};
use coss_gpui::kit::IntoElement;
use coss_gpui::{ActiveTheme as _, Avatar};
pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Conversation Row",
        description: "Not part of coss ui. Item content holds the title, timestamp and a single preview line. The trailing status uses Badge.",
    },
    Block::H2("Layout rules"),
    Block::Text(
        "The timestamp uses 12 px text on a 16 px line. A marked unread conversation with no count uses an empty 16 px badge.",
    ),
    Block::Preview(Preview {
        id: "conversation_row-example",
        width: Some(360.),
        code: r#"ConversationRow::new("example-row", "Studio")
    .time("10:42")
    .preview("Audio export finished")
    .status("row-count", ConversationStatus { unread: Some(3), ..Default::default() })
    .item(Avatar::new().size(40.).fallback("ST"), cx.theme().muted_foreground)"#,
        render: |_, _, cx| {
            ConversationRow::new("example-row", "Studio")
                .time("10:42")
                .preview("Audio export finished")
                .status(
                    "row-count",
                    ConversationStatus {
                        unread: Some(3),
                        ..Default::default()
                    },
                )
                .item(
                    Avatar::new().size(40.).fallback("ST"),
                    cx.theme().muted_foreground,
                )
                .into_any_element()
        },
    }),
];
