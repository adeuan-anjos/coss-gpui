//! Página Media Player Controls — extensão do coss-gpui (não existe no coss
//! ui): a barra do player, com o estado guardado aqui (nada toca).

use std::cell::RefCell;
use std::time::Duration;

use coss_gpui::kit::{
    AnyElement, Context, IntoElement, ParentElement as _, Styled as _, Window, div, px,
};
use coss_gpui::media::playback::{PlaybackIntent, PlaybackState, PlaybackStatus};
use coss_gpui::{ActiveTheme as _, MediaPlayerControls};

use crate::app::DocsApp;
use crate::page::{Block, Preview};

thread_local! {
    static STATE: RefCell<PlaybackState> = RefCell::new(ready(true));
}

fn ready(audio: bool) -> PlaybackState {
    PlaybackState {
        status: PlaybackStatus::Ready,
        playing: false,
        position: Duration::from_secs(12),
        duration: Duration::from_secs(95),
        volume: 0.8,
        has_video: true,
        has_audio: audio,
        ..PlaybackState::default()
    }
}

/// O estado depois de um pedido (o que um motor faria).
fn apply(intent: PlaybackIntent, state: &mut PlaybackState) {
    match intent {
        PlaybackIntent::TogglePlay => state.playing = !state.playing,
        PlaybackIntent::Seek(to) => state.position = to.min(state.duration),
        PlaybackIntent::SeekBy(ms) => {
            let to = state.position.as_millis() as i64 + ms;
            state.position = Duration::from_millis(to.max(0) as u64).min(state.duration);
        }
        PlaybackIntent::ToggleMute => {
            if state.volume == 0. {
                state.volume = 1.;
                state.muted = false;
            } else {
                state.muted = !state.muted;
            }
        }
        PlaybackIntent::SetVolume(v) => {
            state.volume = v.clamp(0., 1.);
            state.muted = v <= 0.;
        }
        PlaybackIntent::SetRate(rate) => state.rate = rate,
    }
}

/// A barra numa faixa de 56 px, como no visualizador.
fn bar(controls: MediaPlayerControls, cx: &mut Context<DocsApp>) -> AnyElement {
    let theme = *cx.theme();
    div()
        .flex()
        .w_full()
        .h(px(56.))
        .px(px(16.))
        .items_center()
        .bg(theme.background)
        .child(controls)
        .into_any_element()
}

fn interactive(_: &DocsApp, _: &mut Window, cx: &mut Context<DocsApp>) -> AnyElement {
    let state = STATE.with(|s| s.borrow().clone());
    bar(
        MediaPlayerControls::new("media-controls-demo", state).on_intent(|intent, window, _| {
            STATE.with(|s| apply(intent, &mut s.borrow_mut()));
            window.refresh();
        }),
        cx,
    )
}

fn loading(_: &DocsApp, _: &mut Window, cx: &mut Context<DocsApp>) -> AnyElement {
    bar(
        MediaPlayerControls::new("media-controls-loading", PlaybackState::default())
            .on_intent(|_, _, _| coss_gpui::probe::note("loading-intent")),
        cx,
    )
}

fn silent(_: &DocsApp, _: &mut Window, cx: &mut Context<DocsApp>) -> AnyElement {
    let state = ready(false);
    bar(
        MediaPlayerControls::new("media-controls-silent", state)
            .on_intent(|_, _, _| coss_gpui::probe::note("silent-intent")),
        cx,
    )
}

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Media Player Controls",
        description: "Not part of coss ui. Play and pause, the times, the seek bar, mute and volume for a video or a song.",
    },
    Block::Text(
        "A coss-gpui extension made of ported components: ghost icon Buttons with Tooltips (play, mute), two Sliders (seek and volume) and `text-xs tabular-nums text-muted-foreground` times. It plays nothing: it takes a `PlaybackState` and returns `PlaybackIntent`s. Both Sliders use `hit_slop(12.)`: a press or a drag up to 12 px above or below the 4 px track moves the value, so the whole height of the 56 px bar answers, while nothing drawn changes. The times use tabular digits, so the seek bar keeps its width while playing.",
    ),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::MediaPlayerControls;"),
    Block::Code(
        "MediaPlayerControls::new(\"player\", state).labels(labels).on_intent(|intent, window, cx| engine.apply(intent))",
    ),
    Block::H2("Examples"),
    Block::H3("Ready"),
    Block::Preview(Preview {
        id: "media-controls-demo",
        width: None,
        code: "MediaPlayerControls::new(\"player\", state).on_intent(apply)",
        render: interactive,
    }),
    Block::H3("Loading"),
    Block::Text("Before the metadata arrives every control is disabled."),
    Block::Preview(Preview {
        id: "media-controls-loading",
        width: None,
        code: "MediaPlayerControls::new(\"player\", PlaybackState::default())",
        render: loading,
    }),
    Block::H3("Without audio"),
    Block::Text("A video without an audio track disables mute and volume."),
    Block::Preview(Preview {
        id: "media-controls-silent",
        width: None,
        code: "MediaPlayerControls::new(\"player\", PlaybackState { has_audio: false, .. })",
        render: silent,
    }),
    Block::H2("API Reference"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "new",
                "impl Into<ElementId>, PlaybackState",
                "-",
                "The id prefixes the measured parts (play, seek, mute, volume)",
            ],
            &[
                "labels",
                "PlayerLabels",
                "English",
                "Play, pause, mute, unmute, seek and volume texts",
            ],
            &[
                "on_intent",
                "Fn(PlaybackIntent, &mut Window, &mut App)",
                "-",
                "Toggle play, seek, mute and volume requests",
            ],
        ],
    },
];
