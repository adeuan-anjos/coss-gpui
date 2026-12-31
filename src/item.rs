//! Item — linha com mídia, título, descrição e ações (listas de pessoas,
//! conversas, arquivos). **Não existe no coss ui** (extensão do coss-gpui).
//! A anatomia segue o `Item` do shadcn/ui só como referência; nada aqui
//! desenha superfície própria. Cada peça vem de um componente já portado:
//!
//! | Parte | De onde vem |
//! |---|---|
//! | `outline` | [`crate::frame::panel_surface`] (o FramePanel) |
//! | `muted` | [`crate::frame::frame_background`] (o fundo do Frame) |
//! | foco pelo Tab | [`crate::style::focus_visible_ring`] (o anel do Button) |
//! | hover e item atual | [`crate::menu::row_colors`] (o destaque do item de menu: fundo e texto) |
//! | título e descrição | [`crate::FrameTitle`] e [`crate::FrameDescription`] |
//! | ícones | [`crate::Icon`] |
//! | imagem | `img` com `object-cover`, como a foto do Avatar |
//!
//! Layout: mídia e texto centralizados na linha; título e descrição colados
//! (sem espaço entre as linhas de 20 px), de modo que as duas linhas somam os
//! 40 px de um avatar `size-10`.
//!
//! ```ignore
//! Item::new("ana")
//!     .variant(ItemVariant::Outline)
//!     .media(ItemMedia::new(Avatar::new().size(40.).fallback("AS")))
//!     .content(ItemContent::new().title("Ana Souza").description("Online"))
//!     .action(Button::new("call").variant(ButtonVariant::Ghost).size(ButtonSize::Icon).icon(IconName::Phone));
//! ```
//!
//! O menu do clique direito ([`Item::context_menu`]) é o [`ContextMenu`]
//! portado em volta da linha, que não muda de tamanho nem de desenho.

use std::rc::Rc;

use crate::context_menu::ContextMenu;
use crate::frame::{FrameDescription, FrameTitle, PANEL_RADIUS, frame_background, panel_surface};
use crate::hover_group::HoverGroup;
use crate::icon::{Icon, IconName};
use crate::kit::MouseButton;
use crate::kit::{
    AnyElement, App, ClickEvent, ElementId, ImageSource, InteractiveElement, IntoElement,
    ObjectFit, ParentElement, RenderOnce, Role, SharedString, StatefulInteractiveElement as _,
    Styled, StyledImage as _, Window, div, img, prelude::FluentBuilder as _, px, relative,
    transparent_black,
};
use crate::menu::row_colors;
use crate::separator::Separator;
use crate::theme::{ActiveTheme, Theme, radius, with_alpha};

/// `variant` do Item.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ItemVariant {
    /// Sem fundo nem borda.
    #[default]
    Default,
    /// Superfície do FramePanel.
    Outline,
    /// Fundo do Frame.
    Muted,
}

/// `size` do Item.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ItemSize {
    #[default]
    Default,
    Sm,
    Xs,
}

impl ItemSize {
    /// (gap, padding x, padding y).
    fn spacing(self) -> (f32, f32, f32) {
        match self {
            // `gap-2.5 px-3 py-2.5` (o `sm` da referência é igual).
            Self::Default | Self::Sm => (10., 12., 10.),
            // `gap-2 px-2.5 py-2`.
            Self::Xs => (8., 10., 8.),
        }
    }

    /// Lado da mídia `image`.
    fn image(self) -> f32 {
        match self {
            Self::Default => 40.,
            Self::Sm => 32.,
            Self::Xs => 24.,
        }
    }
}

enum MediaKind {
    Element(AnyElement),
    Icon(IconName),
    Image(ImageSource),
}

/// ItemMedia: o que fica à esquerda.
pub struct ItemMedia {
    kind: MediaKind,
}

impl ItemMedia {
    /// Qualquer elemento: um [`crate::Avatar`], um [`crate::AvatarGroup`].
    pub fn new(element: impl IntoElement) -> Self {
        Self {
            kind: MediaKind::Element(element.into_any_element()),
        }
    }

    /// Um ícone de 16 px.
    pub fn icon(icon: IconName) -> Self {
        Self {
            kind: MediaKind::Icon(icon),
        }
    }

