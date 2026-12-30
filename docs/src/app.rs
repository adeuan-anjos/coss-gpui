//! Janela da documentação: cabeçalho, navegação à esquerda, página no meio e
//! "On This Page" à direita — o layout de coss.com/ui/docs em tela larga.

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::rc::Rc;
use std::sync::{LazyLock, Mutex};
use std::time::Duration;

use coss_gpui::kit::{
    AnyElement, AppContext as _, Context, Div, ElementId, Entity, FontWeight, HighlightStyle,
    InteractiveElement, IntoElement, ParentElement, Render, ScrollHandle, SharedString, Stateful,
    StatefulInteractiveElement, Styled, StyledText, Subscription, Window, canvas, div,
    prelude::FluentBuilder as _, px, relative,
};
use coss_gpui::theme::radius;
use coss_gpui::{
    ActiveTheme, Badge, BadgeSize, BadgeVariant, Button, ButtonSize, ButtonVariant, IconName,
    Input, InputGroup, InputGroupAddon, InputSize, InputState, Theme,
};

use crate::page::{Block, NAV, News, PageId, Preview, TocEntry, matches, toc};

/// Medidas do layout da documentação do coss.
mod layout {
    /// `--header-height`
    pub const HEADER: f32 = 56.;
    /// `lg:[--sidebar-width:240px]`
    pub const SIDEBAR: f32 = 240.;
    /// `w-72`
    pub const TOC: f32 = 288.;
    /// `max-w-3xl`
    pub const CONTENT_MAX: f32 = 768.;
    /// `lg:p-8` do CardPanel e `lg:mt-8 lg:mb-8` do cartão.
    pub const CARD_PADDING: f32 = 32.;
    pub const CARD_MARGIN_Y: f32 = 32.;
    /// `lg:mr-4`
    pub const CARD_MARGIN_RIGHT: f32 = 16.;
    pub const CARD_RADIUS: f32 = 16.;
    /// `h-[450px]` da área de preview.
    pub const PREVIEW_HEIGHT: f32 = 450.;
    /// A folga em volta da tela para um bloco contar como à vista (a foto de
    /// um exemplo leva 96 px de margem).
    pub const NEAR: f32 = 160.;
    /// `--top-spacing` (`--spacing(4)`).
    pub const TOP_SPACING: f32 = 16.;
}

const MONO: &str = "Cascadia Mono";

/// Filhos do contêiner de rolagem antes do primeiro bloco: espaço e topo do cartão.
const LEADING_ROWS: usize = 2;

pub struct DocsApp {
    page: PageId,
    dark: bool,
    /// A busca da barra lateral.
    query: Entity<InputState>,
    _query: Subscription,
    scroll: ScrollHandle,
    /// Previews mostrando a aba "Code".
    code_tabs: HashSet<&'static str>,
    /// Estado do exemplo "Loading (Built-in Prop)".
    pub submitting: bool,
    follow_system: bool,
    /// `COSS_DOCS_PLACE`: o trecho (id medido) que tem de ficar no y da janela
    /// em que o site o mede, e quantas vezes a rolagem já foi corrigida.
    place: Option<(String, f32, u8)>,
    /// O x do site para o trecho de `COSS_DOCS_PLACE` (5º campo, só o
    /// `inkdiff.mjs` grava) e o deslocamento já aplicado ao bloco sozinho: um
    /// popup preso à janela (Dialog, Drawer) abre no mesmo x da janela nos
    /// dois lados, e o exemplo tem de estar no mesmo x também (a coluna da
    /// documentação punha o gatilho do Dialog 8 px à esquerda do site).
    place_x: Option<f32>,
    shift_x: f32,
    /// Com `COSS_DOCS_PLACE`, o bloco do exemplo do `reset`: o resto da
    /// página (cabeçalho, navegação, sumário, outros blocos) ocupa o mesmo
    /// lugar sem pintar. O site só mede o exemplo; o que a documentação pinta
    /// na margem dele (o título de outro bloco, a navegação) virava sobra
    /// (pendência (f) das ferramentas, 01/12/2026).
    alone: Option<usize>,
    /// O bloco do exemplo do `reset`, também quando ele deixa de ficar sozinho.
    target: Option<usize>,
    /// Com `alone`, o topo e a altura de cada bloco no último quadro montado
    /// inteiro, as alturas do anterior e as que valem ([`Self::hidden_blocks`]).
    tops: Rc<RefCell<BTreeMap<usize, (f32, f32)>>>,
    last_heights: BTreeMap<usize, f32>,
    hidden: Option<Heights>,
    _appearance: Subscription,
}

