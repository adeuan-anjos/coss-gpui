//! As páginas dos componentes de agentes de IA (extensão: o coss ui não os
//! tem). Uma página por componente, agrupadas nos módulos como em `src/ai/`.

use std::time::Duration;

use coss_gpui::kit::{
    AnyElement, App, Entity, IntoElement, ParentElement as _, SharedString, Styled as _, Window,
};
use coss_gpui::{Button, ButtonSize, ButtonVariant, IconName};

use crate::pages::util::{col, row};

pub mod agent;
pub mod code;
mod reading;
pub mod reply;
pub mod result;
pub mod status;
pub mod steps;
pub mod voice;

/// Um exemplo que anda sozinho: quanto tempo passou desde que começou.
pub(super) struct Replay {
    started: Entity<std::time::Instant>,
    id: &'static str,
    pub at: Duration,
}

impl Replay {
    /// Pede quadros até `length`; dali em diante o exemplo está parado.
    pub fn new(id: &'static str, length: Duration, window: &mut Window, cx: &mut App) -> Self {
        let started =
            window.use_keyed_state(SharedString::from(format!("{id}-replay")), cx, |_, _| {
                coss_gpui::clock::instant()
            });
        let at = coss_gpui::clock::since(*started.read(cx));
        if at < length {
            window.request_animation_frame();
        }
        Self { started, id, at }
    }

    /// Já passou de `ms`.
    pub fn after(&self, ms: u64) -> bool {
        self.at >= Duration::from_millis(ms)
    }

    /// O começo de `text` que o modelo já teria mandado, em blocos irregulares
    /// de `every` ms, a partir de `from` ms.
    pub fn chunks(&self, text: &str, from: u64, every: u64) -> SharedString {
        const SIZES: [usize; 7] = [9, 31, 4, 18, 42, 12, 26];
        let ms = (self.at.as_millis() as u64).saturating_sub(from);
        if !self.after(from) {
            return SharedString::default();
        }
        let blocks = (ms / every.max(1)) as usize + 1;
        let length: usize = (0..blocks).map(|ix| SIZES[ix % SIZES.len()]).sum();
        text.chars().take(length).collect::<String>().into()
    }

    /// O exemplo com o botão que recomeça, embaixo.
    pub fn frame(self, width: f32, content: impl IntoElement) -> AnyElement {
        let started = self.started;
        col(20.)
            .w(coss_gpui::kit::px(width))
            .max_w_full()
            .child(content)
            .child(
                row(0.).child(
                    Button::new(SharedString::from(format!("{}-again", self.id)))
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Sm)
                        .icon(IconName::RotateCcw)
                        .label("Replay")
                        .on_click(move |_, _, cx| {
                            started.update(cx, |at, cx| {
                                *at = coss_gpui::clock::instant();
                                cx.notify();
                            })
                        }),
                ),
            )
            .into_any_element()
    }
}

/// Um exemplo com o nome embaixo.
pub(super) fn named(element: impl IntoElement, name: &'static str, cx: &App) -> AnyElement {
    use coss_gpui::ActiveTheme as _;
    col(12.)
        .items_center()
        .child(element)
        .child(
            coss_gpui::kit::div()
                .text_size(coss_gpui::kit::px(12.))
                .line_height(coss_gpui::kit::px(16.))
                .text_color(cx.theme().muted_foreground)
                .child(name),
        )
        .into_any_element()
}
