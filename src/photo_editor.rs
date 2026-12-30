//! Editor de fotos — **Não existe no coss ui** (extensão do coss-gpui).
//!
//! Girar de 90 em 90 graus e cortar (livre ou numa proporção pronta), com
//! desfazer, antes de enviar uma foto (a tela de prévia do WhatsApp e do
//! Telegram). Não mexe em arquivo nenhum: devolve a [`Edit`] em
//! [`PhotoEditorEvent::Done`], e o aplicativo gera a imagem nova com
//! [`crate::media::edit::apply`].
//!
//! O estado é uma entidade ([`PhotoEditorState`]: a foto, a edição, o
//! histórico e o foco); o elemento ([`PhotoEditor`]) desenha e manda os
//! gestos para ela. Teclado (contexto `CossPhotoEditor`): Esc cancela,
//! Enter conclui, Ctrl+Z desfaz, R gira à esquerda e Shift+R à direita,
//! as setas andam com o corte.
//!
//! | Parte | Componente portado |
//! |---|---|
//! | cabeçalho (título, tamanho gerado, concluir, cancelar) | [`crate::MediaViewerHeader`] |
//! | girar, desfazer, restaurar | [`crate::Button`] `ghost` `icon` com [`crate::Tooltip`] (os botões do visualizador) |
//! | proporções | [`crate::ToggleGroup`] `sm` |
//! | divisões da barra | [`crate::Separator`] vertical |
//! | fora do corte | o fundo do [`crate::Drawer`] ([`crate::drawer::backdrop_color`]) |
//! | moldura e alças | borda de 2 px e barras de 3 px na cor do texto (`foreground`) |
//! | carregando | [`crate::Spinner`] |
//!
//! **Medidas.** A foto cabe no palco com [`INSET`] px de folga; alças de
//! canto em L de [`HANDLE`] × 3 px, área de toque de [`HIT`] px; o corte
//! nunca fica menor que [`MIN_SIDE`] px na tela. Barra de baixo de
//! [`TOOLBAR_HEIGHT`] px (a dos controles do visualizador).

use std::rc::Rc;
use std::sync::Arc;

use image::RgbaImage;

use crate::button::ButtonVariant;
use crate::icon::IconName;
use crate::kit::{
    AnyElement, App, Context, CursorStyle, ElementId, Entity, EventEmitter, FocusHandle, Focusable,
    ImageSource, InteractiveElement as _, IntoElement, KeyBinding, MouseButton, ObjectFit,
    ParentElement as _, Pixels, Point, RenderImage, RenderOnce, SharedString, Styled as _,
    StyledImage as _, Task, Window, container_query, div, img, prelude::FluentBuilder as _, px,
};
use crate::media::edit::{Crop, Edit, Handle, Ratio, drag, fit_ratio, rotate, turned_size};
use crate::media_controls::icon_action;
use crate::media_header::{HeaderAction, MediaViewerHeader};
use crate::separator::{Orientation, Separator};
use crate::spinner::Spinner;
use crate::theme::ActiveTheme as _;
use crate::toggle::ToggleSize;
use crate::toggle_group::{ToggleGroup, ToggleGroupItem};

const CONTEXT: &str = "CossPhotoEditor";
/// Folga em volta da foto no palco.
pub const INSET: f32 = 24.;
/// Comprimento de cada braço das alças.
pub const HANDLE: f32 = 16.;
/// Área de toque de uma alça.
pub const HIT: f32 = 24.;
/// Menor lado do corte na tela.
pub const MIN_SIDE: f32 = 48.;
/// Altura da barra de ferramentas.
pub const TOOLBAR_HEIGHT: f32 = 56.;
/// Quanto as setas andam com o corte (fração do lado da foto).
pub const NUDGE: f32 = 0.01;

crate::kit::actions!(
    coss_photo_editor,
    [
        /// Desiste da edição.
        Cancel,
        /// Conclui com a edição.
        Done,
        /// Volta um passo.
        Undo,
        /// Gira 90° no sentido anti-horário.
        RotateLeft,
        /// Gira 90° no sentido horário.
        RotateRight,
        NudgeLeft,
        NudgeRight,
        NudgeUp,
        NudgeDown,
    ]
);

