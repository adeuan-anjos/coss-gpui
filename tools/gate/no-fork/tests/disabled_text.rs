//! O texto de um campo desabilitado no GPUI oficial: o editor do Kit o apaga
//! pela metade, e a moldura já esmaece o campo inteiro
//! (`coss_gpui::engine::undimmed`). Desenha os campos numa janela fora da tela
//! e lê a tinta de volta.

#[path = "../../../../docs/src/offscreen.rs"]
#[allow(dead_code)]
mod offscreen;

use std::time::Duration;

use coss_gpui::kit::*;
use coss_gpui::*;

/// Um bloco cheio: a tinta tem a cor do texto. Um só, porque os vizinhos se
/// sobrepõem e somam.
const TEXT: &str = "█";
const HEIGHT: f32 = 120.;
const FIELDS: [&str; 4] = ["Input", "placeholder", "Textarea", "NumberField"];

struct Fields {
    input: Entity<InputState>,
    empty: Entity<InputState>,
    area: Entity<TextareaState>,
}

impl Render for Fields {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let blocks = NumberFormat::custom(|_| TEXT.into(), |_| None);
        let fields = [
            Input::new(&self.input).disabled(true).into_any_element(),
            Input::new(&self.empty).disabled(true).into_any_element(),
            Textarea::new(&self.area).disabled(true).into_any_element(),
            NumberField::new("number")
                .value(Some(1.))
                .format(blocks)
                .disabled(true)
                .into_any_element(),
        ];
        div()
            .size_full()
            .bg(white())
            .font_family("Segoe UI")
            .children(fields.map(|field| div().h(px(HEIGHT)).w(px(300.)).p(px(16.)).child(field)))
    }
}

fn main() {
    coss_gpui::kit::application().run(|cx: &mut App| {
        coss_gpui::kit::init(cx);
        coss_gpui::init(cx);
        Theme::set_dark(false, cx);
        let title = format!("coss-gpui-disabled-{}", std::process::id());
        let options = WindowOptions {
            focus: false,
            window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                point(px(0.), px(0.)),
                size(px(1.), px(1.)),
            ))),
            titlebar: Some(TitlebarOptions {
                title: Some(title.clone().into()),
                ..Default::default()
            }),
            ..Default::default()
        };
        let window = coss_gpui::kit::open_window(options, cx, |window, cx| {
            let input = cx.new(|cx| InputState::new(window, cx).default_value(TEXT));
            let empty = cx.new(|cx| InputState::new(window, cx).placeholder(TEXT));
            let area = cx.new(|cx| TextareaState::new(window, cx).default_value(TEXT));
            cx.new(|_| Fields { input, empty, area })
        });
        cx.spawn(async move |cx| {
            let (window, _) = window.await.expect("não foi possível abrir a janela");
            offscreen::park(&title, 320., HEIGHT * FIELDS.len() as f32);
            cx.background_executor().timer(Duration::from_secs(1)).await;
            let failed = window
                .update(cx, |_, window, _| {
                    let image = window.render_to_image().expect("ler os pixels");
                    let theme = Theme::light();
                    let row = (HEIGHT * window.scale_factor()) as u32;
                    let mut failed = false;
                    for (ix, name) in FIELDS.iter().enumerate() {
                        let top = ix as u32 * row;
                        // Só onde está o bloco: os ícones dos botões e a alça da
                        // Textarea têm cor própria.
                        let area = match *name {
                            "NumberField" => 100. ..200.,
                            _ => 0. ..100.,
                        };
                        let scale = window.scale_factor();
                        let area = (area.start * scale) as u32..(area.end * scale) as u32;
                        let ink = (top..top + row)
                            .flat_map(|y| area.clone().map(move |x| (x, y)))
                            .map(|(x, y)| image.get_pixel(x, y).0[1])
                            .min()
                            .unwrap();
                        // A cor do texto (a do placeholder, 72% da apagada) com a
                        // opacidade de 64% da moldura, sobre o branco.
                        let color = match *name {
                            "placeholder" => Rgba::from(theme.muted_foreground.opacity(0.72)),
                            _ => Rgba::from(theme.foreground),
                        };
                        let want = 255. * (1. - (1. - color.g) * color.a * 0.64);
                        let ok = (f32::from(ink) - want).abs() <= 6.;
                        println!(
                            "{name}: tinta {ink}, esperada {want:.0}{}",
                            if ok { "" } else { " FALHA" }
                        );
                        failed |= !ok;
                    }
                    failed
                })
                .expect("a janela segue aberta");
            std::process::exit(i32::from(failed));
        })
        .detach();
    });
}
