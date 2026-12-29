//! Mídia nas mensagens do chat — **Não existe no coss ui** (extensão do
//! coss-gpui).
//!
//! O chat do coss só tem texto: a demonstração mostra o botão de anexar do
//! compositor (`PlusIcon`, "Attachments aren't connected in this demo"), sem
//! nenhum balão de mídia. Estas peças põem foto, vídeo, figurinha, áudio,
//! documento e localização numa [`ChatMessage`](crate::ChatMessage), montadas
//! só com componentes portados:
//!
//! | Parte | De onde vem |
//! |---|---|
//! | foto, pôster, mapa, figurinha | `img` com `object-cover`, como a foto do [`crate::Avatar`] (`absolute inset-0 size-full rounded-[inherit] object-cover`) |
//! | carregando | [`crate::Skeleton`] do tamanho da mídia |
//! | não carregou | [`crate::Skeleton`] parado com o ícone [`IconName::Image`] |
//! | botões sobre a mídia (tocar, baixar) | [`crate::Button`] `default` redondo (o `secondary` é translúcido e some sobre a foto) |
//! | duração do vídeo | [`crate::Badge`] `default` (opaco sobre qualquer foto) |
//! | baixando | [`crate::Spinner`] (foto, vídeo, documento) e a barra do [`crate::Progress`] (documento) |
//! | áudio: forma de onda | [`crate::Slider`] controlado com [`Slider::waveform`] (extensão do Slider) |
//! | áudio: tocar, velocidade | [`crate::Button`] `default` redondo e `secondary` `xs` redondo |
//! | documento: tipo | [`crate::Badge`] nas variantes coloridas (`error`, `info`, `success`, `warning`, `secondary`), `size-10 rounded-lg` |
//! | documento: baixar | [`crate::Button`] `outline` redondo com o ícone de download |
//! | lugar no balão | [`ChatMessage::attachment`](crate::ChatMessage::attachment): `p-1`, mídia encostada, texto com o recuo do balão de texto |
//! | cantos | os do balão menos o respiro de 4 px ([`crate::AttachmentInset`]); sem balão, [`bubble_corners`] |
//! | textos | `text-sm font-medium` e `text-xs text-muted-foreground`, os do [`crate::ChatMessageInfo`] |
//! | foco pelo Tab | [`crate::style::focus_visible_ring`] (o anel do Button) |
//!
//! **Altura final antes de carregar.** Numa lista virtual
//! ([`crate::ChatHistory`]) uma linha que muda de altura depois de medida
//! empurra a conversa. Toda mídia recebe as dimensões originais (o WhatsApp
//! manda largura e altura com a mensagem) e ocupa desde o primeiro quadro o
//! tamanho de [`media_size`]: a imagem só preenche uma caixa que já existe.
//!
//! A mídia não toca nem abre nada: `on_click`/`on_play` avisam a aplicação,
//! que tem o visualizador e o player.

use std::rc::Rc;
use std::time::Duration;

use crate::avatar::image_id;
use crate::badge::{Badge, BadgeVariant};
use crate::button::{Button, ButtonSize, ButtonVariant};
use crate::chat::{ATTACHMENT_INSET, AttachmentInset, BUBBLE_RADIUS, ChatSide, bubble_corners};
#[allow(unused_imports)]
use crate::engine::prelude::*;
use crate::icon::{Icon, IconName};
use crate::kit::{
    AnyElement, App, ClickEvent, Corners, ElementId, FocusHandle, FontWeight, Global, ImageSource,
    InteractiveElement as _, IntoElement, ObjectFit, ParentElement, Pixels, RenderOnce, Role,
    SharedString, Size, StatefulInteractiveElement as _, Styled, StyledImage as _, Window, div,
    img, prelude::FluentBuilder as _, px, size,
};
use crate::progress::Progress;
use crate::skeleton::Skeleton;
use crate::slider::Slider;
use crate::spinner::Spinner;
use crate::theme::{ActiveTheme, radius};

/// Largura máxima de uma foto ou vídeo (o balão é `max-w-[83%]` da linha;
/// numa coluna de conversa de 360 px sobram ~290).
pub const MEDIA_MAX_WIDTH: f32 = 280.;
/// Altura máxima (fotos em pé não passam de uma tela pequena).
pub const MEDIA_MAX_HEIGHT: f32 = 320.;
/// Menor lado (panoramas e tiras finas são cortados, não encolhidos).
pub const MEDIA_MIN_SIDE: f32 = 120.;
/// Lado da figurinha (512 × 512 no WhatsApp, mostrada a 160).
pub const STICKER_SIZE: f32 = 160.;
/// O mapa da localização.
pub const LOCATION_SIZE: (f32, f32) = (MEDIA_MAX_WIDTH, 140.);

/// O tamanho em que uma mídia de `width` × `height` aparece: cabe em
/// [`MEDIA_MAX_WIDTH`] × [`MEDIA_MAX_HEIGHT`] mantendo a proporção, com cada
/// lado de pelo menos [`MEDIA_MIN_SIDE`] (o excesso é cortado pelo
/// `object-cover`), em pixels inteiros. Dimensões desconhecidas (0) viram um
/// quadrado. É o mesmo antes e depois de a imagem carregar.
pub fn media_size(width: u32, height: u32) -> Size<Pixels> {
    fit(
        width,
        height,
        MEDIA_MAX_WIDTH,
        MEDIA_MAX_HEIGHT,
        MEDIA_MIN_SIDE,
    )
}

fn fit(width: u32, height: u32, max_w: f32, max_h: f32, min: f32) -> Size<Pixels> {
    if width == 0 || height == 0 {
        let side = max_w.min(max_h);
        return size(px(side), px(side));
    }
    let (w, h) = (width as f32, height as f32);
    let scale = (max_w / w).min(max_h / h);
    let (w, h) = (w * scale, h * scale);
    size(
        px(w.clamp(min.min(max_w), max_w).round()),
        px(h.clamp(min.min(max_h), max_h).round()),
    )
}

/// O maior lado de uma imagem de tela cheia: também o teto de
/// [`media_pixels`] nas proporções extremas.
const MEDIA_MAX_PIXELS: f32 = 2048.;

/// Os pixels que uma imagem de `width` × `height` precisa para aparecer
/// nítida na caixa dela ([`media_size`]) com a tela em `scale`: a caixa
/// inteira coberta (o corte do `object-cover` incluído) e, com até 25% de
/// folga, uma peça de álbum da largura toda. Nunca aumenta a imagem.
pub fn media_pixels(width: u32, height: u32, scale: f32) -> (u32, u32) {
    if width == 0 || height == 0 {
        return (width, height);
    }
    let (w, h) = (width as f32, height as f32);
    let shown = media_size(width, height);
    let cover = (f32::from(shown.width) * scale / w).max(f32::from(shown.height) * scale / h);
    let row = MEDIA_MAX_WIDTH * scale / w;
    let factor = cover
        .max(row.min(cover * 1.25))
        .min(MEDIA_MAX_PIXELS / w.max(h))
        .min(1.);
    let side = |value: f32| ((value * factor).ceil() as u32).max(1);
    (side(w).min(width), side(h).min(height))
}

/// Duração como o WhatsApp mostra: `0:07`, `12:30`, `1:02:03`.
pub fn format_duration(duration: Duration) -> SharedString {
    let total = duration.as_secs();
    let (h, m, s) = (total / 3600, total / 60 % 60, total % 60);
    if h > 0 {
        format!("{h}:{m:02}:{s:02}").into()
    } else {
        format!("{m}:{s:02}").into()
    }
}

/// Os cantos de uma mídia: sem balão, os do balão da mensagem (a mídia faz
/// o papel dele); dentro do balão, os dele menos o respiro (concêntricos).
#[derive(Clone, Copy, Debug)]
pub enum MediaCorners {
    /// No [`ChatMessage::attachment`](crate::ChatMessage::attachment): os
    /// cantos do balão menos os 4 px do respiro, lidos do balão em volta
    /// (fora de um, `rounded-2xl` menos 4 px).
    InBubble,
    /// A mensagem é só a mídia (`ChatMessage::bubble(false)`): a mídia tem a
    /// forma do balão, com o canto de cima menor quando abre um grupo.
    Bare { side: ChatSide, grouped: bool },
    /// Cantos dados (cada peça de um [`crate::ChatAlbum`]: arredondada só
    /// onde toca a borda do balão).
    Custom(Corners<Pixels>),
}

impl MediaCorners {
    pub(crate) fn resolve(self) -> Corners<Pixels> {
        match self {
            Self::InBubble => crate::context::current::<AttachmentInset>()
                .map(|inset| inset.corners)
                .unwrap_or_else(|| Corners::all(px(BUBBLE_RADIUS - ATTACHMENT_INSET))),
            Self::Bare { side, grouped } => bubble_corners(side.align(), grouped),
            Self::Custom(corners) => corners,
        }
    }
}

type OnClick = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;
type OnLink = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// Estado de download de uma mídia que ainda não está no aparelho.
#[derive(Clone, Debug, PartialEq)]
pub enum MediaDownload {
    /// Já está aqui (padrão).
    Ready,
    /// Falta baixar: mostra a miniatura e o botão com o tamanho.
    Pending { size: SharedString },
    /// Baixando.
    Downloading,
}

