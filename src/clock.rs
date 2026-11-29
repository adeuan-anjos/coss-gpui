//! Relógio das animações em loop (`animate-skeleton`, pontos de "digitando").
//!
//! Não existe no coss ui: no navegador, a ferramenta de comparação pausa e
//! adianta as animações CSS (`Animation.currentTime`); aqui, ela congela este
//! relógio e o põe no mesmo instante (passo `clock` do roteiro da
//! documentação). Fora dos testes ele é o `Instant::now()`.

use std::cell::Cell;
use std::time::Instant;

thread_local! {
    static FROZEN: Cell<Option<Instant>> = const { Cell::new(None) };
}

/// O instante atual das animações em loop.
pub fn now() -> Instant {
    FROZEN.with(Cell::get).unwrap_or_else(Instant::now)
}

/// Congela o relógio em `at` (`None` volta ao tempo real). Só para
/// ferramentas de teste visual; peça um quadro depois (`Window::refresh`).
pub fn freeze(at: Option<Instant>) {
    FROZEN.with(|frozen| frozen.set(at));
}
