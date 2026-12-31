//! Alert — `apps/ui/registry/default/ui/alert.tsx` do coss ui: um aviso com
//! ícone, título, texto e botões.
//!
//! | Parte | Classes do coss | Aqui |
//! |---|---|---|
//! | `Alert` | `relative grid w-full items-start gap-x-2 gap-y-0.5 rounded-xl border px-3.5 py-3 text-card-foreground text-sm` | a mesma caixa; a grade vira uma linha: ícone, textos, botões |
//! | colunas | `has-[>svg]:grid-cols-[calc(var(--spacing)*4)_1fr]`, `has-data-[slot=alert-action]:grid-cols-[1fr_auto]`, `has-[>svg]:has-data-[slot=alert-action]:grid-cols-[calc(var(--spacing)*4)_1fr_auto]`, `has-[>svg]:gap-x-2` | o ícone de 16 px, os textos no que sobra e os botões na largura deles, a 8 px |
//! | ícone | `[&>svg]:h-lh [&>svg]:w-4` | centrado na primeira linha (20 px) |
//! | `default` | `bg-transparent dark:bg-input/32 [&>svg]:text-muted-foreground` | [`AlertVariant::Default`] |
//! | as outras | `border-destructive/32 bg-destructive/4 [&>svg]:text-destructive`, `border-info/32 bg-info/4 [&>svg]:text-info`, `border-success/32 bg-success/4 [&>svg]:text-success`, `border-warning/32 bg-warning/4 [&>svg]:text-warning` | a cor da variante a 32 % na borda e a 4 % no fundo |
//! | `AlertTitle` | `font-medium [svg~&]:col-start-2` | [`Alert::title`] |
//! | `AlertDescription` | `flex flex-col gap-2.5 text-muted-foreground [svg~&]:col-start-2` | [`AlertDescription`] |
//! | `AlertAction` | `flex gap-1`, `sm:row-start-1 sm:row-end-3 sm:self-center`, `max-sm:col-start-2 max-sm:mt-2`; a coluna segue as irmãs: `sm:[[data-slot=alert-description]~&]:col-start-2 sm:[[data-slot=alert-title]~&]:col-start-2 sm:[svg~&]:col-start-2 sm:[svg~[data-slot=alert-description]~&]:col-start-3 sm:[svg~[data-slot=alert-title]~&]:col-start-3` | [`Alert::action`]: à direita, no meio da altura; numa janela com menos de 640 px, embaixo do texto |
//!
//! Leitor de tela: `role="alert"` com `aria-live="assertive"`. O nome do aviso
//! é o título e o texto juntos, lido de uma vez quando ele aparece ou muda,
//! sem mexer no foco. Os botões e os links ficam fora dessa leitura
//! automática e seguem no Tab. O ícone é decorativo, a não ser com
//! [`Alert::icon_label`].
//!
//! - Not ported: sem ícone, o coss abaixo de `sm` põe a descrição ao lado do
//!   título quando há botões (sobra da grade); aqui ela continua embaixo.
//!
//! ```ignore
//! Alert::new("sign-in-failed")
//!     .variant(AlertVariant::Error)
//!     .icon(IconName::CircleAlert)
//!     .title("Sign-in canceled")
//!     .description("Try again when you are ready.")
//!     .action(Button::new("retry").size(ButtonSize::Xs).label("Try again"));
//! ```

use crate::icon::{DEFAULT_SIZE, Icon, IconName};
use crate::kit::{
    AnyElement, App, Bounds, Div, Element, ElementId, FontWeight, GlobalElementId, Hsla,
    InspectorElementId, InteractiveElement as _, IntoElement, LayoutId, ParentElement, Pixels,
    RenderOnce, Role, SharedString, Stateful, StatefulInteractiveElement as _, StyleRefinement,
    Styled, Window, accesskit, base::StyledExt as _, div, hsla, prelude::FluentBuilder as _, px,
};
use crate::theme::{ActiveTheme, Theme, radius, with_alpha};

/// `text-sm`: a altura de uma linha (`h-lh` do ícone).
const LINE: f32 = 20.;

/// `variant` do Alert.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AlertVariant {
    #[default]
    Default,
    Error,
    Info,
    Success,
    Warning,
}

impl AlertVariant {
    /// Fundo, borda e ícone.
    fn colors(self, theme: &Theme) -> (Hsla, Hsla, Hsla) {
        let tone = match self {
            Self::Default => {
                let bg = if theme.is_dark {
                    with_alpha(theme.input, 0.32)
                } else {
                    // `bg-transparent`.
                    hsla(0., 0., 0., 0.)
                };
                return (bg, theme.border, theme.muted_foreground);
            }
            Self::Error => theme.destructive,
            Self::Info => theme.info,
            Self::Success => theme.success,
            Self::Warning => theme.warning,
        };
        (with_alpha(tone, 0.04), with_alpha(tone, 0.32), tone)
    }
}

