//! Sources e InlineCitation: de onde veio a resposta.
//! **Não existe no coss ui** (extensão, ver [`super`]).
//!
//! As fontes ficam no fim da resposta, numa linha que abre a lista. A citação
//! fica ao lado da frase: uma etiqueta com o site, e ao apontar para ela, o
//! título e o trecho.

use std::rc::Rc;

use crate::badge::{Badge, BadgeVariant};
use crate::button::{Button, ButtonSize, ButtonVariant};
use crate::chat_media::link_domain;
use crate::frame::{FrameDescription, FrameTitle};
use crate::icon::IconName;
use crate::kit::{
    App, ElementId, IntoElement, ParentElement as _, RenderOnce, SharedString, Styled as _, Window,
    div, prelude::FluentBuilder as _, px,
};
use crate::popover::Popover;
use crate::separator::Separator;

use super::{TraceCollapsible, TraceLine};

/// Uma página que o agente usou.
#[derive(Clone, Debug)]
pub struct Source {
    url: SharedString,
    title: Option<SharedString>,
    quote: Option<SharedString>,
}

impl Source {
    pub fn new(url: impl Into<SharedString>) -> Self {
        Self {
            url: url.into(),
            title: None,
            quote: None,
        }
    }

    /// Sem título, aparece o site.
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// O trecho em que a resposta se apoia.
    pub fn quote(mut self, quote: impl Into<SharedString>) -> Self {
        self.quote = Some(quote.into());
        self
    }

    fn site(&self) -> SharedString {
        link_domain(&self.url)
    }

    fn name(&self) -> SharedString {
        self.title.clone().unwrap_or_else(|| self.site())
    }
}

/// A lista de fontes de uma resposta.
#[derive(IntoElement)]
pub struct Sources {
    id: ElementId,
    sources: Vec<Source>,
    label: Option<SharedString>,
    default_open: bool,
}

impl Sources {
    pub fn new(id: impl Into<ElementId>, sources: impl IntoIterator<Item = Source>) -> Self {
        Self {
            id: id.into(),
            sources: sources.into_iter().collect(),
            label: None,
            default_open: false,
        }
    }

    /// O texto no lugar de "Used 3 sources".
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }
}

impl RenderOnce for Sources {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let count = self.sources.len();
        let label = self.label.unwrap_or_else(|| {
            format!("Used {count} source{}", if count == 1 { "" } else { "s" }).into()
        });
        let (id, sources) = (self.id.clone(), self.sources);
        TraceCollapsible::new(
            self.id.clone(),
            TraceLine::new((self.id, "line"), label).icon(IconName::Globe),
        )
        .default_open(self.default_open)
        .lazy(move |_, _| {
            let links = sources.into_iter().enumerate().map(|(ix, source)| {
                let button = Button::new((id.clone(), format!("source-{ix}")))
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Sm)
                    .icon(IconName::Globe)
                    .label(source.name())
                    .icon_sized(IconName::ArrowUpRight, 14.)
                    .accessibility_label(format!("{}, {}", source.name(), source.site()))
                    .href(source.url);
                // O texto do botão alinha com a linha do título.
                div().flex().child(button)
            });
            div()
                .flex()
                .flex_col()
                .gap(px(2.))
                .ml(px(-8.))
                .children(links)
        })
    }
}

/// A etiqueta de uma citação, com as fontes ao apontar.
#[derive(IntoElement)]
pub struct InlineCitation {
    id: ElementId,
    sources: Rc<Vec<Source>>,
    label: Option<SharedString>,
    default_open: bool,
}

impl InlineCitation {
    pub fn new(id: impl Into<ElementId>, sources: impl IntoIterator<Item = Source>) -> Self {
        Self {
            id: id.into(),
            sources: Rc::new(sources.into_iter().collect()),
            label: None,
            default_open: false,
        }
    }

    /// O texto da etiqueta (padrão: o site da primeira fonte e "+2").
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }
}

impl RenderOnce for InlineCitation {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let sources = self.sources;
        let label = self.label.unwrap_or_else(|| {
            let site = sources.first().map(Source::site).unwrap_or_default();
            match sources.len() {
                0 | 1 => site,
                n => format!("{site} +{}", n - 1).into(),
            }
        });
        let url = sources.first().map(|source| source.url.clone());
        let badge = Badge::new((self.id.clone(), "badge"))
            .variant(BadgeVariant::Secondary)
            .label(label)
            .when_some(url, |this, url| this.href(url));
        let id = self.id.clone();
        Popover::new(self.id, badge)
            .open_on_hover(true)
            .open_on_focus_visible(true)
            // O clique abre a página, não fixa o popover.
            .pin_on_click(false)
            .default_open(self.default_open)
            .width(300.)
            .padding(12.)
            .content(move |_, _, _| {
                let mut column = div().flex().flex_col().w_full().min_w_0().gap(px(10.));
                for (ix, source) in sources.iter().enumerate() {
                    if ix > 0 {
                        column = column.child(Separator::horizontal());
                    }
                    column = column.child(
                        div()
                            .flex()
                            .flex_col()
                            .items_start()
                            .w_full()
                            .min_w_0()
                            .gap(px(4.))
                            .child(div().w_full().child(FrameTitle::new(source.name())))
                            .when_some(source.quote.clone(), |this, quote| {
                                this.child(div().w_full().child(FrameDescription::new(quote)))
                            })
                            .child(
                                Button::new((id.clone(), format!("link-{ix}")))
                                    .variant(ButtonVariant::Link)
                                    .size(ButtonSize::Xs)
                                    .padding_x(0.)
                                    .label(source.site())
                                    .icon_sized(IconName::ArrowUpRight, 12.)
                                    .href(source.url.clone()),
                            ),
                    );
                }
                column
            })
    }
}
