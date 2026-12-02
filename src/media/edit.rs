//! Girar e cortar uma foto: a geometria do corte e os pixels da imagem
//! gerada. Sem motor nem plataforma (só o crate `image`), sempre compilado:
//! o [`crate::photo_editor`] guarda um [`Edit`] e o aplicativo gera a
//! imagem nova com [`apply`], sem tocar no arquivo original.
//!
//! As medidas são pixels da foto **já girada** e no tamanho original
//! (`original`, na orientação EXIF): a mesma edição vale para a prévia
//! reduzida e para a foto inteira ([`apply`] converte a escala).

pub use image::RgbaImage;
use image::imageops;

/// Um retângulo em pixels da foto girada.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Crop {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Crop {
    /// A foto inteira (`w` × `h`).
    pub fn full(w: f32, h: f32) -> Self {
        Self { x: 0., y: 0., w, h }
    }

    fn right(self) -> f32 {
        self.x + self.w
    }

    fn bottom(self) -> f32 {
        self.y + self.h
    }
}

/// A proporção do corte.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Ratio {
    /// Livre: cada lado anda sozinho.
    Free,
    /// A da foto (girada).
    Original,
    Square,
    /// 4:3, deitada.
    Landscape,
    /// 3:4, em pé.
    Portrait,
    /// 16:9.
    Wide,
    /// 9:16.
    Tall,
}

impl Ratio {
    /// Na ordem dos botões.
    pub const ALL: [Ratio; 7] = [
        Ratio::Free,
        Ratio::Original,
        Ratio::Square,
        Ratio::Landscape,
        Ratio::Portrait,
        Ratio::Wide,
        Ratio::Tall,
    ];

    /// Largura ÷ altura numa foto (girada) de `w` × `h`; `None` na livre.
    pub fn value(self, w: f32, h: f32) -> Option<f32> {
        match self {
            Ratio::Free => None,
            Ratio::Original => Some(w / h.max(1.)),
            Ratio::Square => Some(1.),
            Ratio::Landscape => Some(4. / 3.),
            Ratio::Portrait => Some(3. / 4.),
            Ratio::Wide => Some(16. / 9.),
            Ratio::Tall => Some(9. / 16.),
        }
    }

    /// A mesma escolha depois de girar 90° (a deitada vira em pé).
    pub fn turned(self) -> Self {
        match self {
            Ratio::Landscape => Ratio::Portrait,
            Ratio::Portrait => Ratio::Landscape,
            Ratio::Wide => Ratio::Tall,
            Ratio::Tall => Ratio::Wide,
            other => other,
        }
    }

    /// O nome curto ("1:1"); a livre e a original têm o nome do app.
    pub fn short(self) -> &'static str {
        match self {
            Ratio::Free => "free",
            Ratio::Original => "original",
            Ratio::Square => "1:1",
            Ratio::Landscape => "4:3",
            Ratio::Portrait => "3:4",
            Ratio::Wide => "16:9",
            Ratio::Tall => "9:16",
        }
    }
}

/// A parte do corte que o ponteiro arrasta.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Handle {
    /// O retângulo inteiro.
    Move,
    N,
    S,
    E,
    W,
    NE,
    NW,
    SE,
    SW,
}

impl Handle {
    pub const CORNERS: [Handle; 4] = [Handle::NW, Handle::NE, Handle::SW, Handle::SE];
    pub const EDGES: [Handle; 4] = [Handle::N, Handle::S, Handle::W, Handle::E];

    pub fn name(self) -> &'static str {
        match self {
            Handle::Move => "move",
            Handle::N => "n",
            Handle::S => "s",
            Handle::E => "e",
            Handle::W => "w",
            Handle::NE => "ne",
            Handle::NW => "nw",
            Handle::SE => "se",
            Handle::SW => "sw",
        }
    }

    fn moves_left(self) -> bool {
        matches!(self, Handle::W | Handle::NW | Handle::SW)
    }

    fn moves_right(self) -> bool {
        matches!(self, Handle::E | Handle::NE | Handle::SE)
    }

    fn moves_top(self) -> bool {
        matches!(self, Handle::N | Handle::NE | Handle::NW)
    }

    fn moves_bottom(self) -> bool {
        matches!(self, Handle::S | Handle::SE | Handle::SW)
    }
}

