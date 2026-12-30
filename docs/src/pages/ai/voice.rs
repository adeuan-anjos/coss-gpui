//! Páginas Agent Bot, Voice Orb, Voice Wave, Dictation, Voice Call, Voice
//! Selector e Transcript. Nenhuma abre o microfone: o som é de mentira.

use std::time::{Duration, Instant};

use coss_gpui::kit::{
    AnyElement, App, Entity, IntoElement, ParentElement as _, SharedString, Styled as _, Window,
    div, px,
};
use coss_gpui::{
    ActiveTheme as _, AgentBot, BotMood, BotShape, Button, ButtonSize, ButtonVariant, Composer,
    ComposerActionGroup, ComposerActions, ComposerInput, ComposerState, ComposerSubmit,
    ComposerVoice, DictationButton, DictationState, IconName, LiveTranscript, MicSelector,
    Transcript, TranscriptLine, VoiceCall, VoiceCallBar, VoiceCaption, VoiceLevel, VoiceOption,
    VoiceOrb, VoiceSelector, VoiceState, VoiceWave, VoiceWaveKind,
};

use super::{Replay, named};
use crate::page::{Block, Preview};
use crate::pages::util::{col, row};

/// Uma fala de mentira: sílabas, com pausas entre as frases.
pub(super) fn speech(at: Duration) -> f32 {
    let t = at.as_secs_f32();
    let phrase = ((t * 0.9).sin() * 1.6 + 0.9).clamp(0., 1.);
    let syllable = 0.5 + 0.5 * (t * 15.).sin();
    let accent = 0.55 + 0.45 * (t * 4.3 + (t * 1.7).sin()).sin();
    0.04 + 0.9 * phrase * (0.25 + 0.75 * syllable) * accent
}

/// O volume de um exemplo, e há quanto tempo ele corre.
fn sound(id: &'static str, window: &mut Window, cx: &mut App) -> (VoiceLevel, Duration) {
    let state = window.use_keyed_state(id, cx, |_, _| {
        (VoiceLevel::new(), coss_gpui::clock::instant())
    });
    let (level, started) = state.read(cx).clone();
    window.request_animation_frame();
    let at = coss_gpui::clock::since(started);
    level.set(speech(at));
    (level, at)
}

// ----------------------------------------------------------------- Agent Bot

const MOODS: [(BotMood, &str); 10] = [
    (BotMood::Idle, "Idle"),
    (BotMood::Listening, "Listening"),
    (BotMood::Thinking, "Thinking"),
    (BotMood::Working, "Working"),
    (BotMood::Speaking, "Speaking"),
    (BotMood::Happy, "Happy"),
    (BotMood::Asking, "Asking"),
    (BotMood::Surprised, "Surprised"),
    (BotMood::Sad, "Sad"),
    (BotMood::Asleep, "Asleep"),
];

const SHAPES: [(BotShape, &str); 9] = [
    (BotShape::Round, "Round"),
    (BotShape::Square, "Square"),
    (BotShape::Pebble, "Pebble"),
    (BotShape::Flower, "Flower"),
    (BotShape::Gem, "Gem"),
    (BotShape::Star, "Star"),
    (BotShape::Drop, "Drop"),
    (BotShape::Cloud, "Cloud"),
    (BotShape::Cat, "Cat"),
];

fn bot_hero(window: &mut Window, cx: &mut App) -> AnyElement {
    let state = window.use_keyed_state("agent-bot-hero-state", cx, |_, _| (0usize, 0usize));
    let (mood, poke) = *state.read(cx);
    let moods = MOODS.iter().enumerate().map(|(ix, (_, name))| {
        let state = state.clone();
        let button = Button::new(("agent-bot-mood", ix))
            .size(ButtonSize::Sm)
            .variant(if ix == mood {
                ButtonVariant::Secondary
            } else {
                ButtonVariant::Ghost
            })
            .label(*name)
            .on_click(move |_, _, cx| {
                state.update(cx, |state, cx| {
                    state.0 = ix;
                    cx.notify();
                })
            });
        let key = format!("agent-bot-mood/{}", name.to_lowercase());
        let on = if ix == mood { 1. } else { 0. };
        coss_gpui::probe::wrap(button, move || key, "bot-mood", Some(on), true)
    });
    let spin = state.clone();
    col(24.)
        .items_center()
        .child(
            AgentBot::new("agent-bot-hero")
                .mood(MOODS[mood].0)
                .poke(poke)
                .size(180.),
        )
        .child(
            row(4.)
                .flex_wrap()
                .justify_center()
                .max_w(px(460.))
                .children(moods),
        )
        .child(
            Button::new("agent-bot-poke")
                .size(ButtonSize::Sm)
                .variant(ButtonVariant::Outline)
                .icon(IconName::RotateCcw)
                .label("Spin")
                .on_click(move |_, _, cx| {
                    spin.update(cx, |state, cx| {
                        state.1 += 1;
                        cx.notify();
                    })
                }),
        )
        .into_any_element()
}

fn bot_moods(cx: &App) -> AnyElement {
    row(24.)
        .flex_wrap()
        .justify_center()
        .px(px(24.))
        .children(MOODS.iter().enumerate().map(|(ix, (mood, name))| {
            named(
                AgentBot::new(("agent-bot-all", ix)).mood(*mood).size(84.),
                name,
                cx,
            )
        }))
        .into_any_element()
}

fn bot_shapes(cx: &App) -> AnyElement {
    let theme = *cx.theme();
    let colors = [
        theme.foreground,
        theme.info,
        theme.success,
        theme.warning,
        theme.destructive,
    ];
    row(28.)
        .flex_wrap()
        .justify_center()
        .px(px(24.))
        .children(SHAPES.iter().enumerate().map(|(ix, (shape, name))| {
            named(
                AgentBot::new(("agent-bot-shape", ix))
                    .shape(*shape)
                    .color(colors[ix % colors.len()])
                    .size(72.),
                name,
                cx,
            )
        }))
        .into_any_element()
}

