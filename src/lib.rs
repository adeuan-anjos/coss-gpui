//! Port não oficial do coss ui para GPUI.
//!
//! Os componentes seguem o código-fonte do coss ui (MIT, coss.com e Origin UI):
//! mesmos nomes, variantes e medidas pré-definidas. As aplicações usam o GPUI
//! re-exportado em [`kit`], para nunca haver duas versões do GPUI no mesmo app.

pub use gpui_kit as kit;

pub mod avatar;
pub mod button;
pub mod icon;
pub mod separator;
pub mod spinner;
pub mod theme;

pub use avatar::Avatar;
pub use button::{Button, ButtonSize, ButtonVariant};
pub use icon::{Icon, IconName};
pub use separator::{Orientation, Separator};
pub use spinner::Spinner;
pub use theme::{ActiveTheme, Theme};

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

/// Registra a fonte, o tema inicial e o modo de texto. Chame uma vez, antes de abrir
/// janelas.
///
/// O texto passa a ser suavizado em tons de cinza, como o Chrome desenha o
/// coss ui. Sem isso, o GPUI segue o ClearType do Windows e o texto ganha
/// franjas coloridas. Para voltar ao padrão do sistema, chame depois
/// `cx.set_text_rendering_mode(TextRenderingMode::PlatformDefault)`.
pub fn init(cx: &mut kit::App) {
    cx.text_system()
        .add_fonts(vec![std::borrow::Cow::Borrowed(CAL_SANS)])
        .expect("Cal Sans embutida deve carregar");
    cx.set_text_rendering_mode(kit::TextRenderingMode::Grayscale);
    let appearance = cx.window_appearance();
    Theme::apply(appearance, cx);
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
