//! Port não oficial do coss ui para GPUI.
//!
//! Os componentes seguem o código-fonte do coss ui (MIT, coss.com e Origin UI):
//! mesmos nomes, variantes e medidas pré-definidas. As aplicações usam o GPUI
//! re-exportado em [`kit`], para nunca haver duas versões do GPUI no mesmo app.

pub use gpui_kit as kit;

pub mod ai;
pub mod alert;
pub mod alert_dialog;
pub mod autocomplete;
pub mod avatar;
pub mod badge;
#[cfg(feature = "headless")]
pub mod bar_space;
mod base_popup;
pub mod button;
pub mod card;
pub mod chart;
pub mod chat;
pub mod chat_album;
pub mod chat_attachments;
pub mod chat_composer;
pub mod chat_history;
pub mod chat_media;
pub mod chat_reply;
pub mod checkbox;
pub mod clock;
pub mod collapsible;
pub mod combobox;
pub mod command;
pub mod composer;
mod composite;
mod context;
pub mod context_menu;
#[cfg(feature = "script")]
pub mod contracts;
pub mod conversation_row;
pub mod data_table;
pub mod dialog;
pub mod dialog_navigation;
pub mod dnd;
pub mod drawer;
pub mod empty;
mod engine;
pub mod expandable_search;
pub mod fan_menu;
mod field;
pub mod fieldset;
pub mod folder_tabs;
pub mod form;
pub mod form_field;
pub mod frame;
pub mod group;
#[cfg(feature = "headless")]
pub mod headless;
pub mod hover_group;
pub mod icon;
pub mod input;
pub mod input_group;
pub mod item;
pub mod item_list;
pub mod kbd;
pub mod label;
pub mod media;
pub mod media_composer;
pub mod media_controls;
pub mod media_header;
pub mod media_stage;
pub mod media_viewer;
pub mod menu;
pub mod number_field;
pub mod page_navigator;
pub mod page_tabs;
#[cfg(feature = "headless")]
pub mod painted;
pub mod photo_editor;
pub mod popover;
mod popup;
pub mod probe;
pub mod progress;
pub mod radial_menu;
pub mod radio_group;
pub mod resizable;
mod reveal;
#[cfg(feature = "script")]
pub mod script;
pub mod scroll_area;
pub mod scroll_start;
pub mod search_results;
pub mod segmented_control;
pub mod select;
pub mod separator;
pub mod sidebar;
pub mod skeleton;
pub mod slider;
pub mod smooth_wheel;
pub mod sortable_list;
pub mod spinner;
pub mod split_bar;
pub mod sticky;
pub mod style;
pub mod switch;
pub mod table;
pub mod tabs;
#[cfg(feature = "headless")]
pub mod text_balance;
pub mod textarea;
pub mod theme;
pub mod thumbnail_strip;
pub mod toast;
pub mod toggle;
pub mod toggle_group;
pub mod toolbar;
pub mod tooltip;
pub mod tree_grid;
pub mod window_controls;
pub mod zoom_controls;