fn bot_sizes(cx: &App) -> AnyElement {
    row(24.)
        .children([20., 28., 40., 64., 96.].map(|size| {
            AgentBot::new(("agent-bot-size", size as usize))
                .color(cx.theme().info)
                .size(size)
        }))
        .into_any_element()
}

pub const BOT: &[Block] = &[
    Block::Title {
        title: "Agent Bot",
        description: "The face of an agent. It looks around, listens, thinks, works and celebrates.",
    },
    Block::Preview(Preview {
        id: "agent-bot",
        width: None,
        code: r#"AgentBot::new("bot").mood(BotMood::Idle).size(180.)"#,
        render: |_, window, cx| bot_hero(window, cx),
    }),
    Block::Text(
        "Not part of coss ui: a coss-gpui extension, drawn in code. There is no image or video: a body of one color and two eyes that live on a sphere, so they thin out near the edge and slide behind it when the bot spins.",
    ),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::{AgentBot, BotMood, BotShape};"),
    Block::Code(r#"AgentBot::new("bot").mood(BotMood::Working)"#),
    Block::Bullets(&[
        "Keep the same id while the mood changes: the body goes from one to the other without starting over, even in the middle of a jump.",
        "`mood` also takes an `AgentStatus` or a `VoiceState`, so the state you already have drives the face.",
        "The eyes follow the pointer. Turn it off with `follow_pointer(false)` and the bot looks around by itself.",
        "In a long list use `animated(false)`: a still bot asks for no frames.",
        "With reduced motion it rests in the pose of its mood.",
    ]),
    Block::H2("Examples"),
    Block::H3("Moods"),
    Block::Preview(Preview {
        id: "agent-bot-moods",
        width: None,
        code: r#"AgentBot::new("bot").mood(BotMood::Thinking)"#,
        render: |_, _, cx| bot_moods(cx),
    }),
    Block::H3("Shapes"),
    Block::Preview(Preview {
        id: "agent-bot-shapes",
        width: None,
        code: r#"AgentBot::new("bot").shape(BotShape::Cat).color(theme.info).size(72.)"#,
        render: |_, _, cx| bot_shapes(cx),
    }),
    Block::H3("Sizes"),
    Block::Preview(Preview {
        id: "agent-bot-sizes",
        width: None,
        code: r#"AgentBot::new("bot").size(28.)"#,
        render: |_, _, cx| bot_sizes(cx),
    }),
    Block::H2("API Reference"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &["mood", "impl Into<BotMood>", "Idle", "What it is doing"],
            &[
                "shape",
                "BotShape",
                "Round",
                "One of 9, or `Custom(fn(f32) -> f32)`",
            ],
            &["size", "f32", "64", "Side in px; the body takes 80% of it"],
            &["color", "Hsla", "foreground", "Color of the body"],
            &["eye_color", "Hsla", "contrast", "Color of the eyes"],
            &[
                "level",
                "&VoiceLevel",
                "-",
                "Volume that moves it while it speaks or listens",
            ],
            &[
                "follow_pointer",
                "bool",
                "true",
                "The eyes follow the pointer",
            ],
            &["poke", "usize", "0", "Each new number makes it spin once"],
            &["animated", "bool", "true", "Off, it rests in its pose"],
        ],
    },
];

// ----------------------------------------------------------------- Voice Orb

fn orb_hero(window: &mut Window, cx: &mut App) -> AnyElement {
    let (level, _) = sound("voice-orb-sound", window, cx);
    VoiceOrb::new("voice-orb-hero", VoiceState::Speaking)
        .level(&level)
        .size(220.)
        .into_any_element()
}

fn orb_states(window: &mut Window, cx: &mut App) -> AnyElement {
    let (level, _) = sound("voice-orb-states-sound", window, cx);
    let states = [
        VoiceState::Connecting,
        VoiceState::Listening,
        VoiceState::Thinking,
        VoiceState::Speaking,
        VoiceState::Muted,
    ];
    row(20.)
        .flex_wrap()
        .justify_center()
        .children(states.map(|state| {
            named(
                VoiceOrb::new(("voice-orb-state", state as usize), state)
                    .level(&level)
                    .size(104.),
                match state {
                    VoiceState::Connecting => "Connecting",
                    VoiceState::Listening => "Listening",
                    VoiceState::Thinking => "Thinking",
                    VoiceState::Speaking => "Speaking",
                    _ => "Muted",
                },
                cx,
            )
        }))
        .into_any_element()
}

fn orb_bot(window: &mut Window, cx: &mut App) -> AnyElement {
    let (level, _) = sound("voice-orb-bot-sound", window, cx);
    let color = cx.theme().info;
    VoiceOrb::new("voice-orb-bot", VoiceState::Speaking)
        .level(&level)
        .color(color)
        .size(200.)
        .child(
            AgentBot::new("voice-orb-bot-face")
                .mood(VoiceState::Speaking)
                .level(&level)
                .color(color)
                .size(132.),
        )
        .into_any_element()
}

