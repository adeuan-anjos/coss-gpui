//! ContextMenu — `apps/ui/registry/default/ui/context-menu.tsx` do coss ui.
//!
//! As classes do `context-menu.tsx` são as do `menu.tsx`, parte por parte
//! (`ContextMenuPopup` = `MenuPopup`, `ContextMenuItem` = `MenuItem`, o
//! mesmo para `LinkItem`, `CheckboxItem` e `variant="switch"`, `RadioItem`,
//! `GroupLabel`, `Separator`, `Shortcut`, `SubTrigger` e `SubPopup`), e o
//! popup tem os mesmos padrões (`side="bottom"`, `align="center"`,
//! `sideOffset={4}`). O ContextMenu usa então as linhas, o popup, o teclado
//! e os submenus do [`crate::Menu`] portado; o que muda é o
//! `ContextMenu.Trigger` do Base UI:
//!
//! - um `<div>` (bloco) em volta do conteúdo, sem `data-pressed`;
//! - abre com o botão direito (`contextmenu`), no ponto do clique: o menu se
//!   posiciona contra uma caixa de tamanho zero no ponteiro (`anchor`
//!   virtual), centrado nele e 4 px abaixo;
//! - modal, como o Menu: o fundo cobre a janela; um clique fora (com
//!   qualquer botão) só fecha;
//! - aberto pelo ponteiro, nada fica destacado; ↓ destaca o primeiro item,
//!   Esc fecha;
//! - a tecla Menu e Shift+F10, com o foco em algo dentro do gatilho, abrem com o
//!   primeiro item destacado. De um `ContextMenu` dentro do outro, abre o mais
//!   perto do foco. O menu sai do centro da parte do gatilho que está à vista:
//!   o Chrome usa o elemento focado, mas o GPUI não diz a caixa dele. Numa
//!   lista, um `ContextMenu` por linha põe o menu na linha.
//!
//! Not ported: abrir com o toque longo (`LONG_PRESS_DELAY` de 500 ms do
//! `ContextMenuTrigger`) e soltar o botão sobre um item depois do toque
//! longo, porque o GPUI no Windows não tem toque.
//!
//! ```ignore
//! ContextMenu::new("file", div().child("Right click here"))
//!     .item(MenuItem::new("Back"))
//!     .item(MenuItem::new("Forward"))
//!     .separator()
//!     .item(MenuItem::new("Reload"));
//! ```

use crate::kit::{App, ElementId, IntoElement, RenderOnce, SharedString, Window};
use crate::menu::{Menu, MenuCheckboxItem, MenuItem, MenuOpener, MenuRadioGroup, MenuSub};

/// ContextMenu (`ContextMenu.Root` + `ContextMenuTrigger` + `ContextMenuPopup`).
#[derive(IntoElement)]
pub struct ContextMenu {
    menu: Menu,
}

impl ContextMenu {
    /// `id` e o conteúdo sobre o qual o clique direito abre o menu.
    pub fn new(id: impl Into<ElementId>, trigger: impl IntoElement) -> Self {
        Self {
            menu: Menu::new(id, trigger).context_trigger(),
        }
    }

    /// Quem abre é `opener`, e não um clique no conteúdo.
    pub(crate) fn opener(mut self, opener: &MenuOpener) -> Self {
        self.menu = self.menu.opener(opener);
        self
    }

    /// ContextMenuItem (ContextMenuLinkItem com [`MenuItem::href`]).
    pub fn item(mut self, item: MenuItem) -> Self {
        self.menu = self.menu.item(item);
        self
    }

    /// ContextMenuCheckboxItem.
    pub fn checkbox(mut self, item: MenuCheckboxItem) -> Self {
        self.menu = self.menu.checkbox(item);
        self
    }

    /// ContextMenuRadioGroup.
    pub fn radio_group(mut self, group: MenuRadioGroup) -> Self {
        self.menu = self.menu.radio_group(group);
        self
    }

    /// ContextMenuGroupLabel.
    pub fn label(mut self, text: impl Into<SharedString>) -> Self {
        self.menu = self.menu.label(text);
        self
    }

    /// ContextMenuGroupLabel recuado (`inset`).
    pub fn inset_label(mut self, text: impl Into<SharedString>) -> Self {
        self.menu = self.menu.inset_label(text);
        self
    }

    /// ContextMenuSeparator.
    pub fn separator(mut self) -> Self {
        self.menu = self.menu.separator();
        self
    }

    /// ContextMenuSub (`ContextMenuSubTrigger` + `ContextMenuSubPopup`).
    pub fn submenu(mut self, sub: MenuSub) -> Self {
        self.menu = self.menu.submenu(sub);
        self
    }

    /// `onOpenChange` do `ContextMenu.Root`.
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.menu = self.menu.on_open_change(handler);
        self
    }

    /// Começa aberto (`defaultOpen`), no centro do conteúdo.
    pub fn default_open(mut self, open: bool) -> Self {
        self.menu = self.menu.default_open(open);
        self
    }

    /// Largura fixa do popup (padrão: o conteúdo, no mínimo 128 px).
    pub fn width(mut self, width: f32) -> Self {
        self.menu = self.menu.width(width);
        self
    }
}

impl RenderOnce for ContextMenu {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        self.menu
    }
}