/// Os atalhos do editor (o [`crate::init`] chama).
pub fn init(cx: &mut App) {
    let c = Some(CONTEXT);
    cx.bind_keys([
        KeyBinding::new("escape", Cancel, c),
        KeyBinding::new("enter", Done, c),
        KeyBinding::new("ctrl-z", Undo, c),
        KeyBinding::new("cmd-z", Undo, c),
        KeyBinding::new("r", RotateLeft, c),
        KeyBinding::new("shift-r", RotateRight, c),
        KeyBinding::new("left", NudgeLeft, c),
        KeyBinding::new("right", NudgeRight, c),
        KeyBinding::new("up", NudgeUp, c),
        KeyBinding::new("down", NudgeDown, c),
    ]);
}

/// O que o editor avisa.
#[derive(Clone, Debug, PartialEq)]
pub enum PhotoEditorEvent {
    /// Concluiu: a edição (talvez a identidade, se tudo foi desfeito).
    Done(Edit),
    Cancel,
}

/// O arraste em curso: a parte, onde começou, o corte do começo e a escala
/// (pixels da tela por pixel da foto).
#[derive(Clone, Copy)]
struct DragState {
    handle: Handle,
    from: Point<Pixels>,
    start: Crop,
    scale: f32,
}

/// O estado do editor.
pub struct PhotoEditorState {
    focus: FocusHandle,
    /// A foto na orientação dela, no tamanho original.
    original: (u32, u32),
    /// A foto decodificada (talvez reduzida), em RGBA.
    preview: Arc<RgbaImage>,
    edit: Edit,
    ratio: Ratio,
    history: Vec<(Edit, Ratio)>,
    drag: Option<DragState>,
    /// A foto girada que está na tela, com os quartos de volta dela.
    raster: Option<(u8, Arc<RenderImage>)>,
    building: Option<u8>,
    /// Imagens que saíram da tela e ainda estão no atlas.
    stale: Vec<Arc<RenderImage>>,
    _task: Option<Task<()>>,
}

impl EventEmitter<PhotoEditorEvent> for PhotoEditorState {}

impl Focusable for PhotoEditorState {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl PhotoEditorState {
    /// A foto de `original` pixels (na orientação dela) decodificada em
    /// `preview`; `edit` é a edição anterior, se houver (abrir de novo
    /// continua dela).
    pub fn new(
        original: (u32, u32),
        preview: Arc<RgbaImage>,
        edit: Option<Edit>,
        cx: &mut Context<Self>,
    ) -> Self {
        let original = (original.0.max(1), original.1.max(1));
        let mut this = Self {
            focus: cx.focus_handle(),
            original,
            preview,
            edit: edit.unwrap_or_else(|| Edit::identity(original.0, original.1)),
            ratio: Ratio::Free,
            history: Vec::new(),
            drag: None,
            raster: None,
            building: None,
            stale: Vec::new(),
            _task: None,
        };
        this.build(cx);
        this
    }

    pub fn edit(&self) -> Edit {
        self.edit
    }

    pub fn ratio(&self) -> Ratio {
        self.ratio
    }

    pub fn can_undo(&self) -> bool {
        !self.history.is_empty()
    }

    /// Se há o que restaurar (a foto está girada ou cortada).
    pub fn edited(&self) -> bool {
        !self.edit.is_identity(self.original.0, self.original.1)
    }

    /// O tamanho da foto girada (onde o corte vive).
    pub fn turned(&self) -> (f32, f32) {
        let (w, h) = turned_size(self.original.0, self.original.1, self.edit.turns);
        (w as f32, h as f32)
    }

    /// O tamanho da imagem que vai ser gerada.
    pub fn output_size(&self) -> (u32, u32) {
        self.edit.output_size(self.original.0, self.original.1)
    }

    fn remember(&mut self) {
        self.history.push((self.edit, self.ratio));
    }

    pub fn rotate(&mut self, left: bool, cx: &mut Context<Self>) {
        self.remember();
        self.edit = self.edit.turn(left, self.original.0, self.original.1);
        self.ratio = self.ratio.turned();
        self.build(cx);
        cx.notify();
    }