    /// Imagem recortada (40 px; `sm`: 32; `xs`: 24), `rounded-sm`.
    pub fn image(source: impl Into<ImageSource>) -> Self {
        Self {
            kind: MediaKind::Image(source.into()),
        }
    }
}

/// ItemContent: título e descrição empilhados.
#[derive(Default)]
pub struct ItemContent {
    title: Option<AnyElement>,
    title_end: Option<AnyElement>,
    description: Option<AnyElement>,
    description_end: Option<AnyElement>,
    end: bool,
}

impl ItemContent {
    pub fn new() -> Self {
        Self::default()
    }

    /// Uma linha, cortada com reticências.
    pub fn title(mut self, title: impl IntoElement) -> Self {
        self.title = Some(title.into_any_element());
        self
    }

    /// Até duas linhas, em `muted-foreground`.
    pub fn description(mut self, description: impl IntoElement) -> Self {
        self.description = Some(description.into_any_element());
        self
    }

    /// Elemento no fim da linha do título (o horário de uma conversa).
    pub fn title_end(mut self, element: impl IntoElement) -> Self {
        self.title_end = Some(element.into_any_element());
        self
    }

    /// Elementos no fim da linha da descrição (contador de não lidas,
    /// ícones de fixada e silenciada).
    pub fn description_end(mut self, element: impl IntoElement) -> Self {
        self.description_end = Some(element.into_any_element());
        self
    }

    /// Alinha a coluna à direita (uma coluna de horário ou duração).
    pub fn end(mut self) -> Self {
        self.end = true;
        self
    }
}

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// Item: a linha inteira. Com [`Item::on_click`] ou [`Item::href`] vira
/// clicável (hover, foco pelo Tab, Enter e Espaço).
#[derive(IntoElement)]
pub struct Item {
    id: ElementId,
    variant: ItemVariant,
    size: ItemSize,
    header: Option<AnyElement>,
    media: Option<ItemMedia>,
    contents: Vec<ItemContent>,
    actions: Vec<(AnyElement, bool)>,
    footer: Option<AnyElement>,
    href: Option<SharedString>,
    on_click: Option<ClickHandler>,
    selected: bool,
    checked: bool,
    choice: Option<Role>,
    accessibility_label: Option<SharedString>,
    title_action: Option<TitleAction>,
    context_menu: Option<(ElementId, MenuBuilder)>,
    flush: Option<(bool, bool)>,
}

/// O que vai no fim da linha do título e depende do grupo da linha
/// ([`Item::title_action`]).
type TitleAction = Box<dyn FnOnce(&HoverGroup) -> AnyElement>;

/// Preenche o menu do clique direito ([`Item::context_menu`]).
type MenuBuilder = Box<dyn FnOnce(ContextMenu) -> ContextMenu>;

