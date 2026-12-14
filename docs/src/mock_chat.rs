//! Conversa de teste para o [`ChatHistory`]: até centenas de milhares de
//! mensagens geradas (texto curto e longo, respostas, fotos, vídeos,
//! figurinhas, áudios, documentos e localizações), sempre as mesmas para a
//! mesma semente, e as imagens delas gravadas uma vez em PNG numa pasta
//! temporária, como a mídia já baixada de um app de conversa (o `img` as
//! decodifica fora da thread da interface, como faria com as de verdade).
//!
//! Serve à página "Chat History" e à medida de desempenho (`bench`).

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use coss_gpui::kit::{
    AnyElement, App, ElementId, Entity, ImageSource, IntoElement, ParentElement, Resource,
    SharedString, Styled, Task, Window, div, prelude::FluentBuilder as _, px,
};
use coss_gpui::{
    ActiveTheme as _, Avatar, ChatDatePill, ChatDeliveryIndicator, ChatHistory, ChatHistorySource,
    ChatImage, ChatLocation, ChatMessage, ChatMessageActionToolbar, ChatMessageText,
    ChatReactionChip, ChatReactionPicker, ChatReplyReference, ChatReplyState, ChatRow, ChatSide,
    ChatSlice, ChatSticker, ChatVideo, ComposerState, DeliveryStatus, MediaDownload,
    ReactionOption,
};

/// Pessoas da conversa (as da demonstração do coss); 0 é quem usa o app.
pub const PEOPLE: [&str; 4] = ["You", "Maya", "Jordan", "Alex"];

const SHORT: &[&str] = &[
    "On my way",
    "Sounds good!",
    "Can we move it to 3?",
    "Haha yes",
    "I'll check and get back to you",
    "Did you see the new build?",
    "Thanks 🙏",
    "Lunch?",
    "Sure, send it over",
    "That works for me",
    "Running 5 min late",
    "Perfect 👍",
    "Who's bringing the projector?",
    "Let's sync tomorrow morning",
    "Nice!",
];

const LONG: &[&str] = &[
    "I went through the notes from yesterday and I think we can merge the two proposals: keep the onboarding flow from the first one, but use the simpler settings page from the second. That way we ship sooner and still get feedback on the part that matters.",
    "Quick update on the trip: the train leaves at 8:40 from platform 4, the hotel confirmed the late check-in, and the museum tickets are for Saturday at 11. If anyone wants to join the dinner on Friday, tell me before Thursday so I can book a bigger table.",
    "The numbers look much better after the cache change. The p95 went from 180 ms to 42 ms, memory is flat after an hour of scrolling, and the crash we saw on startup is gone. I'll write it up properly tomorrow, but it's safe to roll out to everyone.",
];

const CAPTIONS: &[&str] = &[
    "Look at this view",
    "From this morning",
    "The new office!",
    "Found it in the old box",
    "",
];

/// Nome, bytes, páginas e prévia da primeira página (índice de `page-N.png`).
type MockDocument = (&'static str, u32, Option<u32>, Option<usize>);
const DOCUMENTS: &[MockDocument] = &[
    ("Quarterly report.pdf", 2_480_000, Some(12), Some(0)),
    ("Budget 2026.xlsx", 312_000, None, None),
    ("Contract draft.docx", 98_000, Some(3), Some(1)),
    ("Slides final v3.pptx", 14_200_000, Some(24), Some(2)),
    ("photos.zip", 48_700_000, None, None),
    ("Boarding pass.pdf", 6_000, Some(2), Some(3)),
];

const PLACES: &[(&str, &str)] = &[
    ("Central Station", "Platform 4, Main Square"),
    ("Blue Door Café", "12 Harbor Street"),
    ("City Museum", "Museum Park, North entrance"),
];

/// Quantas imagens diferentes de cada tipo (repetidas ao longo da conversa).
const PHOTOS: usize = 120;
const POSTERS: usize = 48;
const STICKERS: usize = 24;
const MAPS: usize = 12;
const PAGES: usize = 4;

#[derive(Clone, Debug)]
pub enum MockBody {
    Text(SharedString),
    Photo {
        file: usize,
        width: u32,
        height: u32,
        caption: SharedString,
    },
    Video {
        file: usize,
        width: u32,
        height: u32,
        seconds: u64,
    },
    Sticker {
        file: usize,
    },
    Voice {
        seconds: u64,
    },
    Document {
        name: SharedString,
        bytes: u32,
        pages: Option<u32>,
        preview: Option<usize>,
    },
    Location {
        file: usize,
        title: SharedString,
        address: SharedString,
    },
}

#[derive(Clone, Debug)]
pub struct MockReply {
    pub id: u64,
    pub author: usize,
    pub preview: SharedString,
}

#[derive(Debug)]
pub struct MockMessage {
    pub id: u64,
    pub author: usize,
    /// Dia da conversa (0 = o primeiro) e minuto do dia.
    pub day: u32,
    pub minute: u32,
    pub body: MockBody,
    pub reply: Option<MockReply>,
}

pub type Msg = Rc<MockMessage>;

impl MockMessage {
    pub fn preview(&self) -> SharedString {
        match &self.body {
            MockBody::Text(text) => text.clone(),
            MockBody::Photo { caption, .. } if !caption.is_empty() => caption.clone(),
            MockBody::Photo { .. } => "Photo".into(),
            MockBody::Video { .. } => "Video".into(),
            MockBody::Sticker { .. } => "Sticker".into(),
            MockBody::Voice { .. } => "Voice message".into(),
            MockBody::Document { name, .. } => name.clone(),
            MockBody::Location { title, .. } => title.clone(),
        }
    }

    pub fn time(&self) -> SharedString {
        format!("{}:{:02}", self.minute / 60, self.minute % 60).into()
    }
}

/// Gerador xorshift: a mesma conversa a cada execução.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn below(&mut self, n: u64) -> u64 {
        self.next() % n.max(1)
    }
}

/// Proporções das fotos (largura, altura) com o lado maior de 1280 px.
const SHAPES: [(u32, u32); 6] = [
    (1280, 960),
    (960, 1280),
    (1280, 720),
    (720, 1280),
    (1080, 1080),
    (1280, 427),
];