/// `AlertDescription`: o texto, que quebra na largura do aviso, e o que mais
/// vier embaixo dele a 10 px (um link, uma lista).
pub struct AlertDescription {
    text: SharedString,
    children: Vec<AnyElement>,
}

impl AlertDescription {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            children: Vec::new(),
        }
    }
}

impl From<SharedString> for AlertDescription {
    fn from(text: SharedString) -> Self {
        Self::new(text)
    }
}

impl From<&'static str> for AlertDescription {
    fn from(text: &'static str) -> Self {
        Self::new(text)
    }
}

impl From<String> for AlertDescription {
    fn from(text: String) -> Self {
        Self::new(text)
    }
}

impl ParentElement for AlertDescription {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

/// `Alert`.
#[derive(IntoElement)]
pub struct Alert {
    id: ElementId,
    variant: AlertVariant,
    icon: Option<IconName>,
    icon_label: Option<SharedString>,
    title: Option<SharedString>,
    description: Option<AlertDescription>,
    actions: Vec<AnyElement>,
    style: StyleRefinement,
}

/// Os métodos de estilo fazem o papel do `className`.
impl Styled for Alert {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl Alert {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            variant: AlertVariant::Default,
            icon: None,
            icon_label: None,
            title: None,
            description: None,
            actions: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    pub fn variant(mut self, variant: AlertVariant) -> Self {
        self.variant = variant;
        self
    }

    /// O ícone na altura da primeira linha, na cor da variante.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// `aria-label` do ícone, lido antes do título ("Error"). Sem ele, o ícone
    /// é decorativo.
    pub fn icon_label(mut self, label: impl Into<SharedString>) -> Self {
        self.icon_label = Some(label.into());
        self
    }

    /// `AlertTitle`.
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// `AlertDescription`: um texto, ou um [`AlertDescription`] com mais coisas
    /// embaixo.
    pub fn description(mut self, description: impl Into<AlertDescription>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Um botão do `AlertAction`; cada chamada põe mais um, a 4 px.
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.actions.push(action.into_any_element());
        self
    }

    /// O que o leitor de tela ouve: o ícone, o título e o texto.
    fn name(&self) -> String {
        let description = self.description.as_ref().map(|it| &it.text);
        let parts = [self.icon_label.as_ref(), self.title.as_ref(), description];
        let mut name = String::new();
        for part in parts.into_iter().flatten().map(|part| part.trim()) {
            if part.is_empty() {
                continue;
            }
            if !name.is_empty() {
                // Uma pausa entre as partes, sem dobrar a pontuação.
                let stop = name.ends_with(['.', '!', '?', ':', '…']);
                name.push_str(if stop { " " } else { ". " });
            }
            name.push_str(part);
        }
        name
    }
}

impl RenderOnce for Alert {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let (bg, border, icon_color) = self.variant.colors(&theme);
        let name = self.name();
        // `sm:`, pela largura da janela.
        let wide = window.viewport_size().width >= px(640.);
        let has_icon = self.icon.is_some();
        let has_action = !self.actions.is_empty();

        let actions = has_action.then(|| {
            quiet(
                div()
                    .id("alert-action")
                    .flex()
                    .flex_shrink_0()
                    .gap(px(4.))
                    .children(self.actions),
            )
        });
        let (beside, below) = if wide {
            (actions, None)
        } else {
            (None, actions)
        };

        // As linhas da grade: quando os botões são mais altos que os textos, a
        // sobra se divide igualmente entre elas.
        let row = || div().flex_grow(1.).flex_shrink_0();
        // Os botões ocupam as linhas 1 e 2, que existem mesmo vazias.
        let missing = if beside.is_some() {
            2 - usize::from(self.title.is_some()) - usize::from(self.description.is_some())
        } else {
            0
        };
        let texts = div()
            .flex()
            .flex_col()
            .self_stretch()
            .flex_1()
            .min_w_0()
            .gap(px(2.))
            .children(
                self.title
                    .map(|title| row().font_weight(FontWeight::MEDIUM).child(title)),
            )
            .children(self.description.map(|description| {
                row()
                    .flex()
                    .flex_col()
                    .gap(px(10.))
                    .text_color(theme.muted_foreground)
                    .child(description.text)
                    .when(!description.children.is_empty(), |this| {
                        this.child(quiet(
                            div()
                                .id("alert-content")
                                .flex()
                                .flex_col()
                                .gap(px(10.))
                                .children(description.children),
                        ))
                    })
            }))
            .children((0..missing).map(|_| row()))
            // `max-sm:mt-2`, além do `gap-y-0.5`.
            .children(below.map(|actions| div().flex().mt(px(8.)).child(actions)));

