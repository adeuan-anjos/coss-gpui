//! Prévia de envio de mídia — **Não existe no coss ui** (extensão do
//! coss-gpui).
//!
//! A tela antes de enviar fotos e vídeos (a do WhatsApp e a do Telegram):
//! o item escolhido grande, a legenda dele com o botão de enviar, as
//! miniaturas de todos (tirar, acrescentar, escolher) e, para fotos, o
//! botão de editar. Não guarda nada: o aplicativo monta o conteúdo do
//! palco, o compositor da legenda e a faixa, e recebe os gestos.
//!
//! Teclado (contexto `CossMediaComposer`): Esc desiste (antes do campo da
//! legenda), Alt+← e Alt+→ trocam de item, Ctrl+E abre o editor.
//!
//! | Parte | Componente portado |
//! |---|---|
//! | cabeçalho (nome, detalhe, editar, cancelar) | [`crate::MediaViewerHeader`] sem avatar |
//! | o item grande com as setas | [`crate::MediaStage`] |
//! | controles do item ([`MediaComposer::controls`], opcional) | [`crate::ZoomControls`] |
//! | legenda e enviar | [`crate::ChatComposer`] (o campo do coss, o botão redondo de enviar, o aviso) |
//! | miniaturas, tirar e acrescentar | [`crate::ThumbnailStrip`] com `on_remove` e `on_add` |
//!
//! **Medidas.** Cabeçalho de [`crate::media_header::HEADER_HEIGHT`] px (ou a
//! barra de título do app), o palco com o resto, os controles (se houver)
//! numa área de [`CONTROLS_HEIGHT`] px, a do visualizador, centrados, a
//! legenda com no máximo [`CAPTION_MAX_WIDTH`] px (o `max-w-xl` dos exemplos
//! do Composer), centrada, e a faixa de
//! [`crate::thumbnail_strip::STRIP_HEIGHT`] px.

use std::rc::Rc;

use crate::icon::IconName;
use crate::kit::base::input::Escape;
use crate::kit::{
    AnyElement, App, ElementId, FocusHandle, InteractiveElement as _, IntoElement, KeyBinding,
    ParentElement as _, RenderOnce, SharedString, Styled as _, Window, div,
    prelude::FluentBuilder as _, px,
};
use crate::media_header::{HeaderAction, MediaViewerHeader};
use crate::media_stage::{MediaStage, StageLabels};
use crate::media_viewer::CONTROLS_HEIGHT;
use crate::theme::ActiveTheme as _;

const CONTEXT: &str = "CossMediaComposer";
/// A largura máxima da legenda (`max-w-xl`).
pub const CAPTION_MAX_WIDTH: f32 = 576.;

crate::kit::actions!(
    coss_media_composer,
    [
        /// O item anterior.
        Previous,
        /// O próximo item.
        Next,
        /// Editar a foto escolhida.
        Edit,
    ]
);

/// Os atalhos da prévia (o [`crate::init`] chama).
pub fn init(cx: &mut App) {
    let c = Some(CONTEXT);
    cx.bind_keys([
        KeyBinding::new("alt-left", Previous, c),
        KeyBinding::new("alt-right", Next, c),
        KeyBinding::new("ctrl-e", Edit, c),
    ]);
}

type Handler = Rc<dyn Fn(&mut Window, &mut App)>;

/// Os textos da prévia.
#[derive(Clone, Debug)]
pub struct MediaComposerLabels {
    pub edit: SharedString,
    pub cancel: SharedString,
    pub previous: SharedString,
    pub next: SharedString,
}

impl Default for MediaComposerLabels {
    fn default() -> Self {
        Self {
            edit: "Edit".into(),
            cancel: "Cancel".into(),
            previous: "Previous".into(),
            next: "Next".into(),
        }
    }
}

/// A prévia.
#[derive(IntoElement)]
pub struct MediaComposer {
    id: ElementId,
    focus: Option<FocusHandle>,
    name: SharedString,
    detail: SharedString,
    stage: Option<AnyElement>,
    controls: Option<AnyElement>,
    caption: Option<AnyElement>,
    strip: Option<AnyElement>,
    labels: MediaComposerLabels,
    header_height: f32,
    drag_region: bool,
    on_cancel: Option<Handler>,
    on_edit: Option<Handler>,
    on_previous: Option<Handler>,
    on_next: Option<Handler>,
}

