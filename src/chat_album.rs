//! Álbum — **Não existe no coss ui** (extensão do coss-gpui).
//!
//! Fotos e vídeos enviados juntos numa grade só, dentro de um balão (ou no
//! lugar dele), como o álbum do WhatsApp e do Telegram: duas lado a lado,
//! três com a primeira em cima, quatro ou mais numa grade 2 × 2 com "+N"
//! sobre a quarta quando há mais. Cada peça abre a sua mídia (o
//! visualizador é da aplicação).
//!
//! | Parte | Componente portado |
//! |---|---|
//! | cada foto | [`crate::ChatImage`] com [`crate::ChatImage::frame`] e [`MediaCorners::Custom`] |
//! | cada vídeo | [`crate::ChatVideo`] com [`crate::ChatVideo::frame`] (o botão de tocar e o selo da duração dele) |
//! | o véu do "+N" | o fundo do [`crate::Drawer`] ([`crate::drawer::backdrop_color`], `bg-black/32`) |
//! | o número | [`crate::Badge`] `default` `lg` |
//!
//! **Medidas.** A grade tem a largura de uma mídia sozinha
//! ([`MEDIA_MAX_WIDTH`], 280 px) e [`GAP`] px entre as peças (`gap-0.5`).
//! Duas: 139 × [`PAIR_HEIGHT`] cada; três: 280 × 139 em cima e duas de
//! 139 × 139; quatro ou mais: quatro de 139 × 139. Os cantos de fora seguem
//! os do balão ([`MediaCorners`]); os de dentro são retos.

use std::rc::Rc;
use std::time::Duration;

use crate::badge::{Badge, BadgeSize, BadgeVariant};
use crate::chat_media::{ChatImage, ChatVideo, MEDIA_MAX_WIDTH, MediaCorners};
use crate::kit::{
    AnyElement, App, ClickEvent, Corners, ElementId, ImageSource, IntoElement, ParentElement as _,
    Pixels, RenderOnce, SharedString, Styled as _, Window, div, px, size,
};

/// Espaço entre as peças (`gap-0.5`).
pub const GAP: f32 = 2.;
/// Altura das duas peças de um álbum de duas (retrato 3:4).
pub const PAIR_HEIGHT: f32 = 186.;
/// Quantas peças a grade mostra; as outras viram "+N" na última.
pub const VISIBLE: usize = 4;

type OnClick = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// O que uma peça mostra.
#[derive(Clone)]
pub enum AlbumMedia {
    Photo(ImageSource),
    Video {
        poster: ImageSource,
        duration: Duration,
    },
}

/// Uma peça do álbum.
#[derive(Clone)]
pub struct ChatAlbumItem {
    media: AlbumMedia,
    label: SharedString,
    on_click: Option<OnClick>,
}

impl ChatAlbumItem {
    pub fn photo(image: impl Into<ImageSource>) -> Self {
        Self {
            media: AlbumMedia::Photo(image.into()),
            label: "Photo".into(),
            on_click: None,
        }
    }

    pub fn video(poster: impl Into<ImageSource>, duration: Duration) -> Self {
        Self {
            media: AlbumMedia::Video {
                poster: poster.into(),
                duration,
            },
            label: "Play video".into(),
            on_click: None,
        }
    }

    /// Nome acessível (a legenda, "Foto", "Vídeo").
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// Abrir a peça (o visualizador é da aplicação).
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

/// O lugar de cada peça: (x, y, largura, altura), em px.
pub fn layout(count: usize) -> Vec<(f32, f32, f32, f32)> {
    let w = MEDIA_MAX_WIDTH;
    let half = (w - GAP) / 2.;
    match count.min(VISIBLE) {
        0 => Vec::new(),
        1 => vec![(0., 0., w, w)],
        2 => vec![
            (0., 0., half, PAIR_HEIGHT),
            (half + GAP, 0., half, PAIR_HEIGHT),
        ],
        3 => vec![
            (0., 0., w, half),
            (0., half + GAP, half, half),
            (half + GAP, half + GAP, half, half),
        ],
        _ => vec![
            (0., 0., half, half),
            (half + GAP, 0., half, half),
            (0., half + GAP, half, half),
            (half + GAP, half + GAP, half, half),
        ],
    }
}

/// A altura da grade com `count` peças.
pub fn height(count: usize) -> f32 {
    layout(count)
        .iter()
        .map(|(_, y, _, h)| y + h)
        .fold(0., f32::max)
}

/// O álbum.
#[derive(IntoElement)]
pub struct ChatAlbum {
    id: SharedString,
    items: Vec<ChatAlbumItem>,
    corners: MediaCorners,
}

impl ChatAlbum {
    /// `id` prefixa as partes medidas (`id/album`, com o número de peças;
    /// cada peça `id/item-N/media`; o "+N" `id/more`).
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            corners: MediaCorners::InBubble,
        }
    }

    pub fn item(mut self, item: ChatAlbumItem) -> Self {
        self.items.push(item);
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item = ChatAlbumItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// Os cantos de fora (padrão: os do balão em volta).
    pub fn corners(mut self, corners: MediaCorners) -> Self {
        self.corners = corners;
        self
    }
}

