//! Port não oficial do coss ui para GPUI.
//!
//! Os componentes seguem o código-fonte do coss ui (MIT, coss.com e Origin UI):
//! mesmos nomes, variantes e medidas pré-definidas. As aplicações usam o GPUI
//! re-exportado em [`kit`], para nunca haver duas versões do GPUI no mesmo app.

pub use gpui_kit as kit;

pub mod avatar;
pub mod badge;
pub mod button;
pub mod chat;
mod composite;
mod field;
pub mod frame;
pub mod group;
pub mod hover_group;
pub mod icon;
pub mod input;
pub mod input_group;
pub mod item;
pub mod kbd;
pub mod label;
pub mod menu;
pub mod popover;
mod popup;
pub mod scroll_area;
pub mod segmented_control;
pub mod separator;
pub mod sidebar;
pub mod skeleton;
pub mod spinner;
pub mod style;
pub mod switch;
pub mod textarea;
pub mod theme;
pub mod toggle;
pub mod toggle_group;
pub mod tooltip;

pub use avatar::{Avatar, AvatarGroup, Topmost};
pub use badge::{Badge, BadgeSize, BadgeVariant};
pub use button::{Button, ButtonSize, ButtonVariant};
pub use chat::{
    ChatAlign, ChatBubble, ChatBubbleVariant, ChatDatePill, ChatDeliveryIndicator,
    ChatJumpToLatestButton, ChatMessage, ChatMessageText, ChatTypingIndicator, ChatUnreadDivider,
    DeliveryStatus,
};
pub use frame::{Frame, FrameDescription, FrameFooter, FrameHeader, FramePanel, FrameTitle};
pub use group::{Group, GroupText, Segment};
pub use hover_group::HoverGroup;
pub use icon::{Icon, IconName};
pub use input::{Input, InputSize};
pub use input_group::{AddonAlign, InputGroup, InputGroupAddon, InputGroupText};
pub use item::{Item, ItemContent, ItemGroup, ItemMedia, ItemSize, ItemVariant};
pub use kbd::{Kbd, KbdGroup};
/// Estados de texto do `gpui-base` usados pelo [`Input`] e pelo [`Textarea`].
pub use kit::base::input::{InputState, TextareaState};
pub use label::Label;
pub use menu::{
    Menu, MenuCheckboxItem, MenuCheckboxVariant, MenuItem, MenuItemVariant, MenuRadioGroup,
    MenuRadioItem, MenuSub,
};
pub use popover::{Popover, PopoverControl, PopoverDescription, PopoverTitle};
pub use popup::{Align, Side};
pub use scroll_area::ScrollArea;
pub use segmented_control::{
    SegmentedBehavior, SegmentedControl, SegmentedControlItem, SegmentedControlSize,
};
pub use separator::{Orientation, Separator};
pub use sidebar::SidebarMenuAction;
pub use skeleton::Skeleton;
pub use spinner::Spinner;
pub use switch::{Switch, SwitchLabel};
pub use textarea::{Textarea, TextareaSize, textarea_state};
pub use theme::{ActiveTheme, Theme};
pub use toggle::{Toggle, ToggleSize, ToggleVariant};
pub use toggle_group::{ToggleGroup, ToggleGroupItem};
pub use tooltip::Tooltip;

/// Família da fonte do coss ui: Cal Sans, versão `calsans-cossui` (OFL-1.1),
/// embutida e registrada por [`init`]. Aplique na raiz da janela:
/// `div().font_family(coss_gpui::FONT_SANS)`.
pub const FONT_SANS: &str = "Cal Sans";

/// Variações da fonte como o navegador aplica no coss ui: o eixo `opsz` segue o
/// tamanho do texto (`font-optical-sizing: auto`); os demais eixos ficam no
/// padrão e `wght` segue o peso. Aplique na raiz junto com [`FONT_SANS`]:
/// `div().font_family(FONT_SANS).font_variations(coss_gpui::font_variations())`.
///
/// Requer o GPUI com suporte a eixos variáveis (ver README, "GPUI modificado").
pub fn font_variations() -> kit::FontVariations {
    kit::FontVariations::new().optical_sizing(true)
}

/// `fonts/calsans-cossui/CalSansVF.ttf` de github.com/calcom/sans, v2.020.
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
    scroll_area::init(cx);
    composite::init(cx);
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
