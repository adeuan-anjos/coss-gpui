//! Avatar — `apps/ui/registry/default/ui/avatar.tsx` do coss ui.
//!
//! Círculo de `--avatar-size` (32 px por padrão), `overflow-hidden`,
//! `font-medium`, texto a 0,375 do tamanho com `leading-none`. A imagem cobre
//! o círculo (`object-cover`); o fallback (iniciais) fica em `bg-border` e
//! aparece desde o primeiro quadro enquanto a imagem carrega, ou se ela falhar.
//! O `AvatarFallback` aceita qualquer filho; aqui, o texto
//! ([`Avatar::fallback`]) ou um ícone ([`Avatar::icon`]).
//!
//! O [`AvatarGroup`] sobrepõe os avatares em 30% do tamanho com uma folga de
//! `tamanho / 16`. No original, a folga é um recorte transparente feito com
//! `mask-image`; o GPUI não tem máscara, então a folga é um anel da cor da
//! superfície ([`AvatarGroup::surface`]) em volta do avatar de cima. Numa
//! superfície lisa o resultado é o mesmo; sobre imagens ou degradês, não.

use std::hash::{DefaultHasher, Hash as _, Hasher as _};
use std::sync::Arc;

#[allow(unused_imports)]
use crate::engine::prelude::*;
use crate::icon::{Icon, IconName};
use crate::kit::{
    AnyElement, App, ElementId, FontWeight, Hsla, ImageSource, InteractiveElement as _,
    IntoElement, ObjectFit, ParentElement, RenderOnce, SharedString, Styled, StyledImage, Window,
    div, img, prelude::FluentBuilder as _, px,
};
use crate::theme::ActiveTheme;

/// `--spacing(8)`.
pub const DEFAULT_SIZE: f32 = 32.;

/// Id da imagem, tirado da origem dela: sem id, o `img` do GPUI não guarda o
/// estado de carregamento e nunca mostra o `with_loading`.
pub(crate) fn image_id(image: &ImageSource) -> ElementId {
    let key = match image {
        ImageSource::Resource(resource) => {
            let mut hasher = DefaultHasher::new();
            resource.hash(&mut hasher);
            hasher.finish()
        }
        ImageSource::Render(image) => Arc::as_ptr(image) as usize as u64,
        ImageSource::Image(image) => Arc::as_ptr(image) as usize as u64,
        ImageSource::Custom(load) => Arc::as_ptr(load) as *const () as usize as u64,
    };
    ElementId::NamedInteger("avatar-image".into(), key)
}

#[derive(IntoElement)]
pub struct Avatar {
    size: f32,
    radius: Option<f32>,
    image: Option<ImageSource>,
    fallback: Option<SharedString>,
    icon: Option<IconName>,
    fallback_color: Option<Hsla>,
    fallback_background: Option<Hsla>,
    text_size: Option<f32>,
    /// Deslocamento horizontal das iniciais (o `--avatar-nudge` do grupo).
    nudge: f32,
    /// Texto em `--muted-foreground` (o AvatarGroupCount).
    muted: bool,
}

impl Avatar {
    pub fn new() -> Self {
        Self {
            size: DEFAULT_SIZE,
            radius: None,
            image: None,
            fallback: None,
            icon: None,
            fallback_color: None,
            fallback_background: None,
            text_size: None,
            nudge: 0.,
            muted: false,
        }
    }