    /// Escolhe a proporção: o maior corte com ela dentro da foto, centrado
    /// no corte atual (a livre só solta os lados).
    pub fn set_ratio(&mut self, ratio: Ratio, cx: &mut Context<Self>) {
        if ratio == self.ratio {
            return;
        }
        self.remember();
        self.ratio = ratio;
        let (w, h) = self.turned();
        if let Some(value) = ratio.value(w, h) {
            let c = self.edit.crop;
            self.edit.crop = fit_ratio(w, h, value, (c.x + c.w / 2., c.y + c.h / 2.));
        }
        cx.notify();
    }

    pub fn undo(&mut self, cx: &mut Context<Self>) {
        if let Some((edit, ratio)) = self.history.pop() {
            self.edit = edit;
            self.ratio = ratio;
            self.build(cx);
            cx.notify();
        }
    }

    /// Volta à foto como ela é (um passo que também se desfaz).
    pub fn reset(&mut self, cx: &mut Context<Self>) {
        if !self.edited() && self.ratio == Ratio::Free {
            return;
        }
        self.remember();
        self.edit = Edit::identity(self.original.0, self.original.1);
        self.ratio = Ratio::Free;
        self.build(cx);
        cx.notify();
    }

    /// Anda com o corte uma fração do lado da foto.
    pub fn nudge(&mut self, dx: f32, dy: f32, cx: &mut Context<Self>) {
        let (w, h) = self.turned();
        let moved = drag(
            self.edit.crop,
            Handle::Move,
            (dx * w, dy * h),
            (w, h),
            None,
            0.,
        );
        if moved != self.edit.crop {
            self.remember();
            self.edit.crop = moved;
            cx.notify();
        }
    }

    pub fn done(&mut self, cx: &mut Context<Self>) {
        self.drag = None;
        cx.emit(PhotoEditorEvent::Done(self.edit));
    }

    pub fn cancel(&mut self, cx: &mut Context<Self>) {
        self.drag = None;
        cx.emit(PhotoEditorEvent::Cancel);
    }

    fn begin_drag(&mut self, handle: Handle, from: Point<Pixels>, scale: f32) {
        self.remember();
        self.drag = Some(DragState {
            handle,
            from,
            start: self.edit.crop,
            scale: scale.max(0.0001),
        });
    }

    fn drag_to(&mut self, to: Point<Pixels>, cx: &mut Context<Self>) {
        let Some(state) = self.drag else {
            return;
        };
        let (w, h) = self.turned();
        let dx = f32::from(to.x - state.from.x) / state.scale;
        let dy = f32::from(to.y - state.from.y) / state.scale;
        let crop = drag(
            state.start,
            state.handle,
            (dx, dy),
            (w, h),
            self.ratio.value(w, h),
            MIN_SIDE / state.scale,
        );
        if crop != self.edit.crop {
            self.edit.crop = crop;
            cx.notify();
        }
    }

    fn end_drag(&mut self) {
        if let Some(state) = self.drag.take() {
            // Um clique sem arrastar não vira passo no histórico.
            if state.start == self.edit.crop {
                self.history.pop();
            }
        }
    }

    /// Gira a prévia numa tarefa de fundo (a anterior fica na tela até lá).
    fn build(&mut self, cx: &mut Context<Self>) {
        let turns = self.edit.turns % 4;
        if self.raster.as_ref().is_some_and(|(t, _)| *t == turns) {
            self.building = None;
            self._task = None;
            return;
        }
        if self.building == Some(turns) {
            return;
        }
        self.building = Some(turns);
        let preview = self.preview.clone();
        let executor = cx.background_executor().clone();
        self._task = Some(cx.spawn(async move |this, cx| {
            let image = executor
                .spawn(async move { to_render(&rotate(&preview, turns)) })
                .await;
            this.update(cx, |this, cx| {
                if this.building == Some(turns) {
                    if let Some((_, old)) = this.raster.replace((turns, image)) {
                        this.stale.push(old);
                    }
                    this.building = None;
                    cx.notify();
                }
            })
            .ok();
        }));
    }

