//! `COSS_DOCS_SCRIPT`: os roteiros de interação da biblioteca
//! ([`coss_gpui::script`]: passos, seletores de partes, cobertura) ligados
//! às variáveis de ambiente da documentação.
//!
//! - `COSS_DOCS_SCRIPT`: um roteiro; ao terminar, a janela fecha.
//! - `COSS_DOCS_SERVE`: um roteiro por linha da entrada padrão
//!   (`tools/parity/docs-server.mjs`).
//! - `COSS_DOCS_BOUNDS`: cada `shot` grava `target/parity/NOME.bounds` com a
//!   caixa de cada exemplo (`id x y largura altura`); a comparação de pixels
//!   (`tools/parity/inkdiff.mjs`) recorta os dois lados por elas.
//! - `COSS_DOCS_SHOT_DIR`: a própria janela grava as capturas
//!   (`Window::render_to_image`, também com a janela camuflada).
//! - `COSS_DOCS_TRACE_SCROLL`: rastros de rolagem (`notch ms N`).
//!
//! O passo `reset ID` reconstrói a página com o exemplo `ID` no topo da
//! coluna ([`reveal`]).

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

use coss_gpui::kit::{AnyElement, AnyView, App, Window};
use coss_gpui::script::ScriptConfig;

pub use coss_gpui::script::trace_ms;

thread_local! {
    static TRACE_AREA: coss_gpui::kit::ScrollHandle = coss_gpui::kit::ScrollHandle::new();
    /// Exemplo do último `reset ID`.
    static REVEAL: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// Envolve um exemplo para registrar a caixa dele a cada quadro (o passo
/// `origin` e os arquivos `.bounds`).
pub fn measured(id: impl Into<String>, example: AnyElement) -> AnyElement {
    coss_gpui::script::measured(id, example)
}

/// Com `COSS_DOCS_TRACE_SCROLL`, o `ScrollHandle` da primeira área de exemplo
/// do Scroll Area, que o rastro imprime a cada quadro (`area ms offset`).
pub fn trace_area() -> Option<coss_gpui::kit::ScrollHandle> {
    std::env::var_os("COSS_DOCS_TRACE_SCROLL").map(|_| TRACE_AREA.with(Clone::clone))
}

/// Exemplo que a página põe no topo da coluna: o do último `reset ID`, ou o
/// de `COSS_DOCS_REVEAL`.
pub fn reveal() -> Option<String> {
    REVEAL
        .with(|r| r.borrow().clone())
        .or_else(|| coss_gpui::script::var("COSS_DOCS_REVEAL"))
}

/// O exemplo do `reset ID` (o portão sem janela reconstrói a página por aqui).
#[cfg(test)]
pub fn set_reveal(reveal: Option<String>) {
    REVEAL.with(|r| *r.borrow_mut() = reveal);
}

/// Constrói de novo a página da janela (o passo `reset`).
pub type BuildRoot = Rc<dyn Fn(&mut Window, &mut App) -> AnyView>;

/// Inicia o roteiro de `COSS_DOCS_SCRIPT` ou, com `COSS_DOCS_SERVE`, o
/// servidor de roteiros.
pub fn start(window: &mut Window, cx: &mut App, build: BuildRoot) {
    let bounds = std::env::var_os("COSS_DOCS_BOUNDS").is_some();
    if bounds {
        coss_gpui::script::enable_bounds();
    }
    let config = ScriptConfig {
        script: std::env::var("COSS_DOCS_SCRIPT").ok(),
        serve: std::env::var_os("COSS_DOCS_SERVE").is_some(),
        build: Some(Rc::new(move |reveal, window, cx| {
            REVEAL.with(|r| *r.borrow_mut() = reveal);
            build(window, cx)
        })),
        capture: capture(),
        grab: grab(),
        focus_at: focus_at(),
        shot_dir: std::env::var_os("COSS_DOCS_SHOT_DIR").map(PathBuf::from),
        marker_dir: PathBuf::from("target").join("parity"),
        bounds,
        trace_scroll: std::env::var_os("COSS_DOCS_TRACE_SCROLL").is_some(),
        settle: std::time::Duration::from_millis(6000),
        headless: false,
    };
    coss_gpui::script::start(window, cx, config);
}

/// Grava o último quadro da janela em PNG (`Window::render_to_image`: a cena
/// desenhada de novo numa textura, sem depender da janela estar na tela).
#[cfg(windows)]
fn capture() -> Option<coss_gpui::script::Capture> {
    Some(Rc::new(|window: &mut Window, path: &std::path::Path| {
        let image = window
            .render_to_image()
            .map_err(|e| format!("captura: {e}"))?;
        image
            .save(path)
            .map_err(|e| format!("captura {}: {e}", path.display()))
    }))
}

#[cfg(not(windows))]
fn capture() -> Option<coss_gpui::script::Capture> {
    None
}

/// O último quadro em RGBA, na memória (o passo `ink` mede a tinta nele).
#[cfg(windows)]
fn grab() -> Option<coss_gpui::script::Grab> {
    Some(Rc::new(|window: &mut Window| {
        let image = window
            .render_to_image()
            .map_err(|e| format!("captura: {e}"))?;
        Ok((image.width(), image.height(), image.into_raw()))
    }))
}

#[cfg(not(windows))]
fn grab() -> Option<coss_gpui::script::Grab> {
    None
}

/// `Window::focus_at` do GPUI modificado (só no Windows, com o recurso das
/// ferramentas visuais).
#[cfg(windows)]
pub(crate) fn focus_at() -> Option<coss_gpui::script::FocusAt> {
    Some(Rc::new(|window: &mut Window, at, cx: &mut App| {
        window.focus_at(at, cx)
    }))
}

#[cfg(not(windows))]
pub(crate) fn focus_at() -> Option<coss_gpui::script::FocusAt> {
    None
}
