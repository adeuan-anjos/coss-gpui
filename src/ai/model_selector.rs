//! ModelSelector: qual modelo responde, e com quanto esforço.
//! **Não existe no coss ui** (extensão, ver [`super`]). É o [`crate::Menu`] com
//! um [`crate::Button`] `ghost`, do tamanho dos botões do compositor. Com
//! [`ModelSelector::providers`], em vez do Menu abre um popup com busca
//! (`model_picker.rs`).

use std::rc::Rc;

use crate::base_popup::{PopoverHandle, PopupReference};
use crate::button::{Button, ButtonSize, ButtonVariant};
use crate::icon::IconName;
use crate::kit::{
    AnyElement, App, ElementId, IntoElement, RenderOnce, SharedString, Window,
    prelude::FluentBuilder as _,
};
use crate::menu::{Menu, MenuRadioGroup, MenuRadioItem};
use crate::popup::{Align, Side};

use super::AiText;

/// Um modelo, ou um nível de esforço.
#[derive(Clone, Debug)]
pub struct ModelOption {
    pub(super) value: SharedString,
    pub(super) label: SharedString,
    pub(super) disabled: bool,
    pub(super) provider: Option<SharedString>,
    pub(super) note: Option<SharedString>,
    pub(super) secondary: bool,
    pub(super) efforts: Option<Vec<SharedString>>,
    pub(super) default_effort: Option<SharedString>,
    pub(super) fast: bool,
}

impl ModelOption {
    pub fn new(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            disabled: false,
            provider: None,
            note: None,
            secondary: false,
            efforts: None,
            default_effort: None,
            fast: false,
        }
    }

    /// O `value` do [`ModelProvider`] que oferece o modelo.
    pub fn provider(mut self, provider: impl Into<SharedString>) -> Self {
        self.provider = Some(provider.into());
        self
    }

    /// Um texto pequeno ao lado do nome: de onde o modelo vem.
    pub fn note(mut self, note: impl Into<SharedString>) -> Self {
        self.note = Some(note.into());
        self
    }

    /// Fica atrás de "mostrar mais". A busca o encontra do mesmo jeito.
    pub fn secondary(mut self, secondary: bool) -> Self {
        self.secondary = secondary;
        self
    }

    /// Os níveis de [`ModelSelector::efforts`] que o modelo tem, pelo `value`. Sem
    /// isto, todos; com uma lista vazia, nenhum.
    pub fn efforts<S: Into<SharedString>>(mut self, efforts: impl IntoIterator<Item = S>) -> Self {
        self.efforts = Some(efforts.into_iter().map(Into::into).collect());
        self
    }

    /// O nível que leva a marca de padrão.
    pub fn default_effort(mut self, effort: impl Into<SharedString>) -> Self {
        self.default_effort = Some(effort.into());
        self
    }

    /// O modelo tem a velocidade rápida ([`ModelSelector::speed`]).
    pub fn fast(mut self, fast: bool) -> Self {
        self.fast = fast;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// O desenho de um logo, do tamanho pedido em px.
pub(super) type Logo = Rc<dyn Fn(f32) -> AnyElement>;

/// Quem oferece modelos. O logo é do app: as marcas não são da biblioteca.
#[derive(Clone)]
pub struct ModelProvider {
    pub(super) value: SharedString,
    pub(super) label: SharedString,
    pub(super) logo: Option<Logo>,
}

impl ModelProvider {
    pub fn new(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            logo: None,
        }
    }

    /// Desenha o logo no tamanho pedido, em px. Sem ele, a primeira letra do nome.
    pub fn logo<E: IntoElement>(mut self, logo: impl Fn(f32) -> E + 'static) -> Self {
        self.logo = Some(Rc::new(move |size| logo(size).into_any_element()));
        self
    }
}

type OnFavorite = Rc<dyn Fn(&SharedString, bool, &mut Window, &mut App)>;
type OnSpeed = Rc<dyn Fn(bool, &mut Window, &mut App)>;

