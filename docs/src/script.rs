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
//! - `type TEXTO`: digita o texto (o resto do passo, com espaços) pelo
//!   tratador de texto da janela, como o IME do sistema faz;
//! - `wait MS`: espera;
//! - `shot NOME`: pede a captura da janela a `tools/parity/run-script.ps1`
//!   (cria `target/parity/.shot-NOME` e espera o script apagá-lo);
//! - `focus`: imprime se algum elemento tem o foco;
//! - `focus X Y`: foca o elemento focável de cima no ponto, sem clicar (o
//!   foco do teclado chegando nele);
//! - `origin ID`: as coordenadas seguintes passam a ser relativas à caixa do
//!   exemplo `ID` (`COSS_DOCS_BOUNDS`); `origin` sozinho volta à janela;
//! - `reset ID`: volta a página ao estado de quando a janela abriu, com o
//!   exemplo `ID` no topo da coluna, sem abrir outro processo (ver
//!   [`Runner::reset`]).
//!
//! Com `COSS_DOCS_PROBE` (as medidas das partes, `coss_gpui::probe`):
//!
//! - `click-part CHAVE [FX FY]`: clica na parte `id/parte`, no ponto FX, FY
//!   da caixa dela (frações; padrão, o centro);
//! - `drag-part CHAVE FX1 FX2`: arrasta na altura do meio da parte, de FX1 a
//!   FX2 da largura;
//! - `expect CHAVE OP [VALOR]`: confere o estado da parte; OP é `==`, `>`,
//!   `<`, `~` (a 0,06), `present` ou `absent`;
//! - `contracts`: as regras de desenho das extensões
//!   ([`crate::contracts`]);
//! - `parts [TRECHO]`: imprime caixa, raios e valor de cada parte medida
//!   (com o trecho na chave, só essas).
//!
//! Um `expect` ou um contrato que falha imprime `script: FALHOU ...` no erro
//! padrão; `tools/parity/extension-gate.ps1` reprova com qualquer um.
//!
//! Ao terminar, a janela fecha. Com `COSS_DOCS_SERVE`, em vez de um roteiro
//! só, a janela recebe um por linha da entrada padrão (ver [`start`]).
//!
//! Com `COSS_DOCS_BOUNDS`, cada `shot` grava também `target/parity/NOME.bounds`
//! com a caixa (pixels lógicos da área cliente) de cada exemplo desenhado:
//! `id x y largura altura`, uma linha por exemplo (o id pode ter espaços: os
//! quatro números são os últimos campos). A comparação de pixels
//! (`tools/parity/inkdiff.mjs`) recorta os dois lados por essas caixas.

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::mpsc;
use std::time::Duration;

