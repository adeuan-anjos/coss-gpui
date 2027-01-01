//! O popup do [`super::ModelSelector`] com provedores: a coluna deles, a lista com
//! busca, o raciocínio e a velocidade, num [`Popover`] de tamanho fixo.
//! **Não existe no coss ui** (extensão, ver [`super`]).
//!
//! | Parte | Peça portada |
//! |---|---|
//! | popup, foco e volta dele ao botão | [`Popover`] |
//! | provedores e favoritos | [`ToggleGroup`] vertical |
//! | busca, setas e a lista que só monta o que aparece | [`Autocomplete`] no lugar, como no [`crate::Command`] |
//! | raciocínio | [`RadioGroup`] |
//! | velocidade | [`SegmentedControl`] |
//! | linhas entre as colunas | [`Separator`] |
//! | estrela | [`Button`] |

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use crate::autocomplete::{
    AutoHighlight, Autocomplete, AutocompleteFilter, AutocompleteItem, AutocompleteState,
    InlineList, Picking,
};
use crate::base_popup::PopoverHandle;
use crate::base_popup::PopupReference;
use crate::button::{Button, ButtonSize, ButtonVariant};
use crate::composer::filter;
use crate::icon::{Icon, IconName};
use crate::kit::{
    AnyElement, App, AppContext as _, Bounds, Edges, ElementId, Entity, InteractiveElement as _,
    IntoElement, KeyDownEvent, ParentElement as _, Pixels, SharedString, Size, Styled as _, Window,
    canvas, div, prelude::FluentBuilder as _, px,
};
use crate::label::Label;
use crate::popover::{Popover, PopoverControl};
use crate::popup::{Align, Side};
use crate::radio_group::{Radio, RadioGroup};
use crate::segmented_control::{SegmentedControl, SegmentedControlItem, SegmentedControlSize};
use crate::separator::Separator;
use crate::theme::{ActiveTheme as _, Theme};
use crate::toggle::ToggleSize;
use crate::toggle_group::{ToggleGroup, ToggleGroupItem};

use super::AiText;
use super::model_selector::{Choice, Favorites, Logo, ModelOption, ModelProvider, Speed};

/// O popup inteiro. Fixo: nada pula ao trocar de provedor, buscar ou mostrar mais.
const WIDTH: f32 = 576.;
const HEIGHT: f32 = 384.;
/// O que fica livre em volta dele numa janela baixa.
const ROOM: f32 = 96.;
const RAIL: f32 = 44.;
const EFFORTS: f32 = 172.;
/// O campo de busca (`h-7.5`) e o respiro em volta.
const HEADER: f32 = 6. + 30. + 6.;
const FOOTER: f32 = 44.;
const LOGO: f32 = 16.;
/// A coluna dos atalhos, com "Ctrl+9" inteiro.
const SHORTCUT: f32 = 48.;
/// O valor da aba dos favoritos e o da linha "mostrar mais": nenhum id de verdade
/// começa com um caractere nulo.
const FAVORITES: &str = "\0favorites";
const MORE: &str = "\0more";

/// O que o seletor sabe e o popup mostra.
pub(super) struct Offer {
    pub id: ElementId,
    pub models: Choice,
    pub efforts: Option<Choice>,
    pub providers: Vec<ModelProvider>,
    pub favorites: Option<Favorites>,
    pub speed: Option<Speed>,
    pub disabled: bool,
}

impl Offer {
    fn model(&self) -> Option<&ModelOption> {
        self.models.chosen()
    }

    fn provider(&self, model: &ModelOption) -> Option<&ModelProvider> {
        let id = model.provider.as_ref()?;
        self.providers.iter().find(|provider| provider.value == *id)
    }

    /// Todos os níveis do app. Os que o modelo não tem ficam apagados no lugar: a
    /// coluna não muda ao trocar de modelo.
    fn levels(&self) -> &[ModelOption] {
        let efforts = self.efforts.as_ref();
        efforts.map_or(&[], |efforts| &efforts.options)
    }