pub fn photo_shape(file: usize) -> (u32, u32) {
    SHAPES[file % SHAPES.len()]
}

/// `count` mensagens, mais antiga primeiro.
pub fn generate(count: usize, seed: u64) -> Vec<Msg> {
    let mut rng = Rng(seed | 1);
    let mut out: Vec<Msg> = Vec::with_capacity(count);
    let mut day = 0;
    let mut minute = 8 * 60;
    let mut author = 1;
    for ix in 0..count {
        // Grupos de 1 a 4 mensagens da mesma pessoa.
        if rng.below(3) == 0 {
            author = rng.below(PEOPLE.len() as u64) as usize;
        }
        minute += 1 + rng.below(9) as u32;
        if minute >= 23 * 60 {
            day += 1;
            minute = 8 * 60 + rng.below(60) as u32;
        }
        let roll = rng.below(100);
        let body = match roll {
            0..=54 => MockBody::Text(SHORT[rng.below(SHORT.len() as u64) as usize].into()),
            55..=64 => MockBody::Text(LONG[rng.below(LONG.len() as u64) as usize].into()),
            65..=76 => {
                let file = rng.below(PHOTOS as u64) as usize;
                let (width, height) = photo_shape(file);
                MockBody::Photo {
                    file,
                    width,
                    height,
                    caption: CAPTIONS[rng.below(CAPTIONS.len() as u64) as usize].into(),
                }
            }
            77..=82 => {
                let file = rng.below(POSTERS as u64) as usize;
                let (width, height) = if file.is_multiple_of(3) {
                    (720, 1280)
                } else {
                    (1280, 720)
                };
                MockBody::Video {
                    file,
                    width,
                    height,
                    seconds: 3 + rng.below(300),
                }
            }
            83..=86 => MockBody::Sticker {
                file: rng.below(STICKERS as u64) as usize,
            },
            87..=92 => MockBody::Voice {
                seconds: 2 + rng.below(180),
            },
            93..=96 => {
                let (name, bytes, pages, preview) =
                    DOCUMENTS[rng.below(DOCUMENTS.len() as u64) as usize];
                MockBody::Document {
                    name: name.into(),
                    bytes,
                    pages,
                    preview,
                }
            }
            _ => {
                let (title, address) = PLACES[rng.below(PLACES.len() as u64) as usize];
                MockBody::Location {
                    file: rng.below(MAPS as u64) as usize,
                    title: title.into(),
                    address: address.into(),
                }
            }
        };
        // ~6% respondem a uma mensagem anterior, às vezes muito antes.
        let reply = (ix > 10 && rng.below(16) == 0).then(|| {
            let back = if rng.below(4) == 0 {
                1 + rng.below(ix as u64) as usize
            } else {
                1 + rng.below(40.min(ix as u64)) as usize
            };
            let quoted = &out[ix - back];
            MockReply {
                id: quoted.id,
                author: quoted.author,
                preview: quoted.preview(),
            }
        });
        out.push(Rc::new(MockMessage {
            id: ix as u64 + 1,
            author,
            day,
            minute,
            body,
            reply,
        }));
    }
    out
}

/// A fonte de teste: a conversa inteira na memória, entregue por páginas com
/// um atraso como o de um banco.
pub struct MockSource {
    messages: Rc<RefCell<Vec<Msg>>>,
    /// Apagadas para mim: as páginas seguintes não as trazem mais.
    deleted: RefCell<std::collections::HashSet<u64>>,
    latency: Duration,
}

impl MockSource {
    pub fn new(count: usize, latency: Duration) -> Self {
        Self::with_seed(count, 0x9E37_79B9_7F4A_7C15, latency)
    }

    /// Outra conversa (os canais da página Search Results).
    pub fn with_seed(count: usize, seed: u64, latency: Duration) -> Self {
        Self {
            messages: Rc::new(RefCell::new(generate(count, seed))),
            deleted: RefCell::default(),
            latency,
        }
    }

    fn index(&self, id: u64) -> Option<usize> {
        // Ids são 1..=n em ordem.
        let ix = id.checked_sub(1)? as usize;
        (ix < self.messages.borrow().len()).then_some(ix)
    }

    /// A mensagem que quem usa enviou daqui (texto, respondendo a
    /// `reply_to`), no fim da conversa; o [`ChatHistory::push`] a mostra.
    pub fn send(&self, text: SharedString, reply_to: Option<u64>) -> Msg {
        let mut messages = self.messages.borrow_mut();
        let last = messages.last().cloned();
        let reply = reply_to
            .and_then(|id| messages.get(id.checked_sub(1)? as usize).cloned())
            .map(|quoted| MockReply {
                id: quoted.id,
                author: quoted.author,
                preview: quoted.preview(),
            });
        let message = Rc::new(MockMessage {
            id: messages.len() as u64 + 1,
            author: 0,
            day: last.as_ref().map_or(0, |m| m.day),
            minute: last
                .as_ref()
                .map_or(8 * 60, |m| (m.minute + 1).min(23 * 60 + 59)),
            body: MockBody::Text(text),
            reply,
        });
        messages.push(message.clone());
        message
    }

    /// "Apagar para mim": some desta conversa (a lista tira a linha com
    /// [`ChatHistory::remove`]).
    pub fn delete(&self, id: u64) {
        self.deleted.borrow_mut().insert(id);
    }

    /// A mensagem `id`, se existe.
    pub fn get(&self, id: u64) -> Option<Msg> {
        self.index(id).map(|ix| self.messages.borrow()[ix].clone())
    }

    fn deliver<T: 'static>(&self, value: T, cx: &mut App) -> Task<T> {
        if self.latency.is_zero() {
            return Task::ready(value);
        }
        let timer = cx.background_executor().timer(self.latency);
        cx.spawn(async move |_| {
            timer.await;
            value
        })
    }

    fn slice(&self, range: std::ops::Range<usize>) -> ChatSlice<Msg> {
        let messages = self.messages.borrow();
        let deleted = self.deleted.borrow();
        let at_start = range.start == 0;
        let at_end = range.end >= messages.len();
        ChatSlice::new(
            messages[range]
                .iter()
                .filter(|m| !deleted.contains(&m.id))
                .cloned()
                .collect(),
            at_start,
            at_end,
        )
    }

    fn len(&self) -> usize {
        self.messages.borrow().len()
    }
}

