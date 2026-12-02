//! Controles do player — **Não existe no coss ui** (extensão do coss-gpui).
//!
//! A barra de um vídeo ou de uma música: tocar e pausar, o tempo atual, a
//! busca, a duração, o som e o volume. Não toca nada: recebe o
//! [`PlaybackState`] e devolve [`PlaybackIntent`]s; quem toca é o
//! aplicativo (o [`crate::MediaViewer`] a usa na área de controles).
//!
//! | Parte | Componente portado |
//! |---|---|
//! | tocar, som | [`crate::Button`] `ghost` `icon` com [`crate::Tooltip`] |
//! | busca e volume | [`crate::Slider`] com [`crate::Slider::hit_slop`] (a área de clique cobre a altura da barra) |
//! | tempos | `text-xs tabular-nums text-muted-foreground` (os do [`crate::ChatVoice`]) |
//!
//! **Medidas.** Linha `h-full`, `gap-3`, itens centrados; o volume tem a
//! largura mínima do Slider do coss (`min-w-44`, 176 px). Os tempos usam
//! algarismos de largura fixa: a busca não muda de largura enquanto toca.

use std::rc::Rc;
use std::time::Duration;

use crate::button::{Button, ButtonSize, ButtonVariant};
use crate::chat_media::format_duration;
use crate::icon::IconName;
use crate::kit::{
    AnyElement, App, ElementId, IntoElement, ParentElement as _, RenderOnce, SharedString,
    Styled as _, Window, div, px,
};
use crate::media::playback::{PlaybackIntent, PlaybackState, PlaybackStatus};
use crate::slider::Slider;
use crate::style::tabular_nums;
use crate::theme::ActiveTheme as _;
use crate::tooltip::Tooltip;

/// Quanto a área de clique da busca e do volume passa do trilho, para cima e
/// para baixo (a barra tem 56 px; o trilho, 4).
pub const SLIDER_HIT_SLOP: f32 = 12.;
/// Largura do volume (`min-w-44` do Slider do coss).
pub const VOLUME_WIDTH: f32 = 176.;

/// Os textos (o aplicativo traduz).
#[derive(Clone)]
pub struct PlayerLabels {
    pub play: SharedString,
    pub pause: SharedString,
    pub mute: SharedString,
    pub unmute: SharedString,
    pub seek: SharedString,
    pub volume: SharedString,
}

impl Default for PlayerLabels {
    fn default() -> Self {
        Self {
            play: "Play".into(),
            pause: "Pause".into(),
            mute: "Mute".into(),
            unmute: "Unmute".into(),
            seek: "Seek".into(),
            volume: "Volume".into(),
        }
    }
}

type Handler = Rc<dyn Fn(PlaybackIntent, &mut Window, &mut App)>;

/// A barra do player. Sem estado: o aplicativo redesenha com o estado novo.
#[derive(IntoElement)]
pub struct MediaPlayerControls {
    id: ElementId,
    state: PlaybackState,
    labels: PlayerLabels,
    on_intent: Option<Handler>,
}

impl MediaPlayerControls {
    /// `id` prefixa as partes medidas (`id/play`, `id/seek`, `id/mute`,
    /// `id/volume`).
    pub fn new(id: impl Into<ElementId>, state: PlaybackState) -> Self {
        Self {
            id: id.into(),
            state,
            labels: PlayerLabels::default(),
            on_intent: None,
        }
    }

    pub fn labels(mut self, labels: PlayerLabels) -> Self {
        self.labels = labels;
        self
    }