pub(super) struct Favorites {
    pub values: Vec<SharedString>,
    pub on_change: OnFavorite,
}

pub(super) struct Speed {
    pub fast: bool,
    pub on_change: OnSpeed,
}

type OnChange = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

pub(super) struct Choice {
    pub options: Vec<ModelOption>,
    pub value: SharedString,
    pub on_change: OnChange,
}

impl Choice {
    pub fn chosen(&self) -> Option<&ModelOption> {
        self.options
            .iter()
            .find(|option| option.value == self.value)
    }

    fn label(&self) -> Option<SharedString> {
        self.chosen().map(|option| option.label.clone())
    }

    fn add_to(self, title: SharedString, menu: Menu) -> Menu {
        let on_change = self.on_change;
        menu.label(title).radio_group(
            self.options.into_iter().fold(
                MenuRadioGroup::new()
                    .value(self.value)
                    .close_on_click(true)
                    .on_change(move |value, window, cx| on_change(value, window, cx)),
                |group, option| {
                    group.item(
                        MenuRadioItem::new(option.value, option.label).disabled(option.disabled),
                    )
                },
            ),
        )
    }
}

/// O botão com o modelo em uso.
#[derive(IntoElement)]
pub struct ModelSelector {
    id: ElementId,
    model: Option<Choice>,
    effort: Option<Choice>,
    providers: Vec<ModelProvider>,
    favorites: Option<Favorites>,
    speed: Option<Speed>,
    compact: bool,
    side: Side,
    disabled: bool,
    anchor: Option<PopupReference>,
    handle: Option<PopoverHandle>,
}