impl ChatHistorySource for MockSource {
    type Message = Msg;
    type Key = u64;

    fn key(message: &Msg) -> u64 {
        message.id
    }

    fn latest(&self, limit: usize, cx: &mut App) -> Task<ChatSlice<Msg>> {
        let len = self.len();
        let slice = self.slice(len.saturating_sub(limit)..len);
        self.deliver(slice, cx)
    }

    fn older(&self, before: &u64, limit: usize, cx: &mut App) -> Task<ChatSlice<Msg>> {
        let end = self.index(*before).unwrap_or(0);
        let slice = self.slice(end.saturating_sub(limit)..end);
        self.deliver(slice, cx)
    }

    fn newer(&self, after: &u64, limit: usize, cx: &mut App) -> Task<ChatSlice<Msg>> {
        let start = self.index(*after).map_or(self.len(), |ix| ix + 1);
        let slice = self.slice(start..(start + limit).min(self.len()));
        self.deliver(slice, cx)
    }

    fn around(
        &self,
        target: &u64,
        before: usize,
        after: usize,
        cx: &mut App,
    ) -> Task<Option<ChatSlice<Msg>>> {
        let slice = self
            .index(*target)
            .map(|ix| self.slice(ix.saturating_sub(before)..(ix + after + 1).min(self.len())));
        self.deliver(slice, cx)
    }
}

// ---------------------------------------------------------------------------
// Imagens de teste

/// A pasta das imagens geradas (criada uma vez; as próximas execuções só
/// leem). Imagens procedurais: nada vem da internet.
pub fn media_dir() -> &'static PathBuf {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        let dir = std::env::temp_dir().join("coss-gpui-mock-media-v1");
        std::fs::create_dir_all(&dir).ok();
        let mut jobs: Vec<(PathBuf, u32, u32, usize, u8)> = Vec::new();
        for ix in 0..PHOTOS {
            let (w, h) = photo_shape(ix);
            jobs.push((dir.join(format!("photo-{ix}.png")), w, h, ix, 0));
        }
        for ix in 0..POSTERS {
            let (w, h) = if ix % 3 == 0 {
                (720, 1280)
            } else {
                (1280, 720)
            };
            jobs.push((dir.join(format!("poster-{ix}.png")), w, h, ix + 500, 0));
        }
        for ix in 0..STICKERS {
            jobs.push((dir.join(format!("sticker-{ix}.png")), 512, 512, ix, 1));
        }
        for ix in 0..MAPS {
            jobs.push((dir.join(format!("map-{ix}.png")), 560, 280, ix, 2));
        }
        for ix in 0..PAGES {
            jobs.push((dir.join(format!("page-{ix}.png")), 560, 300, ix, 3));
        }
        jobs.retain(|(path, ..)| !path.exists());
        let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
        let chunk = jobs.len().div_ceil(threads).max(1);
        std::thread::scope(|scope| {
            for part in jobs.chunks(chunk) {
                scope.spawn(move || {
                    for (path, w, h, seed, kind) in part {
                        let image = paint(*w, *h, *seed, *kind);
                        image.save(path).ok();
                    }
                });
            }
        });
        dir
    })
}

/// Uma imagem procedural: degradê com círculos (foto e pôster), um círculo
/// sobre fundo transparente (figurinha) ou um quadriculado de ruas (mapa).
fn paint(w: u32, h: u32, seed: usize, kind: u8) -> image::RgbaImage {
    let hue = (seed as f32 * 47.) % 360.;
    let rgb = |hue: f32, s: f32, l: f32| -> [u8; 3] {
        let c = (1. - (2. * l - 1.).abs()) * s;
        let x = c * (1. - ((hue / 60.) % 2. - 1.).abs());
        let m = l - c / 2.;
        let (r, g, b) = match (hue / 60.) as u32 {
            0 => (c, x, 0.),
            1 => (x, c, 0.),
            2 => (0., c, x),
            3 => (0., x, c),
            4 => (x, 0., c),
            _ => (c, 0., x),
        };
        [
            ((r + m) * 255.) as u8,
            ((g + m) * 255.) as u8,
            ((b + m) * 255.) as u8,
        ]
    };
    let (fw, fh) = (w as f32, h as f32);
    image::RgbaImage::from_fn(w, h, |x, y| {
        let (u, v) = (x as f32 / fw, y as f32 / fh);
        match kind {
            1 => {
                let d = ((u - 0.5).powi(2) + (v - 0.5).powi(2)).sqrt();
                if d < 0.42 {
                    let [r, g, b] = rgb(hue, 0.7, 0.55 + 0.2 * (0.42 - d));
                    image::Rgba([r, g, b, 255])
                } else {
                    image::Rgba([0, 0, 0, 0])
                }
            }
            3 => {
                // O alto de uma página: margem, um título colorido e linhas
                // de texto cinza.
                let (mx, my) = (48, 40);
                let line = (y >= my + 56) && ((y - my - 56) % 22 < 8);
                let width = w - mx - ((y / 22 * 37 + seed as u32 * 13) % 140);
                if x < mx || x >= w - mx || y < my {
                    image::Rgba([255, 255, 255, 255])
                } else if y < my + 24 && x < mx + 220 {
                    let [r, g, b] = rgb(hue, 0.55, 0.5);
                    image::Rgba([r, g, b, 255])
                } else if line && x < width {
                    image::Rgba([206, 208, 212, 255])
                } else {
                    image::Rgba([255, 255, 255, 255])
                }
            }
            2 => {
                let road = (x % 80 < 6) || (y % 64 < 6) || ((x + y) % 150 < 5);
                if road {
                    image::Rgba([250, 250, 245, 255])
                } else {
                    image::Rgba([218, 230, 214, 255])
                }
            }
            _ => {
                let mut l = 0.35 + 0.3 * v;
                for k in 0..3 {
                    let cx = ((seed * 31 + k * 17) % 100) as f32 / 100.;
                    let cy = ((seed * 53 + k * 29) % 100) as f32 / 100.;
                    let d = ((u - cx).powi(2) * (fw / fh) + (v - cy).powi(2)).sqrt();
                    if d < 0.18 {
                        l += 0.12;
                    }
                }
                let [r, g, b] = rgb((hue + 40. * u) % 360., 0.45, l.min(0.85));
                image::Rgba([r, g, b, 255])
            }
        }
    })
}

