//! `COSS_DOCS_SCRIPT`: entrada simulada dentro da própria janela, para
//! reproduzir e conferir interações (hover, rolagem, cliques, teclas) sem
//! tocar no mouse ou no teclado de quem está usando o computador.
//!
//! Passos separados por `;`, coordenadas em pixels lógicos da área cliente:
//!
//! - `move X Y`: ponteiro até (X, Y);
//! - `down X Y`, `up X Y`, `click X Y`: botão esquerdo;
//! - `drag X1 Y1 X2 Y2`: arrasta com o botão esquerdo, em 10 passos;
//! - `wheel X Y DY`: roda do mouse com DY pixels (negativo rola para baixo);
//! - `notch X Y N`: N cliques da roda de um mouse comum (negativo desce),
//!   como o Windows manda (3 linhas por clique);
//! - `key TECLA`: uma tecla no formato do GPUI (`escape`, `down`, `enter`...);
//! - `wait MS`: espera;
//! - `shot NOME`: pede a captura da janela a `tools/parity/run-script.ps1`
//!   (cria `target/parity/.shot-NOME` e espera o script apagá-lo);
//! - `focus`: imprime se algum elemento tem o foco.
//!
//! Ao terminar, a janela fecha.

use std::path::PathBuf;
use std::time::Duration;

use coss_gpui::kit::{
    AsyncWindowContext, KeyDownEvent, KeyUpEvent, Keystroke, Modifiers, MouseButton,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, PlatformInput, Point, ScrollDelta, ScrollEvent,
    Window, point, px,
};

/// Milissegundos do relógio do sistema (para os rastros de depuração).
pub fn trace_ms() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() % 100_000)
        .unwrap_or(0)
}

thread_local! {
    static TRACE_AREA: coss_gpui::kit::ScrollHandle = coss_gpui::kit::ScrollHandle::new();
}

/// Com `COSS_DOCS_TRACE_SCROLL`, o `ScrollHandle` da primeira área de exemplo
/// do Scroll Area, que o rastro imprime a cada quadro (`area ms offset`).
pub fn trace_area() -> Option<coss_gpui::kit::ScrollHandle> {
    std::env::var_os("COSS_DOCS_TRACE_SCROLL").map(|_| TRACE_AREA.with(Clone::clone))
}

enum Step {
    Move(Point<f32>),
    Down(Point<f32>),
    Up(Point<f32>),
    Drag(Point<f32>, Point<f32>),
    Wheel(Point<f32>, f32),
    Notch(Point<f32>, f32),
    Key(Keystroke),
    Wait(u64),
    Shot(String),
    Focus,
}

fn parse(script: &str) -> Vec<Step> {
    let mut steps = Vec::new();
    for raw in script.split(';') {
        let words: Vec<&str> = raw.split_whitespace().collect();
        let Some((&command, args)) = words.split_first() else {
            continue;
        };
        let num = |ix: usize| -> f32 { args.get(ix).and_then(|v| v.parse().ok()).unwrap_or(0.) };
        let at = |ix: usize| point(num(ix), num(ix + 1));
        match command {
            "move" => steps.push(Step::Move(at(0))),
            "down" => steps.push(Step::Down(at(0))),
            "up" => steps.push(Step::Up(at(0))),
            "click" => {
                steps.push(Step::Move(at(0)));
                steps.push(Step::Down(at(0)));
                steps.push(Step::Up(at(0)));
            }
            "drag" => steps.push(Step::Drag(at(0), at(2))),
            "wheel" => steps.push(Step::Wheel(at(0), num(2))),
            "notch" => steps.push(Step::Notch(at(0), num(2))),
            // `Keystroke::parse` pede `&'static str`; o roteiro vive o app inteiro.
            "key" => match args
                .first()
                .map(|key| Keystroke::parse(Box::leak(key.to_string().into_boxed_str())))
            {
                Some(Ok(keystroke)) => steps.push(Step::Key(keystroke)),
                _ => eprintln!("script: tecla inválida em `{raw}`"),
            },
            "wait" => steps.push(Step::Wait(num(0).max(0.) as u64)),
            "shot" => steps.push(Step::Shot(args.join("-"))),
            "focus" => steps.push(Step::Focus),
            _ => eprintln!("script: passo desconhecido `{raw}`"),
        }
    }
    steps
}

fn shot_marker(name: &str) -> PathBuf {
    PathBuf::from("target")
        .join("parity")
        .join(format!(".shot-{name}"))
}