/// A altura de cada bloco de uma página, para não montar de novo os que a
/// comparação esconde: página, tema e largura da janela. Vale para o processo
/// inteiro (um binário tem uma só versão da página).
type HeightsKey = (&'static str, bool, u32);
type Heights = Rc<BTreeMap<usize, f32>>;
static HEIGHTS: LazyLock<Mutex<HashMap<HeightsKey, BTreeMap<usize, f32>>>> =
    LazyLock::new(Mutex::default);

/// `COSS_DOCS_HEIGHTS`: pasta em que os processos de uma mesma comparação
/// dividem [`HEIGHTS`] (`pixel-batch.mjs` e `numbers.mjs` a criam vazia a cada
/// rodada: uma medida nunca sobrevive à versão da página).
fn heights_file(key: &HeightsKey) -> Option<std::path::PathBuf> {
    let dir = std::env::var_os("COSS_DOCS_HEIGHTS")?;
    let (page, dark, width) = key;
    Some(std::path::Path::new(&dir).join(format!("{page}-{dark}-{width}.txt")))
}

fn read_heights(key: &HeightsKey, blocks: usize) -> Option<BTreeMap<usize, f32>> {
    let text = std::fs::read_to_string(heights_file(key)?).ok()?;
    let heights: Option<BTreeMap<_, _>> = text
        .split_whitespace()
        .enumerate()
        .map(|(ix, bits)| Some((ix, f32::from_bits(bits.parse().ok()?))))
        .collect();
    heights.filter(|heights| heights.len() == blocks)
}

/// Escreve à parte e troca o nome: outro processo nunca lê pela metade.
fn write_heights(key: &HeightsKey, heights: &BTreeMap<usize, f32>) {
    let Some(file) = heights_file(key) else {
        return;
    };
    let text: Vec<String> = heights.values().map(|h| h.to_bits().to_string()).collect();
    let part = file.with_extension(format!("{}.tmp", std::process::id()));
    if std::fs::write(&part, text.join(" ")).is_ok() {
        std::fs::rename(&part, &file).ok();
    }
}

/// `COSS_DOCS_PLACE`: arquivo da comparação numérica (`numbers.mjs`) com uma
/// linha por exemplo: página, exemplo do `reset`, trecho medido e o y dele na
/// janela do site (o extrator centra o trecho na tela, limitado pelas pontas
/// da página). Sem isso o `reset` põe o exemplo no topo e os popups abrem com
/// outro espaço até a borda (pendência (a) das ferramentas, 01/12/2026).
fn place_of(page: &str, reveal: &str) -> Option<(String, f32, Option<f32>)> {
    let file = coss_gpui::script::var("COSS_DOCS_PLACE")?;
    let text = std::fs::read_to_string(file).ok()?;
    text.lines().find_map(|line| {
        let f: Vec<&str> = line.split('\t').collect();
        ((f.len() == 4 || f.len() == 5) && f[0].eq_ignore_ascii_case(page) && f[1] == reveal)
            .then(|| {
                let x = f.get(4).and_then(|x| x.trim().parse().ok());
                f[3].trim().parse().ok().map(|y| (f[2].to_string(), y, x))
            })
            .flatten()
    })
}

impl DocsApp {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        // A página nova mede os blocos de novo (o `reset` da comparação não
        // pode herdar a altura de uma mensagem longa aberta).
        crate::pages::chat_demo::reset_tile_heights();
        Theme::apply(window.appearance(), cx);
        let appearance = cx.observe_window_appearance(window, |this, window, cx| {
            if this.follow_system {
                Theme::apply(window.appearance(), cx);
                this.dark = cx.theme().is_dark;
                cx.notify();
            }
        });
        let query = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Search")
                .clean_on_escape()
        });
        let on_query = cx.subscribe_in(&query, window, |this, query, event, _, cx| match event {
            coss_gpui::kit::base::input::InputEvent::Change => cx.notify(),
            // Enter abre a primeira.
            coss_gpui::kit::base::input::InputEvent::PressEnter { .. } => {
                let text = query.read(cx).value();
                let first = NAV
                    .iter()
                    .flat_map(|group| group.pages)
                    .find(|page| matches(page.name(), &text));
                if let Some(page) = first.filter(|_| !text.trim().is_empty()) {
                    this.open(*page, cx);
                }
            }
            _ => {}
        });
        let mut app = Self {
            query,
            _query: on_query,
            page: PageId::Button,
            dark: cx.theme().is_dark,
            scroll: ScrollHandle::new(),
            code_tabs: HashSet::new(),
            submitting: false,
            follow_system: true,
            place: None,
            place_x: None,
            shift_x: 0.,
            alone: None,
            target: None,
            tops: Rc::default(),
            last_heights: BTreeMap::new(),
            hidden: None,
            _appearance: appearance,
        };
        app.apply_dev_env(cx);
        if std::env::var("COSS_DOCS_MEASURE").is_ok() {
            measure_text(window);
        }
        app
    }

    /// Estado inicial para conferência visual, sem interação:
    /// `COSS_DOCS_PAGE` (nome da página), `COSS_DOCS_ANCHOR` (título do
    /// "On This Page"; o último, se repetido) e `COSS_DOCS_THEME` (`light` ou `dark`).
    fn apply_dev_env(&mut self, cx: &mut Context<Self>) {
        if let Some(name) = coss_gpui::script::var("COSS_DOCS_PAGE")
            && let Some(page) = NAV
                .iter()
                .flat_map(|group| group.pages.iter().copied())
                .find(|page| page.name().eq_ignore_ascii_case(&name))
        {
            self.page = page;
        }
        if let Some(theme) = coss_gpui::script::var("COSS_DOCS_THEME") {
            self.follow_system = false;
            self.dark = theme.eq_ignore_ascii_case("dark");
            Theme::set_dark(self.dark, cx);
        }
        if let Some(anchor) = coss_gpui::script::var("COSS_DOCS_ANCHOR")
            && let Some(entry) = toc(self.page.blocks())
                .into_iter()
                .rev()
                .find(|entry| entry.title.eq_ignore_ascii_case(&anchor))
        {
            self.scroll
                .scroll_to_top_of_item(entry.block + LEADING_ROWS);
        }
        // `COSS_DOCS_REVEAL` (ou o passo `reset ID` do roteiro): id de um
        // exemplo, que fica no topo da coluna (a comparação de pixels recorta
        // um exemplo por vez).
        if let Some(id) = crate::script::reveal()
            && let Some(ix) = self.page.blocks().iter().position(
                |block| matches!(block, Block::Preview(p) | Block::Showcase(p) if p.id == id),
            )
        {
            self.scroll.scroll_to_top_of_item(ix + LEADING_ROWS);
            let found = place_of(self.page.name(), &id);
            self.place_x = found.as_ref().and_then(|(_, _, x)| *x);
            self.shift_x = 0.;
            self.place = found.map(|(region, y, _)| (region, y, 0));
            self.alone = self.place.is_some().then_some(ix);
            self.target = self.alone;
        }
    }

    /// Rola até o trecho de `COSS_DOCS_PLACE` ficar no y do site (pela caixa
    /// medida no quadro anterior; algumas correções, porque a rolagem ao topo
    /// do exemplo só vale no quadro seguinte).
    fn follow_place(&mut self, cx: &mut Context<Self>) {
        let Some((region, y, tries)) = self.place.clone() else {
            return;
        };
        if tries >= 8 {
            self.place = None;
            return;
        }
        let Some(bounds) = coss_gpui::script::bounds_of(&region) else {
            self.place = Some((region, y, tries + 1));
            cx.notify();
            return;
        };
        let delta = f32::from(bounds.origin.y) - y;
        let offset = self.scroll.offset();
        let max = f32::from(self.scroll.max_offset().y);
        let wanted = (f32::from(offset.y) - delta).clamp(-max, 0.);
        // Só a diferença de coluna (o Dialog estava 8 px à esquerda), em
        // pixels inteiros: meio pixel de arredondamento do site não move o
        // exemplo, e um trecho numa grade (os blocos do Chat, centenas de px
        // à direita no site) não se move: sairia da coluna e seria cortado.
        let dx = self
            .place_x
            .map_or(0., |x| (x - f32::from(bounds.origin.x)).round());
        if dx.abs() > 32. {
            // Outra coluna (um bloco de grade): o trecho fica como sem o
            // `COSS_DOCS_PLACE` (no topo, com a página), como antes.
            self.place = None;
            self.alone = None;
            self.place_x = None;
            cx.notify();
            return;
        }
        let move_x = self.alone.is_some() && dx.abs() >= 1.;
        if (wanted - f32::from(offset.y)).abs() < 0.25 && !move_x {
            self.place = None;
            return;
        }
        if move_x {
            self.shift_x += dx;
        }
        self.scroll
            .set_offset(coss_gpui::kit::point(offset.x, px(wanted)));
        self.place = Some((region, y, tries + 1));
        cx.notify();
    }

    /// A altura de cada bloco da página com um exemplo sozinho (`alone`),
    /// quando já é conhecida: os escondidos viram um espaço do mesmo tamanho,
    /// sem serem montados. A comparação desenha milhares de quadros de um
    /// exemplo só, e montar a página do Chat inteira em cada um levava mais da
    /// metade do tempo dela.
    ///
    /// A primeira janela de cada página monta tudo até as alturas se repetirem
    /// em dois quadros, e só então põe o exemplo no lugar. Até lá nenhuma caixa
    /// é registrada (`hold_bounds`): quem espera o exemplo parar não o fotografa
    /// antes da hora.
    fn hidden_blocks(&mut self, blocks: usize, window: &Window) -> Option<Heights> {
        let target = self.target?;
        if self.hidden.is_some() {
            return self.hidden.clone();
        }
        let key = (
            self.page.name(),
            self.dark,
            f32::from(window.viewport_size().width).to_bits(),
        );
        let mut known = HEIGHTS.lock().unwrap();
        if !known.contains_key(&key)
            && let Some(heights) = read_heights(&key, blocks)
        {
            known.insert(key, heights);
        }
        if let Some(heights) = known.get(&key) {
            self.hidden = Some(Rc::new(heights.clone()));
            return self.hidden.clone();
        }
        // De um topo ao seguinte, não a altura medida: o GPUI arredonda cada
        // caixa ao pixel, e a soma das alturas erraria o lugar do exemplo.
        let tops = std::mem::take(&mut *self.tops.borrow_mut());
        let heights: BTreeMap<usize, f32> = tops
            .iter()
            .map(|(ix, (top, height))| {
                let next = tops.get(&(ix + 1)).map(|(next, _)| next - top);
                (*ix, next.unwrap_or(*height))
            })
            .collect();
        if heights.len() != blocks || heights != self.last_heights {
            self.last_heights = heights;
            return None;
        }
        write_heights(&key, &heights);
        known.insert(key, heights.clone());
        self.hidden = Some(Rc::new(heights));
        self.scroll.scroll_to_top_of_item(target + LEADING_ROWS);
        self.hidden.clone()
    }

    /// Clique do exemplo de carregamento: carrega por 1 segundo.
    pub fn submit(&mut self, cx: &mut Context<Self>) {
        self.submitting = true;
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_secs(1)).await;
            this.update(cx, |this, cx| {
                this.submitting = false;
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn open(&mut self, page: PageId, cx: &mut Context<Self>) {
        if self.page != page {
            self.page = page;
            self.scroll.scroll_to_item(0);
            cx.notify();
        }
    }

    fn toggle_theme(&mut self, cx: &mut Context<Self>) {
        self.follow_system = false;
        self.dark = !self.dark;
        Theme::set_dark(self.dark, cx);
        cx.notify();
    }

    /// Sumário ativo: o último título que já passou pelo topo da área visível;
    /// no fim da página, o último título.
    fn active_toc(&self, entries: &[TocEntry]) -> Option<usize> {
        let max = self.scroll.max_offset().y;
        if max > px(0.) && -self.scroll.offset().y >= max - px(1.) {
            return entries.len().checked_sub(1);
        }
        let top = self.scroll.logical_scroll_top().0;
        let first_visible_block = top.saturating_sub(LEADING_ROWS);
        entries
            .iter()
            .rposition(|entry| entry.block <= first_visible_block)
            .or((!entries.is_empty()).then_some(0))
    }
}

/// `COSS_DOCS_MEASURE`: imprime a largura que o GPUI calcula para os textos dos
/// exemplos do Button, ao lado da largura medida no Chrome (caixa de texto do
/// `tools/parity/chrome-probe.js`, Cal Sans 500, tema escuro, DPR 2).
fn measure_text(window: &mut Window) {
    use coss_gpui::kit::{FontWeight, TextRun, black, font};
    const CHROME: [(&str, f32, f32); 8] = [
        ("Button", 14., 46.11),
        ("Outline", 14., 50.07),
        ("Secondary", 14., 72.26),
        ("Delete", 14., 44.20),
        ("Ghost", 14., 40.29),
        ("Link", 14., 27.45),
        ("Button", 12., 39.85),
        ("Button", 16., 51.92),
    ];
    for (text, size, chrome) in CHROME {
        let run = TextRun {
            len: text.len(),
            font: coss_gpui::kit::Font {
                weight: FontWeight::MEDIUM,
                variations: coss_gpui::font_variations(),
                ..font(coss_gpui::FONT_SANS)
            },
            color: black(),
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let width = f32::from(
            window
                .text_system()
                .shape_line(text.into(), px(size), &[run], None)
                .width,
        );
        eprintln!(
            "measure {text:?} {size}px: GPUI {width:.3} | Chrome {chrome:.2} | diferença {:+.3}",
            width - chrome
        );
    }
    // Pesos diferentes na mesma linha (menções, código inline): cada trecho
    // tem de medir o mesmo que medido sozinho.
    let run = |len: usize, weight: FontWeight| TextRun {
        len,
        font: coss_gpui::kit::Font {
            weight,
            variations: coss_gpui::font_variations(),
            ..font(coss_gpui::FONT_SANS)
        },
        color: black(),
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    let width = |text: &str, runs: &[TextRun]| {
        f32::from(
            window
                .text_system()
                .shape_line(text.to_string().into(), px(14.), runs, None)
                .width,
        )
    };
    let regular = width("mmmm", &[run(4, FontWeight::NORMAL)]);
    let medium = width("mmmm", &[run(4, FontWeight::MEDIUM)]);
    let mixed = width(
        "mmmmmmmm",
        &[run(4, FontWeight::NORMAL), run(4, FontWeight::MEDIUM)],
    );
    eprintln!(
        "measure pesos: 400 {regular:.3} | 500 {medium:.3} | 400+500 {mixed:.3} (esperado {:.3})",
        regular + medium
    );
}

// ---------------------------------------------------------------- cabeçalho

fn header(app: &DocsApp, theme: &Theme, cx: &mut Context<DocsApp>) -> Div {
    div()
        .h(px(layout::HEADER))
        .w_full()
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_between()
        .px(px(24.))
        .child(
            div()
                .flex()
                .items_baseline()
                .gap(px(4.))
                .child(
                    div()
                        .text_size(px(16.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child("coss-gpui"),
                )
                .child(
                    div()
                        .text_size(px(16.))
                        .text_color(theme.muted_foreground)
                        .child("docs"),
                ),
        )
        .child(
            Button::new("theme-toggle")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::IconSm)
                .icon(if app.dark {
                    IconName::Sun
                } else {
                    IconName::Moon
                })
                .accessibility_label("Toggle theme")
                .on_click(cx.listener(|this, _, _, cx| this.toggle_theme(cx))),
        )
}

// ---------------------------------------------------------------- navegação

/// A marca do que é novo: um ponto, para a pessoa achar de relance.
fn dot(theme: &Theme) -> Div {
    div()
        .flex_shrink_0()
        .size(px(6.))
        .rounded_full()
        .bg(theme.info)
}

fn new_badge(id: impl Into<ElementId>) -> Badge {
    Badge::new(id)
        .variant(BadgeVariant::Info)
        .size(BadgeSize::Sm)
        .label("New")
}

/// A busca, parada no alto, e a lista das páginas que ela deixa.
fn sidebar(app: &DocsApp, theme: &Theme, cx: &mut Context<DocsApp>) -> Div {
    let search = InputGroup::new("docs-search")
        .input(
            Input::new(&app.query)
                .size(InputSize::Sm)
                .accessibility_label("Search the pages"),
        )
        .addon(InputGroupAddon::new().icon(IconName::Search));
    div()
        .w(px(layout::SIDEBAR))
        .h_full()
        .flex_shrink_0()
        .flex()
        .flex_col()
        .child(
            div()
                .flex_shrink_0()
                .px(px(16.))
                .pt(px(layout::TOP_SPACING))
                .pb(px(8.))
                .child(search),
        )
        .child(page_list(app, theme, cx))
}

fn page_list(app: &DocsApp, theme: &Theme, cx: &mut Context<DocsApp>) -> Stateful<Div> {
    let query = app.query.read(cx).value();
    let groups: Vec<(&str, Vec<PageId>)> = NAV
        .iter()
        .map(|group| {
            let pages = group.pages.iter().copied();
            let found = pages.filter(|page| matches(page.name(), &query));
            (group.name, found.collect())
        })
        .filter(|(_, pages): &(_, Vec<_>)| !pages.is_empty())
        .collect();
    div()
        .id("docs-sidebar")
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .smooth_wheel_scroll()
        .px(px(16.))
        .pb(px(8.))
        .when(groups.is_empty(), |this| {
            this.child(
                div()
                    .py(px(8.))
                    .text_size(px(14.))
                    .text_color(theme.muted_foreground)
                    .child("No pages found."),
            )
        })
        .children(groups.into_iter().map(|(name, pages)| {
            div()
                .flex()
                .flex_col()
                .gap(px(4.))
                .py(px(8.))
                .child(
                    // SidebarGroupLabel: `h-7 px-0 text-xs font-medium`.
                    div()
                        .h(px(28.))
                        .flex()
                        .items_center()
                        .text_size(px(12.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(theme.sidebar_accent_foreground)
                        .child(name),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(2.))
                        .children(pages.into_iter().map(|page| {
                            let active = page == app.page;
                            // SidebarMenuButton: `h-8 p-2 ps-3.5 rounded-lg text-sm`.
                            div()
                                .id(SharedString::from(format!("nav-{}", page.name())))
                                .h(px(32.))
                                .flex()
                                .items_center()
                                .gap(px(8.))
                                .pl(px(14.))
                                .pr(px(8.))
                                .rounded(px(radius::LG))
                                .text_size(px(14.))
                                .cursor_pointer()
                                .text_color(if active {
                                    theme.sidebar_accent_foreground
                                } else {
                                    theme.sidebar_foreground
                                })
                                .when(active, |this| {
                                    this.bg(theme.sidebar_accent)
                                        .font_weight(FontWeight::MEDIUM)
                                })
                                .hover(|style| style.text_color(theme.sidebar_accent_foreground))
                                .on_click(cx.listener(move |this, _, _, cx| this.open(page, cx)))
                                .child(page.name())
                                .children(page.news().map(|_| dot(theme)))
                                .when(page.news() == Some(News::PAGE), |this| {
                                    this.child(div().flex_1())
                                        .child(new_badge(("nav-new", page as usize)))
                                })
                        })),
                )
        }))
}

// ---------------------------------------------------------------- sumário

fn table_of_contents(
    app: &DocsApp,
    entries: &[TocEntry],
    theme: &Theme,
    cx: &mut Context<DocsApp>,
) -> Stateful<Div> {
    let active = app.active_toc(entries);
    div()
        .id("docs-toc")
        .w(px(layout::TOC))
        .h_full()
        .flex_shrink_0()
        .overflow_y_scroll()
        .smooth_wheel_scroll()
        .child(div().h(px(layout::TOP_SPACING)))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(4.))
                .py(px(8.))
                .pl(px(24.))
                .pr(px(16.))
                .child(
                    div()
                        .h(px(28.))
                        .flex()
                        .items_center()
                        .text_size(px(12.))
                        .font_weight(FontWeight::MEDIUM)
                        .child("On This Page"),
                )
                .when(!entries.is_empty(), |this| {
                    this.child(
                        // `ms-3.5` e a linha `before:w-px before:bg-border` a −13 px.
                        div()
                            .ml(px(14.))
                            .relative()
                            .flex()
                            .flex_col()
                            .gap(px(2.))
                            .child(
                                div()
                                    .absolute()
                                    .top_0()
                                    .bottom_0()
                                    .left(px(-13.))
                                    .w(px(1.))
                                    .bg(theme.border),
                            )
                            .children(entries.iter().enumerate().map(|(ix, entry)| {
                                let is_active = active == Some(ix);
                                let target = entry.block + LEADING_ROWS;
                                div()
                                    .id(SharedString::from(format!("toc-{ix}")))
                                    .relative()
                                    .py(px(4.))
                                    .when(entry.depth == 3, |this| this.pl(px(14.)))
                                    .text_size(px(13.))
                                    .line_height(px(18.))
                                    .cursor_pointer()
                                    .text_color(if is_active {
                                        theme.foreground
                                    } else {
                                        theme.sidebar_foreground
                                    })
                                    .hover(|style| style.text_color(theme.foreground))
                                    .when(is_active, |this| {
                                        this.child(
                                            div()
                                                .absolute()
                                                .top(px(1.))
                                                .bottom(px(1.))
                                                .left(px(-13.))
                                                .w(px(2.))
                                                .rounded_full()
                                                .bg(theme.primary),
                                        )
                                    })
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.scroll.scroll_to_top_of_item(target);
                                        cx.notify();
                                    }))
                                    .flex()
                                    .items_center()
                                    .gap(px(8.))
                                    .child(entry.title)
                                    .when(app.page.section_is_new(entry.title), |this| {
                                        this.child(dot(theme))
                                    })
                            })),
                    )
                }),
        )
}