/// A caixa de uma mídia com imagem: tamanho fixo, cantos, imagem por cima
/// de um Skeleton, foco e clique. Base de [`ChatImage`], [`ChatVideo`],
/// [`ChatSticker`] e [`ChatLocation`].
struct MediaFrame {
    id: ElementId,
    size: Size<Pixels>,
    corners: Corners<Pixels>,
    /// `None`: a mídia ainda não está no aparelho (só a miniatura, ou o
    /// fundo parado do Skeleton).
    image: Option<ImageSource>,
    thumbnail: Option<ImageSource>,
    fit: ObjectFit,
    label: SharedString,
    on_click: Option<OnClick>,
    /// A caixa inteira recebe o foco do teclado com `on_click`; não quando
    /// um botão dentro dela já faz o mesmo (o tocar do vídeo).
    tab_stop: bool,
    overlay: Vec<AnyElement>,
    /// A figurinha não tem fundo enquanto carrega.
    skeleton: bool,
}

impl MediaFrame {
    fn render(self, window: &mut Window, cx: &mut App) -> AnyElement {
        let theme = *cx.theme();
        let corners = self.corners;
        let rounded = move |this: crate::kit::Div| {
            this.rounded_tl(corners.top_left)
                .rounded_tr(corners.top_right)
                .rounded_bl(corners.bottom_left)
                .rounded_br(corners.bottom_right)
        };
        let skeleton = self.skeleton;
        let thumbnail = self.thumbnail.clone();
        // Enquanto carrega: a miniatura (o `jpegThumbnail` do WhatsApp,
        // ampliada) ou o Skeleton.
        let loading = move || {
            let base = div().absolute().inset_0();
            match &thumbnail {
                Some(thumb) => rounded(base)
                    .child(
                        img(thumb.clone())
                            .id(image_id(thumb))
                            .size_full()
                            .rounded_tl(corners.top_left)
                            .rounded_tr(corners.top_right)
                            .rounded_bl(corners.bottom_left)
                            .rounded_br(corners.bottom_right)
                            .object_fit(ObjectFit::Cover),
                    )
                    .into_any_element(),
                None if skeleton => base
                    .child(
                        Skeleton::new()
                            .size_full()
                            .rounded_tl(corners.top_left)
                            .rounded_tr(corners.top_right)
                            .rounded_bl(corners.bottom_left)
                            .rounded_br(corners.bottom_right),
                    )
                    .into_any_element(),
                None => base.into_any_element(),
            }
        };
        let muted = theme.muted_foreground;
        let failed = move || {
            div()
                .absolute()
                .inset_0()
                .child(
                    Skeleton::new()
                        .animate(false)
                        .size_full()
                        .rounded_tl(corners.top_left)
                        .rounded_tr(corners.top_right)
                        .rounded_bl(corners.bottom_left)
                        .rounded_br(corners.bottom_right)
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(Icon::new(IconName::Image).size(24.).color(muted)),
                )
                .into_any_element()
        };
        let focus: Option<FocusHandle> = self.on_click.as_ref().map(|_| {
            window
                .use_keyed_state((self.id.clone(), "focus"), cx, |_, cx| cx.focus_handle())
                .read(cx)
                .clone()
        });
        let image = self.image;
        let probe = if self.on_click.is_some() {
            crate::probe::here_interactive(
                || crate::probe::key(&self.id, "media"),
                "media",
                corners,
                None,
            )
        } else {
            crate::probe::here(
                || crate::probe::key(&self.id, "media"),
                "media",
                corners,
                None,
            )
        };
        rounded(div())
            .id(self.id)
            .relative()
            .flex_shrink_0()
            // A largura de `media_size` cabe no balão de uma conversa larga;
            // numa coluna estreita ela encolhe até o balão
            // (`max-w-[83%]`) e a altura acompanha pela proporção. A altura
            // sai do layout, não da imagem: fica a mesma antes e depois de
            // carregar.
            .w(self.size.width)
            .max_w_full()
            .aspect_ratio(f32::from(self.size.width) / f32::from(self.size.height).max(1.))
            .overflow_hidden()
            .aria_label(self.label)
            .map(|this| match &image {
                Some(image) => this.child(
                    img(image.clone())
                        .id(image_id(image))
                        .absolute()
                        .inset_0()
                        .size_full()
                        .rounded_tl(corners.top_left)
                        .rounded_tr(corners.top_right)
                        .rounded_bl(corners.bottom_left)
                        .rounded_br(corners.bottom_right)
                        .object_fit(self.fit)
                        .loading_delay(Duration::ZERO)
                        .with_loading(loading)
                        .with_fallback(failed),
                ),
                // Ainda não baixada e sem miniatura: o fundo parado do
                // Skeleton (nada carregando de verdade).
                None => this.child(
                    div().absolute().inset_0().child(
                        Skeleton::new()
                            .animate(false)
                            .size_full()
                            .rounded_tl(corners.top_left)
                            .rounded_tr(corners.top_right)
                            .rounded_bl(corners.bottom_left)
                            .rounded_br(corners.bottom_right),
                    ),
                ),
            })
            .children(self.overlay)
            .children(probe)
            .when_some(self.on_click.zip(focus), |this, (on_click, focus)| {
                crate::style::focus_visible_ring(
                    this.role(Role::Button)
                        .track_focus(&focus.tab_stop(self.tab_stop))
                        .cursor_pointer()
                        .on_click(move |event, window, cx| on_click(event, window, cx)),
                    &theme,
                )
            })
            .into_any_element()
    }
}

/// O botão redondo no meio da mídia (tocar, baixar).
fn center_button(
    id: ElementId,
    icon: IconName,
    label: SharedString,
    on_click: Option<OnClick>,
) -> AnyElement {
    div()
        .absolute()
        .inset_0()
        .flex()
        .items_center()
        .justify_center()
        .child(
            Button::new(id)
                .variant(ButtonVariant::Default)
                .size(ButtonSize::IconLg)
                .radius(f32::INFINITY)
                .icon(icon)
                .accessibility_label(label)
                .when_some(on_click, |this, handler| {
                    this.on_click(move |event, window, cx| handler(event, window, cx))
                }),
        )
        .into_any_element()
}

/// O estado de download por cima da mídia: botão com o tamanho, ou o
/// Spinner. `Ready` não mostra nada.
fn download_overlay(
    id: &ElementId,
    download: &MediaDownload,
    on_download: Option<OnClick>,
) -> Option<AnyElement> {
    let center = || {
        div()
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
    };
    match download {
        MediaDownload::Ready => None,
        MediaDownload::Downloading => Some(
            center()
                .child(crate::probe::wrap(
                    Spinner::new().size(16.),
                    || crate::probe::key(id, "download"),
                    "download",
                    Some(1.),
                    false,
                ))
                .into_any_element(),
        ),
        MediaDownload::Pending { size } => Some(
            center()
                .child(crate::probe::wrap(
                    Button::new((id.clone(), "download"))
                        .variant(ButtonVariant::Default)
                        .size(ButtonSize::Sm)
                        .radius(f32::INFINITY)
                        .icon(IconName::Download)
                        .label(size.clone())
                        .when_some(on_download, |this, handler| {
                            this.on_click(move |event, window, cx| handler(event, window, cx))
                        }),
                    || crate::probe::key(id, "download"),
                    "download",
                    Some(0.),
                    true,
                ))
                .into_any_element(),
        ),
    }
}

/// Foto numa mensagem.
///
/// ```ignore
/// ChatMessage::new(id, side).bubble(false).child(
///     ChatImage::new(("photo", id), photo, 1600, 1200)
///         .corners(MediaCorners::Bare { side, grouped })
///         .on_click(open_viewer),
/// )
/// ```
#[derive(IntoElement)]
pub struct ChatImage {
    id: ElementId,
    image: ImageSource,
    width: u32,
    height: u32,
    thumbnail: Option<ImageSource>,
    corners: MediaCorners,
    frame: Option<Size<Pixels>>,
    label: SharedString,
    download: MediaDownload,
    on_download: Option<OnClick>,
    on_click: Option<OnClick>,
}

impl ChatImage {
    /// `width` × `height`: as dimensões originais da foto (definem o
    /// tamanho antes de carregar).
    pub fn new(
        id: impl Into<ElementId>,
        image: impl Into<ImageSource>,
        width: u32,
        height: u32,
    ) -> Self {
        Self {
            id: id.into(),
            image: image.into(),
            width,
            height,
            thumbnail: None,
            corners: MediaCorners::InBubble,
            frame: None,
            label: "Photo".into(),
            download: MediaDownload::Ready,
            on_download: None,
            on_click: None,
        }
    }

    /// Miniatura mostrada enquanto a foto carrega (ou antes de baixar).
    pub fn thumbnail(mut self, thumbnail: impl Into<ImageSource>) -> Self {
        self.thumbnail = Some(thumbnail.into());
        self
    }

    pub fn corners(mut self, corners: MediaCorners) -> Self {
        self.corners = corners;
        self
    }

    /// A caixa com tamanho dado em vez de [`media_size`] (uma peça de
    /// [`crate::ChatAlbum`]); a foto a cobre (`object-cover`).
    pub fn frame(mut self, size: Size<Pixels>) -> Self {
        self.frame = Some(size);
        self
    }

    /// Nome acessível (padrão "Photo").
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    pub fn download(mut self, download: MediaDownload) -> Self {
        self.download = download;
        self
    }

    pub fn on_download(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_download = Some(Rc::new(handler));
        self
    }