/// Inicia o roteiro de `COSS_DOCS_SCRIPT`, se houver.
pub fn start(window: &mut Window, cx: &mut coss_gpui::kit::App) {
    let Ok(script) = std::env::var("COSS_DOCS_SCRIPT") else {
        return;
    };
    let steps = parse(&script);
    window
        .spawn(cx, async move |cx| {
            // A primeira página precisa de alguns quadros para medir tudo.
            wait(cx, 1500).await;
            let mut pointer = point(0., 0.);
            let mut pressed = None;
            for step in steps {
                match step {
                    Step::Move(at) => {
                        pointer = at;
                        dispatch(cx, mouse_move(at, pressed));
                    }
                    Step::Down(at) => {
                        pointer = at;
                        pressed = Some(MouseButton::Left);
                        dispatch(
                            cx,
                            PlatformInput::MouseDown(MouseDownEvent {
                                button: MouseButton::Left,
                                position: pos(at),
                                modifiers: Modifiers::default(),
                                click_count: 1,
                                first_mouse: false,
                            }),
                        );
                    }
                    Step::Up(at) => {
                        pointer = at;
                        pressed = None;
                        dispatch(
                            cx,
                            PlatformInput::MouseUp(MouseUpEvent {
                                button: MouseButton::Left,
                                position: pos(at),
                                modifiers: Modifiers::default(),
                                click_count: 1,
                            }),
                        );
                    }
                    Step::Drag(from, to) => {
                        dispatch(cx, mouse_move(from, None));
                        dispatch(
                            cx,
                            PlatformInput::MouseDown(MouseDownEvent {
                                button: MouseButton::Left,
                                position: pos(from),
                                modifiers: Modifiers::default(),
                                click_count: 1,
                                first_mouse: false,
                            }),
                        );
                        for i in 1..=10 {
                            let t = i as f32 / 10.;
                            let at =
                                point(from.x + (to.x - from.x) * t, from.y + (to.y - from.y) * t);
                            wait(cx, 16).await;
                            dispatch(cx, mouse_move(at, Some(MouseButton::Left)));
                        }
                        dispatch(
                            cx,
                            PlatformInput::MouseUp(MouseUpEvent {
                                button: MouseButton::Left,
                                position: pos(to),
                                modifiers: Modifiers::default(),
                                click_count: 1,
                            }),
                        );
                        pointer = to;
                    }
                    Step::Wheel(at, dy) => {
                        if at != pointer {
                            pointer = at;
                            dispatch(cx, mouse_move(at, pressed));
                        }
                        dispatch(
                            cx,
                            PlatformInput::Scroll(ScrollEvent {
                                position: pos(at),
                                delta: ScrollDelta::Pixels(point(px(0.), px(dy))),
                                ..Default::default()
                            }),
                        );
                    }
                    Step::Notch(at, notches) => {
                        if std::env::var_os("COSS_DOCS_TRACE_SCROLL").is_some() {
                            println!("notch {} {notches}", trace_ms());
                        }
                        if at != pointer {
                            pointer = at;
                            dispatch(cx, mouse_move(at, pressed));
                        }
                        dispatch(
                            cx,
                            PlatformInput::Scroll(ScrollEvent {
                                position: pos(at),
                                delta: ScrollDelta::Lines(point(0., notches * 3.)),
                                ..Default::default()
                            }),
                        );
                    }
                    Step::Key(keystroke) => {
                        dispatch(
                            cx,
                            PlatformInput::KeyDown(KeyDownEvent {
                                keystroke: keystroke.clone(),
                                is_held: false,
                                prefer_character_input: false,
                            }),
                        );
                        dispatch(cx, PlatformInput::KeyUp(KeyUpEvent { keystroke }));
                    }
                    Step::Wait(ms) => wait(cx, ms).await,
                    Step::Shot(name) => {
                        // Deixa a interação assentar (animações de 150 ms).
                        wait(cx, 400).await;
                        let marker = shot_marker(&name);
                        if std::fs::write(&marker, b"").is_ok() {
                            for _ in 0..200 {
                                if !marker.exists() {
                                    break;
                                }
                                wait(cx, 50).await;
                            }
                        }
                    }
                    Step::Focus => {
                        cx.update(|window, cx| {
                            println!(
                                "script: foco {}",
                                if window.focused(cx).is_some() {
                                    "em algum elemento"
                                } else {
                                    "em nenhum elemento"
                                }
                            );
                        })
                        .ok();
                    }
                }
                wait(cx, 60).await;
            }
            cx.update(|window, _| window.remove_window()).ok();
        })
        .detach();
}

fn pos(at: Point<f32>) -> Point<coss_gpui::kit::Pixels> {
    point(px(at.x), px(at.y))
}

fn mouse_move(at: Point<f32>, pressed: Option<MouseButton>) -> PlatformInput {
    PlatformInput::MouseMove(MouseMoveEvent {
        position: pos(at),
        pressed_button: pressed,
        modifiers: Modifiers::default(),
    })
}

fn dispatch(cx: &mut AsyncWindowContext, input: PlatformInput) {
    cx.update(|window, cx| {
        window.dispatch_event(input, cx);
    })
    .ok();
}

async fn wait(cx: &mut AsyncWindowContext, ms: u64) {
    cx.background_executor()
        .timer(Duration::from_millis(ms))
        .await;
}