pub use ai::{
    AgentBot, AgentPlan, AgentQuestion, AgentQuestions, AgentQuestionsState, AgentQueue,
    AgentStatus, AgentTask, AiText, AnswerVersions, Appear, ArtifactCard, ArtifactPanel,
    ArtifactSplit, BotMood, BotShape, ChainOfThought, ChainStep, Checkpoint, CodeBlock, CodeDiff,
    ComposerVoice, ComposerVoiceMode, Confirmation, ConfirmationAnswer, ContextUsage,
    DictationButton, DictationState, DiffLine, DiffSide, FONT_MONO, FileTree, FileTreeNode,
    InlineCitation, LiveTranscript, MatrixLoader, MatrixPattern, MicSelector, ModelOption,
    ModelProvider, ModelSelector, QuestionAnswer, Reasoning, Shimmer, Source, Sources, StackFrame,
    StackTrace, StatusSpinner, StreamingText, Subagent, Suggestions, Terminal, TestCase,
    TestResults, TestSuite, TextBlock, TextLinkStyle, TextSelection, TextSelectionArea,
    ThinkingIndicator, ThinkingStates, ToolCall, ToolStatus, Trace, TraceCollapsible, TraceLine,
    Transcript, TranscriptLine, VoiceCall, VoiceCallBar, VoiceCaption, VoiceLevel, VoiceOption,
    VoiceOrb, VoiceSelector, VoiceState, VoiceWave, VoiceWaveKind, follow_end, format_elapsed,
    format_tokens,
};
pub use alert::{Alert, AlertDescription, AlertVariant};
pub use alert_dialog::{
    AlertDialog, AlertDialogClose, AlertDialogDescription, AlertDialogFooter, AlertDialogHandle,
    AlertDialogHeader, AlertDialogPopup, AlertDialogTitle, AlertDialogTrigger,
};
pub use autocomplete::{
    AutoHighlight, Autocomplete, AutocompleteEmpty, AutocompleteFilter, AutocompleteGroup,
    AutocompleteItem, AutocompleteMode, AutocompleteState, AutocompleteStatus,
};
pub use avatar::{Avatar, AvatarGroup, Topmost};
pub use badge::{Badge, BadgeSize, BadgeVariant};
pub use base_popup::{PopoverHandle, PopupReference};
pub use button::{Button, ButtonSize, ButtonVariant};
pub use card::{
    Card, CardAction, CardDescription, CardFooter, CardFrame, CardFrameAction,
    CardFrameDescription, CardFrameFooter, CardFrameHeader, CardFrameTitle, CardHeader, CardPanel,
    CardTitle,
};
pub use chart::{
    ActivityCalendar, BarChart, BarClick, BarSeries, ChartCurve, ChartDate, ChartPoint,
    ChartSeries, DateUnit, LineChart, PieChart, PieSlice,
};
pub use chat::*;
pub use chat_album::{AlbumMedia, ChatAlbum, ChatAlbumItem};
pub use chat_attachments::{ChatAttachment, ChatAttachmentLabels, ChatAttachmentTray};
pub use chat_history::{ChatHistory, ChatHistorySource, ChatHistoryView, ChatRow, ChatSlice};
pub use chat_media::{
    ChatDocument, ChatImage, ChatLinkPreview, ChatLocation, ChatMediaText, ChatSticker, ChatVideo,
    ChatVoice, LINK_PREVIEW_IMAGE, MediaCorners, MediaDownload, MediaImageCache, VOICE_SPEEDS,
    document_badge, document_kind, document_tone, format_duration, link_domain, media_pixels,
    media_size, next_voice_speed,
};
pub use chat_reply::ChatReplyState;
pub use checkbox::Checkbox;
pub use collapsible::{Collapsible, CollapsiblePanel, CollapsibleState, CollapsibleTrigger};
pub use combobox::{
    Combobox, ComboboxGroup, ComboboxItem, ComboboxState, ComboboxStatus, ComboboxTrigger,
};
pub use command::{
    Command, CommandDialog, CommandDialogHandle, CommandDialogPopup, CommandDialogTrigger,
    CommandFooter, CommandGroup, CommandItem, CommandShortcut, CommandState,
};
pub use composer::{
    ActionAlign, Composer, ComposerActionGroup, ComposerActions, ComposerChangeReason,
    ComposerFilter, ComposerInput, ComposerItem, ComposerItemType, ComposerItemValue,
    ComposerLayout, ComposerList, ComposerPart, ComposerPopup, ComposerQuery, ComposerState,
    ComposerStatus, ComposerSubmit, ComposerToken, ComposerTokenPart, ComposerTokenType,
    ComposerTokenVariant, ComposerTrigger, ComposerValue, SubmitOnEnter, TriggerStatus,
    composer_text,
};
pub use context_menu::ContextMenu;
pub use conversation_row::{ConversationRow, ConversationStatus};
pub use data_table::{
    CellTone, DataTable, DataTableState, RowCells, RowSet, TableColumn, TableLayout, TableSort,
};
pub use dialog::{
    Dialog, DialogChangeReason, DialogClose, DialogDescription, DialogFooter, DialogFooterVariant,
    DialogHandle, DialogHeader, DialogOpenChange, DialogPanel, DialogPopup, DialogTitle,
    DialogTrigger,
};
pub use dialog_navigation::{DialogNavigation, DialogPage};
pub use dnd::{Dnd, DndArea, DndEvent, DndId};
pub use drawer::{
    Drawer, DrawerBar, DrawerChangeReason, DrawerClose, DrawerDescription, DrawerFooter,
    DrawerFooterVariant, DrawerHandle, DrawerHeader, DrawerOpenChange, DrawerPanel, DrawerPopup,
    DrawerPosition, DrawerTitle, DrawerTrigger, DrawerVariant,
};
pub use empty::{Empty, EmptyContent, EmptyHeader, EmptyMedia, EmptyMediaVariant};
pub use fan_menu::FanMenu;
pub use fieldset::{Fieldset, FieldsetLegend};
pub use folder_tabs::{DraggedTab, FolderTabs};
pub use form::{Form, FormControl};
pub use form_field::{Field, FieldDescription, FieldError, FieldLabel};
pub use frame::{Frame, FrameDescription, FrameFooter, FrameHeader, FramePanel, FrameTitle};
pub use group::{Group, GroupText, Segment};
pub use hover_group::HoverGroup;
pub use icon::{Icon, IconName};
pub use input::{Input, InputSize};
pub use input_group::{AddonAlign, InputGroup, InputGroupAddon, InputGroupText};
pub use item::{Item, ItemContent, ItemGroup, ItemMedia, ItemSize, ItemVariant};
pub use item_list::ItemList;
pub use kbd::{Kbd, KbdGroup};
/// Estados de texto do `gpui-base` usados pelo [`Input`] e pelo [`Textarea`].
pub use kit::base::input::{InputState, TextareaState};
pub use label::Label;
pub use media_composer::{MediaComposer, MediaComposerLabels};
pub use media_controls::{MediaPlayerControls, PlayerLabels};
pub use media_header::{HeaderAction, MediaViewerHeader};
pub use media_stage::{MediaStage, StageLabels};
pub use media_viewer::{
    MediaViewer, ViewerContent, ViewerIntent, ViewerItem, ViewerKind, ViewerLabels, ViewerSender,
};
pub use menu::{
    Menu, MenuCheckboxItem, MenuCheckboxVariant, MenuItem, MenuItemVariant, MenuRadioGroup,
    MenuRadioItem, MenuSub,
};
pub use number_field::{NumberField, NumberFormat};
pub use page_navigator::{PageLabels, PageNavigator};
pub use page_tabs::{PageTab, PageTabs};
pub use photo_editor::{PhotoEditor, PhotoEditorEvent, PhotoEditorLabels, PhotoEditorState};
pub use popover::{Popover, PopoverControl, PopoverDescription, PopoverTitle};
pub use popup::{Align, Side};
pub use progress::{Progress, ProgressIndicator, ProgressLabel, ProgressTrack, ProgressValue};
pub use radial_menu::{RadialMenu, RadialMenuItem, RadialMenuStyle};
pub use radio_group::{Radio, RadioGroup};
pub use resizable::{
    Resizable, ResizableLayout, ResizablePanel, ResizablePanelLayout, ResizableState,
};
pub use scroll_area::ScrollArea;
pub use search_results::{HighlightedText, SearchResultList, SearchResultRow};
pub use segmented_control::{
    SegmentedBehavior, SegmentedControl, SegmentedControlItem, SegmentedControlSize,
};
pub use select::{Select, SelectButton, SelectItem};
pub use separator::{Orientation, Separator};
pub use sidebar::{
    Sidebar, SidebarCollapsible, SidebarContent, SidebarFooter, SidebarGroup, SidebarGroupLabel,
    SidebarHandle, SidebarHeader, SidebarInset, SidebarMenu, SidebarMenuAction, SidebarMenuButton,
    SidebarMenuButtonSize, SidebarProvider, SidebarSeparator, SidebarSide, SidebarTrigger,
};
pub use skeleton::Skeleton;
pub use slider::{Slider, SliderValue, waveform_bars};
pub use smooth_wheel::{SmoothWheel, WheelTarget};
pub use sortable_list::{
    SortableChange, SortableGroup, SortableList, SortableListState, SortableRow,
};
pub use spinner::Spinner;
pub use split_bar::{BarPart, SplitBar};
pub use sticky::Sticky;
pub use switch::{Switch, SwitchLabel};
pub use table::Table;
pub use tabs::{TabState, Tabs, TabsList, TabsPanel, TabsSize, TabsTab, TabsVariant};
pub use textarea::{Textarea, TextareaSize, textarea_state};
pub use theme::{ActiveTheme, Theme};
pub use thumbnail_strip::{ThumbnailItem, ThumbnailStrip};
pub use toast::{ToastManager, ToastOptions, ToastType, ToastViewport};
pub use toggle::{Toggle, ToggleSize, ToggleVariant};
pub use toggle_group::{ToggleGroup, ToggleGroupItem};
pub use toolbar::{Toolbar, ToolbarGroup, ToolbarSeparator};
pub use tooltip::Tooltip;
pub use tree_grid::{TreeColumn, TreeGrid, TreeGridEvent, TreeGridState, TreeLabels, TreeRow};
pub use zoom_controls::{ZoomControls, ZoomLabels};