// ---------------------------------------------------------------- blocos

/// Texto com trechos entre crases destacados como código.
fn rich_text(text: &'static str, theme: &Theme) -> StyledText {
    let mut plain = String::with_capacity(text.len());
    let mut highlights = Vec::new();
    for (ix, piece) in text.split('`').enumerate() {
        let start = plain.len();
        plain.push_str(piece);
        if ix % 2 == 1 && !piece.is_empty() {
            highlights.push((
                start..plain.len(),
                HighlightStyle {
                    background_color: Some(theme.muted),
                    font_weight: Some(FontWeight::MEDIUM),
                    ..Default::default()
                },
            ));
        }
    }
    StyledText::new(plain).with_highlights(highlights)
}

fn code_block(code: &'static str, theme: &Theme) -> Div {
    div()
        .w_full()
        .rounded(px(radius::XL))
        .border_1()
        .border_color(theme.border)
        .bg(theme.code)
        .p(px(16.))
        .font_family(MONO)
        .text_size(px(13.))
        .line_height(px(20.))
        .child(code)
}

fn table(
    head: &'static [&'static str],
    rows: &'static [&'static [&'static str]],
    theme: &Theme,
) -> Div {
    let row = |cells: &'static [&'static str], header: bool| {
        div()
            .flex()
            .w_full()
            .when(!header, |this| this.border_t_1().border_color(theme.border))
            .children(cells.iter().enumerate().map(move |(ix, cell)| {
                // A última coluna (a descrição) fica com o resto; as outras,
                // 20% (35% numa tabela de duas colunas).
                let last = ix + 1 == cells.len();
                div()
                    .when(last, |this| this.flex_1())
                    .when(!last, |this| {
                        this.w(relative(if cells.len() == 2 { 0.35 } else { 0.2 }))
                            .flex_shrink_0()
                    })
                    .min_w_0()
                    .px(px(12.))
                    .py(px(8.))
                    .text_size(px(13.))
                    .line_height(px(18.))
                    .when(header, |this| this.font_weight(FontWeight::MEDIUM))
                    .when(!header && !last, |this| {
                        this.font_family(MONO).text_size(px(12.))
                    })
                    .child(*cell)
            }))
    };
    div()
        .w_full()
        .rounded(px(radius::XL))
        .border_1()
        .border_color(theme.border)
        .overflow_hidden()
        .child(row(head, true).bg(theme.muted))
        .children(rows.iter().map(|cells| row(cells, false)))
}