    /// Diâmetro em px (`--avatar-size`). Fonte e geometria do grupo seguem.
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// Raio dos cantos no lugar do círculo (`className="rounded-md"`).
    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = Some(radius);
        self
    }

    /// Foto; cobre o fallback quando carregada.
    pub fn image(mut self, image: impl Into<ImageSource>) -> Self {
        self.image = Some(image.into());
        self
    }

    /// Texto exibido sem foto (normalmente as iniciais).
    pub fn fallback(mut self, text: impl Into<SharedString>) -> Self {
        self.fallback = Some(text.into());
        self
    }

    /// Um ícone no lugar das iniciais, com metade do tamanho do avatar: uma base,
    /// uma pasta, o que não é uma pessoa. Com [`Self::radius`], um quadrado de
    /// cantos arredondados. A cor é a de [`Self::fallback_color`].
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Cor do texto ou do ícone do fallback (padrão: a cor herdada).
    pub fn fallback_color(mut self, color: Hsla) -> Self {
        self.fallback_color = Some(color);
        self
    }

    /// Fundo do fallback no lugar do `bg-border` (`className` do
    /// `AvatarFallback`, como `bg-orange-100`).
    pub fn fallback_background(mut self, color: Hsla) -> Self {
        self.fallback_background = Some(color);
        self
    }

    /// Tamanho do texto (`text-[.625rem]` no `className` do Avatar); padrão
    /// 37,5% do tamanho.
    pub fn text_size(mut self, size: f32) -> Self {
        self.text_size = Some(size);
        self
    }

    /// Iniciais de um nome: primeira letra das duas primeiras palavras.
    pub fn initials(name: &str) -> SharedString {
        name.split_whitespace()
            .take(2)
            .filter_map(|word| word.chars().next())
            .flat_map(char::to_uppercase)
            .collect::<String>()
            .into()
    }
}

impl Default for Avatar {
    fn default() -> Self {
        Self::new()
    }
}

impl RenderOnce for Avatar {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let size = px(self.size);
        let radius = self.radius.map(px).unwrap_or(size / 2.).min(size / 2.);
        let nudge = px(self.nudge);
        let fallback_color = self
            .fallback_color
            .or(self.muted.then_some(theme.muted_foreground));
        div()
            .relative()
            .flex_shrink_0()
            .size(size)
            .rounded(radius)
            .overflow_hidden()
            .font_weight(FontWeight::MEDIUM)
            .text_size(self.text_size.map(px).unwrap_or(size * 0.375))
            .line_height(self.text_size.map(px).unwrap_or(size * 0.375))
            .map(|this| {
                // AvatarFallback: `absolute inset-0 flex items-center justify-center bg-border`.
                // Como no Base UI, só aparece sem imagem, enquanto ela carrega
                // ou se ela falhar; por trás de uma imagem com transparência
                // não sobra nada.
                let border = self.fallback_background.unwrap_or(theme.border);
                let text = self.fallback.filter(|_| self.icon.is_none());
                let icon = self.icon;
                let icon_size = (self.size / 2.).round();
                let fallback = move || {
                    div()
                        .absolute()
                        .inset_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(radius)
                        .bg(border)
                        .when(nudge > px(0.), |this| this.pl(nudge * 2.))
                        .when(nudge < px(0.), |this| this.pr(-nudge * 2.))
                        .when_some(fallback_color, |this, color| this.text_color(color))
                        // O texto ocupa a largura e se centraliza por dentro:
                        // centralizado como caixa, ele cairia ~0,5 px à
                        // esquerda (o GPUI arredonda para cima a largura
                        // medida do texto e encaixa a caixa no pixel).
                        .children(
                            text.clone()
                                .map(|text| div().flex_1().min_w_0().text_center().child(text)),
                        )
                        .children(icon.map(|icon| {
                            Icon::new(icon)
                                .size(icon_size)
                                .when_some(fallback_color, Icon::color)
                        }))
                        .into_any_element()
                };
                match self.image {
                    Some(image) => this.child(
                        img(image.clone())
                            .id(image_id(&image))
                            .absolute()
                            .inset_0()
                            .size_full()
                            .rounded(radius)
                            .object_fit(ObjectFit::Cover)
                            // O `AvatarFallback` do Base UI aparece já (sem `delay`).
                            .loading_delay(std::time::Duration::ZERO)
                            .with_loading(fallback.clone())
                            .with_fallback(fallback),
                    ),
                    None => this.child(fallback()),
                }
            })
    }
}

/// Qual ponta da pilha fica inteira (`topmost`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Topmost {
    #[default]
    First,
    Last,
}

/// AvatarGroup: avatares sobrepostos.
#[derive(IntoElement)]
pub struct AvatarGroup {
    size: f32,
    topmost: Topmost,
    avatars: Vec<Avatar>,
    surface: Option<Hsla>,
    overlap: Option<f32>,
    gap: Option<f32>,
}