/// Uma edição: quartos de volta no sentido anti-horário e o corte na foto
/// já girada.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Edit {
    pub turns: u8,
    pub crop: Crop,
}

/// O tamanho de uma foto de `w` × `h` depois de `turns` quartos de volta.
pub fn turned_size(w: u32, h: u32, turns: u8) -> (u32, u32) {
    if turns % 2 == 1 { (h, w) } else { (w, h) }
}

impl Edit {
    /// Nada mudado numa foto de `w` × `h`.
    pub fn identity(w: u32, h: u32) -> Self {
        Self {
            turns: 0,
            crop: Crop::full(w as f32, h as f32),
        }
    }

    /// Se a edição não muda a foto de `w` × `h` (girada zero vezes e sem
    /// corte de pelo menos meio pixel).
    pub fn is_identity(&self, w: u32, h: u32) -> bool {
        self.turns.is_multiple_of(4) && pixel_rect(self.crop, w, h) == (0, 0, w, h)
    }

    /// O tamanho da imagem gerada a partir da foto de `w` × `h`.
    pub fn output_size(&self, w: u32, h: u32) -> (u32, u32) {
        let (tw, th) = turned_size(w, h, self.turns);
        let (_, _, cw, ch) = pixel_rect(self.crop, tw, th);
        (cw, ch)
    }

    /// Mais um quarto de volta no sentido anti-horário (`left`) ou horário,
    /// numa foto de `w` × `h` (sem girar): o corte gira junto.
    pub fn turn(self, left: bool, w: u32, h: u32) -> Self {
        let (tw, th) = turned_size(w, h, self.turns);
        let (tw, th) = (tw as f32, th as f32);
        let c = self.crop;
        if left {
            // (x, y) → (y, largura − x).
            Self {
                turns: (self.turns + 1) % 4,
                crop: Crop {
                    x: c.y,
                    y: tw - c.right(),
                    w: c.h,
                    h: c.w,
                },
            }
        } else {
            // (x, y) → (altura − y, x).
            Self {
                turns: (self.turns + 3) % 4,
                crop: Crop {
                    x: th - c.bottom(),
                    y: c.x,
                    w: c.h,
                    h: c.w,
                },
            }
        }
    }
}

/// O corte em pixels inteiros dentro de `w` × `h`: (x, y, largura, altura),
/// pelo menos 1 × 1.
pub fn pixel_rect(crop: Crop, w: u32, h: u32) -> (u32, u32, u32, u32) {
    let x = crop.x.round().clamp(0., w.saturating_sub(1) as f32) as u32;
    let y = crop.y.round().clamp(0., h.saturating_sub(1) as f32) as u32;
    let right = crop.right().round().clamp(x as f32 + 1., w as f32) as u32;
    let bottom = crop.bottom().round().clamp(y as f32 + 1., h as f32) as u32;
    (x, y, right - x, bottom - y)
}

/// `v` entre `lo` e `hi`, sem pânico quando o arredondamento de `f32` deixa
/// `hi` um pouco abaixo de `lo` (fica `lo`).
fn clamp(v: f32, lo: f32, hi: f32) -> f32 {
    v.max(lo).min(hi.max(lo))
}

/// O maior corte com a proporção `ratio` dentro de `w` × `h`, centrado em
/// `center` (empurrado para dentro se passar da borda).
pub fn fit_ratio(w: f32, h: f32, ratio: f32, center: (f32, f32)) -> Crop {
    let (cw, ch) = if w / h > ratio {
        (h * ratio, h)
    } else {
        (w, w / ratio)
    };
    // `w / ratio` pode passar de `h` por alguns ulps (a proporção da foto).
    let (cw, ch) = (cw.min(w), ch.min(h));
    let x = clamp(center.0 - cw / 2., 0., w - cw);
    let y = clamp(center.1 - ch / 2., 0., h - ch);
    Crop { x, y, w: cw, h: ch }
}

