//! Página Chat Media — extensão do coss-gpui (não existe no coss ui): foto,
//! vídeo, figurinha, áudio, documento e localização numa mensagem, montados
//! só com componentes do coss-gpui. Todo anexo vai no
//! `ChatMessage::attachment` (encostado no balão, com 4 px de respiro); a
//! figurinha vai sem balão.

use std::time::Duration;

use coss_gpui::kit::{
    AnyElement, App, ImageSource, IntoElement, ParentElement, Resource, Styled, Window, div, px,
};
use coss_gpui::{
    ChatImage, ChatLocation, ChatMessage, ChatMessageText, ChatReplyReference, ChatSide,
    ChatSticker, ChatVideo, MediaDownload,
};

use crate::mock_chat;
use crate::page::{Block, Preview};

fn file(name: &str) -> ImageSource {
    ImageSource::Resource(Resource::Path(std::sync::Arc::from(
        mock_chat::media_dir().join(name).as_path(),
    )))
}

fn column() -> coss_gpui::kit::Div {
    div().flex().flex_col().w_full().gap(px(16.))
}

/// Ids dos exemplos de áudio e documento no estado simulado de
/// `mock_chat` (o resto da divisão por 3 decide se o documento já veio
/// baixado: 0 sim).
const VOICE_HERO: u64 = 9_000_001;
const VOICE_EXAMPLE: u64 = 9_000_002;
const VOICE_TILE: u64 = 9_000_003;
const DOC_HERO: u64 = 9_000_003; // baixado
const DOC_PENDING: u64 = 9_000_004;
const DOC_PREVIEW: u64 = 9_000_006; // baixado
const DOC_TILE: u64 = 9_000_007;

fn voice(
    id: &'static str,
    side: ChatSide,
    voice: u64,
    window: &mut Window,
    cx: &mut App,
) -> ChatMessage {
    ChatMessage::new(id, side).attachment(mock_chat::voice(voice, 42, window, cx))
}

fn photo_with_caption(id: &'static str) -> ChatMessage {
    ChatMessage::new(id, ChatSide::Outgoing)
        .attachment(
            ChatImage::new(format!("{id}-image"), file("photo-1.png"), 960, 1280)
                .on_click(|_, _, _| coss_gpui::probe::note("open")),
        )
        .child(ChatMessageText::new("From this morning, before the rain"))
}

/// Bloco "Photos and video" da página Chat (extensão).
pub fn photos_tile(_window: &mut Window, _cx: &mut App) -> AnyElement {
    column()
        .gap(px(4.))
        .child(
            ChatMessage::new("chat-tile-photo", ChatSide::Incoming)
                .author("Maya")
                .attachment(
                    ChatImage::new("chat-tile-photo-image", file("photo-2.png"), 1280, 720)
                        .on_click(|_, _, _| coss_gpui::probe::note("open")),
                )
                .child(ChatMessageText::new("The view from the top")),
        )
        .child(
            ChatMessage::new("chat-tile-video", ChatSide::Outgoing).attachment(
                ChatVideo::new(
                    "chat-tile-video-poster",
                    file("poster-2.png"),
                    1280,
                    720,
                    Duration::from_secs(74),
                )
                .on_play(|_, _, _| coss_gpui::probe::note("play")),
            ),
        )
        .child(
            ChatMessage::new("chat-tile-sticker", ChatSide::Incoming)
                .bubble(false)
                .child(ChatSticker::new(
                    "chat-tile-sticker-image",
                    file("sticker-5.png"),
                )),
        )
        .into_any_element()
}