        announced(
            div()
                .id(self.id)
                .relative()
                .flex()
                .items_start()
                .gap(px(8.))
                .w_full()
                .rounded(px(radius::XL))
                .border_1()
                .border_color(border)
                .bg(bg)
                .px(px(14.))
                .py(px(12.))
                .text_size(px(14.))
                .line_height(px(LINE))
                .text_color(theme.card_foreground)
                .refine_style(&self.style)
                .children(self.icon.map(|icon| {
                    div()
                        .flex()
                        .flex_shrink_0()
                        .items_center()
                        .w(px(DEFAULT_SIZE))
                        .h(px(LINE))
                        .child(Icon::new(icon).color(icon_color))
                }))
                .child(texts)
                // Abaixo de `sm`, a terceira coluna (`auto`) fica vazia, com o
                // `gap-x-2` antes dela.
                .when(!wide && has_icon && has_action, |this| this.child(div()))
                .children(beside.map(|actions| div().flex().self_center().child(actions))),
            name,
        )
    }
}

/// O aviso, lido de uma vez assim que aparece ou muda.
fn announced(inner: Stateful<Div>, name: String) -> LiveRegion {
    LiveRegion {
        inner: inner
            .role(Role::Alert)
            .when(!name.is_empty(), |this| this.aria_label(name)),
        live: accesskit::Live::Assertive,
    }
}

/// Um grupo de controles dentro do aviso que não é lido junto com ele: sem
/// isto, cada botão herdaria o `aria-live` e seria anunciado sozinho.
fn quiet(inner: Stateful<Div>) -> LiveRegion {
    LiveRegion {
        inner: inner.role(Role::Group),
        live: accesskit::Live::Off,
    }
}

/// Lido inteiro a cada mudança. O adaptador do macOS só anuncia o valor do nó, e
/// não o nome; nos outros sistemas, os dois seriam lidos em seguida.
fn announce(node: &mut accesskit::Node, from_value: bool) {
    node.set_live_atomic();
    if from_value && let Some(name) = node.label().map(str::to_string) {
        node.set_value(name);
    }
}

/// O elemento com `aria-live`, que o GPUI não tem nos métodos do `div`.
struct LiveRegion {
    inner: Stateful<Div>,
    live: accesskit::Live,
}

impl Element for LiveRegion {
    type RequestLayoutState = <Stateful<Div> as Element>::RequestLayoutState;
    type PrepaintState = <Stateful<Div> as Element>::PrepaintState;

    fn id(&self) -> Option<ElementId> {
        Element::id(&self.inner)
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        self.inner.source_location()
    }

    fn a11y_role(&self) -> Option<Role> {
        self.inner.a11y_role()
    }

    fn write_a11y_info(&self, node: &mut accesskit::Node) {
        self.inner.write_a11y_info(node);
        node.set_live(self.live);
        if self.live != accesskit::Live::Off {
            announce(node, cfg!(target_os = "macos"));
        }
    }

    fn request_layout(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        self.inner.request_layout(id, inspector_id, window, cx)
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        request_layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        self.inner
            .prepaint(id, inspector_id, bounds, request_layout, window, cx)
    }

    fn paint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        request_layout: &mut Self::RequestLayoutState,
        prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.inner.paint(
            id,
            inspector_id,
            bounds,
            request_layout,
            prepaint,
            window,
            cx,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_name_joins_the_parts_without_doubling_the_stop() {
        let alert =
            |title: &'static str| Alert::new("alert").title(title).description("Try again.");
        assert_eq!(alert("Canceled").name(), "Canceled. Try again.");
        assert_eq!(alert("Heads up!").name(), "Heads up! Try again.");
        assert_eq!(alert(" ").name(), "Try again.");
        let named = alert("Canceled").icon_label("Error");
        assert_eq!(named.name(), "Error. Canceled. Try again.");
        assert_eq!(Alert::new("alert").name(), "");
    }

    /// O `aria-live` não aparece na árvore de depuração do GPUI.
    #[test]
    fn only_the_alert_itself_is_announced() {
        let node = |region: LiveRegion| {
            let mut node = accesskit::Node::new(region.a11y_role().expect("sem papel"));
            region.write_a11y_info(&mut node);
            node
        };
        let alert = node(announced(div().id("alert"), "Canceled".into()));
        assert_eq!(alert.role(), Role::Alert);
        assert_eq!(alert.label(), Some("Canceled"));
        assert_eq!(alert.live(), Some(accesskit::Live::Assertive));
        assert!(alert.is_live_atomic());
        // No macOS, o que se anuncia é o valor.
        for (from_value, value) in [(false, None), (true, Some("Canceled"))] {
            let mut node = accesskit::Node::new(Role::Alert);
            node.set_label("Canceled");
            announce(&mut node, from_value);
            assert_eq!(node.value(), value);
        }
        let actions = node(quiet(div().id("actions")));
        assert_eq!(actions.live(), Some(accesskit::Live::Off));
    }
}