impl RenderOnce for ChatAlbum {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { id, items, corners } = self;
        let outer = corners.resolve();
        let count = items.len();
        let spots = layout(count);
        let total_height = height(count);
        let zero = px(0.);
        let mut grid = div()
            .relative()
            .flex_shrink_0()
            .w(px(MEDIA_MAX_WIDTH))
            .h(px(total_height))
            .children(crate::probe::here(
                || format!("{id}/album"),
                // A grade é a mídia do balão (regra 10 dos contratos).
                "media",
                outer,
                Some(count as f32),
            ));
        for (index, (item, (x, y, w, h))) in items.into_iter().zip(spots).enumerate() {
            // Arredondado só onde a peça toca a borda da grade.
            let left = x <= 0.;
            let top = y <= 0.;
            let right = x + w >= MEDIA_MAX_WIDTH - 0.5;
            let bottom = y + h >= total_height - 0.5;
            let tile_corners = Corners {
                top_left: if top && left { outer.top_left } else { zero },
                top_right: if top && right { outer.top_right } else { zero },
                bottom_left: if bottom && left {
                    outer.bottom_left
                } else {
                    zero
                },
                bottom_right: if bottom && right {
                    outer.bottom_right
                } else {
                    zero
                },
            };
            let frame = size(px(w), px(h));
            let tile_id = ElementId::Name(format!("{id}/item-{index}").into());
            let tile: AnyElement = match item.media {
                AlbumMedia::Photo(image) => {
                    let photo = ChatImage::new(tile_id, image, w as u32, h as u32)
                        .frame(frame)
                        .corners(MediaCorners::Custom(tile_corners))
                        .label(item.label);
                    match item.on_click {
                        Some(handler) => photo
                            .on_click(move |event, window, cx| handler(event, window, cx))
                            .into_any_element(),
                        None => photo.into_any_element(),
                    }
                }
                AlbumMedia::Video { poster, duration } => {
                    let video = ChatVideo::new(tile_id, poster, w as u32, h as u32, duration)
                        .frame(frame)
                        .corners(MediaCorners::Custom(tile_corners))
                        .label(item.label);
                    match item.on_click {
                        Some(handler) => video
                            .on_play(move |event, window, cx| handler(event, window, cx))
                            .into_any_element(),
                        None => video.into_any_element(),
                    }
                }
            };
            let more = (index == VISIBLE - 1 && count > VISIBLE)
                .then(|| more_veil(&id, count - VISIBLE, tile_corners, (px(w), px(h))));
            grid = grid.child(
                div()
                    .absolute()
                    .left(px(x))
                    .top(px(y))
                    .w(px(w))
                    .h(px(h))
                    .child(tile)
                    .children(more),
            );
        }
        grid
    }
}

/// O véu com "+N" sobre a última peça visível. Não tem gesto: o clique
/// passa para a peça embaixo (abre a quarta, e o visualizador mostra as
/// outras).
fn more_veil(
    id: &SharedString,
    hidden: usize,
    corners: Corners<Pixels>,
    (w, h): (Pixels, Pixels),
) -> AnyElement {
    div()
        .absolute()
        .left_0()
        .top_0()
        .w(w)
        .h(h)
        .rounded_tl(corners.top_left)
        .rounded_tr(corners.top_right)
        .rounded_bl(corners.bottom_left)
        .rounded_br(corners.bottom_right)
        .bg(crate::drawer::backdrop_color())
        .flex()
        .items_center()
        .justify_center()
        .child(
            Badge::new(ElementId::Name(format!("{id}/more-badge").into()))
                .variant(BadgeVariant::Default)
                .size(BadgeSize::Lg)
                .label(format!("+{hidden}")),
        )
        .children(crate::probe::here(
            || format!("{id}/more"),
            "album-more",
            corners,
            Some(hidden as f32),
        ))
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::{GAP, PAIR_HEIGHT, height, layout};
    use crate::chat_media::MEDIA_MAX_WIDTH;

    #[test]
    fn the_grid_fills_the_width_without_overlap() {
        for count in 1..=9 {
            let spots = layout(count);
            assert_eq!(spots.len(), count.min(4), "{count} peças");
            for (ix, a) in spots.iter().enumerate() {
                assert!(a.0 + a.2 <= MEDIA_MAX_WIDTH + 0.01);
                for b in &spots[ix + 1..] {
                    let apart = a.0 + a.2 + GAP <= b.0 + 0.01
                        || b.0 + b.2 + GAP <= a.0 + 0.01
                        || a.1 + a.3 + GAP <= b.1 + 0.01
                        || b.1 + b.3 + GAP <= a.1 + 0.01;
                    assert!(apart, "{count}: {a:?} e {b:?} se tocam");
                }
            }
        }
        assert_eq!(height(2), PAIR_HEIGHT);
        assert_eq!(height(3), MEDIA_MAX_WIDTH);
        assert_eq!(height(7), MEDIA_MAX_WIDTH);
    }
}