    /// Abrir a foto (o visualizador é da aplicação).
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for ChatImage {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let ready = self.download == MediaDownload::Ready;
        // Sem a foto no aparelho, só a miniatura (ou nada: o arquivo ainda
        // não existe; mostrar a foto inteira antes de baixar mentiria).
        let image = if ready {
            Some(self.image)
        } else {
            self.thumbnail.clone()
        };
        let overlay = download_overlay(&self.id, &self.download, self.on_download);
        MediaFrame {
            id: self.id,
            size: self
                .frame
                .unwrap_or_else(|| media_size(self.width, self.height)),
            corners: self.corners.resolve(),
            image,
            thumbnail: self.thumbnail,
            fit: ObjectFit::Cover,
            label: self.label,
            on_click: self.on_click.filter(|_| ready),
            tab_stop: true,
            overlay: overlay.into_iter().collect(),
            skeleton: true,
        }
        .render(window, cx)
    }
}

/// Vídeo numa mensagem: o pôster (primeiro quadro), o botão de tocar e a
/// duração. Tocar é da aplicação (`on_play`).
#[derive(IntoElement)]
pub struct ChatVideo {
    id: ElementId,
    poster: ImageSource,
    width: u32,
    height: u32,
    duration: Duration,
    corners: MediaCorners,
    frame: Option<Size<Pixels>>,
    label: SharedString,
    download: MediaDownload,
    on_download: Option<OnClick>,
    on_play: Option<OnClick>,
}

impl ChatVideo {
    pub fn new(
        id: impl Into<ElementId>,
        poster: impl Into<ImageSource>,
        width: u32,
        height: u32,
        duration: Duration,
    ) -> Self {
        Self {
            id: id.into(),
            poster: poster.into(),
            width,
            height,
            duration,
            corners: MediaCorners::InBubble,
            frame: None,
            label: "Play video".into(),
            download: MediaDownload::Ready,
            on_download: None,
            on_play: None,
        }
    }

    pub fn corners(mut self, corners: MediaCorners) -> Self {
        self.corners = corners;
        self
    }

    /// A caixa com tamanho dado em vez de [`media_size`] (uma peça de
    /// [`crate::ChatAlbum`]); o pôster a cobre.
    pub fn frame(mut self, size: Size<Pixels>) -> Self {
        self.frame = Some(size);
        self
    }

    /// Nome acessível do botão de tocar (padrão "Play video").
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    pub fn download(mut self, download: MediaDownload) -> Self {
        self.download = download;
        self
    }

    pub fn on_download(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_download = Some(Rc::new(handler));
        self
    }

    pub fn on_play(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_play = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for ChatVideo {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let ready = self.download == MediaDownload::Ready;
        let mut overlay = Vec::new();
        match download_overlay(&self.id, &self.download, self.on_download) {
            Some(download) => overlay.push(download),
            // Sem `on_play`, nada de botão de tocar: um botão que não faz nada
            // é defeito (o selo com o ícone de vídeo e a duração continua).
            None => {
                if let Some(on_play) = self.on_play.clone().filter(|_| ready) {
                    overlay.push(center_button(
                        (self.id.clone(), "play").into(),
                        IconName::Play,
                        self.label.clone(),
                        Some(on_play),
                    ))
                }
            }
        }
        overlay.push(
            div()
                .absolute()
                .left(px(8.))
                .bottom(px(8.))
                .child(
                    Badge::new((self.id.clone(), "duration"))
                        .variant(BadgeVariant::Default)
                        .icon(IconName::Video)
                        .label(format_duration(self.duration)),
                )
                .into_any_element(),
        );
        MediaFrame {
            id: self.id,
            size: self
                .frame
                .unwrap_or_else(|| media_size(self.width, self.height)),
            corners: self.corners.resolve(),
            image: Some(self.poster),
            thumbnail: None,
            fit: ObjectFit::Cover,
            label: self.label,
            on_click: self.on_play.filter(|_| ready),
            tab_stop: false,
            overlay,
            skeleton: true,
        }
        .render(window, cx)
    }
}

/// Figurinha: a imagem sem balão e sem fundo, num quadrado de
/// [`STICKER_SIZE`] (`object-contain`). Use com `ChatMessage::bubble(false)`.
#[derive(IntoElement)]
pub struct ChatSticker {
    id: ElementId,
    image: ImageSource,
    label: SharedString,
    on_click: Option<OnClick>,
}

impl ChatSticker {
    pub fn new(id: impl Into<ElementId>, image: impl Into<ImageSource>) -> Self {
        Self {
            id: id.into(),
            image: image.into(),
            label: "Sticker".into(),
            on_click: None,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for ChatSticker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        MediaFrame {
            id: self.id,
            size: size(px(STICKER_SIZE), px(STICKER_SIZE)),
            corners: Corners::all(px(radius::SM)),
            image: Some(self.image),
            thumbnail: None,
            fit: ObjectFit::Contain,
            label: self.label,
            on_click: self.on_click,
            tab_stop: true,
            overlay: Vec::new(),
            // A figurinha não tem fundo: nem o Skeleton enquanto carrega.
            skeleton: false,
        }
        .render(window, cx)
    }
}

/// Localização: o mapa (a imagem vem da aplicação) encostado no balão e,
/// embaixo, o nome e o endereço com o recuo do texto. Vai no
/// [`ChatMessage::attachment`](crate::ChatMessage::attachment).
#[derive(IntoElement)]
pub struct ChatLocation {
    id: ElementId,
    map: ImageSource,
    title: Option<SharedString>,
    address: Option<SharedString>,
    label: SharedString,
    on_click: Option<OnClick>,
}

impl ChatLocation {
    pub fn new(id: impl Into<ElementId>, map: impl Into<ImageSource>) -> Self {
        Self {
            id: id.into(),
            map: map.into(),
            title: None,
            address: None,
            label: "Location".into(),
            on_click: None,
        }
    }

    /// O nome do lugar (`text-sm font-medium`).
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// O endereço (`text-xs text-muted-foreground`).
    pub fn address(mut self, address: impl Into<SharedString>) -> Self {
        self.address = Some(address.into());
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// Abrir no mapa.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for ChatLocation {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        // O alfinete: um Badge `destructive` redondo (vermelho opaco, legível
        // sobre qualquer mapa, claro ou escuro, nos dois temas).
        let pin = div()
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .child(
                Badge::new((self.id.clone(), "pin"))
                    .variant(BadgeVariant::Destructive)
                    .icon(IconName::Pin)
                    .w(px(24.)) // gpui: o alfinete (size-6)
                    .h(px(24.))
                    .rounded_full(),
            )
            .into_any_element();
        let text_id = (self.id.clone(), "place");
        let text_click = self.on_click.clone();
        let map = MediaFrame {
            id: self.id,
            size: size(px(LOCATION_SIZE.0), px(LOCATION_SIZE.1)),
            corners: MediaCorners::InBubble.resolve(),
            image: Some(self.map),
            thumbnail: None,
            fit: ObjectFit::Cover,
            label: self.label,
            on_click: self.on_click,
            tab_stop: true,
            overlay: vec![pin],
            skeleton: true,
        }
        .render(window, cx);
        div()
            .flex()
            .flex_col()
            .gap(px(ATTACHMENT_INSET))
            .w(px(LOCATION_SIZE.0))
            // Encolhe até o balão (`max-w-[83%]`) numa coluna estreita.
            .max_w_full()
            .child(map)
            .when(self.title.is_some() || self.address.is_some(), |this| {
                this.child(
                    text_block()
                        // O nome e o endereço abrem o mesmo que o mapa (o
                        // cartão inteiro é o lugar); o teclado fica no mapa.
                        .id(text_id)
                        .when_some(text_click, |this, handler| {
                            this.cursor_pointer()
                                .on_click(move |event, window, cx| handler(event, window, cx))
                        })
                        .when_some(self.title, |this, title| {
                            this.child(
                                div()
                                    .truncate()
                                    .text_size(px(14.)) // text-sm
                                    .line_height(px(20.))
                                    .font_weight(FontWeight::MEDIUM) // font-medium
                                    .child(title),
                            )
                        })
                        .when_some(self.address, |this, address| {
                            this.child(
                                div()
                                    .truncate()
                                    .text_size(px(12.)) // text-xs
                                    .line_height(px(16.))
                                    .text_color(theme.muted_foreground) // text-muted-foreground
                                    .child(address),
                            )
                        }),
                )
            })
    }
}

/// O texto embaixo de uma mídia encostada: o recuo que põe o texto onde ele
/// estaria num balão de texto (`px-2.5 pb-1.5` + os 4 px do balão = `px-3.5
/// py-2.5`).
fn text_block() -> crate::kit::Div {
    div()
        .flex()
        .flex_col()
        .min_w_0()
        .px(px(10.)) // px-2.5
        .pb(px(6.)) // pb-1.5
}

/// A miniatura da prévia de link: a largura do cartão e metade dela de
/// altura (o `og:image` 1,91:1 cortado pelo `object-cover`, como o mapa da
/// localização).
pub const LINK_PREVIEW_IMAGE: (f32, f32) = (MEDIA_MAX_WIDTH, 140.);

/// Prévia de link: a miniatura (opcional, a imagem vem da aplicação)
/// encostada no balão e, embaixo, o título, a descrição e o domínio com o
/// recuo do texto. A mesma composição da [`ChatLocation`] (o cartão inteiro
/// abre o link). Vai no [`ChatMessage::attachment`](crate::ChatMessage::attachment),
/// acima do texto da mensagem. Sem miniatura, o texto ganha em cima o mesmo
/// respiro de baixo (`pt-1.5`): com o `p-1` do anexo, fica onde estaria num
/// balão de texto (`py-2.5`).
///
/// | Parte | De onde vem |
/// |---|---|
/// | miniatura | a moldura de mídia da [`ChatLocation`] (`object-cover`, cantos do balão, Skeleton enquanto carrega) |
/// | título | `text-sm font-medium`, até 2 linhas (o nome do [`ChatLocation`]) |
/// | descrição | `text-xs text-muted-foreground`, até 2 linhas (o endereço do [`ChatLocation`]) |
/// | domínio | `text-xs text-muted-foreground`, uma linha |
#[derive(IntoElement)]
pub struct ChatLinkPreview {
    id: ElementId,
    url: SharedString,
    title: Option<SharedString>,
    description: Option<SharedString>,
    domain: Option<SharedString>,
    thumbnail: Option<ImageSource>,
    on_click: Option<OnLink>,
}

/// O domínio de uma URL (`https://www.coss.com/ui` → `coss.com`), o que o
/// cartão mostra quando a aplicação não dá outro.
pub fn link_domain(url: &str) -> SharedString {
    // O host pelo analisador do WHATWG (o do navegador): `\\` separa o
    // caminho, `usuário@` some, IPv6 fica entre colchetes e um domínio
    // internacional sai em ASCII (punycode), sem letras que imitam outras.
    // Sem URL válida, nada.
    let Some(host) = url::Url::parse(url.trim())
        .ok()
        .and_then(|u| u.host_str().map(str::to_lowercase))
    else {
        return SharedString::default();
    };
    let host = host
        .strip_prefix("www.")
        .map(str::to_string)
        .unwrap_or(host);
    host.into()
}

impl ChatLinkPreview {
    pub fn new(id: impl Into<ElementId>, url: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            url: url.into(),
            title: None,
            description: None,
            domain: None,
            thumbnail: None,
            on_click: None,
        }
    }