pub const ORB: &[Block] = &[
    Block::Title {
        title: "Voice Orb",
        description: "The presence of an agent in a voice conversation. Its waves swell with the volume.",
    },
    Block::Preview(Preview {
        id: "voice-orb",
        width: None,
        code: r#"VoiceOrb::new("orb", VoiceState::Speaking).level(&level).size(220.)"#,
        render: |_, window, cx| orb_hero(window, cx),
    }),
    Block::Text("Not part of coss ui: a coss-gpui extension. The sound on this page is made up."),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::{VoiceLevel, VoiceOrb, VoiceState};"),
    Block::Code(
        r#"// One clone goes to the audio thread, the other to the component.
let level = VoiceLevel::new();
let audio = level.clone();
stream.on_samples(move |samples| audio.push_samples(samples));

VoiceOrb::new("orb", VoiceState::Listening).level(&level)"#,
    ),
    Block::Bullets(&[
        "`push_samples` turns samples from -1 to 1 into a volume. If you already have one, use `set`.",
        "The component reads the volume on every frame and smooths it. You do not need to redraw when the sound changes.",
        "A child takes the place of the disc in the middle.",
    ]),
    Block::H2("Examples"),
    Block::H3("States"),
    Block::Preview(Preview {
        id: "voice-orb-states",
        width: None,
        code: r#"VoiceOrb::new("orb", VoiceState::Thinking).size(104.)"#,
        render: |_, window, cx| orb_states(window, cx),
    }),
    Block::H3("With an Agent Bot"),
    Block::Preview(Preview {
        id: "voice-orb-with-bot",
        width: None,
        code: r#"VoiceOrb::new("orb", state)
    .level(&level)
    .color(theme.info)
    .child(AgentBot::new("bot").mood(state).level(&level).color(theme.info).size(132.))"#,
        render: |_, window, cx| orb_bot(window, cx),
    }),
    Block::H2("API Reference"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &["level", "&VoiceLevel", "-", "Volume of who is talking"],
            &["size", "f32", "160", "Side in px, waves included"],
            &[
                "color",
                "Hsla",
                "foreground",
                "Color of the disc and the waves",
            ],
            &["child", "impl IntoElement", "-", "What goes in the middle"],
        ],
    },
];

// ---------------------------------------------------------------- Voice Wave

fn wave_hero(window: &mut Window, cx: &mut App) -> AnyElement {
    let (level, _) = sound("voice-wave-sound", window, cx);
    div()
        .w(px(420.))
        .max_w_full()
        .child(VoiceWave::new("voice-wave-hero", &level).height(48.))
        .into_any_element()
}

fn wave_bars(window: &mut Window, cx: &mut App) -> AnyElement {
    let (level, _) = sound("voice-wave-bars-sound", window, cx);
    row(40.)
        .child(
            VoiceWave::new("voice-wave-bars", &level)
                .kind(VoiceWaveKind::Bars(5))
                .height(24.),
        )
        .child(
            VoiceWave::new("voice-wave-bars-many", &level)
                .kind(VoiceWaveKind::Bars(24))
                .height(48.)
                .color(cx.theme().info),
        )
        .into_any_element()
}

pub const WAVE: &[Block] = &[
    Block::Title {
        title: "Voice Wave",
        description: "The sound the microphone hears right now.",
    },
    Block::Preview(Preview {
        id: "voice-wave",
        width: None,
        code: r#"VoiceWave::new("wave", &level).height(48.)"#,
        render: |_, window, cx| wave_hero(window, cx),
    }),
    Block::Text(
        "Not part of coss ui: a coss-gpui extension. For a recording that is already finished, use the waveform of Slider.",
    ),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::{VoiceLevel, VoiceWave, VoiceWaveKind};"),
    Block::Code(r#"VoiceWave::new("wave", &level)"#),
    Block::Bullets(&[
        "It moves with the clock of the monitor, not with the blocks of the microphone, which arrive unevenly.",
        "Silence is a row of dots, so the wave is never empty.",
        "`active(false)` freezes it where it is.",
    ]),
    Block::H2("Examples"),
    Block::H3("Bars"),
    Block::Preview(Preview {
        id: "voice-wave-kinds",
        width: None,
        code: r#"VoiceWave::new("wave", &level).kind(VoiceWaveKind::Bars(5))"#,
        render: |_, window, cx| wave_bars(window, cx),
    }),
    Block::H2("API Reference"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "kind",
                "VoiceWaveKind",
                "History",
                "The last seconds, or a few bars in place",
            ],
            &["active", "bool", "true", "Off, it keeps still"],
            &["height", "f32", "24", "Height in px"],
            &["color", "Hsla", "text color", "Color of the bars"],
        ],
    },
];

// ----------------------------------------------------------------- Dictation

/// O que o modelo entende primeiro, e o que entende uma palavra depois.
const MISHEARD: [(&str, &str); 4] = [
    ("preferences,", "preference is"),
    ("address", "a dress"),
    ("pipeline", "pipe line"),
    ("lockfile", "log file"),
];
/// Uma palavra falada a cada tanto (ms).
const WORD: u64 = 250;

/// O que um modelo ao vivo teria escrito de `line` até `at`: o texto com o
/// palpite, e até onde ele tem certeza.
pub(super) fn hearing(line: &str, at: Duration) -> (SharedString, usize) {
    let count = (at.as_millis() as u64 / WORD) as usize;
    let words: Vec<&str> = line.split(' ').collect();
    let mut text = String::new();
    let mut settled = 0;
    for (ix, word) in words.iter().take(count).enumerate() {
        if ix > 0 {
            text.push(' ');
        }
        let guess = MISHEARD
            .iter()
            .find(|(right, _)| right == word && ix + 1 == count && count < words.len());
        text += guess.map_or(word, |(_, wrong)| wrong);
        if ix + 3 <= count || count > words.len() {
            settled = text.len();
        }
    }
    (text.into(), settled)
}

/// Quanto se leva para dizer `line`.
pub(super) fn spoken_in(line: &str) -> Duration {
    Duration::from_millis(WORD * (line.split(' ').count() as u64 + 2))
}

/// Um microfone de mentira para um compositor.
pub(super) struct Mic {
    state: DictationState,
    level: VoiceLevel,
    since: Instant,
    /// O que se ouviu até a pessoa concluir.
    said: SharedString,
}

impl Mic {
    fn go(&mut self, to: DictationState) {
        self.state = to;
        self.since = coss_gpui::clock::instant();
    }
}

/// O que o ditado mostra neste quadro.
pub(super) struct Dictated {
    pub state: DictationState,
    pub level: VoiceLevel,
    pub elapsed: Duration,
    /// Ao vivo: o texto de agora e até onde é certo.
    pub live: Option<(SharedString, usize)>,
    pub mic: Entity<Mic>,
}

