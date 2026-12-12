//! AlertDialog — `apps/ui/registry/default/ui/alert-dialog.tsx` do coss ui.
//!
//! As mesmas classes do [`crate::Dialog`] (`DialogBackdrop`,
//! `DialogViewport`, `DialogPopup`, título, descrição, rodapé `default`);
//! muda o comportamento do Base UI: o clique fora não fecha (Esc fecha), e
//! não há o X.
//!
//! | Parte | Classes do coss | Aqui |
//! |---|---|---|
//! | `AlertDialogHeader` | `flex flex-col gap-2 p-6 text-center max-sm:pb-4 sm:text-left` | o `DialogHeader` (à esquerda no desktop) |
//! | `AlertDialogFooter` | `flex flex-col-reverse gap-2 px-6 sm:flex-row sm:justify-end sm:rounded-b-[calc(var(--radius-2xl)-1px)]`, `border-t bg-muted/72 py-4` (default) | o `DialogFooter` |
//!
//! - Not ported: o rodapé `bare` do AlertDialog (`pb-6` sem `pt`); o do Dialog tem `pt-4`.
//! - Not ported: `max-sm:pb-4`, `text-center` e `bottomStickOnMobile` (só abaixo de `sm`).

use crate::dialog::DialogPopup;
use crate::kit::{IntoElement, StyleRefinement, Styled};

pub use crate::dialog::{
    Dialog as AlertDialog, DialogChangeReason as AlertDialogChangeReason,
    DialogClose as AlertDialogClose, DialogDescription as AlertDialogDescription,
    DialogFooter as AlertDialogFooter, DialogHandle as AlertDialogHandle,
    DialogHeader as AlertDialogHeader, DialogTitle as AlertDialogTitle,
    DialogTrigger as AlertDialogTrigger,
};

/// `AlertDialogPopup`: o popup do Dialog sem o X e sem fechar no clique fora.
pub struct AlertDialogPopup(DialogPopup);

impl Default for AlertDialogPopup {
    fn default() -> Self {
        Self::new()
    }
}

impl AlertDialogPopup {
    pub fn new() -> Self {
        Self(
            DialogPopup::new()
                .show_close_button(false)
                .dismissible(false),
        )
    }

    pub fn header(self, header: AlertDialogHeader) -> Self {
        Self(self.0.header(header))
    }

    pub fn footer(self, footer: AlertDialogFooter) -> Self {
        Self(self.0.footer(footer))
    }

    pub fn child(self, child: impl IntoElement) -> Self {
        Self(self.0.child(child))
    }
}

impl From<AlertDialogPopup> for DialogPopup {
    fn from(popup: AlertDialogPopup) -> Self {
        popup.0
    }
}

impl Styled for AlertDialogPopup {
    fn style(&mut self) -> &mut StyleRefinement {
        self.0.style()
    }
}