    pub fn on_intent(
        mut self,
        handler: impl Fn(PlaybackIntent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_intent = Some(Rc::new(handler));
        self
    }
}

/// Um botão de ícone com dica, medido nos roteiros (`id/part`, tipo
/// `viewer-action`, valor `value`). Compartilhado pelas peças do
/// visualizador.
#[allow(clippy::too_many_arguments)]
pub(crate) fn icon_action(
    id: &ElementId,
    part: &'static str,
    icon: IconName,
    label: SharedString,
    variant: ButtonVariant,
    value: Option<f32>,
    disabled: bool,
    on_click: impl Fn(&mut Window, &mut App) + 'static,
) -> AnyElement {
    icon_action_sized(
        (id, part, ButtonSize::Icon),
        icon,
        label,
        variant,
        value,
        disabled,
        on_click,
    )
}

/// [`icon_action`] num tamanho de botão escolhido.
pub(crate) fn icon_action_sized(
    (id, part, size): (&ElementId, &'static str, ButtonSize),
    icon: IconName,
    label: SharedString,
    variant: ButtonVariant,
    value: Option<f32>,
    disabled: bool,
    on_click: impl Fn(&mut Window, &mut App) + 'static,
) -> AnyElement {
    let button = Button::new((id.clone(), part))
        .variant(variant)
        .size(size)
        .icon(icon)
        .disabled(disabled)
        .accessibility_label(label.clone())
        .on_click(move |_, window, cx| on_click(window, cx));
    let measured = crate::probe::wrap(
        button,
        || crate::probe::key(id, part),
        "viewer-action",
        value,
        !disabled,
    );
    Tooltip::new(
        (id.clone(), SharedString::from(format!("{part}-tip"))),
        measured,
    )
    .content(label)
    .into_any_element()
}

impl RenderOnce for MediaPlayerControls {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let Self {
            id,
            state,
            labels,
            on_intent,
        } = self;
        let emit = move |intent: PlaybackIntent| {
            let handler = on_intent.clone();
            move |window: &mut Window, cx: &mut App| {
                if let Some(handler) = &handler {
                    handler(intent, window, cx);
                }
            }
        };
        let ready = state.status == PlaybackStatus::Ready;
        let playing = state.playing;
        let toggle = icon_action(
            &id,
            "play",
            if playing {
                IconName::Pause
            } else {
                IconName::Play
            },
            if playing {
                labels.pause.clone()
            } else {
                labels.play.clone()
            },
            ButtonVariant::Ghost,
            Some(playing as u8 as f32),
            !ready,
            emit(PlaybackIntent::TogglePlay),
        );
        let muted = state.muted || state.volume == 0.;
        let mute = icon_action(
            &id,
            "mute",
            if muted {
                IconName::VolumeX
            } else {
                IconName::Volume2
            },
            if muted {
                labels.unmute.clone()
            } else {
                labels.mute.clone()
            },
            ButtonVariant::Ghost,
            Some(muted as u8 as f32),
            !ready || !state.has_audio,
            emit(PlaybackIntent::ToggleMute),
        );
        let duration = state.duration;
        let seek_emit = emit.clone();
        let seek = Slider::new((id.clone(), "seek"), state.fraction() * 1000.)
            .max(1000.)
            .large_step(50.)
            .hit_slop(SLIDER_HIT_SLOP)
            .disabled(!ready || duration.is_zero())
            .accessibility_label(labels.seek.clone())
            .on_value_change(move |value, window, cx| {
                let to = duration.mul_f32((value / 1000.).clamp(0., 1.));
                seek_emit(PlaybackIntent::Seek(to))(window, cx);
            })
            .flex_1();
        let volume_emit = emit;
        let volume = Slider::new(
            (id.clone(), "volume"),
            if state.muted { 0. } else { state.volume * 100. },
        )
        .hit_slop(SLIDER_HIT_SLOP)
        .disabled(!ready || !state.has_audio)
        .accessibility_label(labels.volume.clone())
        .on_value_change(move |value, window, cx| {
            volume_emit(PlaybackIntent::SetVolume(value / 100.))(window, cx);
        });
        let time = |d: Duration| {
            div()
                .flex_none()
                .text_size(px(12.))
                .line_height(px(16.))
                .text_color(theme.muted_foreground)
                .font_features(tabular_nums())
                .child(format_duration(d))
        };
        div()
            .flex()
            .size_full()
            .gap(px(12.))
            .items_center()
            .child(toggle)
            .child(time(state.position))
            .child(
                div()
                    .relative()
                    .flex()
                    .flex_1()
                    .items_center()
                    .child(seek)
                    .children(crate::probe::here_interactive(
                        || crate::probe::key(&id, "seek"),
                        "viewer-seek",
                        crate::probe::square(),
                        Some(state.fraction()),
                    )),
            )
            .child(time(duration))
            .child(mute)
            .child(
                div()
                    .relative()
                    .flex()
                    .flex_none()
                    .w(px(VOLUME_WIDTH))
                    .items_center()
                    .child(volume)
                    .children(crate::probe::here_interactive(
                        || crate::probe::key(&id, "volume"),
                        "viewer-volume",
                        crate::probe::square(),
                        Some(if state.muted { 0. } else { state.volume }),
                    )),
            )
    }
}