    fn has_level(&self, level: &ModelOption) -> bool {
        self.model().is_some_and(|model| {
            let own = model.efforts.as_ref();
            own.is_none_or(|own| own.contains(&level.value))
        })
    }

    /// Há o que ajustar depois de escolher: o popup continua aberto. Não depende do
    /// modelo, para não fechar umas vezes sim e outras não.
    fn adjusts(&self) -> bool {
        self.speed.is_some() || !self.levels().is_empty()
    }

    /// O provedor à vista: `tab`, se ainda existe; se não, o do modelo em uso ou o
    /// primeiro.
    fn tab(&self, tab: &SharedString) -> SharedString {
        let exists = |tab: &SharedString| match tab == FAVORITES {
            true => self.favorites.is_some(),
            false => self.providers.iter().any(|provider| provider.value == *tab),
        };
        if exists(tab) {
            return tab.clone();
        }
        let own = self.model().and_then(|model| model.provider.clone());
        let first = || {
            self.providers
                .first()
                .map(|provider| provider.value.clone())
        };
        own.filter(exists).or_else(first).unwrap_or_default()
    }
}

/// A oferta com o popup aberto, com os índices que as linhas consultam.
struct Open {
    offer: Rc<Offer>,
    /// A posição de cada modelo; dos repetidos, a do primeiro.
    places: HashMap<SharedString, usize>,
    starred: HashSet<SharedString>,
}

impl std::ops::Deref for Open {
    type Target = Offer;

    fn deref(&self) -> &Offer {
        &self.offer
    }
}

impl Open {
    /// `marks`: as estrelas apertadas que o app ainda não devolveu.
    fn new(offer: &Rc<Offer>, marks: &HashMap<SharedString, bool>) -> Self {
        let mut places = HashMap::with_capacity(offer.models.options.len());
        for (ix, model) in offer.models.options.iter().enumerate() {
            places.entry(model.value.clone()).or_insert(ix);
        }
        let given = offer.favorites.iter().flat_map(|it| &it.values);
        let mut starred: HashSet<SharedString> = given.cloned().collect();
        for (value, on) in marks {
            match on {
                true => starred.insert(value.clone()),
                false => starred.remove(value),
            };
        }
        Self {
            offer: offer.clone(),
            places,
            starred,
        }
    }

    fn find(&self, value: &SharedString) -> Option<&ModelOption> {
        Some(&self.offer.models.options[*self.places.get(value)?])
    }

    /// Os modelos, sem os repetidos.
    fn all(&self) -> impl Iterator<Item = &ModelOption> {
        let options = self.offer.models.options.iter().enumerate();
        options
            .filter(|(ix, model)| self.places.get(&model.value) == Some(ix))
            .map(|(_, model)| model)
    }

    /// Escolhe um modelo; diz se dava para escolher.
    fn pick(&self, value: &SharedString, window: &mut Window, cx: &mut App) -> bool {
        let usable = self.find(value).is_some_and(|model| !model.disabled);
        if self.disabled || !usable {
            return false;
        }
        if self.models.value != *value {
            (self.models.on_change)(value, window, cx);
        }
        true
    }

    /// Marca ou desmarca um favorito a partir do que está à vista, mesmo com dois
    /// apertos antes de o app responder.
    fn star(
        &self,
        picker: &Entity<Picker>,
        value: &SharedString,
        window: &mut Window,
        cx: &mut App,
    ) {
        let Some(favorites) = self.offer.favorites.as_ref().filter(|_| !self.disabled) else {
            return;
        };
        let on = picker.update(cx, |picker, cx| {
            let marked = picker.marks.get(value).copied();
            let on = !marked.unwrap_or_else(|| favorites.values.contains(value));
            picker.marks.insert(value.clone(), on);
            cx.notify();
            on
        });
        (favorites.on_change)(value, on, window, cx);
    }
}