    /// O título da página (`og:title`).
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// A descrição (`og:description`).
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// O domínio mostrado (padrão: o da URL, sem `www.`).
    pub fn domain(mut self, domain: impl Into<SharedString>) -> Self {
        self.domain = Some(domain.into());
        self
    }

    /// A miniatura (`og:image`), cortada em [`LINK_PREVIEW_IMAGE`].
    pub fn thumbnail(mut self, image: impl Into<ImageSource>) -> Self {
        self.thumbnail = Some(image.into());
        self
    }

    /// Abrir o link (o cliente abre, por exemplo com `cx.open_url`).
    pub fn on_click(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for ChatLinkPreview {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let url = self.url.clone();
        let click: Option<OnClick> = self.on_click.map(|handler| {
            let url = url.clone();
            Rc::new(move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                handler(&url, window, cx)
            }) as OnClick
        });
        let domain = self.domain.unwrap_or_else(|| link_domain(&self.url));
        let has_image = self.thumbnail.is_some();
        let image = self.thumbnail.map(|thumbnail| {
            MediaFrame {
                id: self.id.clone(),
                size: size(px(LINK_PREVIEW_IMAGE.0), px(LINK_PREVIEW_IMAGE.1)),
                corners: MediaCorners::InBubble.resolve(),
                image: Some(thumbnail),
                thumbnail: None,
                fit: ObjectFit::Cover,
                label: self.title.clone().unwrap_or_else(|| domain.clone()),
                on_click: click.clone(),
                tab_stop: true,
                overlay: Vec::new(),
                skeleton: true,
            }
            .render(window, cx)
        });
        let text_id = (self.id.clone(), "link");
        let probe = if click.is_some() {
            crate::probe::here_interactive(
                || crate::probe::key(&self.id, "link-preview"),
                "link-preview",
                crate::probe::square(),
                None,
            )
        } else {
            crate::probe::here(
                || crate::probe::key(&self.id, "link-preview"),
                "link-preview",
                crate::probe::square(),
                None,
            )
        };
        div()
            .flex()
            .flex_col()
            .gap(px(ATTACHMENT_INSET))
            .w(px(CARD_WIDTH))
            // Encolhe até o balão (`max-w-[83%]`) numa coluna estreita.
            .max_w_full()
            .children(image)
            .child(
                text_block()
                    .id(text_id)
                    .relative()
                    .when(!has_image, |this| this.pt(px(6.))) // pt-1.5
                    .when_some(click, |this, handler| {
                        this.cursor_pointer()
                            .on_click(move |event, window, cx| handler(event, window, cx))
                    })
                    .when_some(self.title, |this, title| {
                        this.child(
                            div()
                                .line_clamp(2)
                                .text_size(px(14.)) // text-sm
                                .line_height(px(20.))
                                .font_weight(FontWeight::MEDIUM) // font-medium
                                .child(title),
                        )
                    })
                    .when_some(self.description, |this, description| {
                        this.child(
                            div()
                                .line_clamp(2)
                                .text_size(px(12.)) // text-xs
                                .line_height(px(16.))
                                .text_color(theme.muted_foreground) // text-muted-foreground
                                .child(description),
                        )
                    })
                    // Sem URL válida, sem linha de domínio.
                    .when(!domain.is_empty(), |this| {
                        this.child(
                            div()
                                .truncate()
                                .text_size(px(12.)) // text-xs
                                .line_height(px(16.))
                                .text_color(theme.muted_foreground)
                                .child(domain),
                        )
                    })
                    .children(probe),
            )
    }
}

/// Largura do áudio e do documento: a mesma da foto mais larga, para todos
/// os anexos terem o mesmo balão.
pub const CARD_WIDTH: f32 = MEDIA_MAX_WIDTH;

/// As velocidades do áudio, na ordem do botão (a primeira é a inicial).
pub const VOICE_SPEEDS: [f32; 3] = [1., 1.5, 2.];

/// A velocidade seguinte do botão: 1× → 1,5× → 2× → 1×.
pub fn next_voice_speed(speed: f32) -> f32 {
    VOICE_SPEEDS
        .iter()
        .copied()
        .find(|next| *next > speed + 0.01)
        .unwrap_or(VOICE_SPEEDS[0])
}

type OnSeek = Rc<dyn Fn(Duration, &mut Window, &mut App)>;
type OnSpeed = Rc<dyn Fn(f32, &mut Window, &mut App)>;

/// Mensagem de voz, como nos apps de mensagem: tocar/pausar, a forma de onda
/// que se preenche enquanto toca (clicar ou arrastar nela leva a outro
/// ponto; setas, Home e End pelo teclado), o tempo e a velocidade (1× →
/// 1,5× → 2×). A forma de onda é o [`Slider`] portado com
/// [`Slider::waveform`]. O áudio é da aplicação: ela guarda posição, estado
/// e velocidade e é avisada por `on_toggle`, `on_seek` e `on_speed`. Altura
/// fixa (nada muda de tamanho ao tocar). Vai no
/// [`ChatMessage::attachment`](crate::ChatMessage::attachment).
#[derive(IntoElement)]
pub struct ChatVoice {
    id: ElementId,
    duration: Duration,
    position: Duration,
    playing: bool,
    speed: f32,
    waveform: Rc<[u8]>,
    label: SharedString,
    on_toggle: Option<OnClick>,
    on_seek: Option<OnSeek>,
    on_speed: Option<OnSpeed>,
}

impl ChatVoice {
    pub fn new(id: impl Into<ElementId>, duration: Duration) -> Self {
        Self {
            id: id.into(),
            duration,
            position: Duration::ZERO,
            playing: false,
            speed: VOICE_SPEEDS[0],
            waveform: Rc::from([]),
            label: "Voice message".into(),
            on_toggle: None,
            on_seek: None,
            on_speed: None,
        }
    }

    /// Os volumes do áudio (o WhatsApp manda 64 bytes, de 0 a 100); qualquer
    /// quantidade e escala servem. Sem eles, as barras ficam baixas e iguais.
    pub fn waveform(mut self, samples: impl Into<Rc<[u8]>>) -> Self {
        self.waveform = samples.into();
        self
    }

    /// Onde a reprodução está. Parado no começo, o tempo mostrado é a
    /// duração; depois, o decorrido.
    pub fn position(mut self, position: Duration) -> Self {
        self.position = position.min(self.duration);
        self
    }

    pub fn playing(mut self, playing: bool) -> Self {
        self.playing = playing;
        self
    }

    /// Velocidade mostrada no botão (`1×`, `1.5×`, `2×`).
    pub fn speed(mut self, speed: f32) -> Self {
        self.speed = speed;
        self
    }

    /// Nome acessível da forma de onda (padrão "Voice message").
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    pub fn on_toggle(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_toggle = Some(Rc::new(handler));
        self
    }

    /// A pessoa clicou, arrastou ou usou o teclado na forma de onda.
    pub fn on_seek(mut self, handler: impl Fn(Duration, &mut Window, &mut App) + 'static) -> Self {
        self.on_seek = Some(Rc::new(handler));
        self
    }

