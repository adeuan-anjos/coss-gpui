//! Conteúdo das páginas: blocos na ordem em que aparecem.

use coss_gpui::kit::{AnyElement, Context, Window};

use crate::app::DocsApp;

/// Exemplo renderizado ao vivo, com o código ao lado (aba "Code").
#[derive(Clone, Copy)]
pub struct Preview {
    /// Único na janela; também prefixa os ids dos elementos do exemplo.
    pub id: &'static str,
    pub code: &'static str,
    pub render: fn(&DocsApp, &mut Window, &mut Context<DocsApp>) -> AnyElement,
    /// `**:data-[slot=preview]:w-full **:data-[slot=preview]:max-w-*` do
    /// registro do coss: largura do exemplo, quando ele ocupa a linha toda.
    pub width: Option<f32>,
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
    /// Exemplo da vitrine do coss (coss.com/ui/chat): fora do quadro de
    /// 450 px das páginas de componente, o quadro cresce com o exemplo.
    Showcase(Preview),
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
    Badge,
    Button,
    Card,
    Chat,
    ChatHistory,
    ChatMedia,
    ChatReply,
    Composer,
    Collapsible,
    Drawer,
    Empty,
    Frame,
    Group,
    Input,
    InputGroup,
    ExpandableSearch,
    SearchResults,
    WindowControls,
    MediaViewer,
    MediaViewerHeader,
    MediaStage,
    MediaPlayerControls,
    PageNavigator,
    ZoomControls,
    ThumbnailStrip,
    MediaComposer,
    PhotoEditor,
    ConversationRow,
    ItemList,
    ChatComposer,
    ChatAttachments,
    ChatAlbum,
    Item,
    Kbd,
    Label,
    Menu,
    Popover,
    Progress,
    ScrollArea,
    SegmentedControl,
    Separator,
    Sidebar,
    Skeleton,
    Slider,
    Spinner,
    Switch,
    Tabs,
    Textarea,
    Toggle,
    ToggleGroup,
    Toolbar,
    Tooltip,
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
        pages: &[
            PageId::Avatar,
            PageId::Badge,
            PageId::Button,
            PageId::Card,
            PageId::Chat,
            PageId::ChatHistory,
            PageId::ChatMedia,
            PageId::ChatReply,
            PageId::Composer,
            PageId::Collapsible,
            PageId::Drawer,
            PageId::Empty,
            PageId::Frame,
            PageId::Group,
            PageId::Input,
            PageId::InputGroup,
            PageId::ExpandableSearch,
            PageId::SearchResults,
            PageId::WindowControls,
            PageId::ConversationRow,
            PageId::ItemList,
            PageId::ChatComposer,
            PageId::ChatAttachments,
            PageId::ChatAlbum,
            PageId::Item,
            PageId::Kbd,
            PageId::Label,
            PageId::MediaViewer,
            PageId::MediaViewerHeader,
            PageId::MediaStage,
            PageId::MediaPlayerControls,
            PageId::PageNavigator,
            PageId::ZoomControls,
            PageId::ThumbnailStrip,
            PageId::MediaComposer,
            PageId::PhotoEditor,
            PageId::Menu,
            PageId::Popover,
            PageId::Progress,
            PageId::ScrollArea,
            PageId::SegmentedControl,
            PageId::Separator,
            PageId::Sidebar,
            PageId::Skeleton,
            PageId::Slider,
            PageId::Spinner,
            PageId::Switch,
            PageId::Tabs,
            PageId::Textarea,
            PageId::Toggle,
            PageId::ToggleGroup,
            PageId::Toolbar,
            PageId::Tooltip,
        ],
    },
];