/// Uma imagem gerada (`photo-N.png`, `poster-N.png`) da pasta de teste.
pub fn file_source(name: String) -> ImageSource {
    ImageSource::Resource(Resource::Path(Arc::from(media_dir().join(name).as_path())))
}

// ---------------------------------------------------------------------------
// A linha de uma mensagem

/// O dia de uma mensagem como a pílula de data mostra.
fn day_label(day: u32) -> SharedString {
    const MONTHS: [&str; 12] = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    let month = MONTHS[(day / 28 % 12) as usize];
    let year = 2024 + day / (28 * 12);
    format!("{month} {}, {year}", day % 28 + 1).into()
}

fn avatar(author: usize, cx: &App) -> AnyElement {
    let name = PEOPLE[author];
    Avatar::new()
        .size(28.) // size-7
        .text_size(10.) // text-[.625rem]
        .fallback(Avatar::initials(name))
        .fallback_color(cx.theme().foreground)
        .into_any_element()
}

/// Desenha uma mensagem da conversa de teste. `history` recebe os cliques
/// nas citações.
pub fn render_row(
    history: &Entity<ChatHistory<MockSource>>,
    replies: Option<&Replies>,
    row: ChatRow<Msg>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let message = &row.message;
    let own = message.author == 0;
    let side = if own {
        ChatSide::Outgoing
    } else {
        ChatSide::Incoming
    };
    let new_day = row.previous.as_ref().is_none_or(|p| p.day != message.day);
    let grouped = !new_day
        && row
            .previous
            .as_ref()
            .is_some_and(|p| p.author == message.author);
    let group_end = row
        .next
        .as_ref()
        .is_none_or(|n| n.author != message.author || n.day != message.day);
    let id = message.id;
    let key = |part: &str| ElementId::Name(format!("mock-{part}-{id}").into());
    let parts = message_body(history, message, "mock", true, window, cx);
    let bubble = parts.bubble;

    let mut chat = ChatMessage::new(key("message"), side)
        .label(format!("{}, at {}", PEOPLE[message.author], message.time()))
        .grouped(grouped)
        .author(PEOPLE[message.author])
        .avatar(avatar(message.author, cx))
        .bubble(bubble)
        // Figurinha sem citação: sem balão, mas com a barra e o destaque.
        .bare(!bubble)
        .highlighted(row.highlighted)
        // A resposta: a caixa do balão (a origem da levantada) e o lugar
        // guardado enquanto ela está levantada.
        .when_some(replies, |this, replies| {
            let state = replies.state.read(cx);
            this.bubble_reference(state.bubble(&id))
                .lifted(state.is_lifted(&id))
        })
        .actions(actions(
            history,
            replies,
            id,
            own,
            !grouped,
            key("actions"),
            key("picker"),
        ))
        .children(parts.above)
        .when_some(parts.attachment, |this, attachment| {
            this.attachment(attachment)
        })
        .children(parts.below)
        .reactions(reaction_chips(history, id, own));
    if group_end {
        let mut footer = vec![div().child(message.time()).into_any_element()];
        if own {
            footer
                .push(ChatDeliveryIndicator::new(DeliveryStatus::Read, "Read").into_any_element());
        }
        chat = chat.footer(footer);
    }
    // pt-1 dentro do grupo, pt-5 entre grupos (o espaço da demonstração).
    let pt = if row.previous.is_none() {
        0.
    } else if grouped {
        4.
    } else {
        20.
    };
    div()
        .flex()
        .flex_col()
        .pt(px(pt))
        .when(new_day, |this| {
            this.child(
                div()
                    .flex()
                    .justify_center()
                    .pt(px(if row.previous.is_none() { 8. } else { 12. }))
                    .pb(px(8.))
                    .child(ChatDatePill::new(day_label(message.day))),
            )
        })
        .child(chat)
        .into_any_element()
}

/// O corpo de uma mensagem: o que vai acima do anexo (a citação e o texto),
/// o anexo e o que vai abaixo dele (a legenda); `bubble` falso para a
/// figurinha sem citação (solta). O mesmo corpo na linha e na mensagem
/// levantada da resposta (`prefix` separa os ids e as medidas das duas;
/// `navigate`: a citação leva à mensagem citada).
pub struct MessageParts {
    pub bubble: bool,
    pub above: Vec<AnyElement>,
    pub attachment: Option<AnyElement>,
    pub below: Vec<AnyElement>,
}

