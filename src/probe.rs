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
    AnyElement, Bounds, Corners, ElementId, IntoElement, ParentElement as _, Pixels, Styled as _,
    canvas, px,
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
    /// A camada modal em que a parte foi desenhada: quantos popups modais
    /// (`modal-popup`, o próprio incluído) vieram antes dela no quadro
    /// ([`layer`]). 0 é a janela; o que um modal abre por cima dele (um menu)
    /// fica na camada dele ou acima.
    pub layer: u32,
}

thread_local! {
    /// A parte de cada chave recortada pelo que a cobre (rolagem, janela).
    static CLIPS: RefCell<BTreeMap<String, Bounds<Pixels>>> = const { RefCell::new(BTreeMap::new()) };
    static ENABLED: Cell<bool> = const { Cell::new(false) };
    static PARTS: RefCell<BTreeMap<String, Part>> = const { RefCell::new(BTreeMap::new()) };
    /// Quantos quadros mediram tudo de novo ([`clear`]): os roteiros esperam
    /// o próximo quadro em vez de um tempo fixo.
    static FRAME: Cell<u64> = const { Cell::new(0) };
    /// A camada modal corrente do quadro ([`layer`]) e se o quadro já
    /// pintou (o `prepaint` seguinte começa outro e volta à camada 0).
    static LAYER: Cell<(u32, bool)> = const { Cell::new((0, false)) };
    /// Todo quadro desenhado desde [`record_frames`] (`None`: não grava).
    static FRAMES: RefCell<Option<Vec<Frame>>> = const { RefCell::new(None) };
}

/// Um quadro inteiro: o que cada parte media quando ele foi desenhado.
#[derive(Clone, Debug)]
pub struct Frame {
    pub parts: BTreeMap<String, Part>,
    /// A área à vista de cada parte ([`visible`]).
    pub clips: BTreeMap<String, Bounds<Pixels>>,
}

/// Começa a guardar **todo** quadro desenhado, a partir do que está na tela.
/// Uma amostra a cada 16 ms perde o defeito de um quadro só (o campo que
/// encolhe e volta entre duas amostras); aqui nenhum desenho escapa.
pub fn record_frames() {
    FRAMES.with(|frames| *frames.borrow_mut() = Some(Vec::new()));
}

/// Os quadros desde [`record_frames`], do que estava na tela ao último, e
/// para de gravar.
pub fn take_frames() -> Vec<Frame> {
    keep_frame();
    FRAMES.with(|frames| frames.borrow_mut().take().unwrap_or_default())
}

/// Guarda o quadro que acabou de ser desenhado (nada sem gravação).
fn keep_frame() {
    FRAMES.with(|frames| {
        let mut frames = frames.borrow_mut();
        let Some(frames) = frames.as_mut() else {
            return;
        };
        let parts = PARTS.with(|parts| parts.borrow().clone());
        if !parts.is_empty() {
            let clips = CLIPS.with(|clips| clips.borrow().clone());
            frames.push(Frame { parts, clips });
        }
    });
}

/// A camada modal corrente, lida no `prepaint` (que segue a ordem da árvore,
/// com as camadas por cima depois): quantos popups modais já se mediram
/// neste quadro. O primeiro `prepaint` depois de uma pintura começa do 0.
pub(crate) fn layer() -> u32 {
    LAYER.with(|l| {
        let (n, painted) = l.get();
        if painted {
            l.set((0, false));
            0
        } else {
            n
        }
    })
}

