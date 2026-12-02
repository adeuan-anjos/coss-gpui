//! Motor de reprodução falso, sem arquivo nem som: a posição anda pelo
//! relógio do coss-gpui ([`crate::clock::instant`]), que os testes sem
//! janela controlam. Para a documentação, os roteiros do portão e os testes
//! do visualizador (tocar, pausar, buscar, fim, erro de codec, vídeo sem
//! áudio) sem depender do Media Foundation.

use std::sync::Arc;
use std::time::{Duration, Instant};

use super::playback::{PlaybackEngine, PlaybackError, PlaybackState, PlaybackStatus, VideoFrame};
use crate::kit::{App, RenderImage, Window, size};

/// Quanto o motor falso leva para "abrir" e para "buscar".
pub const FAKE_LOAD: Duration = Duration::from_millis(300);
pub const FAKE_SEEK: Duration = Duration::from_millis(120);

/// Como o motor falso se comporta.
#[derive(Clone)]
pub struct FakeMedia {
    pub duration: Duration,
    /// O quadro (sempre o mesmo); `None`: só áudio.
    pub frame: Option<Arc<RenderImage>>,
    pub has_audio: bool,
    /// Falha ao abrir com este erro.
    pub fail: Option<PlaybackError>,
    pub autoplay: bool,
}

/// O motor falso.
pub struct FakeEngine {
    media: FakeMedia,
    state: PlaybackState,
    opened: Instant,
    /// Posição na última mudança e o instante dela (tocando).
    base: Duration,
    since: Option<Instant>,
    seek_until: Option<Instant>,
    sent_frame: bool,
}

impl FakeEngine {
    pub fn new(media: FakeMedia) -> Self {
        let state = PlaybackState {
            muted: false,
            volume: 1.,
            ..Default::default()
        };
        Self {
            media,
            state,
            opened: crate::clock::instant(),
            base: Duration::ZERO,
            since: None,
            seek_until: None,
            sent_frame: false,
        }
    }

    fn position(&self, now: Instant) -> Duration {
        let running = self
            .since
            .map(|since| {
                now.saturating_duration_since(since)
                    .mul_f32(self.state.rate)
            })
            .unwrap_or_default();
        (self.base + running).min(self.media.duration)
    }

    /// Fixa a posição atual como base (antes de mudar o ritmo).
    fn settle(&mut self, now: Instant) {
        self.base = self.position(now);
        self.since = self.since.map(|_| now);
    }
}

impl PlaybackEngine for FakeEngine {
    fn poll(&mut self, _window: &mut Window, _cx: &mut App) -> Option<VideoFrame> {
        let now = crate::clock::instant();
        if self.state.status == PlaybackStatus::Loading {
            if now.saturating_duration_since(self.opened) < FAKE_LOAD {
                return None;
            }
            if let Some(error) = self.media.fail.clone() {
                self.state.status = PlaybackStatus::Failed(error);
                return None;
            }
            self.state.status = PlaybackStatus::Ready;
            self.state.duration = self.media.duration;
            self.state.has_audio = self.media.has_audio;
            self.state.has_video = self.media.frame.is_some();
            self.state.video_size = self.media.frame.as_ref().map(|frame| {
                let s = frame.size(0);
                size(s.width.0 as u32, s.height.0 as u32)
            });
            if self.media.autoplay {
                self.play();
            }
        }
        if !matches!(self.state.status, PlaybackStatus::Ready) {
            return None;
        }
        if self.seek_until.is_some_and(|until| now >= until) {
            self.seek_until = None;
        }
        self.state.seeking = self.seek_until.is_some();
        let position = self.position(now);
        if self.since.is_some() && position >= self.media.duration {
            self.base = self.media.duration;
            self.since = None;
            self.state.playing = false;
            self.state.ended = true;
        }
        self.state.position = self.position(now);
        if !self.sent_frame {
            self.sent_frame = true;
            return self.media.frame.clone().map(VideoFrame::Cpu);
        }
        None
    }

    fn state(&self) -> &PlaybackState {
        &self.state
    }

    fn play(&mut self) {
        if self.state.status != PlaybackStatus::Ready {
            self.media.autoplay = true;
            return;
        }
        let now = crate::clock::instant();
        if self.state.ended || self.position(now) >= self.media.duration {
            self.base = Duration::ZERO;
            self.state.ended = false;
        }
        self.since = Some(now);
        self.state.playing = true;
    }

    fn pause(&mut self) {
        self.media.autoplay = false;
        let now = crate::clock::instant();
        self.settle(now);
        self.since = None;
        self.state.playing = false;
        self.state.position = self.base;
    }

    fn seek(&mut self, to: Duration) {
        let now = crate::clock::instant();
        self.base = to.min(self.media.duration);
        if self.since.is_some() {
            self.since = Some(now);
        }
        self.state.position = self.base;
        self.state.ended = false;
        self.seek_until = Some(now + FAKE_SEEK);
        self.state.seeking = true;
    }

    fn set_muted(&mut self, muted: bool) {
        self.state.muted = muted;
    }

    fn set_volume(&mut self, volume: f32) {
        self.state.volume = volume;
        if volume > 0. {
            self.state.muted = false;
        }
    }

    fn set_rate(&mut self, rate: f32) {
        let now = crate::clock::instant();
        self.settle(now);
        self.state.rate = rate;
    }

    fn close(&mut self, window: &mut Window, _cx: &mut App) {
        if let Some(frame) = self.media.frame.take() {
            let _ = window.drop_image(frame);
        }
        self.state.playing = false;
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
