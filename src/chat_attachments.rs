//! Bandeja de anexos — **Não existe no coss ui** (extensão do coss-gpui).
//!
//! Os documentos escolhidos para enviar, acima do compositor da conversa
//! ([`crate::chat_composer::ChatComposer::above`]), antes do envio: quantos
//! são, o total, cada arquivo com o tipo, o nome e o tamanho, um botão para
//! tirar cada um e outro para desistir de todos. Não guarda a lista: recebe
//! os itens e devolve o gesto em [`ChatAttachmentTray::on_remove`] e
//! [`ChatAttachmentTray::on_cancel`].
//!
//! | Parte | Componente portado |
//! |---|---|
//! | moldura | [`crate::Frame`] (`frame.tsx`) |
//! | cabeçalho com o botão no fim | [`crate::FrameHeader::row`] (o cabeçalho do `p-frame-2`), [`crate::FrameTitle`] e [`crate::FrameDescription`] |
//! | lista | [`crate::FramePanel`] `p-0` (o painel do `p-frame-4`) com [`crate::ScrollArea`] |
//! | cada arquivo | [`crate::Item`] em [`crate::ItemGroup`] |
//! | tipo | [`crate::chat_media::document_badge`] (o quadrado do [`crate::ChatDocument`]) |
//! | tirar um, desistir de todos | [`crate::Button`] `ghost` `icon-sm` com [`crate::Tooltip`] |
//!
//! **Medidas.** Cada linha tem a altura de um [`crate::Item`] com mídia de
//! 40 px (60 px); a lista mostra até [`VISIBLE_ROWS`] linhas e meia e
//! rola depois disso (a meia linha mostra que há mais). O nome longo é
//! cortado no fim; o tipo e o tamanho ficam na linha de baixo.

use std::rc::Rc;

use crate::button::{Button, ButtonSize, ButtonVariant};
use crate::chat_media::{document_badge, document_kind};
use crate::frame::{Frame, FrameDescription, FrameHeader, FramePanel, FrameTitle};
use crate::icon::IconName;
use crate::item::{Item, ItemContent, ItemGroup, ItemMedia};
use crate::kit::{
    AnyElement, App, ElementId, IntoElement, ParentElement as _, RenderOnce, SharedString,
    Styled as _, Window, div, px,
};
use crate::scroll_area::ScrollArea;
use crate::tooltip::Tooltip;

/// Linhas visíveis antes de rolar (mais meia linha).
pub const VISIBLE_ROWS: f32 = 3.;
/// A altura de um [`Item`] com mídia de 40 px (`py-2.5` + 40).
pub const ROW_HEIGHT: f32 = 60.;

/// Um arquivo da bandeja.
#[derive(Clone, Debug)]
pub struct ChatAttachment {
    /// Identifica a linha (o caminho, por exemplo): o foco e as sondas
    /// seguem o arquivo, não a posição.
    pub key: SharedString,
    pub name: SharedString,
    /// O tamanho já escrito ("2,4 MB").
    pub size: SharedString,
    /// O tipo no quadrado e nos detalhes (padrão: a extensão do nome).
    pub kind: SharedString,
}

impl ChatAttachment {
    pub fn new(
        key: impl Into<SharedString>,
        name: impl Into<SharedString>,
        size: impl Into<SharedString>,
    ) -> Self {
        let name = name.into();
        Self {
            key: key.into(),
            kind: document_kind(&name),
            name,
            size: size.into(),
        }
    }

    pub fn kind(mut self, kind: impl Into<SharedString>) -> Self {
        self.kind = kind.into();
        self
    }

    /// "2,4 MB · PDF".
    fn details(&self) -> SharedString {
        [self.size.as_ref(), self.kind.as_ref()]
            .into_iter()
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join(" · ")
            .into()
    }
}

/// Os textos dos botões (o padrão é em inglês).
#[derive(Clone, Debug)]
pub struct ChatAttachmentLabels {
    /// Desistir de todos.
    pub cancel: SharedString,
    /// Tirar um; `{}` é o nome do arquivo.
    pub remove: SharedString,
}

impl Default for ChatAttachmentLabels {
    fn default() -> Self {
        Self {
            cancel: "Cancel".into(),
            remove: "Remove {}".into(),
        }
    }
}

type OnRemove = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;
type OnCancel = Rc<dyn Fn(&mut Window, &mut App)>;

/// A bandeja dos arquivos escolhidos, antes do envio.
#[derive(IntoElement)]
pub struct ChatAttachmentTray {
    id: ElementId,
    title: SharedString,
    description: Option<SharedString>,
    items: Vec<ChatAttachment>,
    labels: ChatAttachmentLabels,
    on_remove: Option<OnRemove>,
    on_cancel: Option<OnCancel>,
}

