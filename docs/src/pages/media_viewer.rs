//! Página Media Viewer — extensão do coss-gpui (não existe no coss ui): o
//! visualizador de foto, vídeo, música, PDF e arquivo, com o motor falso
//! (`coss_gpui::media::fake`) no lugar do player, para os roteiros do portão
//! rodarem sem janela e sem som.

use std::cell::RefCell;
use std::sync::Arc;
use std::time::{Duration, Instant};

use coss_gpui::kit::{
    AnyElement, App, Context, Entity, FocusHandle, IntoElement, ParentElement as _, RenderImage,
    Styled as _, Window, div, px,
};
use coss_gpui::media::fake::{FakeEngine, FakeMedia};
use coss_gpui::media::playback::{MediaSession, PlaybackError, PlaybackStatus};
use coss_gpui::{
    Button, ButtonVariant, MediaViewer, ViewerContent, ViewerIntent, ViewerItem, ViewerKind,
    ViewerSender,
};

use crate::app::DocsApp;
use crate::mock_chat;
use crate::page::{Block, Preview};

pub const ID: &str = "media-viewer-demo";
/// Quanto a foto que baixa leva.
const DOWNLOAD: Duration = Duration::from_millis(2000);

/// O que cada item da demonstração é.
#[derive(Clone, Copy, PartialEq)]
enum Demo {
    Photo,
    Video,
    Audio,
    Pdf,
    Document,
    /// O vídeo num formato sem decodificador.
    Unsupported,
    /// A foto ainda não baixada (baixa ao abrir; a primeira tentativa falha).
    Download,
}

const ITEMS: [Demo; 7] = [
    Demo::Photo,
    Demo::Video,
    Demo::Audio,
    Demo::Pdf,
    Demo::Document,
    Demo::Unsupported,
    Demo::Download,
];

#[derive(Default)]
struct State {
    open: bool,
    index: usize,
    zoom: f32,
    page: usize,
    session: Option<(usize, Entity<MediaSession>)>,
    token: u64,
    focus: Option<FocusHandle>,
    /// A foto que baixa: quando começou e se a primeira tentativa já falhou.
    download: Option<Instant>,
    download_failed: bool,
    downloaded: bool,
    frame: Option<Arc<RenderImage>>,
    pages: Vec<Arc<RenderImage>>,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State { open: true, zoom: 1., ..Default::default() });
}

/// Um quadro procedural (degradê cinza: a ordem BGRA não importa).
fn picture(width: u32, height: u32, lines: bool) -> Arc<RenderImage> {
    let image = image::RgbaImage::from_fn(width, height, |x, y| {
        if lines {
            // Uma página: fundo claro e linhas de texto cinza.
            let row = y / 22;
            let text = y > 60 && y % 22 < 10 && x > 48 && x < width - 48 - (row * 37 % 120);
            let v = if text { 150 } else { 250 };
            image::Rgba([v, v, v, 255])
        } else {
            let v =
                (40. + 120. * (x as f32 / width as f32) + 40. * (y as f32 / height as f32)) as u8;
            image::Rgba([v, v, v, 255])
        }
    });
    Arc::new(RenderImage::new([image::Frame::new(image)]))
}

fn kind(demo: Demo) -> ViewerKind {
    match demo {
        Demo::Photo | Demo::Download => ViewerKind::Image,
        Demo::Video | Demo::Unsupported => ViewerKind::Video,
        Demo::Audio => ViewerKind::Audio,
        Demo::Pdf => ViewerKind::Pdf,
        Demo::Document => ViewerKind::Document,
    }
}

fn items() -> Vec<ViewerItem> {
    ITEMS
        .iter()
        .enumerate()
        .map(|(i, demo)| ViewerItem {
            kind: kind(*demo),
            name: format!("item-{i}").into(),
            thumbnail: match demo {
                Demo::Photo => Some(mock_chat::file_source("photo-3.png".into())),
                Demo::Video => Some(mock_chat::file_source("poster-1.png".into())),
                Demo::Download => Some(mock_chat::file_source("photo-7.png".into())),
                _ => None,
            },
        })
        .collect()
}

/// Troca de item: o player anterior fecha, o novo abre.
fn select(index: usize, window: &mut Window, cx: &mut App) {
    let old = STATE.with(|s| {
        let mut s = s.borrow_mut();
        s.index = index;
        s.zoom = 1.;
        s.page = 0;
        s.session.take()
    });
    if let Some((_, session)) = old {
        session.update(cx, |session, cx| session.close(window, cx));
    }
    let demo = ITEMS[index];
    let media = match demo {
        Demo::Video => Some(FakeMedia {
            duration: Duration::from_secs(12),
            frame: Some(STATE.with(|s| {
                s.borrow_mut()
                    .frame
                    .get_or_insert_with(|| picture(640, 360, false))
                    .clone()
            })),
            has_audio: true,
            fail: None,
            autoplay: true,
        }),
        Demo::Audio => Some(FakeMedia {
            duration: Duration::from_secs(30),
            frame: None,
            has_audio: true,
            fail: None,
            autoplay: true,
        }),
        Demo::Unsupported => Some(FakeMedia {
            duration: Duration::ZERO,
            frame: None,
            has_audio: false,
            fail: Some(PlaybackError::Unsupported),
            autoplay: true,
        }),
        _ => None,
    };
    if let Some(media) = media {
        let token = STATE.with(|s| {
            let mut s = s.borrow_mut();
            s.token += 1;
            s.token
        });
        let session = MediaSession::new(Box::new(FakeEngine::new(media)), token, cx);
        STATE.with(|s| s.borrow_mut().session = Some((index, session)));
    }
    if demo == Demo::Download {
        STATE.with(|s| {
            let mut s = s.borrow_mut();
            if !s.downloaded {
                s.download = Some(coss_gpui::clock::instant());
            }
        });
    }
    window.refresh();
}