/// Bloco "Voice and files" da página Chat (extensão).
pub fn files_tile(window: &mut Window, cx: &mut App) -> AnyElement {
    // Áudio e arquivo da mesma pessoa, empilhados: o play e o quadrado do
    // tipo na mesma coluna, a onda e o nome também.
    let doc = mock_chat::document(
        DOC_TILE,
        &"photos.zip".into(),
        48_700_000,
        None,
        None,
        window,
        cx,
    );
    column()
        .gap(px(12.))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(4.)) // pt-1 dentro do grupo
                .child(
                    voice(
                        "chat-tile-voice",
                        ChatSide::Incoming,
                        VOICE_TILE,
                        window,
                        cx,
                    )
                    .author("Maya"),
                )
                .child(
                    ChatMessage::new("chat-tile-doc", ChatSide::Incoming)
                        .author("Maya")
                        .grouped(true)
                        .attachment(doc),
                ),
        )
        .child(
            ChatMessage::new("chat-tile-map", ChatSide::Incoming)
                .author("Jordan")
                .attachment(
                    ChatLocation::new("chat-tile-map-image", file("map-1.png"))
                        .title("Blue Door Café")
                        .address("12 Harbor Street")
                        .on_click(|_, _, _| coss_gpui::probe::note("open")),
                ),
        )
        .into_any_element()
}

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Chat Media",
        description: "Photos, videos, stickers, voice messages, documents and locations inside a chat message, with their final size before they load.",
    },
    Block::Showcase(Preview {
        id: "chat-media-hero",
        width: None,
        code: r#"ChatMessage::new(id, side)
    .attachment(ChatImage::new(("photo", id), photo, 960, 1280).on_click(open_viewer))
    .child(ChatMessageText::new("From this morning, before the rain"))"#,
        render: |_, window, cx| {
            let doc = mock_chat::document(
                DOC_HERO,
                &"Contract draft.docx".into(),
                98_000,
                Some(3),
                Some(1),
                window,
                cx,
            );
            column()
                .gap(px(4.))
                .child(
                    ChatMessage::new("chat-media-hero-photo", ChatSide::Incoming)
                        .author("Maya")
                        .attachment(
                            ChatImage::new("chat-media-hero-image", file("photo-0.png"), 1280, 960)
                                .on_click(|_, _, _| coss_gpui::probe::note("open")),
                        ),
                )
                .child(photo_with_caption("chat-media-hero-caption"))
                .child(
                    voice(
                        "chat-media-hero-voice",
                        ChatSide::Incoming,
                        VOICE_HERO,
                        window,
                        cx,
                    )
                    .author("Maya"),
                )
                .child(ChatMessage::new("chat-media-hero-doc", ChatSide::Outgoing).attachment(doc))
                .into_any_element()
        },
    }),
    Block::Text(
        "Not part of coss ui: a coss-gpui extension. The coss chat shows text only (its demo has an attach button that is not connected). The media goes in `ChatMessage::attachment`: the bubble switches to `p-1`, the media fills it with 4 px around and corners that follow the bubble's, and the quote above and the caption below keep the text bubble's padding. The pieces are built from ported components: the Avatar image (`object-cover`), Skeleton while loading, Button and Badge over the media, the Slider (as a waveform) for voice, a colored Badge for the file type, Spinner and Progress for downloads. Media never plays or opens by itself: `on_click`, `on_play`, `on_download`, `on_open` and the voice callbacks tell the app, which owns the viewer, the player and the files.",
    ),
    Block::H2("Sizes"),
    Block::Text(
        "Every piece takes its final size from the dimensions sent with the message (`media_size`: fits 280 × 320, at least 120 on each side, cropped by `object-cover`), so a row in a ChatHistory never changes height when the image arrives. Voice, document and location are 280 wide like the widest photo, so every attachment bubble has the same width; stickers are 160 × 160. In a narrow column everything shrinks with the bubble (`max-w-[83%]`) and keeps its proportions.",
    ),
    Block::H2("Layout rules"),
    Block::Bullets(&[
        "One inset for every attachment: the bubble is `p-1` (4 px) and the media, the file row and the document preview touch that inset. A caption wraps at the attachment's width instead of widening the bubble.",
        "Concentric corners: where a piece touches two edges of the bubble, its radius is the bubble's minus 4 (16 − 4 = 12; 8 − 4 = 4 at the first message's small corner); every other corner inside the bubble is 12.",
        "Voice and file rows share one layout: a 40 × 40 lead (the play button, the file type tile) at the inset, the body 12 px after it (the waveform, the file name), and a 40 × 40 slot 12 px after the body (speed, download). Stacked voice and file bubbles line up column by column; the row is 40 tall, so the bubble is 48 with 4 px above and below.",
        "The waveform (24) and the time (16) make a 40 px block centered with the play button.",
        "Downloading is the same download button in its loading state (the Spinner in the same box); the bar takes the place of the details line, from the body's start to 12 px before that button.",
        "These rules are checked on every page that draws attachments, in both themes, by tools/parity/extension-gate.ps1, together with scripted behavior (play, drag, speed, download).",
    ]),
    Block::H2("Examples"),
    Block::H3("Photo"),
    Block::Showcase(Preview {
        id: "chat-media-photo",
        width: None,
        code: r#"ChatMessage::new(id, ChatSide::Incoming)
    .child(ChatReplyReference::new("quote", "Jordan", "Send me the one from the station"))
    .attachment(ChatImage::new("photo", photo, 1280, 720).on_click(open_viewer))
    .child(ChatMessageText::new("Here it is"))"#,
        render: |_, _, _| {
            column()
                .child(
                    ChatMessage::new("chat-media-photo-quoted", ChatSide::Incoming)
                        .author("Maya")
                        .child(ChatReplyReference::new(
                            "chat-media-photo-quote",
                            "Jordan",
                            "Send me the one from the station",
                        ))
                        .attachment(
                            ChatImage::new(
                                "chat-media-photo-image",
                                file("photo-3.png"),
                                1280,
                                720,
                            )
                            .on_click(|_, _, _| coss_gpui::probe::note("open")),
                        )
                        .child(ChatMessageText::new("Here it is")),
                )
                .child(
                    ChatMessage::new("chat-media-photo-pending", ChatSide::Outgoing).attachment(
                        ChatImage::new(
                            "chat-media-photo-pending-image",
                            file("photo-4.png"),
                            1280,
                            960,
                        )
                        .download(MediaDownload::Pending {
                            size: "3.1 MB".into(),
                        })
                        .on_download(|_, _, _| coss_gpui::probe::note("download")),
                    ),
                )
                .into_any_element()
        },
    }),
    Block::H3("Video"),
    Block::Showcase(Preview {
        id: "chat-media-video",
        width: None,
        code: r#"ChatMessage::new(id, side).attachment(
    ChatVideo::new(id, poster, 1280, 720, Duration::from_secs(163)).on_play(play),
)
// Not downloaded yet:
ChatVideo::new(id, poster, 720, 1280, duration)
    .download(MediaDownload::Pending { size: "12.4 MB".into() })"#,
        render: |_, _, _| {
            column()
                .child(
                    ChatMessage::new("chat-media-video-1", ChatSide::Incoming).attachment(
                        ChatVideo::new(
                            "chat-media-video-ready",
                            file("poster-1.png"),
                            1280,
                            720,
                            Duration::from_secs(163),
                        )
                        .on_play(|_, _, _| coss_gpui::probe::note("play")),
                    ),
                )
                .child(
                    ChatMessage::new("chat-media-video-2", ChatSide::Outgoing).attachment(
                        ChatVideo::new(
                            "chat-media-video-pending",
                            file("poster-0.png"),
                            720,
                            1280,
                            Duration::from_secs(41),
                        )
                        .download(MediaDownload::Pending {
                            size: "12.4 MB".into(),
                        })
                        .on_download(|_, _, _| coss_gpui::probe::note("download")),
                    ),
                )
                .into_any_element()
        },
    }),
    Block::H3("Sticker"),
    Block::Showcase(Preview {
        id: "chat-media-sticker",
        width: None,
        code: r#"ChatMessage::new(id, side).bubble(false).child(ChatSticker::new(id, sticker))"#,
        render: |_, _, _| {
            column()
                .child(
                    ChatMessage::new("chat-media-sticker-message", ChatSide::Incoming)
                        .author("Jordan")
                        .bubble(false)
                        .child(ChatSticker::new(
                            "chat-media-sticker-image",
                            file("sticker-3.png"),
                        )),
                )
                .into_any_element()
        },
    }),
    Block::H3("Voice message"),
    Block::Showcase(Preview {
        id: "chat-media-voice",
        width: None,
        code: r#"ChatMessage::new(id, side).attachment(
    ChatVoice::new(id, Duration::from_secs(42))
        .waveform(message.waveform.clone()) // 64 volumes, as WhatsApp sends them
        .position(player.position())
        .playing(player.is_playing())
        .speed(player.speed())
        .on_toggle(|_, _, cx| player.toggle(cx))
        .on_seek(|to, _, cx| player.seek(to, cx))
        .on_speed(|next, _, cx| player.set_speed(next, cx)), // 1× → 1.5× → 2× → 1×
)"#,
        render: |_, window, cx| {
            column()
                .child(
                    voice(
                        "chat-media-voice-message",
                        ChatSide::Incoming,
                        VOICE_EXAMPLE,
                        window,
                        cx,
                    )
                    .author("Maya"),
                )
                .into_any_element()
        },
    }),
    Block::H3("Document"),
    Block::Showcase(Preview {
        id: "chat-media-document",
        width: None,
        code: r#"ChatMessage::new(id, side).attachment(
    ChatDocument::new(id, "Quarterly report.pdf")
        .pages(Some(12))
        .size("2.5 MB")
        .preview(first_page, 560, 300)        // the thumbnail sent with the message
        .progress(download.progress())        // Some(0.0..=1.0) while downloading
        .downloaded(download.is_done())
        .on_download(|_, _, cx| download.start(cx))
        .on_open(|_, _, cx| open(cx)),
)"#,
        render: |_, window, cx| {
            let preview = mock_chat::document(
                DOC_PREVIEW,
                &"Quarterly report.pdf".into(),
                2_480_000,
                Some(12),
                Some(0),
                window,
                cx,
            );
            let pending = mock_chat::document(
                DOC_PENDING,
                &"Budget 2026.xlsx".into(),
                312_000,
                None,
                None,
                window,
                cx,
            );
            let downloading = coss_gpui::ChatDocument::new("chat-media-doc-progress", "photos.zip")
                .size("48.7 MB")
                .progress(Some(0.4));
            column()
                .child(
                    ChatMessage::new("chat-media-doc-1", ChatSide::Incoming)
                        .author("Alex")
                        .attachment(preview),
                )
                .child(ChatMessage::new("chat-media-doc-2", ChatSide::Outgoing).attachment(pending))
                .child(
                    ChatMessage::new("chat-media-doc-3", ChatSide::Incoming)
                        .attachment(downloading),
                )
                .into_any_element()
        },
    }),
    Block::H3("Location"),
    Block::Showcase(Preview {
        id: "chat-media-location",
        width: None,
        code: r#"ChatMessage::new(id, side).attachment(
    ChatLocation::new(id, map_image)
        .title("Central Station")
        .address("Platform 4, Main Square")
        .on_click(open_in_maps),
)"#,
        render: |_, _, _| {
            column()
                .child(
                    ChatMessage::new("chat-media-location-message", ChatSide::Incoming)
                        .author("Maya")
                        .attachment(
                            ChatLocation::new("chat-media-location-map", file("map-0.png"))
                                .title("Central Station")
                                .address("Platform 4, Main Square")
                                .on_click(|_, _, _| coss_gpui::probe::note("open")),
                        ),
                )
                .into_any_element()
        },
    }),
    Block::H2("API Reference"),
    Block::Table {
        head: &["Item", "Description"],
        rows: &[
            &[
                "ChatMessage::attachment(element)",
                "The attachment slot: the bubble gets p-1, the attachment fills it, children added before go above it (a quote) and after go below it (a caption), with the text padding.",
            ],
            &[
                "ChatImage::new(id, image, width, height)",
                "A photo. thumbnail shows a small preview while it loads; download(MediaDownload::Pending { size }) shows the download button; on_click opens it.",
            ],
            &[
                "ChatVideo::new(id, poster, width, height, duration)",
                "The poster, a play button and the duration. on_play tells the app.",
            ],
            &[
                "ChatSticker::new(id, image)",
                "A 160 × 160 image without a bubble (object-contain).",
            ],
            &[
                "ChatVoice::new(id, duration)",
                "Play/pause, the waveform (click or drag to seek; arrows, Home and End), the time and the speed button. Controlled: waveform, position, playing, speed; on_toggle, on_seek, on_speed (gets the next speed, next_voice_speed).",
            ],
            &[
                "ChatDocument::new(id, name)",
                "The file type tile (colored by document_tone), the name, pages · size · type and the download button. preview adds the first page above; progress (0 to 1) shows the Spinner and the Progress bar; downloaded removes the button and makes the row open the file (on_open).",
            ],
            &[
                "ChatLocation::new(id, map)",
                "The map image with title and address.",
            ],
            &[
                "Slider::waveform(samples)",
                "The Slider extension behind the voice message: bars instead of the track and thumb.",
            ],
            &[
                "MediaCorners",
                "InBubble (the bubble's corners minus the 4 px inset, read from the attachment slot) or Bare { side, grouped } (the media is the whole message and takes the bubble's corners).",
            ],
            &[
                "MediaImageCache",
                "The image cache with a memory budget and decoding at display size; ChatHistory installs one.",
            ],
            &[
                "media_size(width, height)",
                "The size a photo or video is shown at.",
            ],
        ],
    },
    Block::H2("Not ported"),
    Block::Bullets(&[
        "The waveform fills bar by bar (a bar turns played when the position passes its middle), not by a fraction of a bar.",
        "The file type tile shows the extension in text; there are no per-type icons (coss-gpui bundles only the Lucide icons the ported components use).",
        "Animated GIF and WebP go through GPUI's own loader at full size (still within the cache budget); photos are decoded at display size.",
        "The location pin is the Lucide `pin` already in coss-gpui (`map-pin` is not bundled).",
        "Albums (several photos in one bubble) and view-once media.",
    ]),
];
