//! **Não existe no coss ui**. Busca expansível para barras de título.
//! Campo → InputGroup pequeno; gatilho → Button e Tooltip; filtros →
//! MenuRadioGroup (uma escolha, fecha ao escolher); filtro ativo → Badge com
//! X dentro do campo (InputGroupAddon `badge`).
//!
//! Controlada: não procura nada. Quem usa ([`SearchHost`]) observa o texto
//! ([`ExpandableSearch::query`]), recebe a mudança de abertura e de filtro
//! ([`SearchHost::search_changed`]) e as teclas de navegação nos resultados
//! ([`SearchHost::search_key`]).
//!
//! Teclado no campo: Esc fecha e limpa (como o X); ↑ ↓ Enter vão para o
//! host; Backspace com o campo vazio tira o filtro. Ao fechar, o foco volta
//! para onde estava antes de abrir.
use crate::kit::{
    App, AppContext as _, Context, Div, Entity, FocusHandle, InteractiveElement, KeyDownEvent,
    ParentElement, SharedString, Styled, WeakEntity, Window, div, prelude::FluentBuilder as _, px,
};
use crate::style::ease;
use crate::{
    Align, Badge, Button, ButtonSize, ButtonVariant, IconName, Input, InputGroup, InputGroupAddon,
    InputSize, InputState, Menu, MenuRadioGroup, MenuRadioItem, Side, Tooltip,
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
/// Tecla de navegação nos resultados, digitada no campo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SearchKey {
    Up,
    Down,
    Enter,
}

pub trait SearchHost: Sized + 'static {
    fn search_mut(&mut self) -> &mut ExpandableSearch;

    /// A abertura ou o filtro mudaram por um gesto. O host pode atualizar a lista aqui.
    /// Alterações de texto podem ser observadas diretamente pela entidade de `query()`.
    fn search_changed(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        cx.notify();
    }

    /// ↑ ↓ Enter no campo; `true` se o host usou a tecla (o campo não a
    /// recebe).
    fn search_key(
        &mut self,
        _key: SearchKey,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> bool {
        false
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
    /// O filtro escolhido (posição em `options`).
    filter: Option<usize>,
    filter_open_at_start: bool,
    /// Onde o foco estava ao abrir (volta para lá ao fechar).
    return_focus: Option<FocusHandle>,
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
            options,
            filter: None,
            filter_open_at_start: false,
            return_focus: None,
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
    /// O filtro escolhido (posição na lista de opções).
    pub fn filter(&self) -> Option<usize> {
        self.filter
    }

    pub fn options(&self) -> &[SharedString] {
        &self.options
    }

    /// Escolhe o filtro (`None` tira); abre a busca se estava fechada.
    pub fn set_filter(&mut self, filter: Option<usize>, window: &mut Window, cx: &mut App) {
        self.filter = filter.filter(|&ix| ix < self.options.len());
        if !self.open && self.filter.is_some() {
            self.open(window, cx);
        }
    }
    pub fn set_filter_open_at_start(&mut self, open: bool) {
        self.filter_open_at_start = open;
    }
    pub fn set_initial_progress(&mut self, at: f32, window: &mut Window, cx: &mut App) {
        self.open(window, cx);
        self.expand = Expand::fixed(at.clamp(0., 1.));
    }
    pub fn open(&mut self, window: &mut Window, cx: &mut App) {
        if !self.open {
            self.return_focus = window.focused(cx);
        }
        self.open = true;
        self.expand.set(1.);
        self.query.update(cx, |query, cx| query.focus(window, cx));
    }

    pub fn close(&mut self, window: &mut Window, cx: &mut App) {
        self.open = false;
        self.expand.set(0.);
        self.filter = None;
        self.query
            .update(cx, |query, cx| query.set_value("", window, cx));
        match self.return_focus.take() {
            Some(focus) => window.focus(&focus, cx),
            None => window.blur(cx),
        }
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
                    let modifiers = event.keystroke.modifiers;
                    if modifiers.control || modifiers.alt || modifiers.platform || modifiers.shift {
                        return;
                    }
                    let key = match event.keystroke.key.as_str() {
                        "escape" => {
                            update_search(&shell, window, cx, ExpandableSearch::close);
                            cx.stop_propagation();
                            return;
                        }
                        "backspace" => {
                            // Campo vazio: tira o filtro.
                            let Some(host) = shell.upgrade() else { return };
                            let clear = host.update(cx, |host, cx| {
                                let search = host.search_mut();
                                search.filter.is_some() && search.query.read(cx).value().is_empty()
                            });
                            if clear {
                                update_search(&shell, window, cx, |search, _, _| {
                                    search.filter = None
                                });
                                cx.stop_propagation();
                            }
                            return;
                        }
                        "up" => SearchKey::Up,
                        "down" => SearchKey::Down,
                        "enter" => SearchKey::Enter,
                        _ => return,
                    };
                    let used = shell
                        .update(cx, |host, cx| host.search_key(key, window, cx))
                        .unwrap_or(false);
                    if used {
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
                        .when_some(filter_chip(search, cx), |group, chip| group.addon(chip))
                        .addon(InputGroupAddon::inline_end().trigger(filter_menu(search, cx))),
                ),
        )
}

/// O filtro escolhido, como um Badge com X antes do texto: clicar tira.
fn filter_chip<H: SearchHost>(
    search: &ExpandableSearch,
    cx: &mut Context<H>,
) -> Option<InputGroupAddon> {
    let label = search.options.get(search.filter?)?.clone();
    let shell = cx.entity().downgrade();
    let key = search.part("-chip");
    Some(
        InputGroupAddon::new().child(
            div()
                .relative()
                .flex()
                .children(crate::probe::here_interactive(
                    || key.to_string(),
                    "search-filter-chip",
                    crate::probe::square(),
                    None,
                ))
                .child(
                    Badge::new(search.part("-chip-badge"))
                        .variant(crate::BadgeVariant::Secondary)
                        .label(label)
                        .icon(IconName::X)
                        .on_click(move |_, window, cx| {
                            update_search(&shell, window, cx, |search, window, cx| {
                                search.filter = None;
                                search.query.update(cx, |query, cx| query.focus(window, cx));
                            })
                        }),
                ),
        ),
    )
}

/// Botão de filtro e o menu com uma opção por tipo: uma escolha só, que
/// fecha o menu. O botão fica pressionado enquanto houver filtro.
fn filter_menu<H: SearchHost>(search: &ExpandableSearch, cx: &mut Context<H>) -> Menu {
    let active = search.filter.is_some();
    let menu = Menu::new(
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
    let shell = cx.entity().downgrade();
    let mut group = MenuRadioGroup::new()
        .value(search.filter.map(|ix| ix.to_string()).unwrap_or_default())
        .close_on_click(true)
        .on_change(move |value, window, cx| {
            let Ok(index) = value.parse::<usize>() else {
                return;
            };
            update_search(&shell, window, cx, |search, window, cx| {
                search.filter = Some(index);
                // O texto continua; o campo volta a ter o foco.
                search.query.update(cx, |query, cx| query.focus(window, cx));
            })
        });
    for (index, label) in search.options.iter().cloned().enumerate() {
        group = group.item(MenuRadioItem::new(index.to_string(), label));
    }
    menu.radio_group(group)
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
