//! **Não existe no coss ui**. Busca expansível para barras de título.
//! Campo → InputGroup pequeno; gatilho → Button e Tooltip; filtros → MenuCheckboxItem.
use crate::kit::{
    App, AppContext as _, Context, Div, Entity, InteractiveElement, KeyDownEvent, ParentElement,
    SharedString, Styled, WeakEntity, Window, div, px,
};
use crate::style::ease;
use crate::{
    Align, Button, ButtonSize, ButtonVariant, IconName, Input, InputGroup, InputGroupAddon,
    InputSize, InputState, Menu, MenuCheckboxItem, Side, Tooltip,
};
use std::time::{Duration, Instant};
/// Duração de expandir e recolher o campo (`duration-200`, como o indicador
/// do Segmented Control).
const EXPAND_DURATION: Duration = Duration::from_millis(200);

/// Folga do corte em volta do campo, para o anel de foco (`ring-[3px]`) não
/// ser cortado.
const RING: f32 = 3.;

/// Quanto a busca está aberta, de 0 (fechada) a 1 (aberta), animado.
#[derive(Clone, Copy)]
struct Expand {
    from: f32,
    to: f32,
    start: Instant,
}

impl Expand {
    fn fixed(value: f32) -> Self {
        Self {
            from: value,
            to: value,
            start: crate::clock::instant(),
        }
    }

    fn progress(&self, now: Instant) -> f32 {
        now.saturating_duration_since(self.start).as_secs_f32() / EXPAND_DURATION.as_secs_f32()
    }

    fn value(&self, now: Instant) -> f32 {
        let p = self.progress(now);
        if p >= 1. {
            self.to
        } else {
            self.from + (self.to - self.from) * ease(p)
        }
    }

    fn running(&self, now: Instant) -> bool {
        self.from != self.to && self.progress(now) < 1.
    }

    /// Vai para `to` a partir de onde está agora (reverter no meio continua
    /// do ponto atual).
    fn set(&mut self, to: f32) {
        if to == self.to {
            return;
        }
        let now = crate::clock::instant();
        self.from = self.value(now);
        self.to = to;
        self.start = now;
    }
}

pub struct SearchLabels {
    pub search: SharedString,
    pub close: SharedString,
    pub filter: SharedString,
    pub options: SharedString,
}
pub trait SearchHost: Sized + 'static {
    fn search_mut(&mut self) -> &mut ExpandableSearch;

    /// A abertura ou os filtros mudaram por um gesto. O host pode atualizar a lista aqui.
    /// Alterações de texto podem ser observadas diretamente pela entidade de `query()`.
    fn search_changed(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        cx.notify();
    }
}
pub struct ExpandableSearch {
    id: SharedString,
    labels: SearchLabels,
    width: f32,
    edge: f32,
    open: bool,
    expand: Expand,
    query: Entity<InputState>,
    options: Vec<SharedString>,
    filters: Vec<bool>,
    filter_open_at_start: bool,
}
impl ExpandableSearch {
    pub fn new(
        id: impl Into<SharedString>,
        labels: SearchLabels,
        options: Vec<SharedString>,
        width: f32,
        edge: f32,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        let query = cx.new(|cx| InputState::new(window, cx).placeholder(labels.search.clone()));
        Self {
            id: id.into(),
            labels,
            width,
            edge,
            open: false,
            expand: Expand::fixed(0.),
            query,
            filters: vec![false; options.len()],
            options,
            filter_open_at_start: false,
        }
    }
    fn field_width(&self) -> f32 {
        (self.width - 2. * self.edge - 28. - 4.).max(0.)
    }
    fn part(&self, suffix: &str) -> SharedString {
        format!("{}{suffix}", self.id).into()
    }
    pub fn is_open(&self) -> bool {
        self.open
    }
    pub fn query(&self) -> &Entity<InputState> {
        &self.query
    }
    pub fn selected_filters(&self) -> &[bool] {
        &self.filters
    }
    pub fn set_filter_open_at_start(&mut self, open: bool) {
        self.filter_open_at_start = open;
    }
    pub fn set_initial_progress(&mut self, at: f32, window: &mut Window, cx: &mut App) {
        self.open(window, cx);
        self.expand = Expand::fixed(at.clamp(0., 1.));
    }
    pub fn open(&mut self, window: &mut Window, cx: &mut App) {
        self.open = true;
        self.expand.set(1.);
        self.query.update(cx, |query, cx| query.focus(window, cx));
    }

    pub fn close(&mut self, window: &mut Window, cx: &mut App) {
        self.open = false;
        self.expand.set(0.);
        self.filters.fill(false);
        self.query
            .update(cx, |query, cx| query.set_value("", window, cx));
    }

    /// Quanto a busca está aberta agora; pede o próximo quadro enquanto anima.
    pub fn progress(&self, window: &mut Window) -> f32 {
        let now = crate::clock::instant();
        if self.expand.running(now) {
            window.request_animation_frame();
        }
        self.expand.value(now)
    }
}

