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
    ActivityCalendar,
    Autocomplete,
    Avatar,
    Badge,
    Button,
    Card,
    Chart,
    Chat,
    ChatHistory,
    ChatMedia,
    ChatReply,
    ChatText,
    Checkbox,
    Combobox,
    Command,
    Composer,
    Collapsible,
    ContextMenu,
    Dialog,
    DialogNavigation,
    Drawer,
    Empty,
    FolderTabs,
    PageTabs,
    Frame,
    Group,
    Input,
    InputGroup,
    ExpandableSearch,
    SearchResults,
    Table,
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
    SortableList,
    DataTable,
    DragAndDrop,
    ChatComposer,
    ChatAttachments,
    ChatAlbum,
    Item,
    Kbd,
    Label,
    Menu,
    Popover,
    Progress,
    FanMenu,
    RadialMenu,
    Resizable,
    ScrollArea,
    SegmentedControl,
    Separator,
    Sidebar,
    Skeleton,
    Slider,
    Spinner,
    SplitBar,
    Switch,
    Tabs,
    Textarea,
    Toggle,
    ToggleGroup,
    Toolbar,
    Tooltip,
    AiAgent,
    AgentBot,
    VoiceOrb,
    VoiceWave,
    Dictation,
    VoiceCall,
    VoiceSelector,
    Transcript,
    StatusSpinner,
    MatrixLoader,
    Shimmer,
    ThinkingStates,
    StreamingText,
    Trace,
    Reasoning,
    ChainOfThought,
    ToolCall,
    AgentPlan,
    Subagent,
    AgentQuestions,
    Confirmation,
    Artifact,
    CodeDiff,
    AnswerVersions,
    Sources,
    Suggestions,
    ModelSelector,
    ContextUsage,
    Checkpoint,
    CodeBlock,
    Terminal,
    FileTree,
    TestResults,
    StackTrace,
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
            PageId::ActivityCalendar,
            PageId::Autocomplete,
            PageId::Avatar,
            PageId::Badge,
            PageId::Button,
            PageId::Card,
            PageId::Chart,
            PageId::Chat,
            PageId::ChatHistory,
            PageId::ChatMedia,
            PageId::ChatReply,
            PageId::ChatText,
            PageId::Checkbox,
            PageId::Combobox,
            PageId::Command,
            PageId::Composer,
            PageId::Collapsible,
            PageId::ContextMenu,
            PageId::Dialog,
            PageId::DialogNavigation,
            PageId::Drawer,
            PageId::Empty,
            PageId::FolderTabs,
            PageId::PageTabs,
            PageId::Frame,
            PageId::Group,
            PageId::Input,
            PageId::InputGroup,
            PageId::ExpandableSearch,
            PageId::SearchResults,
            PageId::Table,
            PageId::WindowControls,
            PageId::ConversationRow,
            PageId::ItemList,
            PageId::SortableList,
            PageId::DataTable,
            PageId::DragAndDrop,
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
            PageId::FanMenu,
            PageId::RadialMenu,
            PageId::Resizable,
            PageId::ScrollArea,
            PageId::SegmentedControl,
            PageId::Separator,
            PageId::Sidebar,
            PageId::Skeleton,
            PageId::Slider,
            PageId::Spinner,
            PageId::SplitBar,
            PageId::Switch,
            PageId::Tabs,
            PageId::Textarea,
            PageId::Toggle,
            PageId::ToggleGroup,
            PageId::Toolbar,
            PageId::Tooltip,
        ],
    },
    NavGroup {
        name: "AI Agents",
        pages: &[
            PageId::AiAgent,
            PageId::AgentBot,
            PageId::VoiceOrb,
            PageId::VoiceWave,
            PageId::Dictation,
            PageId::VoiceCall,
            PageId::VoiceSelector,
            PageId::Transcript,
            PageId::StatusSpinner,
            PageId::MatrixLoader,
            PageId::Shimmer,
            PageId::ThinkingStates,
            PageId::StreamingText,
            PageId::Trace,
            PageId::Reasoning,
            PageId::ChainOfThought,
            PageId::ToolCall,
            PageId::AgentPlan,
            PageId::Subagent,
            PageId::AgentQuestions,
            PageId::Confirmation,
            PageId::Artifact,
            PageId::CodeDiff,
            PageId::AnswerVersions,
            PageId::Sources,
            PageId::Suggestions,
            PageId::ModelSelector,
            PageId::ContextUsage,
            PageId::Checkpoint,
            PageId::CodeBlock,
            PageId::Terminal,
            PageId::FileTree,
            PageId::TestResults,
            PageId::StackTrace,
        ],
    },
];