/// Marca que o quadro pintou (o `paint` das medidas).
pub(crate) fn painted() {
    LAYER.with(|l| l.set((l.get().0, true)));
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

/// Quantos quadros começaram a medir tudo de novo ([`clear`]).
pub fn frame() -> u64 {
    FRAME.with(Cell::get)
}

/// Esquece as medidas (antes de um quadro novo que deve medir tudo de novo).
pub fn clear() {
    keep_frame();
    FRAME.with(|frame| frame.set(frame.get() + 1));
    PARTS.with(|parts| parts.borrow_mut().clear());
    CLIPS.with(|clips| clips.borrow_mut().clear());
    // A marca de gesto também é do quadro: uma parte que perdeu o tratador
    // (o documento baixando) não fica interativa por ter sido antes.
    INTERACTIVE.with(|set| set.borrow_mut().clear());
}

/// A área da parte que está à vista no último quadro: a caixa recortada
/// pelas áreas de rolagem em volta (vazia se ela está fora delas).
pub fn visible(part: &Part) -> Bounds<Pixels> {
    CLIPS
        .with(|clips| clips.borrow().get(&part.key).copied())
        .unwrap_or(part.bounds)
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
            move |bounds, window, _| {
                // A área à vista: a caixa recortada pelas rolagens em volta.
                let clip = window.content_mask().bounds.intersect(&bounds);
                CLIPS.with(|clips| clips.borrow_mut().insert(key.clone(), clip));
                let mut layer = layer();
                if kind == "modal-popup" {
                    layer += 1;
                    LAYER.with(|l| l.set((layer, false)));
                }
                PARTS.with(|parts| {
                    parts.borrow_mut().insert(
                        key.clone(),
                        Part {
                            key: key.clone(),
                            kind,
                            bounds,
                            corners,
                            value,
                            layer,
                        },
                    )
                });
            },
            |_, _, _, _| painted(),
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

thread_local! {
    /// As chaves das partes que respondem a um gesto (clique, arraste, hover).
    static INTERACTIVE: RefCell<std::collections::BTreeSet<String>> =
        const { RefCell::new(std::collections::BTreeSet::new()) };
}

/// Como [`here`], para uma parte que responde a um gesto (um botão, a onda do
/// áudio, a citação, a mensagem que mostra a barra no hover). O portão
/// reprova uma página que desenha uma parte interativa de um tipo que nenhum
/// roteiro exercitou: marque aqui, junto do tratador, toda parte com gesto.
pub fn here_interactive(
    key: impl FnOnce() -> String,
    kind: &'static str,
    corners: Corners<Pixels>,
    value: Option<f32>,
) -> Option<AnyElement> {
    if !enabled() {
        return None;
    }
    let key = key();
    INTERACTIVE.with(|set| set.borrow_mut().insert(key.clone()));
    here(move || key, kind, corners, value)
}

/// A parte responde a um gesto ([`here_interactive`]).
pub fn is_interactive(part: &Part) -> bool {
    INTERACTIVE.with(|set| set.borrow().contains(&part.key))
}

/// Mede um elemento que não aceita filhos (um botão, um interruptor): com as
/// medidas ligadas, um invólucro `relative flex` do tamanho dele; desligadas,
/// o próprio elemento, sem invólucro (o layout de um aplicativo não muda).
pub fn wrap(
    element: impl IntoElement,
    key: impl FnOnce() -> String,
    kind: &'static str,
    value: Option<f32>,
    interactive: bool,
) -> AnyElement {
    if !enabled() {
        return element.into_any_element();
    }
    let probe = if interactive {
        here_interactive(key, kind, square(), value)
    } else {
        here(key, kind, square(), value)
    };
    crate::kit::div()
        .relative()
        .flex()
        .flex_none()
        .child(element)
        .children(probe)
        .into_any_element()
}

thread_local! {
    static NOTES: Cell<u64> = const { Cell::new(0) };
}

/// Um aviso entregue ao aplicativo por um exemplo que não tem o que fazer
/// com ele (a documentação "abre" uma foto sem visualizador). Os roteiros
/// contam o aviso como efeito do gesto; um aplicativo não deve usar isto no
/// lugar do efeito de verdade: um gesto sem tratador fica sem marcação.
pub fn note(_what: &str) {
    NOTES.with(|n| n.set(n.get() + 1));
}

/// Quantos avisos ([`note`]) já houve.
pub fn notes() -> u64 {
    NOTES.with(Cell::get)
}

/// Mede uma parte desenhada direto na pintura (a barra de rolagem, que não é
/// um elemento com filhos): o mesmo que [`here`]/[`here_interactive`], com a
/// caixa já em coordenadas da janela.
pub fn record(
    key: String,
    kind: &'static str,
    bounds: Bounds<Pixels>,
    value: Option<f32>,
    interactive: bool,
    window: &crate::kit::Window,
) {
    if !enabled() {
        return;
    }
    if interactive {
        INTERACTIVE.with(|set| set.borrow_mut().insert(key.clone()));
    }
    let clip = window.content_mask().bounds.intersect(&bounds);
    CLIPS.with(|clips| clips.borrow_mut().insert(key.clone(), clip));
    PARTS.with(|parts| {
        parts.borrow_mut().insert(
            key.clone(),
            Part {
                key,
                kind,
                bounds,
                corners: square(),
                value,
                layer: layer(),
            },
        )
    });
}

/// A caixa de layout do elemento pai na cena desenhada (só no laço sem
/// janela, recurso `headless`; `None` fora dele): borda transparente e
/// contêiner sem fundo, que o GPUI não pinta e a lei do design precisa
/// conhecer ([`crate::painted::layout_box`]). Filho `absolute inset-0`.
pub fn layout_box(border: [f32; 4]) -> Option<AnyElement> {
    #[cfg(feature = "headless")]
    {
        Some(crate::painted::layout_box(border))
    }
    #[cfg(not(feature = "headless"))]
    {
        let _ = border;
        None
    }
}