    /// O botão de velocidade, com a velocidade seguinte
    /// ([`next_voice_speed`]).
    pub fn on_speed(mut self, handler: impl Fn(f32, &mut Window, &mut App) + 'static) -> Self {
        self.on_speed = Some(Rc::new(handler));
        self
    }
}

/// `1×`, `1.5×`, `2×`.
fn speed_label(speed: f32, decimal: char) -> SharedString {
    if (speed - speed.round()).abs() < 0.01 {
        format!("{}×", speed.round() as u32).into()
    } else {
        format!("{speed:.1}×")
            .replace('.', &decimal.to_string())
            .into()
    }
}

/// Os textos fixos dos anexos (nomes acessíveis, "páginas", a vírgula da
/// velocidade). **Não existe no coss ui** (os anexos são extensão): o padrão
/// é em inglês, como a demonstração do coss; o app troca todos de uma vez
/// com `cx.set_global(ChatMediaText { .. })`. Onde houver `{}`, entra o
/// nome do arquivo, o número de páginas ou a velocidade.
///
/// Os nomes de cada mídia (foto, vídeo, figurinha, localização, áudio) e o
/// tamanho no botão de baixar vêm de quem monta a mensagem (`label`,
/// [`MediaDownload::Pending`]).
#[derive(Clone, Debug)]
pub struct ChatMediaText {
    pub play: SharedString,
    pub pause: SharedString,
    /// "Playback speed {}".
    pub playback_speed: SharedString,
    /// Separador decimal da velocidade ("1.5×" ou "1,5×").
    pub decimal_separator: char,
    /// "Download {}".
    pub download: SharedString,
    /// "Downloading {}".
    pub downloading: SharedString,
    pub download_progress: SharedString,
    /// "Preview of {}".
    pub preview_of: SharedString,
    /// Uma página.
    pub page: SharedString,
    /// "{} pages".
    pub pages: SharedString,
    /// O quadrado de um arquivo sem extensão.
    pub file: SharedString,
}

impl Default for ChatMediaText {
    fn default() -> Self {
        Self {
            play: "Play".into(),
            pause: "Pause".into(),
            playback_speed: "Playback speed {}".into(),
            decimal_separator: '.',
            download: "Download {}".into(),
            downloading: "Downloading {}".into(),
            download_progress: "Download progress".into(),
            preview_of: "Preview of {}".into(),
            page: "1 page".into(),
            pages: "{} pages".into(),
            file: "FILE".into(),
        }
    }
}

impl Global for ChatMediaText {}

impl ChatMediaText {
    /// Os textos em uso (os do app, ou o padrão).
    pub fn current(cx: &App) -> Self {
        cx.try_global::<Self>().cloned().unwrap_or_default()
    }
}

/// `template` com o primeiro `{}` trocado por `value`.
fn fill(template: &SharedString, value: impl std::fmt::Display) -> SharedString {
    template.replacen("{}", &value.to_string(), 1).into()
}

/// O lado da frente de uma linha de arquivo (o play do áudio, o quadrado do
/// tipo do documento) e do lugar de trás (velocidade, baixar): `size-10`.
pub const ROW_SIDE: f32 = 40.;
/// O espaço entre frente, corpo e lugar de trás (`gap-3`).
pub const ROW_GAP: f32 = 12.;
/// O raio de dentro do balão: `rounded-2xl` menos o respiro (concêntrico).
pub const INNER_RADIUS: f32 = BUBBLE_RADIUS - ATTACHMENT_INSET;

/// Os cantos da frente de uma linha de arquivo: concêntricos com o balão
/// onde ela encosta nele (esquerda e embaixo; em cima só sem nada acima) e
/// [`INNER_RADIUS`] nos de dentro.
fn lead_corners(touches_top: bool) -> Corners<Pixels> {
    let inset = MediaCorners::InBubble.resolve();
    let inner = px(INNER_RADIUS);
    Corners {
        top_left: if touches_top { inset.top_left } else { inner },
        top_right: inner,
        bottom_right: inner,
        bottom_left: inset.bottom_left,
    }
}

/// A linha de um anexo de arquivo, a mesma para o áudio e o documento:
/// `[frente 40 × 40] gap-3 [corpo] gap-3 [lugar 40 × 40]`, sem recuo próprio
/// (o respiro é o `p-1` do balão). Áudio e documento empilhados ficam com a
/// frente, o começo do corpo e o lugar de trás nas mesmas colunas.
fn file_row(
    id: &ElementId,
    lead: AnyElement,
    body: AnyElement,
    trail: Option<AnyElement>,
    trail_value: Option<f32>,
    gestures: RowGestures,
) -> crate::kit::Stateful<crate::kit::Div> {
    let mark = |key: String, kind: &'static str, value: Option<f32>, interactive: bool| {
        if interactive {
            crate::probe::here_interactive(|| key, kind, crate::probe::square(), value)
        } else {
            crate::probe::here(|| key, kind, crate::probe::square(), value)
        }
    };
    div()
        .id((id.clone(), "row"))
        .relative()
        .flex()
        .items_center()
        .gap(px(ROW_GAP))
        .w_full()
        .h(px(ROW_SIDE))
        .children(mark(
            crate::probe::key(id, "row"),
            "row",
            None,
            gestures.row,
        ))
        .child(lead)
        .child(
            div()
                .relative()
                .flex()
                .flex_col()
                .justify_center()
                .flex_1()
                .min_w_0()
                .h_full()
                .child(body)
                .children(crate::probe::here(
                    || crate::probe::key(id, "body"),
                    "body",
                    crate::probe::square(),
                    None,
                )),
        )
        .child(
            div()
                .relative()
                .flex()
                .items_center()
                .justify_center()
                .flex_shrink_0()
                .size(px(ROW_SIDE))
                .children(trail)
                .children(mark(
                    crate::probe::key(id, "trail"),
                    "trail",
                    trail_value,
                    gestures.trail,
                )),
        )
}

/// Que partes da linha de arquivo respondem a um gesto (o portão exige um
/// roteiro para cada uma).
#[derive(Clone, Copy, Default)]
struct RowGestures {
    /// A linha inteira (o documento baixado abre).
    row: bool,
    /// O lugar de trás (a velocidade do áudio).
    trail: bool,
}

/// A frente medida: o elemento num invólucro do mesmo tamanho.
fn lead(
    id: &ElementId,
    element: AnyElement,
    corners: Corners<Pixels>,
    value: Option<f32>,
    interactive: bool,
) -> AnyElement {
    let key = crate::probe::key(id, "lead");
    let probe = if interactive {
        crate::probe::here_interactive(|| key, "lead", corners, value)
    } else {
        crate::probe::here(|| key, "lead", corners, value)
    };
    div()
        .relative()
        .flex_shrink_0()
        .size(px(ROW_SIDE))
        .child(element)
        .children(probe)
        .into_any_element()
}

impl RenderOnce for ChatVoice {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let total = self.duration.as_secs_f32().max(0.1);
        let shown = if self.playing || !self.position.is_zero() {
            self.position
        } else {
            self.duration
        };
        let fraction = (self.position.as_secs_f32() / total).clamp(0., 1.);
        let seek = self.on_seek.clone();
        let speed = self.speed;
        let corners = lead_corners(true);
        let text = ChatMediaText::current(cx);
        let play = Button::new((self.id.clone(), "toggle"))
            .variant(ButtonVariant::Default)
            .size(ButtonSize::IconXl)
            .corners(corners)
            .icon(if self.playing {
                IconName::Pause
            } else {
                IconName::Play
            })
            .accessibility_label(if self.playing {
                text.pause.clone()
            } else {
                text.play.clone()
            })
            .when_some(self.on_toggle, |this, handler| {
                this.on_click(move |event, window, cx| handler(event, window, cx))
            });
        // Forma de onda e tempo: 24 + 16 = os 40 da frente, centralizados
        // juntos com o play (respiro igual em cima e embaixo).
        let body = div()
            .flex()
            .flex_col()
            .child(
                div()
                    .relative()
                    .h(px(crate::slider::WAVEFORM_HEIGHT))
                    .child(
                        Slider::new((self.id.clone(), "position"), self.position.as_secs_f32())
                            .min(0.)
                            .max(total)
                            .step(0.1)
                            .large_step(5.)
                            .waveform(self.waveform)
                            .accessibility_label(self.label)
                            .when_some(seek, |this, seek| {
                                this.on_value_change(move |value, window, cx| {
                                    seek(Duration::from_secs_f32(value.max(0.)), window, cx)
                                })
                            }),
                    )
                    .children(crate::probe::here_interactive(
                        || crate::probe::key(&self.id, "waveform"),
                        "waveform",
                        crate::probe::square(),
                        Some(fraction),
                    )),
            )
            .child(
                div()
                    .h(px(16.))
                    .text_size(px(12.)) // text-xs
                    .line_height(px(16.))
                    .text_color(theme.muted_foreground) // text-muted-foreground
                    .font_features(crate::style::tabular_nums())
                    .child(format_duration(shown)),
            );
        let speed_button = Button::new((self.id.clone(), "speed"))
            .variant(ButtonVariant::Secondary)
            .size(ButtonSize::Xs)
            .radius(f32::INFINITY)
            .label(speed_label(speed, text.decimal_separator))
            .accessibility_label(fill(
                &text.playback_speed,
                speed_label(speed, text.decimal_separator),
            ))
            .when_some(self.on_speed, |this, handler| {
                this.on_click(move |_, window, cx| handler(next_voice_speed(speed), window, cx))
            });
        div()
            .id(self.id.clone())
            .w(px(CARD_WIDTH))
            // Encolhe até o balão (`max-w-[83%]`) numa coluna estreita.
            .max_w_full()
            .child(file_row(
                &self.id,
                lead(
                    &self.id,
                    play.into_any_element(),
                    corners,
                    Some(if self.playing { 1. } else { 0. }),
                    true,
                ),
                body.into_any_element(),
                Some(speed_button.into_any_element()),
                Some(speed),
                RowGestures {
                    row: false,
                    trail: true,
                },
            ))
    }
}

/// O tom do quadrado do tipo de um documento: as variantes coloridas do
/// [`Badge`] (`bg-<cor>/8 dark:bg-<cor>/16`, texto `<cor>-foreground`).
pub fn document_tone(kind: &str) -> BadgeVariant {
    match kind.to_ascii_lowercase().as_str() {
        "pdf" => BadgeVariant::Error,
        "doc" | "docx" | "odt" | "rtf" | "txt" | "md" | "pages" => BadgeVariant::Info,
        "xls" | "xlsx" | "ods" | "csv" | "numbers" => BadgeVariant::Success,
        "ppt" | "pptx" | "odp" | "key" | "zip" | "rar" | "7z" | "tar" | "gz" => {
            BadgeVariant::Warning
        }
        _ => BadgeVariant::Secondary,
    }
}