impl Item {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            variant: ItemVariant::Default,
            size: ItemSize::Default,
            header: None,
            media: None,
            contents: Vec::new(),
            actions: Vec::new(),
            footer: None,
            href: None,
            on_click: None,
            selected: false,
            checked: false,
            choice: None,
            accessibility_label: None,
            title_action: None,
            context_menu: None,
            flush: None,
        }
    }

    pub fn variant(mut self, variant: ItemVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: ItemSize) -> Self {
        self.size = size;
        self
    }

    /// Uma linha de uma lista que encosta nas bordas de um [`crate::FramePanel`] sem
    /// `padding`, uma embaixo da outra ou com um [`Separator`] entre elas: o destaque e
    /// o anel de foco vão de borda a borda, e só arredondam em cima na primeira
    /// (`first`) e embaixo na última (`last`), por dentro da borda do painel. O anel
    /// fica por dentro da linha, onde a vizinha não o cobre.
    pub fn flush(mut self, first: bool, last: bool) -> Self {
        self.flush = Some((first, last));
        self
    }

    /// Linha inteira acima.
    pub fn header(mut self, header: impl IntoElement) -> Self {
        self.header = Some(header.into_any_element());
        self
    }

    pub fn media(mut self, media: ItemMedia) -> Self {
        self.media = Some(media);
        self
    }

    /// Uma coluna de conteúdo. A primeira ocupa o espaço livre; as seguintes
    /// ficam do tamanho do texto.
    pub fn content(mut self, content: ItemContent) -> Self {
        self.contents.push(content);
        self
    }

    /// Um elemento à direita (8 px entre eles). Um clique nele também conta
    /// como clique na linha (um ícone, um texto).
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.actions.push((action.into_any_element(), false));
        self
    }

    /// Um controle à direita (um [`Button`]): o clique nele não aciona a
    /// linha.
    pub fn action_control(mut self, control: impl IntoElement) -> Self {
        self.actions.push((control.into_any_element(), true));
        self
    }

    /// Linha inteira abaixo.
    pub fn footer(mut self, footer: impl IntoElement) -> Self {
        self.footer = Some(footer.into_any_element());
        self
    }

    /// Abre o endereço ao clicar.
    pub fn href(mut self, href: impl Into<SharedString>) -> Self {
        self.href = Some(href.into());
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    /// Item atual (a conversa aberta): fica com as cores do hover (o
    /// destaque do item de menu).
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// A opção escolhida entre várias, com a borda e o fundo que o coss dá ao
    /// cartão marcado nos exemplos do Radio Group e do Checkbox: `--primary` a 48% e
    /// `--accent` a 50%. O [`Self::selected`] tem a cor do hover, e não se separa de
    /// uma moldura em volta.
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    /// Uma opção de uma lista de escolha: como o [`Self::checked`], e o leitor de tela
    /// ouve um botão de rádio, ou uma caixa de seleção se `many` podem ser
    /// escolhidas.
    pub fn choice(mut self, checked: bool, many: bool) -> Self {
        self.checked = checked;
        self.choice = Some(if many {
            Role::CheckBox
        } else {
            Role::RadioButton
        });
        self
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Elemento no fim da linha do título que depende do estado da linha:
    /// `build` recebe o grupo da linha (o `group/menu-item` do coss,
    /// [`HoverGroup`]) e devolve, por exemplo, um [`crate::Menu`] cujo
    /// gatilho é um [`crate::SidebarMenuAction`] com `show_on_hover(group)`
    /// e com o `on_open_change` ligado a `group.on_open_change()`. O clique
    /// nele não aciona a linha, e com um menu dele aberto a linha fica
    /// destacada (`data-[state=open]:bg-accent`).
    pub fn title_action<E: IntoElement>(
        mut self,
        build: impl FnOnce(&HoverGroup) -> E + 'static,
    ) -> Self {
        self.title_action = Some(Box::new(move |group| build(group).into_any_element()));
        self
    }

    /// O menu do clique direito em qualquer ponto da linha: `menu` recebe o
    /// [`ContextMenu`] vazio, já em volta da linha, e o devolve preenchido.
    /// `id` é o do menu (outro que não o do menu do
    /// [`title_action`](Self::title_action)). O clique direito não aciona a
    /// linha, Enter e Espaço continuam acionando, e com o menu aberto a
    /// linha fica destacada, como com o menu do `title_action`.
    pub fn context_menu(
        mut self,
        id: impl Into<ElementId>,
        menu: impl FnOnce(ContextMenu) -> ContextMenu + 'static,
    ) -> Self {
        self.context_menu = Some((id.into(), Box::new(menu)));
        self
    }
}

fn render_media(media: ItemMedia, size: ItemSize, theme: &Theme) -> AnyElement {
    let base = div().flex().flex_shrink_0().items_center().justify_center();
    match media.kind {
        MediaKind::Element(element) => base.child(element).into_any_element(),
        MediaKind::Icon(icon) => base
            .child(Icon::new(icon).size(16.).color(theme.foreground))
            .into_any_element(),
        MediaKind::Image(source) => {
            let side = size.image();
            base.size(px(side))
                .overflow_hidden()
                .rounded(px(radius::SM))
                // O recorte do GPUI é retangular: o raio vai na própria imagem,
                // como na foto do Avatar.
                .child(
                    img(source)
                        .size_full()
                        .rounded(px(radius::SM))
                        .object_fit(ObjectFit::Cover),
                )
                .into_any_element()
        }
    }
}

/// Uma linha de conteúdo com elementos no fim: o texto ocupa o espaço livre
/// e é cortado antes deles (`gap-2`).
fn content_row(text: AnyElement, end: Vec<AnyElement>) -> AnyElement {
    div()
        .flex()
        .items_center()
        .gap(px(8.))
        .min_w_0()
        .child(div().flex_1().min_w_0().child(text))
        // Os elementos do fim juntos, sem `gap` entre eles: o botão de menu
        // escondido (0 px) não pode deixar espaço sobrando.
        .child(div().flex_none().flex().items_center().children(end))
        .into_any_element()
}

/// `probe`: a chave da medida `item-text` (a coluna de texto de uma linha
/// com mídia, para a regra do texto equilibrado do portão,
/// [`crate::text_balance`]).
fn render_content(
    content: ItemContent,
    first: bool,
    action: Option<AnyElement>,
    probe: Option<String>,
) -> AnyElement {
    let title_end: Vec<AnyElement> = content.title_end.into_iter().chain(action).collect();
    let description_end: Vec<AnyElement> = content.description_end.into_iter().collect();
    div()
        .flex()
        .flex_col()
        .min_w_0()
        .map(|this| {
            if first {
                this.flex_1()
            } else {
                this.flex_none()
            }
        })
        .when(content.end, |this| this.items_end())
        .when_some(probe, |this, key| {
            this.relative().children(crate::probe::here(
                || key,
                "item-text",
                crate::probe::square(),
                None,
            ))
        })
        .when_some(content.title, |this, title| {
            // `line-clamp-1`: o FrameTitle numa linha cortada.
            let title = div()
                .min_w_0()
                .truncate()
                .line_clamp(1)
                .child(FrameTitle::new(title));
            this.child(if title_end.is_empty() {
                title.into_any_element()
            } else {
                content_row(title.into_any_element(), title_end)
            })
        })
        .when_some(content.description, |this, description| {
            // `line-clamp-2`; com elementos no fim, uma linha só (também com
            // quebras de linha no texto).
            let description = FrameDescription::new(description);
            this.child(if description_end.is_empty() {
                div()
                    .line_clamp(2)
                    .text_ellipsis()
                    .child(description)
                    .into_any_element()
            } else {
                content_row(
                    div()
                        .min_w_0()
                        .truncate()
                        .line_clamp(1)
                        .child(description)
                        .into_any_element(),
                    description_end,
                )
            })
        })
        .into_any_element()
}

/// Linha inteira (cabeçalho e rodapé).
fn full_row(element: AnyElement) -> AnyElement {
    div()
        .flex()
        .flex_basis(relative(1.))
        // Um texto comprido quebra na linha em vez de alargá-la para fora.
        .min_w_0()
        .items_center()
        .justify_between()
        .gap(px(8.))
        .child(element)
        .into_any_element()
}

impl RenderOnce for Item {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let (gap, padding_x, padding_y) = self.size.spacing();
        // O grupo da linha (`group/menu-item`): hover, foco e menu aberto.
        let group = HoverGroup::new((self.id.clone(), "group"), window, cx);
        let has_title_action = self.title_action.is_some();
        let context_menu = self.context_menu;
        // Sem a ação nem o menu do clique direito nesta renderização, nenhum
        // menu da linha está aberto (eles podem ter sido tirados com o menu
        // aberto).
        if !has_title_action && context_menu.is_none() {
            group.clear_open();
        }
        let action = self.title_action.map(|build| {
            div()
                .flex_none()
                .flex()
                .items_center()
                // O clique na ação não chega à linha.
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(build(&group))
                .into_any_element()
        });
        let interactive = self.on_click.is_some() || self.href.is_some();
        let (hover_bg, hover_fg) = row_colors(&theme, true, false);
        let hover_bg = hover_bg.unwrap_or(theme.accent);
        // No `outline` o painel é opaco: o destaque vai por cima do fundo dele,
        // em vez de deixar o painel translúcido.
        let hover_bg = if self.variant == ItemVariant::Outline {
            crate::theme::over(hover_bg, theme.background)
        } else {
            hover_bg
        };
        // Anel de foco; no `outline`, com a sombra do painel por baixo (o
        // `box-shadow` do CSS soma o anel e a `shadow-xs`).
        let focus_shadows = if self.variant == ItemVariant::Outline {
            crate::frame::panel_focus_ring(&theme)
        } else {
            crate::style::focus_ring(&theme)
        };

        let flush = self.flush;
        let focus_shadows = match flush {
            Some(_) => crate::style::ring_2_inset(theme.ring),
            None => focus_shadows,
        };

        let mut children: Vec<AnyElement> = Vec::new();
        if let Some(header) = self.header {
            children.push(full_row(header));
        }
        let has_media = self.media.is_some();
        if let Some(media) = self.media {
            children.push(render_media(media, self.size, &theme));
        }
        let mut action = action;
        for (index, content) in self.contents.into_iter().enumerate() {
            let probe = (has_media && index == 0 && crate::probe::enabled())
                .then(|| crate::probe::key(&self.id, "item-text"));
            children.push(render_content(content, index == 0, action.take(), probe));
        }
        if !self.actions.is_empty() {
            children.push(
                div()
                    .flex()
                    .flex_shrink_0()
                    .items_center()
                    .gap(px(8.))
                    .children(self.actions.into_iter().map(|(action, control)| {
                        if control {
                            // O clique no controle não chega à linha.
                            div()
                                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                                .child(action)
                                .into_any_element()
                        } else {
                            action
                        }
                    }))
                    .into_any_element(),
            );
        }
        if let Some(footer) = self.footer {
            children.push(full_row(footer));
        }

        let variant = self.variant;
        // Com o menu da linha aberto, a linha fica destacada como no hover.
        let selected = self.selected || group.open();
        let checked = self.checked;
        let checked_bg = crate::theme::over(with_alpha(theme.accent, 0.5), theme.background);
        let href = self.href;
        let on_click = self.on_click;
        let row = crate::kit::base::Button::new(self.id)
            .track_focus(&group.focus_handle())
            // Só com ação no título a linha acompanha o hover (sem ela, não há
            // o que mostrar e redesenhar seria desperdício).
            .when(has_title_action, |this| this.on_hover(group.on_hover()))
            .role(if let Some(choice) = self.choice {
                choice
            } else if href.is_some() {
                Role::Link
            } else if interactive {
                Role::Button
            } else {
                Role::ListItem
            })
            .when(!interactive, |this| this.tab_stop(false))
            .when_some(self.accessibility_label, |this, label| {
                this.accessibility_label(label)
            })
            .map(|this| {
                if self.choice.is_some() {
                    this.aria_toggled(checked.into())
                } else if self.selected || checked {
                    this.aria_selected(true)
                } else {
                    this
                }
            })
            .map(|this| match variant {
                ItemVariant::Outline => panel_surface(this, &theme, PANEL_RADIUS),
                ItemVariant::Muted => this
                    .rounded(px(PANEL_RADIUS))
                    .border_1()
                    .border_color(transparent_black())
                    .bg(frame_background(&theme)),
                ItemVariant::Default => this
                    .rounded(px(PANEL_RADIUS))
                    .border_1()
                    .border_color(transparent_black()),
            })
            .when_some(flush, |this, (first, last)| {
                // O raio do painel, menos a borda dele.
                let round = |on: bool| px(if on { PANEL_RADIUS - 1. } else { 0. });
                this.rounded_t(round(first)).rounded_b(round(last))
            })
            .when(checked, |this| {
                this.bg(checked_bg)
                    .border_color(with_alpha(theme.primary, 0.48))
            })
            .when(selected, |this| this.bg(hover_bg).text_color(hover_fg))
            .flex()
            .flex_wrap()
            .w_full()
            .items_center()
            // O Button base centraliza e usa `line-height: 1`; o Item é uma
            // linha comum (`justify-start`, linha de 20 px do `text-sm`).
            .justify_start()
            .line_height(px(20.))
            .gap(px(gap))
            .px(px(padding_x))
            .py(px(padding_y))
            .text_size(px(14.))
            .when(!selected, |this| this.text_color(theme.foreground))
            .children(children)
            // A borda transparente ocupa 1 px que o GPUI não pinta: a cena da
            // lei do design a conhece por aqui (só no laço sem janela).
            .when(!matches!(variant, ItemVariant::Outline), |this| {
                this.children(crate::probe::layout_box([1.; 4]))
            })
            .when(interactive, |this| {
                crate::style::focus_visible_shadows(this, focus_shadows)
                    .cursor_pointer()
                    .hover(move |s| s.bg(hover_bg).text_color(hover_fg))
                    .on_click(move |event, window, cx| {
                        if let Some(href) = &href {
                            cx.open_url(href);
                        }
                        if let Some(on_click) = &on_click {
                            on_click(event, window, cx);
                        }
                    })
            });
        let Some((id, build)) = context_menu else {
            return row.into_any_element();
        };
        // A caixa em volta tem a largura da linha (`w_full`), também num pai
        // em que o bloco do gatilho encolheria até o conteúdo.
        div()
            .w_full()
            .child(build(
                ContextMenu::new(id, row).on_open_change(group.on_open_change()),
            ))
            .into_any_element()
    }
}

