//! A cena desenhada, em números, para a comparação com o site do coss
//! (recurso `headless`; decisão do usuário de 01/12/2026: comparar o port
//! componente contra componente por números, não por capturas).
//!
//! Infraestrutura de teste (não é componente; não existe no coss ui). O laço sem janela
//! ([`crate::headless`]) abre a janela num `HeadlessAppContext` do GPUI com o
//! [`Recorder`] como renderizador. O GPUI de teste desenha sem apresentar o
//! quadro; `Window::render_to_image` entrega a cena ao renderizador e, quando
//! um roteiro pediu ([`capture`] ou um prazo de [`schedule`], que o laço
//! desenha no instante exato), as primitivas são copiadas em pixels lógicos: quads (caixa,
//! fundo, borda, raios), sombras (forma, elemento, desfoque, cor), sprites
//! (glifo com fonte e tamanho, ícone com o caminho do SVG, imagem), caminhos
//! e sublinhados. O atlas ([`TaggingAtlas`]) é o `HeadlessAtlas` do GPUI que
//! também anota de que é cada sprite.

use std::borrow::Cow;
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use gpui::{
    AtlasKey, AtlasTile, Bounds, DevicePixels, FontId, HeadlessAtlas, Hsla, PlatformAtlas,
    PlatformHeadlessRenderer, Rgba, ScaledPixels, Scene, Size,
};

/// De que é um sprite (anotado pelo atlas quando o GPUI pede a peça).
#[derive(Clone, Debug)]
pub enum SpriteKind {
    Glyph { font: FontId, size: f32 },
    Svg { path: String },
    Image,
    Unknown,
}

/// Uma primitiva, em pixels lógicos da janela.
#[derive(Clone, Debug)]
pub enum Prim {
    Quad {
        bounds: Bounds<f32>,
        clip: Bounds<f32>,
        /// `None`: gradiente ou padrão.
        background: Option<[f32; 4]>,
        border_widths: [f32; 4],
        border_color: [f32; 4],
        radii: [f32; 4],
        order: u32,
    },
    Shadow {
        element: Bounds<f32>,
        shape: Bounds<f32>,
        clip: Bounds<f32>,
        /// O desfoque do CSS (o GPUI guarda a metade, o sigma).
        blur: f32,
        color: [f32; 4],
        inset: bool,
        order: u32,
    },
    Sprite {
        bounds: Bounds<f32>,
        clip: Bounds<f32>,
        color: Option<[f32; 4]>,
        kind: SpriteKind,
        order: u32,
    },
    /// Caminho (`paint_path`): a caixa justa do desenho (`PathPaint::bounds`)
    /// e a cor (`None`: gradiente ou padrão).
    Path {
        bounds: Bounds<f32>,
        clip: Bounds<f32>,
        color: Option<[f32; 4]>,
    },
    Underline {
        bounds: Bounds<f32>,
        clip: Bounds<f32>,
        color: [f32; 4],
        thickness: f32,
    },
}

/// Uma caixa de layout que a cena não mostra ([`layout_box`]): a caixa de
/// fora e as larguras da borda (cima, direita, baixo, esquerda).
#[derive(Clone, Copy, Debug)]
pub struct LayoutBox {
    pub bounds: Bounds<f32>,
    pub border: [f32; 4],
    /// A camada modal da caixa ([`crate::probe::layer`]).
    pub layer: u32,
}

/// Um quadro copiado.
#[derive(Clone, Debug, Default)]
pub struct Frame {
    pub prims: Vec<Prim>,
    /// As caixas de [`layout_box`] desenhadas neste quadro.
    pub layout: Vec<LayoutBox>,
    /// O instante (relógio de [`crate::clock::instant`]) em que foi desenhado.
    pub at: Option<Instant>,
}

thread_local! {
    /// Copiar a cena entregue ao renderizador ([`capture`]).
    static WANT: RefCell<bool> = const { RefCell::new(false) };
    static LAST: RefCell<Option<Frame>> = const { RefCell::new(None) };
    /// Prazos das amostras no tempo ([`schedule`]): o laço sem janela avança
    /// o relógio até eles e o quadro desenhado ali fica guardado.
    static DEADLINES: RefCell<Vec<(Instant, String)>> = const { RefCell::new(Vec::new()) };
    static SAMPLES: RefCell<HashMap<String, Frame>> = RefCell::new(HashMap::new());
    static SCALE: RefCell<f32> = const { RefCell::new(1.) };
    /// As caixas de [`layout_box`] do quadro mais recente e se ele já pintou
    /// (o `prepaint` seguinte começa outro quadro).
    static LAYOUT: RefCell<(bool, Vec<LayoutBox>)> = const { RefCell::new((false, Vec::new())) };
}