    /// Solta do atlas as imagens do editor (chame ao fechar).
    pub fn release(&mut self, window: &mut Window) {
        for image in self.stale.drain(..) {
            let _ = window.drop_image(image);
        }
        if let Some((_, image)) = self.raster.take() {
            let _ = window.drop_image(image);
        }
    }
}

/// RGBA → a imagem do GPUI (BGRA).
fn to_render(image: &RgbaImage) -> Arc<RenderImage> {
    let mut buffer = image.clone();
    for pixel in buffer.pixels_mut() {
        pixel.0.swap(0, 2);
    }
    Arc::new(RenderImage::new([image::Frame::new(buffer)]))
}

/// Os textos do editor.
#[derive(Clone, Debug)]
pub struct PhotoEditorLabels {
    pub title: SharedString,
    pub done: SharedString,
    pub cancel: SharedString,
    pub rotate_left: SharedString,
    pub rotate_right: SharedString,
    pub undo: SharedString,
    pub reset: SharedString,
    /// A proporção livre e a da foto.
    pub free: SharedString,
    pub original: SharedString,
    /// O tamanho gerado: `{w}` e `{h}`.
    pub size: SharedString,
}

impl Default for PhotoEditorLabels {
    fn default() -> Self {
        Self {
            title: "Edit photo".into(),
            done: "Done".into(),
            cancel: "Cancel".into(),
            rotate_left: "Rotate left".into(),
            rotate_right: "Rotate right".into(),
            undo: "Undo".into(),
            reset: "Reset".into(),
            free: "Free".into(),
            original: "Original".into(),
            size: "{w} × {h}".into(),
        }
    }
}

/// O editor desenhado.
#[derive(IntoElement)]
pub struct PhotoEditor {
    id: ElementId,
    state: Entity<PhotoEditorState>,
    labels: PhotoEditorLabels,
    header_height: f32,
}

impl PhotoEditor {
    /// `id` prefixa as partes medidas (`id/header`, `id/crop` com os quartos
    /// de volta, `id/handle-nw`…, `id/out-w` e `id/out-h` com o tamanho
    /// gerado, os botões `id/rotate-left`, `id/undo`…).
    pub fn new(id: impl Into<ElementId>, state: &Entity<PhotoEditorState>) -> Self {
        Self {
            id: id.into(),
            state: state.clone(),
            labels: PhotoEditorLabels::default(),
            header_height: crate::media_header::HEADER_HEIGHT,
        }
    }

    pub fn labels(mut self, labels: PhotoEditorLabels) -> Self {
        self.labels = labels;
        self
    }

    /// A altura do cabeçalho (a da barra de título do app, como no
    /// visualizador).
    pub fn header_height(mut self, height: f32) -> Self {
        self.header_height = height;
        self
    }
}

impl RenderOnce for PhotoEditor {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        crate::style::watch(&self.state, window, cx);
        let Self {
            id,
            state,
            labels,
            header_height,
        } = self;
        let theme = *cx.theme();
        // O que saiu da tela sai do atlas.
        let stale = state.update(cx, |s, _| std::mem::take(&mut s.stale));
        for image in stale {
            let _ = window.drop_image(image);
        }
        let s = state.read(cx);
        let focus = s.focus.clone();
        let (out_w, out_h) = s.output_size();
        let can_undo = s.can_undo();
        let can_reset = s.edited() || s.ratio != Ratio::Free;
        let ratio = s.ratio;

        let act = |f: fn(&mut PhotoEditorState, &mut Context<PhotoEditorState>)| {
            let state = state.clone();
            Rc::new(move |_: &mut Window, cx: &mut App| state.update(cx, f))
        };
        let size_text: SharedString = labels
            .size
            .replace("{w}", &out_w.to_string())
            .replace("{h}", &out_h.to_string())
            .into();
        let header = MediaViewerHeader::new(id.clone(), labels.title.clone())
            .no_avatar()
            .subtitle(size_text)
            .height(header_height)
            .action(HeaderAction {
                part: "done",
                icon: IconName::Check,
                label: labels.done.clone(),
                on_click: act(|s, cx| s.done(cx)),
            })
            .close(HeaderAction {
                part: "cancel",
                icon: IconName::X,
                label: labels.cancel.clone(),
                on_click: act(|s, cx| s.cancel(cx)),
            });

        let stage_state = state.clone();
        let stage_id = id.clone();
        let stage =
            container_query(move |size, _window, cx| stage_body(&stage_id, &stage_state, size, cx));