impl MediaComposer {
    /// `id` prefixa as partes medidas (`id/composer`, `id/header`,
    /// `id/edit`, `id/cancel`, `id/stage`, `id/previous`, `id/next`,
    /// `id/controls`).
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            focus: None,
            name: SharedString::default(),
            detail: SharedString::default(),
            stage: None,
            controls: None,
            caption: None,
            strip: None,
            labels: MediaComposerLabels::default(),
            header_height: crate::media_header::HEADER_HEIGHT,
            drag_region: false,
            on_cancel: None,
            on_edit: None,
            on_previous: None,
            on_next: None,
        }
    }

    /// O foco da tela (os atalhos valem com ele ou com algo dentro dela).
    pub fn focus(mut self, focus: &FocusHandle) -> Self {
        self.focus = Some(focus.clone());
        self
    }

    /// O nome do item escolhido e o detalhe ("2 de 5 · 2,4 MB").
    pub fn title(mut self, name: impl Into<SharedString>, detail: impl Into<SharedString>) -> Self {
        self.name = name.into();
        self.detail = detail.into();
        self
    }

    /// O item grande (a foto, o pôster do vídeo, o cartão do arquivo).
    pub fn stage(mut self, content: impl IntoElement) -> Self {
        self.stage = Some(content.into_any_element());
        self
    }

    /// Os controles do item grande ([`crate::ZoomControls`]), numa área
    /// própria entre o palco e a legenda, que afasta o item do campo. Passe
    /// os mesmos para todo item (desabilitados onde não valem) e nada anda
    /// ao trocar. Sem a chamada, a área não existe.
    pub fn controls(mut self, controls: impl IntoElement) -> Self {
        self.controls = Some(controls.into_any_element());
        self
    }

    /// O compositor da legenda ([`crate::ChatComposer`]).
    pub fn caption(mut self, composer: impl IntoElement) -> Self {
        self.caption = Some(composer.into_any_element());
        self
    }

    /// A faixa ([`crate::ThumbnailStrip`]).
    pub fn strip(mut self, strip: impl IntoElement) -> Self {
        self.strip = Some(strip.into_any_element());
        self
    }

    pub fn labels(mut self, labels: MediaComposerLabels) -> Self {
        self.labels = labels;
        self
    }

    /// A altura do cabeçalho (a da barra de título do app).
    pub fn header_height(mut self, height: f32) -> Self {
        self.header_height = height;
        self
    }

    /// O espaço livre do cabeçalho arrasta a janela.
    pub fn drag_region(mut self, drag: bool) -> Self {
        self.drag_region = drag;
        self
    }

    pub fn on_cancel(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_cancel = Some(Rc::new(handler));
        self
    }

    /// Editar a foto escolhida; sem ele (vídeo, GIF), o botão não aparece.
    pub fn on_edit(mut self, handler: Option<impl Fn(&mut Window, &mut App) + 'static>) -> Self {
        self.on_edit = handler.map(|h| Rc::new(h) as Handler);
        self
    }

    /// O item anterior; `None` no primeiro (a seta fica desabilitada).
    pub fn on_previous(
        mut self,
        handler: Option<impl Fn(&mut Window, &mut App) + 'static>,
    ) -> Self {
        self.on_previous = handler.map(|h| Rc::new(h) as Handler);
        self
    }

    pub fn on_next(mut self, handler: Option<impl Fn(&mut Window, &mut App) + 'static>) -> Self {
        self.on_next = handler.map(|h| Rc::new(h) as Handler);
        self
    }
}

impl RenderOnce for MediaComposer {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let Self {
            id,
            focus,
            name,
            detail,
            stage,
            controls,
            caption,
            strip,
            labels,
            header_height,
            drag_region,
            on_cancel,
            on_edit,
            on_previous,
            on_next,
        } = self;
        let mut header = MediaViewerHeader::new(id.clone(), name)
            .no_avatar()
            .subtitle(detail)
            .height(header_height)
            .drag_region(drag_region);
        if let Some(on_edit) = on_edit.clone() {
            header = header.action(HeaderAction {
                part: "edit",
                icon: IconName::Crop,
                label: labels.edit.clone(),
                on_click: on_edit,
            });
        }
        if let Some(on_cancel) = on_cancel.clone() {
            header = header.close(HeaderAction {
                part: "cancel",
                icon: IconName::X,
                label: labels.cancel.clone(),
                on_click: on_cancel,
            });
        }
        let arrows = on_previous.is_some() || on_next.is_some();
        let stage = MediaStage::new(
            id.clone(),
            stage.unwrap_or_else(|| div().into_any_element()),
        )
        .arrows(arrows)
        .on_previous(
            on_previous
                .clone()
                .map(|h| move |w: &mut Window, cx: &mut App| h(w, cx)),
        )
        .on_next(
            on_next
                .clone()
                .map(|h| move |w: &mut Window, cx: &mut App| h(w, cx)),
        )
        .labels(StageLabels {
            previous: labels.previous.clone(),
            next: labels.next.clone(),
        });
        let controls = controls.map(|controls| {
            div()
                .relative()
                .flex()
                .flex_none()
                .w_full()
                .h(px(CONTROLS_HEIGHT))
                .items_center()
                .justify_center()
                .child(controls)
                .children(crate::probe::here(
                    || crate::probe::key(&id, "controls"),
                    "viewer-controls",
                    crate::probe::square(),
                    None,
                ))
        });
        let call = |handler: Option<Handler>| {
            move |window: &mut Window, cx: &mut App| {
                if let Some(handler) = &handler {
                    handler(window, cx);
                    cx.stop_propagation();
                }
            }
        };
        let escape = call(on_cancel);
        let previous = call(on_previous);
        let next = call(on_next);
        let edit = call(on_edit);
        div()
            .id((id.clone(), "composer"))
            .key_context(CONTEXT)
            .when_some(focus, |this, focus| this.track_focus(&focus))
            // Esc antes do campo da legenda (que também o usa).
            .capture_action(move |_: &Escape, window, cx| escape(window, cx))
            .on_action(move |_: &Previous, window, cx| previous(window, cx))
            .on_action(move |_: &Next, window, cx| next(window, cx))
            .on_action(move |_: &Edit, window, cx| edit(window, cx))
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(header)
            .child(stage)
            .children(controls)
            .child(
                div().flex().flex_none().w_full().justify_center().child(
                    div()
                        .w_full()
                        .max_w(px(CAPTION_MAX_WIDTH))
                        .children(caption),
                ),
            )
            .children(strip)
            .children(crate::probe::here(
                || crate::probe::key(&id, "composer"),
                "media-composer",
                crate::probe::square(),
                None,
            ))
    }
}
