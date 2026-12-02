//! Prova da textura externa do fork do GPUI (correção 33 do gpui-anjos):
//! uma textura BGRA8 criada no mesmo dispositivo D3D11 do renderer, com
//! quatro quadrantes de cores conhecidas, desenhada pelo elemento `surface`
//! numa janela real fora da tela (camuflada), pelo WARP (rasterizador de
//! software), e lida de volta pela CPU com `Window::render_to_image`.
//!
//! O que se prova, em pixels:
//! - os quadrantes nas posições certas (amostragem e orientação);
//! - o recorte do pai (`overflow_hidden`) corta a textura;
//! - os cantos arredondados mostram o que foi pintado antes;
//! - ordem de pintura: o que vem antes fica embaixo, o que vem depois
//!   (um quadrado e um `Button` do coss) fica por cima;
//! - opacidade: dentro de um pai com opacidade zero, a textura some;
//! - vida útil: trocada a textura, o GPUI solta a antiga (o `Arc` e as
//!   referências COM do renderer) em poucos quadros; sem nenhuma superfície
//!   na cena, solta todas no quadro seguinte;
//! - bordas: ampliada, a textura não mistura a margem além da imagem nem
//!   a borda oposta;
//! - reciclagem: a mesma textura reescrita (o slot reaproveitado de um pool)
//!   aparece com o conteúdo novo.
//!
//! Sem janela visível: `GPUI_WINDOWS_CLOAKED` e `GPUI_D3D11_WARP`.

#[cfg(not(windows))]
fn main() {}

#[cfg(windows)]
fn main() {
    windows_test::run();
}

#[cfg(windows)]
mod windows_test {
    use coss_gpui::kit::*;
    use std::{
        ffi::c_void,
        sync::{Arc, Mutex},
        time::Duration,
    };
    use windows::{
        Win32::Graphics::{Direct3D11::*, Dxgi::Common::*},
        core::Interface,
    };

    /// Uma textura de teste: lado `EDGE`, quatro quadrantes.
    struct Quadrants {
        texture: ID3D11Texture2D,
        /// Largura da imagem; o resto da textura é margem (como o decodificador
        /// que arredonda a superfície para o macrobloco).
        content_width: u32,
    }
    // SAFETY: o dispositivo é protegido para várias threads
    // (`SetMultithreadProtected`), e a textura só é lida pelo renderer.
    unsafe impl Send for Quadrants {}
    unsafe impl Sync for Quadrants {}

    // SAFETY: `texture` vive enquanto a fonte vive.
    unsafe impl ExternalTextureSource for Quadrants {
        fn native_texture(&self) -> *mut c_void {
            self.texture.as_raw()
        }
        fn size(&self) -> Size<DevicePixels> {
            size(DevicePixels(EDGE as i32), DevicePixels(EDGE as i32))
        }
        fn content_size(&self) -> Size<DevicePixels> {
            size(
                DevicePixels(self.content_width as i32),
                DevicePixels(EDGE as i32),
            )
        }
    }

    const EDGE: u32 = 64;
    // Cores em BGRA (a ordem da textura).
    const RED: [u8; 4] = [0, 0, 255, 255];
    const GREEN: [u8; 4] = [0, 255, 0, 255];
    const BLUE: [u8; 4] = [255, 0, 0, 255];
    const WHITE: [u8; 4] = [255, 255, 255, 255];
    const MAGENTA: [u8; 4] = [255, 0, 255, 255];

