//! O que as peças de voz têm em comum: em que pé está a conversa
//! ([`VoiceState`]) e o volume do microfone ou da fala ([`VoiceLevel`]).
//! **Não existe no coss ui** (extensão, ver [`super`]).
//!
//! Os componentes não gravam nem tocam som. O app liga o microfone dele, conta
//! o volume ao [`VoiceLevel`] de qualquer thread, e o desenho o lê a cada
//! quadro.

use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use crate::kit::SharedString;

/// Em que pé está uma conversa por voz.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum VoiceState {
    Connecting,
    /// A pessoa fala, o agente ouve.
    #[default]
    Listening,
    Thinking,
    /// O agente fala.
    Speaking,
    /// O microfone da pessoa está desligado.
    Muted,
    Ended,
}

impl VoiceState {
    pub fn label(self) -> SharedString {
        match self {
            Self::Connecting => "Connecting",
            Self::Listening => "Listening",
            Self::Thinking => "Thinking",
            Self::Speaking => "Speaking",
            Self::Muted => "Muted",
            Self::Ended => "Call ended",
        }
        .into()
    }

    /// Há som a mostrar.
    pub(super) fn has_sound(self) -> bool {
        matches!(self, Self::Listening | Self::Speaking)
    }
}

/// O volume de agora, de 0 a 1. Um clone aponta para o mesmo volume: um fica com
/// a thread do áudio, o outro com a peça.
#[derive(Clone, Debug, Default)]
pub struct VoiceLevel(Arc<AtomicU32>);

impl VoiceLevel {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set(&self, level: f32) {
        let level = if level.is_finite() { level } else { 0. };
        self.0
            .store(level.clamp(0., 1.).to_bits(), Ordering::Relaxed);
    }

    pub fn get(&self) -> f32 {
        f32::from_bits(self.0.load(Ordering::Relaxed))
    }

    /// O volume de um bloco de amostras (de -1 a 1), como o ouvido o percebe:
    /// em decibéis, do silêncio de uma sala (-50 dB) a uma voz perto do
    /// microfone (-10 dB).
    pub fn push_samples(&self, samples: &[f32]) {
        if samples.is_empty() {
            return;
        }
        let power = samples.iter().map(|s| s * s).sum::<f32>() / samples.len() as f32;
        self.set((10. * power.max(1e-10).log10() + 50.) / 40.);
    }
}

/// O volume amaciado para o desenho: sobe depressa e desce devagar.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Meter {
    pub(super) at: f32,
}

impl Meter {
    pub(super) fn step(&mut self, target: f32, dt: f64) -> f32 {
        let time = if target > self.at { 0.045 } else { 0.16 };
        self.at = target + (self.at - target) * (-dt / time).exp() as f32;
        self.at
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_level_follows_the_samples() {
        let level = VoiceLevel::new();
        let audio = level.clone();
        audio.push_samples(&[0.; 480]);
        assert_eq!(level.get(), 0.);
        audio.push_samples(&[0.03; 480]);
        let quiet = level.get();
        audio.push_samples(&[0.2; 480]);
        assert!(quiet > 0.2 && level.get() > quiet);
        audio.push_samples(&[1.; 480]);
        assert_eq!(level.get(), 1.);
        audio.set(f32::NAN);
        assert_eq!(level.get(), 0.);
    }

    #[test]
    fn the_meter_is_the_same_at_any_frame_rate() {
        let walk = |fps: u32| {
            let mut meter = Meter::default();
            for _ in 0..fps / 10 {
                meter.step(1., 1. / f64::from(fps));
            }
            meter.at
        };
        assert!((walk(60) - walk(960)).abs() < 1e-3);
    }
}