/// O estado do popup entre os quadros.
pub(super) struct Picker {
    search: Entity<AutocompleteState>,
    /// O provedor escolhido, ou [`FAVORITES`]. O que se vê é [`Offer::tab`].
    tab: SharedString,
    /// Os provedores com os modelos secundários à mostra.
    expanded: HashSet<SharedString>,
    /// As estrelas apertadas que ainda não voltaram na lista do app.
    marks: HashMap<SharedString, bool>,
    is_open: bool,
    /// Onde o botão estava ao abrir: o popup não anda quando o nome do modelo muda a
    /// largura dele.
    place: PopupReference,
    viewport: Size<Pixels>,
}

impl Picker {
    fn new(window: &mut Window, cx: &mut App) -> Self {
        let placeholder = AiText::current(cx).search_models.clone();
        Self {
            search: cx.new(|cx| {
                AutocompleteState::new(window, cx, |input| input.placeholder(placeholder))
            }),
            tab: SharedString::default(),
            expanded: HashSet::new(),
            marks: HashMap::new(),
            is_open: false,
            place: PopupReference::new(),
            viewport: Size::default(),
        }
    }

    /// Fechado, acompanha o botão. Aberto, só se a janela ou a rolagem o levaram para
    /// outro lugar, e não porque o texto dele mudou.
    fn measure(&mut self, bounds: Bounds<Pixels>, window: &Window) {
        let viewport = window.viewport_size();
        let moved = self
            .place
            .bounds()
            .is_none_or(|old| old.origin.y != bounds.origin.y)
            || self.viewport != viewport;
        if !self.is_open || moved {
            self.viewport = viewport;
            self.place.set(bounds);
        }
    }

    /// Ao abrir: sem busca, no provedor do modelo em uso, com ele à vista.
    fn open(&mut self, offer: &Offer, window: &mut Window, cx: &mut App) {
        let model = offer.model();
        self.tab = offer.tab(&SharedString::default());
        self.expanded.clear();
        self.marks.clear();
        if model.is_some_and(|model| model.secondary) {
            self.expanded.insert(self.tab.clone());
        }
        let chosen = model.map(|model| model.value.clone());
        self.search.update(cx, |search, cx| {
            search.set_value("", window, cx);
            if let Some(chosen) = chosen {
                search.go_to(chosen, cx);
            }
        });
    }
}

/// Uma linha da lista.
struct Row {
    logo: Option<Logo>,
    note: Option<SharedString>,
    favorite: Option<bool>,
    /// O atalho das nove primeiras.
    shortcut: Option<SharedString>,
}

/// Os modelos à vista e, se houver, a linha que mostra ou esconde os secundários.
struct Shown<'a> {
    models: Vec<&'a ModelOption>,
    /// Quantos estão escondidos (0: estão à mostra e podem ser escondidos).
    more: Option<usize>,
}

fn shown<'a>(open: &'a Open, expanded: bool, tab: &SharedString, query: &str) -> Shown<'a> {
    let only = |models| Shown { models, more: None };
    if !query.is_empty() {
        // Cada palavra pode estar no nome, na nota ou no provedor.
        let words: Vec<&str> = query.split_whitespace().collect();
        let matches = |model: &&ModelOption| {
            let provider = open.provider(model).map(|provider| &provider.label);
            let texts = [Some(&model.label), model.note.as_ref(), provider];
            words.iter().all(|word| {
                let mut texts = texts.iter().flatten();
                texts.any(|text| filter::contains(text, word))
            })
        };
        return only(open.all().filter(matches).collect());
    }
    if tab == FAVORITES {
        // Na ordem em que foram marcados, sem repetir.
        let mut seen = HashSet::new();
        let given = open.offer.favorites.iter().flat_map(|it| &it.values);
        let given = given.filter(|value| seen.insert((*value).clone()));
        return only(given.filter_map(|value| open.find(value)).collect());
    }
    let own = open
        .all()
        .filter(|model| model.provider.as_ref() == Some(tab));
    let (main, secondary): (Vec<_>, Vec<_>) = own.partition(|model| !model.secondary);
    if secondary.is_empty() || main.is_empty() {
        return only([main, secondary].concat());
    }
    match expanded {
        true => Shown {
            models: [main, secondary].concat(),
            more: Some(0),
        },
        false => Shown {
            more: Some(secondary.len()),
            models: main,
        },
    }
}

