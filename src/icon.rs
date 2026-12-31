//! Ícones Lucide (lucide.dev, licença ISC), os mesmos que o coss ui usa.
//!
//! Cada ícone é o SVG original embutido no binário: traço de 2 px em
//! `currentColor`, caixa 24 × 24. O GPUI pinta o SVG com uma cor só: a de
//! [`Icon::color`] ou, sem ela, a cor do texto em volta, como o
//! `currentColor` do navegador.

use crate::kit::{
    App, Hsla, IntoElement, RenderOnce, Styled, Svg, Transformation, Window,
    prelude::FluentBuilder as _, px, svg,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum IconName {
    Archive,
    ArrowDown,
    ArrowLeft,
    ArrowRight,
    ArrowUp,
    Bell,
    Bold,
    BellOff,
    BadgeCheck,
    Box,
    Check,
    CheckCheck,
    /// O traço de confirmação do próprio coss ui (Checkbox, Menu, Select),
    /// não o `check` da Lucide.
    CheckMark,
    /// O mesmo traço com 3 px, como no Checkbox.
    CheckMarkBold,
    ChevronDown,
    ChevronRight,
    ChevronUp,
    ChevronsUpDown,
    CircleAlert,
    Circle,
    CircleCheck,
    CircleX,
    Clock,
    Copy,
    Download,
    Ellipsis,
    ExternalLink,
    EllipsisVertical,
    Eye,
    EyeOff,
    Files,
    Film,
    Forward,
    GitFork,
    /// A alça de arrastar uma linha.
    GripVertical,
    House,
    Image,
    Inbox,
    Info,
    Italic,
    Link,
    ListFilter,
    LoaderCircle,
    Lock,
    LogOut,
    Mail,
    MessageSquareDot,
    Mic,
    Minus,
    /// O traço do Checkbox indeterminado, com 3 px.
    MinusMarkBold,
    Moon,
    PanelLeft,
    LayoutGrid,
    Database,
    Users,
    Swords,
    Monitor,
    PanelsTopLeft,
    Paperclip,
    Pause,
    Pencil,
    Phone,
    Pin,
    Play,
    Plus,
    Reply,
    Search,
    Send,
    Settings,
    Share,
    ShieldAlert,
    Share2,
    SkipBack,
    SkipForward,
    Smile,
    Sparkles,
    SquarePen,
    Star,
    /// A estrela cheia (a do Lucide com `fill`), para um favorito.
    StarFilled,
    Sun,
    Trash,
    TriangleAlert,
    Underline,
    User,
    UserRound,
    UserRoundPlus,
    UsersRound,
    Video,
    X,
    ZoomIn,
    Route,
    Book,
    CornerDownLeft,
    CornerDownRight,
    SmilePlus,
    MessagesSquare,
    AlignLeft,
    AlignCenter,
    AlignRight,
    DollarSign,
    Percent,
    MessageCircle,
    UserX,
    Ban,
    ArrowUpRight,
    ZoomOut,
    ChevronLeft,
    Volume2,
    VolumeX,
    FileText,
    Music,
    RefreshCw,
    Crop,
    RotateCcw,
    RotateCw,
    Undo2,
    Images,
    Palette,
    FolderInput,
    FolderOpen,
    FileDown,
    BookMarked,
    CopyCheck,
    ClipboardPaste,
    Trash2,
    HardDrive,
    Brain,
    Wrench,
    Terminal,
    MicOff,
    Code,
    PhoneOff,
    Captions,
    AudioLines,
    Globe,
    ListTodo,
    ListChecks,
    Bot,
    Folder,
    Bookmark,
    FlaskConical,
    File,
    Layers,
    Zap,
    Cable,
    CodeXml,
    ListTree,
    ListCollapse,
}

impl IconName {
    pub(crate) fn svg(self) -> &'static str {
        match self {
            Self::Archive => include_str!("icons/archive.svg"),
            Self::ArrowDown => include_str!("icons/arrow-down.svg"),
            Self::ArrowLeft => include_str!("icons/arrow-left.svg"),
            Self::ArrowRight => include_str!("icons/arrow-right.svg"),
            Self::ArrowUp => include_str!("icons/arrow-up.svg"),
            Self::Bell => include_str!("icons/bell.svg"),
            Self::Bold => include_str!("icons/bold.svg"),
            Self::BellOff => include_str!("icons/bell-off.svg"),
            Self::BadgeCheck => include_str!("icons/badge-check.svg"),
            Self::Check => include_str!("icons/check.svg"),
            Self::CheckCheck => include_str!("icons/check-check.svg"),
            Self::CheckMark => include_str!("icons/check-mark.svg"),
            Self::CheckMarkBold => include_str!("icons/check-mark-bold.svg"),
            Self::ChevronDown => include_str!("icons/chevron-down.svg"),
            Self::ChevronRight => include_str!("icons/chevron-right.svg"),
            Self::ChevronUp => include_str!("icons/chevron-up.svg"),
            Self::ChevronsUpDown => include_str!("icons/chevrons-up-down.svg"),
            Self::CircleAlert => include_str!("icons/circle-alert.svg"),
            Self::Circle => include_str!("icons/circle.svg"),
            Self::CircleX => include_str!("icons/circle-x.svg"),
            Self::CircleCheck => include_str!("icons/circle-check.svg"),
            Self::Clock => include_str!("icons/clock.svg"),
            Self::Copy => include_str!("icons/copy.svg"),
            Self::Download => include_str!("icons/download.svg"),
            Self::Ellipsis => include_str!("icons/ellipsis.svg"),
            Self::ExternalLink => include_str!("icons/external-link.svg"),
            Self::EllipsisVertical => include_str!("icons/ellipsis-vertical.svg"),
            Self::Eye => include_str!("icons/eye.svg"),
            Self::EyeOff => include_str!("icons/eye-off.svg"),
            Self::Files => include_str!("icons/files.svg"),
            Self::Film => include_str!("icons/film.svg"),
            Self::Forward => include_str!("icons/forward.svg"),
            Self::GitFork => include_str!("icons/git-fork.svg"),
            Self::GripVertical => include_str!("icons/grip-vertical.svg"),
            Self::Image => include_str!("icons/image.svg"),
            Self::Inbox => include_str!("icons/inbox.svg"),
            Self::House => include_str!("icons/house.svg"),
            Self::Box => include_str!("icons/box.svg"),
            Self::PanelLeft => include_str!("icons/panel-left.svg"),
            Self::LayoutGrid => include_str!("icons/layout-grid.svg"),
            Self::Database => include_str!("icons/database.svg"),
            Self::Users => include_str!("icons/users.svg"),
            Self::Swords => include_str!("icons/swords.svg"),
            Self::Monitor => include_str!("icons/monitor.svg"),
            Self::PanelsTopLeft => include_str!("icons/panels-top-left.svg"),
            Self::Info => include_str!("icons/info.svg"),
            Self::Italic => include_str!("icons/italic.svg"),
            Self::Link => include_str!("icons/link.svg"),
            Self::ListFilter => include_str!("icons/list-filter.svg"),
            Self::LoaderCircle => include_str!("icons/loader-circle.svg"),
            Self::Lock => include_str!("icons/lock.svg"),
            Self::LogOut => include_str!("icons/log-out.svg"),
            Self::Mail => include_str!("icons/mail.svg"),
            Self::MessageSquareDot => include_str!("icons/message-square-dot.svg"),
            Self::Mic => include_str!("icons/mic.svg"),
            Self::Minus => include_str!("icons/minus.svg"),
            Self::MinusMarkBold => include_str!("icons/minus-mark-bold.svg"),
            Self::Moon => include_str!("icons/moon.svg"),
            Self::Paperclip => include_str!("icons/paperclip.svg"),
            Self::Pause => include_str!("icons/pause.svg"),
            Self::Pencil => include_str!("icons/pencil.svg"),
            Self::Phone => include_str!("icons/phone.svg"),
            Self::Pin => include_str!("icons/pin.svg"),
            Self::Play => include_str!("icons/play.svg"),
            Self::Plus => include_str!("icons/plus.svg"),
            Self::Reply => include_str!("icons/reply.svg"),
            Self::Search => include_str!("icons/search.svg"),
            Self::Send => include_str!("icons/send.svg"),
            Self::Settings => include_str!("icons/settings.svg"),
            Self::Share => include_str!("icons/share.svg"),
            Self::ShieldAlert => include_str!("icons/shield-alert.svg"),
            Self::Share2 => include_str!("icons/share-2.svg"),
            Self::SkipBack => include_str!("icons/skip-back.svg"),
            Self::SkipForward => include_str!("icons/skip-forward.svg"),
            Self::Smile => include_str!("icons/smile.svg"),
            Self::Sparkles => include_str!("icons/sparkles.svg"),
            Self::SquarePen => include_str!("icons/square-pen.svg"),
            Self::Star => include_str!("icons/star.svg"),
            Self::StarFilled => include_str!("icons/star-filled.svg"),
            Self::Sun => include_str!("icons/sun.svg"),
            Self::Trash => include_str!("icons/trash.svg"),
            Self::TriangleAlert => include_str!("icons/triangle-alert.svg"),
            Self::Underline => include_str!("icons/underline.svg"),
            Self::User => include_str!("icons/user.svg"),
            Self::UserRound => include_str!("icons/user-round.svg"),
            Self::UserRoundPlus => include_str!("icons/user-round-plus.svg"),
            Self::UsersRound => include_str!("icons/users-round.svg"),
            Self::Video => include_str!("icons/video.svg"),
            Self::X => include_str!("icons/x.svg"),
            Self::ZoomIn => include_str!("icons/zoom-in.svg"),
            Self::Route => include_str!("icons/route.svg"),
            Self::Book => include_str!("icons/book.svg"),
            Self::CornerDownLeft => include_str!("icons/corner-down-left.svg"),
            Self::CornerDownRight => include_str!("icons/corner-down-right.svg"),
            Self::SmilePlus => include_str!("icons/smile-plus.svg"),
            Self::MessagesSquare => include_str!("icons/messages-square.svg"),
            Self::AlignLeft => include_str!("icons/align-left.svg"),
            Self::AlignCenter => include_str!("icons/align-center.svg"),
            Self::AlignRight => include_str!("icons/align-right.svg"),
            Self::DollarSign => include_str!("icons/dollar-sign.svg"),
            Self::Percent => include_str!("icons/percent.svg"),
            Self::MessageCircle => include_str!("icons/message-circle.svg"),
            Self::UserX => include_str!("icons/user-x.svg"),
            Self::Ban => include_str!("icons/ban.svg"),
            Self::ArrowUpRight => include_str!("icons/arrow-up-right.svg"),
            Self::ZoomOut => include_str!("icons/zoom-out.svg"),
            Self::ChevronLeft => include_str!("icons/chevron-left.svg"),
            Self::Volume2 => include_str!("icons/volume-2.svg"),
            Self::VolumeX => include_str!("icons/volume-x.svg"),
            Self::FileText => include_str!("icons/file-text.svg"),
            Self::Music => include_str!("icons/music.svg"),
            Self::RefreshCw => include_str!("icons/refresh-cw.svg"),
            Self::Crop => include_str!("icons/crop.svg"),
            Self::RotateCcw => include_str!("icons/rotate-ccw.svg"),
            Self::RotateCw => include_str!("icons/rotate-cw.svg"),
            Self::Undo2 => include_str!("icons/undo-2.svg"),
            Self::Images => include_str!("icons/images.svg"),
            Self::Palette => include_str!("icons/palette.svg"),
            Self::FolderInput => include_str!("icons/folder-input.svg"),
            Self::FolderOpen => include_str!("icons/folder-open.svg"),
            Self::FileDown => include_str!("icons/file-down.svg"),
            Self::BookMarked => include_str!("icons/book-marked.svg"),
            Self::CopyCheck => include_str!("icons/copy-check.svg"),
            Self::ClipboardPaste => include_str!("icons/clipboard-paste.svg"),
            Self::Trash2 => include_str!("icons/trash-2.svg"),
            Self::HardDrive => include_str!("icons/hard-drive.svg"),
            Self::Brain => include_str!("icons/brain.svg"),
            Self::Wrench => include_str!("icons/wrench.svg"),
            Self::Terminal => include_str!("icons/terminal.svg"),
            Self::Code => include_str!("icons/code.svg"),
            Self::MicOff => include_str!("icons/mic-off.svg"),
            Self::PhoneOff => include_str!("icons/phone-off.svg"),
            Self::Captions => include_str!("icons/captions.svg"),
            Self::AudioLines => include_str!("icons/audio-lines.svg"),
            Self::Globe => include_str!("icons/globe.svg"),
            Self::ListTodo => include_str!("icons/list-todo.svg"),
            Self::ListChecks => include_str!("icons/list-checks.svg"),
            Self::Bot => include_str!("icons/bot.svg"),
            Self::Folder => include_str!("icons/folder.svg"),
            Self::Bookmark => include_str!("icons/bookmark.svg"),
            Self::FlaskConical => include_str!("icons/flask-conical.svg"),
            Self::File => include_str!("icons/file.svg"),
            Self::Layers => include_str!("icons/layers.svg"),
            Self::Zap => include_str!("icons/zap.svg"),
            Self::Cable => include_str!("icons/cable.svg"),
            Self::CodeXml => include_str!("icons/code-xml.svg"),
            Self::ListTree => include_str!("icons/list-tree.svg"),
            Self::ListCollapse => include_str!("icons/list-collapse.svg"),
        }
    }
}