fn preview(
    app: &DocsApp,
    preview: Preview,
    tall: bool,
    theme: &Theme,
    window: &mut Window,
    cx: &mut Context<DocsApp>,
) -> Div {
    let showing_code = app.code_tabs.contains(preview.id);
    let id = preview.id;
    let tab = |label: &'static str, code: bool, cx: &mut Context<DocsApp>| {
        let selected = showing_code == code;
        div()
            .id(SharedString::from(format!("{id}-{label}")))
            .h(px(32.))
            .px(px(9.))
            .flex()
            .items_center()
            .rounded(px(radius::LG))
            .text_size(px(14.))
            .font_weight(FontWeight::MEDIUM)
            .cursor_pointer()
            .text_color(if selected {
                theme.foreground
            } else {
                theme.muted_foreground
            })
            .when(selected, |this| this.bg(theme.accent))
            .on_click(cx.listener(move |this, _, _, cx| {
                if code {
                    this.code_tabs.insert(id);
                } else {
                    this.code_tabs.remove(id);
                }
                cx.notify();
            }))
            .child(label)
    };
    let frame = div()
        .w_full()
        .map(|this| {
            if tall {
                this.min_h(px(layout::PREVIEW_HEIGHT))
            } else {
                this.h(px(layout::PREVIEW_HEIGHT))
            }
        })
        .rounded(px(radius::XL))
        .border_1()
        .border_color(theme.border)
        .overflow_hidden()
        // As vitrines (`Showcase`, a página Chat) ficam no `bg-sidebar` do
        // site; os exemplos das páginas de componente, no `bg-card`.
        .when(!theme.is_dark, |this| {
            this.bg(if tall { theme.sidebar } else { theme.card })
        });
    div()
        .flex()
        .flex_col()
        .gap(px(8.))
        .child(
            div()
                .flex()
                .child(tab("Preview", false, cx))
                .child(tab("Code", true, cx)),
        )
        .child(if showing_code {
            frame.child(
                div()
                    .map(|this| {
                        if tall {
                            this.w_full().min_h(px(layout::PREVIEW_HEIGHT))
                        } else {
                            this.size_full()
                        }
                    })
                    .bg(theme.code)
                    .p(px(16.))
                    .font_family(MONO)
                    .text_size(px(13.))
                    .line_height(px(20.))
                    .child(preview.code),
            )
        } else {
            frame.child(
                div()
                    .map(|this| {
                        if tall {
                            this.w_full().min_h(px(layout::PREVIEW_HEIGHT))
                        } else {
                            this.size_full()
                        }
                    })
                    .p(px(40.))
                    .flex()
                    .items_center()
                    .justify_center()
                    // A caixa do contêiner (`[data-slot=preview]` do site): a
                    // comparação numérica confere a posição do exemplo nele.
                    .relative()
                    .children(coss_gpui::script::mark(format!("{id}#preview")))
                    .child({
                        let example =
                            crate::script::measured(id, (preview.render)(app, window, cx));
                        match preview.width {
                            Some(width) => div()
                                .w_full()
                                .max_w(px(width))
                                .flex()
                                .flex_col()
                                .child(example)
                                .into_any_element(),
                            None => example,
                        }
                    }),
            )
        })
}