/// O popup em volta do botão.
pub(super) fn popover(
    offer: Offer,
    trigger: impl IntoElement,
    place: (Side, Option<PopupReference>, Option<PopoverHandle>),
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let (side, anchor, handle) = place;
    let offer = Rc::new(offer);
    let picker = window.use_keyed_state((offer.id.clone(), "picker"), cx, |window, cx| {
        Picker::new(window, cx)
    });
    let (place, is_open) = {
        let picker = picker.read(cx);
        (picker.place.clone(), picker.is_open)
    };
    // Aberto, o botão não encolhe: o que está ao lado dele não anda.
    let width = place.bounds().filter(|_| is_open);
    let measured = picker.clone();
    let trigger = div()
        .relative()
        .flex()
        .when_some(width, |this, bounds| this.min_w(bounds.size.width))
        .child(trigger)
        .child(
            canvas(
                move |bounds, window, cx| {
                    measured.update(cx, |picker, _| picker.measure(bounds, window));
                },
                |_, _, _, _| {},
            )
            .absolute()
            .top_0()
            .left_0()
            .size_full(),
        );
    let (opening, opened) = (picker.clone(), offer.clone());
    Popover::new(offer.id.clone(), trigger)
        .anchor(anchor.unwrap_or(place))
        .when_some(handle, |this, handle| this.handle(&handle))
        .side(side)
        .align(Align::Start)
        .padding(0.)
        .width(WIDTH)
        .on_open_change(move |open, window, cx| {
            opening.update(cx, |picker, cx| {
                picker.is_open = open;
                if open {
                    picker.open(&opened, window, cx);
                }
                cx.notify();
            });
        })
        .content(move |control, window, cx| content(&offer, &picker, control, window, cx))
        .into_any_element()
}

fn content(
    offer: &Rc<Offer>,
    picker: &Entity<Picker>,
    control: &PopoverControl,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    crate::style::watch(picker, window, cx);
    if offer.disabled {
        // Desabilitado com o popup aberto: fecha, e até lá nada age.
        let control = control.clone();
        window.defer(cx, move |window, cx| control.close(window, cx));
    }
    // As estrelas que o app já devolveu não são mais pendências.
    let mut marks = picker.read(cx).marks.clone();
    marks.retain(|value, on| {
        let favorites = offer.favorites.as_ref();
        favorites.is_some_and(|favorites| favorites.values.contains(value)) != *on
    });
    let open = Rc::new(Open::new(offer, &marks));
    picker.update(cx, |picker, _| picker.marks = marks);

    let theme = *cx.theme();
    let words = AiText::current(cx);
    let height = HEIGHT.min(window.viewport_size().height.as_f32() - ROOM);
    let speed = offer.speed.is_some();
    let search = picker.read(cx).search.clone();
    let query = search.read(cx).value(cx).trim().to_string();
    let tab = offer.tab(&picker.read(cx).tab);
    let rail = rail(
        offer,
        picker,
        (query.is_empty()).then(|| tab.clone()),
        words,
    );
    let view = View {
        tab,
        query,
        height: height - if speed { FOOTER + 1. } else { 0. },
    };
    let list = list(&open, picker, view, control, words, cx);
    let (keyed, stars, control) = (search, picker.clone(), control.clone());
    div()
        .flex()
        .flex_col()
        .w_full()
        .h(px(height))
        // Ctrl/⌘ com 1 a 9 escolhe e fecha; com D, marca o destacado. Só com essa
        // tecla: o AltGr de alguns teclados chega como Ctrl+Alt e escreve.
        .capture_key_down(move |event: &KeyDownEvent, window, cx| {
            let held = event.keystroke.modifiers;
            let alone = !held.shift && !held.alt && held.number_of_modifiers() == 1;
            if !held.secondary(cx) || !alone || event.prefer_character_input {
                return;
            }
            let key = event.keystroke.key.as_str();
            if let Ok(number @ 1..=9) = key.parse::<usize>() {
                let row = keyed.read(cx).shown().get(number - 1).cloned();
                if let Some(row) = row.filter(|row| row.value != MORE) {
                    cx.stop_propagation();
                    if open.pick(&row.value, window, cx) {
                        control.close(window, cx);
                    }
                }
            } else if key == "d" && open.offer.favorites.is_some() {
                let row = keyed.read(cx).highlighted().cloned();
                if let Some(row) = row.filter(|row| row.value != MORE) {
                    cx.stop_propagation();
                    open.star(&stars, &row.value, window, cx);
                }
            }
        })
        .child(
            div()
                .flex()
                .flex_1()
                .min_h_0()
                .child(rail)
                .child(Separator::vertical())
                .child(div().flex().flex_col().flex_1().min_w_0().child(list))
                .when(!offer.levels().is_empty(), |this| {
                    this.child(Separator::vertical())
                        .child(efforts(offer, words, &theme))
                }),
        )
        .when(speed, |this| {
            this.child(Separator::horizontal())
                .child(speeds(offer, words, &theme))
        })
        .into_any_element()
}