/// Marca a caixa de layout do elemento pai para a cena (filho `absolute
/// inset-0`, sem mudar o layout), com as larguras da borda dele.
///
/// O GPUI não pinta borda transparente (`border border-transparent` do Item:
/// `Style::paint` só emite o traço com cor visível, e o fundo sai sem
/// larguras), nem contêiner sem fundo; a cena não sabia que o conteúdo do
/// Item começa 1 px para dentro (o recuo de 13 = 12 + 1 nas telas do Zapzap)
/// nem do contêiner de layout sem fundo. A caixa do filho é a de
/// preenchimento do pai (o Taffy posiciona o absoluto dentro da borda); a de
/// fora soma a borda.
pub fn layout_box(border: [f32; 4]) -> crate::kit::AnyElement {
    use crate::kit::{IntoElement as _, Styled as _, canvas};
    canvas(
        move |bounds, _, _| {
            let x = f32::from(bounds.origin.x) - border[3];
            let y = f32::from(bounds.origin.y) - border[0];
            let w = f32::from(bounds.size.width) + border[1] + border[3];
            let h = f32::from(bounds.size.height) + border[0] + border[2];
            let layer = crate::probe::layer();
            LAYOUT.with(|l| {
                let mut l = l.borrow_mut();
                if l.0 {
                    *l = (false, Vec::new());
                }
                l.1.push(LayoutBox {
                    bounds: Bounds {
                        origin: gpui::point(x, y),
                        size: gpui::size(w, h),
                    },
                    border,
                    layer,
                });
            });
        },
        |_, _, _, _| {
            LAYOUT.with(|l| l.borrow_mut().0 = true);
            crate::probe::painted();
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
    .into_any_element()
}

/// A cena do último quadro desenhado da janela, em números (`None` fora do
/// laço sem janela, onde o renderizador não é o [`Recorder`]).
pub fn capture(window: &crate::kit::Window) -> Option<Frame> {
    set_scale(window.scale_factor());
    WANT.with(|w| *w.borrow_mut() = true);
    LAST.with(|l| *l.borrow_mut() = None);
    let _ = window.render_to_image();
    WANT.with(|w| *w.borrow_mut() = false);
    LAST.with(|l| l.borrow_mut().take())
}

/// Guarda o quadro de um prazo ([`schedule`]) que chegou: o laço sem janela
/// desenhou a janela no instante dele.
pub fn capture_due(window: &crate::kit::Window, now: Instant) {
    let due: Vec<String> = DEADLINES.with(|d| {
        let mut d = d.borrow_mut();
        let split = d.iter().take_while(|(at, _)| *at <= now).count();
        d.drain(..split).map(|(_, label)| label).collect()
    });
    if due.is_empty() {
        return;
    }
    if let Some(frame) = capture(window) {
        for label in due {
            SAMPLES.with(|s| s.borrow_mut().insert(label, frame.clone()));
        }
    }
}

/// Guarda o quadro desenhado no instante `at` com o nome `label` (o laço sem
/// janela avança o relógio exatamente até `at` e desenha ali).
pub fn schedule(at: Instant, label: String) {
    DEADLINES.with(|d| {
        let mut d = d.borrow_mut();
        d.push((at, label));
        d.sort_by_key(|(at, _)| *at);
    });
}

/// O próximo prazo pendente (o laço sem janela não passa dele).
pub fn next_deadline() -> Option<Instant> {
    DEADLINES.with(|d| d.borrow().first().map(|(at, _)| *at))
}

/// O quadro guardado para `label` ([`schedule`]).
pub fn sample(label: &str) -> Option<Frame> {
    SAMPLES.with(|s| s.borrow_mut().remove(label))
}

/// Esquece prazos e amostras (entre roteiros na mesma linha de execução).
pub fn clear() {
    DEADLINES.with(|d| d.borrow_mut().clear());
    SAMPLES.with(|s| s.borrow_mut().clear());
    LAST.with(|l| *l.borrow_mut() = None);
    WANT.with(|w| *w.borrow_mut() = false);
    LAYOUT.with(|l| *l.borrow_mut() = (false, Vec::new()));
}

/// A escala da janela (pixels do dispositivo por pixel lógico), dita pelo
/// laço antes de cada quadro.
pub fn set_scale(scale: f32) {
    SCALE.with(|s| *s.borrow_mut() = scale);
}

fn rgba(color: Hsla) -> [f32; 4] {
    let c = Rgba::from(color);
    [c.r * 255., c.g * 255., c.b * 255., c.a]
}

fn logical(b: Bounds<ScaledPixels>, scale: f32) -> Bounds<f32> {
    Bounds {
        origin: gpui::point(b.origin.x.0 / scale, b.origin.y.0 / scale),
        size: gpui::size(b.size.width.0 / scale, b.size.height.0 / scale),
    }
}

/// Quanto em volta do exemplo entra na amostra (popups que abrem para fora;
/// o mesmo do site em `numbers.mjs`).
pub const MARGIN: f32 = 96.;

fn intersect(a: Bounds<f32>, b: Bounds<f32>) -> Option<Bounds<f32>> {
    let x0 = a.origin.x.max(b.origin.x);
    let y0 = a.origin.y.max(b.origin.y);
    let x1 = (a.origin.x + a.size.width).min(b.origin.x + b.size.width);
    let y1 = (a.origin.y + a.size.height).min(b.origin.y + b.size.height);
    (x1 > x0 && y1 > y0).then(|| Bounds {
        origin: gpui::point(x0, y0),
        size: gpui::size(x1 - x0, y1 - y0),
    })
}

/// Os glifos fora de `area` que estão numa linha de texto com algum glifo
/// dentro dela. Linha: glifos da mesma fonte e tamanho que se sobrepõem na
/// vertical (metade da altura do menor) e ficam a menos de um tamanho de
/// fonte um do outro na horizontal, encadeados.
fn glyph_lines_touching(prims: &[Prim], area: Bounds<f32>) -> std::collections::HashSet<usize> {
    let mut glyphs: Vec<(usize, Bounds<f32>, FontId, f32)> = prims
        .iter()
        .enumerate()
        .filter_map(|(i, p)| match p {
            Prim::Sprite {
                bounds,
                clip,
                kind: SpriteKind::Glyph { font, size },
                ..
            } => intersect(*bounds, *clip).map(|v| (i, v, *font, *size)),
            _ => None,
        })
        .collect();
    let mut out = std::collections::HashSet::new();
    if glyphs.iter().all(|g| intersect(g.1, area).is_some()) {
        return out;
    }
    glyphs.sort_by(|a, b| a.1.origin.y.total_cmp(&b.1.origin.y));
    let mut parent: Vec<usize> = (0..glyphs.len()).collect();
    fn root(parent: &mut [usize], mut i: usize) -> usize {
        while parent[i] != i {
            parent[i] = parent[parent[i]];
            i = parent[i];
        }
        i
    }
    for i in 0..glyphs.len() {
        let (_, a, font, size) = glyphs[i];
        let bottom = a.origin.y + a.size.height;
        for (j, &(_, b, other, other_size)) in glyphs.iter().enumerate().skip(i + 1) {
            if b.origin.y >= bottom {
                break;
            }
            if other != font || other_size != size {
                continue;
            }
            let overlap = bottom.min(b.origin.y + b.size.height) - b.origin.y;
            if overlap < 0.5 * a.size.height.min(b.size.height) {
                continue;
            }
            let gap = (b.origin.x - (a.origin.x + a.size.width))
                .max(a.origin.x - (b.origin.x + b.size.width));
            if gap > size {
                continue;
            }
            let (ra, rb) = (root(&mut parent, i), root(&mut parent, j));
            parent[ra] = rb;
        }
    }
    let mut touching = std::collections::HashSet::new();
    for (i, g) in glyphs.iter().enumerate() {
        if intersect(g.1, area).is_some() {
            touching.insert(root(&mut parent, i));
        }
    }
    for (i, g) in glyphs.iter().enumerate() {
        if intersect(g.1, area).is_none() && touching.contains(&root(&mut parent, i)) {
            out.insert(g.0);
        }
    }
    out
}

fn num(v: f32) -> String {
    let r = (v * 100.).round() / 100.;
    if r == r.trunc() {
        format!("{}", r as i64)
    } else {
        format!("{r}")
    }
}

fn list(values: &[f32]) -> String {
    format!(
        "[{}]",
        values.iter().map(|v| num(*v)).collect::<Vec<_>>().join(",")
    )
}

fn json_str(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Uma amostra em JSON: as primitivas à vista dentro do exemplo (mais
/// [`MARGIN`] em volta), relativas ao canto dele, em pixels lógicos.
pub fn to_json(
    frame: &Frame,
    region: Bounds<gpui::Pixels>,
    container: Option<Bounds<gpui::Pixels>>,
    fonts: &HashMap<FontId, String>,
    label: &str,
    requested: Option<f32>,
    observed: f32,
) -> String {
    let rx = f32::from(region.origin.x);
    let ry = f32::from(region.origin.y);
    let area = Bounds {
        origin: gpui::point(rx - MARGIN, ry - MARGIN),
        size: gpui::size(
            f32::from(region.size.width) + 2. * MARGIN,
            f32::from(region.size.height) + 2. * MARGIN,
        ),
    };
    let rect = |b: Bounds<f32>| {
        list(&[
            b.origin.x - rx,
            b.origin.y - ry,
            b.size.width,
            b.size.height,
        ])
    };
    let lines = glyph_lines_touching(&frame.prims, area);
    let mut prims = Vec::new();
    let mut paths = 0;
    for (index, prim) in frame.prims.iter().enumerate() {
        let item = match prim {
            Prim::Quad {
                bounds,
                clip,
                background,
                border_widths,
                border_color,
                radii,
                order,
            } => {
                // O GPUI pinta um quad com borda e raio em peças (o miolo e
                // as faixas da borda, cada uma com a máscara dela). Um quad
                // que entra na amostra leva todas as peças, também as que
                // caem fora dela (a gaveta de 900 px de altura: sem a faixa
                // de baixo, a borda e os raios viravam 1/0/0/0 e 16/16/0/0).
                let Some(piece) = intersect(*bounds, *clip) else {
                    continue;
                };
                if intersect(*bounds, area).is_none() {
                    continue;
                }
                let visible = intersect(piece, area).unwrap_or(piece);
                format!(
                    "{{\"k\":\"q\",\"b\":{},\"v\":{},\"bg\":{},\"bw\":{},\"bc\":{},\"r\":{},\"o\":{order}}}",
                    rect(*bounds),
                    rect(visible),
                    background
                        .map(|c| list(&c))
                        .unwrap_or_else(|| "null".into()),
                    list(border_widths),
                    list(border_color),
                    list(radii)
                )
            }
            Prim::Shadow {
                element,
                shape,
                clip,
                blur,
                color,
                inset,
                order,
            } => {
                if intersect(*element, *clip)
                    .and_then(|v| intersect(v, area))
                    .is_none()
                {
                    continue;
                }
                format!(
                    "{{\"k\":\"s\",\"e\":{},\"sh\":{},\"blur\":{},\"c\":{},\"in\":{inset},\"o\":{order}}}",
                    rect(*element),
                    rect(*shape),
                    num(*blur),
                    list(color)
                )
            }
            Prim::Sprite {
                bounds,
                clip,
                color,
                kind,
                order,
            } => {
                // Entra se toca a amostra, mas a parte à vista é só a do
                // recorte, não a da margem: o site guarda a tinta inteira de um
                // texto que passa da margem (a primeira letra do popover do
                // group-popup, em x −119, sumia só do nosso lado; pendência (i)).
                let Some(visible) = intersect(*bounds, *clip) else {
                    continue;
                };
                // Um glifo todo fora da margem entra se a linha dele toca a
                // amostra: o site guarda a tinta da linha inteira (a linha
                // longa do "Dialog with scroll inside" saía cortada em 341 px
                // só do nosso lado, e o "Cancel" que passa da margem virava
                // só o "C").
                if intersect(visible, area).is_none() && !lines.contains(&index) {
                    continue;
                }
                let (k, extra) = match kind {
                    SpriteKind::Glyph { font, size } => (
                        "g",
                        format!(
                            ",\"size\":{},\"font\":{}",
                            num(*size),
                            json_str(fonts.get(font).map(String::as_str).unwrap_or("?"))
                        ),
                    ),
                    SpriteKind::Svg { path } => ("i", format!(",\"path\":{}", json_str(path))),
                    SpriteKind::Image => ("img", String::new()),
                    SpriteKind::Unknown => ("u", String::new()),
                };
                format!(
                    "{{\"k\":\"{k}\",\"b\":{},\"v\":{},\"c\":{}{extra},\"o\":{order}}}",
                    rect(*bounds),
                    rect(visible),
                    color.map(|c| list(&c)).unwrap_or_else(|| "null".into())
                )
            }
            Prim::Underline {
                bounds,
                clip,
                color,
                thickness,
            } => {
                let Some(visible) = intersect(*bounds, *clip).and_then(|v| intersect(v, area))
                else {
                    continue;
                };
                format!(
                    "{{\"k\":\"ul\",\"b\":{},\"v\":{},\"c\":{},\"th\":{}}}",
                    rect(*bounds),
                    rect(visible),
                    list(color),
                    num(*thickness)
                )
            }
            Prim::Path {
                bounds,
                clip,
                color,
            } => {
                paths += 1;
                let Some(visible) = intersect(*bounds, *clip).and_then(|v| intersect(v, area))
                else {
                    continue;
                };
                format!(
                    "{{\"k\":\"p\",\"b\":{},\"v\":{},\"c\":{}}}",
                    rect(*bounds),
                    rect(visible),
                    color.map(|c| list(&c)).unwrap_or_else(|| "null".into())
                )
            }
        };
        prims.push(item);
    }
    // As caixas de layout (`k: "l"`): não pintam; a lei do design as usa
    // como contêiner e a borda delas como recuo (`ourFrames`).
    for lb in &frame.layout {
        if intersect(lb.bounds, area).is_none() {
            continue;
        }
        prims.push(format!(
            "{{\"k\":\"l\",\"b\":{},\"bw\":{},\"m\":{}}}",
            rect(lb.bounds),
            list(&lb.border),
            lb.layer
        ));
    }
    let container = container
        .map(|c| {
            list(&[
                f32::from(c.origin.x) - rx,
                f32::from(c.origin.y) - ry,
                f32::from(c.size.width),
                f32::from(c.size.height),
            ])
        })
        .unwrap_or_else(|| "null".into());
    format!(
        "{{\"name\":{},\"t\":{},\"obs\":{},\"region\":{},\"container\":{container},\"paths\":{paths},\"prims\":[{}]}}",
        json_str(label),
        requested.map(num).unwrap_or_else(|| "null".into()),
        num(observed),
        list(&[
            rx,
            ry,
            f32::from(region.size.width),
            f32::from(region.size.height)
        ]),
        prims.join(",")
    )
}

/// O atlas sem placa de vídeo do GPUI, anotando de que é cada peça.
#[derive(Default)]
pub struct TaggingAtlas {
    inner: HeadlessAtlas,
    kinds: Mutex<HashMap<(u32, u32, u32), SpriteKind>>,
}

impl TaggingAtlas {
    fn kind(&self, tile: &AtlasTile) -> SpriteKind {
        self.kinds
            .lock()
            .ok()
            .and_then(|k| {
                k.get(&(
                    tile.texture_id.index,
                    tile.texture_id.kind as u32,
                    tile.tile_id.0,
                ))
                .cloned()
            })
            .unwrap_or(SpriteKind::Unknown)
    }
}

impl PlatformAtlas for TaggingAtlas {
    fn get_or_insert_with<'a>(
        &self,
        key: AtlasKey,
        build: &mut dyn FnMut() -> gpui::Result<Option<(Size<DevicePixels>, Cow<'a, [u8]>)>>,
    ) -> gpui::Result<Option<AtlasTile>> {
        let kind = match &key {
            AtlasKey::Glyph(params) => SpriteKind::Glyph {
                font: params.font_id,
                size: f32::from(params.font_size),
            },
            AtlasKey::Svg(params) => SpriteKind::Svg {
                path: params.path.to_string(),
            },
            AtlasKey::Image(_) => SpriteKind::Image,
        };
        let tile = self.inner.get_or_insert_with(key, build)?;
        if let Some(tile) = &tile
            && let Ok(mut kinds) = self.kinds.lock()
        {
            kinds.insert(
                (
                    tile.texture_id.index,
                    tile.texture_id.kind as u32,
                    tile.tile_id.0,
                ),
                kind,
            );
        }
        Ok(tile)
    }

    fn remove(&self, key: &AtlasKey) {
        self.inner.remove(key);
    }

    fn remove_where(&self, predicate: &mut dyn FnMut(&AtlasKey) -> bool) {
        self.inner.remove_where(predicate);
    }

    fn texture_bytes(&self, texture_id: gpui::AtlasTextureId) -> usize {
        self.inner.texture_bytes(texture_id)
    }

    fn take_glyphs_invalidated(&self) -> bool {
        self.inner.take_glyphs_invalidated()
    }
}

/// O renderizador do laço sem janela: não desenha nada, só copia a cena
/// quando pedida.
pub struct Recorder {
    atlas: Arc<TaggingAtlas>,
}

impl Recorder {
    pub fn new() -> Self {
        Self {
            atlas: Arc::new(TaggingAtlas::default()),
        }
    }

    fn copy(&self, scene: &Scene) -> Frame {
        let scale = SCALE.with(|s| *s.borrow());
        let mut prims = Vec::new();
        let clip = |m: &gpui::ContentMask<ScaledPixels>| logical(m.bounds, scale);
        for q in &scene.quads {
            let w = &q.border_widths;
            let r = &q.corner_radii;
            prims.push(Prim::Quad {
                bounds: logical(q.bounds, scale),
                clip: clip(&q.content_mask),
                background: q.background.as_solid().map(rgba),
                border_widths: [w.top.0, w.right.0, w.bottom.0, w.left.0].map(|v| v / scale),
                border_color: rgba(q.border_color),
                radii: [
                    r.top_left.0,
                    r.top_right.0,
                    r.bottom_right.0,
                    r.bottom_left.0,
                ]
                .map(|v| v / scale),
                order: q.order,
            });
        }
        for s in &scene.shadows {
            prims.push(Prim::Shadow {
                element: logical(s.element_bounds, scale),
                shape: logical(s.shape_bounds, scale),
                clip: clip(&s.content_mask),
                blur: s.blur_radius.0 * 2. / scale,
                color: rgba(s.color),
                inset: s.inset.as_bool(),
                order: s.order,
            });
        }
        for s in &scene.monochrome_sprites {
            prims.push(Prim::Sprite {
                bounds: logical(s.bounds, scale),
                clip: clip(&s.content_mask),
                color: Some(rgba(s.color)),
                kind: self.atlas.kind(&s.tile),
                order: s.order,
            });
        }
        for s in &scene.subpixel_sprites {
            prims.push(Prim::Sprite {
                bounds: logical(s.bounds, scale),
                clip: clip(&s.content_mask),
                color: Some(rgba(s.color)),
                kind: self.atlas.kind(&s.tile),
                order: s.order,
            });
        }
        for s in &scene.polychrome_sprites {
            prims.push(Prim::Sprite {
                bounds: logical(s.bounds, scale),
                clip: clip(&s.content_mask),
                color: None,
                kind: self.atlas.kind(&s.tile),
                order: s.order,
            });
        }
        // Caminhos (`paint_path`: a alça do Textarea, o desenho do Empty): a
        // pintura que o GPUI entrega ao renderizador (`append_to`) traz a
        // caixa justa do desenho, a máscara e a cor; a forma fica com a
        // comparação de pixels.
        let (mut paints, mut curves, mut tiles) = (Vec::new(), Vec::new(), Vec::new());
        for p in &scene.paths {
            paints.clear();
            p.append_to(&mut paints, &mut curves, &mut tiles);
            curves.clear();
            tiles.clear();
            if let Some(paint) = paints.first() {
                prims.push(Prim::Path {
                    bounds: logical(paint.bounds, scale),
                    clip: clip(&paint.content_mask),
                    color: paint.color.as_solid().map(rgba),
                });
            }
        }
        for u in &scene.underlines {
            prims.push(Prim::Underline {
                bounds: logical(u.bounds, scale),
                clip: clip(&u.content_mask),
                color: rgba(u.color),
                thickness: u.thickness.0 / scale,
            });
        }
        Frame {
            prims,
            layout: LAYOUT.with(|l| l.borrow().1.clone()),
            at: Some(crate::clock::instant()),
        }
    }
}

impl Default for Recorder {
    fn default() -> Self {
        Self::new()
    }
}

impl PlatformHeadlessRenderer for Recorder {
    /// O GPUI de teste desenha sem apresentar o quadro; `Window::render_to_image`
    /// entrega a última cena aqui: ela é copiada ([`capture`]) e a imagem
    /// devolvida é vazia (os pixels ficam com a janela real).
    fn render_scene_to_image(
        &mut self,
        scene: &Scene,
        _size: Size<DevicePixels>,
    ) -> gpui::Result<image::RgbaImage> {
        if WANT.with(|w| std::mem::replace(&mut *w.borrow_mut(), false)) {
            let frame = self.copy(scene);
            LAST.with(|l| *l.borrow_mut() = Some(frame));
        }
        Ok(image::RgbaImage::new(1, 1))
    }

    fn render_scene(&mut self, _scene: &Scene, _size: Size<DevicePixels>) -> gpui::Result<()> {
        Ok(())
    }

    fn sprite_atlas(&self) -> Arc<dyn PlatformAtlas> {
        self.atlas.clone()
    }
}