impl ModelSelector {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            model: None,
            effort: None,
            providers: Vec::new(),
            favorites: None,
            speed: None,
            compact: false,
            // O compositor fica embaixo da conversa: o menu sobe.
            side: Side::Top,
            disabled: false,
            anchor: None,
            handle: None,
        }
    }

    /// Com [`Self::providers`]: abre e fecha por código, como um clique no botão, com a
    /// busca no foco. Ao fechar, o foco volta a quem o tinha (o campo do compositor).
    /// Desabilitado, não abre.
    pub fn handle(mut self, handle: &PopoverHandle) -> Self {
        self.handle = Some(handle.clone());
        self
    }

    /// O popup se alinha à caixa de outro elemento, e não ao botão: o compositor
    /// inteiro, para não cobrir o texto dele. Ponha [`PopupReference::measure`] dentro
    /// desse elemento.
    pub fn anchor(mut self, reference: PopupReference) -> Self {
        self.anchor = Some(reference);
        self
    }

    /// Os modelos e o escolhido.
    pub fn models(
        mut self,
        value: impl Into<SharedString>,
        options: impl IntoIterator<Item = ModelOption>,
        on_change: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.model = Some(Choice {
            options: options.into_iter().collect(),
            value: value.into(),
            on_change: Rc::new(on_change),
        });
        self
    }

    /// Os níveis de esforço e o escolhido.
    pub fn efforts(
        mut self,
        value: impl Into<SharedString>,
        options: impl IntoIterator<Item = ModelOption>,
        on_change: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.effort = Some(Choice {
            options: options.into_iter().collect(),
            value: value.into(),
            on_change: Rc::new(on_change),
        });
        self
    }

    /// Quem oferece os modelos ([`ModelOption::provider`]). O `value` de cada modelo é
    /// único entre todos os provedores: de dois iguais, só o primeiro aparece.
    ///
    /// Troca o menu por um popup
    /// de tamanho fixo com busca, uma coluna de provedores e o raciocínio ao lado.
    pub fn providers(mut self, providers: impl IntoIterator<Item = ModelProvider>) -> Self {
        self.providers = providers.into_iter().collect();
        self
    }

    /// Com [`Self::providers`]: os modelos favoritos, na ordem, e o aviso de um que
    /// entrou (`true`) ou saiu. Quem guarda é o app.
    pub fn favorites<S: Into<SharedString>>(
        mut self,
        values: impl IntoIterator<Item = S>,
        on_change: impl Fn(&SharedString, bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.favorites = Some(Favorites {
            values: values.into_iter().map(Into::into).collect(),
            on_change: Rc::new(on_change),
        });
        self
    }

    /// Com [`Self::providers`]: se a velocidade é a rápida. Só aparece nos modelos com
    /// [`ModelOption::fast`].
    pub fn speed(
        mut self,
        fast: bool,
        on_change: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.speed = Some(Speed {
            fast,
            on_change: Rc::new(on_change),
        });
        self
    }

    /// Só o logo no botão, para um compositor estreito. O leitor de tela e a dica
    /// continuam com o texto inteiro.
    pub fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }

    pub fn side(mut self, side: Side) -> Self {
        self.side = side;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl RenderOnce for ModelSelector {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let words = AiText::current(cx);
        let (model_title, effort_title) = (words.model.clone(), words.effort.clone());
        let full = !self.providers.is_empty() && self.model.is_some();
        let chosen = self.model.as_ref().and_then(Choice::chosen).cloned();
        // O nível que o modelo não tem não aparece no botão.
        let effort = self.effort.as_ref().filter(|effort| {
            let own = chosen.as_ref().and_then(|model| model.efforts.as_ref());
            own.is_none_or(|own| own.contains(&effort.value))
        });
        let fast = full
            && self.speed.as_ref().is_some_and(|speed| speed.fast)
            && chosen.as_ref().is_some_and(|model| model.fast);
        let texts = [
            chosen.as_ref().map(|model| model.label.clone()),
            effort.and_then(Choice::label),
        ];
        let label = texts.into_iter().flatten().map(String::from);
        let label = label.collect::<Vec<_>>().join(" · ");
        let label: SharedString = match label.is_empty() {
            true => model_title.clone(),
            false => label.into(),
        };
        let logo = chosen.as_ref().and_then(|model| {
            let id = model.provider.as_ref()?;
            let provider = self.providers.iter().find(|it| it.value == *id)?;
            provider.logo.clone()
        });
        let name: SharedString = match fast {
            true => format!("{label} · {}", words.speed_fast).into(),
            false => label.clone(),
        };
        let compact = self.compact && logo.is_some();
        let trigger = Button::new((self.id.clone(), "trigger"))
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Sm)
            .disabled(self.disabled)
            .accessibility_label(name.clone())
            .when_some(logo, |this, logo| {
                this.child(super::model_picker::logo_box(&logo))
            })
            .when(!compact, |this| this.label(label))
            .when(fast, |this| this.icon_sized(IconName::Zap, 14.))
            .icon_sized(IconName::ChevronDown, 14.);
        if full && let Some(models) = self.model {
            let tip = (self.id.clone(), "tip");
            let offer = super::model_picker::Offer {
                id: self.id,
                models,
                efforts: self.effort,
                providers: self.providers,
                favorites: self.favorites,
                speed: self.speed,
                disabled: self.disabled,
            };
            let trigger = match compact {
                true => crate::tooltip::Tooltip::new(tip, trigger)
                    .content(name)
                    .into_any_element(),
                false => trigger.into_any_element(),
            };
            if let Some(handle) = self.handle.as_ref().filter(|_| self.disabled) {
                handle.unlink();
            }
            let handle = self.handle.filter(|_| !self.disabled);
            let place = (self.side, self.anchor, handle);
            return super::model_picker::popover(offer, trigger, place, window, cx);
        }
        let both = self.model.is_some() && self.effort.is_some();
        Menu::new(self.id, trigger)
            .side(self.side)
            .align(Align::Start)
            .when_some(self.anchor, |menu, anchor| menu.anchor(anchor))
            .when_some(self.model, |menu, model| model.add_to(model_title, menu))
            .when(both, |menu| menu.separator())
            .when_some(self.effort, |menu, effort| {
                effort.add_to(effort_title, menu)
            })
            .into_any_element()
    }
}