impl PageId {
    pub fn name(self) -> &'static str {
        match self {
            Self::Introduction => "Introduction",
            Self::Rendering => "Browser vs GPUI",
            Self::Avatar => "Avatar",
            Self::Badge => "Badge",
            Self::Button => "Button",
            Self::Chat => "Chat",
            Self::ChatHistory => "Chat History",
            Self::ChatMedia => "Chat Media",
            Self::MediaViewer => "Media Viewer",
            Self::MediaViewerHeader => "Media Viewer Header",
            Self::MediaStage => "Media Stage",
            Self::MediaPlayerControls => "Media Player Controls",
            Self::PageNavigator => "Page Navigator",
            Self::ZoomControls => "Zoom Controls",
            Self::ThumbnailStrip => "Thumbnail Strip",
            Self::MediaComposer => "Media Composer",
            Self::PhotoEditor => "Photo Editor",
            Self::ChatReply => "Chat Reply",
            Self::Composer => "Composer",
            Self::Card => "Card",
            Self::Collapsible => "Collapsible",
            Self::Drawer => "Drawer",
            Self::Empty => "Empty",
            Self::Frame => "Frame",
            Self::Group => "Group",
            Self::Input => "Input",
            Self::InputGroup => "Input Group",
            Self::ExpandableSearch => "Expandable Search",
            Self::SearchResults => "Search Results",
            Self::WindowControls => "Window Controls",
            Self::ConversationRow => "Conversation Row",
            Self::ItemList => "Item List",
            Self::ChatComposer => "Chat Composer",
            Self::ChatAttachments => "Chat Attachments",
            Self::ChatAlbum => "Chat Album",
            Self::Item => "Item",
            Self::Kbd => "Kbd",
            Self::Label => "Label",
            Self::Menu => "Menu",
            Self::Popover => "Popover",
            Self::Progress => "Progress",
            Self::ScrollArea => "Scroll Area",
            Self::SegmentedControl => "Segmented Control",
            Self::Separator => "Separator",
            Self::Sidebar => "Sidebar",
            Self::Skeleton => "Skeleton",
            Self::Slider => "Slider",
            Self::Spinner => "Spinner",
            Self::Switch => "Switch",
            Self::Tabs => "Tabs",
            Self::Textarea => "Textarea",
            Self::Toggle => "Toggle",
            Self::ToggleGroup => "Toggle Group",
            Self::Toolbar => "Toolbar",
            Self::Tooltip => "Tooltip",
        }
    }

    pub fn blocks(self) -> &'static [Block] {
        match self {
            Self::Introduction => crate::pages::introduction::BLOCKS,
            Self::Rendering => crate::pages::rendering::BLOCKS,
            Self::Avatar => crate::pages::avatar::BLOCKS,
            Self::Badge => crate::pages::badge::BLOCKS,
            Self::Button => crate::pages::button::BLOCKS,
            Self::Chat => crate::pages::chat::BLOCKS,
            Self::ChatHistory => crate::pages::chat_history::BLOCKS,
            Self::ChatMedia => crate::pages::chat_media::BLOCKS,
            Self::MediaViewer => crate::pages::media_viewer::BLOCKS,
            Self::MediaViewerHeader => crate::pages::media_header::BLOCKS,
            Self::MediaStage => crate::pages::media_stage::BLOCKS,
            Self::MediaPlayerControls => crate::pages::media_controls::BLOCKS,
            Self::PageNavigator => crate::pages::page_navigator::BLOCKS,
            Self::ZoomControls => crate::pages::zoom_controls::BLOCKS,
            Self::ThumbnailStrip => crate::pages::thumbnail_strip::BLOCKS,
            Self::MediaComposer => crate::pages::media_composer::BLOCKS,
            Self::PhotoEditor => crate::pages::photo_editor::BLOCKS,
            Self::ChatReply => crate::pages::chat_reply::BLOCKS,
            Self::Composer => crate::pages::composer::BLOCKS,
            Self::Card => crate::pages::card::BLOCKS,
            Self::Collapsible => crate::pages::collapsible::BLOCKS,
            Self::Drawer => crate::pages::drawer::BLOCKS,
            Self::Empty => crate::pages::empty::BLOCKS,
            Self::Frame => crate::pages::frame::BLOCKS,
            Self::Group => crate::pages::group::BLOCKS,
            Self::Input => crate::pages::input::BLOCKS,
            Self::InputGroup => crate::pages::input_group::BLOCKS,
            Self::ExpandableSearch => crate::pages::expandable_search::BLOCKS,
            Self::SearchResults => crate::pages::search_results::BLOCKS,
            Self::WindowControls => crate::pages::window_controls::BLOCKS,
            Self::ConversationRow => crate::pages::conversation_row::BLOCKS,
            Self::ItemList => crate::pages::item_list::BLOCKS,
            Self::ChatComposer => crate::pages::chat_composer::BLOCKS,
            Self::ChatAttachments => crate::pages::chat_attachments::BLOCKS,
            Self::ChatAlbum => crate::pages::chat_album::BLOCKS,
            Self::Item => crate::pages::item::BLOCKS,
            Self::Kbd => crate::pages::kbd::BLOCKS,
            Self::Label => crate::pages::label::BLOCKS,
            Self::Menu => crate::pages::menu::BLOCKS,
            Self::Popover => crate::pages::popover::BLOCKS,
            Self::Progress => crate::pages::progress::BLOCKS,
            Self::ScrollArea => crate::pages::scroll_area::BLOCKS,
            Self::SegmentedControl => crate::pages::segmented_control::BLOCKS,
            Self::Separator => crate::pages::separator::BLOCKS,
            Self::Sidebar => crate::pages::sidebar::BLOCKS,
            Self::Skeleton => crate::pages::skeleton::BLOCKS,
            Self::Slider => crate::pages::slider::BLOCKS,
            Self::Spinner => crate::pages::spinner::BLOCKS,
            Self::Switch => crate::pages::switch::BLOCKS,
            Self::Tabs => crate::pages::tabs::BLOCKS,
            Self::Textarea => crate::pages::textarea::BLOCKS,
            Self::Toggle => crate::pages::toggle::BLOCKS,
            Self::ToggleGroup => crate::pages::toggle_group::BLOCKS,
            Self::Toolbar => crate::pages::toolbar::BLOCKS,
            Self::Tooltip => crate::pages::tooltip::BLOCKS,
        }
    }
}