use coss_gpui::kit::base::Root;
use coss_gpui::kit::{
    AnyElement, AnyView, App, AsyncWindowContext, Bounds, Context, IntoElement, KeyDownEvent,
    KeyUpEvent, Keystroke, Modifiers, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
    ParentElement as _, Pixels, PlatformInput, Point, Render, ScrollDelta, ScrollEvent,
    Styled as _, Window, canvas, div, point, px,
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
    /// Caixas dos exemplos no último quadro (`COSS_DOCS_BOUNDS`).
    static BOUNDS: std::cell::RefCell<std::collections::BTreeMap<String, Bounds<Pixels>>> =
        Default::default();
    /// Exemplo do último `reset ID`.
    static REVEAL: RefCell<Option<String>> = const { RefCell::new(None) };
    /// A página vazia do `reset` já foi desenhada.
    static BLANK_DRAWN: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Envolve um exemplo para registrar a caixa dele a cada quadro, quando
/// `COSS_DOCS_BOUNDS` está definido; sem a variável, devolve o exemplo.
pub fn measured(id: impl Into<String>, example: AnyElement) -> AnyElement {
    if std::env::var_os("COSS_DOCS_BOUNDS").is_none() {
        return example;
    }
    let id: String = id.into();
    div()
        .relative()
        .flex()
        .flex_col()
        .child(example)
        .child(
            canvas(
                move |bounds, _, _| {
                    BOUNDS.with(|map| map.borrow_mut().insert(id.clone(), bounds));
                },
                |_, _, _, _| {},
            )
            .absolute()
            .top_0()
            .left_0()
            .size_full(),
        )
        .into_any_element()
}

/// `id x y largura altura` de cada exemplo desenhado, uma linha por exemplo.
fn bounds_text() -> String {
    BOUNDS.with(|map| {
        map.borrow()
            .iter()
            .map(|(id, b)| {
                format!(
                    "{id} {} {} {} {}\n",
                    f32::from(b.origin.x),
                    f32::from(b.origin.y),
                    f32::from(b.size.width),
                    f32::from(b.size.height)
                )
            })
            .collect::<String>()
    })
}

fn write_bounds(name: &str) {
    let text = bounds_text();
    let path = PathBuf::from("target")
        .join("parity")
        .join(format!("{name}.bounds"));
    std::fs::write(path, text).ok();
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
        .or_else(|| std::env::var("COSS_DOCS_REVEAL").ok())
}

/// Constrói de novo a página da janela (o passo `reset`).
pub type BuildRoot = Rc<dyn Fn(&mut Window, &mut App) -> AnyView>;

enum Step {
    Move(Point<f32>),
    Down(Point<f32>),
    Up(Point<f32>),
    Drag(Point<f32>, Point<f32>),
    Wheel(Point<f32>, f32),
    Notch(Point<f32>, f32),
    Key(Keystroke),
    Type(String),
    Wait(u64),
    Shot(String),
    Focus,
    FocusAt(Point<f32>),
    Origin(Option<String>),
    Reset(Option<String>),
    /// `clock 0` congela o relógio das animações em loop
    /// (`coss_gpui::clock`) agora; `clock MS`, MS depois desse instante;
    /// `clock off` volta ao tempo real.
    Clock(Option<f32>),
    /// `motion full` ou `motion reduce`: a preferência de movimento.
    Motion(bool),
    ClickPart(String, f32, f32),
    DragPart(String, f32, f32),
    Expect(String, String, f32),
    Contracts,
    Parts(Option<String>),
}

/// Os passos de um roteiro e os erros de leitura (passo ou tecla inválidos).
fn parse(script: &str) -> (Vec<Step>, Vec<String>) {
    let mut steps = Vec::new();
    let mut errors = Vec::new();
    for raw in script.split(';') {
        let words: Vec<&str> = raw.split_whitespace().collect();
        let Some((&command, args)) = words.split_first() else {
            continue;
        };
        let num = |ix: usize| -> f32 { args.get(ix).and_then(|v| v.parse().ok()).unwrap_or(0.) };
        let at = |ix: usize| point(num(ix), num(ix + 1));
        // O resto do passo depois do comando, com os espaços (ids de exemplo
        // e textos podem ter espaços).
        let rest = || {
            let text = raw.trim_start().strip_prefix(command).unwrap_or("").trim();
            (!text.is_empty()).then(|| text.to_string())
        };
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
                _ => errors.push(format!("tecla inválida em `{raw}`")),
            },
            "type" => steps.push(Step::Type(
                raw.trim_start()
                    .strip_prefix("type")
                    .unwrap_or("")
                    .trim_start()
                    .to_string(),
            )),
            "wait" => steps.push(Step::Wait(num(0).max(0.) as u64)),
            "shot" => steps.push(Step::Shot(args.join("-"))),
            "focus" if args.len() >= 2 => steps.push(Step::FocusAt(at(0))),
            "focus" => steps.push(Step::Focus),
            "origin" => steps.push(Step::Origin(rest())),
            "reset" => steps.push(Step::Reset(rest())),
            "clock" if args.first() == Some(&"off") => steps.push(Step::Clock(None)),
            "clock" => steps.push(Step::Clock(Some(num(0).max(0.)))),
            "motion" if matches!(args.first(), Some(&"full" | &"reduce")) => {
                steps.push(Step::Motion(args[0] == "reduce"))
            }
            "click-part" if !args.is_empty() => {
                let fx = args.get(1).and_then(|v| v.parse().ok()).unwrap_or(0.5);
                let fy = args.get(2).and_then(|v| v.parse().ok()).unwrap_or(0.5);
                steps.push(Step::ClickPart(args[0].to_string(), fx, fy))
            }
            "drag-part" if args.len() >= 3 => {
                steps.push(Step::DragPart(args[0].to_string(), num(1), num(2)))
            }
            "expect" if args.len() >= 2 => steps.push(Step::Expect(
                args[0].to_string(),
                args[1].to_string(),
                num(2),
            )),
            "contracts" => steps.push(Step::Contracts),
            "parts" => steps.push(Step::Parts(rest())),
            _ => errors.push(format!("passo desconhecido `{raw}`")),
        }
    }
    (steps, errors)
}