impl Dictated {
    pub fn go(&self, to: DictationState) -> impl Fn(&mut Window, &mut App) + 'static {
        let mic = self.mic.clone();
        move |_, cx| {
            mic.update(cx, |mic, cx| {
                mic.go(to);
                cx.notify();
            })
        }
    }

    /// A linha do compositor com os botões e os gestos do ditado.
    pub fn bar(&self, id: &'static str, draft: &Entity<ComposerState>, cx: &App) -> ComposerVoice {
        ComposerVoice::new(id, self.state, &self.level)
            .elapsed(self.elapsed)
            .focus_back(draft.read(cx).focus_handle(cx))
            .on_cancel(self.go(DictationState::Idle))
            .on_done(self.go(DictationState::Transcribing))
    }
}

/// Dita `line` no rascunho. `live`: o texto aparece enquanto se fala; sem isso,
/// só depois de concluir.
pub(super) fn dictate(
    id: &'static str,
    line: &'static str,
    live: bool,
    draft: &Entity<ComposerState>,
    window: &mut Window,
    cx: &mut App,
) -> Dictated {
    let mic = window.use_keyed_state(id, cx, |_, _| Mic {
        state: DictationState::Idle,
        level: VoiceLevel::new(),
        since: coss_gpui::clock::instant(),
        said: SharedString::default(),
    });
    let (state, level, at) = {
        let mic = mic.read(cx);
        (
            mic.state,
            mic.level.clone(),
            coss_gpui::clock::since(mic.since),
        )
    };
    let mut text = None;
    match state {
        DictationState::Idle => {}
        DictationState::Listening => {
            window.request_animation_frame();
            let heard = hearing(line, at);
            // Dita a frase, e depois é silêncio.
            level.set(if at < spoken_in(line) {
                speech(at)
            } else {
                0.02
            });
            // Ao concluir, o palpite do fim vira certeza.
            // Pelo tempo, não pelo texto: "preference is" são duas palavras de uma só.
            let words = (at.as_millis() as u64 / WORD) as usize;
            let sure: Vec<_> = line.split(' ').take(words).collect();
            let sure: SharedString = sure.join(" ").into();
            mic.update(cx, |mic, _| mic.said = sure);
            text = Some(heard);
        }
        DictationState::Transcribing => {
            window.request_animation_frame();
            let said = mic.read(cx).said.clone();
            let wait = if live { 450 } else { 1600 };
            if at >= Duration::from_millis(wait) {
                draft.update(cx, |draft, cx| {
                    draft.insert_spoken(&said, window, cx);
                });
                mic.update(cx, |mic, cx| {
                    mic.go(DictationState::Idle);
                    cx.notify();
                });
            } else {
                text = Some((said.clone(), said.len()));
            }
        }
    }
    Dictated {
        state: mic.read(cx).state,
        level,
        elapsed: at,
        live: text.filter(|_| live),
        mic,
    }
}

const SPOKEN: &str =
    "Rename the settings page to preferences, and keep the old address working for a while.";

fn dictation(id: [&'static str; 4], live: bool, window: &mut Window, cx: &mut App) -> AnyElement {
    let [draft_id, mic, bar, start] = id;
    let draft = window.use_keyed_state(draft_id, cx, ComposerState::new);
    let dictated = dictate(mic, SPOKEN, live, &draft, window, cx);
    let sent = draft.clone();
    let mut composer = Composer::new(&draft)
        .read_only(dictated.state != DictationState::Idle)
        .on_submit(move |_, window, cx| sent.update(cx, |draft, cx| draft.clear(window, cx)))
        .input(
            ComposerInput::new()
                .placeholder("Ask the agent, or press the microphone…")
                .accessibility_label("Message to the agent"),
        )
        .actions(
            ComposerActions::new().group(
                ComposerActionGroup::new().fill().child(
                    dictated
                        .bar(bar, &draft, cx)
                        .end(
                            DictationButton::new(start, DictationState::Idle)
                                .on_click(dictated.go(DictationState::Listening)),
                        )
                        .end(ComposerSubmit::new(
                            &draft,
                            Button::new((start, 1usize))
                                .size(ButtonSize::Icon)
                                .icon(IconName::ArrowUp)
                                .accessibility_label("Send message"),
                        )),
                ),
            ),
        );
    if let Some((text, settled)) = dictated.live {
        composer = composer.speech(text, settled, &dictated.level);
    }
    composer.into_any_element()
}

fn live_text(window: &mut Window, cx: &mut App) -> AnyElement {
    let replay = Replay::new("live-transcript-hero", spoken_in(SPOKEN), window, cx);
    let (text, settled) = hearing(SPOKEN, replay.at);
    let level = VoiceLevel::new();
    let live = replay.at < spoken_in(SPOKEN);
    level.set(if live { speech(replay.at) } else { 0. });
    let mut view = LiveTranscript::new("live-transcript", text).settled(settled);
    if live {
        view = view.caret(&level);
    }
    let view = div()
        .w_full()
        .min_h(px(48.))
        .text_size(px(16.))
        .line_height(px(24.))
        .child(view);
    replay.frame(420., view)
}

fn dictation_button(window: &mut Window, cx: &mut App) -> AnyElement {
    let (level, _) = sound("dictation-button-sound", window, cx);
    let one = |id: &'static str, state, name| {
        named(DictationButton::new(id, state).level(&level), name, cx)
    };
    row(40.)
        .child(one("dictation-idle", DictationState::Idle, "Idle"))
        .child(one("dictation-on", DictationState::Listening, "Listening"))
        .child(one(
            "dictation-busy",
            DictationState::Transcribing,
            "Transcribing",
        ))
        .into_any_element()
}