        let tool = |part: &'static str, icon, label: &SharedString, enabled: bool, f| {
            let run = act(f);
            icon_action(
                &id,
                part,
                icon,
                label.clone(),
                ButtonVariant::Ghost,
                None,
                !enabled,
                move |window, cx| run(window, cx),
            )
        };
        let ratio_state = state.clone();
        let ratios = Ratio::ALL.iter().fold(
            ToggleGroup::new((id.clone(), "ratios"))
                .size(ToggleSize::Sm)
                .value([SharedString::from(ratio.short())])
                .on_change(move |values, _, cx| {
                    let Some(value) = values.first() else {
                        return;
                    };
                    if let Some(ratio) =
                        Ratio::ALL.into_iter().find(|r| r.short() == value.as_ref())
                    {
                        ratio_state.update(cx, |s, cx| s.set_ratio(ratio, cx));
                    }
                }),
            |group, r| {
                let text: SharedString = match r {
                    Ratio::Free => labels.free.clone(),
                    Ratio::Original => labels.original.clone(),
                    other => other.short().into(),
                };
                group.item(ToggleGroupItem::new(r.short()).label(text))
            },
        );
        let divider = || {
            div()
                .h(px(20.))
                .child(Separator::new(Orientation::Vertical).h(px(20.)))
        };
        let toolbar = div()
            .relative()
            .flex()
            .flex_none()
            .h(px(TOOLBAR_HEIGHT))
            .px(px(16.))
            .items_center()
            .justify_center()
            .gap(px(8.))
            .child(tool(
                "rotate-left",
                IconName::RotateCcw,
                &labels.rotate_left,
                true,
                |s, cx| s.rotate(true, cx),
            ))
            .child(tool(
                "rotate-right",
                IconName::RotateCw,
                &labels.rotate_right,
                true,
                |s, cx| s.rotate(false, cx),
            ))
            .child(divider())
            // O valor é a posição da proporção escolhida em `Ratio::ALL`.
            .child(crate::probe::wrap(
                ratios,
                || crate::probe::key(&id, "ratios"),
                "editor-ratios",
                Ratio::ALL
                    .iter()
                    .position(|r| *r == ratio)
                    .map(|i| i as f32),
                true,
            ))
            .child(divider())
            .child(tool(
                "undo",
                IconName::Undo2,
                &labels.undo,
                can_undo,
                |s, cx| s.undo(cx),
            ))
            .child(tool(
                "reset",
                IconName::RefreshCw,
                &labels.reset,
                can_reset,
                |s, cx| s.reset(cx),
            ));

        let on = |f: fn(&mut PhotoEditorState, &mut Context<PhotoEditorState>)| {
            let state = state.clone();
            move |_: &mut Window, cx: &mut App| {
                state.update(cx, |state, cx| {
                    f(state, cx);
                    cx.notify();
                });
            }
        };
        let cancel = on(|s, cx| s.cancel(cx));
        let done = on(|s, cx| s.done(cx));
        let undo = on(|s, cx| s.undo(cx));
        let left = on(|s, cx| s.rotate(true, cx));
        let right = on(|s, cx| s.rotate(false, cx));
        let n_left = on(|s, cx| s.nudge(-NUDGE, 0., cx));
        let n_right = on(|s, cx| s.nudge(NUDGE, 0., cx));
        let n_up = on(|s, cx| s.nudge(0., -NUDGE, cx));
        let n_down = on(|s, cx| s.nudge(0., NUDGE, cx));
        div()
            .id((id.clone(), "editor"))
            .key_context(CONTEXT)
            .track_focus(&focus)
            .on_action(move |_: &Cancel, window, cx| cancel(window, cx))
            .on_action(move |_: &Done, window, cx| done(window, cx))
            .on_action(move |_: &Undo, window, cx| undo(window, cx))
            .on_action(move |_: &RotateLeft, window, cx| left(window, cx))
            .on_action(move |_: &RotateRight, window, cx| right(window, cx))
            .on_action(move |_: &NudgeLeft, window, cx| n_left(window, cx))
            .on_action(move |_: &NudgeRight, window, cx| n_right(window, cx))
            .on_action(move |_: &NudgeUp, window, cx| n_up(window, cx))
            .on_action(move |_: &NudgeDown, window, cx| n_down(window, cx))
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(header)
            .child(div().relative().flex_1().min_h_0().child(stage))
            .child(toolbar)
            .children(crate::probe::here(
                || crate::probe::key(&id, "out-w"),
                "editor-size",
                crate::probe::square(),
                Some(out_w as f32),
            ))
            .children(crate::probe::here(
                || crate::probe::key(&id, "out-h"),
                "editor-size",
                crate::probe::square(),
                Some(out_h as f32),
            ))
    }
}

