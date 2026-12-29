//! O exemplo do README com o GPUI oficial, e uma amostra das peças que têm um
//! caminho próprio sem o `gpui-anjos` (rolagem, popups, campo, aviso vazio).
//! `NO_FORK_CHECK=1` desenha alguns quadros fora da tela e termina.

// A mesma saída de cena da documentação.
#[path = "../../../../docs/src/offscreen.rs"]
#[allow(dead_code)]
mod offscreen;

use coss_gpui::kit::*;
use coss_gpui::*;

thread_local! {
    /// As peças pintadas com tamanho: a janela que abre vazia reprova.
    static PAINTED: std::cell::RefCell<std::collections::BTreeSet<&'static str>> =
        const { std::cell::RefCell::new(std::collections::BTreeSet::new()) };
}
const PIECES: [&str; 5] = [
    "botão",
    "popover",
    "conteúdo do popover",
    "campo",
    "rolagem",
];

/// Envolve uma peça e anota quando ela é pintada.
fn piece(name: &'static str, element: impl IntoElement) -> Div {
    div().relative().child(element).child(
        canvas(
            |_, _, _| {},
            move |bounds, _, _, _| {
                if bounds.size.width > px(8.) && bounds.size.height > px(8.) {
                    PAINTED.with(|seen| seen.borrow_mut().insert(name));
                }
            },
        )
        .absolute()
        .inset_0(),
    )
}

struct Sample {
    text: Entity<TextareaState>,
}

impl Render for Sample {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::global(cx);
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_start()
            .gap(px(12.))
            .p(px(24.))
            .bg(theme.background)
            .text_color(theme.foreground)
            .font_family("Segoe UI")
            .child(piece(
                "botão",
                Tooltip::new(
                    "tip",
                    Button::new("download")
                        .variant(ButtonVariant::Outline)
                        .icon(IconName::Download)
                        .label("Download"),
                )
                .content("Save the file"),
            ))
            .child(piece(
                "popover",
                Popover::new("popover", Button::new("open").label("Popover"))
                    .default_open(true)
                    .content(|_, _, _| piece("conteúdo do popover", "Popover content")),
            ))
            .child(piece("campo", Textarea::new(&self.text)))
            .child(
                div().h(px(160.)).child(
                    ScrollArea::new("scroll")
                        .child(piece("rolagem", "First row"))
                        .children((0..40).map(|ix| div().child(format!("Row {ix}")))),
                ),
            )
    }
}

fn main() {
    coss_gpui::kit::application().run(|cx: &mut App| {
        coss_gpui::kit::init(cx);
        coss_gpui::init(cx);
        let check = std::env::var_os("NO_FORK_CHECK").is_some();

        let title = format!("coss-gpui-no-fork-{}", std::process::id());
        let options = WindowOptions {
            focus: !check,
            window_bounds: check.then(|| {
                // Um ponto na tela até o `park`: o GPUI oficial troca uma
                // posição fora do monitor pela padrão, à vista de todos.
                WindowBounds::Windowed(Bounds::new(point(px(0.), px(0.)), size(px(1.), px(1.))))
            }),
            titlebar: Some(TitlebarOptions {
                title: Some(title.clone().into()),
                ..Default::default()
            }),
            ..Default::default()
        };
        let window = coss_gpui::kit::open_window(options, cx, |window, cx| {
            let text = cx.new(|cx| TextareaState::new(window, cx));
            cx.new(|_| Sample { text })
        });
        if check {
            cx.spawn(async move |cx| {
                window.await.expect("não foi possível abrir a janela");
                offscreen::park(&title, 480., 560.);
                cx.background_executor()
                    .timer(std::time::Duration::from_secs(3))
                    .await;
                let missing: Vec<_> = PAINTED.with(|seen| {
                    let seen = seen.borrow();
                    PIECES.into_iter().filter(|p| !seen.contains(p)).collect()
                });
                if !missing.is_empty() {
                    eprintln!("no-fork: FALHOU, peças que não foram desenhadas: {missing:?}");
                    std::process::exit(1);
                }
                println!("no-fork: ok");
                cx.update(|cx| cx.quit());
            })
            .detach();
        } else {
            window.detach_and_log_err(cx);
        }
    });
}