pub const DICTATION: &[Block] = &[
    Block::Title {
        title: "Dictation",
        description: "Talk instead of typing, inside the Composer. With a live model, the words appear as you say them.",
    },
    Block::Preview(Preview {
        id: "dictation",
        width: Some(520.),
        code: r#"let mut composer = Composer::new(&draft).actions(
    ComposerActions::new().group(
        ComposerActionGroup::new().fill().child(
            ComposerVoice::new("voice", state, &level)
                .elapsed(elapsed)
                .end(DictationButton::new("mic", DictationState::Idle).on_click(start))
                .end(ComposerSubmit::new(&draft, send))
                .on_cancel(cancel)
                .on_done(done),
        ),
    ),
);
if listening {
    // Everything heard so far, and up to where the model is sure.
    composer = composer.speech(heard, settled, &level);
}

// When it ends:
draft.insert_spoken(&heard, window, cx);"#,
        render: |_, window, cx| {
            dictation(
                [
                    "dictation-draft",
                    "dictation-mic",
                    "dictation-bar",
                    "dictation-start",
                ],
                true,
                window,
                cx,
            )
        },
    }),
    Block::Text(
        "Not part of coss ui: a coss-gpui extension that sits in the Composer. It does not record or transcribe: your app does, and tells it the volume and the text. The words on this page are made up.",
    ),
    Block::H2("Usage"),
    Block::Code(
        "use coss_gpui::{ComposerVoice, DictationButton, DictationState, LiveTranscript, VoiceLevel};",
    ),
    Block::Bullets(&[
        "Leave Composer Voice in the Composer all the time, with your buttons in `start` and `end`. It turns them into the wave and back; that is why nothing jumps.",
        "A live model changes its mind. The guess is lighter, and a correction only fades in the words that changed.",
        "While it listens the Composer does not take typing. The text lands in the draft and the person reviews it before sending.",
        "The motion can be interrupted: cancel in the middle and it goes back from where it is.",
        "With the focus on the bar, Enter finishes and Escape cancels. `focus_back` says where the focus goes at the end.",
        "What was dictated is one step of undo. Enter while its words are still coming in shows all of them; the next one sends.",
    ]),
    Block::H2("Examples"),
    Block::H3("Without live text"),
    Block::Text(
        "If the model only answers at the end, leave `speech` out. The wave becomes the wait, and then the words come in.",
    ),
    Block::Preview(Preview {
        id: "dictation-after",
        width: Some(520.),
        code: r#"Composer::new(&draft).actions(voice(state)) // no `speech`"#,
        render: |_, window, cx| {
            dictation(
                ["after-draft", "after-mic", "after-bar", "after-start"],
                false,
                window,
                cx,
            )
        },
    }),
    Block::H3("Live transcript"),
    Block::Text("The text by itself, for a caption or a message."),
    Block::Preview(Preview {
        id: "live-transcript-demo",
        width: None,
        code: r#"LiveTranscript::new("live", heard).settled(settled).caret(&level)"#,
        render: |_, window, cx| live_text(window, cx),
    }),
    Block::H3("Button"),
    Block::Preview(Preview {
        id: "dictation-buttons",
        width: None,
        code: r#"DictationButton::new("mic", state).level(&level).on_click(toggle)"#,
        render: |_, window, cx| dictation_button(window, cx),
    }),
    Block::H2("API Reference"),
    Block::H3("ComposerVoice"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "new",
                "id, mode, &VoiceLevel",
                "-",
                "The mode takes a `DictationState` or a `VoiceState`",
            ],
            &[
                "start, end",
                "impl IntoElement",
                "-",
                "Buttons at rest, on each side",
            ],
            &["elapsed", "Duration", "-", "Time next to the wave"],
            &[
                "focus_back",
                "FocusHandle",
                "-",
                "Where the focus goes when the voice ends",
            ],
            &[
                "waiting",
                "impl Into<SharedString>",
                "Transcribing",
                "Text of the wait",
            ],
            &[
                "on_cancel, on_done",
                "Fn(&mut Window, &mut App)",
                "-",
                "Dictation",
            ],
            &["muted, on_mute, on_end", "-", "-", "Call"],
        ],
    },
    Block::H3("LiveTranscript"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "settled",
                "usize",
                "all",
                "Up to which byte the model is sure",
            ],
            &[
                "known",
                "usize",
                "0",
                "Up to which byte the text was already there",
            ],
            &[
                "caret",
                "&VoiceLevel",
                "-",
                "A dot after the last word that grows with the voice",
            ],
            &["hug", "f32", "-", "As wide as the text, up to this many px"],
        ],
    },
];

// ---------------------------------------------------------------- Voice Call

/// O roteiro da chamada: quem, a partir de quando (ms), até quando e o quê.
const TALK: [(VoiceState, u64, u64, &str); 5] = [
    (VoiceState::Connecting, 0, 1600, ""),
    (
        VoiceState::Speaking,
        1600,
        5200,
        "Hi! I have the project open. What do you want to work on?",
    ),
    (
        VoiceState::Listening,
        5200,
        9200,
        "The pipeline failed again last night. Can you find out why?",
    ),
    (VoiceState::Thinking, 9200, 11_400, ""),
    (
        VoiceState::Speaking,
        11_400,
        18_000,
        "The last commit changed the manifest and left the lockfile behind. I can update it and run the pipeline again. Should I?",
    ),
];

struct Call {
    started: Instant,
    ended: Option<Duration>,
    /// Onde o roteiro está, e quando andou pela última vez: com o microfone mudo, a
    /// vez da pessoa espera por ela.
    script: Duration,
    last: Instant,
    muted: bool,
    captions: bool,
    level: VoiceLevel,
}

impl Call {
    fn new() -> Self {
        Self {
            started: coss_gpui::clock::instant(),
            ended: None,
            script: Duration::ZERO,
            last: coss_gpui::clock::instant(),
            muted: false,
            captions: true,
            level: VoiceLevel::new(),
        }
    }

