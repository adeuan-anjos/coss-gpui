//! Peças repetidas pelos exemplos das páginas.

use std::sync::Arc;

use coss_gpui::kit::{
    Context, Div, Entity, Image, ImageFormat, ImageSource, Styled as _, Window, div, px,
};
use coss_gpui::{InputState, TextareaState};

use crate::app::DocsApp;

/// Estado de um campo de uma linha guardado no elemento `id`.
pub fn input(
    id: &'static str,
    placeholder: &'static str,
    window: &mut Window,
    cx: &mut Context<DocsApp>,
) -> Entity<InputState> {
    window.use_keyed_state(id, cx, move |window, cx| {
        let state = InputState::new(window, cx).placeholder(placeholder);
        if focused(id) {
            state.focus(window, cx);
        }
        state
    })
}

/// Estado de um campo de uma linha com valor inicial.
pub fn input_with_value(
    id: &'static str,
    value: &'static str,
    window: &mut Window,
    cx: &mut Context<DocsApp>,
) -> Entity<InputState> {
    window.use_keyed_state(id, cx, move |window, cx| {
        InputState::new(window, cx).default_value(value)
    })
}

/// Estado de um campo de várias linhas (cresce com o texto, como o original).
pub fn textarea(
    id: &'static str,
    placeholder: &'static str,
    window: &mut Window,
    cx: &mut Context<DocsApp>,
) -> Entity<TextareaState> {
    window.use_keyed_state(id, cx, move |window, cx| {
        coss_gpui::textarea_state(window, cx).placeholder(placeholder)
    })
}

/// Fonte monoespaçada da documentação (o `font-mono` do coss é a Paper Mono,
/// ainda não embutida).
pub const MONO: &str = "Cascadia Mono";

/// `flex items-center gap-N`.
pub fn row(gap: f32) -> Div {
    div().flex().items_center().gap(px(gap))
}

/// `flex flex-col gap-N`.
pub fn col(gap: f32) -> Div {
    div().flex().flex_col().gap(px(gap))
}

/// Fotos ilustrativas embutidas. O site do coss usa fotos do Unsplash; a
/// documentação local não baixa nada da internet.
pub fn photo(ix: usize) -> ImageSource {
    const PHOTOS: [&[u8]; 3] = [
        include_bytes!("../../assets/photo-1.svg"),
        include_bytes!("../../assets/photo-2.svg"),
        include_bytes!("../../assets/photo-3.svg"),
    ];
    thread_local! {
        static CACHE: [Arc<Image>; 3] = PHOTOS.map(|bytes| {
            Arc::new(Image::from_bytes(ImageFormat::Svg, bytes.to_vec()))
        });
    }
    // A mesma imagem a cada quadro: o `img` guarda o carregamento por ela.
    CACHE.with(|photos| ImageSource::Image(photos[ix % photos.len()].clone()))
}

/// `COSS_DOCS_OPEN=<id>`: abre já de início o Menu, Popover ou Tooltip com esse
/// id, para conferir o visual sem precisar do mouse (também por roteiro do
/// portão sem janela, [`coss_gpui::script::var`]).
pub fn opened(id: &str) -> bool {
    coss_gpui::script::var("COSS_DOCS_OPEN").is_some_and(|value| value == id)
}

/// `COSS_DOCS_FOCUS=<id>`: foca já de início o campo com esse id de estado,
/// para conferir o anel de foco sem clicar.
pub fn focused(id: &str) -> bool {
    std::env::var("COSS_DOCS_FOCUS").is_ok_and(|value| value == id)
}

/// `useCopyToClipboard` do coss (`hooks/use-copy-to-clipboard.ts`): copia o
/// texto do campo (se não estiver vazio) e devolve se o ícone deve ser o ✓,
/// que volta ao de copiar 2 s depois. Guardado no elemento `id`.
pub struct CopyToClipboard {
    copied_at: std::rc::Rc<std::cell::Cell<Option<std::time::Instant>>>,
}

const COPIED_FOR: std::time::Duration = std::time::Duration::from_secs(2);

impl CopyToClipboard {
    pub fn new(id: &str, window: &mut Window, cx: &mut Context<DocsApp>) -> Self {
        let copied_at = window
            .use_keyed_state(format!("{id}-copied"), cx, |_, _| {
                std::rc::Rc::new(std::cell::Cell::new(None))
            })
            .read(cx)
            .clone();
        Self { copied_at }
    }

    pub fn is_copied(&self) -> bool {
        self.copied_at
            .get()
            .is_some_and(|at| at.elapsed() < COPIED_FOR)
    }

    /// O `onClick`: copia o valor atual de `state` e redesenha ao fim dos 2 s.
    pub fn handler(
        &self,
        state: Entity<InputState>,
    ) -> impl Fn(&coss_gpui::kit::ClickEvent, &mut Window, &mut coss_gpui::kit::App) + 'static {
        let copied_at = self.copied_at.clone();
        move |_, window, cx| {
            let text = state.read(cx).value().to_string();
            if text.is_empty() {
                return;
            }
            cx.write_to_clipboard(coss_gpui::kit::ClipboardItem::new_string(text));
            copied_at.set(Some(std::time::Instant::now()));
            window.refresh();
            let handle = window.window_handle();
            cx.spawn(async move |cx| {
                cx.background_executor().timer(COPIED_FOR).await;
                handle.update(cx, |_, window, _| window.refresh()).ok();
            })
            .detach();
        }
    }
}

/// Exemplo ainda não portado de um esqueleto de `tools/dev.ps1 new`: só o nome
/// do particle. Sem esqueleto em porte, nada o usa.
#[allow(dead_code)]
pub fn pending(particle: &'static str) -> coss_gpui::kit::AnyElement {
    use coss_gpui::kit::{IntoElement as _, ParentElement as _};
    div()
        .child(format!("{particle}: not ported yet"))
        .into_any_element()
}