/// Família da fonte do coss ui: Cal Sans, versão `calsans-cossui` (OFL-1.1),
/// embutida e registrada por [`init`]. Aplique na raiz da janela, junto com a
/// cor do texto do tema (o `body` do coss tem `text-foreground`; um [`Icon`]
/// sem cor segue a cor do texto em volta, e sem ela na raiz sairia preto):
/// `div().font_family(coss_gpui::FONT_SANS).text_color(theme.foreground)`.
pub const FONT_SANS: &str = "Cal Sans";

/// Variações da fonte como o navegador aplica no coss ui: o eixo `opsz` segue o
/// tamanho do texto (`font-optical-sizing: auto`); os demais eixos ficam no
/// padrão e `wght` segue o peso. Aplique na raiz junto com [`FONT_SANS`]:
/// `div().font_family(FONT_SANS).font_variations(coss_gpui::font_variations())`.
///
/// Só com o recurso `gpui-anjos`: o GPUI oficial não aplica eixos variáveis
/// (ver README, "Modified GPUI").
#[cfg(feature = "gpui-anjos")]
pub fn font_variations() -> kit::FontVariations {
    kit::FontVariations::new().optical_sizing(true)
}

/// `fonts/calsans-cossui/CalSansVF.ttf` de github.com/calcom/sans, v2.010: a
/// versão que o coss.com serve (a 2.020 muda o espaçamento de algumas letras
/// em até 1 px por palavra).
const CAL_SANS: &[u8] = include_bytes!("../assets/fonts/CalSansVF.ttf");