    /// Em que pé está, a legenda, e se ainda chegam palavras.
    fn now(&mut self) -> (VoiceState, usize, SharedString, bool, Duration) {
        let at = self
            .ended
            .unwrap_or_else(|| coss_gpui::clock::since(self.started));
        let step = coss_gpui::clock::since(std::mem::replace(
            &mut self.last,
            coss_gpui::clock::instant(),
        ));
        let turn_of = |ms: u64| TALK.iter().rposition(|(_, from, ..)| ms >= *from);
        let person = turn_of(self.script.as_millis() as u64)
            .is_some_and(|turn| TALK[turn].0 == VoiceState::Listening);
        if self.ended.is_none() && !(self.muted && person) {
            let next = self.script + step;
            let turn = turn_of(next.as_millis() as u64).unwrap_or_default();
            self.script = if self.muted && TALK[turn].0 == VoiceState::Listening {
                // Para no começo da vez dela, mesmo depois de uma pausa sem desenhar.
                Duration::from_millis(TALK[turn].1)
            } else {
                next
            };
        }
        let ms = self.script.as_millis() as u64;
        let turn = turn_of(ms).unwrap_or_default();
        let (state, from, to, text) = TALK[turn];
        // Acabado o roteiro, o agente espera ouvindo.
        let state = if ms >= to {
            VoiceState::Listening
        } else {
            state
        };
        // As palavras chegam um pouco antes de a fala acabar.
        let share = (ms - from) as f32 / ((to - from) as f32 * 0.85);
        let count = (text.chars().count() as f32 * share.min(1.)) as usize;
        let said: String = text.chars().take(count).collect();
        let live = said.len() < text.len();
        let state = if self.ended.is_some() {
            VoiceState::Ended
        } else if self.muted && state == VoiceState::Listening {
            VoiceState::Muted
        } else {
            state
        };
        (state, turn, said.into(), live, at)
    }
}

fn update_call(
    call: &Entity<Call>,
    change: impl Fn(&mut Call) + 'static,
) -> impl Fn(&mut Window, &mut App) + 'static {
    let call = call.clone();
    move |_, cx| {
        call.update(cx, |call, cx| {
            change(call);
            cx.notify();
        })
    }
}

fn end(call: &mut Call) {
    call.ended = Some(coss_gpui::clock::since(call.started));
}

fn call_hero(window: &mut Window, cx: &mut App) -> AnyElement {
    let call = window.use_keyed_state("voice-call-session", cx, |_, _| Call::new());
    let (state, turn, text, live, at) = call.update(cx, |call, _| call.now());
    let (level, captions) = (call.read(cx).level.clone(), call.read(cx).captions);
    let muted = call.read(cx).muted;
    let speaking = matches!(state, VoiceState::Speaking | VoiceState::Listening);
    level.set(if speaking && live { speech(at) } else { 0. });
    if state != VoiceState::Ended {
        window.request_animation_frame();
    }
    let toggle = update_call(&call, |call| call.captions = !call.captions);
    let mut view = VoiceCall::new("voice-call-hero", "Nova")
        .state(state)
        .muted(muted)
        .level(&level)
        .elapsed(at)
        .show_captions(captions)
        .control(
            Button::new("voice-call-captions")
                .size(ButtonSize::IconXl)
                .variant(if captions {
                    ButtonVariant::Secondary
                } else {
                    ButtonVariant::Outline
                })
                .icon(IconName::Captions)
                .accessibility_label("Captions")
                .on_click(move |_, window, cx| toggle(window, cx)),
        )
        .on_mute(update_call(&call, |call| call.muted = !call.muted))
        .on_end(update_call(&call, end))
        .on_restart(update_call(&call, |call| *call = Call::new()));
    if !text.is_empty() && state != VoiceState::Ended {
        view = view.caption(("voice-call-turn", turn), text, live);
    }
    div().w_full().py(px(24.)).child(view).into_any_element()
}

fn call_bar(window: &mut Window, cx: &mut App) -> AnyElement {
    let call = window.use_keyed_state("voice-call-bar-session", cx, |_, _| Call::new());
    let (state, _, _, live, at) = call.update(cx, |call, _| call.now());
    let (level, muted) = (call.read(cx).level.clone(), call.read(cx).muted);
    level.set(if live { speech(at) } else { 0. });
    if state != VoiceState::Ended {
        window.request_animation_frame();
    }
    VoiceCallBar::new("voice-call-bar", "Nova", &level)
        .state(state)
        .muted(muted)
        .elapsed(at)
        .on_mute(update_call(&call, |call| call.muted = !call.muted))
        .on_end(update_call(&call, end))
        .on_restart(update_call(&call, |call| *call = Call::new()))
        .into_any_element()
}

/// O que o agente diz no exemplo da legenda.
const CAPTION: &str = "Hi! I have your project open. The pipeline failed because the lockfile is out of date, but I can fix that for you. Should I go ahead?";

fn caption(window: &mut Window, cx: &mut App) -> AnyElement {
    let (level, at) = sound("voice-caption-sound", window, cx);
    // Fala, espera um pouco e começa de novo.
    let talk = CAPTION.len() as u64 * 1000 / 17;
    let ms = at.as_millis() as u64 % (talk + 3500);
    let talking = ms < talk + 500;
    let state = if talking {
        VoiceState::Speaking
    } else {
        VoiceState::Listening
    };
    if !talking {
        level.set(0.);
    }
    let mut view = VoiceCaption::new("voice-caption-demo", state, &level);
    if talking {
        view = view.text(CAPTION, (ms * 17 / 1000) as usize);
    }
    let draft = window.use_keyed_state("voice-caption-draft", cx, ComposerState::new);
    div()
        .w_full()
        .child(view)
        .child(
            Composer::new(&draft)
                .input(
                    ComposerInput::new()
                        .placeholder("Talk, or type here…")
                        .accessibility_label("Message to the agent"),
                )
                .actions(
                    ComposerActions::new().group(
                        ComposerActionGroup::new().fill().child(
                            ComposerVoice::new("voice-caption-bar", state, &level).elapsed(at),
                        ),
                    ),
                ),
        )
        .into_any_element()
}