fn shot_marker(name: &str) -> PathBuf {
    PathBuf::from("target")
        .join("parity")
        .join(format!(".shot-{name}"))
}

/// Página vazia por um quadro, no `reset`: o estado guardado pelos elementos
/// (popups abertos, `use_keyed_state`, hover, botão apertado) só sobrevive
/// de um quadro para o outro se o elemento for desenhado de novo.
struct Blank;

impl Render for Blank {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .child(canvas(|_, _, _| BLANK_DRAWN.with(|d| d.set(true)), |_, _, _, _| {}).size_full())
    }
}

/// Quem executa os passos: onde está o ponteiro, o botão apertado, a origem
/// das coordenadas e, no modo `COSS_DOCS_SERVE`, as linhas da entrada padrão.
struct Runner {
    pointer: Point<f32>,
    pressed: Option<MouseButton>,
    origin: Point<f32>,
    build: BuildRoot,
    input: Option<mpsc::Receiver<String>>,
    /// O instante do último `clock 0`.
    clock: Option<std::time::Instant>,
}

/// Ponteiro fora da janela: o hover do primeiro quadro não depende de onde o
/// GPUI achava que o mouse estava.
const PARKED: Point<f32> = Point { x: -100., y: -100. };

/// Inicia o roteiro de `COSS_DOCS_SCRIPT` ou, com `COSS_DOCS_SERVE`, o
/// servidor de roteiros.
///
/// No modo servidor (`tools/parity/docs-server.mjs`), cada linha da entrada
/// padrão é um roteiro; ao terminar, a janela responde `done` na saída
/// padrão (ou `error MOTIVO`). Um `shot NOME` escreve `bounds ID X Y L A`
/// para cada exemplo desenhado e `shot NOME`, e espera a linha `ok` de quem
/// captura a janela. `quit` (ou o fim da entrada) fecha a janela.
pub fn start(window: &mut Window, cx: &mut App, build: BuildRoot) {
    let serve = std::env::var_os("COSS_DOCS_SERVE").is_some();
    let script = std::env::var("COSS_DOCS_SCRIPT").ok();
    if !serve && script.is_none() {
        return;
    }
    let input = serve.then(|| {
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            for line in std::io::stdin().lines() {
                let Ok(line) = line else { break };
                if tx.send(line).is_err() {
                    break;
                }
            }
        });
        rx
    });
    let mut runner = Runner {
        pointer: PARKED,
        pressed: None,
        origin: point(0., 0.),
        build,
        input,
        clock: None,
    };
    window
        .spawn(cx, async move |cx| {
            // A primeira página precisa de alguns quadros para medir tudo.
            wait(cx, 1500).await;
            dispatch(cx, mouse_move(PARKED, None));
            wait(cx, 200).await;
            if let Some(script) = script.filter(|_| !serve) {
                let (steps, errors) = parse(&script);
                for error in errors {
                    eprintln!("script: {error}");
                }
                for step in steps {
                    if let Err(error) = runner.step(cx, step).await {
                        eprintln!("script: {error}");
                    }
                    wait(cx, 60).await;
                }
            } else {
                say("ready");
                while let Some(line) = runner.next_line(cx).await {
                    if line.trim() == "quit" {
                        break;
                    }
                    let (steps, errors) = parse(&line);
                    if !errors.is_empty() {
                        say(&format!("error {}", errors.join("; ")));
                        continue;
                    }
                    let mut failed = None;
                    for step in steps {
                        if let Err(error) = runner.step(cx, step).await {
                            failed = Some(error);
                            break;
                        }
                        wait(cx, 60).await;
                    }
                    match failed {
                        Some(error) => say(&format!("error {error}")),
                        None => say("done"),
                    }
                }
            }
            cx.update(|window, _| window.remove_window()).ok();
        })
        .detach();
}