/// O que há de novo numa página: as seções, pelo título (`News(&["Row menu"])`), ou a
/// página inteira ([`News::PAGE`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct News(&'static [&'static str]);

impl News {
    pub const PAGE: Self = Self(&[]);
}

/// As novidades mais recentes, os componentes para agentes de IA: a barra lateral as
/// marca. **Quando uma versão traz peças novas, troque a lista pela delas** (skill
/// `coss-release`).
const NEWS: &[(PageId, News)] = &[
    (PageId::AiAgent, News::PAGE),
    (PageId::AgentBot, News::PAGE),
    (PageId::VoiceOrb, News::PAGE),
    (PageId::VoiceWave, News::PAGE),
    (PageId::Dictation, News::PAGE),
    (PageId::VoiceCall, News::PAGE),
    (PageId::VoiceSelector, News::PAGE),
    (PageId::Transcript, News::PAGE),
    (PageId::StatusSpinner, News::PAGE),
    (PageId::MatrixLoader, News::PAGE),
    (PageId::Shimmer, News::PAGE),
    (PageId::ThinkingStates, News::PAGE),
    (PageId::StreamingText, News::PAGE),
    (PageId::Trace, News::PAGE),
    (PageId::Reasoning, News::PAGE),
    (PageId::ChainOfThought, News::PAGE),
    (PageId::ToolCall, News::PAGE),
    (PageId::AgentPlan, News::PAGE),
    (PageId::Subagent, News::PAGE),
    (PageId::AgentQuestions, News::PAGE),
    (PageId::Confirmation, News::PAGE),
    (PageId::Artifact, News::PAGE),
    (PageId::CodeDiff, News::PAGE),
    (PageId::AnswerVersions, News::PAGE),
    (PageId::Sources, News::PAGE),
    (PageId::Suggestions, News::PAGE),
    (PageId::ModelSelector, News::PAGE),
    (PageId::ContextUsage, News::PAGE),
    (PageId::Checkpoint, News::PAGE),
    (PageId::CodeBlock, News::PAGE),
    (PageId::Terminal, News::PAGE),
    (PageId::FileTree, News::PAGE),
    (PageId::TestResults, News::PAGE),
    (PageId::StackTrace, News::PAGE),
];

/// O nome contém cada palavra da busca; os espaços e as maiúsculas não contam
/// ("datatable" acha "Data Table").
pub fn matches(name: &str, query: &str) -> bool {
    let name = name.to_lowercase();
    let joined = name.replace(' ', "");
    query
        .to_lowercase()
        .split_whitespace()
        .all(|word| name.contains(word) || joined.contains(word))
}

impl PageId {
    pub fn news(self) -> Option<News> {
        NEWS.iter()
            .find(|(page, _)| *page == self)
            .map(|(_, news)| *news)
    }