pub const CALL: &[Block] = &[
    Block::Title {
        title: "Voice Call",
        description: "Talk to an agent: inside the conversation, on a screen of its own, or in one line.",
    },
    Block::Showcase(Preview {
        id: "voice-call-thread",
        width: None,
        code: r#"// Above the Composer: what the agent is saying, phrase by phrase.
// In the Composer, the same row: buttons at rest, the call while it lasts.
VoiceCaption::new("caption", call_state, &level).text(saying, spoken)

ComposerActionGroup::new().fill().child(
    ComposerVoice::new("voice", call_state, &level)
        .elapsed(elapsed)
        .muted(muted)
        .start(model)
        .end(talk)
        .end(send)
        .on_mute(on_mute)
        .on_end(on_end),
)

// What you say is a message of the conversation, written as you speak.
ChatMessage::new("said", ChatSide::Outgoing)
    .child(LiveTranscript::new("said-text", heard).settled(settled).caret(&level).hug(320.))"#,
        render: |_, window, cx| super::agent::conversation(window, cx),
    }),
    Block::Text(
        "Not part of coss ui: a coss-gpui extension. Press the button with the sound lines to talk to the conversation itself: what you say becomes your message, and the answer comes below. The field stays free, so you can also type during the call. Nothing is recorded or played on this page.",
    ),
    Block::H2("What the agent is saying"),
    Block::Text(
        "Voice Caption goes right above the Composer. It shows one phrase at a time and lights it up in step with the voice, over waves that move with the volume: colored while the agent talks, neutral while you do.",
    ),
    Block::Preview(Preview {
        id: "voice-caption-preview",
        width: Some(560.),
        code: r#"div()
    .child(
        VoiceCaption::new("caption", state, &level)
            // Everything it says this turn, and up to which byte it has said it.
            .text(saying, spoken),
    )
    .child(composer)"#,
        render: |_, window, cx| caption(window, cx),
    }),
    Block::Bullets(&[
        "Leave it there all the time. With `VoiceState::Ended` it takes no space: it opens when the call starts and closes when it ends.",
        "Most speech services say which word is being spoken: that is `spoken`. If yours does not, estimate it from the time.",
        "While the text of the turn still arrives, set `streaming(true)`: the open phrase at the end waits for its punctuation, so words never move under the reader.",
        "Its height does not change during the call, so the conversation above stays still.",
    ]),
    Block::H2("On a screen of its own"),
    Block::Showcase(Preview {
        id: "voice-call",
        width: None,
        code: r#"VoiceCall::new("call", "Nova")
    .state(state)
    .level(&level)
    .elapsed(elapsed)
    .caption(("turn", turn), text, live)
    .on_mute(on_mute)
    .on_end(on_end)
    .on_restart(on_restart)"#,
        render: |_, window, cx| call_hero(window, cx),
    }),
    Block::Text(
        "Made of Voice Orb, Agent Bot, Streaming Text and Button. For an agent without a face, pass only the orb: `face(VoiceOrb::new(\"orb\", state).level(&level))`.",
    ),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::{VoiceCall, VoiceCallBar, VoiceLevel, VoiceState};"),
    Block::Code(r#"VoiceCall::new("call", "Nova").state(VoiceState::Listening).level(&level)"#),
    Block::Bullets(&[
        "It has no background of its own: put it in a Dialog, in a Card or in the whole window.",
        "Give each turn of the conversation its own caption id, so a new sentence does not continue the last one.",
        "The caption keeps its height, so the buttons do not move while people talk.",
        "`face` changes what is at the top; without it, a Voice Orb with an Agent Bot inside.",
    ]),
    Block::H2("Examples"),
    Block::H3("In one line"),
    Block::Preview(Preview {
        id: "voice-call-line",
        width: Some(460.),
        code: r#"VoiceCallBar::new("call", "Nova", &level)
    .state(state)
    .elapsed(elapsed)
    .on_mute(on_mute)
    .on_end(on_end)"#,
        render: |_, window, cx| call_bar(window, cx),
    }),
    Block::H2("API Reference"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "state",
                "VoiceState",
                "Listening",
                "Connecting, Listening, Thinking, Speaking, Muted or Ended",
            ],
            &[
                "muted",
                "bool",
                "false",
                "The microphone is off, whoever is talking",
            ],
            &["level", "&VoiceLevel", "-", "Volume of who is talking"],
            &["elapsed", "Duration", "-", "Time next to the state"],
            &[
                "face",
                "impl IntoElement",
                "Voice Orb",
                "What is at the top",
            ],
            &["caption", "(id, text, live)", "-", "What is being said"],
            &[
                "show_captions",
                "bool",
                "true",
                "Keep the place of the caption",
            ],
            &["control", "impl IntoElement", "-", "One more button"],
            &[
                "VoiceCaption::text",
                "text, usize",
                "-",
                "What the agent says, and up to where it has said it",
            ],
            &[
                "VoiceCaption::streaming",
                "bool",
                "false",
                "Its text still arrives",
            ],
            &[
                "VoiceCaption::color",
                "Hsla",
                "info",
                "Waves while the agent talks",
            ],
            &[
                "on_mute, on_end, on_restart",
                "Fn(&mut Window, &mut App)",
                "-",
                "The buttons",
            ],
        ],
    },
];

// ------------------------------------------------------------ Voice Selector