/// Os favoritos e os provedores, só com o logo. `tab`: o que está em uso; buscando em
/// todos, nenhum.
fn rail(
    offer: &Rc<Offer>,
    picker: &Entity<Picker>,
    tab: Option<SharedString>,
    words: &AiText,
) -> AnyElement {
    let choose = picker.clone();
    let mut group = ToggleGroup::new((offer.id.clone(), "providers"))
        .vertical()
        .size(ToggleSize::Default)
        .value(tab)
        .on_change(move |values, window, cx| {
            // Apertar o que já está em uso não o solta.
            let Some(value) = values.first().cloned() else {
                return;
            };
            choose.update(cx, |picker, cx| {
                picker.tab = value;
                picker.search.update(cx, |search, cx| {
                    search.set_value("", window, cx);
                });
                cx.notify();
            });
        });
    if offer.favorites.is_some() {
        group = group.item(
            ToggleGroupItem::new(FAVORITES)
                .icon(IconName::Star)
                .accessibility_label(words.favorites.clone())
                .tooltip(words.favorites.clone()),
        );
    }
    for provider in &offer.providers {
        let item = ToggleGroupItem::new(provider.value.clone())
            .accessibility_label(provider.label.clone())
            .tooltip(provider.label.clone());
        group = group.item(match &provider.logo {
            Some(logo) => item.child(logo_box(logo)),
            None => item.label(initial(&provider.label)),
        });
    }
    div()
        .flex_shrink_0()
        .w(px(RAIL))
        .h_full()
        // Sem `id`: com ele, a própria caixa seria uma parada do Tab.
        .tab_group()
        .tab_index(1)
        .child(
            crate::scroll_area::ScrollArea::new((offer.id.clone(), "rail-scroll"))
                .size_full()
                .vertical(true)
                .content_padding(6.)
                .child(group),
        )
        .into_any_element()
}

pub(super) fn logo_box(logo: &Logo) -> AnyElement {
    div()
        .flex()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .size(px(LOGO))
        .child(logo(LOGO))
        .into_any_element()
}

fn initial(label: &SharedString) -> SharedString {
    label.chars().take(1).collect::<String>().into()
}

/// O que a lista mostra, e a altura dela com a busca.
struct View {
    tab: SharedString,
    query: String,
    height: f32,
}

