//! Conteúdo das páginas: blocos na ordem em que aparecem.

use coss_gpui::kit::{AnyElement, Context};

use crate::app::DocsApp;

/// Exemplo renderizado ao vivo, com o código ao lado (aba "Code").
#[derive(Clone, Copy)]
pub struct Preview {
    /// Único na janela; também prefixa os ids dos elementos do exemplo.
    pub id: &'static str,
    pub code: &'static str,
    pub render: fn(&DocsApp, &mut Context<DocsApp>) -> AnyElement,
}

#[derive(Clone, Copy)]
pub enum Block {
    Title {
        title: &'static str,
        description: &'static str,
    },
    /// Título de seção (entra no "On This Page").
    H2(&'static str),
    /// Subtítulo (entra no "On This Page", recuado).
    H3(&'static str),
    /// Parágrafo; trechos entre crases viram código.
    Text(&'static str),
    Bullets(&'static [&'static str]),
    Code(&'static str),
    Table {
        head: &'static [&'static str],
        rows: &'static [&'static [&'static str]],
    },
    Preview(Preview),
}

/// Entrada do sumário: texto, profundidade (2 ou 3) e índice do bloco.
pub struct TocEntry {
    pub title: &'static str,
    pub depth: u8,
    pub block: usize,
}

pub fn toc(blocks: &[Block]) -> Vec<TocEntry> {
    blocks
        .iter()
        .enumerate()
        .filter_map(|(block, item)| match *item {
            Block::H2(title) => Some(TocEntry {
                title,
                depth: 2,
                block,
            }),
            Block::H3(title) => Some(TocEntry {
                title,
                depth: 3,
                block,
            }),
            _ => None,
        })
        .collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageId {
    Introduction,
    Rendering,
    Avatar,
    Button,
    Separator,
}

pub struct NavGroup {
    pub name: &'static str,
    pub pages: &'static [PageId],
}

pub const NAV: &[NavGroup] = &[
    NavGroup {
        name: "Overview",
        pages: &[PageId::Introduction, PageId::Rendering],
    },
    NavGroup {
        name: "Components",
        pages: &[PageId::Avatar, PageId::Button, PageId::Separator],
    },
];

impl PageId {
    pub fn name(self) -> &'static str {
        match self {
            Self::Introduction => "Introduction",
            Self::Rendering => "Browser vs GPUI",
            Self::Avatar => "Avatar",
            Self::Button => "Button",
            Self::Separator => "Separator",
        }
    }

    pub fn blocks(self) -> &'static [Block] {
        match self {
            Self::Introduction => crate::pages::introduction::BLOCKS,
            Self::Rendering => crate::pages::rendering::BLOCKS,
            Self::Avatar => crate::pages::avatar::BLOCKS,
            Self::Button => crate::pages::button::BLOCKS,
            Self::Separator => crate::pages::separator::BLOCKS,
        }
    }
}