/// O quadrado colorido do tipo (o [`Badge`] do [`ChatDocument`], 40 px): a
/// bandeja de anexos ([`crate::ChatAttachmentTray`]) usa o mesmo. `kind`
/// vazio mostra o texto de "arquivo" ([`ChatMediaText::file`]).
pub fn document_badge(id: impl Into<ElementId>, kind: &SharedString, cx: &App) -> Badge {
    Badge::new(id)
        .variant(document_tone(kind))
        .label(if kind.is_empty() {
            ChatMediaText::current(cx).file.clone()
        } else {
            kind.clone()
        })
        .w(px(ROW_SIDE))
        .h(px(ROW_SIDE))
}

/// O tipo de um arquivo pelo nome, como o [`ChatDocument`] mostra.
pub fn document_kind(name: &str) -> SharedString {
    extension(name)
}

/// A extensão do nome (`relatorio.pdf` → `PDF`), até 4 letras; vazio sem
/// extensão.
fn extension(name: &str) -> SharedString {
    name.rsplit_once('.')
        .map(|(_, ext)| ext)
        .filter(|ext| !ext.is_empty() && ext.len() <= 4 && !ext.contains(' '))
        .map(|ext| ext.to_ascii_uppercase())
        .unwrap_or_default()
        .into()
}

/// A prévia da primeira página: a largura do documento e a altura pela
/// proporção, entre 80 e 160.
const PREVIEW_MIN_HEIGHT: f32 = 80.;
const PREVIEW_MAX_HEIGHT: f32 = 160.;

/// Documento: a prévia da primeira página quando houver (encostada no
/// balão, como uma foto) e, embaixo, o quadrado colorido do tipo (um
/// [`Badge`] de 40 px), o nome, "páginas · tamanho · tipo" e o botão de
/// baixar. Baixando, o [`Spinner`] no lugar do botão e a barra do
/// [`Progress`] na borda de baixo; baixado, o botão some e a linha inteira
/// abre o arquivo (`on_open`). Altura fixa em todos os estados. Vai no
/// [`ChatMessage::attachment`](crate::ChatMessage::attachment).
#[derive(IntoElement)]
pub struct ChatDocument {
    id: ElementId,
    name: SharedString,
    kind: SharedString,
    pages: Option<u32>,
    size: Option<SharedString>,
    preview: Option<(ImageSource, u32, u32)>,
    progress: Option<f32>,
    downloaded: bool,
    on_download: Option<OnClick>,
    on_open: Option<OnClick>,
}

impl ChatDocument {
    /// `name`: o nome do arquivo, com a extensão (que vira o tipo).
    pub fn new(id: impl Into<ElementId>, name: impl Into<SharedString>) -> Self {
        let name = name.into();
        Self {
            id: id.into(),
            kind: extension(&name),
            name,
            pages: None,
            size: None,
            preview: None,
            progress: None,
            downloaded: false,
            on_download: None,
            on_open: None,
        }
    }

    /// O tipo mostrado no quadrado e nos detalhes (padrão: a extensão do
    /// nome); também escolhe a cor ([`document_tone`]).
    pub fn kind(mut self, kind: impl Into<SharedString>) -> Self {
        self.kind = kind.into();
        self
    }

    /// Quantas páginas (PDF, documentos de texto).
    pub fn pages(mut self, pages: Option<u32>) -> Self {
        self.pages = pages;
        self
    }

    /// O tamanho já escrito ("2.4 MB").
    pub fn size(mut self, size: impl Into<SharedString>) -> Self {
        self.size = Some(size.into());
        self
    }

    /// A primeira página (a miniatura que vem com a mensagem), com as
    /// dimensões dela.
    pub fn preview(mut self, image: impl Into<ImageSource>, width: u32, height: u32) -> Self {
        self.preview = Some((image.into(), width, height));
        self
    }

    /// Baixando: de 0 a 1.
    pub fn progress(mut self, progress: Option<f32>) -> Self {
        self.progress = progress;
        self
    }

    /// Já está no aparelho: sem botão; a linha abre o arquivo.
    pub fn downloaded(mut self, downloaded: bool) -> Self {
        self.downloaded = downloaded;
        self
    }

    /// O botão de baixar.
    pub fn on_download(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_download = Some(Rc::new(handler));
        self
    }

    /// Abrir o arquivo baixado (clique na linha ou na prévia).
    pub fn on_open(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open = Some(Rc::new(handler));
        self
    }

    /// "2 pages · 6 KB · PDF".
    fn details(&self, text: &ChatMediaText) -> SharedString {
        let pages = self.pages.map(|pages| {
            if pages == 1 {
                text.page.to_string()
            } else {
                fill(&text.pages, pages).to_string()
            }
        });
        [
            pages,
            self.size.as_ref().map(|s| s.to_string()),
            (!self.kind.is_empty()).then(|| self.kind.to_string()),
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" · ")
        .into()
    }
}

impl RenderOnce for ChatDocument {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // Baixado vence: sem barra nem botão girando, mesmo se o app ainda
        // mandar um progresso (a barra ficava sem o botão ao lado).
        if self.downloaded {
            self.progress = None;
        }
        let theme = *cx.theme();
        let text = ChatMediaText::current(cx);
        let details = self.details(&text);
        let downloading = self.progress.is_some();
        let open = self.on_open.clone().filter(|_| self.downloaded);
        // O que a prévia faz: abrir o baixado ou baixar.
        let activate = if self.downloaded {
            open.clone()
        } else if downloading {
            None
        } else {
            self.on_download.clone()
        };
        // Baixar e baixando são o mesmo botão (`loading` do Button: o
        // Spinner no lugar do ícone, na mesma caixa); baixado, o lugar fica
        // vazio e a linha abre o arquivo.
        let action = (!self.downloaded).then(|| {
            div()
                .relative()
                .child(
                    Button::new((self.id.clone(), "download"))
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::IconSm)
                        .radius(f32::INFINITY)
                        .icon(IconName::Download)
                        .loading(downloading)
                        .accessibility_label(if downloading {
                            fill(&text.downloading, &self.name)
                        } else {
                            fill(&text.download, &self.name)
                        })
                        .when_some(self.on_download.clone(), |this, handler| {
                            this.on_click(move |event, window, cx| handler(event, window, cx))
                        }),
                )
                .children(crate::probe::here_interactive(
                    || crate::probe::key(&self.id, "action"),
                    "action",
                    crate::probe::square(),
                    Some(if downloading { 1. } else { 0. }),
                ))
                .into_any_element()
        });
        let preview = self.preview.map(|(image, width, height)| {
            let height = (CARD_WIDTH * height as f32 / width.max(1) as f32)
                .clamp(PREVIEW_MIN_HEIGHT, PREVIEW_MAX_HEIGHT)
                .round();
            MediaFrame {
                id: (self.id.clone(), "preview").into(),
                size: size(px(CARD_WIDTH), px(height)),
                corners: MediaCorners::InBubble.resolve(),
                image: Some(image),
                thumbnail: None,
                fit: ObjectFit::Cover,
                label: fill(&text.preview_of, &self.name),
                on_click: activate.clone(),
                tab_stop: true,
                overlay: Vec::new(),
                skeleton: true,
            }
            .render(window, cx)
        });
        // Documento de páginas (PDF, DOCX, PPTX) sem a primeira página: a
        // regra 8 dos contratos reprova (o cartão de embarque passou assim).
        let missing_preview = (self.pages.is_some() && preview.is_none()).then(|| {
            crate::probe::here(
                || crate::probe::key(&self.id, "no-preview"),
                "no-preview",
                crate::probe::square(),
                None,
            )
        });
        let corners = lead_corners(preview.is_none());
        let tile = document_badge((self.id.clone(), "kind"), &self.kind, cx)
            .rounded_tl(corners.top_left)
            .rounded_tr(corners.top_right)
            .rounded_br(corners.bottom_right)
            .rounded_bl(corners.bottom_left);
        // Nome e, embaixo, os detalhes; baixando, a barra no lugar deles,
        // do começo do corpo até o gap-3 antes do botão que gira.
        let second = match self.progress {
            Some(progress) => div()
                .relative()
                .flex()
                .items_center()
                .h(px(16.))
                .child(
                    div().flex_1().child(
                        Progress::new(Some(progress * 100.))
                            .id((self.id.clone(), "progress"))
                            .accessibility_label(text.download_progress.clone()),
                    ),
                )
                .children(crate::probe::here(
                    || crate::probe::key(&self.id, "progress"),
                    "progress",
                    crate::probe::square(),
                    Some(progress),
                ))
                .into_any_element(),
            None => div()
                .truncate()
                .text_size(px(12.)) // text-xs
                .line_height(px(16.))
                .text_color(theme.muted_foreground) // text-muted-foreground
                .font_features(crate::style::tabular_nums())
                .child(details.clone())
                .into_any_element(),
        };
        let body = div()
            .flex()
            .flex_col()
            .child(
                div()
                    .truncate()
                    .text_size(px(14.)) // text-sm
                    .line_height(px(20.))
                    .font_weight(FontWeight::MEDIUM) // font-medium
                    .child(self.name.clone()),
            )
            .child(second);
        let focus: Option<FocusHandle> = open.as_ref().map(|_| {
            window
                .use_keyed_state((self.id.clone(), "focus"), cx, |_, cx| cx.focus_handle())
                .read(cx)
                .clone()
        });
        let label: SharedString = format!("{}, {details}", self.name).into();
        let row = file_row(
            &self.id,
            lead(&self.id, tile.into_any_element(), corners, None, false),
            body.into_any_element(),
            action,
            Some(if downloading {
                1.
            } else if self.downloaded {
                2.
            } else {
                0.
            }),
            RowGestures {
                row: self.downloaded && open.is_some(),
                trail: false,
            },
        )
        .rounded_tl(corners.top_left)
        .rounded_tr(px(INNER_RADIUS))
        .rounded_br(px(INNER_RADIUS))
        .rounded_bl(corners.bottom_left)
        .aria_label(label)
        .when_some(open.zip(focus), |this, (open, focus)| {
            crate::style::focus_visible_ring(
                this.role(Role::Button)
                    .track_focus(&focus.tab_stop(true))
                    .cursor_pointer()
                    .on_click(move |event, window, cx| open(event, window, cx)),
                &theme,
            )
        });
        div()
            .flex()
            .flex_col()
            .gap(px(ATTACHMENT_INSET))
            .w(px(CARD_WIDTH))
            // Encolhe até o balão (`max-w-[83%]`) numa coluna estreita.
            .max_w_full()
            .relative()
            .children(preview)
            .child(row)
            .children(missing_preview.flatten())
    }
}