pub fn message_body(
    history: &Entity<ChatHistory<MockSource>>,
    message: &MockMessage,
    prefix: &'static str,
    navigate: bool,
    window: &mut Window,
    cx: &mut App,
) -> MessageParts {
    let own = message.author == 0;
    let id = message.id;
    let key = |part: &str| ElementId::Name(format!("{prefix}-{part}-{id}").into());
    let mut bubble = true;
    // Acima do anexo (a citação), o anexo e abaixo dele (a legenda).
    let mut body: Vec<AnyElement> = Vec::new();
    let mut attachment: Option<AnyElement> = None;
    let mut below: Vec<AnyElement> = Vec::new();
    if let Some(reply) = &message.reply {
        let history = history.clone();
        let target = reply.id;
        body.push(
            ChatReplyReference::new(key("quote"), PEOPLE[reply.author], reply.preview.clone())
                // Na mensagem levantada a citação não navega e fica
                // desabilitada (`disabled={!replyMessage || !onJump}`).
                .disabled(!navigate)
                .when(navigate, |this| {
                    this.on_click(move |_, cx| {
                        history.update(cx, |history, cx| {
                            history.jump_to(target, cx);
                        });
                    })
                })
                .into_any_element(),
        );
    }
    let quoted = message.reply.is_some();
    match &message.body {
        MockBody::Text(text) => body.push(ChatMessageText::new(text.clone()).into_any_element()),
        MockBody::Photo {
            file,
            width,
            height,
            caption,
        } => {
            attachment = Some(
                ChatImage::new(
                    key("photo"),
                    file_source(format!("photo-{file}.png")),
                    *width,
                    *height,
                )
                // Uma em cada cinco recebidas ainda não foi baixada (como no
                // Zapzap: a suíte acha uma perto do fim para baixar).
                .download(media_download(
                    id,
                    !own && id.is_multiple_of(5),
                    format!("{:.1} MB", 0.8 + (*file % 7) as f32 * 0.3),
                    window,
                ))
                .on_download(move |_, window, _| start_download(id, window))
                .into_any_element(),
            );
            if !caption.is_empty() {
                below.push(ChatMessageText::new(caption.clone()).into_any_element());
            }
        }
        MockBody::Video {
            file,
            width,
            height,
            seconds,
        } => {
            attachment = Some(
                ChatVideo::new(
                    key("video"),
                    file_source(format!("poster-{file}.png")),
                    *width,
                    *height,
                    Duration::from_secs(*seconds),
                )
                .download(media_download(
                    id,
                    id.is_multiple_of(7),
                    format!("{:.1} MB", *seconds as f32 * 0.4),
                    window,
                ))
                .on_download(move |_, window, _| start_download(id, window))
                .into_any_element(),
            );
        }
        MockBody::Sticker { file } => {
            bubble = quoted;
            body.push(
                ChatSticker::new(key("sticker"), file_source(format!("sticker-{file}.png")))
                    .into_any_element(),
            );
        }
        MockBody::Voice { seconds } => {
            attachment = Some(voice_with(prefix, id, *seconds, window, cx))
        }
        MockBody::Document {
            name,
            bytes,
            pages,
            preview,
        } => {
            attachment = Some(document_with(
                prefix, id, name, *bytes, *pages, *preview, window, cx,
            ))
        }
        MockBody::Location {
            file,
            title,
            address,
        } => {
            attachment = Some(
                ChatLocation::new(key("map"), file_source(format!("map-{file}.png")))
                    .title(title.clone())
                    .address(address.clone())
                    .into_any_element(),
            )
        }
    }

    MessageParts {
        bubble,
        above: body,
        attachment,
        below,
    }
}

/// Uma reação de uma mensagem: o emoji, quantas pessoas além de quem usa e
/// se quem usa reagiu com ele.
#[derive(Clone)]
struct Reaction {
    emoji: SharedString,
    others: usize,
    mine: bool,
}

thread_local! {
    /// As reações mudadas nesta sessão, por conversa e mensagem.
    static REACTIONS: std::cell::RefCell<std::collections::HashMap<(u64, u64), Vec<Reaction>>> =
        Default::default();
}

/// Os emojis do seletor (os da demonstração do coss).
fn emoji_options() -> Vec<ReactionOption> {
    [
        ("👍", "Thumbs up"),
        ("❤️", "Heart"),
        ("😂", "Laugh"),
        ("😮", "Surprised"),
        ("😢", "Sad"),
        ("🙏", "Thanks"),
    ]
    .into_iter()
    .map(|(emoji, label)| ReactionOption::new(emoji, label))
    .collect()
}

/// As reações de saída: algumas mensagens já chegam com reações de outros;
/// as cem últimas, sem nenhuma de quem usa.
fn initial_reactions(id: u64) -> Vec<Reaction> {
    let r = |emoji: &str, others: usize, mine: bool| Reaction {
        emoji: emoji.into(),
        others,
        mine,
    };
    match id % 11 {
        3 => vec![r("👍", 2, false)],
        7 => vec![r("❤️", 1, false), r("😂", 1, false)],
        9 if id < 99_900 => vec![r("🙏", 0, true)],
        _ => Vec::new(),
    }
}

fn reactions_of(history: &Entity<ChatHistory<MockSource>>, id: u64) -> Vec<Reaction> {
    let chat = history.entity_id().as_u64();
    REACTIONS
        .with(|map| map.borrow().get(&(chat, id)).cloned())
        .unwrap_or_else(|| initial_reactions(id))
}

/// Liga ou desliga a reação de quem usa com `emoji` (como o `toggleReaction`
/// da demonstração do coss) e mede a linha de novo.
fn toggle_reaction(
    history: &Entity<ChatHistory<MockSource>>,
    id: u64,
    emoji: &SharedString,
    cx: &mut App,
) {
    let mut list = reactions_of(history, id);
    match list.iter().position(|r| &r.emoji == emoji) {
        Some(ix) => {
            list[ix].mine = !list[ix].mine;
            if !list[ix].mine && list[ix].others == 0 {
                list.remove(ix);
            }
        }
        None => list.push(Reaction {
            emoji: emoji.clone(),
            others: 0,
            mine: true,
        }),
    }
    let chat = history.entity_id().as_u64();
    REACTIONS.with(|map| map.borrow_mut().insert((chat, id), list));
    history.update(cx, |history, cx| {
        history.update(&id, |_| {}, cx);
    });
}