fn block(
    app: &DocsApp,
    item: Block,
    theme: &Theme,
    window: &mut Window,
    cx: &mut Context<DocsApp>,
) -> AnyElement {
    match item {
        Block::Title { title, description } => div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(
                div()
                    .text_size(px(30.))
                    .line_height(px(36.))
                    .font_weight(FontWeight::BOLD)
                    .child(title),
            )
            .child(
                div()
                    .text_size(px(18.))
                    .line_height(px(28.))
                    .text_color(theme.muted_foreground)
                    .child(description),
            )
            .into_any_element(),
        Block::H2(text) => div()
            .pt(px(48.))
            .text_size(px(20.))
            .line_height(px(28.))
            .font_weight(FontWeight::SEMIBOLD)
            .child(text)
            .into_any_element(),
        Block::H3(text) => div()
            .pt(px(32.))
            .text_size(px(16.))
            .line_height(px(24.))
            .font_weight(FontWeight::SEMIBOLD)
            .when(app.page.section_is_new(text), |this| {
                this.flex().items_center().gap(px(8.))
            })
            .child(text)
            .children(app.page.section_is_new(text).then(|| new_badge(text)))
            .into_any_element(),
        Block::Text(text) => div()
            .pt(px(16.))
            .text_size(px(14.))
            .line_height(px(24.))
            .child(rich_text(text, theme))
            .into_any_element(),
        Block::Bullets(items) => div()
            .pt(px(16.))
            .pl(px(8.))
            .flex()
            .flex_col()
            .gap(px(8.))
            .text_size(px(14.))
            .line_height(px(24.))
            .children(items.iter().map(|text| {
                div()
                    .flex()
                    .gap(px(10.))
                    .child(div().text_color(theme.muted_foreground).child("•"))
                    // Largura definida: sem ela o texto não quebra no GPUI.
                    .child(div().flex_1().min_w_0().child(rich_text(text, theme)))
            }))
            .into_any_element(),
        Block::Code(code) => div()
            .pt(px(16.))
            .child(code_block(code, theme))
            .into_any_element(),
        Block::Table { head, rows } => div()
            .pt(px(16.))
            .child(table(head, rows, theme))
            .into_any_element(),
        Block::Preview(item) => div()
            .pt(px(16.))
            .child(preview(app, item, false, theme, window, cx))
            .into_any_element(),
        Block::Showcase(item) => div()
            .pt(px(16.))
            .child(preview(app, item, true, theme, window, cx))
            .into_any_element(),
    }
}