/// A busca e os modelos.
fn list(
    open: &Rc<Open>,
    picker: &Entity<Picker>,
    view: View,
    control: &PopoverControl,
    words: &AiText,
    cx: &App,
) -> AnyElement {
    let View { tab, query, height } = view;
    let query = query.as_str();
    let state = picker.read(cx);
    let found = shown(open, state.expanded.contains(&tab), &tab, query);
    // O logo só onde há mais de um provedor misturado.
    let mixed = !query.is_empty() || tab == FAVORITES;
    let search = state.search.clone();

    let mut rows: HashMap<SharedString, Row> = HashMap::with_capacity(found.models.len());
    let mut items: Vec<AutocompleteItem> = Vec::with_capacity(found.models.len() + 1);
    let stars = open.offer.favorites.is_some();
    for (ix, model) in found.models.iter().enumerate() {
        let logo = open.provider(model).and_then(|it| it.logo.clone());
        rows.insert(
            model.value.clone(),
            Row {
                logo: logo.filter(|_| mixed),
                note: model.note.clone(),
                favorite: stars.then(|| open.starred.contains(&model.value)),
                shortcut: (ix < 9).then(|| (words.model_shortcut)(ix + 1)),
            },
        );
        items.push(
            AutocompleteItem::new(model.value.clone(), model.label.clone())
                .disabled(model.disabled),
        );
    }
    if let Some(hidden) = found.more {
        let label = match hidden {
            0 => words.show_less_models.clone(),
            hidden => (words.show_more_models)(hidden),
        };
        items.push(AutocompleteItem::new(MORE, label));
    }
    let empty = match tab == FAVORITES && query.is_empty() {
        true => words.no_favorites.clone(),
        false => words.no_models.clone(),
    };

    let chosen = open.models.value.clone();
    let less = found.more == Some(0);
    let star = Star {
        open: open.clone(),
        picker: picker.clone(),
        add: words.add_favorite.clone(),
        remove: words.remove_favorite.clone(),
    };
    let (named, favorite) = (open.clone(), words.favorites.clone());
    let spoken = move |item: &AutocompleteItem| -> SharedString {
        let Some(model) = named.find(&item.value) else {
            return item.label.clone();
        };
        let provider = named.provider(model).map(|it| it.label.clone());
        let starred = named.starred.contains(&item.value);
        let rest = [
            provider,
            model.note.clone(),
            starred.then(|| favorite.clone()),
        ];
        let parts = std::iter::once(item.label.clone()).chain(rest.into_iter().flatten());
        parts.collect::<Vec<_>>().join(", ").into()
    };

    let (picked, toggled, control) = (open.clone(), picker.clone(), control.clone());
    let (current, own) = (chosen.clone(), tab.clone());
    let mut field = Autocomplete::new((open.id.clone(), "models"), &search)
        .start_addon(IconName::Search)
        .accessibility_label(words.search_models.clone())
        .auto_highlight(AutoHighlight::Always)
        .keep_highlight(true)
        .filter(AutocompleteFilter::None)
        .items(items)
        .empty(empty)
        .max_length(200)
        .item_content(
            move |item, highlighted, theme| match rows.get(&item.value) {
                Some(row) => model_row(item, row, &star, item.value == current, highlighted, theme),
                None => more_row(item, less, theme),
            },
        )
        .on_select(move |item, window, cx| {
            if item.value == MORE {
                toggled.update(cx, |picker, cx| {
                    if !picker.expanded.remove(&own) {
                        picker.expanded.insert(own.clone());
                    }
                    cx.notify();
                });
                return;
            }
            // De novo o mesmo, ou nada mais a ajustar: acabou.
            let done = picked.models.value == item.value || !picked.adjusts();
            if picked.pick(&item.value, window, cx) && done {
                control.close(window, cx);
            }
        });
    field.picking = Some(Picking {
        scope: tab,
        selected: Some(chosen),
        spoken: Rc::new(spoken),
    });
    field.inline = Some(InlineList {
        padding: 4.,
        item_padding_y: 4.,
        empty_padding_y: 24.,
        separator_margin: 4.,
        max_height: (height - HEADER - 1.).max(0.),
        surface: None,
        gutter: crate::scroll_area::GUTTER,
        scrollbar_top: crate::scroll_area::SCROLLBAR_MARGIN,
        layout: Box::new(move |field, body| {
            div()
                .flex()
                .flex_col()
                .size_full()
                .child(div().flex_shrink_0().px(px(6.)).py(px(6.)).child(field))
                .child(Separator::horizontal())
                .child(div().flex().flex_col().flex_1().min_h_0().child(body))
                .into_any_element()
        }),
    });
    field.into_any_element()
}