fn on_intent(intent: ViewerIntent, window: &mut Window, cx: &mut App) {
    let index = STATE.with(|s| s.borrow().index);
    match intent {
        ViewerIntent::Close => {
            let old = STATE.with(|s| {
                let mut s = s.borrow_mut();
                s.open = false;
                s.session.take()
            });
            if let Some((_, session)) = old {
                session.update(cx, |session, cx| session.close(window, cx));
            }
        }
        ViewerIntent::Previous if index > 0 => select(index - 1, window, cx),
        ViewerIntent::Next if index + 1 < ITEMS.len() => select(index + 1, window, cx),
        ViewerIntent::Select(i) => select(i, window, cx),
        ViewerIntent::Playback(playback) => {
            if let Some((_, session)) = STATE.with(|s| s.borrow().session.clone()) {
                session.update(cx, |session, cx| session.apply(playback, cx));
            }
        }
        ViewerIntent::Zoom(zoom) => STATE.with(|s| s.borrow_mut().zoom = zoom),
        ViewerIntent::Page(page) => STATE.with(|s| s.borrow_mut().page = page),
        ViewerIntent::Retry => STATE.with(|s| {
            let mut s = s.borrow_mut();
            s.download = Some(coss_gpui::clock::instant());
        }),
        // Sem programa padrão nem disco na documentação: o aviso conta.
        ViewerIntent::OpenExternal => coss_gpui::probe::note("open-external"),
        ViewerIntent::Save => coss_gpui::probe::note("save"),
        _ => {}
    }
    window.refresh();
}

fn content(window: &mut Window, cx: &mut Context<DocsApp>) -> ViewerContent {
    let (index, page) = STATE.with(|s| {
        let s = s.borrow();
        (s.index, s.page)
    });
    match ITEMS[index] {
        Demo::Photo => ViewerContent::Image(mock_chat::file_source("photo-3.png".into())),
        Demo::Download => {
            let (started, failed, done) = STATE.with(|s| {
                let s = s.borrow();
                (s.download, s.download_failed, s.downloaded)
            });
            if done {
                return ViewerContent::Image(mock_chat::file_source("photo-7.png".into()));
            }
            let Some(started) = started else {
                return ViewerContent::Failed {
                    title: "Couldn't download".into(),
                    description: "Check your connection and try again.".into(),
                    retry: true,
                    open_external: false,
                };
            };
            let elapsed = coss_gpui::clock::since(started);
            // A primeira tentativa cai na metade; a segunda termina.
            if !failed && elapsed >= DOWNLOAD / 2 {
                STATE.with(|s| {
                    let mut s = s.borrow_mut();
                    s.download_failed = true;
                    s.download = None;
                });
                return content(window, cx);
            }
            if elapsed >= DOWNLOAD {
                STATE.with(|s| {
                    let mut s = s.borrow_mut();
                    s.downloaded = true;
                    s.download = None;
                });
                return content(window, cx);
            }
            window.request_animation_frame();
            ViewerContent::Downloading {
                progress: elapsed.as_secs_f32() / DOWNLOAD.as_secs_f32(),
            }
        }
        Demo::Pdf => {
            let pages = STATE.with(|s| {
                let mut s = s.borrow_mut();
                if s.pages.is_empty() {
                    s.pages = (0..6).map(|_| picture(600, 800, true)).collect();
                }
                s.pages.clone()
            });
            ViewerContent::Pdf {
                page: Some(pages[page.min(pages.len() - 1)].clone()),
                index: page,
                count: pages.len(),
            }
        }
        Demo::Document => ViewerContent::Document {
            name: "Budget.xlsx".into(),
            detail: "XLSX · 18 KB".into(),
            thumbnail: None,
        },
        demo @ (Demo::Video | Demo::Audio | Demo::Unsupported) => {
            let session = STATE.with(|s| s.borrow().session.clone());
            let Some((_, session)) = session else {
                return ViewerContent::Loading;
            };
            session.update(cx, |session, cx| session.sync(window, cx));
            let (state, frame) = {
                let s = session.read(cx);
                (s.state().clone(), s.frame().cloned())
            };
            if let PlaybackStatus::Failed(_) = state.status {
                return ViewerContent::Failed {
                    title: "Can't play this video".into(),
                    description: "This format isn't supported here. Open it in another app.".into(),
                    retry: false,
                    open_external: true,
                };
            }
            if state.status == PlaybackStatus::Loading {
                return ViewerContent::Loading;
            }
            if demo == Demo::Audio {
                ViewerContent::Audio {
                    cover: None,
                    title: "Field recording".into(),
                    artist: "Maya".into(),
                    state,
                }
            } else {
                ViewerContent::Video { frame, state }
            }
        }
    }
}