    fn quadrants(device: &ID3D11Device, colors: [[u8; 4]; 4]) -> Arc<Quadrants> {
        let mut texels = Vec::with_capacity((EDGE * EDGE * 4) as usize);
        for y in 0..EDGE {
            for x in 0..EDGE {
                let quadrant = (y >= EDGE / 2) as usize * 2 + (x >= EDGE / 2) as usize;
                // Alfa zero de propósito: a superfície é opaca e o ignora.
                let [b, g, r, _] = colors[quadrant];
                texels.extend_from_slice(&[b, g, r, 0]);
            }
        }
        let desc = D3D11_TEXTURE2D_DESC {
            Width: EDGE,
            Height: EDGE,
            MipLevels: 1,
            ArraySize: 1,
            Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            Usage: D3D11_USAGE_DEFAULT,
            BindFlags: D3D11_BIND_SHADER_RESOURCE.0 as u32,
            CPUAccessFlags: 0,
            MiscFlags: 0,
        };
        let data = D3D11_SUBRESOURCE_DATA {
            pSysMem: texels.as_ptr() as *const c_void,
            SysMemPitch: EDGE * 4,
            SysMemSlicePitch: 0,
        };
        let mut texture = None;
        unsafe { device.CreateTexture2D(&desc, Some(&data), Some(&mut texture)) }
            .expect("criar a textura de teste");
        Arc::new(Quadrants {
            texture: texture.unwrap(),
            content_width: EDGE,
        })
    }

    struct Probe {
        current: Option<Arc<Quadrants>>,
        texture: Option<ExternalTexture>,
        /// Metade esquerda verde (a imagem), metade direita magenta (margem).
        padded: Option<ExternalTexture>,
        hidden: bool,
    }

    /// Referências COM da textura (sem contar a desta chamada).
    fn com_refs(texture: &ID3D11Texture2D) -> u32 {
        unsafe {
            let raw = texture.as_raw();
            let vtable = texture.vtable();
            (vtable.base__.base__.base__.AddRef)(raw);
            (vtable.base__.base__.base__.Release)(raw)
        }
    }

    /// Reescreve a textura inteira com uma cor (o produtor reciclando o slot).
    fn fill(device: &ID3D11Device, texture: &ID3D11Texture2D, [b, g, r, _]: [u8; 4]) {
        let texels: Vec<u8> = (0..EDGE * EDGE).flat_map(|_| [b, g, r, 255]).collect();
        unsafe {
            let context = device.GetImmediateContext().expect("contexto imediato");
            context.UpdateSubresource(texture, 0, None, texels.as_ptr() as _, EDGE * 4, 0);
        }
    }

    impl Render for Probe {
        fn render(&mut self, window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            if self.current.is_none() {
                let device = window
                    .external_texture_device()
                    .expect("o renderer do Windows expõe o dispositivo");
                assert!(device.software, "o teste roda no WARP");
                let device = unsafe { ID3D11Device::from_raw_borrowed(&device.native_device) }
                    .expect("dispositivo D3D11")
                    .clone();
                let source = quadrants(&device, [RED, GREEN, BLUE, WHITE]);
                self.texture = Some(ExternalTexture::new(source.clone()));
                self.current = Some(source);
                let mut padded = quadrants(&device, [GREEN, MAGENTA, GREEN, MAGENTA]);
                Arc::get_mut(&mut padded).unwrap().content_width = EDGE / 2;
                self.padded = Some(ExternalTexture::new(padded));
            }
            let texture = self.texture.clone().unwrap();
            if self.hidden {
                return div().size_full().bg(rgb(0x202020));
            }
            div()
                .size_full()
                .relative()
                .bg(rgb(0x202020))
                // Embaixo: pintado antes da textura.
                .child(
                    div()
                        .absolute()
                        .left(px(10.))
                        .top(px(10.))
                        .size(px(60.))
                        .bg(rgb(0xff00ff)),
                )
                // A textura de 200 px num pai de 150 px que recorta.
                .child(
                    div()
                        .absolute()
                        .left(px(20.))
                        .top(px(20.))
                        .w(px(150.))
                        .h(px(200.))
                        .overflow_hidden()
                        .child(surface(texture).size(px(200.)).rounded(px(16.))),
                )
                // Em cima: pintados depois.
                .child(
                    div()
                        .absolute()
                        .left(px(140.))
                        .top(px(190.))
                        .w(px(60.))
                        .h(px(30.))
                        .bg(rgb(0xffff00)),
                )
                .child(
                    div()
                        .absolute()
                        .left(px(40.))
                        .top(px(140.))
                        .child(coss_gpui::Button::new("over").label("Tocar")),
                )
                // Opacidade zero do pai: a textura não aparece.
                .child(
                    div()
                        .absolute()
                        .left(px(200.))
                        .top(px(20.))
                        .opacity(0.)
                        .child(surface(self.texture.clone().unwrap()).size(px(40.))),
                )
                // Ampliada, só a parte da imagem: as bordas não puxam a margem.
                .child(
                    div()
                        .absolute()
                        .left(px(190.))
                        .top(px(100.))
                        .child(surface(self.padded.clone().unwrap()).w(px(60.)).h(px(120.))),
                )
        }
    }

