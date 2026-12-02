//! Navegação de páginas — **Não existe no coss ui** (extensão do
//! coss-gpui).
//!
//! Página anterior, "Página 3 de 120" e próxima, para um PDF. As setas são
//! para cima e para baixo (a direção em que as páginas de um documento
//! correm), diferentes das setas laterais do [`crate::MediaViewer`], que
//! trocam de anexo: as duas navegações não se confundem.
//!
//! | Parte | Componente portado |
//! |---|---|
//! | anterior, próxima | [`crate::Button`] `ghost` `icon` com [`crate::Tooltip`], ícones `chevron-up` e `chevron-down` |
//! | "Página 3 de 120" | `text-sm tabular-nums text-muted-foreground`, caixa de largura fixa |
//!
//! **Medidas.** `gap-1`; o texto numa caixa de [`LABEL_WIDTH`] px, centrado:
//! nada anda quando o número ganha um algarismo.

use std::rc::Rc;

use crate::button::ButtonVariant;
use crate::icon::IconName;
use crate::kit::{
    App, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce,
    SharedString, StatefulInteractiveElement as _, Styled as _, Window, div, px,
};
use crate::media_controls::icon_action;
use crate::style::tabular_nums;
use crate::theme::ActiveTheme as _;

/// Largura do texto ("Página 500 de 500" em `text-sm` cabe com folga).
pub const LABEL_WIDTH: f32 = 160.;

/// Os textos (o aplicativo traduz).
#[derive(Clone)]
pub struct PageLabels {
    pub previous_page: SharedString,
    pub next_page: SharedString,
    /// O texto da posição, com `{page}` e `{count}` no lugar dos números.
    pub page_of: SharedString,
}

impl Default for PageLabels {
    fn default() -> Self {
        Self {
            previous_page: "Previous page".into(),
            next_page: "Next page".into(),
            page_of: "Page {page} of {count}".into(),
        }
    }
}

/// `template` com `{page}` e `{count}` trocados.
pub fn page_text(template: &str, page: usize, count: usize) -> String {
    template
        .replace("{page}", &page.to_string())
        .replace("{count}", &count.to_string())
}

type Handler = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// Anterior, posição e próxima.
#[derive(IntoElement)]
pub struct PageNavigator {
    id: ElementId,
    index: usize,
    count: usize,
    labels: PageLabels,
    on_change: Option<Handler>,
}

impl PageNavigator {
    /// `index` de 0. `id` prefixa as partes medidas (`id/page-previous`,
    /// `id/page`, com a página como valor, e `id/page-next`).
    pub fn new(id: impl Into<ElementId>, index: usize, count: usize) -> Self {
        Self {
            id: id.into(),
            index: index.min(count.saturating_sub(1)),
            count,
            labels: PageLabels::default(),
            on_change: None,
        }
    }

    pub fn labels(mut self, labels: PageLabels) -> Self {
        self.labels = labels;
        self
    }

    /// A página nova (de 0).
    pub fn on_change(mut self, handler: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for PageNavigator {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let Self {
            id,
            index,
            count,
            labels,
            on_change,
        } = self;
        let go = |to: usize| {
            let handler = on_change.clone();
            move |window: &mut Window, cx: &mut App| {
                if let Some(handler) = &handler {
                    handler(to, window, cx);
                }
            }
        };
        let text = page_text(&labels.page_of, index + 1, count.max(1));
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(4.))
            .child(icon_action(
                &id,
                "page-previous",
                IconName::ChevronUp,
                labels.previous_page.clone(),
                ButtonVariant::Ghost,
                None,
                index == 0,
                go(index.saturating_sub(1)),
            ))
            .child(
                div()
                    .id((id.clone(), "page-label"))
                    .relative()
                    .flex()
                    .flex_none()
                    .w(px(LABEL_WIDTH))
                    .justify_center()
                    .text_size(px(14.))
                    .line_height(px(20.))
                    .text_color(theme.muted_foreground)
                    .font_features(tabular_nums())
                    .aria_label(SharedString::from(text.clone()))
                    .child(text)
                    .children(crate::probe::here(
                        || crate::probe::key(&id, "page"),
                        "viewer-page",
                        crate::probe::square(),
                        Some(index as f32),
                    )),
            )
            .child(icon_action(
                &id,
                "page-next",
                IconName::ChevronDown,
                labels.next_page.clone(),
                ButtonVariant::Ghost,
                None,
                index + 1 >= count,
                go(index + 1),
            ))
    }
}

#[cfg(test)]
mod tests {
    use super::page_text;

    #[test]
    fn page_text_fills_both_numbers() {
        assert_eq!(
            page_text("Página {page} de {count}", 3, 120),
            "Página 3 de 120"
        );
        assert_eq!(page_text("{page}/{count}", 1, 1), "1/1");
    }
}