/// O corte `start` com a parte `handle` arrastada `(dx, dy)` pixels da
/// foto girada (`w` × `h`), sem sair dela e sem ficar menor que `min` de
/// lado; com `ratio`, os cantos mantêm a proporção (ancorados no canto
/// oposto) e as bordas também (crescendo para os dois lados).
pub fn drag(
    start: Crop,
    handle: Handle,
    (dx, dy): (f32, f32),
    (w, h): (f32, f32),
    ratio: Option<f32>,
    min: f32,
) -> Crop {
    // O mínimo nunca passa do corte de agora: girar ou encolher a janela
    // muda a escala (e o mínimo em pixels da foto) com o corte pequeno.
    let min = min.min(w).min(h).min(start.w).min(start.h).max(0.);
    if handle == Handle::Move {
        return Crop {
            x: clamp(start.x + dx, 0., w - start.w),
            y: clamp(start.y + dy, 0., h - start.h),
            ..start
        };
    }
    let (mut left, mut top, mut right, mut bottom) =
        (start.x, start.y, start.right(), start.bottom());
    if handle.moves_left() {
        left = clamp(left + dx, 0., right - min);
    }
    if handle.moves_right() {
        right = clamp(right + dx, left + min, w);
    }
    if handle.moves_top() {
        top = clamp(top + dy, 0., bottom - min);
    }
    if handle.moves_bottom() {
        bottom = clamp(bottom + dy, top + min, h);
    }
    let Some(ratio) = ratio else {
        return Crop {
            x: left,
            y: top,
            w: right - left,
            h: bottom - top,
        };
    };
    let horizontal = handle.moves_left() || handle.moves_right();
    let vertical = handle.moves_top() || handle.moves_bottom();
    if horizontal && vertical {
        // Canto: o lado que mais andou manda; o canto oposto fica.
        let (ax, ay) = (
            if handle.moves_left() { right } else { left },
            if handle.moves_top() { bottom } else { top },
        );
        let room_w = if handle.moves_left() { ax } else { w - ax };
        let room_h = if handle.moves_top() { ay } else { h - ay };
        let mut cw = right - left;
        let mut ch = bottom - top;
        if cw / ch > ratio {
            ch = cw / ratio;
        } else {
            cw = ch * ratio;
        }
        let scale = (room_w / cw).min(room_h / ch).min(1.);
        cw *= scale;
        ch *= scale;
        let side = min / cw.min(ch);
        if side > 1. {
            cw *= side;
            ch *= side;
        }
        // Crescer até o mínimo não pode sair da foto.
        let room = (room_w / cw).min(room_h / ch).min(1.);
        cw *= room;
        ch *= room;
        let x = if handle.moves_left() { ax - cw } else { ax };
        let y = if handle.moves_top() { ay - ch } else { ay };
        return Crop { x, y, w: cw, h: ch };
    }
    // Borda: o outro lado cresce para os dois lados, centrado.
    if horizontal {
        let cw = right - left;
        let cy = start.y + start.h / 2.;
        let ch = (cw / ratio).min(h);
        let cw = ch * ratio;
        let x = if handle.moves_left() {
            right - cw
        } else {
            left
        };
        Crop {
            x,
            y: clamp(cy - ch / 2., 0., h - ch),
            w: cw,
            h: ch,
        }
    } else {
        let ch = bottom - top;
        let cx = start.x + start.w / 2.;
        let cw = (ch * ratio).min(w);
        let ch = cw / ratio;
        let y = if handle.moves_top() { bottom - ch } else { top };
        Crop {
            x: clamp(cx - cw / 2., 0., w - cw),
            y,
            w: cw,
            h: ch,
        }
    }
}

/// `turns` quartos de volta no sentido anti-horário.
pub fn rotate(image: &RgbaImage, turns: u8) -> RgbaImage {
    match turns % 4 {
        1 => imageops::rotate270(image),
        2 => imageops::rotate180(image),
        3 => imageops::rotate90(image),
        _ => image.clone(),
    }
}