fn model_row(
    item: &AutocompleteItem,
    row: &Row,
    star: &Star,
    chosen: bool,
    highlighted: bool,
    theme: &Theme,
) -> AnyElement {
    let color = match highlighted {
        true => theme.accent_foreground,
        false => theme.foreground,
    };
    div()
        .flex()
        .flex_1()
        .min_w_0()
        .items_center()
        .gap(px(8.))
        // A coluna da marca, como no Combobox.
        .child(div().flex_shrink_0().size(px(16.)).when(chosen, |this| {
            this.child(Icon::new(IconName::CheckMark).size(16.).color(color))
        }))
        .children(row.logo.as_ref().map(logo_box))
        .child(
            div()
                .flex()
                .flex_1()
                .min_w_0()
                .items_center()
                .gap(px(6.))
                .child(div().min_w_0().truncate().child(item.label.clone()))
                .children(row.note.clone().map(|note| {
                    div()
                        // Falta espaço: a nota encolhe antes do nome.
                        .flex_shrink(1000.)
                        .min_w_0()
                        .max_w(px(120.))
                        .truncate()
                        .text_size(px(12.))
                        .line_height(px(16.))
                        .text_color(theme.muted_foreground)
                        .child(note)
                })),
        )
        // Numa coluna, com os algarismos da mesma largura: um embaixo do outro.
        .children(row.shortcut.as_ref().map(|keys| {
            div()
                .flex()
                .flex_shrink_0()
                .w(px(SHORTCUT))
                .font_features(crate::style::tabular_nums())
                .child(crate::menu::shortcut(keys, theme))
        }))
        .children((row.favorite).map(|favorite| star.element(item, favorite, theme)))
        .into_any_element()
}

/// A estrela das linhas.
struct Star {
    open: Rc<Open>,
    picker: Entity<Picker>,
    add: SharedString,
    remove: SharedString,
}

impl Star {
    /// Age no aperto e ocupa a ponta inteira da linha: um pequeno desvio não cai na
    /// linha, que escolheria o modelo. Pelo teclado, Ctrl/⌘+D marca a destacada.
    fn element(&self, item: &AutocompleteItem, favorite: bool, theme: &Theme) -> AnyElement {
        let (open, picker) = (self.open.clone(), self.picker.clone());
        let value = item.value.clone();
        let (icon, color, name) = match favorite {
            true => (IconName::StarFilled, theme.warning, &self.remove),
            false => (IconName::Star, theme.muted_foreground, &self.add),
        };
        // A caixa de 24 px na linha de 28, até a borda dela (`px-2`).
        let reach = Edges {
            top: 2.,
            right: 4.,
            bottom: 2.,
            left: 8.,
        };
        div()
            .flex_shrink_0()
            .my(px(-2.))
            .mr(px(-4.))
            .child(
                Button::new((self.open.id.clone(), format!("star-{value}")))
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconXs)
                    .icon(icon)
                    .icon_color(color)
                    .accessibility_label(name.clone())
                    .mouse_only()
                    .on_press(reach, move |window, cx| {
                        open.star(&picker, &value, window, cx)
                    }),
            )
            .into_any_element()
    }
}

/// "Mostrar mais" e "Mostrar menos".
fn more_row(item: &AutocompleteItem, less: bool, theme: &Theme) -> AnyElement {
    let icon = match less {
        true => IconName::ChevronUp,
        false => IconName::ChevronDown,
    };
    div()
        .flex()
        .items_center()
        .gap(px(8.))
        .text_color(theme.muted_foreground)
        .child(Icon::new(icon).size(16.).color(theme.muted_foreground))
        .child(item.label.clone())
        .into_any_element()
}