/// ItemGroup: itens empilhados (`role="list"`), com 16 px entre eles
/// (`gap-4` da referência).
#[derive(IntoElement)]
pub struct ItemGroup {
    id: ElementId,
    gap: f32,
    children: Vec<AnyElement>,
}

impl ItemGroup {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            gap: 16.,
            children: Vec::new(),
        }
    }

    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    pub fn item(mut self, item: Item) -> Self {
        self.children.push(item.into_any_element());
        self
    }

    /// Um [`Separator`] horizontal, com 8 px em cima e embaixo.
    pub fn separator(mut self) -> Self {
        self.children.push(
            div()
                .my(px(8.))
                .child(Separator::horizontal())
                .into_any_element(),
        );
        self
    }
}

impl RenderOnce for ItemGroup {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .id(self.id)
            .role(Role::List)
            .flex()
            .flex_col()
            .w_full()
            .gap(px(self.gap))
            .children(self.children)
    }
}

/// O menu do clique direito, sem janela.
#[cfg(all(test, feature = "headless"))]
mod tests {
    use std::cell::Cell;
    use std::rc::Rc;

    use super::{Item, ItemContent};
    use crate::kit::{
        Context, IntoElement, KeyDownEvent, KeyUpEvent, Keystroke, Modifiers, MouseButton, Render,
        Window, point, px,
    };
    use crate::menu::MenuItem;