/// Atualiza a busca do shell a partir de um evento de um filho.
fn update_search<H: SearchHost>(
    shell: &WeakEntity<H>,
    window: &mut Window,
    cx: &mut App,
    f: impl FnOnce(&mut ExpandableSearch, &mut Window, &mut App),
) {
    shell
        .update(cx, |shell, cx| {
            f(shell.search_mut(), window, cx);
            shell.search_changed(window, cx);
        })
        .ok();
}

/// Lupa (fechada) ou X (aberta), na ponta direita da barra. `occlude` tira
/// o botão da área de arrastar a janela.
pub fn search_toggle<H: SearchHost>(search: &ExpandableSearch, cx: &mut Context<H>) -> Div {
    let shell = cx.entity().downgrade();
    let open = search.open;
    let (icon, label) = if open {
        (IconName::X, search.labels.close.clone())
    } else {
        (IconName::Search, search.labels.search.clone())
    };
    div()
        .absolute()
        .top(px(search.edge))
        .right(px(search.edge))
        .children(crate::probe::here_interactive(
            || search.part("-toggle").to_string(),
            "search-toggle",
            crate::probe::square(),
            Some(if open { 1. } else { 0. }),
        ))
        .child(
            div().id(search.part("-toggle")).occlude().child(
                Tooltip::new(
                    search.part("-toggle-tooltip"),
                    Button::new(search.part("-toggle-button"))
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::IconSm)
                        .icon(icon)
                        .accessibility_label(label.clone())
                        .on_click(move |_, window, cx| {
                            update_search(&shell, window, cx, |search, window, cx| {
                                if open {
                                    search.close(window, cx)
                                } else {
                                    search.open(window, cx)
                                }
                            })
                        }),
                )
                .side(Side::Bottom)
                .content(label),
            ),
        )
}

/// O campo de busca, com a largura da fração `t` aberta, colado à esquerda
/// do X. Cortado enquanto cresce, com folga para o anel de foco.
pub fn search_field<H: SearchHost>(search: &ExpandableSearch, t: f32, cx: &mut Context<H>) -> Div {
    let shell = cx.entity().downgrade();
    div()
        .absolute()
        .top(px(search.edge - RING))
        .right(px(search.edge + 28. + 4. - RING))
        .w(px(search.field_width() * t + 2. * RING))
        .p(px(RING))
        .overflow_hidden()
        .opacity((t * 2.).min(1.))
        .child(
            div()
                .id(search.part(""))
                .w_full()
                .occlude()
                .capture_key_down(move |event: &KeyDownEvent, window, cx| {
                    if event.keystroke.key == "escape" {
                        update_search(&shell, window, cx, ExpandableSearch::close);
                        cx.stop_propagation();
                    }
                })
                .child(
                    InputGroup::new(search.part("-group"))
                        .input(
                            Input::new(&search.query)
                                .size(InputSize::Sm)
                                .accessibility_label(search.labels.search.clone()),
                        )
                        .addon(InputGroupAddon::new().icon(IconName::Search))
                        .addon(InputGroupAddon::inline_end().trigger(filter_menu(search, cx))),
                ),
        )
}

/// Botão de filtro e o menu com uma marcação por tipo. Marcar não fecha o
/// menu (padrão do Base UI), então dá para escolher vários de uma vez. O
/// botão fica pressionado enquanto houver filtro marcado.
fn filter_menu<H: SearchHost>(search: &ExpandableSearch, cx: &mut Context<H>) -> Menu {
    let active = search.filters.iter().any(|on| *on);
    let mut menu = Menu::new(
        search.part("-filter"),
        Button::new(search.part("-filter-button"))
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::IconXs)
            .icon(IconName::ListFilter)
            .pressed(active)
            .accessibility_label(search.labels.filter.clone()),
    )
    .align(Align::End)
    .default_open(search.filter_open_at_start)
    .label(search.labels.options.clone());
    for (index, label) in search.options.iter().cloned().enumerate() {
        let shell = cx.entity().downgrade();
        menu = menu.checkbox(
            MenuCheckboxItem::new(label)
                .checked(search.filters[index])
                .on_change(move |checked, window, cx| {
                    update_search(&shell, window, cx, |search, _, _| {
                        search.filters[index] = checked
                    })
                }),
        );
    }
    menu
}

#[cfg(test)]
mod tests {
    use super::{EXPAND_DURATION, Expand};
    #[test]
    fn animation_meets_its_endpoints_and_is_idle_after_200_ms() {
        let mut expand = Expand::fixed(0.);
        expand.set(1.);
        let start = expand.start;
        assert_eq!(expand.value(start), 0.);
        assert!(expand.running(start));
        let halfway = expand.value(start + EXPAND_DURATION / 2);
        assert!(halfway > 0. && halfway < 1.);
        assert_eq!(expand.value(start + Duration::from_millis(200)), 1.);
        assert!(!expand.running(start + Duration::from_millis(200)));
    }
    use std::time::Duration;
}
