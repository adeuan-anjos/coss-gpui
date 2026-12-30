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
    /// Testes sem janela: o relógio simulado do executor do GPUI.
    static SOURCE: std::cell::RefCell<Option<Box<dyn Fn() -> Instant>>> =
        const { std::cell::RefCell::new(None) };
}

/// O instante de agora para transições e animações (entrada da resposta,
/// rolagem até a citação, desbotar da barra). Fora dos testes sem janela é
/// o `Instant::now()`: nada muda na tela; num teste com o relógio simulado
/// do GPUI ([`set_source`]), as animações andam com ele.
pub fn instant() -> Instant {
    SOURCE
        .with(|source| source.borrow().as_ref().map(|f| f()))
        .unwrap_or_else(Instant::now)
}

/// Quanto tempo passou desde `at` ([`instant`] menos `at`, nunca negativo).
pub fn since(at: Instant) -> std::time::Duration {
    instant().saturating_duration_since(at)
}

/// Só para testes sem janela: de onde vem o [`instant`] (o
/// `background_executor().now()` do contexto de teste); `None` volta ao
/// relógio real.
pub fn set_source(source: Option<Box<dyn Fn() -> Instant>>) {
    SOURCE.with(|slot| *slot.borrow_mut() = source);
}

/// O instante atual das animações em loop.
pub fn now() -> Instant {
    FROZEN.with(Cell::get).unwrap_or_else(instant)
}

/// O instante em que o relógio das animações em loop está congelado, se está.
pub(crate) fn frozen() -> Option<Instant> {
    FROZEN.with(Cell::get)
}

/// Congela o relógio em `at` (`None` volta ao tempo real). Só para
/// ferramentas de teste visual; peça um quadro depois (`Window::refresh`).
pub fn freeze(at: Option<Instant>) {
    FROZEN.with(|frozen| frozen.set(at));
}