    pub fn run() {
        // SAFETY: antes de qualquer thread.
        unsafe {
            std::env::set_var("GPUI_WINDOWS_CLOAKED", "1");
            std::env::set_var("GPUI_D3D11_WARP", "1");
        }
        let failures = Arc::new(Mutex::new(Vec::<String>::new()));
        let result = failures.clone();
        coss_gpui::kit::application().run(move |cx: &mut App| {
            coss_gpui::init(cx);
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds {
                    origin: point(px(-4000.), px(-4000.)),
                    size: size(px(260.), px(260.)),
                })),
                focus: false,
                show: true,
                ..Default::default()
            };
            let handle = cx
                .open_window(options, |_, cx| {
                    cx.new(|_| Probe {
                        current: None,
                        texture: None,
                        padded: None,
                        hidden: false,
                    })
                })
                .expect("abrir a janela de teste");
            cx.spawn(async move |cx| {
                let executor = cx.background_executor().clone();
                let wait = |ms| executor.timer(Duration::from_millis(ms));
                wait(400).await;
                let mut first = None;
                handle
                    .update(cx, |probe, window, _| {
                        let image = window.render_to_image().expect("ler os pixels");
                        check_frame(&image, window.scale_factor(), &failures);
                        // Evidência: a imagem lida, em target/.
                        let _ = std::fs::create_dir_all("target/external-texture");
                        let _ = image.save("target/external-texture/frame.png");
                        first = probe.current.clone();
                    })
                    .ok();
                // Vida útil: troca a textura e espera alguns quadros.
                let first = first.expect("primeira textura");
                handle
                    .update(cx, |probe, window, cx| {
                        let device = window.external_texture_device().unwrap();
                        let device =
                            unsafe { ID3D11Device::from_raw_borrowed(&device.native_device) }
                                .unwrap()
                                .clone();
                        let source = quadrants(&device, [WHITE, WHITE, WHITE, WHITE]);
                        probe.texture = Some(ExternalTexture::new(source.clone()));
                        probe.current = Some(source);
                        cx.notify();
                    })
                    .ok();
                for _ in 0..3 {
                    wait(100).await;
                    handle.update(cx, |_, window, _| window.refresh()).ok();
                }
                wait(200).await;
                let held = Arc::strong_count(&first);
                if held != 1 {
                    failures.lock().unwrap().push(format!(
                        "textura antiga ainda presa: {held} referências do Arc"
                    ));
                }
                let com = com_refs(&first.texture);
                if com != 1 {
                    failures
                        .lock()
                        .unwrap()
                        .push(format!("textura antiga ainda presa: {com} referências COM"));
                }
                handle
                    .update(cx, |_, window, _| {
                        let image = window.render_to_image().expect("ler os pixels");
                        let s = window.scale_factor();
                        expect(
                            &image,
                            s,
                            (40., 40.),
                            [255, 255, 255],
                            "nova textura",
                            &failures,
                        );
                    })
                    .ok();
                // Reciclagem: a primeira textura (já solta) reescrita e de volta.
                handle
                    .update(cx, |probe, window, cx| {
                        let device = window.external_texture_device().unwrap();
                        let device =
                            unsafe { ID3D11Device::from_raw_borrowed(&device.native_device) }
                                .unwrap()
                                .clone();
                        fill(&device, &first.texture, [0, 255, 255, 255]);
                        probe.texture = Some(ExternalTexture::new(first.clone()));
                        probe.current = Some(first.clone());
                        cx.notify();
                        let _ = window;
                    })
                    .ok();
                wait(200).await;
                handle
                    .update(cx, |_, window, _| {
                        let image = window.render_to_image().expect("ler os pixels");
                        let s = window.scale_factor();
                        expect(
                            &image,
                            s,
                            (40., 40.),
                            [255, 255, 0],
                            "slot reciclado",
                            &failures,
                        );
                    })
                    .ok();
                // Sem superfície na cena: o renderer solta a textura no quadro seguinte.
                handle
                    .update(cx, |probe, _, cx| {
                        probe.hidden = true;
                        cx.notify();
                    })
                    .ok();
                wait(200).await;
                handle
                    .update(cx, |probe, _, _| {
                        probe.texture = None;
                        probe.current = None;
                    })
                    .ok();
                let com = com_refs(&first.texture);
                if com != 1 || Arc::strong_count(&first) != 1 {
                    failures.lock().unwrap().push(format!(
                        "sem superfície na cena a textura segue presa: {com} COM, {} Arc",
                        Arc::strong_count(&first)
                    ));
                }
                cx.update(|cx| cx.quit());
            })
            .detach();
        });
        let failures = result.lock().unwrap();
        if failures.is_empty() {
            println!("ok external_texture: quadrantes, recorte, cantos, ordem e vida útil");
        } else {
            for failure in failures.iter() {
                println!("FALHA {failure}");
            }
            std::process::exit(1);
        }
    }

    fn check_frame(image: &image::RgbaImage, s: f32, failures: &Mutex<Vec<String>>) {
        let checks: &[((f32, f32), [u8; 3], &str)] = &[
            (
                (50., 50.),
                [255, 0, 0],
                "quadrante vermelho (alto, esquerda)",
            ),
            ((140., 50.), [0, 255, 0], "quadrante verde (alto, direita)"),
            ((50., 200.), [0, 0, 255], "quadrante azul (baixo, esquerda)"),
            (
                (140., 140.),
                [255, 255, 255],
                "quadrante branco (baixo, direita)",
            ),
            ((165., 60.), [0, 255, 0], "verde até a borda do recorte"),
            (
                (180., 60.),
                [0x20, 0x20, 0x20],
                "fundo depois do recorte (150 px)",
            ),
            (
                (15., 15.),
                [255, 0, 255],
                "quadrado de baixo fora da textura",
            ),
            (
                (22., 22.),
                [255, 0, 255],
                "canto arredondado mostra o de baixo",
            ),
            ((40., 40.), [255, 0, 0], "textura cobre o quadrado de baixo"),
            (
                (150., 200.),
                [255, 255, 0],
                "quadrado de cima cobre a textura",
            ),
            (
                (220., 40.),
                [0x20, 0x20, 0x20],
                "textura num pai de opacidade zero",
            ),
            (
                (190.4, 160.),
                [0, 255, 0],
                "borda esquerda da ampliada sem a borda oposta",
            ),
            (
                (249.4, 160.),
                [0, 255, 0],
                "borda direita da ampliada sem a margem",
            ),
        ];
        for &(point, want, what) in checks {
            expect(image, s, point, want, what, failures);
        }
        // O botão do coss por cima do quadrante azul: o centro dele não é azul.
        let (x, y) = ((52. * s) as u32, (156. * s) as u32);
        let p = image.get_pixel(x, y).0;
        if p[2] > 200 && p[0] < 60 && p[1] < 60 {
            failures
                .lock()
                .unwrap()
                .push(format!("botão por cima: em ({x},{y}) ficou azul {p:?}"));
        }
    }

    fn expect(
        image: &image::RgbaImage,
        s: f32,
        (x, y): (f32, f32),
        want: [u8; 3],
        what: &str,
        failures: &Mutex<Vec<String>>,
    ) {
        let (px, py) = ((x * s).round() as u32, (y * s).round() as u32);
        let got = image.get_pixel(px, py).0;
        let off = (0..3).any(|i| (got[i] as i32 - want[i] as i32).abs() > 6);
        if off {
            failures.lock().unwrap().push(format!(
                "{what}: em ({x},{y}) lógico = ({px},{py}) físico, esperado {want:?}, veio {:?}",
                &got[..3]
            ));
        }
    }
}
