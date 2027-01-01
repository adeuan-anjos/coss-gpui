//! Controles de zoom — **Não existe no coss ui** (extensão do coss-gpui).
//!
//! Afastar, a porcentagem atual (clicar volta ao tamanho que cabe) e
//! aproximar, para uma foto ou uma página. Não guarda o zoom: recebe o
//! valor e devolve o próximo em [`ZoomControls::on_change`].
//!
//! | Parte | Componente portado |
//! |---|---|
//! | afastar, aproximar | [`crate::Button`] `ghost` `icon` com [`crate::Tooltip`] |
//! | porcentagem | [`crate::Button`] `ghost` `sm`, `tabular-nums`, largura fixa |
//!
//! **Medidas.** `gap-1`; a porcentagem tem largura fixa (de "100%" a
//! "800%" nada em volta se mexe).

use std::rc::Rc;

use crate::button::{Button, ButtonSize, ButtonVariant};
use crate::icon::IconName;
use crate::kit::{
    App, ElementId, IntoElement, ParentElement as _, RenderOnce, SharedString, Styled as _, Window,
    div, px,
};
use crate::media_controls::icon_action;
use crate::style::tabular_nums;
use crate::tooltip::Tooltip;

/// Zoom: do tamanho que cabe (1) até 8 vezes, em passos de 25 %.
pub const ZOOM_MIN: f32 = 1.;
pub const ZOOM_MAX: f32 = 8.;
pub const ZOOM_STEP: f32 = 1.25;
/// Largura da porcentagem ("800%" em `text-sm` cabe com folga).
pub const PERCENT_WIDTH: f32 = 64.;

/// A largura com um texto no lugar de "100%" ([`ZoomControls::fit_label`]).
pub const FIT_WIDTH: f32 = 96.;

/// O zoom seguinte (para cima ou para baixo), limitado.
pub fn step_zoom(zoom: f32, up: bool) -> f32 {
    let next = if up {
        zoom * ZOOM_STEP
    } else {
        zoom / ZOOM_STEP
    };
    // Perto de 1, volta exatamente a 1 (o tamanho que cabe).
    let next = if (next - 1.).abs() < 0.01 { 1. } else { next };
    next.clamp(ZOOM_MIN, ZOOM_MAX)
}

/// Os textos (o aplicativo traduz).
#[derive(Clone)]
pub struct ZoomLabels {
    pub zoom_in: SharedString,
    pub zoom_out: SharedString,
    /// Dica da porcentagem (volta ao tamanho que cabe).
    pub reset: SharedString,
}

impl Default for ZoomLabels {
    fn default() -> Self {
        Self {
            zoom_in: "Zoom in".into(),
            zoom_out: "Zoom out".into(),
            reset: "Fit to screen".into(),
        }
    }
}

type Handler = Rc<dyn Fn(f32, &mut Window, &mut App)>;

/// Os três botões do zoom.
#[derive(IntoElement)]
pub struct ZoomControls {
    id: ElementId,
    zoom: f32,
    disabled: bool,
    labels: ZoomLabels,
    fit: Option<SharedString>,
    on_change: Option<Handler>,
}

impl ZoomControls {
    /// `id` prefixa as partes medidas (`id/zoom-out`, `id/zoom-reset`,
    /// `id/zoom-in`, com o zoom como valor).
    pub fn new(id: impl Into<ElementId>, zoom: f32) -> Self {
        Self {
            id: id.into(),
            zoom: zoom.clamp(ZOOM_MIN, ZOOM_MAX),
            disabled: false,
            labels: ZoomLabels::default(),
            fit: None,
            on_change: None,
        }
    }

    /// O que aparece no zoom 1, no lugar de "100%": "Ajustada". A porcentagem conta a
    /// partir do tamanho que cabe, e não do tamanho da imagem.
    pub fn fit_label(mut self, label: impl Into<SharedString>) -> Self {
        self.fit = Some(label.into());
        self
    }

    /// Tudo desabilitado (o conteúdo ainda não chegou).
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn labels(mut self, labels: ZoomLabels) -> Self {
        self.labels = labels;
        self
    }

    /// O zoom novo, já limitado a [`ZOOM_MIN`]..[`ZOOM_MAX`].
    pub fn on_change(mut self, handler: impl Fn(f32, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for ZoomControls {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            id,
            zoom,
            disabled,
            labels,
            fit,
            on_change,
        } = self;
        let set = |to: f32| {
            let handler = on_change.clone();
            move |window: &mut Window, cx: &mut App| {
                if let Some(handler) = &handler {
                    handler(to, window, cx);
                }
            }
        };
        let reset = set(1.);
        let width = if fit.is_some() {
            FIT_WIDTH
        } else {
            PERCENT_WIDTH
        };
        let text = fit
            .filter(|_| zoom == 1.)
            .unwrap_or_else(|| format!("{}%", (zoom * 100.).round() as u32).into());
        let percent = Button::new((id.clone(), "zoom-reset"))
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Sm)
            .disabled(disabled || zoom == 1.)
            .accessibility_label(labels.reset.clone())
            .label(text)
            .on_click(move |_, window, cx| reset(window, cx));
        let percent = crate::probe::wrap(
            percent,
            || crate::probe::key(&id, "zoom-reset"),
            "viewer-action",
            Some(zoom),
            !disabled && zoom != 1.,
        );
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(4.))
            .child(icon_action(
                &id,
                "zoom-out",
                IconName::ZoomOut,
                labels.zoom_out.clone(),
                ButtonVariant::Ghost,
                Some(zoom),
                disabled || zoom <= ZOOM_MIN,
                set(step_zoom(zoom, false)),
            ))
            .child(
                // Largura fixa: os botões em volta não andam com o número.
                div()
                    .flex()
                    .flex_none()
                    .w(px(width))
                    .justify_center()
                    .font_features(tabular_nums())
                    .child(
                        Tooltip::new((id.clone(), "zoom-reset-tip"), percent)
                            .content(labels.reset.clone()),
                    ),
            )
            .child(icon_action(
                &id,
                "zoom-in",
                IconName::ZoomIn,
                labels.zoom_in.clone(),
                ButtonVariant::Ghost,
                Some(zoom),
                disabled || zoom >= ZOOM_MAX,
                set(step_zoom(zoom, true)),
            ))
    }
}

#[cfg(test)]
mod tests {
    use super::{ZOOM_MAX, ZOOM_MIN, step_zoom};

    #[test]
    fn zoom_steps_return_to_fit_and_stay_in_range() {
        let mut zoom = 1.;
        for _ in 0..3 {
            zoom = step_zoom(zoom, true);
        }
        assert!(zoom > 1.9 && zoom < 2.);
        for _ in 0..3 {
            zoom = step_zoom(zoom, false);
        }
        assert_eq!(zoom, 1.);
        assert_eq!(step_zoom(ZOOM_MIN, false), ZOOM_MIN);
        let mut zoom = 1.;
        for _ in 0..40 {
            zoom = step_zoom(zoom, true);
        }
        assert_eq!(zoom, ZOOM_MAX);
    }
}