/// A imagem gerada: `image` (a foto decodificada, talvez reduzida, de uma
/// foto de `original` pixels na orientação dela) girada e cortada pela
/// `edit`. O original não muda.
pub fn apply(image: &RgbaImage, edit: &Edit, original: (u32, u32)) -> RgbaImage {
    let turned = rotate(image, edit.turns);
    let (ow, oh) = turned_size(original.0, original.1, edit.turns);
    let sx = turned.width() as f32 / ow.max(1) as f32;
    let sy = turned.height() as f32 / oh.max(1) as f32;
    let crop = Crop {
        x: edit.crop.x * sx,
        y: edit.crop.y * sy,
        w: edit.crop.w * sx,
        h: edit.crop.h * sy,
    };
    let (x, y, w, h) = pixel_rect(crop, turned.width(), turned.height());
    imageops::crop_imm(&turned, x, y, w, h).to_image()
}

#[cfg(test)]
mod review_tests {
    use super::{Crop, Handle, Ratio, drag, fit_ratio};

    /// A proporção da própria foto em tamanhos em que `w / ratio` passa de
    /// `h` por alguns ulps: nada de pânico, e o corte fica dentro.
    #[test]
    fn original_ratio_never_panics() {
        for (w, h) in [
            (605., 900.),
            (608., 900.),
            (625., 900.),
            (724., 1440.),
            (106., 3000.),
            (118., 1600.),
        ] {
            let ratio = Ratio::Original.value(w, h).unwrap();
            let crop = fit_ratio(w, h, ratio, (w / 2., h / 2.));
            assert!(crop.x >= 0. && crop.y >= 0. && crop.x + crop.w <= w && crop.y + crop.h <= h);
        }
    }