impl ChatAttachmentTray {
    /// `title`: quantos são ("2 documents"), escrito pelo app.
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            description: None,
            items: Vec::new(),
            labels: ChatAttachmentLabels::default(),
            on_remove: None,
            on_cancel: None,
        }
    }

    /// A linha de baixo do cabeçalho (o total, um aviso).
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn item(mut self, item: ChatAttachment) -> Self {
        self.items.push(item);
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item = ChatAttachment>) -> Self {
        self.items.extend(items);
        self
    }

    pub fn labels(mut self, labels: ChatAttachmentLabels) -> Self {
        self.labels = labels;
        self
    }

    /// Tirar um arquivo: recebe a `key` dele ([`ChatAttachment::key`]), não
    /// a posição (a lista pode mudar entre o quadro e o clique).
    pub fn on_remove(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_remove = Some(Rc::new(handler));
        self
    }

    /// Desistir de todos.
    pub fn on_cancel(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_cancel = Some(Rc::new(handler));
        self
    }
}

/// Um botão de ícone `ghost` `icon-sm` com a dica e a sonda do gesto.
fn icon_button(
    id: ElementId,
    key: String,
    kind: &'static str,
    label: SharedString,
    enabled: bool,
    on_click: impl Fn(&mut Window, &mut App) + 'static,
) -> AnyElement {
    let tip: ElementId = (id.clone(), "tip").into();
    let button = Button::new(id)
        .variant(ButtonVariant::Ghost)
        .size(ButtonSize::IconSm)
        .icon(IconName::X)
        .disabled(!enabled)
        .accessibility_label(label.clone())
        .on_click(move |_, window, cx| on_click(window, cx));
    let measured = crate::probe::wrap(button, || key, kind, None, enabled);
    Tooltip::new(tip, measured)
        .content(label)
        .into_any_element()
}

impl RenderOnce for ChatAttachmentTray {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            title,
            description,
            items,
            labels,
            on_remove,
            on_cancel,
        } = self;
        let count = items.len();
        let mut group = ItemGroup::new((id.clone(), "list")).gap(0.);
        for (index, item) in items.iter().enumerate() {
            let remove = on_remove.clone();
            let key = item.key.clone();
            let label: SharedString = labels.remove.replace("{}", &item.name).into();
            let row_id = ElementId::from((id.clone(), item.key.clone()));
            group = group.item(
                Item::new(row_id.clone())
                    .media(ItemMedia::new(document_badge(
                        (row_id.clone(), "kind"),
                        &item.kind,
                        cx,
                    )))
                    .content(
                        ItemContent::new()
                            .title(item.name.clone())
                            .description(item.details()),
                    )
                    .action(icon_button(
                        (row_id, "remove").into(),
                        crate::probe::key(&id, &format!("remove-{index}")),
                        "attachment-remove",
                        label,
                        remove.is_some(),
                        move |window, cx| {
                            if let Some(remove) = &remove {
                                remove(&key, window, cx);
                            }
                        },
                    )),
            );
        }
        let cancel = icon_button(
            (id.clone(), "cancel").into(),
            crate::probe::key(&id, "cancel"),
            "attachment-cancel",
            labels.cancel.clone(),
            on_cancel.is_some(),
            move |window, cx| {
                if let Some(cancel) = &on_cancel {
                    cancel(window, cx);
                }
            },
        );
        // O título na coluna do quadrado do tipo e o botão de desistir na
        // coluna dos botões de tirar: o `px-2` do cabeçalho mais `px-1`
        // (16 px da borda da moldura; o Item fica a 17, depois da borda
        // de 1 px do painel).
        let heading = div()
            .flex()
            .flex_col()
            .min_w_0()
            .px(px(4.)) // gpui: extensão (px-1: título na coluna do selo do tipo)
            .child(FrameTitle::new(title))
            .children(description.map(FrameDescription::new));
        let list = ScrollArea::new((id.clone(), "scroll"))
            .vertical(true)
            .max_height((VISIBLE_ROWS + 0.5) * ROW_HEIGHT) // gpui: extensão (3 linhas e meia à vista)
            .child(group);
        div()
            .relative()
            .w_full()
            .child(
                Frame::new()
                    .header(
                        FrameHeader::new()
                            .row()
                            .child(heading)
                            // gpui: extensão (pr-1: desistir na coluna dos botões de tirar)
                            .child(div().pr(px(4.)).child(cancel)),
                    )
                    .panel(FramePanel::new().padding(0.).child(list)),
            )
            .children(crate::probe::here(
                || crate::probe::key(&id, "tray"),
                "attachment-tray",
                crate::probe::square(),
                Some(count as f32),
            ))
    }
}

#[cfg(test)]
mod tests {
    use super::ChatAttachment;

    #[test]
    fn details_join_size_and_kind() {
        let item = ChatAttachment::new("a", "Relatório final.pdf", "2,4 MB");
        assert_eq!(item.details().as_ref(), "2,4 MB · PDF");
        let bare = ChatAttachment::new("b", "LEIAME", "1 KB");
        assert_eq!(bare.details().as_ref(), "1 KB");
    }
}