/// Cache de imagens da conversa, com teto de memória e decodificação no
/// tamanho de exibição.
///
/// O `img` do GPUI guarda para sempre toda imagem que já carregou (o cache
/// de recursos da aplicação) e a decodifica no tamanho original: uma foto de
/// celular de 4000 × 3000 ocupa 48 MB, e rolando por milhares delas a memória
/// só cresce. Com este cache em volta da conversa (`div().image_cache(..)`, o
/// [`crate::ChatHistory`] já põe):
///
/// - cada foto de arquivo (`ImageSource::Resource(Resource::Path)`, a mídia
///   baixada) é decodificada fora da thread da interface e reduzida ao
///   tamanho em que pode aparecer ([`media_pixels`]: a caixa da mídia na
///   escala da tela, coberta inteira), com a orientação do EXIF aplicada; no
///   máximo [`DECODERS`] ao mesmo tempo, porque cada uma passa pela memória no
///   tamanho original antes de ser reduzida;
/// - cada imagem decodificada conta pelos bytes (largura × altura × 4);
///   passando do teto, as menos usadas recentemente saem da memória e do
///   atlas da GPU. Uma imagem desenhada no último quarto de segundo nunca sai
///   (está na tela).
///
/// GIF e WebP (podem ser animados) e endereços (`Resource::Uri`) seguem pelo
/// carregador do GPUI, em tamanho original, ainda com o teto. Imagens em
/// memória (`ImageSource::Image`) não passam por cache nenhum de elemento:
/// ficam no cache do GPUI.
pub struct MediaImageCache {
    this: crate::kit::WeakEntity<Self>,
    items: std::collections::HashMap<u64, CacheEntry>,
    budget: usize,
    /// Lado máximo fixo ([`Self::set_max_side`]); sem ele, pela escala da tela.
    max_side: Option<u32>,
    bytes: usize,
    turns: DecodeTurns,
}

type Decoded = Result<std::sync::Arc<crate::kit::RenderImage>, crate::kit::ImageCacheError>;

enum CacheLoad {
    /// Pelo carregador do GPUI (animadas, endereços).
    Gpui(crate::kit::ImageCacheItem),
    /// Decodificada aqui, reduzida; `None` enquanto decodifica.
    Scaled(Option<Decoded>, Option<crate::kit::Task<()>>),
}

struct CacheEntry {
    load: CacheLoad,
    last_used: std::time::Instant,
    /// Bytes depois de decodificada (0 enquanto carrega), contados quando a
    /// decodificação termina, mesmo que a linha já tenha saído da tela.
    bytes: usize,
    /// Quando a leitura falhou: depois de [`MediaImageCache::RETRY`], tenta
    /// de novo (o arquivo de um download pode chegar depois no mesmo lugar).
    failed_at: Option<std::time::Instant>,
}

/// Bytes de uma imagem decodificada: todos os quadros (uma animada guarda
/// cada um); 1 no mínimo, para contar como pronta.
fn image_bytes(image: &crate::kit::RenderImage) -> usize {
    (0..image.frame_count())
        .map(|frame| {
            let size = image.size(frame);
            size.width.0 as usize * size.height.0 as usize * 4
        })
        .sum::<usize>()
        .max(1)
}

impl CacheEntry {
    fn result(&self, window: &Window) -> Option<Decoded> {
        match &self.load {
            CacheLoad::Gpui(item) => item.use_image(window),
            CacheLoad::Scaled(result, _) => result.clone(),
        }
    }

    fn image(&self) -> Option<std::sync::Arc<crate::kit::RenderImage>> {
        match &self.load {
            CacheLoad::Gpui(item) => item.get().and_then(Result::ok),
            CacheLoad::Scaled(result, _) => result.clone().and_then(Result::ok),
        }
    }
}

impl MediaImageCache {
    /// Teto padrão: 64 MB de imagens decodificadas (~35 fotos de 800 × 600;
    /// uma tela mostra até ~12). Medido: com 128 MB o processo chega a ~460 MB
    /// de memória privada numa rolagem longa; com 32 MB, a ~260 MB.
    pub const DEFAULT_BUDGET: usize = 64 * 1024 * 1024;
    /// Uma imagem usada há menos que isso está na tela e não sai.
    const IN_USE: Duration = Duration::from_millis(250);
    /// Depois de uma leitura que falhou, quanto esperar para tentar de novo.
    const RETRY: Duration = Duration::from_secs(2);

    pub fn new(budget: usize, cx: &mut App) -> crate::kit::Entity<Self> {
        use crate::kit::AppContext as _;
        let cache = cx.new(|cx| Self {
            this: cx.entity().downgrade(),
            items: Default::default(),
            budget,
            max_side: None,
            bytes: 0,
            turns: DecodeTurns::new(),
        });
        cx.observe_release(&cache, |cache, cx| {
            for (_, entry) in cache.items.drain() {
                if let Some(image) = entry.image() {
                    cx.drop_image(image, None);
                }
            }
        })
        .detach();
        cache
    }

    /// Maior lado das fotos decodificadas, fixo (padrão: pela escala da
    /// tela, ver o tipo).
    pub fn set_max_side(&mut self, max_side: u32) {
        self.max_side = Some(max_side.max(1));
    }

    /// Teto de memória das imagens decodificadas.
    pub fn set_budget(&mut self, budget: usize) {
        self.budget = budget;
    }

    /// Bytes das imagens decodificadas guardadas.
    pub fn bytes(&self) -> usize {
        self.bytes
    }

    /// Imagens guardadas (inclusive as que ainda carregam).
    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// Imagens já decodificadas e entregues ao desenho pelo menos uma vez.
    pub fn ready(&self) -> usize {
        self.items.values().filter(|entry| entry.bytes > 0).count()
    }

    fn evict(&mut self, window: &mut Window, cx: &mut App) {
        if self.bytes <= self.budget {
            return;
        }
        let now = crate::clock::instant();
        let mut old: Vec<(std::time::Instant, u64)> = self
            .items
            .iter()
            .filter(|(_, entry)| entry.bytes > 0 && now - entry.last_used > Self::IN_USE)
            .map(|(key, entry)| (entry.last_used, *key))
            .collect();
        old.sort_unstable();
        for (_, key) in old {
            if self.bytes <= self.budget {
                break;
            }
            if let Some(entry) = self.items.remove(&key) {
                self.bytes -= entry.bytes;
                if let Some(image) = entry.image() {
                    cx.drop_image(image, Some(window));
                }
            }
        }
    }

    /// Começa a decodificar `path` fora da thread da interface; avisa a view
    /// que pediu quando terminar.
    fn decode(
        &self,
        key: u64,
        path: std::sync::Arc<std::path::Path>,
        window: &Window,
        cx: &mut App,
    ) -> crate::kit::Task<()> {
        let target = match self.max_side {
            Some(side) => Target::Side(side),
            None => Target::Media(window.scale_factor()),
        };
        let this = self.this.clone();
        let view = window.current_view();
        let turns = self.turns.clone();
        let work = cx.background_executor().spawn(async move {
            let _turn = turns.take().await;
            decode_scaled(&path, target)
        });
        cx.spawn(async move |cx| {
            let result = work.await;
            this.update(cx, |cache, _| {
                if let Some(entry) = cache.items.get_mut(&key)
                    && let CacheLoad::Scaled(slot, task) = &mut entry.load
                {
                    // Conta já: a linha pode ter saído da tela no meio, e a
                    // imagem pronta ocupa a memória do mesmo jeito.
                    if let Ok(image) = &result
                        && entry.bytes == 0
                    {
                        entry.bytes = image_bytes(image);
                        cache.bytes += entry.bytes;
                    }
                    *slot = Some(result);
                    task.take();
                }
            })
            .ok();
            cx.update(|cx| cx.notify(view));
        })
    }
}

/// Quantas fotos o cache decodifica ao mesmo tempo: uma de celular ocupa
/// ~36 MB no tamanho original, e uma tela cheia delas pediria todas juntas.
const DECODERS: usize = 4;

/// As vezes de decodificar de um cache ([`DECODERS`]). Do cache, não do
/// processo: uma janela não espera pelas fotos de outra.
#[derive(Clone)]
struct DecodeTurns {
    free: async_channel::Sender<()>,
    wait: async_channel::Receiver<()>,
}