impl AvatarGroup {
    pub fn new() -> Self {
        Self {
            size: DEFAULT_SIZE,
            topmost: Topmost::First,
            avatars: Vec::new(),
            surface: None,
            overlap: None,
            gap: None,
        }
    }

    /// Tamanho de todos os avatares do grupo (`--avatar-size`).
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    pub fn topmost(mut self, topmost: Topmost) -> Self {
        self.topmost = topmost;
        self
    }

    pub fn avatar(mut self, avatar: Avatar) -> Self {
        self.avatars.push(avatar);
        self
    }

    /// AvatarGroupCount: o "+N" do fim da pilha, em `--muted-foreground`.
    pub fn count(mut self, text: impl Into<SharedString>) -> Self {
        let mut count = Avatar::new().fallback(text);
        count.muted = true;
        self.avatars.push(count);
        self
    }

    /// Cor por trás do grupo, usada na folga entre avatares (padrão: `--background`).
    pub fn surface(mut self, color: Hsla) -> Self {
        self.surface = Some(color);
        self
    }

    /// `--avatar-overlap` em px (padrão: 30% do tamanho).
    pub fn overlap(mut self, overlap: f32) -> Self {
        self.overlap = Some(overlap);
        self
    }

    /// `--avatar-gap` em px (padrão: tamanho / 16).
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = Some(gap);
        self
    }
}

impl Default for AvatarGroup {
    fn default() -> Self {
        Self::new()
    }
}

impl RenderOnce for AvatarGroup {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let surface = self.surface.unwrap_or(cx.theme().background);
        let size = self.size;
        let overlap = self.overlap.unwrap_or(size * 0.3);
        let gap = self.gap.unwrap_or(size / 16.);
        // `--avatar-nudge: calc((overlap + gap) * 0.3)`.
        let nudge = (overlap + gap) * 0.3;
        let count = self.avatars.len();
        let topmost = self.topmost;
        let ring = px(gap);
        let items: Vec<AnyElement> = self
            .avatars
            .into_iter()
            .enumerate()
            .map(|(ix, mut avatar)| {
                avatar.size = size;
                // O avatar recortado afasta as iniciais do corte.
                let clipped = match topmost {
                    Topmost::First => ix > 0,
                    Topmost::Last => ix + 1 < count,
                };
                if clipped {
                    avatar.nudge = match topmost {
                        Topmost::First => nudge,
                        Topmost::Last => -nudge,
                    };
                }
                // Quem fica por cima do vizinho leva o anel da folga.
                let covers_neighbour = match topmost {
                    Topmost::First => ix + 1 < count,
                    Topmost::Last => ix > 0,
                };
                div()
                    .relative()
                    .flex_shrink_0()
                    .size(px(size))
                    .when(covers_neighbour, |this| {
                        this.child(
                            div()
                                .absolute()
                                .top(-ring)
                                .left(-ring)
                                .size(px(size) + ring * 2.)
                                .rounded(
                                    px(avatar.radius.unwrap_or(size / 2.).min(size / 2.)) + ring,
                                )
                                .bg(surface),
                        )
                    })
                    .child(div().absolute().inset_0().child(avatar))
                    .into_any_element()
            })
            .collect();
        // Quem fica por cima é pintado depois: com `topmost="first"`, a
        // ordem de pintura é invertida e a fila também, para o primeiro
        // continuar à esquerda.
        let reversed = topmost == Topmost::First;
        let mut items = items;
        if reversed {
            items.reverse();
        }
        let last = items.len().saturating_sub(1);
        let items: Vec<AnyElement> = items
            .into_iter()
            .enumerate()
            .map(|(ix, item)| {
                // `*:not-first:-ms-(--avatar-group-overlap)`, no sentido visual.
                let overlapped = if reversed { ix < last } else { ix > 0 };
                if overlapped {
                    div().ml(px(-overlap)).child(item).into_any_element()
                } else {
                    item
                }
            })
            .collect();
        div()
            .flex()
            .items_center()
            .when(reversed, |this| this.flex_row_reverse())
            .children(items)
    }
}