fn voices(window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    let state = window.use_keyed_state("voice-selector-state", cx, |_, _| {
        (SharedString::from("nova"), None::<SharedString>)
    });
    let (value, playing) = state.read(cx).clone();
    let (pick, play) = (state.clone(), state.clone());
    VoiceSelector::new(
        "voice-selector-hero",
        [
            VoiceOption::new("nova", "Nova")
                .description("Warm and calm")
                .look(BotShape::Round, theme.foreground),
            VoiceOption::new("iris", "Iris")
                .description("Bright, speaks fast")
                .look(BotShape::Flower, theme.info),
            VoiceOption::new("otto", "Otto")
                .description("Deep and slow")
                .look(BotShape::Square, theme.success),
            VoiceOption::new("mika", "Mika")
                .description("Playful")
                .look(BotShape::Cat, theme.warning),
        ],
    )
    .value(value)
    .playing(playing)
    .on_change(move |value, _, cx| {
        pick.update(cx, |state, cx| {
            state.0 = value.clone();
            cx.notify();
        })
    })
    .on_preview(move |value, _, cx| {
        play.update(cx, |state, cx| {
            state.1 = (state.1.as_ref() != Some(value)).then(|| value.clone());
            cx.notify();
        })
    })
    .into_any_element()
}

fn microphones(window: &mut Window, cx: &mut App) -> AnyElement {
    let state = window.use_keyed_state("mic-selector-state", cx, |_, _| {
        SharedString::from("headset")
    });
    let (level, _) = sound("mic-selector-sound", window, cx);
    let pick = state.clone();
    row(16.)
        .child(
            MicSelector::new("mic-selector", state.read(cx).clone())
                .device("headset", "Headset")
                .device("webcam", "Webcam")
                .device("built-in", "Built-in microphone")
                .on_change(move |value, _, cx| {
                    pick.update(cx, |state, cx| {
                        *state = value.clone();
                        cx.notify();
                    })
                }),
        )
        .child(VoiceWave::new("mic-selector-level", &level).kind(VoiceWaveKind::Bars(12)))
        .into_any_element()
}

pub const SELECTOR: &[Block] = &[
    Block::Title {
        title: "Voice Selector",
        description: "Pick the voice of an agent, and listen to it first. Pick the microphone too.",
    },
    Block::Preview(Preview {
        id: "voice-selector",
        width: Some(400.),
        code: r#"VoiceSelector::new("voices", [
    VoiceOption::new("nova", "Nova").description("Warm and calm"),
    VoiceOption::new("mika", "Mika").description("Playful").look(BotShape::Cat, theme.warning),
])
.value(value)
.playing(playing)
.on_change(on_change)
.on_preview(on_preview)"#,
        render: |_, window, cx| voices(window, cx),
    }),
    Block::Text(
        "Not part of coss ui: a coss-gpui extension, made of Item, Button and Agent Bot. No sound is played here.",
    ),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::{MicSelector, VoiceOption, VoiceSelector};"),
    Block::Bullets(&[
        "Clicking a voice picks it; the button next to it only plays a sample.",
        "Only the face of the voice that is playing moves.",
    ]),
    Block::H2("Examples"),
    Block::H3("Microphone"),
    Block::Preview(Preview {
        id: "mic-selector-demo",
        width: None,
        code: r#"MicSelector::new("mic", value)
    .device("headset", "Headset")
    .device("webcam", "Webcam")
    .on_change(on_change)"#,
        render: |_, window, cx| microphones(window, cx),
    }),
    Block::H2("API Reference"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &["value", "impl Into<SharedString>", "-", "The voice in use"],
            &[
                "playing",
                "Option<SharedString>",
                "None",
                "The voice that plays now",
            ],
            &[
                "on_change",
                "Fn(&SharedString, …)",
                "-",
                "A voice was picked",
            ],
            &[
                "on_preview",
                "Fn(&SharedString, …)",
                "-",
                "Play a sample, or stop it",
            ],
        ],
    },
];

// ---------------------------------------------------------------- Transcript

const LINES: [(&str, u64, u64, &str); 4] = [
    (
        "Nova",
        0,
        3200,
        "Hi! I have the project open. What do you want to work on?",
    ),
    (
        "You",
        3800,
        7000,
        "The pipeline failed again last night. Can you find out why?",
    ),
    (
        "Nova",
        7800,
        13_600,
        "The last commit changed the manifest and left the lockfile behind. I can update it and run the pipeline again.",
    ),
    ("You", 14_200, 15_600, "Yes, go ahead."),
];

fn transcript(window: &mut Window, cx: &mut App) -> AnyElement {
    let length = Duration::from_millis(16_500);
    let replay = Replay::new("transcript-hero", length, window, cx);
    let started = replay.started.clone();
    let view = Transcript::new(
        "transcript-hero",
        LINES.map(|(who, from, to, text)| {
            TranscriptLine::new(
                who,
                Duration::from_millis(from),
                Duration::from_millis(to),
                text,
            )
        }),
    )
    .at(replay.at)
    .on_seek(move |to, _, cx| {
        started.update(cx, |started, cx| {
            *started = coss_gpui::clock::instant() - to;
            cx.notify();
        })
    });
    replay.frame(460., view.into_any_element())
}

pub const TRANSCRIPT: &[Block] = &[
    Block::Title {
        title: "Transcript",
        description: "What was said, with the time of each line. While the audio plays, the words light up.",
    },
    Block::Preview(Preview {
        id: "transcript",
        width: None,
        code: r#"Transcript::new("transcript", [
    TranscriptLine::new("Nova", start, end, "Hi! I have the project open."),
])
.at(position)
.on_seek(|to, window, cx| { /* … */ })"#,
        render: |_, window, cx| transcript(window, cx),
    }),
    Block::Text("Not part of coss ui: a coss-gpui extension."),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::{Transcript, TranscriptLine};"),
    Block::Bullets(&[
        "Hand it the position of the audio on every frame while it plays. Without `at`, the whole text is lit.",
        "The words of a line light up evenly between its start and its end.",
        "Press the time of a line to go there.",
        "It draws every line it gets. In a conversation of hours, give it the lines around the current one.",
    ]),
    Block::H2("API Reference"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &["at", "Duration", "-", "Position of the audio"],
            &["on_seek", "Fn(Duration, …)", "-", "Go to a line"],
        ],
    },
];