/// Tamanho padrão dos ícones dentro de botões (`size-4`).
pub const DEFAULT_SIZE: f32 = 16.;

#[derive(IntoElement)]
pub struct Icon {
    name: IconName,
    size: f32,
    color: Option<Hsla>,
    transformation: Option<Transformation>,
    timed: Option<crate::kit::TimedTransformation>,
}

impl Icon {
    pub fn new(name: IconName) -> Self {
        Self {
            name,
            size: DEFAULT_SIZE,
            color: None,
            transformation: None,
            timed: None,
        }
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// Cor do traço. Sem cor, usa `--foreground`.
    pub fn color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }

    pub fn with_transformation(mut self, transformation: Transformation) -> Self {
        self.transformation = Some(transformation);
        self
    }

    /// Animação contínua (por exemplo, o giro do [`crate::Spinner`]).
    pub fn with_timed_transformation(
        mut self,
        transformation: crate::kit::TimedTransformation,
    ) -> Self {
        self.timed = Some(transformation);
        self
    }
}

impl RenderOnce for Icon {
    fn render(self, window: &mut Window, _cx: &mut App) -> impl IntoElement {
        // Sem `color`, o `currentColor` do SVG: a cor do texto em volta (o
        // ícone num botão segue a cor do botão, num texto apagado fica apagado).
        let mut icon: Svg = svg()
            .data(self.name.svg().as_bytes())
            .size(px(self.size))
            .flex_shrink_0()
            .when_some(
                self.color.or_else(|| crate::engine::icon_color(window)),
                |this, color| this.text_color(color),
            );
        if let Some(timed) = self.timed {
            icon = icon.with_timed_transformation(timed);
        } else if let Some(transformation) = self.transformation {
            icon = icon.with_transformation(transformation);
        }
        icon
    }
}
