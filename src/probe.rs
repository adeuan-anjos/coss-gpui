//! Medidas das partes dos componentes, para os portões de geometria e de
//! comportamento da documentação (infraestrutura, não é componente).
//!
//! Desligado (o padrão, e sempre num aplicativo), [`here`] não devolve nada
//! e nada é medido. Ligado ([`enable`], pela documentação com
//! `COSS_DOCS_PROBE`), cada parte marcada grava a cada quadro a caixa, os
//! raios dos cantos, um valor numérico do estado (posição do áudio, botão
//! carregando) e o tipo, com a chave `id-do-componente/parte`. O verificador
//! da documentação (`docs/src/contracts.rs`) confere as regras de desenho
//! sobre essas medidas e os roteiros clicam e conferem estados por elas.
//!
//! A parte se marca por dentro: um filho `absolute inset-0` do elemento
//! `relative` que ela é, sem mudar o layout.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;

use crate::kit::{
    AnyElement, Bounds, Corners, ElementId, IntoElement, Pixels, Styled as _, canvas, px,
};

/// Uma parte medida no último quadro.
#[derive(Clone, Debug)]
pub struct Part {
    /// `id-do-componente/parte`.
    pub key: String,
    /// O papel da parte nas regras (`bubble`, `media`, `lead`, `body`,
    /// `trail`, `action`, `progress`, ...).
    pub kind: &'static str,
    pub bounds: Bounds<Pixels>,
    pub corners: Corners<Pixels>,
    /// Estado que os roteiros conferem (`None` sem estado).
    pub value: Option<f32>,
}

thread_local! {
    static ENABLED: Cell<bool> = const { Cell::new(false) };
    static PARTS: RefCell<BTreeMap<String, Part>> = const { RefCell::new(BTreeMap::new()) };
}

/// Liga as medidas (a documentação, nos portões).
pub fn enable() {
    ENABLED.with(|on| on.set(true));
}

pub fn enabled() -> bool {
    ENABLED.with(Cell::get)
}

/// As partes medidas até agora, pela chave.
pub fn parts() -> Vec<Part> {
    PARTS.with(|parts| parts.borrow().values().cloned().collect())
}

/// Esquece as medidas (antes de um quadro novo que deve medir tudo de novo).
pub fn clear() {
    PARTS.with(|parts| parts.borrow_mut().clear());
}

/// A chave de uma parte de um componente.
pub fn key(id: &ElementId, part: &str) -> String {
    format!("{id}/{part}")
}

/// O filho que mede o elemento `relative` em que é posto, ou nada com as
/// medidas desligadas (use em `.children(..)`).
pub fn here(
    key: impl FnOnce() -> String,
    kind: &'static str,
    corners: Corners<Pixels>,
    value: Option<f32>,
) -> Option<AnyElement> {
    if !enabled() {
        return None;
    }
    let key = key();
    Some(
        canvas(
            move |bounds, _, _| {
                PARTS.with(|parts| {
                    parts.borrow_mut().insert(
                        key.clone(),
                        Part {
                            key: key.clone(),
                            kind,
                            bounds,
                            corners,
                            value,
                        },
                    )
                });
            },
            |_, _, _, _| {},
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .into_any_element(),
    )
}

/// Cantos retos (parte sem raio que importe às regras).
pub fn square() -> Corners<Pixels> {
    Corners::all(px(0.))
}