/// A barra de ações da mensagem: o seletor de reação.
fn actions(
    history: &Entity<ChatHistory<MockSource>>,
    replies: Option<&Replies>,
    id: u64,
    own: bool,
    first_in_group: bool,
    toolbar: ElementId,
    picker: ElementId,
) -> ChatMessageActionToolbar {
    let reply = replies.map(|replies| {
        let replies = replies.clone();
        let history = history.clone();
        move |window: &mut Window, cx: &mut App| {
            // `onReply`: a rolagem até uma citação para, a mensagem sai do
            // balão e o compositor pega o foco.
            history.update(cx, |history, cx| history.cancel_jump(cx));
            let started = replies
                .state
                .update(cx, |state, cx| state.start(id, first_in_group, cx));
            if started {
                history.read(cx).scroll().set_at_bottom(false);
                let input = replies.composer.read(cx).input().clone();
                input.update(cx, |input, cx| input.focus(window, cx));
            }
        }
    });
    let removed = replies.map(|replies| replies.state.clone());
    let selected: Vec<SharedString> = reactions_of(history, id)
        .into_iter()
        .filter(|r| r.mine)
        .map(|r| r.emoji)
        .collect();
    let menu_history = history.clone();
    let history = history.clone();
    let picker = ChatReactionPicker::new(picker, emoji_options())
        .selected(selected)
        .labels("React to message", "React", "Choose a reaction")
        .popup_align(if own {
            coss_gpui::Align::Start
        } else {
            coss_gpui::Align::End
        })
        .on_select(move |emoji, _, cx| toggle_reaction(&history, id, emoji, cx));
    ChatMessageActionToolbar::new(toolbar, "Message actions")
        .reaction_picker(move |toolbar| picker.popup_anchor(toolbar))
        .when_some(reply, |this, reply| {
            this.reply(
                format!("Reply to {}", PEOPLE[usize::from(!own)]),
                "Reply",
                reply,
            )
        })
        .when(replies.is_some(), |this| {
            let copy = menu_history.clone();
            let delete = menu_history;
            this.menu("More actions", "More", move |menu| {
                menu.item(
                    coss_gpui::MenuItem::new("Copy text")
                        .icon(coss_gpui::IconName::Copy)
                        .on_click(move |_, cx| {
                            if let Some(message) = copy.read(cx).source().get(id) {
                                cx.write_to_clipboard(coss_gpui::kit::ClipboardItem::new_string(
                                    message.preview().to_string(),
                                ));
                            }
                        }),
                )
                .separator()
                .item(
                    coss_gpui::MenuItem::new("Delete for me")
                        .icon(coss_gpui::IconName::Trash)
                        .destructive()
                        .on_click(move |_, cx| {
                            // A levantada apagada não volta ao lugar.
                            if let Some(state) = &removed {
                                state.update(cx, |state, cx| state.removed(&id, cx));
                            }
                            delete.update(cx, |history, cx| {
                                history.source().delete(id);
                                history.remove(&id, cx);
                            });
                        }),
                )
            })
        })
}

/// A resposta da conversa: o estado ([`ChatReplyState`]) e o compositor que
/// pega o foco ao responder.
#[derive(Clone)]
pub struct Replies {
    pub state: Entity<ChatReplyState<u64>>,
    pub composer: Entity<ComposerState>,
}

/// Os chips das reações; clicar alterna a reação de quem usa.
fn reaction_chips(
    history: &Entity<ChatHistory<MockSource>>,
    id: u64,
    own: bool,
) -> Vec<AnyElement> {
    reactions_of(history, id)
        .into_iter()
        .map(|reaction| {
            let count = reaction.others + usize::from(reaction.mine);
            let people = if count == 1 { "person" } else { "people" };
            let label = format!(
                "{} {} reaction, {count} {people}",
                if reaction.mine { "Remove" } else { "Add" },
                reaction.emoji
            );
            let history = history.clone();
            let emoji = reaction.emoji.clone();
            ChatReactionChip::new(
                ElementId::Name(format!("mock-chip-{id}-{}", reaction.emoji).into()),
                reaction.emoji.clone(),
                count,
                reaction.mine,
            )
            .label(label)
            .popup_align(if own {
                coss_gpui::Align::End
            } else {
                coss_gpui::Align::Start
            })
            .on_click(move |_, cx| toggle_reaction(&history, id, &emoji, cx))
            .into_any_element()
        })
        .collect()
}

/// O estado de download de uma foto ou vídeo ainda não baixado.
fn media_download(id: u64, pending: bool, size: String, window: &mut Window) -> MediaDownload {
    if !pending {
        return MediaDownload::Ready;
    }
    let started = DOWNLOADS.with(|d| d.borrow().get(&id).copied());
    match started.map(|s| coss_gpui::clock::now().duration_since(s)) {
        None => MediaDownload::Pending { size: size.into() },
        Some(elapsed) if elapsed < DOWNLOAD => {
            window.request_animation_frame();
            MediaDownload::Downloading
        }
        Some(_) => MediaDownload::Ready,
    }
}

fn start_download(id: u64, window: &mut Window) {
    DOWNLOADS.with(|d| {
        d.borrow_mut()
            .entry(id)
            .or_insert_with(coss_gpui::clock::now);
    });
    window.refresh();
}

/// Estado simulado do áudio e dos downloads (o app de verdade tem o player e
/// o download; aqui o relógio faz o papel deles).
#[derive(Default, Clone, Copy)]
struct Playback {
    playing: bool,
    /// Posição (s) quando começou a tocar ou parou.
    base: f32,
    started: Option<std::time::Instant>,
    speed: f32,
}

thread_local! {
    static VOICE: std::cell::RefCell<std::collections::HashMap<u64, Playback>> = Default::default();
    static DOWNLOADS: std::cell::RefCell<std::collections::HashMap<u64, std::time::Instant>> = Default::default();
}

/// Duração simulada de um download.
const DOWNLOAD: Duration = Duration::from_millis(2500);

pub fn voice(id: u64, seconds: u64, window: &mut Window, cx: &mut App) -> AnyElement {
    voice_with("mock", id, seconds, window, cx)
}