/// Uma faixa do cartão: bordas laterais e fundo, conteúdo limitado a `max-w-3xl`.
fn card_row(theme: &Theme, card_bg: coss_gpui::kit::Hsla) -> Div {
    div()
        .flex_shrink_0()
        .mr(px(layout::CARD_MARGIN_RIGHT))
        .border_x_1()
        .border_color(theme.sidebar_border)
        .bg(card_bg)
        .px(px(layout::CARD_PADDING))
        .flex()
        .justify_center()
}

impl Render for DocsApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // As medidas das partes valem para o quadro que começa agora (uma
        // parte que não for mais desenhada some delas).
        coss_gpui::probe::clear();
        let blocks = self.page.blocks();
        let known = self.hidden_blocks(blocks.len(), window);
        let measuring = self.target.is_some() && known.is_none();
        coss_gpui::script::hold_bounds(measuring);
        if measuring {
            window.request_animation_frame();
        } else {
            self.follow_place(cx);
        }
        // `COSS_DOCS_TRACE_SCROLL=1`: a posição da coluna principal a cada
        // quadro, para conferir a curva da rolagem.
        if std::env::var_os("COSS_DOCS_TRACE_SCROLL").is_some() {
            println!(
                "scroll {} {:.2}",
                crate::script::trace_ms(),
                f32::from(self.scroll.offset().y)
            );
            if let Some(area) = crate::script::trace_area() {
                println!(
                    "area {} {:.2}",
                    crate::script::trace_ms(),
                    f32::from(area.offset().y)
                );
            }
        }
        let theme = *cx.theme();
        let entries = toc(blocks);
        // `not-dark:bg-card` / `dark:bg-background` dentro da moldura `bg-sidebar`.
        // A página Chat é a vitrine `coss.com/ui/chat`, que fica direto no
        // `bg-sidebar` do `body` do site, sem o cartão das páginas de
        // documentação (no claro, 250 em vez do branco do cartão).
        let card_bg = if self.page == PageId::Chat {
            theme.sidebar
        } else if theme.is_dark {
            theme.background
        } else {
            theme.card
        };

        let mut rows: Vec<AnyElement> = Vec::with_capacity(blocks.len() + 4);
        rows.push(
            div()
                .flex_shrink_0()
                .h(px(layout::CARD_MARGIN_Y))
                .into_any_element(),
        );
        rows.push(
            card_row(&theme, card_bg)
                .h(px(layout::CARD_PADDING))
                .border_t_1()
                .rounded_t(px(layout::CARD_RADIUS))
                .into_any_element(),
        );
        let alone = self.alone;
        let hidden = |ix: usize| alone.is_some_and(|a| a != ix);
        // Os blocos da grade do Chat pegam a altura uns dos outros
        // (`chat_demo::tile_row_height`): com um sozinho, os vizinhos
        // continuam montados.
        let in_grid = |ix: usize| {
            matches!(blocks[ix], Block::Preview(p) | Block::Showcase(p)
                if p.id.starts_with("chat-feature-"))
        };
        let coupled = |ix: usize| in_grid(ix) && alone.is_some_and(in_grid);
        // Os blocos que não precisam ser montados. Sozinho: todos os outros. Se
        // o exemplo está noutra coluna no site, a página aparece em volta dele
        // (`follow_place`): só os que a tela não alcança, com folga, e nunca os
        // vizinhos do exemplo (a rolagem até ele só vale no quadro seguinte).
        let mut skip = vec![false; blocks.len()];
        if let (Some(known), Some(target)) = (&known, self.target) {
            let view = f32::from(window.viewport_size().height);
            let top = -f32::from(self.scroll.offset().y);
            let mut y = layout::CARD_MARGIN_Y + layout::CARD_PADDING;
            for (ix, skip) in skip.iter_mut().enumerate() {
                let end = y + known[&ix];
                *skip = if alone.is_some() {
                    hidden(ix) && !coupled(ix)
                } else {
                    ix.abs_diff(target) > 1
                        && (end < top - layout::NEAR || y > top + view + layout::NEAR)
                };
                y = end;
            }
        }
        let shift_x = self.shift_x;

        for (ix, item) in blocks.iter().enumerate() {
            if let Some(height) = known.as_ref().filter(|_| skip[ix]).map(|h| h[&ix]) {
                rows.push(
                    card_row(&theme, card_bg)
                        .child(div().w_full().max_w(px(layout::CONTENT_MAX)).h(px(height)))
                        .into_any_element(),
                );
                continue;
            }
            let content = block(self, *item, &theme, window, cx);
            let measure = measuring.then(|| {
                let tops = self.tops.clone();
                canvas(
                    move |bounds, _, _| {
                        let (top, height) = (bounds.origin.y, bounds.size.height);
                        tops.borrow_mut()
                            .insert(ix, (f32::from(top), f32::from(height)));
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full()
            });
            rows.push(
                card_row(&theme, card_bg)
                    .child(
                        div()
                            .w_full()
                            .max_w(px(layout::CONTENT_MAX))
                            .when(hidden(ix), |this| this.invisible())
                            .when(alone == Some(ix) && shift_x != 0., |this| {
                                this.relative().left(px(shift_x))
                            })
                            .when(measure.is_some(), |this| this.relative())
                            .child(content)
                            .children(measure),
                    )
                    .into_any_element(),
            );
        }
        rows.push(
            card_row(&theme, card_bg)
                .h(px(layout::CARD_PADDING))
                .border_b_1()
                .rounded_b(px(layout::CARD_RADIUS))
                .into_any_element(),
        );
        rows.push(
            div()
                .flex_shrink_0()
                .h(px(layout::CARD_MARGIN_Y))
                .into_any_element(),
        );

        // Com o exemplo sozinho, a moldura só ocupa o lugar dela, sem pintar.
        // A navegação fica longe de todo exemplo, então também nas comparações em
        // que a página aparece em volta dele.
        let frame = |full: &dyn Fn(&mut Context<Self>) -> AnyElement,
                     space: Div,
                     empty: bool,
                     cx: &mut Context<Self>| {
            if empty {
                space.flex_shrink_0().into_any_element()
            } else {
                full(cx)
            }
        };
        let sidebar = frame(
            &|cx| sidebar(self, &theme, cx).into_any_element(),
            div().w(px(layout::SIDEBAR)).h_full(),
            self.target.is_some(),
            cx,
        );
        let toc_panel = frame(
            &|cx| table_of_contents(self, &entries, &theme, cx).into_any_element(),
            div().w(px(layout::TOC)).h_full(),
            alone.is_some(),
            cx,
        );
        let header = frame(
            &|cx| header(self, &theme, cx).into_any_element(),
            div().h(px(layout::HEADER)).w_full(),
            alone.is_some(),
            cx,
        );

        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(theme.sidebar)
            .font_family(coss_gpui::FONT_SANS)
            .font_variations(coss_gpui::font_variations())
            .text_color(theme.foreground)
            .text_size(px(14.))
            .child(header)
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .child(sidebar)
                    .child(
                        div()
                            .id("docs-main")
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .flex()
                            .flex_col()
                            .overflow_y_scroll()
                            // A rolagem suave da roda, como a da página no Chrome.
                            .smooth_wheel_scroll()
                            .track_scroll(&self.scroll)
                            .on_scroll(cx.listener(|_, _, _, cx| cx.notify()))
                            .children(rows),
                    )
                    .child(toc_panel),
            )
            // `<ToastProvider>` do layout do site: os avisos por cima de tudo.
            .child(coss_gpui::ToastViewport::new())
    }
}