/// Redesenha a janela inteira e espera as medidas do quadro novo.
async fn refresh(cx: &mut AsyncWindowContext) {
    cx.update(|window, _| window.refresh()).ok();
    wait(cx, 120).await;
}

/// A chave pedida: igual, ou o fim da chave medida (`id/parte`).
fn matches(key: &str, wanted: &str) -> bool {
    key == wanted || key.ends_with(&format!("-{wanted}")) || key.ends_with(wanted)
}

/// A parte medida com a chave, parada: duas medidas seguidas iguais (a
/// página pode ainda estar rolando até a âncora; clicar antes acerta onde a
/// parte estava).
async fn part(cx: &mut AsyncWindowContext, key: &str) -> Result<coss_gpui::probe::Part, String> {
    let find = || {
        coss_gpui::probe::parts()
            .into_iter()
            .find(|p| matches(&p.key, key))
    };
    let mut last: Option<coss_gpui::probe::Part> = None;
    for _ in 0..40 {
        refresh(cx).await;
        let now = find();
        if let (Some(a), Some(b)) = (&last, &now)
            && a.bounds == b.bounds
        {
            return Ok(b.clone());
        }
        last = now;
    }
    Err(format!(
        "FALHOU parte `{key}` {} (COSS_DOCS_PROBE ligado?)",
        if last.is_some() {
            "não parou de se mover"
        } else {
            "não desenhada"
        }
    ))
}

/// Uma linha na saída padrão, já enviada (o servidor de roteiros lê linha a
/// linha).
fn say(line: &str) {
    use std::io::Write as _;
    let mut out = std::io::stdout().lock();
    writeln!(out, "{line}").ok();
    out.flush().ok();
}

impl Runner {
    /// A próxima linha da entrada padrão (`None` no fim dela).
    async fn next_line(&mut self, cx: &mut AsyncWindowContext) -> Option<String> {
        let input = self.input.as_ref()?;
        loop {
            match input.try_recv() {
                Ok(line) => return Some(line),
                Err(mpsc::TryRecvError::Empty) => wait(cx, 5).await,
                Err(mpsc::TryRecvError::Disconnected) => return None,
            }
        }
    }

    /// Coordenadas do roteiro na janela: relativas ao exemplo de `origin`.
    fn at(&self, at: Point<f32>) -> Point<f32> {
        point(at.x + self.origin.x, at.y + self.origin.y)
    }