/// [`voice`] com outro prefixo nos ids (a mensagem levantada da resposta).
fn voice_with(
    prefix: &str,
    id: u64,
    seconds: u64,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let total = seconds as f32;
    let now = coss_gpui::clock::now();
    let state = VOICE
        .with(|v| v.borrow().get(&id).copied())
        .unwrap_or(Playback {
            speed: 1.,
            ..Default::default()
        });
    let mut position = state.base
        + state
            .started
            .map_or(0., |s| now.duration_since(s).as_secs_f32() * state.speed);
    let mut playing = state.playing;
    // Tocando até o fim: volta ao começo e para. Pausado, o fim é um lugar
    // como outro (arrastar ou End até lá não reinicia o áudio).
    if !playing {
        position = position.min(total);
    } else if position >= total {
        position = 0.;
        playing = false;
        VOICE.with(|v| {
            v.borrow_mut().insert(
                id,
                Playback {
                    speed: state.speed,
                    ..Default::default()
                },
            )
        });
    }
    if playing {
        window.request_animation_frame();
    }
    let _ = cx;
    coss_gpui::ChatVoice::new(
        ElementId::Name(format!("{prefix}-voice-{id}").into()),
        Duration::from_secs(seconds),
    )
    .waveform(waveform(id))
    .position(Duration::from_secs_f32(position))
    .playing(playing)
    .speed(state.speed)
    .on_toggle(move |_, window, _| {
        VOICE.with(|v| {
            let mut v = v.borrow_mut();
            let s = v.entry(id).or_insert(Playback {
                speed: 1.,
                ..Default::default()
            });
            let now = coss_gpui::clock::now();
            if s.playing {
                s.base += s
                    .started
                    .map_or(0., |t| now.duration_since(t).as_secs_f32() * s.speed);
                s.started = None;
                s.playing = false;
            } else {
                // Do fim, toca de novo do começo.
                if s.base >= total {
                    s.base = 0.;
                }
                s.started = Some(now);
                s.playing = true;
                // Um áudio por vez: os outros pausam onde estão.
                for (other, o) in v.iter_mut() {
                    if *other != id && o.playing {
                        o.base += o
                            .started
                            .map_or(0., |t| now.duration_since(t).as_secs_f32() * o.speed);
                        o.started = None;
                        o.playing = false;
                    }
                }
            }
        });
        window.refresh();
    })
    .on_seek(move |to, window, _| {
        VOICE.with(|v| {
            let mut v = v.borrow_mut();
            let s = v.entry(id).or_insert(Playback {
                speed: 1.,
                ..Default::default()
            });
            s.base = to.as_secs_f32();
            s.started = s.playing.then(coss_gpui::clock::now);
        });
        window.refresh();
    })
    .on_speed(move |next, window, _| {
        VOICE.with(|v| {
            let mut v = v.borrow_mut();
            let s = v.entry(id).or_insert(Playback {
                speed: 1.,
                ..Default::default()
            });
            let now = coss_gpui::clock::now();
            if let Some(t) = s.started {
                s.base += now.duration_since(t).as_secs_f32() * s.speed;
                s.started = Some(now);
            }
            s.speed = next;
        });
        window.refresh();
    })
    .into_any_element()
}

/// 64 volumes de 0 a 100, como o WhatsApp manda: rajadas de fala com
/// pausas, as mesmas para a mesma mensagem.
pub fn waveform(id: u64) -> Vec<u8> {
    let mut rng = Rng(id.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let mut level = 30.;
    (0..64)
        .map(|ix| {
            let target = if rng.below(7) == 0 {
                8.
            } else {
                25. + rng.below(75) as f32
            };
            level = level * 0.45 + target * 0.55;
            // Começo e fim mais baixos (respiração).
            let edge = ((ix.min(63 - ix) as f32 + 1.) / 6.).min(1.);
            (level * edge).round() as u8
        })
        .collect()
}

/// O tamanho como os apps mostram: `6 KB`, `2.5 MB`.
fn file_size(bytes: u32) -> String {
    if bytes < 1_000_000 {
        format!("{} KB", (bytes as f32 / 1e3).round().max(1.))
    } else {
        format!("{:.1} MB", bytes as f32 / 1e6)
    }
}

pub fn document(
    id: u64,
    name: &SharedString,
    bytes: u32,
    pages: Option<u32>,
    preview: Option<usize>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    document_with("mock", id, name, bytes, pages, preview, window, cx)
}

/// [`document`] com outro prefixo nos ids (a mensagem levantada da resposta).
#[allow(clippy::too_many_arguments)]
fn document_with(
    prefix: &str,
    id: u64,
    name: &SharedString,
    bytes: u32,
    pages: Option<u32>,
    preview: Option<usize>,
    window: &mut Window,
    _cx: &mut App,
) -> AnyElement {
    let started = DOWNLOADS.with(|d| d.borrow().get(&id).copied());
    let elapsed = started.map(|s| coss_gpui::clock::now().duration_since(s));
    let progress = elapsed
        .filter(|e| *e < DOWNLOAD)
        .map(|e| e.as_secs_f32() / DOWNLOAD.as_secs_f32());
    if progress.is_some() {
        window.request_animation_frame();
    }
    // Um em cada três já veio baixado.
    let downloaded = id.is_multiple_of(3) || elapsed.is_some_and(|e| e >= DOWNLOAD);
    coss_gpui::ChatDocument::new(
        ElementId::Name(format!("{prefix}-doc-{id}").into()),
        name.clone(),
    )
    .pages(pages)
    .size(file_size(bytes))
    .when_some(preview, |this, page| {
        this.preview(file_source(format!("page-{page}.png")), 560, 300)
    })
    .progress(progress)
    .downloaded(downloaded)
    .on_download(move |_, window, _| {
        DOWNLOADS.with(|d| {
            d.borrow_mut()
                .entry(id)
                .or_insert_with(coss_gpui::clock::now);
        });
        window.refresh();
    })
    // Sem visualizador nesta página: o aviso chega ao "app" e o portão o vê.
    .on_open(|_, _, _| coss_gpui::probe::note("open document"))
    .into_any_element()
}

/// O contador da demonstração ("N loaded"), redesenhado a cada mudança do
/// histórico (a página não é avisada das mudanças dele).
pub struct HistoryStatus {
    history: Entity<ChatHistory<MockSource>>,
}

impl coss_gpui::kit::Render for HistoryStatus {
    fn render(
        &mut self,
        _: &mut Window,
        cx: &mut coss_gpui::kit::Context<Self>,
    ) -> impl IntoElement {
        let h = self.history.read(cx);
        let text = format!(
            "{} messages · {} loaded{}{}",
            h_count(h),
            h.len(),
            if h.at_start() {
                " · start reached"
            } else {
                ""
            },
            if h.at_end() {
                ""
            } else {
                " · away from the end"
            },
        );
        // Para os roteiros: no fim (1/0) e quantas mensagens carregadas.
        let at_end = if h.at_end() { 1. } else { 0. };
        let loaded = h.len() as f32;
        div()
            .relative()
            .text_size(px(12.))
            .text_color(cx.theme().muted_foreground)
            .child(text)
            .children(coss_gpui::probe::here(
                || "history-status/at-end".into(),
                "history-status",
                coss_gpui::probe::square(),
                Some(at_end),
            ))
            .children(coss_gpui::probe::here(
                || "history-status/loaded".into(),
                "history-status",
                coss_gpui::probe::square(),
                Some(loaded),
            ))
    }
}

fn h_count(_: &ChatHistory<MockSource>) -> &'static str {
    "100,000"
}