/// O título de uma coluna: o `MenuGroupLabel`.
fn heading(text: &SharedString, theme: &Theme) -> AnyElement {
    div()
        .text_size(px(12.))
        .line_height(px(16.))
        .font_weight(crate::kit::FontWeight::MEDIUM)
        .text_color(theme.muted_foreground)
        .child(text.clone())
        .into_any_element()
}

/// Os níveis de esforço. Os que o modelo em uso não tem ficam apagados.
fn efforts(offer: &Rc<Offer>, words: &AiText, theme: &Theme) -> AnyElement {
    let Some(choice) = &offer.efforts else {
        return div().into_any_element();
    };
    let model = offer.model();
    let default = model.and_then(|model| model.default_effort.clone());
    let changed = offer.clone();
    // Outro modelo é outro grupo: um aperto que começou nos níveis de um não termina
    // nos do outro.
    let of = model.map(|model| model.value.clone()).unwrap_or_default();
    let used =
        (choice.options.iter()).any(|level| level.value == choice.value && offer.has_level(level));
    let group = RadioGroup::new((offer.id.clone(), format!("efforts-{of}")))
        .accessibility_label(words.effort.clone())
        .value(used.then(|| choice.value.clone()))
        .on_change(move |value, window, cx| {
            if let Some(choice) = changed.efforts.as_ref().filter(|_| !changed.disabled) {
                (choice.on_change)(value, window, cx);
            }
        })
        .radios(choice.options.iter().map(|level| {
            let has = offer.has_level(level);
            let color = match has && !level.disabled {
                true => theme.foreground,
                false => theme.muted_foreground,
            };
            let label = Label::new(level.label.clone()).color(color);
            let radio = Radio::new(level.value.clone(), label).disabled(!has || level.disabled);
            match has && default.as_ref() == Some(&level.value) {
                true => radio.note(words.default_effort.clone()),
                false => radio,
            }
        }));
    div()
        .flex()
        .flex_col()
        .flex_shrink_0()
        .w(px(EFFORTS))
        .gap(px(12.))
        .p(px(12.))
        .tab_group()
        .tab_index(2)
        .child(heading(&words.effort, theme))
        .child(group)
        .into_any_element()
}

/// A velocidade, no pé. Apagada nos modelos que só têm a padrão.
fn speeds(offer: &Rc<Offer>, words: &AiText, theme: &Theme) -> AnyElement {
    const FAST: &str = "fast";
    const STANDARD: &str = "standard";
    let Some(speed) = &offer.speed else {
        return div().into_any_element();
    };
    let able = offer.model().is_some_and(|model| model.fast);
    let changed = offer.clone();
    div()
        .flex()
        .flex_shrink_0()
        .items_center()
        .justify_between()
        .h(px(FOOTER))
        .px(px(12.))
        .tab_group()
        .tab_index(3)
        .child(heading(&words.speed, theme))
        .child(
            SegmentedControl::new((offer.id.clone(), "speed"))
                .size(SegmentedControlSize::Sm)
                .accessibility_label(words.speed.clone())
                .disabled(!able || offer.disabled)
                .value(Some(if speed.fast && able { FAST } else { STANDARD }))
                .item(SegmentedControlItem::new(STANDARD).label(words.speed_standard.clone()))
                .item(
                    SegmentedControlItem::new(FAST)
                        .icon(IconName::Zap)
                        .label(words.speed_fast.clone()),
                )
                .on_change(move |value, window, cx| {
                    let speed = changed.speed.as_ref().filter(|_| !changed.disabled);
                    if let (Some(speed), Some(value)) = (speed, value) {
                        (speed.on_change)(value == FAST, window, cx);
                    }
                }),
        )
        .into_any_element()
}