/// O palco: a foto girada encaixada, o véu fora do corte, a moldura e as
/// alças; o arraste anda pelo palco inteiro.
fn stage_body(
    id: &ElementId,
    state: &Entity<PhotoEditorState>,
    size: crate::kit::Size<Pixels>,
    cx: &mut App,
) -> AnyElement {
    let theme = *cx.theme();
    let s = state.read(cx);
    let (tw, th) = s.turned();
    let (sw, sh) = (f32::from(size.width), f32::from(size.height));
    let scale = ((sw - INSET * 2.) / tw)
        .min((sh - INSET * 2.) / th)
        .max(0.0001);
    let (bw, bh) = (tw * scale, th * scale);
    let (ox, oy) = ((sw - bw) / 2., (sh - bh) / 2.);
    let crop = s.edit.crop;
    let (cx0, cy0, cw, ch) = (
        crop.x * scale,
        crop.y * scale,
        crop.w * scale,
        crop.h * scale,
    );
    let turns = s.edit.turns % 4;
    let raster = s
        .raster
        .as_ref()
        .filter(|(t, _)| *t == turns)
        .map(|(_, image)| image.clone());
    let free = s.ratio == Ratio::Free;
    let dragging = s.drag.is_some();

    let veil = |x: f32, y: f32, w: f32, h: f32| {
        div()
            .absolute()
            .left(px(x))
            .top(px(y))
            .w(px(w.max(0.)))
            .h(px(h.max(0.)))
            .bg(crate::drawer::backdrop_color())
    };
    let ink = theme.foreground;
    let bar = |x: f32, y: f32, w: f32, h: f32| {
        div()
            .absolute()
            .left(px(x))
            .top(px(y))
            .w(px(w))
            .h(px(h))
            .bg(ink)
    };
    // O desenho de cada alça, dentro da caixa de toque (HIT × HIT centrada
    // no ponto da alça).
    let mid = HIT / 2.;
    let handle_ink = |handle: Handle| -> Vec<crate::kit::Div> {
        let (left, top) = (mid - 1.5, mid - 1.5);
        match handle {
            Handle::NW => vec![bar(left, top, HANDLE, 3.), bar(left, top, 3., HANDLE)],
            Handle::NE => vec![
                bar(mid + 1.5 - HANDLE, top, HANDLE, 3.),
                bar(left, top, 3., HANDLE),
            ],
            Handle::SW => vec![
                bar(left, top, HANDLE, 3.),
                bar(left, mid + 1.5 - HANDLE, 3., HANDLE),
            ],
            Handle::SE => vec![
                bar(mid + 1.5 - HANDLE, top, HANDLE, 3.),
                bar(left, mid + 1.5 - HANDLE, 3., HANDLE),
            ],
            Handle::N | Handle::S => vec![bar(mid - HANDLE / 2., top, HANDLE, 3.)],
            Handle::E | Handle::W => vec![bar(left, mid - HANDLE / 2., 3., HANDLE)],
            Handle::Move => Vec::new(),
        }
    };
    let point = |handle: Handle| -> (f32, f32) {
        let (l, t, r, b) = (cx0, cy0, cx0 + cw, cy0 + ch);
        let (mx, my) = (cx0 + cw / 2., cy0 + ch / 2.);
        match handle {
            Handle::NW => (l, t),
            Handle::NE => (r, t),
            Handle::SW => (l, b),
            Handle::SE => (r, b),
            Handle::N => (mx, t),
            Handle::S => (mx, b),
            Handle::W => (l, my),
            Handle::E => (r, my),
            Handle::Move => (mx, my),
        }
    };
    let cursor = |handle: Handle| match handle {
        Handle::NW | Handle::SE => CursorStyle::ResizeUpLeftDownRight,
        Handle::NE | Handle::SW => CursorStyle::ResizeUpRightDownLeft,
        Handle::N | Handle::S => CursorStyle::ResizeUpDown,
        Handle::E | Handle::W => CursorStyle::ResizeLeftRight,
        Handle::Move => CursorStyle::OpenHand,
    };
    let handles: Vec<Handle> = if free {
        Handle::CORNERS.into_iter().chain(Handle::EDGES).collect()
    } else {
        Handle::CORNERS.to_vec()
    };
    let start = |handle: Handle| {
        let state = state.clone();
        move |event: &crate::kit::MouseDownEvent, window: &mut Window, cx: &mut App| {
            cx.stop_propagation();
            state.update(cx, |s, cx| {
                window.focus(&s.focus, cx);
                s.begin_drag(handle, event.position, scale);
            });
        }
    };
    let image_box = div()
        .absolute()
        .left(px(ox))
        .top(px(oy))
        .w(px(bw))
        .h(px(bh))
        .map(|this| match raster {
            Some(image) => this.child(
                img(ImageSource::Render(image))
                    .absolute()
                    .inset_0()
                    .size_full()
                    .object_fit(ObjectFit::Fill),
            ),
            None => this
                .flex()
                .items_center()
                .justify_center()
                .child(Spinner::new().size(24.)),
        })
        // O véu fora do corte.
        .child(veil(0., 0., bw, cy0))
        .child(veil(0., cy0 + ch, bw, bh - cy0 - ch))
        .child(veil(0., cy0, cx0, ch))
        .child(veil(cx0 + cw, cy0, bw - cx0 - cw, ch))
        // A moldura: arrastar por dentro anda com o corte.
        .child(
            div()
                .id((id.clone(), "crop"))
                .absolute()
                .left(px(cx0))
                .top(px(cy0))
                .w(px(cw))
                .h(px(ch))
                .border_2()
                .border_color(ink)
                .cursor(if dragging {
                    CursorStyle::ClosedHand
                } else {
                    CursorStyle::OpenHand
                })
                .on_mouse_down(MouseButton::Left, start(Handle::Move))
                .children(crate::probe::here_interactive(
                    || crate::probe::key(id, "crop"),
                    "editor-crop",
                    crate::probe::square(),
                    Some(turns as f32),
                )),
        )
        .children(handles.into_iter().map(|handle| {
            let (x, y) = point(handle);
            div()
                .id((
                    id.clone(),
                    SharedString::from(format!("handle-{}", handle.name())),
                ))
                .absolute()
                .left(px(x - mid))
                .top(px(y - mid))
                .size(px(HIT))
                .cursor(cursor(handle))
                .children(handle_ink(handle))
                .on_mouse_down(MouseButton::Left, start(handle))
                .children(crate::probe::here_interactive(
                    || crate::probe::key(id, &format!("handle-{}", handle.name())),
                    "editor-handle",
                    crate::probe::square(),
                    None,
                ))
        }));
    let moved = state.clone();
    let up = state.clone();
    let up_out = state.clone();
    div()
        .id((id.clone(), "stage"))
        .relative()
        .size_full()
        .overflow_hidden()
        .child(image_box)
        .on_mouse_move(move |event, _, cx| {
            if moved.read(cx).drag.is_none() {
                return;
            }
            if event.pressed_button != Some(MouseButton::Left) {
                moved.update(cx, |s, _| s.end_drag());
                return;
            }
            moved.update(cx, |s, cx| {
                s.drag_to(event.position, cx);
                cx.notify();
            });
        })
        .on_mouse_up(MouseButton::Left, move |_, _, cx| {
            up.update(cx, |s, cx| {
                s.end_drag();
                cx.notify();
            });
        })
        .on_mouse_up_out(MouseButton::Left, move |_, _, cx| {
            up_out.update(cx, |s, cx| {
                s.end_drag();
                cx.notify();
            });
        })
        .children(crate::probe::here(
            || crate::probe::key(id, "stage"),
            "editor-stage",
            crate::probe::square(),
            None,
        ))
        .into_any_element()
}