pub fn status(
    id: impl Into<ElementId>,
    history: &Entity<ChatHistory<MockSource>>,
    window: &mut Window,
    cx: &mut App,
) -> Entity<HistoryStatus> {
    let history = history.clone();
    window.use_keyed_state(id, cx, move |_, cx| {
        cx.observe(&history, |_, _, cx| cx.notify()).detach();
        HistoryStatus { history }
    })
}

/// O histórico de teste guardado pelo `id` (o mesmo a cada quadro).
pub fn history(
    id: impl Into<ElementId>,
    count: usize,
    latency: Duration,
    window: &mut Window,
    cx: &mut App,
) -> Entity<ChatHistory<MockSource>> {
    window.use_keyed_state(id, cx, move |_, cx| {
        ChatHistory::new(MockSource::new(count, latency), cx)
    })
}

/// O que o compositor faz com o texto enviado.
type SendHandler = Rc<dyn Fn(SharedString, &mut Window, &mut App)>;

/// A conversa com resposta e compositor (a página Chat History): o
/// [`ChatHistory`] com a camada da resposta ([`ChatReplyState`]) e, embaixo,
/// o compositor da demonstração do chat; enviar acrescenta a mensagem (com a
/// citação, respondendo) no fim da conversa. Esc cancela a resposta.
pub fn conversation_with_reply(
    id: &'static str,
    history: &Entity<ChatHistory<MockSource>>,
    label: &'static str,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    use coss_gpui::kit::InteractiveElement as _;
    let state =
        window.use_keyed_state(ElementId::Name(format!("{id}-reply").into()), cx, |_, _| {
            ChatReplyState::<u64>::new()
        });
    let composer_id = ElementId::Name(format!("{id}-composer").into());
    let composer = crate::pages::chat_demo::composer_state(&composer_id, window, cx);
    let replies = Replies {
        state: state.clone(),
        composer: composer.clone(),
    };
    let focused = state.read(cx).focused().copied();
    let overlay = focused.and_then(|key| {
        let message = history.read(cx).source().get(key)?;
        let own = message.author == 0;
        // O corpo inteiro da mensagem (o `ChatDemoMessageBody` da
        // demonstração): citação, texto e anexo.
        let parts = message_body(history, &message, "mock-lifted", false, window, cx);
        let preview = ChatReplyState::preview(
            &state,
            id,
            if own {
                ChatSide::Outgoing
            } else {
                ChatSide::Incoming
            },
            PEOPLE[message.author],
            if own {
                SharedString::from("Reply to your message")
            } else {
                format!("Reply to {}", PEOPLE[message.author]).into()
            },
            "Cancel reply",
            (!own).then(|| avatar(message.author, cx)),
            parts.above,
            cx,
        )?;
        Some(
            preview
                .bare(!parts.bubble)
                .when_some(parts.attachment, |this, attachment| {
                    this.attachment(attachment)
                })
                .children(parts.below)
                // A página fica sobre `background`, não sobre o `popover` do
                // chat do coss.
                .surface(cx.theme().background),
        )
    });
    let rows = history.clone();
    let row_replies = replies.clone();
    let mut conversation = ChatHistory::conversation(
        history,
        id,
        label,
        "Jump to latest",
        move |row, window, cx| render_row(&rows, Some(&row_replies), row, window, cx),
    )
    // A página fica sobre `background`, não sobre o `popover` do chat do
    // coss: o desbotado das bordas e o botão de ir ao fim na mesma cor.
    .surface(cx.theme().background)
    // Com a mensagem levantada, a conversa atrás fica inativa e parada
    // (`paused: replyFocus !== null` da demonstração).
    .inactive(focused.is_some())
    .paused(focused.is_some())
    .sticky_date(|message| day_label(message.day));
    if let Some(overlay) = overlay {
        conversation = conversation.overlay(overlay);
    }
    let replying = state
        .read(cx)
        .replying()
        .and_then(|key| history.read(cx).source().get(*key))
        .map(|message| message.author);
    let placeholder: SharedString = match replying {
        Some(author) => format!("Reply to {}…", PEOPLE[author]).into(),
        None => "Message the group…".into(),
    };
    let send_history = history.clone();
    let send_state = state.clone();
    let on_send: SendHandler = Rc::new(move |text, _window, cx| {
        let reply_to = send_state.update(cx, |state, cx| state.sent(cx));
        let message = send_history.read(cx).source().send(text, reply_to);
        send_history.update(cx, |history, cx| {
            history.scroll().set_at_bottom(true);
            history.push(message, cx);
        });
    });
    let composer = crate::pages::chat_demo::demo_composer_notice(
        composer_id,
        placeholder,
        false,
        false,
        cx.theme().background,
        None,
        on_send,
        window,
        cx,
    );
    let escape = state.clone();
    div()
        .id(ElementId::Name(format!("{id}-with-reply").into()))
        .on_key_down(move |event, _, cx| {
            if event.keystroke.key == "escape" && escape.read(cx).replying().is_some() {
                escape.update(cx, |state, cx| state.cancel(cx));
                cx.stop_propagation();
            }
        })
        .flex()
        .flex_col()
        .size_full()
        .min_h_0()
        .child(
            div()
                .relative()
                .flex()
                .flex_col()
                .flex_1()
                .min_h_0()
                .child(conversation),
        )
        .child(composer)
        .into_any_element()
}