    /// A seção com este título é nova.
    pub fn section_is_new(self, title: &str) -> bool {
        self.news().is_some_and(|news| news.0.contains(&title))
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Introduction => "Introduction",
            Self::Rendering => "Browser vs GPUI",
            Self::ActivityCalendar => "Activity Calendar",
            Self::Autocomplete => "Autocomplete",
            Self::Avatar => "Avatar",
            Self::Badge => "Badge",
            Self::Button => "Button",
            Self::Chat => "Chat",
            Self::ChatHistory => "Chat History",
            Self::ChatMedia => "Chat Media",
            Self::Checkbox => "Checkbox",
            Self::Combobox => "Combobox",
            Self::Command => "Command",
            Self::ContextMenu => "Context Menu",
            Self::Dialog => "Dialog",
            Self::DialogNavigation => "Dialog Navigation",
            Self::MediaViewer => "Media Viewer",
            Self::MediaViewerHeader => "Media Viewer Header",
            Self::MediaStage => "Media Stage",
            Self::MediaPlayerControls => "Media Player Controls",
            Self::PageNavigator => "Page Navigator",
            Self::Table => "Table",
            Self::ZoomControls => "Zoom Controls",
            Self::ThumbnailStrip => "Thumbnail Strip",
            Self::MediaComposer => "Media Composer",
            Self::PhotoEditor => "Photo Editor",
            Self::ChatReply => "Chat Reply",
            Self::ChatText => "Chat Text",
            Self::Composer => "Composer",
            Self::Card => "Card",
            Self::Chart => "Chart",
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
            Self::SortableList => "Sortable List",
            Self::DataTable => "Data Table",
            Self::DragAndDrop => "Drag and Drop",
            Self::ChatComposer => "Chat Composer",
            Self::ChatAttachments => "Chat Attachments",
            Self::ChatAlbum => "Chat Album",
            Self::Item => "Item",
            Self::Kbd => "Kbd",
            Self::Label => "Label",
            Self::Menu => "Menu",
            Self::Popover => "Popover",
            Self::Progress => "Progress",
            Self::FanMenu => "Fan Menu",
            Self::RadialMenu => "Radial Menu",
            Self::Resizable => "Resizable",
            Self::FolderTabs => "Folder Tabs",
            Self::PageTabs => "Page Tabs",
            Self::ScrollArea => "Scroll Area",
            Self::SegmentedControl => "Segmented Control",
            Self::Separator => "Separator",
            Self::Sidebar => "Sidebar",
            Self::Skeleton => "Skeleton",
            Self::Slider => "Slider",
            Self::Spinner => "Spinner",
            Self::SplitBar => "Split Bar",
            Self::Switch => "Switch",
            Self::Tabs => "Tabs",
            Self::Textarea => "Textarea",
            Self::Toggle => "Toggle",
            Self::ToggleGroup => "Toggle Group",
            Self::Toolbar => "Toolbar",
            Self::Tooltip => "Tooltip",
            Self::AiAgent => "AI Agent",
            Self::AgentBot => "Agent Bot",
            Self::VoiceOrb => "Voice Orb",
            Self::VoiceWave => "Voice Wave",
            Self::Dictation => "Dictation",
            Self::VoiceCall => "Voice Call",
            Self::VoiceSelector => "Voice Selector",
            Self::Transcript => "Transcript",
            Self::StatusSpinner => "Status Spinner",
            Self::MatrixLoader => "Matrix Loader",
            Self::Shimmer => "Shimmer",
            Self::ThinkingStates => "Thinking States",
            Self::StreamingText => "Streaming Text",
            Self::Trace => "Trace",
            Self::Reasoning => "Reasoning",
            Self::ChainOfThought => "Chain of Thought",
            Self::ToolCall => "Tool Call",
            Self::AgentPlan => "Agent Plan",
            Self::Subagent => "Subagent",
            Self::AgentQuestions => "Agent Questions",
            Self::Confirmation => "Confirmation",
            Self::Artifact => "Artifact",
            Self::CodeDiff => "Code Diff",
            Self::AnswerVersions => "Answer Versions",
            Self::Sources => "Sources",
            Self::Suggestions => "Suggestions",
            Self::ModelSelector => "Model Selector",
            Self::ContextUsage => "Context Usage",
            Self::Checkpoint => "Checkpoint",
            Self::CodeBlock => "Code Block",
            Self::Terminal => "Terminal",
            Self::FileTree => "File Tree",
            Self::TestResults => "Test Results",
            Self::StackTrace => "Stack Trace",
        }
    }

    pub fn blocks(self) -> &'static [Block] {
        match self {
            Self::Introduction => crate::pages::introduction::BLOCKS,
            Self::Rendering => crate::pages::rendering::BLOCKS,
            Self::ActivityCalendar => crate::pages::activity_calendar::BLOCKS,
            Self::Autocomplete => crate::pages::autocomplete::BLOCKS,
            Self::Avatar => crate::pages::avatar::BLOCKS,
            Self::Badge => crate::pages::badge::BLOCKS,
            Self::Button => crate::pages::button::BLOCKS,
            Self::Chat => crate::pages::chat::BLOCKS,
            Self::ChatHistory => crate::pages::chat_history::BLOCKS,
            Self::ChatMedia => crate::pages::chat_media::BLOCKS,
            Self::Checkbox => crate::pages::checkbox::BLOCKS,
            Self::Combobox => crate::pages::combobox::BLOCKS,
            Self::Command => crate::pages::command::BLOCKS,
            Self::ContextMenu => crate::pages::context_menu::BLOCKS,
            Self::Dialog => crate::pages::dialog::BLOCKS,
            Self::DialogNavigation => crate::pages::dialog_navigation::BLOCKS,
            Self::MediaViewer => crate::pages::media_viewer::BLOCKS,
            Self::MediaViewerHeader => crate::pages::media_header::BLOCKS,
            Self::MediaStage => crate::pages::media_stage::BLOCKS,
            Self::MediaPlayerControls => crate::pages::media_controls::BLOCKS,
            Self::PageNavigator => crate::pages::page_navigator::BLOCKS,
            Self::Table => crate::pages::table::BLOCKS,
            Self::ZoomControls => crate::pages::zoom_controls::BLOCKS,
            Self::ThumbnailStrip => crate::pages::thumbnail_strip::BLOCKS,
            Self::MediaComposer => crate::pages::media_composer::BLOCKS,
            Self::PhotoEditor => crate::pages::photo_editor::BLOCKS,
            Self::ChatReply => crate::pages::chat_reply::BLOCKS,
            Self::ChatText => crate::pages::chat_text::BLOCKS,
            Self::Composer => crate::pages::composer::BLOCKS,
            Self::Card => crate::pages::card::BLOCKS,
            Self::Chart => crate::pages::chart::BLOCKS,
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
            Self::SortableList => crate::pages::sortable_list::BLOCKS,
            Self::DataTable => crate::pages::data_table::BLOCKS,
            Self::DragAndDrop => crate::pages::drag_and_drop::BLOCKS,
            Self::ChatComposer => crate::pages::chat_composer::BLOCKS,
            Self::ChatAttachments => crate::pages::chat_attachments::BLOCKS,
            Self::ChatAlbum => crate::pages::chat_album::BLOCKS,
            Self::Item => crate::pages::item::BLOCKS,
            Self::Kbd => crate::pages::kbd::BLOCKS,
            Self::Label => crate::pages::label::BLOCKS,
            Self::Menu => crate::pages::menu::BLOCKS,
            Self::Popover => crate::pages::popover::BLOCKS,
            Self::Progress => crate::pages::progress::BLOCKS,
            Self::FanMenu => crate::pages::fan_menu::BLOCKS,
            Self::RadialMenu => crate::pages::radial_menu::BLOCKS,
            Self::Resizable => crate::pages::resizable::BLOCKS,
            Self::FolderTabs => crate::pages::folder_tabs::BLOCKS,
            Self::PageTabs => crate::pages::page_tabs::BLOCKS,
            Self::ScrollArea => crate::pages::scroll_area::BLOCKS,
            Self::SegmentedControl => crate::pages::segmented_control::BLOCKS,
            Self::Separator => crate::pages::separator::BLOCKS,
            Self::Sidebar => crate::pages::sidebar::BLOCKS,
            Self::Skeleton => crate::pages::skeleton::BLOCKS,
            Self::Slider => crate::pages::slider::BLOCKS,
            Self::Spinner => crate::pages::spinner::BLOCKS,
            Self::SplitBar => crate::pages::split_bar::BLOCKS,
            Self::Switch => crate::pages::switch::BLOCKS,
            Self::Tabs => crate::pages::tabs::BLOCKS,
            Self::Textarea => crate::pages::textarea::BLOCKS,
            Self::Toggle => crate::pages::toggle::BLOCKS,
            Self::ToggleGroup => crate::pages::toggle_group::BLOCKS,
            Self::Toolbar => crate::pages::toolbar::BLOCKS,
            Self::Tooltip => crate::pages::tooltip::BLOCKS,
            Self::AiAgent => crate::pages::ai::agent::AGENT,
            Self::AgentBot => crate::pages::ai::voice::BOT,
            Self::VoiceOrb => crate::pages::ai::voice::ORB,
            Self::VoiceWave => crate::pages::ai::voice::WAVE,
            Self::Dictation => crate::pages::ai::voice::DICTATION,
            Self::VoiceCall => crate::pages::ai::voice::CALL,
            Self::VoiceSelector => crate::pages::ai::voice::SELECTOR,
            Self::Transcript => crate::pages::ai::voice::TRANSCRIPT,
            Self::StatusSpinner => crate::pages::ai::status::SPINNER,
            Self::MatrixLoader => crate::pages::ai::status::MATRIX,
            Self::Shimmer => crate::pages::ai::status::SHIMMER,
            Self::ThinkingStates => crate::pages::ai::status::THINKING,
            Self::StreamingText => crate::pages::ai::status::STREAMING,
            Self::Trace => crate::pages::ai::steps::TRACE,
            Self::Reasoning => crate::pages::ai::steps::REASONING,
            Self::ChainOfThought => crate::pages::ai::steps::CHAIN,
            Self::ToolCall => crate::pages::ai::steps::TOOL,
            Self::AgentPlan => crate::pages::ai::steps::PLAN,
            Self::Subagent => crate::pages::ai::steps::SUBAGENT,
            Self::AgentQuestions => crate::pages::ai::reply::QUESTIONS,
            Self::Confirmation => crate::pages::ai::reply::CONFIRMATION,
            Self::Artifact => crate::pages::ai::result::ARTIFACT,
            Self::CodeDiff => crate::pages::ai::result::DIFF,
            Self::AnswerVersions => crate::pages::ai::result::VERSIONS,
            Self::Sources => crate::pages::ai::reply::SOURCES,
            Self::Suggestions => crate::pages::ai::reply::SUGGESTIONS,
            Self::ModelSelector => crate::pages::ai::reply::MODEL,
            Self::ContextUsage => crate::pages::ai::reply::CONTEXT,
            Self::Checkpoint => crate::pages::ai::reply::CHECKPOINT,
            Self::CodeBlock => crate::pages::ai::code::CODE_BLOCK,
            Self::Terminal => crate::pages::ai::code::TERMINAL,
            Self::FileTree => crate::pages::ai::code::FILE_TREE,
            Self::TestResults => crate::pages::ai::code::TEST_RESULTS,
            Self::StackTrace => crate::pages::ai::code::STACK_TRACE,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_search_ignores_case_and_spaces() {
        for query in ["", "  ", "data", "TABLE data", "datatable", "ata tab"] {
            assert!(matches("Data Table", query), "{query}");
        }
        for query in ["dates", "data chart", "table2"] {
            assert!(!matches("Data Table", query), "{query}");
        }
    }

    #[test]
    fn every_new_section_exists() {
        for (page, news) in NEWS {
            let blocks = toc(page.blocks());
            for title in news.0 {
                assert!(blocks.iter().any(|entry| entry.title == *title), "{title}");
            }
        }
    }
}