impl DecodeTurns {
    fn new() -> Self {
        let (free, wait) = async_channel::bounded(DECODERS);
        for _ in 0..DECODERS {
            free.try_send(()).ok();
        }
        Self { free, wait }
    }

    /// Espera a vez, devolvida quando o [`DecodeTurn`] sai (inclusive com a
    /// tarefa cancelada no meio).
    async fn take(&self) -> DecodeTurn {
        // `self` guarda um `Sender`: o canal não fecha, `recv` só espera.
        self.wait.recv().await.ok();
        DecodeTurn(self.free.clone())
    }
}

struct DecodeTurn(async_channel::Sender<()>);

impl Drop for DecodeTurn {
    fn drop(&mut self) {
        self.0.try_send(()).ok();
    }
}

/// O tamanho de uma foto decodificada.
#[derive(Clone, Copy)]
enum Target {
    /// O maior lado, fixo ([`MediaImageCache::set_max_side`]).
    Side(u32),
    /// A caixa da mídia nesta escala da tela ([`media_pixels`]).
    Media(f32),
}

impl Target {
    fn size(self, width: u32, height: u32) -> (u32, u32) {
        match self {
            Self::Side(side) if width > side || height > side => (side, side),
            Self::Side(_) => (width, height),
            Self::Media(scale) => media_pixels(width, height, scale),
        }
    }
}

/// Lê, decodifica e reduz uma foto até `target`, em BGRA (o formato do
/// `RenderImage`), com a orientação do EXIF.
fn decode_scaled(path: &std::path::Path, target: Target) -> Decoded {
    use crate::kit::ImageCacheError;
    use image::ImageDecoder as _;
    let error = |e: &dyn std::fmt::Display| ImageCacheError::Asset(e.to_string().into());
    let bytes = std::fs::read(path).map_err(|e| ImageCacheError::Io(std::sync::Arc::new(e)))?;
    let mut decoder = image::ImageReader::new(std::io::Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|e| error(&e))?
        .into_decoder()
        .map_err(|e| error(&e))?;
    let orientation = decoder
        .orientation()
        .unwrap_or(image::metadata::Orientation::NoTransforms);
    let mut picture = image::DynamicImage::from_decoder(decoder).map_err(|e| error(&e))?;
    picture.apply_orientation(orientation);
    let (width, height) = target.size(picture.width(), picture.height());
    if picture.width() > width || picture.height() > height {
        picture = picture.thumbnail(width, height);
    }
    let mut data = picture.into_rgba8();
    for pixel in data.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    Ok(std::sync::Arc::new(crate::kit::RenderImage::new(vec![
        image::Frame::new(data),
    ])))
}

/// Formatos que ficam com o carregador do GPUI: os que podem ser animados
/// (todos os quadros, tamanho original) e o SVG (desenhado, não decodificado
/// pelo `image`).
fn maybe_animated(path: &std::path::Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| {
            ["gif", "webp", "svg"]
                .iter()
                .any(|known| ext.eq_ignore_ascii_case(known))
        })
}

impl crate::kit::ImageCache for MediaImageCache {
    fn load(
        &mut self,
        resource: &crate::kit::Resource,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<Decoded> {
        use std::hash::{Hash as _, Hasher as _};
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        resource.hash(&mut hasher);
        let key = hasher.finish();
        // Acima do teto (decodificações que terminaram fora da tela também
        // contam): solta as que não estão em uso, a cada pedido.
        self.evict(window, cx);
        // Falhou há tempo: tenta de novo.
        if self
            .items
            .get(&key)
            .and_then(|entry| entry.failed_at)
            .is_some_and(|at| crate::clock::since(at) > Self::RETRY)
            && let Some(entry) = self.items.remove(&key)
        {
            self.bytes -= entry.bytes;
        }
        if !self.items.contains_key(&key) {
            let load = match resource {
                crate::kit::Resource::Path(path) if !maybe_animated(path) => {
                    CacheLoad::Scaled(None, Some(self.decode(key, path.clone(), window, cx)))
                }
                _ => CacheLoad::Gpui(crate::kit::ImageCacheItem::new(resource, cx)),
            };
            self.items.insert(
                key,
                CacheEntry {
                    load,
                    last_used: crate::clock::instant(),
                    bytes: 0,
                    failed_at: None,
                },
            );
        }
        let entry = self.items.get_mut(&key)?;
        entry.last_used = crate::clock::instant();
        let result = entry.result(window);
        match &result {
            // As do carregador do GPUI chegam aqui prontas pela primeira vez.
            Some(Ok(image)) if entry.bytes == 0 => {
                entry.bytes = image_bytes(image);
                self.bytes += entry.bytes;
                self.evict(window, cx);
            }
            Some(Err(_)) if entry.failed_at.is_none() => {
                entry.failed_at = Some(crate::clock::instant());
            }
            _ => {}
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::{Duration, extension, format_duration, link_domain, media_size, next_voice_speed};
    use crate::kit::px;

    #[test]
    fn link_domain_is_the_host_the_browser_goes_to() {
        assert_eq!(link_domain("https://www.coss.com/ui?x=1#y"), "coss.com");
        assert_eq!(link_domain("HTTPS://User:pw@Coss.COM:8080/a"), "coss.com");
        // WHATWG: `\` separa o caminho; o navegador vai a malicioso.com.
        assert_eq!(
            link_domain("https://malicioso.com\\@banco.com/"),
            "malicioso.com"
        );
        assert_eq!(
            link_domain("https://banco.com@malicioso.com/"),
            "malicioso.com"
        );
        assert_eq!(link_domain("https://[::1]:8080/"), "[::1]");
        // Domínio internacional: o nome em ASCII (punycode), sem disfarce.
        assert_eq!(link_domain("https://аpple.com/"), "xn--pple-43d.com");
        assert_eq!(link_domain("não é url"), "");
    }

    #[test]
    fn media_keeps_the_aspect_inside_the_box() {
        // Paisagem 4:3: largura máxima.
        let s = media_size(1600, 1200);
        assert_eq!((s.width, s.height), (px(280.), px(210.)));
        // Retrato 3:4: altura máxima.
        let s = media_size(1200, 1600);
        assert_eq!((s.width, s.height), (px(240.), px(320.)));
        // Panorama: o lado curto não fica abaixo do mínimo (corte).
        let s = media_size(4000, 500);
        assert_eq!((s.width, s.height), (px(280.), px(120.)));
        // Sem dimensões: quadrado.
        let s = media_size(0, 0);
        assert_eq!(s.width, s.height);
    }

    /// A foto decodificada cobre a caixa dela sem sobra: nítida na bolha, e
    /// nada além do que aparece fica na memória.
    #[test]
    fn media_pixels_cover_the_box_and_never_enlarge() {
        use super::{MEDIA_MAX_PIXELS, media_pixels};
        assert_eq!(media_pixels(4000, 3000, 2.), (560, 420));
        // Retrato: até 25% de folga para a peça de álbum da largura toda.
        assert_eq!(media_pixels(3000, 4000, 2.), (560, 747));
        for (w, h) in [
            (4000, 3000),
            (3000, 4000),
            (1080, 1920),
            (4000, 500),
            (500, 4000),
            (9000, 90),
            (300, 200),
            (1, 1),
        ] {
            for scale in [1., 1.25, 1.5, 2., 3.] {
                let (pw, ph) = media_pixels(w, h, scale);
                assert!(pw <= w && ph <= h, "{w}×{h} a {scale}: aumentou");
                let shown = media_size(w, h);
                let covers = |pixels: u32, side: crate::kit::Pixels, original: u32| {
                    pixels == original
                        || pixels as f32 >= f32::from(side) * scale - 0.5
                        || pw.max(ph) as f32 >= MEDIA_MAX_PIXELS
                };
                assert!(
                    covers(pw, shown.width, w) && covers(ph, shown.height, h),
                    "{w}×{h} a {scale}: {pw}×{ph} não cobre a caixa"
                );
            }
        }
        assert_eq!(media_pixels(0, 10, 2.), (0, 10));
    }

    #[test]
    fn texts_fill_and_the_speed_uses_the_separator() {
        use super::{ChatMediaText, fill, speed_label};
        let text = ChatMediaText::default();
        assert_eq!(fill(&text.pages, 12).as_ref(), "12 pages");
        assert_eq!(fill(&text.download, "a.pdf").as_ref(), "Download a.pdf");
        assert_eq!(speed_label(1.5, '.').as_ref(), "1.5×");
        assert_eq!(speed_label(1.5, ',').as_ref(), "1,5×");
        assert_eq!(speed_label(2., ',').as_ref(), "2×");
    }

    #[test]
    fn speed_cycles_one_and_a_half_two() {
        assert_eq!(next_voice_speed(1.), 1.5);
        assert_eq!(next_voice_speed(1.5), 2.);
        assert_eq!(next_voice_speed(2.), 1.);
    }

    #[test]
    fn the_kind_comes_from_the_name() {
        assert_eq!(extension("Quarterly report.pdf").as_ref(), "PDF");
        assert_eq!(extension("notes.docx").as_ref(), "DOCX");
        assert_eq!(extension("README").as_ref(), "");
        assert_eq!(extension("archive.backup").as_ref(), "");
    }

    #[test]
    fn durations_read_like_whatsapp() {
        assert_eq!(format_duration(Duration::from_secs(7)).as_ref(), "0:07");
        assert_eq!(format_duration(Duration::from_secs(750)).as_ref(), "12:30");
        assert_eq!(
            format_duration(Duration::from_secs(3723)).as_ref(),
            "1:02:03"
        );
    }
}