    async fn step(&mut self, cx: &mut AsyncWindowContext, step: Step) -> Result<(), String> {
        match step {
            Step::Move(at) => {
                self.pointer = self.at(at);
                dispatch(cx, mouse_move(self.pointer, self.pressed));
            }
            Step::Down(at) => {
                self.pointer = self.at(at);
                self.pressed = Some(MouseButton::Left);
                dispatch(cx, mouse_down(self.pointer));
            }
            Step::Up(at) => {
                self.pointer = self.at(at);
                self.pressed = None;
                dispatch(cx, mouse_up(self.pointer));
            }
            Step::Drag(from, to) => {
                let (from, to) = (self.at(from), self.at(to));
                dispatch(cx, mouse_move(from, None));
                dispatch(cx, mouse_down(from));
                for i in 1..=10 {
                    let t = i as f32 / 10.;
                    let at = point(from.x + (to.x - from.x) * t, from.y + (to.y - from.y) * t);
                    wait(cx, 16).await;
                    dispatch(cx, mouse_move(at, Some(MouseButton::Left)));
                }
                dispatch(cx, mouse_up(to));
                self.pointer = to;
            }
            Step::Wheel(at, dy) => {
                let at = self.at(at);
                if at != self.pointer {
                    self.pointer = at;
                    dispatch(cx, mouse_move(at, self.pressed));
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
                let at = self.at(at);
                if at != self.pointer {
                    self.pointer = at;
                    dispatch(cx, mouse_move(at, self.pressed));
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
            Step::Type(text) => {
                for c in text.chars() {
                    let keystroke = Keystroke {
                        modifiers: Modifiers::default(),
                        key: if c == ' ' {
                            "space".into()
                        } else {
                            c.to_string()
                        },
                        key_char: Some(c.to_string()),
                    };
                    cx.update(|window, cx| {
                        window.dispatch_keystroke(keystroke, cx);
                    })
                    .ok();
                }
            }
            Step::Wait(ms) => wait(cx, ms).await,
            Step::Shot(name) => {
                // Deixa a interação assentar (animações de 150 ms).
                wait(cx, 400).await;
                if self.input.is_some() {
                    for line in bounds_text().lines() {
                        say(&format!("bounds {line}"));
                    }
                    // `COSS_DOCS_SHOT_DIR`: a própria janela grava a cena (a
                    // janela camuflada não aparece para captura de fora).
                    if let Some(dir) = std::env::var_os("COSS_DOCS_SHOT_DIR") {
                        let path = PathBuf::from(dir).join(format!("{name}.png"));
                        save_frame(cx, &path)?;
                        say(&format!("saved {name}"));
                    } else {
                        say(&format!("shot {name}"));
                        match self.next_line(cx).await {
                            Some(line) if line.trim() == "ok" => {}
                            other => return Err(format!("captura de {name} sem `ok`: {other:?}")),
                        }
                    }
                } else {
                    if std::env::var_os("COSS_DOCS_BOUNDS").is_some() {
                        write_bounds(&name);
                    }
                    // Janela camuflada (`GPUI_WINDOWS_CLOAKED`): a própria
                    // janela grava a cena, como no modo servidor.
                    if let Some(dir) = std::env::var_os("COSS_DOCS_SHOT_DIR") {
                        let path = PathBuf::from(dir).join(format!("{name}.png"));
                        save_frame(cx, &path)?;
                        return Ok(());
                    }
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
            }
            Step::FocusAt(at) => {
                let at = self.at(at);
                let focused = cx
                    .update(|window, cx| focus_at(window, pos(at), cx))
                    .map_err(|e| format!("focus: {e}"))?;
                if !focused {
                    return Err(format!("focus: nada focável em {} {}", at.x, at.y));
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
            Step::Origin(None) => self.origin = point(0., 0.),
            Step::Origin(Some(id)) => {
                let Some(bounds) = BOUNDS.with(|map| map.borrow().get(&id).copied()) else {
                    return Err(format!("origin: o exemplo `{id}` não foi desenhado"));
                };
                self.origin = point(f32::from(bounds.origin.x), f32::from(bounds.origin.y));
            }
            Step::Reset(reveal) => self.reset(cx, reveal).await?,
            Step::Clock(at) => {
                let frozen = at.map(|ms| {
                    let base = match (ms, self.clock) {
                        (ms, Some(base)) if ms > 0. => base,
                        _ => *self.clock.insert(std::time::Instant::now()),
                    };
                    base + std::time::Duration::from_secs_f32(ms / 1000.)
                });
                coss_gpui::clock::freeze(frozen);
                cx.update(|window, _| window.refresh()).ok();
            }
            Step::ClickPart(key, fx, fy) => {
                let bounds = part(cx, &key).await?.bounds;
                let at = point(
                    f32::from(bounds.origin.x) + f32::from(bounds.size.width) * fx,
                    f32::from(bounds.origin.y) + f32::from(bounds.size.height) * fy,
                );
                // O mesmo ritmo do `click` (um passo por quadro): o GPUI só
                // acha o alvo do aperto depois de um quadro com o ponteiro em
                // cima dele.
                self.pointer = at;
                dispatch(cx, mouse_move(at, None));
                wait(cx, 60).await;
                dispatch(cx, mouse_down(at));
                wait(cx, 60).await;
                dispatch(cx, mouse_up(at));
            }
            Step::DragPart(key, from, to) => {
                let bounds = part(cx, &key).await?.bounds;
                let x = |f: f32| f32::from(bounds.origin.x) + f32::from(bounds.size.width) * f;
                let y = f32::from(bounds.origin.y) + f32::from(bounds.size.height) / 2.;
                Box::pin(self.step(cx, Step::Drag(point(x(from), y), point(x(to), y)))).await?;
            }
            Step::Expect(key, op, value) => {
                refresh(cx).await;
                let found = coss_gpui::probe::parts()
                    .into_iter()
                    .find(|p| matches(&p.key, &key));
                let ok = match (op.as_str(), &found) {
                    ("present", found) => found.is_some(),
                    ("absent", found) => found.is_none(),
                    (_, None) => false,
                    (op, Some(part)) => {
                        let actual = part.value.unwrap_or(f32::NAN);
                        match op {
                            "==" => (actual - value).abs() < 1e-3,
                            ">" => actual > value,
                            "<" => actual < value,
                            "~" => (actual - value).abs() <= 0.06,
                            _ => return Err(format!("expect: operador `{op}` desconhecido")),
                        }
                    }
                };
                let seen = found.map_or("ausente".to_string(), |p| {
                    p.value
                        .map_or("sem valor".to_string(), |v| format!("{v:.3}"))
                });
                if ok {
                    println!("script: ok {key} {op} {value} ({seen})");
                } else {
                    eprintln!("script: FALHOU expect {key} {op} {value} (medido: {seen})");
                }
            }
            Step::Parts(filter) => {
                refresh(cx).await;
                for part in coss_gpui::probe::parts() {
                    if filter
                        .as_ref()
                        .is_some_and(|f| !part.key.contains(f.as_str()))
                    {
                        continue;
                    }
                    let b = part.bounds;
                    let c = part.corners;
                    println!(
                        "part {} {} x={} y={} w={} h={} raios={}/{}/{}/{} valor={:?}",
                        part.key,
                        part.kind,
                        f32::from(b.origin.x),
                        f32::from(b.origin.y),
                        f32::from(b.size.width),
                        f32::from(b.size.height),
                        f32::from(c.top_left),
                        f32::from(c.top_right),
                        f32::from(c.bottom_right),
                        f32::from(c.bottom_left),
                        part.value
                    );
                }
            }
            Step::Contracts => {
                refresh(cx).await;
                let parts = coss_gpui::probe::parts();
                let problems = crate::contracts::check(&parts);
                println!(
                    "script: contratos: {} partes medidas, {} violações",
                    parts.len(),
                    problems.len()
                );
                for problem in problems {
                    eprintln!("script: FALHOU contrato {problem}");
                }
            }
            Step::Motion(reduce) => {
                cx.update(|window, cx| {
                    use coss_gpui::kit::base::{
                        ReduceMotionPreference, set_reduce_motion_preference,
                    };
                    let preference = if reduce {
                        ReduceMotionPreference::Reduce
                    } else {
                        ReduceMotionPreference::Allow
                    };
                    set_reduce_motion_preference(preference, cx);
                    window.refresh();
                })
                .ok();
            }
        }
        Ok(())
    }

    /// Volta a janela ao estado de quando abriu, sem abrir outro processo:
    /// solta o botão, tira o ponteiro e o foco, desenha um quadro sem a página
    /// (o estado dos elementos some) e constrói a página de novo, com `reveal`
    /// no topo da coluna. Espera a caixa do exemplo parar de mudar.
    async fn reset(
        &mut self,
        cx: &mut AsyncWindowContext,
        reveal: Option<String>,
    ) -> Result<(), String> {
        if self.pressed.take().is_some() {
            dispatch(cx, mouse_up(PARKED));
        }
        self.pointer = PARKED;
        self.origin = point(0., 0.);
        dispatch(cx, mouse_move(PARKED, None));
        cx.update(|window, cx| {
            window.blur(cx);
            BLANK_DRAWN.with(|d| d.set(false));
            window.replace_root(cx, |_, _| Blank);
        })
        .map_err(|e| format!("reset: {e}"))?;
        // Espera o quadro vazio ser desenhado de fato (com a janela inativa e a
        // máquina ocupada, 100 ms podiam não bastar e o estado sobrevivia).
        // Com 12 janelas e 12 Edges dividindo a GPU, um quadro passou de 2 s
        // duas vezes; 5 s ainda acusa uma janela que parou de desenhar.
        let mut drawn = false;
        for _ in 0..500 {
            wait(cx, 10).await;
            if BLANK_DRAWN.with(|d| d.get()) {
                drawn = true;
                break;
            }
        }
        if !drawn {
            return Err("reset: a página vazia não foi desenhada em 5 s".into());
        }
        // Mais um quadro: o estado dos elementos some na troca de quadros.
        wait(cx, 34).await;
        BOUNDS.with(|map| map.borrow_mut().clear());
        REVEAL.with(|r| *r.borrow_mut() = reveal.clone());
        let build = self.build.clone();
        cx.update(move |window, cx| {
            let view = build(window, cx);
            window.replace_root(cx, |window, cx| Root::new(view, window, cx));
        })
        .map_err(|e| format!("reset: {e}"))?;
        // Como na abertura: alguns quadros para medir tudo. Com um exemplo,
        // até a caixa dele repetir por 300 ms (no mínimo 600 ms, no máximo 3 s).
        wait(cx, 300).await;
        match reveal {
            Some(id) => {
                let mut last = None;
                let mut same = 0;
                for _ in 0..54 {
                    let now = BOUNDS.with(|map| map.borrow().get(&id).copied());
                    if now.is_some() && now == last {
                        same += 1;
                        if same >= 6 {
                            break;
                        }
                    } else {
                        same = 0;
                    }
                    last = now;
                    wait(cx, 50).await;
                }
                if last.is_none() {
                    return Err(format!("reset: o exemplo `{id}` não foi desenhado"));
                }
            }
            None => wait(cx, 1200).await,
        }
        dispatch(cx, mouse_move(PARKED, None));
        wait(cx, 200).await;
        Ok(())
    }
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

fn mouse_down(at: Point<f32>) -> PlatformInput {
    PlatformInput::MouseDown(MouseDownEvent {
        button: MouseButton::Left,
        position: pos(at),
        modifiers: Modifiers::default(),
        click_count: 1,
        first_mouse: false,
    })
}

fn mouse_up(at: Point<f32>) -> PlatformInput {
    PlatformInput::MouseUp(MouseUpEvent {
        button: MouseButton::Left,
        position: pos(at),
        modifiers: Modifiers::default(),
        click_count: 1,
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

/// Grava o último quadro da janela em PNG (`Window::render_to_image`: a cena
/// desenhada de novo numa textura, sem depender da janela estar na tela).
#[cfg(windows)]
fn save_frame(cx: &mut AsyncWindowContext, path: &std::path::Path) -> Result<(), String> {
    let image = cx
        .update(|window, _| window.render_to_image())
        .map_err(|e| format!("captura: {e}"))?
        .map_err(|e| format!("captura: {e}"))?;
    image
        .save(path)
        .map_err(|e| format!("captura {}: {e}", path.display()))
}

#[cfg(not(windows))]
fn save_frame(_: &mut AsyncWindowContext, _: &std::path::Path) -> Result<(), String> {
    Err("captura dentro do app só no Windows".into())
}

/// `Window::focus_at` do GPUI modificado (só no Windows, com o recurso das
/// ferramentas visuais).
#[cfg(windows)]
fn focus_at(window: &mut Window, at: Point<coss_gpui::kit::Pixels>, cx: &mut App) -> bool {
    window.focus_at(at, cx)
}

#[cfg(not(windows))]
fn focus_at(_: &mut Window, _: Point<coss_gpui::kit::Pixels>, _: &mut App) -> bool {
    false
}