    /// Uma linha com clique e menu: quantos cliques recebeu e se o menu está
    /// aberto.
    #[derive(Clone, Default)]
    struct Row {
        clicks: Rc<Cell<usize>>,
        open: Rc<Cell<bool>>,
    }

    impl Render for Row {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let clicks = self.clicks.clone();
            let open = self.open.clone();
            Item::new("row")
                .content(ItemContent::new().title("Ana Souza"))
                .on_click(move |_, _, _| clicks.set(clicks.get() + 1))
                .context_menu("row-menu", move |menu| {
                    menu.on_open_change(move |now, _, _| open.set(now))
                        .item(MenuItem::new("Archive"))
                })
        }
    }

    fn press(cx: &mut gpui::VisualTestContext, key: &'static str) {
        let keystroke = Keystroke::parse(key).expect("tecla");
        cx.simulate_event(KeyDownEvent {
            keystroke: keystroke.clone(),
            is_held: false,
            prefer_character_input: false,
        });
        cx.simulate_event(KeyUpEvent { keystroke });
        cx.update(|window, cx| window.draw(cx).clear(cx));
    }

    /// O clique direito só abre o menu; Esc fecha e devolve o foco à linha, em
    /// que Enter aciona (e não reabre o menu); o clique esquerdo aciona.
    #[gpui::test]
    fn right_click_opens_the_menu_without_activating_the_row(cx: &mut gpui::TestAppContext) {
        cx.update(crate::init);
        let row = Row::default();
        let (_, cx) = cx.add_window_view({
            let row = row.clone();
            move |_, _| row
        });
        cx.update(|window, cx| window.draw(cx).clear(cx));
        let at = point(px(60.), px(20.));

        cx.simulate_mouse_down(at, MouseButton::Right, Modifiers::default());
        cx.simulate_mouse_up(at, MouseButton::Right, Modifiers::default());
        cx.update(|window, cx| window.draw(cx).clear(cx));
        assert!(row.open.get(), "o clique direito não abriu o menu");
        assert_eq!(row.clicks.get(), 0, "o clique direito acionou a linha");

        press(cx, "escape");
        assert!(!row.open.get(), "Esc não fechou o menu");

        press(cx, "enter");
        assert_eq!(row.clicks.get(), 1, "Enter não acionou a linha");
        assert!(!row.open.get(), "Enter abriu o menu");

        cx.simulate_click(at, Modifiers::default());
        assert_eq!(row.clicks.get(), 2, "o clique não acionou a linha");
        assert!(!row.open.get());
    }
}