fn demo(_: &DocsApp, window: &mut Window, cx: &mut Context<DocsApp>) -> AnyElement {
    let focus = STATE.with(|s| s.borrow().focus.clone()).unwrap_or_else(|| {
        let focus = cx.focus_handle();
        STATE.with(|s| s.borrow_mut().focus = Some(focus.clone()));
        focus
    });
    let open = STATE.with(|s| s.borrow().open);
    let frame = div().relative().w_full().h(px(560.)).overflow_hidden();
    if !open {
        return frame
            .flex()
            .items_center()
            .justify_center()
            .child(coss_gpui::probe::wrap(
                Button::new("media-viewer-reopen")
                    .variant(ButtonVariant::Outline)
                    .label("Open viewer")
                    .on_click(|_, window, cx| {
                        STATE.with(|s| s.borrow_mut().open = true);
                        select(0, window, cx);
                    }),
                || "media-viewer-reopen".into(),
                "viewer-action",
                None,
                true,
            ))
            .into_any_element();
    }
    // Aberto, o visualizador fica com o foco (o aplicativo faz o mesmo ao
    // abrir e devolve o foco anterior ao fechar).
    if !focus.contains_focused(window, cx) {
        window.focus(&focus, cx);
    }
    // A primeira abertura do item atual (a página começa no primeiro).
    let index = STATE.with(|s| s.borrow().index);
    let needs_session = matches!(ITEMS[index], Demo::Video | Demo::Audio | Demo::Unsupported)
        && STATE.with(|s| s.borrow().session.is_none());
    if needs_session {
        select(index, window, cx);
    }
    let zoom = STATE.with(|s| s.borrow().zoom);
    let content = content(window, cx);
    let viewer = MediaViewer::new(ID, &focus, content)
        .items(items(), index)
        .sender(ViewerSender {
            name: "Maya".into(),
            avatar: None,
            subtitle: "Today at 14:32".into(),
        })
        .zoom(zoom)
        .wheel_zoom(true)
        .can_save(true)
        .can_open_external(true)
        .on_intent(on_intent);
    frame.child(viewer).into_any_element()
}

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Media Viewer",
        description: "Not part of coss ui. Opens a photo, video, song, PDF or file from a conversation over the whole window.",
    },
    Block::Text(
        "A coss-gpui extension composed of its own documented pieces: Media Viewer Header (sender, date, position, actions, close), Media Stage (the media and the previous and next attachment arrows), Media Player Controls, Page Navigator, Zoom Controls and Thumbnail Strip, with Separators between them, Spinner and Progress while loading, and Empty for errors and files without a preview. The layout is stable: the header, the stage, the arrows, the 56 px controls area and the strip keep their place and size for every kind of attachment and state; only the content changes. The side arrows (left and right) move between attachments and the header says the position (3 of 7); a PDF's pages move with the up and down arrows next to \"Page 3 of 6\" in the controls area. It plays nothing: the app passes the state (`ViewerContent`, the player's `PlaybackState`) and gets back intents (`ViewerIntent`). This demo uses the fake engine (`media::fake`), driven by the coss-gpui clock, so it runs without a window or sound in the gate.",
    ),
    Block::H2("Keyboard"),
    Block::Table {
        head: &["Key", "Action"],
        rows: &[
            &["Esc", "Close"],
            &["← / →", "Previous and next item"],
            &["Space, K", "Play and pause"],
            &["J / L", "Back and forward 5 s"],
            &["M", "Mute"],
            &["+ / − / 0", "Zoom in, out, fit"],
            &["Page Up / Page Down, ↑ / ↓", "PDF page"],
        ],
    },
    Block::Text(
        "A focused control keeps its own keys: the arrows move a focused Slider and Space presses a focused Button, as in any form.",
    ),
    Block::H2("Mouse and touchpad"),
    Block::Text(
        "With `wheel_zoom(true)` the mouse wheel and the touchpad pinch zoom the photo, the PDF page and the video, anchored on the pointer, and send `ViewerIntent::Zoom`; a zoomed media follows a drag. The video keeps its player controls in the controls area and zooms by the wheel and the keyboard. Numbers in Media Stage (Layout rules). Without it the wheel only moves a zoomed media.",
    ),
    Block::H2("Demo"),
    Block::Showcase(Preview {
        id: "media_viewer-demo",
        width: None,
        code: "MediaViewer::new(\"viewer\", &focus, content).items(items, index).sender(sender).zoom(zoom).wheel_zoom(true).on_intent(handle)",
        render: demo,
    }),
];