    /// Corte mais fino que o mínimo (a escala mudou ao girar): arrastar
    /// não entra em pânico e não sai da foto.
    #[test]
    fn a_crop_thinner_than_min_still_drags() {
        let start = Crop {
            x: 3799.,
            y: 0.,
            w: 201.,
            h: 201.,
        };
        for handle in [
            Handle::S,
            Handle::E,
            Handle::W,
            Handle::N,
            Handle::SE,
            Handle::NW,
        ] {
            for ratio in [None, Some(1.)] {
                let c = drag(start, handle, (30., 30.), (4000., 1000.), ratio, 294.);
                assert!(c.x >= -0.01 && c.y >= -0.01, "{handle:?} {c:?}");
                assert!(
                    c.x + c.w <= 4000.01 && c.y + c.h <= 1000.01,
                    "{handle:?} {c:?}"
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgba;

    const RED: Rgba<u8> = Rgba([255, 0, 0, 255]);
    const GREEN: Rgba<u8> = Rgba([0, 255, 0, 255]);
    const BLUE: Rgba<u8> = Rgba([0, 0, 255, 255]);
    const WHITE: Rgba<u8> = Rgba([255, 255, 255, 255]);

    /// 40 × 20: quatro quadrantes, vermelho em cima à esquerda, verde em
    /// cima à direita, azul embaixo à esquerda, branco embaixo à direita.
    fn quadrants() -> RgbaImage {
        RgbaImage::from_fn(40, 20, |x, y| match (x < 20, y < 10) {
            (true, true) => RED,
            (false, true) => GREEN,
            (true, false) => BLUE,
            (false, false) => WHITE,
        })
    }

    #[test]
    fn turning_left_moves_the_top_right_corner_to_the_top_left() {
        let out = apply(
            &quadrants(),
            &Edit::identity(40, 20).turn(true, 40, 20),
            (40, 20),
        );
        assert_eq!(out.dimensions(), (20, 40));
        assert_eq!(*out.get_pixel(0, 0), GREEN);
        assert_eq!(*out.get_pixel(19, 0), WHITE);
        assert_eq!(*out.get_pixel(0, 39), RED);
        assert_eq!(*out.get_pixel(19, 39), BLUE);
    }

    #[test]
    fn turning_right_moves_the_top_left_corner_to_the_top_right() {
        let out = apply(
            &quadrants(),
            &Edit::identity(40, 20).turn(false, 40, 20),
            (40, 20),
        );
        assert_eq!(out.dimensions(), (20, 40));
        assert_eq!(*out.get_pixel(19, 0), RED);
        assert_eq!(*out.get_pixel(0, 0), BLUE);
        assert_eq!(*out.get_pixel(19, 39), GREEN);
        assert_eq!(*out.get_pixel(0, 39), WHITE);
    }

    #[test]
    fn four_turns_either_way_are_nothing() {
        let mut edit = Edit::identity(40, 20);
        for _ in 0..4 {
            edit = edit.turn(true, 40, 20);
        }
        assert!(edit.is_identity(40, 20));
        let mut edit = Edit::identity(40, 20).turn(true, 40, 20);
        edit = edit.turn(false, 40, 20);
        assert!(edit.is_identity(40, 20), "{edit:?}");
    }

    #[test]
    fn the_crop_keeps_only_the_chosen_pixels() {
        let edit = Edit {
            turns: 0,
            crop: Crop {
                x: 20.,
                y: 0.,
                w: 20.,
                h: 10.,
            },
        };
        let out = apply(&quadrants(), &edit, (40, 20));
        assert_eq!(out.dimensions(), (20, 10));
        assert!(out.pixels().all(|p| *p == GREEN));
    }

    #[test]
    fn the_crop_turns_with_the_photo() {
        // Corta o verde e gira: o verde continua sendo o que sobra.
        let edit = Edit {
            turns: 0,
            crop: Crop {
                x: 20.,
                y: 0.,
                w: 20.,
                h: 10.,
            },
        }
        .turn(true, 40, 20);
        assert_eq!(edit.output_size(40, 20), (10, 20));
        let out = apply(&quadrants(), &edit, (40, 20));
        assert_eq!(out.dimensions(), (10, 20));
        assert!(out.pixels().all(|p| *p == GREEN));
    }

    #[test]
    fn a_reduced_preview_gets_the_same_crop_at_its_scale() {
        // A foto original tem 400 × 200; a decodificada, 40 × 20.
        let edit = Edit {
            turns: 0,
            crop: Crop {
                x: 0.,
                y: 100.,
                w: 200.,
                h: 100.,
            },
        };
        let out = apply(&quadrants(), &edit, (400, 200));
        assert_eq!(out.dimensions(), (20, 10));
        assert!(out.pixels().all(|p| *p == BLUE));
    }

    #[test]
    fn dragging_never_leaves_the_photo_nor_shrinks_below_the_minimum() {
        let full = Crop::full(400., 300.);
        let moved = drag(full, Handle::NW, (500., 500.), (400., 300.), None, 48.);
        assert_eq!((moved.w, moved.h), (48., 48.));
        assert_eq!((moved.right(), moved.bottom()), (400., 300.));
        let grown = drag(moved, Handle::Move, (-900., -900.), (400., 300.), None, 48.);
        assert_eq!((grown.x, grown.y), (0., 0.));
        let side = drag(full, Handle::E, (-100., 0.), (400., 300.), None, 48.);
        assert_eq!((side.x, side.w, side.h), (0., 300., 300.));
    }

    #[test]
    fn a_fixed_ratio_survives_every_handle() {
        let bounds = (400., 300.);
        let start = fit_ratio(400., 300., 1., (200., 150.));
        assert_eq!((start.w, start.h), (300., 300.));
        for handle in Handle::CORNERS.into_iter().chain(Handle::EDGES) {
            for delta in [(-60., -20.), (40., 70.), (-500., 500.)] {
                let out = drag(start, handle, delta, bounds, Some(1.), 48.);
                assert!(
                    (out.w - out.h).abs() < 0.01,
                    "{handle:?} {delta:?}: {out:?}"
                );
                assert!(
                    out.x >= -0.01 && out.y >= -0.01,
                    "{handle:?} {delta:?}: {out:?}"
                );
                assert!(
                    out.right() <= 400.01 && out.bottom() <= 300.01,
                    "{handle:?} {delta:?}: {out:?}"
                );
                assert!(out.w >= 47.99, "{handle:?} {delta:?}: {out:?}");
            }
        }
    }

    #[test]
    fn ratios_fit_inside_and_turn_with_the_photo() {
        let wide = fit_ratio(400., 300., 16. / 9., (200., 150.));
        assert_eq!(wide.w, 400.);
        assert!((wide.h - 225.).abs() < 0.01);
        assert_eq!(Ratio::Wide.turned(), Ratio::Tall);
        assert_eq!(Ratio::Square.turned(), Ratio::Square);
        assert_eq!(Ratio::Original.value(400., 300.), Some(400. / 300.));
    }
}