/// Inicializa o GPUI Kit (se ainda não foi), registra a fonte, o tema inicial,
/// o modo de texto e os atalhos do Menu. Chame uma vez, antes de abrir janelas.
///
/// O texto passa a ser suavizado em tons de cinza, como o Chrome desenha o
/// coss ui. Sem isso, o GPUI segue o ClearType do Windows e o texto ganha
/// franjas coloridas. Para voltar ao padrão do sistema, chame depois
/// `cx.set_text_rendering_mode(TextRenderingMode::PlatformDefault)`.
pub fn init(cx: &mut kit::App) {
    // As camadas flutuantes (Menu, Popover) dependem do estado global do
    // `gpui-base`. Quem já chamou `kit::init` não inicializa de novo.
    if !cx.has_global::<kit::base::GlobalState>() {
        kit::init(cx);
    }
    cx.text_system()
        .add_fonts(vec![std::borrow::Cow::Borrowed(CAL_SANS)])
        .expect("Cal Sans embutida deve carregar");
    cx.set_text_rendering_mode(kit::TextRenderingMode::Grayscale);
    let appearance = cx.window_appearance();
    Theme::apply(appearance, cx);
    menu::init(cx);
    chart::init(cx);
    chat::init(cx);
    drawer::init(cx);
    dialog::init(cx);
    number_field::init(cx);
    select::init(cx);
    radio_group::init(cx);
    tree_grid::init(cx);
    scroll_area::init(cx);
    composite::init(cx);
    data_table::init(cx);
    resizable::init(cx);
    radial_menu::init(cx);
    media_viewer::init(cx);
    photo_editor::init(cx);
    media_composer::init(cx);
}

#[cfg(test)]
mod tests {
    use crate::kit::FontVariations;

    #[test]
    fn font_variations_follow_text_size_without_pinned_axes() {
        let variations = crate::font_variations();
        assert!(variations.has_optical_sizing());
        assert!(variations.axes().is_empty());
        assert_ne!(variations, FontVariations::default());
    }

    #[test]
    fn font_variations_axis_rules() {
        let variations = FontVariations::new()
            .axis("wght", 400.)
            .axis("wght", 500.)
            .axis("toolong", 1.)
            .axis("op!z", 1.);
        assert_eq!(variations.value("wght"), Some(500.));
        assert_eq!(variations.axes().len(), 1);
        assert!(FontVariations::default().is_empty());
    }
}
