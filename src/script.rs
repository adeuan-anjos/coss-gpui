//! Roteiros de interação: entrada simulada dentro da própria janela, para
//! conferir comportamento (hover, rolagem, cliques, teclas) sem tocar no
//! mouse ou no teclado de quem está usando o computador. Infraestrutura de
//! teste (recurso `script`), não é componente: a documentação e os
//! aplicativos que usam o coss-gpui rodam os mesmos roteiros, inclusive o
//! roteiro de referência de uma conversa ([`CONVERSATION_SUITE`]).
//!
//! Passos separados por `;`, coordenadas em pixels lógicos da área cliente:
//!
//! - `move X Y`: ponteiro até (X, Y); `park`: fora da janela;
//! - `down X Y`, `up X Y`, `click X Y`: botão esquerdo;
//! - `drag X1 Y1 X2 Y2`: arrasta com o botão esquerdo, em 10 passos;
//! - `wheel X Y DY`: roda do mouse com DY pixels (negativo rola para baixo);
//! - `notch X Y N`: N cliques da roda de um mouse comum (negativo desce),
//!   como o Windows manda (3 linhas por clique);
//! - `key TECLA`: uma tecla no formato do GPUI (`escape`, `down`, `enter`...);
//! - `type TEXTO`: digita o texto (o resto do passo, com espaços);
//! - `wait MS`: espera;
//! - `shot NOME`: captura a janela ([`ScriptConfig::capture`]) ou pede a
//!   captura a quem rodou o roteiro (cria `MARCADOR/.shot-NOME` e espera o
//!   arquivo sumir);
//! - `focus`: imprime se algum elemento tem o foco;
//! - `focus X Y`: foca o elemento focável de cima no ponto, sem clicar
//!   ([`ScriptConfig::focus_at`]);
//! - `origin ID`: as coordenadas seguintes passam a ser relativas à caixa
//!   `ID` registrada por [`measured`]; `origin` sozinho volta à janela;
//! - `reset [ID]`: volta a janela ao estado de quando abriu
//!   ([`ScriptConfig::build`]), com `ID` à vista;
//! - `clock 0` / `clock MS` / `clock off`: congela o relógio das animações
//!   em loop ([`crate::clock`]);
//! - `motion full` / `motion reduce`: a preferência de movimento.
//!
//! Com as medidas ligadas ([`crate::probe`]), as partes servem de alvo. Um
//! **seletor** é a chave de uma parte (ou o fim dela), ou:
//!
//! - `kind:TIPO` / `kind:TIPO:N` / `kind:TIPO:last`: a primeira (a N-ésima, a
//!   última) parte desse tipo à vista na janela, de cima para baixo;
//! - `kind:TIPO:=V`: a parte desse tipo com o valor V;
//! - havendo partes do tipo com gesto, `kind:` escolhe só entre elas;
//!   `gesture:TIPO…` (as mesmas formas) só aceita partes com gesto;
//! - `near:TIPO`: a parte desse tipo mais perto do ponteiro;
//! - `same:TIPO`: a parte desse tipo do mesmo componente da última parte
//!   escolhida (o lugar de trás do mesmo áudio).
//!
//! Passos com partes:
//!
//! - `click-part SEL [FX FY]`, `hover-part SEL [FX FY]`: clica (ou só
//!   passa o ponteiro) no ponto FX, FY da caixa da parte (frações; padrão, o
//!   centro). **Um gesto sem efeito reprova**: se nenhuma parte medida mudar
//!   (caixa, valor, partes novas ou que somem) em 600 ms, `FALHOU gesto sem
//!   efeito`. Um botão que não faz nada é um defeito;
//! - `drag-part SEL FX1 FX2`: arrasta na altura do meio da parte;
//! - `wheel-part SEL DY [N]`: N giros de DY px da roda sobre a parte;
//! - `drag-thumb SEL F [MS]`: arrasta o polegar da barra vertical de dentro
//!   da parte SEL, um movimento por quadro, até a fração F da trilha (0: o
//!   alto; 1: o fim), segura MS ms (padrão 800) e solta; reprova o polegar
//!   que sai de baixo do ponteiro (mais de 4 px), recua ou não chega à ponta;
//! - `fling SEL DY [N]`: N giros rápidos (padrão 30) de DY px sobre a parte;
//!   reprova a rolagem que volta contra o giro ou salta (página que entra);
//! - `expect SEL OP [VALOR]`: confere o estado da parte; OP é `==`, `>`, `<`,
//!   `~` (a 0,06), `present` ou `absent`;
//! - `expect-any TIPO OP [VALOR]`: alguma parte desse tipo satisfaz (com
//!   `absent`, nenhuma é desenhada);
//! - `mark TIPO` e `expect-count TIPO +N|-N|==N|>N|<N`: quantas partes do
//!   tipo (+N/-N em relação ao `mark`); `expect-sum` faz o mesmo com a soma
//!   dos valores (as reações de todos os chips);
//! - `dwell SEL MIN [MAX]`: quanto tempo a parte fica com valor 1 (o
//!   destaque da citação); reprova abaixo de MIN ms ou acima de MAX;
//! - `glide SEL MS [MIN]`: segue o valor da parte (ou a altura dela, sem valor) a
//!   cada quadro, até ela ficar parada por 150 ms depois de se mover (no
//!   máximo MS ms), e reprova uma rolagem que não anima: o último
//!   trecho do movimento precisa durar 3 quadros ou mais (um salto de longe
//!   seguido de animação passa; um salto seco, não);
//! - `click-glide SEL ACOMPANHA MS`: clica na parte SEL e segue a parte
//!   ACOMPANHA desde o clique, como o `glide` (o clique que leva a uma
//!   rolagem);
//! - `centered SEL CAIXA [TOL]`: o centro da parte a TOL px (padrão 24) do
//!   centro vertical da parte CAIXA;
//! - `reveal TIPO CAIXA [N]`: rola a parte CAIXA para cima (200 px por vez,
//!   até N vezes, padrão 80) até uma parte do tipo (ou do seletor, com `:`)
//!   ficar à vista; sem achar,
//!   reprova. `reveal?` faz o mesmo e, sem achar, pula o resto do roteiro
//!   (um tipo que a conversa não tem; a cobertura cobra o que ela tem);
//! - `suite NOME`: os passos do roteiro NOME de [`CONVERSATION_SUITE`];
//! - `contracts`: as regras de desenho das extensões ([`crate::contracts`]);
//! - `parts [TRECHO]`: imprime caixa, raios e valor de cada parte medida.
//!
//! **Cobertura:** ao terminar, o roteiro imprime os tipos de parte
//! interativa ([`crate::probe::here_interactive`]) que foram desenhados e
//! os que algum gesto exercitou (`script: cobertura desenhados=… exercitados=…`).
//! O portão junta os roteiros de uma página e reprova o tipo desenhado que
//! nenhum exercitou.
//!
//! Um `expect`, um gesto sem efeito ou um contrato que falha imprime
//! `script: FALHOU ...` no erro padrão.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use crate::kit::base::Root;
use crate::kit::{
    AnyElement, AnyView, App, AsyncWindowContext, Bounds, Context, IntoElement, KeyDownEvent,
    KeyUpEvent, Keystroke, Modifiers, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
    ParentElement as _, Pixels, PlatformInput, Point, Render, ScrollDelta, ScrollEvent,
    Styled as _, Window, canvas, div, point, px,
};
use crate::probe::Part;

/// O roteiro de referência de uma conversa ([`crate::ChatHistory`]): o que
/// a pessoa faz numa conversa e o que deve acontecer. A página Chat History
/// da documentação e cada aplicativo que integra a conversa rodam estes
/// mesmos roteiros; uma integração que deixa de fora a barra de ações, as
/// reações ou a rolagem até a citação reprova aqui, não na mão de quem usa.
///
/// Cada roteiro supõe a conversa aberta no fim, com uma citação à vista e a
/// última mensagem à vista sem reação de quem usa.
pub const CONVERSATION_SUITE: &[(&str, &str)] = &[
    // Passar o ponteiro numa mensagem mostra a barra de ações.
    (
        "hover-toolbar",
        "expect-any toolbar < 0.01; hover-part kind:message:last 0.5 0.5; wait 400; expect-any toolbar > 0.99",
    ),
    // Reagir pelo seletor: o chip aparece; de novo pelo seletor, some.
    (
        "react",
        "mark reaction-chip; hover-part kind:message:last 0.5 0.5; wait 400; click-part same:react; wait 400; expect-any reaction-option present; click-part kind:reaction-option:0; wait 400; expect-sum reaction-chip +1; expect-any reaction-option absent; park; wait 400; hover-part kind:message:last 0.5 0.3; wait 400; click-part same:react; wait 400; click-part kind:reaction-option:0; wait 400; expect-sum reaction-chip +0",
    ),
    // O chip de reação alterna a reação de quem clica (o número muda).
    (
        "reaction-chip",
        "click-part kind:reaction-chip:last; wait 400; click-part kind:reaction-chip:last; wait 400",
    ),
    // A citação rola suave até a mensagem citada, centrada (a rolagem dura
    // 400 ms ou mais, para acompanhar), e a destaca quando chega por 1,2 s
    // ou mais; depois o destaque some.
    (
        "quote",
        "reveal quote kind:conversation; park; wait 400; expect-any message == 0; click-glide kind:quote:last kind:conversation 2500 400; centered kind:message:=1 kind:conversation 40; dwell kind:message:=1 1200 3000; expect-any message == 0",
    ),
    // Áudio: tocar, a onda se preencher, a velocidade 1 → 1,5 → 2 → 1, pausar.
    (
        "voice",
        "reveal? waveform kind:conversation; click-part kind:waveform:last 0.5 0.5; expect same:waveform ~ 0.5; click-part same:lead; wait 900; expect same:lead == 1; click-part same:trail; expect same:trail == 1.5; click-part same:trail; expect same:trail == 2; click-part same:trail; expect same:trail == 1; click-part same:lead; expect same:lead == 0",
    ),
    // Áudio pelo teclado: com a onda focada, as setas, Home e End mexem nela
    // e a conversa não rola.
    (
        "voice-keys",
        "reveal? waveform kind:conversation; click-part kind:waveform:last 0.5 0.5; mark conversation; key home; expect same:waveform == 0; key right; expect same:waveform > 0; key end; expect same:waveform == 1; key home; expect same:waveform == 0; expect-sum conversation +0",
    ),
    // Documento: o botão baixa; baixando, o mesmo botão gira e a barra
    // aparece; baixado, o botão some.
    (
        "document",
        "reveal? action kind:conversation; click-part kind:action:last; wait 300; expect same:action == 1; expect same:progress present; contracts; wait 3000; expect same:action absent; expect same:progress absent; expect same:trail == 2",
    ),
    // Foto ou vídeo não baixado: o botão com o tamanho baixa; baixando, o
    // Spinner; depois, a mídia.
    (
        "media-download",
        "reveal? download kind:conversation; click-part kind:download:last; wait 300; expect same:download == 1; wait 3000; expect same:download absent",
    ),
    // Documento baixado: a linha abre o arquivo.
    (
        "document-open",
        "reveal? gesture:row kind:conversation; click-part gesture:row:last",
    ),
    // Mídia pronta (foto, vídeo, mapa, prévia do documento): o clique abre.
    (
        "media-open",
        "reveal? gesture:media kind:conversation; click-part gesture:media:last",
    ),
    // Responder: o botão da barra levanta a mensagem acima do compositor,
    // que pega o foco; Enter envia a resposta (uma mensagem a mais, a
    // levantada some). De novo, e o botão de cancelar desfaz.
    (
        "reply",
        "hover-part kind:message:last 0.5 0.5; wait 400; click-part same:reply; wait 600; expect-any reply-preview == 1; type Resposta de teste; mark history; key enter; wait 1200; expect-any reply-preview absent; expect-sum history +1; park; wait 300; hover-part kind:message:last 0.5 0.5; wait 400; click-part same:reply; wait 600; expect-any reply-preview == 1; click-part kind:reply-cancel; wait 800; expect-any reply-preview absent",
    ),
    // O menu "mais" da mensagem: abre com os itens; o último (apagar para
    // mim) tira a mensagem da conversa e fecha o menu.
    (
        "menu",
        "park; wait 300; hover-part kind:message:last 0.5 0.5; wait 400; click-part same:more; wait 500; expect-any menu-item present; mark history; click-part kind:menu-item:last; wait 800; expect-any menu-item absent; expect-sum history -1",
    ),
    // A barra de rolagem: o polegar arrastado até o alto, o meio e o fim
    // fica debaixo do ponteiro a cada quadro e chega às pontas; soltar no
    // alto busca a página anterior sem mover a tela.
    (
        "scrollbar",
        "drag-thumb kind:conversation 0 1200; wait 1200; drag-thumb kind:conversation 0.5 400; drag-thumb kind:conversation 1 800; wait 600; expect-any jump-latest absent",
    ),
    // Rolagem rápida: a roda girando a cada quadro, para cima (as páginas
    // antigas entram sem a tela voltar; a data do dia flutua no alto e some
    // quando a rolagem para) e para baixo.
    (
        "fling",
        "fling kind:conversation 150 40; expect-any sticky-date present; wait 1600; expect-any sticky-date absent; fling kind:conversation 400 30; fling kind:conversation -400 30",
    ),
    // Subir na conversa carrega as páginas antigas; o botão de ir ao fim
    // aparece e leva de volta, rolando.
    (
        "scroll",
        "wheel-part kind:conversation 600 30; wait 800; expect kind:history > 50; expect-any jump-latest present; click-glide kind:jump-latest kind:conversation 1500; wait 300; expect-any jump-latest absent",
    ),
];

/// Constrói de novo a página da janela (o passo `reset`), com `reveal`: a
/// caixa ([`measured`]) que a página deve pôr à vista.
pub type BuildRoot = Rc<dyn Fn(Option<String>, &mut Window, &mut App) -> AnyView>;
/// Grava o último quadro da janela num PNG.
pub type Capture = Rc<dyn Fn(&mut Window, &Path) -> Result<(), String>>;
/// Foca o elemento focável de cima no ponto, sem clicar.
pub type FocusAt = Rc<dyn Fn(&mut Window, Point<Pixels>, &mut App) -> bool>;

/// Como rodar os roteiros de uma janela.
#[derive(Default, Clone)]
pub struct ScriptConfig {
    /// Um roteiro (os passos de uma vez) e, ao terminar, fecha a janela.
    pub script: Option<String>,
    /// Um roteiro por linha da entrada padrão; a janela responde `done` (ou
    /// `error MOTIVO`) na saída padrão a cada um, e `quit` a fecha.
    pub serve: bool,
    pub build: Option<BuildRoot>,
    pub capture: Option<Capture>,
    pub focus_at: Option<FocusAt>,
    /// Onde `shot` grava a captura (com [`Self::capture`]).
    pub shot_dir: Option<PathBuf>,
    /// Onde ficam os marcadores `.shot-NOME` e os `NOME.bounds`.
    pub marker_dir: PathBuf,
    /// `shot` grava também `NOME.bounds` com as caixas de [`measured`].
    pub bounds: bool,
    /// `notch` imprime `notch ms N` (rastro de rolagem).
    pub trace_scroll: bool,
    /// Espera antes do primeiro passo (a primeira página mede tudo).
    pub settle: Duration,
}

thread_local! {
    /// Caixas registradas por [`measured`] no último quadro.
    static BOUNDS: RefCell<BTreeMap<String, Bounds<Pixels>>> = const { RefCell::new(BTreeMap::new()) };
    static BOUNDS_ON: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// A página vazia do `reset` já foi desenhada.
    static BLANK_DRAWN: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Liga o registro de caixas de [`measured`] (o passo `origin` e os
/// arquivos `.bounds`).
pub fn enable_bounds() {
    BOUNDS_ON.with(|on| on.set(true));
}

/// Envolve um elemento para registrar a caixa dele a cada quadro com o nome
/// `id`, com o registro ligado ([`enable_bounds`]); senão devolve o elemento.
pub fn measured(id: impl Into<String>, element: AnyElement) -> AnyElement {
    if !BOUNDS_ON.with(std::cell::Cell::get) {
        return element;
    }
    let id: String = id.into();
    div()
        .relative()
        .flex()
        .flex_col()
        .child(element)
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

/// A caixa registrada com o nome `id` no último quadro.
pub fn bounds_of(id: &str) -> Option<Bounds<Pixels>> {
    BOUNDS.with(|map| map.borrow().get(id).copied())
}

/// `id x y largura altura` de cada caixa registrada, uma por linha.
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

/// Milissegundos do relógio do sistema (rastros de depuração).
pub fn trace_ms() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() % 100_000)
        .unwrap_or(0)
}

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
    Clock(Option<f32>),
    Motion(bool),
    ClickPart(String, f32, f32),
    HoverPart(String, f32, f32),
    DragPart(String, f32, f32),
    WheelPart(String, f32, u32),
    /// A área, a fração da trilha aonde levar o polegar e se segura o
    /// botão parado no fim antes de soltar (ms).
    DragThumb(String, f32, u64),
    /// A área, os pixels de cada giro e quantos giros seguidos.
    Fling(String, f32, u32),
    Expect(String, String, f32),
    ExpectAny(String, String, f32),
    Mark(String),
    /// O tipo, a condição e se conta a soma dos valores (`expect-sum`).
    ExpectCount(String, String, bool),
    /// A parte, o prazo e a duração mínima do movimento (ms).
    Glide(String, u64, u64),
    /// Clica na parte e segue outra desde o clique (`click-glide`), com a
    /// duração mínima do movimento.
    ClickGlide(String, String, u64, u64),
    /// A parte, o mínimo e o máximo (ms) que ela fica no estado (`dwell`).
    Dwell(String, u64, u64),
    /// O tipo, a caixa a rolar, quantas vezes e se pula o roteiro sem achar.
    Reveal(String, String, u32, bool),
    Centered(String, String, f32),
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
        let opt = |ix: usize, default: f32| -> f32 {
            args.get(ix).and_then(|v| v.parse().ok()).unwrap_or(default)
        };
        let at = |ix: usize| point(num(ix), num(ix + 1));
        let rest = || {
            let text = raw.trim_start().strip_prefix(command).unwrap_or("").trim();
            (!text.is_empty()).then(|| text.to_string())
        };
        match command {
            "move" => steps.push(Step::Move(at(0))),
            // O ponteiro fora da janela (nada em hover).
            "park" => steps.push(Step::Move(PARKED)),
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
            "click-part" if !args.is_empty() => steps.push(Step::ClickPart(
                args[0].to_string(),
                opt(1, 0.5),
                opt(2, 0.5),
            )),
            "hover-part" if !args.is_empty() => steps.push(Step::HoverPart(
                args[0].to_string(),
                opt(1, 0.5),
                opt(2, 0.5),
            )),
            "drag-part" if args.len() >= 3 => {
                steps.push(Step::DragPart(args[0].to_string(), num(1), num(2)))
            }
            "drag-thumb" if args.len() >= 2 => steps.push(Step::DragThumb(
                args[0].to_string(),
                num(1).clamp(0., 1.),
                opt(2, 800.).max(0.) as u64,
            )),
            "fling" if args.len() >= 2 => steps.push(Step::Fling(
                args[0].to_string(),
                num(1),
                opt(2, 30.).max(1.) as u32,
            )),
            "wheel-part" if args.len() >= 2 => steps.push(Step::WheelPart(
                args[0].to_string(),
                num(1),
                opt(2, 1.).max(1.) as u32,
            )),
            "expect" if args.len() >= 2 => steps.push(Step::Expect(
                args[0].to_string(),
                args[1].to_string(),
                num(2),
            )),
            "expect-any" if args.len() >= 2 => steps.push(Step::ExpectAny(
                args[0].to_string(),
                args[1].to_string(),
                num(2),
            )),
            "mark" if !args.is_empty() => steps.push(Step::Mark(args[0].to_string())),
            "expect-count" if args.len() >= 2 => steps.push(Step::ExpectCount(
                args[0].to_string(),
                args[1].to_string(),
                false,
            )),
            "expect-sum" if args.len() >= 2 => steps.push(Step::ExpectCount(
                args[0].to_string(),
                args[1].to_string(),
                true,
            )),
            "click-glide" if args.len() >= 3 => steps.push(Step::ClickGlide(
                args[0].to_string(),
                args[1].to_string(),
                num(2).max(0.) as u64,
                opt(3, 0.).max(0.) as u64,
            )),
            "glide" if args.len() >= 2 => steps.push(Step::Glide(
                args[0].to_string(),
                num(1).max(0.) as u64,
                opt(2, 0.).max(0.) as u64,
            )),
            "dwell" if args.len() >= 2 => steps.push(Step::Dwell(
                args[0].to_string(),
                num(1).max(0.) as u64,
                opt(2, 10_000.).max(0.) as u64,
            )),
            "reveal" | "reveal?" if args.len() >= 2 => steps.push(Step::Reveal(
                args[0].to_string(),
                args[1].to_string(),
                opt(2, 80.).max(1.) as u32,
                command == "reveal?",
            )),
            "centered" if args.len() >= 2 => steps.push(Step::Centered(
                args[0].to_string(),
                args[1].to_string(),
                opt(2, 24.),
            )),
            // Um roteiro da suíte de referência ([`CONVERSATION_SUITE`]).
            "suite" if !args.is_empty() => {
                match CONVERSATION_SUITE.iter().find(|(name, _)| *name == args[0]) {
                    Some((_, script)) => {
                        let (inner, inner_errors) = parse(script);
                        steps.extend(inner);
                        errors.extend(inner_errors);
                    }
                    None => errors.push(format!("roteiro `{}` fora da suíte", args[0])),
                }
            }
            "contracts" => steps.push(Step::Contracts),
            "parts" => steps.push(Step::Parts(rest())),
            _ => errors.push(format!("passo desconhecido `{raw}`")),
        }
    }
    (steps, errors)
}

/// Página vazia por um quadro, no `reset`: o estado guardado pelos elementos
/// só sobrevive de um quadro para o outro se o elemento for desenhado de novo.
struct Blank;

impl Render for Blank {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .child(canvas(|_, _, _| BLANK_DRAWN.with(|d| d.set(true)), |_, _, _, _| {}).size_full())
    }
}

/// Quem executa os passos.
struct Runner {
    config: ScriptConfig,
    pointer: Point<f32>,
    pressed: Option<MouseButton>,
    /// As partes que mudavam sozinhas logo antes do gesto em curso.
    restless: BTreeSet<String>,
    origin: Point<f32>,
    input: Option<mpsc::Receiver<String>>,
    /// O instante do último `clock 0`.
    clock: Option<Instant>,
    /// A última parte escolhida por um seletor (`same:`).
    last: Option<Part>,
    /// `mark TIPO`: a contagem e a soma dos valores guardadas.
    marks: BTreeMap<String, (usize, f32)>,
    /// Tipos interativos desenhados e exercitados neste roteiro.
    drawn: BTreeSet<&'static str>,
    exercised: BTreeSet<&'static str>,
    /// `reveal?` não achou: o resto do roteiro não se aplica.
    skipping: bool,
}

/// Ponteiro fora da janela: o hover do primeiro quadro não depende de onde o
/// GPUI achava que o mouse estava.
const PARKED: Point<f32> = Point { x: -100., y: -100. };

/// Inicia os roteiros da janela (nada sem `script` nem `serve`). As partes
/// só são medidas com [`crate::probe::enable`]; quem desenha a raiz chama
/// [`crate::probe::clear`] no começo de cada quadro.
pub fn start(window: &mut Window, cx: &mut App, config: ScriptConfig) {
    if !config.serve && config.script.is_none() {
        return;
    }
    let input = config.serve.then(|| {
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
    let script = config.script.clone().filter(|_| !config.serve);
    let settle = if config.settle.is_zero() {
        Duration::from_millis(1500)
    } else {
        config.settle
    };
    let mut runner = Runner {
        config,
        pointer: PARKED,
        pressed: None,
        restless: BTreeSet::new(),
        origin: point(0., 0.),
        input,
        clock: None,
        last: None,
        marks: BTreeMap::new(),
        drawn: BTreeSet::new(),
        exercised: BTreeSet::new(),
        skipping: false,
    };
    window
        .spawn(cx, async move |cx| {
            wait(cx, settle.as_millis() as u64).await;
            dispatch(cx, mouse_move(PARKED, None));
            wait(cx, 200).await;
            if let Some(script) = script {
                let (steps, errors) = parse(&script);
                for error in errors {
                    eprintln!("script: FALHOU {error}");
                }
                for step in steps {
                    if runner.skipping {
                        break;
                    }
                    if let Err(error) = runner.step(cx, step).await {
                        eprintln!("script: {error}");
                    }
                    wait(cx, 60).await;
                }
                runner.report_coverage();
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

/// O componente da parte: a chave sem o `/parte` do fim.
fn owner(part: &Part) -> &str {
    part.key
        .rsplit_once('/')
        .map_or(part.key.as_str(), |(o, _)| o)
}

fn center(b: &Bounds<Pixels>) -> (f32, f32) {
    (
        f32::from(b.origin.x) + f32::from(b.size.width) / 2.,
        f32::from(b.origin.y) + f32::from(b.size.height) / 2.,
    )
}

/// As partes como texto comparável (caixa e valor de cada uma) e os avisos
/// ([`crate::probe::note`]).
fn snapshot(parts: &[Part]) -> Vec<(String, [i32; 4], Option<i32>)> {
    std::iter::once((
        "notes".to_string(),
        [0; 4],
        Some(crate::probe::notes() as i32),
    ))
    .chain(parts.iter().map(|p| {
        let b = p.bounds;
        (
            p.key.clone(),
            [
                (f32::from(b.origin.x) * 2.).round() as i32,
                (f32::from(b.origin.y) * 2.).round() as i32,
                (f32::from(b.size.width) * 2.).round() as i32,
                (f32::from(b.size.height) * 2.).round() as i32,
            ],
            p.value.map(|v| (v * 1000.).round() as i32),
        )
    }))
    .collect()
}

/// As chaves que mudaram (caixa ou valor), apareceram ou sumiram entre duas
/// medidas.
fn changed_keys(
    a: &[(String, [i32; 4], Option<i32>)],
    b: &[(String, [i32; 4], Option<i32>)],
) -> BTreeSet<String> {
    let map = |list: &[(String, [i32; 4], Option<i32>)]| {
        list.iter()
            .map(|(k, bounds, value)| (k.clone(), (*bounds, *value)))
            .collect::<BTreeMap<_, _>>()
    };
    let (a, b) = (map(a), map(b));
    a.keys()
        .chain(b.keys())
        .filter(|key| a.get(*key) != b.get(*key))
        .cloned()
        .collect()
}

/// Uma linha na saída padrão, já enviada.
fn say(line: &str) {
    use std::io::Write as _;
    let mut out = std::io::stdout().lock();
    writeln!(out, "{line}").ok();
    out.flush().ok();
}

fn compare(op: &str, actual: f32, value: f32) -> Result<bool, String> {
    Ok(match op {
        "==" => (actual - value).abs() < 1e-3,
        ">" => actual > value,
        "<" => actual < value,
        "~" => (actual - value).abs() <= 0.06,
        _ => return Err(format!("expect: operador `{op}` desconhecido")),
    })
}

impl Runner {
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

    fn at(&self, at: Point<f32>) -> Point<f32> {
        point(at.x + self.origin.x, at.y + self.origin.y)
    }

    /// As partes do último quadro, anotando os tipos interativos desenhados.
    fn parts(&mut self) -> Vec<Part> {
        let parts = crate::probe::parts();
        for part in &parts {
            if crate::probe::is_interactive(part) {
                self.drawn.insert(part.kind);
            }
        }
        parts
    }

    /// A parte do seletor no último quadro.
    fn select(&mut self, cx: &mut AsyncWindowContext, selector: &str) -> Option<Part> {
        let parts = self.parts();
        let window = cx
            .update(|window, _| window.viewport_size())
            .ok()
            .map(|s| (f32::from(s.width), f32::from(s.height)));
        // À vista: o centro da parte que sobra depois dos recortes (as linhas
        // da conversa acima da área dela também são desenhadas), dentro da
        // janela, e pelo menos metade da altura dela.
        let on_screen = |p: &Part| {
            let seen = crate::probe::visible(p);
            let (x, y) = center(&seen);
            f32::from(seen.size.height) >= f32::from(p.bounds.size.height) / 2. - 0.5
                && f32::from(seen.size.width) > 0.
                && window.is_none_or(|(w, h)| x >= 0. && y >= 0. && x <= w && y <= h)
        };
        let typed = selector
            .strip_prefix("kind:")
            .map(|spec| (spec, false))
            .or_else(|| selector.strip_prefix("gesture:").map(|spec| (spec, true)));
        let found = if let Some((spec, gesture)) = typed {
            let (kind, which) = spec.split_once(':').unwrap_or((spec, "0"));
            let mut of_kind: Vec<&Part> = parts
                .iter()
                .filter(|p| p.kind == kind && on_screen(p))
                .collect();
            // Com partes do tipo que têm gesto, só elas (a linha de um
            // documento baixado abre; a de um áudio, não).
            if gesture || of_kind.iter().any(|p| crate::probe::is_interactive(p)) {
                of_kind.retain(|p| crate::probe::is_interactive(p));
            }
            of_kind.sort_by(|a, b| center(&a.bounds).1.total_cmp(&center(&b.bounds).1));
            if let Some(value) = which.strip_prefix('=') {
                let value: f32 = value.parse().unwrap_or(f32::NAN);
                of_kind
                    .into_iter()
                    .find(|p| p.value.is_some_and(|v| (v - value).abs() < 1e-3))
                    .cloned()
            } else if which == "last" {
                of_kind.last().copied().cloned()
            } else {
                of_kind
                    .get(which.parse::<usize>().unwrap_or(0))
                    .copied()
                    .cloned()
            }
        } else if let Some(kind) = selector.strip_prefix("near:") {
            let pointer = self.pointer;
            parts
                .iter()
                .filter(|p| p.kind == kind && on_screen(p))
                .min_by(|a, b| {
                    let d = |p: &Part| {
                        let (x, y) = center(&p.bounds);
                        (x - pointer.x).powi(2) + (y - pointer.y).powi(2)
                    };
                    d(a).total_cmp(&d(b))
                })
                .cloned()
        } else if let Some(kind) = selector.strip_prefix("same:") {
            let last = self.last.as_ref().map(|p| owner(p).to_string());
            parts
                .iter()
                .find(|p| p.kind == kind && last.as_deref() == Some(owner(p)))
                .cloned()
        } else {
            parts.iter().find(|p| matches(&p.key, selector)).cloned()
        };
        if let Some(part) = &found {
            self.last = Some(part.clone());
        }
        found
    }

    /// A parte do seletor, parada: duas medidas seguidas iguais (a página
    /// pode ainda estar rolando; clicar antes acerta onde a parte estava).
    async fn part(&mut self, cx: &mut AsyncWindowContext, selector: &str) -> Result<Part, String> {
        let mut last: Option<Part> = None;
        for _ in 0..40 {
            refresh(cx).await;
            let now = self.select(cx, selector);
            if let (Some(a), Some(b)) = (&last, &now)
                && a.bounds == b.bounds
                && a.key == b.key
            {
                return Ok(b.clone());
            }
            last = now;
        }
        Err(format!(
            "FALHOU parte `{selector}` {} (medidas ligadas?)",
            if last.is_some() {
                "não parou de se mover"
            } else {
                "não desenhada"
            }
        ))
    }

    /// As partes que mudam sozinhas agora (um áudio tocando, uma barra
    /// entrando, uma página chegando): duas medidas a 150 ms uma da outra.
    async fn restless(&mut self, cx: &mut AsyncWindowContext) -> BTreeSet<String> {
        let a = snapshot(&self.parts());
        wait(cx, 150).await;
        refresh(cx).await;
        let b = snapshot(&self.parts());
        changed_keys(&a, &b)
    }

    /// Um gesto deve mudar alguma parte medida em até 600 ms. Partes que já
    /// mudavam sozinhas antes do gesto (`restless`) não contam: um botão
    /// morto não passa por causa de outra coisa animando na tela.
    async fn effect(
        &mut self,
        cx: &mut AsyncWindowContext,
        before: &[(String, [i32; 4], Option<i32>)],
        what: &str,
    ) -> Result<(), String> {
        let restless = std::mem::take(&mut self.restless);
        for _ in 0..10 {
            wait(cx, 60).await;
            cx.update(|window, _| window.refresh()).ok();
            wait(cx, 0).await;
            let now = snapshot(&self.parts());
            if changed_keys(before, &now)
                .iter()
                .any(|key| !restless.contains(key))
            {
                return Ok(());
            }
        }
        Err(format!("FALHOU gesto sem efeito: {what}"))
    }

    fn report_coverage(&self) {
        let list = |set: &BTreeSet<&'static str>| set.iter().copied().collect::<Vec<_>>().join(",");
        println!(
            "script: cobertura desenhados={} exercitados={}",
            list(&self.drawn),
            list(&self.exercised)
        );
    }

    async fn pointer_to(&mut self, cx: &mut AsyncWindowContext, part: &Part, fx: f32, fy: f32) {
        let b = part.bounds;
        // O ponto pedido, trazido para a parte à vista (o resto está coberto).
        let seen = crate::probe::visible(part);
        let clamp = |v: f32, lo: Pixels, size: Pixels| {
            let lo = f32::from(lo);
            v.clamp(lo + 1., (lo + f32::from(size) - 1.).max(lo + 1.))
        };
        let at = point(
            clamp(
                f32::from(b.origin.x) + f32::from(b.size.width) * fx,
                seen.origin.x,
                seen.size.width,
            ),
            clamp(
                f32::from(b.origin.y) + f32::from(b.size.height) * fy,
                seen.origin.y,
                seen.size.height,
            ),
        );
        self.pointer = at;
        dispatch(cx, mouse_move(at, None));
        wait(cx, 60).await;
    }

    fn exercised(&mut self, part: &Part) {
        if crate::probe::is_interactive(part) {
            self.exercised.insert(part.kind);
        }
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
                self.wheel(cx, at, dy);
            }
            Step::Notch(at, notches) => {
                if self.config.trace_scroll {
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
            Step::Shot(name) => self.shot(cx, &name).await?,
            Step::FocusAt(at) => {
                let at = self.at(at);
                let Some(focus_at) = self.config.focus_at.clone() else {
                    return Err("focus X Y: esta janela não sabe focar por ponto".into());
                };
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
                let Some(bounds) = bounds_of(&id) else {
                    return Err(format!("origin: a caixa `{id}` não foi desenhada"));
                };
                self.origin = point(f32::from(bounds.origin.x), f32::from(bounds.origin.y));
            }
            Step::Reset(reveal) => self.reset(cx, reveal).await?,
            Step::Clock(at) => {
                let frozen = at.map(|ms| {
                    let base = match (ms, self.clock) {
                        (ms, Some(base)) if ms > 0. => base,
                        _ => *self.clock.insert(Instant::now()),
                    };
                    base + Duration::from_secs_f32(ms / 1000.)
                });
                crate::clock::freeze(frozen);
                cx.update(|window, _| window.refresh()).ok();
            }
            Step::ClickPart(selector, fx, fy) => {
                let part = self.part(cx, &selector).await?;
                self.exercised(&part);
                // O mesmo ritmo do `click` (um passo por quadro): o GPUI só
                // acha o alvo do aperto depois de um quadro com o ponteiro em
                // cima dele. O efeito conta a partir do hover (que já pode
                // mudar algo, como a barra de ações): compara depois dele.
                self.pointer_to(cx, &part, fx, fy).await;
                refresh(cx).await;
                self.restless = self.restless(cx).await;
                let before = snapshot(&self.parts());
                let at = self.pointer;
                dispatch(cx, mouse_down(at));
                wait(cx, 60).await;
                dispatch(cx, mouse_up(at));
                self.effect(cx, &before, &format!("clique em {}", part.key))
                    .await?;
            }
            Step::HoverPart(selector, fx, fy) => {
                let part = self.part(cx, &selector).await?;
                self.exercised(&part);
                self.restless = self.restless(cx).await;
                let before = snapshot(&self.parts());
                self.pointer_to(cx, &part, fx, fy).await;
                self.effect(cx, &before, &format!("ponteiro sobre {}", part.key))
                    .await?;
            }
            Step::DragPart(selector, from, to) => {
                let part = self.part(cx, &selector).await?;
                self.exercised(&part);
                let before = snapshot(&self.parts());
                let b = part.bounds;
                let x = |f: f32| f32::from(b.origin.x) + f32::from(b.size.width) * f;
                let y = f32::from(b.origin.y) + f32::from(b.size.height) / 2.;
                let origin = std::mem::replace(&mut self.origin, point(0., 0.));
                let result =
                    Box::pin(self.step(cx, Step::Drag(point(x(from), y), point(x(to), y)))).await;
                self.origin = origin;
                result?;
                self.effect(cx, &before, &format!("arraste em {}", part.key))
                    .await?;
            }
            Step::DragThumb(area, to, hold) => self.drag_thumb(cx, &area, to, hold).await?,
            Step::Fling(area, dy, times) => self.fling(cx, &area, dy, times).await?,
            Step::WheelPart(selector, dy, times) => {
                let part = self.part(cx, &selector).await?;
                self.exercised(&part);
                let before = snapshot(&self.parts());
                let (x, y) = center(&part.bounds);
                for _ in 0..times {
                    self.wheel(cx, point(x, y), dy);
                    wait(cx, 30).await;
                }
                self.effect(cx, &before, &format!("roda sobre {}", part.key))
                    .await?;
            }
            Step::Expect(selector, op, value) => {
                refresh(cx).await;
                let found = self.select(cx, &selector);
                let ok = match (op.as_str(), &found) {
                    ("present", found) => found.is_some(),
                    ("absent", found) => found.is_none(),
                    (_, None) => false,
                    (op, Some(part)) => compare(op, part.value.unwrap_or(f32::NAN), value)?,
                };
                let seen = found.map_or("ausente".to_string(), |p| {
                    p.value
                        .map_or("sem valor".to_string(), |v| format!("{v:.3}"))
                });
                if ok {
                    println!("script: ok {selector} {op} {value} ({seen})");
                } else {
                    eprintln!("script: FALHOU expect {selector} {op} {value} (medido: {seen})");
                }
            }
            Step::ExpectAny(kind, op, value) => {
                refresh(cx).await;
                let parts: Vec<Part> = self
                    .parts()
                    .into_iter()
                    .filter(|p| p.kind == kind)
                    .collect();
                let ok = match op.as_str() {
                    "present" => !parts.is_empty(),
                    "absent" => parts.is_empty(),
                    op => {
                        let mut any = false;
                        for part in &parts {
                            any |= compare(op, part.value.unwrap_or(f32::NAN), value)?;
                        }
                        any
                    }
                };
                let values: Vec<String> = parts
                    .iter()
                    .filter_map(|p| p.value)
                    .take(12)
                    .map(|v| format!("{v:.2}"))
                    .collect();
                if ok {
                    println!("script: ok algum {kind} {op} {value}");
                } else {
                    eprintln!(
                        "script: FALHOU expect-any {kind} {op} {value} ({} desenhadas; valores {})",
                        parts.len(),
                        values.join(" ")
                    );
                }
            }
            Step::Mark(kind) => {
                refresh(cx).await;
                let parts = self.parts();
                let of_kind = parts.iter().filter(|p| p.kind == kind);
                let count = of_kind.clone().count();
                let sum = of_kind.filter_map(|p| p.value).sum();
                self.marks.insert(kind, (count, sum));
            }
            Step::ExpectCount(kind, spec, sum) => {
                refresh(cx).await;
                let parts = self.parts();
                let of_kind = parts.iter().filter(|p| p.kind == kind);
                let count = if sum {
                    of_kind.filter_map(|p| p.value).sum::<f32>()
                } else {
                    of_kind.count() as f32
                };
                let marked = self.marks.get(&kind).copied().unwrap_or((0, 0.));
                let base = if sum { marked.1 } else { marked.0 as f32 };
                let (ok, wanted) = if let Some(n) = spec.strip_prefix('+') {
                    let n: f32 = n.parse().unwrap_or(0.);
                    (count == base + n, format!("{}", base + n))
                } else if let Some(n) = spec.strip_prefix('-') {
                    let n: f32 = n.parse().unwrap_or(0.);
                    (count == base - n, format!("{}", base - n))
                } else {
                    let (op, n) =
                        spec.split_at(spec.find(|c: char| c.is_ascii_digit()).unwrap_or(0));
                    let n: f32 = n.parse().unwrap_or(0.);
                    (compare(op, count, n)?, format!("{op}{n}"))
                };
                let what = if sum { "expect-sum" } else { "expect-count" };
                if ok {
                    println!("script: ok {what} {kind}: {count}");
                } else {
                    eprintln!("script: FALHOU {what} {kind}: {count} (esperado {wanted})");
                }
            }
            Step::Glide(selector, ms, min) => self.glide(cx, &selector, ms, min).await?,
            Step::Dwell(selector, min, max) => self.dwell(cx, &selector, min, max).await?,
            Step::ClickGlide(selector, track, ms, min) => {
                let part = self.part(cx, &selector).await?;
                self.exercised(&part);
                self.pointer_to(cx, &part, 0.5, 0.5).await;
                refresh(cx).await;
                let at = self.pointer;
                dispatch(cx, mouse_down(at));
                wait(cx, 60).await;
                dispatch(cx, mouse_up(at));
                // Sem esperar o efeito: a rolagem é seguida desde o clique (o
                // `glide` reprova o clique que não move nada).
                self.glide(cx, &track, ms, min).await?;
            }
            Step::Reveal(kind, container, tries, optional) => {
                let wanted = if kind.contains(':') {
                    kind.clone()
                } else {
                    format!("kind:{kind}")
                };
                for _ in 0..tries {
                    refresh(cx).await;
                    if self.select(cx, &wanted).is_some() {
                        println!("script: ok {kind} à vista");
                        return Ok(());
                    }
                    let Some(boxed) = self.select(cx, &container) else {
                        return Err(format!("FALHOU reveal: `{container}` não desenhada"));
                    };
                    let (x, y) = center(&boxed.bounds);
                    self.wheel(cx, point(x, y), 200.);
                    wait(cx, 80).await;
                }
                if optional {
                    println!("script: pulado, nenhuma parte {kind} na conversa");
                    self.skipping = true;
                } else {
                    eprintln!("script: FALHOU reveal: nenhuma parte {kind} à vista");
                }
            }
            Step::Centered(selector, container, tol) => {
                refresh(cx).await;
                let (Some(part), Some(boxed)) =
                    (self.select(cx, &selector), self.select(cx, &container))
                else {
                    eprintln!(
                        "script: FALHOU centered: `{selector}` ou `{container}` não desenhada"
                    );
                    return Ok(());
                };
                let off = center(&part.bounds).1 - center(&boxed.bounds).1;
                if off.abs() <= tol {
                    println!("script: ok {} centrada ({off:.1} px)", part.key);
                } else {
                    eprintln!(
                        "script: FALHOU centered {}: {off:.1} px do centro de {} (tolerância {tol})",
                        part.key, boxed.key
                    );
                }
            }
            Step::Parts(filter) => {
                refresh(cx).await;
                for part in self.parts() {
                    if filter
                        .as_ref()
                        .is_some_and(|f| !part.key.contains(f.as_str()))
                    {
                        continue;
                    }
                    let b = part.bounds;
                    let c = part.corners;
                    println!(
                        "part {} {}{} x={} y={} w={} h={} raios={}/{}/{}/{} valor={:?}",
                        part.key,
                        part.kind,
                        if crate::probe::is_interactive(&part) {
                            " (gesto)"
                        } else {
                            ""
                        },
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
                let parts = self.parts();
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
                    use crate::kit::base::{ReduceMotionPreference, set_reduce_motion_preference};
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

    fn wheel(&mut self, cx: &mut AsyncWindowContext, at: Point<f32>, dy: f32) {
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

    /// O polegar da barra vertical dentro da área `area` e a trilha dele.
    fn thumb_in(&mut self, area: &Part) -> Option<(Part, Part)> {
        let parts = self.parts();
        let a = area.bounds;
        let inside = |p: &Part| {
            let (x, y) = center(&p.bounds);
            x >= f32::from(a.left()) - 1.
                && x <= f32::from(a.right()) + 1.
                && y >= f32::from(a.top()) - 1.
                && y <= f32::from(a.bottom()) + 1.
        };
        let thumb = parts
            .iter()
            .filter(|p| p.kind == "scrollbar" && inside(p))
            // A área mais de dentro: a trilha mais curta.
            .min_by(|x, y| {
                f32::from(x.bounds.size.height).total_cmp(&f32::from(y.bounds.size.height))
            })?
            .clone();
        let track = parts
            .iter()
            .find(|p| p.kind == "scrollbar-track" && owner(p) == owner(&thumb))?
            .clone();
        Some((thumb, track))
    }

    /// Arrasta o polegar da barra vertical da área `area` com o botão
    /// apertado, como uma pessoa (um movimento a cada quadro), até a fração
    /// `to` da trilha (0: o alto; 1: o fim; nas pontas, passa 24 px além),
    /// segura `hold` ms e solta. Reprova (`FALHOU polegar`) se, em algum
    /// quadro, o polegar ficar a mais de 4 px de onde o ponteiro o leva, andar
    /// contra o ponteiro ou não chegar à fração pedida: o arrasto que pisca,
    /// salta ou para antes do alto.
    async fn drag_thumb(
        &mut self,
        cx: &mut AsyncWindowContext,
        area: &str,
        to: f32,
        hold: u64,
    ) -> Result<(), String> {
        const TOLERANCE: f32 = 4.;
        let area = self.part(cx, area).await?;
        let (thumb, _) = self
            .thumb_in(&area)
            .ok_or_else(|| format!("FALHOU drag-thumb: {} sem barra de rolagem", area.key))?;
        // O ponteiro chega ao polegar antes de apertar (a pessoa passa pela
        // área: a barra aparece e a lista termina de medir as linhas).
        let (hx, hy) = center(&thumb.bounds);
        self.pointer = point(hx, hy);
        dispatch(cx, mouse_move(self.pointer, None));
        for _ in 0..4 {
            refresh(cx).await;
        }
        let area = self.part(cx, &area.key).await?;
        let (thumb, track) = self
            .thumb_in(&area)
            .ok_or_else(|| format!("FALHOU drag-thumb: {} sem barra de rolagem", area.key))?;
        let area_key = area.key.clone();
        self.exercised(&thumb);
        let key = thumb.key.clone();
        let top = |b: &Bounds<Pixels>| f32::from(b.origin.y);
        let track_top = top(&track.bounds);
        let room = f32::from(track.bounds.size.height) - f32::from(thumb.bounds.size.height);
        let (x, y0) = center(&thumb.bounds);
        let start_top = top(&thumb.bounds);
        let mut goal = track_top + room * to + (y0 - start_top);
        if to <= 0. {
            goal -= 24.;
        } else if to >= 1. {
            goal += 24.;
        }
        let expected = |pointer: f32| (start_top + pointer - y0).clamp(track_top, track_top + room);
        let direction = (goal - y0).signum();
        self.pointer = point(x, y0);
        dispatch(cx, mouse_move(self.pointer, None));
        wait(cx, 40).await;
        dispatch(cx, mouse_down(self.pointer));
        self.pressed = Some(MouseButton::Left);
        wait(cx, 40).await;
        let mut worst = 0f32;
        let mut against = 0f32;
        let mut previous = start_top;
        let mut samples = 0;
        // O ponteiro do movimento anterior: o polegar pode estar um quadro
        // atrás (a amostra chega antes do quadro do último movimento).
        let mut last_pointer = y0;
        let mut check = |runner: &mut Self, pointer: f32| {
            let Some(part) = runner.parts().into_iter().find(|p| p.key == key) else {
                return;
            };
            let now = top(&part.bounds);
            let off = (now - expected(pointer))
                .abs()
                .min((now - expected(last_pointer)).abs());
            last_pointer = pointer;
            if off > TOLERANCE && off > worst {
                println!(
                    "script: drag-thumb quadro {samples}: polegar em {now:.1}, esperado {:.1} (fração {:.3})",
                    expected(pointer),
                    part.value.unwrap_or(f32::NAN)
                );
            }
            worst = worst.max(off);
            against = against.max((previous - now) * direction);
            previous = now;
            samples += 1;
        };
        // Apertado e parado: o polegar não sai do lugar.
        refresh(cx).await;
        check(self, y0);
        let moves = 45;
        for i in 1..=moves {
            let y = y0 + (goal - y0) * i as f32 / moves as f32;
            self.pointer = point(x, y);
            dispatch(cx, mouse_move(self.pointer, Some(MouseButton::Left)));
            cx.update(|window, _| window.refresh()).ok();
            wait(cx, 40).await;
            check(self, y);
        }
        // Parado no fim com o botão apertado: páginas que chegam não podem
        // tirar o polegar de baixo do ponteiro.
        let held = Instant::now();
        while held.elapsed() < Duration::from_millis(hold) {
            cx.update(|window, _| window.refresh()).ok();
            wait(cx, 60).await;
            check(self, goal);
        }
        let reached = self
            .parts()
            .into_iter()
            .find(|p| p.key == key)
            .and_then(|p| p.value)
            .unwrap_or(f32::NAN);
        let area_value = |runner: &mut Self| {
            runner
                .parts()
                .into_iter()
                .find(|p| p.key == area_key)
                .and_then(|p| p.value)
        };
        let before_release = area_value(self);
        dispatch(cx, mouse_up(self.pointer));
        self.pressed = None;
        // Solto: o que chegar depois (páginas que esperavam o arrasto) não
        // move a tela (a área com valor: a distância até o fim na conversa,
        // que não muda com linhas entrando acima).
        for _ in 0..8 {
            refresh(cx).await;
        }
        let after_release = area_value(self);
        if let (Some(a), Some(b)) = (before_release, after_release)
            && (a - b).abs() > 2.
        {
            eprintln!(
                "script: FALHOU polegar {key}: a tela andou {:.0} px depois de soltar",
                (b - a).abs()
            );
        }
        println!(
            "script: drag-thumb {key} até {to}: {samples} quadros, maior distância do ponteiro {worst:.1} px, maior recuo {against:.1} px, fração {reached:.3}"
        );
        if worst > TOLERANCE || against > 1. {
            eprintln!(
                "script: FALHOU polegar {key}: saiu de baixo do ponteiro ({worst:.1} px; recuo {against:.1} px; tolerância {TOLERANCE} px)"
            );
        }
        if (reached - to).abs() > 0.01 || reached.is_nan() {
            eprintln!(
                "script: FALHOU polegar {key}: parou em {reached:.3}, pedido {to} (não chegou à ponta)"
            );
        }
        Ok(())
    }

    /// Rolagem rápida: `times` giros de `dy` px da roda sobre a área, um a
    /// cada quadro, seguindo o valor da área (a distância até o fim, na
    /// conversa). Reprova (`FALHOU rolagem`) se ela andar contra o giro (a
    /// tela que volta quando uma página entra) ou saltar mais de 4 giros num
    /// quadro.
    async fn fling(
        &mut self,
        cx: &mut AsyncWindowContext,
        area: &str,
        dy: f32,
        times: u32,
    ) -> Result<(), String> {
        let part = self.part(cx, area).await?;
        self.exercised(&part);
        let key = part.key.clone();
        let (x, y) = center(&part.bounds);
        let value = |runner: &mut Self| {
            runner
                .parts()
                .into_iter()
                .find(|p| p.key == key)
                .map(|p| p.value.unwrap_or(center(&p.bounds).1))
        };
        // Giro positivo sobe: a distância até o fim cresce.
        let direction = dy.signum();
        let mut previous = value(self).unwrap_or(0.);
        let first = previous;
        let mut against = 0f32;
        let mut biggest = 0f32;
        for _ in 0..times {
            self.wheel(cx, point(x, y), dy);
            cx.update(|window, _| window.refresh()).ok();
            wait(cx, 33).await;
            if let Some(now) = value(self) {
                let step = (now - previous) * direction;
                if step > dy.abs() * 4. {
                    let loaded = self
                        .parts()
                        .into_iter()
                        .find(|p| p.kind == "history")
                        .and_then(|p| p.value);
                    println!(
                        "script: fling {key}: salto de {step:.0} px ({previous:.0} -> {now:.0}; carregadas {loaded:?})"
                    );
                }
                against = against.max(-step);
                biggest = biggest.max(step);
                previous = now;
            }
        }
        // Assenta (a página que pediu chega) e confere de novo.
        for _ in 0..12 {
            cx.update(|window, _| window.refresh()).ok();
            wait(cx, 60).await;
            if let Some(now) = value(self) {
                let step = (now - previous) * direction;
                against = against.max(-step);
                biggest = biggest.max(step);
                previous = now;
            }
        }
        let moved = (previous - first) * direction;
        println!(
            "script: fling {key}: andou {moved:.0} px em {times} giros de {dy} px, maior passo {biggest:.0} px, maior recuo {against:.0} px"
        );
        if against > 2. || biggest > dy.abs() * 4. || moved < dy.abs() {
            eprintln!(
                "script: FALHOU rolagem {key}: recuo {against:.0} px, maior passo {biggest:.0} px (giro {dy} px), andou {moved:.0} px"
            );
        }
        Ok(())
    }

    /// Segue a parte a cada quadro por `ms` e reprova o movimento que não
    /// anima: o último trecho contínuo precisa de 3 quadros ou mais.
    async fn glide(
        &mut self,
        cx: &mut AsyncWindowContext,
        selector: &str,
        ms: u64,
        min_ms: u64,
    ) -> Result<(), String> {
        let start = Instant::now();
        let mut samples: Vec<f32> = Vec::new();
        let mut times: Vec<Instant> = Vec::new();
        let mut key: Option<String> = None;
        let mut moved_at: Option<Instant> = None;
        while start.elapsed() < Duration::from_millis(ms) {
            if moved_at.is_some_and(|at| at.elapsed() > Duration::from_millis(150)) {
                break;
            }
            cx.update(|window, _| window.refresh()).ok();
            wait(cx, 8).await;
            let parts = self.parts();
            // A mesma parte do começo ao fim (a primeira que o seletor achou).
            let part = match &key {
                Some(k) => parts.iter().find(|p| &p.key == k).cloned(),
                None => self.select(cx, selector),
            };
            let Some(part) = part else { continue };
            key.get_or_insert(part.key.clone());
            let value = part.value.unwrap_or(center(&part.bounds).1);
            if samples.last() != Some(&value) {
                if !samples.is_empty() {
                    moved_at = Some(Instant::now());
                }
                samples.push(value);
                times.push(Instant::now());
            }
        }
        let Some(key) = key else {
            eprintln!("script: FALHOU glide `{selector}` não desenhada");
            return Ok(());
        };
        if samples.len() < 2 {
            eprintln!("script: FALHOU glide {key}: não se moveu");
            return Ok(());
        }
        let steps: Vec<f32> = samples.windows(2).map(|w| w[1] - w[0]).collect();
        let total: f32 = steps.iter().map(|s| s.abs()).sum();
        let frames = animated_tail(&steps);
        let biggest = steps.iter().map(|s| s.abs()).fold(0., f32::max);
        println!(
            "script: glide {key}: {} quadros com movimento, {total:.0} px, maior passo {biggest:.0} px, trecho animado final {frames} quadros",
            steps.len()
        );
        if frames < 3 {
            eprintln!(
                "script: FALHOU glide {key}: a rolagem salta (trecho animado final de {frames} quadro(s); mínimo 3)"
            );
        }
        // Rápida demais para acompanhar: quanto durou o trecho animado final
        // (o salto de longe não conta; o caminho que a pessoa vê, sim).
        let n = times.len();
        let lasted = if frames > 0 && n > frames {
            times[n - 1]
                .saturating_duration_since(times[n - 1 - frames])
                .as_millis() as u64
        } else {
            0
        };
        println!("script: glide {key}: trecho animado de {lasted} ms");
        if lasted < min_ms {
            eprintln!(
                "script: FALHOU glide {key}: a rolagem animada durou {lasted} ms (mínimo {min_ms} ms para acompanhar)"
            );
        }
        Ok(())
    }

    /// Quanto tempo a parte do seletor fica com valor 1 (o destaque da
    /// citação): reprova abaixo de `min` ms (some rápido demais para ver) ou
    /// acima de `max` (não some). Começa a contar quando a parte aparece com
    /// valor 1.
    async fn dwell(
        &mut self,
        cx: &mut AsyncWindowContext,
        selector: &str,
        min: u64,
        max: u64,
    ) -> Result<(), String> {
        let deadline = Instant::now() + Duration::from_millis(max + 2000);
        let mut key: Option<String> = None;
        let mut on_since: Option<Instant> = None;
        let mut lasted = None;
        while Instant::now() < deadline {
            cx.update(|window, _| window.refresh()).ok();
            wait(cx, 30).await;
            let part = match &key {
                Some(k) => self.parts().into_iter().find(|p| &p.key == k),
                None => self.select(cx, selector),
            };
            let on = part
                .as_ref()
                .is_some_and(|p| p.value.is_some_and(|v| v >= 0.5));
            if let Some(part) = &part
                && key.is_none()
                && on
            {
                key = Some(part.key.clone());
            }
            match (on, on_since) {
                (true, None) => on_since = Some(Instant::now()),
                (false, Some(since)) => {
                    lasted = Some(since.elapsed().as_millis() as u64);
                    break;
                }
                _ => {}
            }
        }
        let what = key.unwrap_or_else(|| selector.to_string());
        match (on_since, lasted) {
            (None, _) => eprintln!("script: FALHOU dwell {what}: nunca ficou no estado"),
            (Some(_), None) => {
                eprintln!("script: FALHOU dwell {what}: não saiu do estado em {max} ms")
            }
            (Some(_), Some(ms)) => {
                println!("script: dwell {what}: {ms} ms");
                if ms < min {
                    eprintln!(
                        "script: FALHOU dwell {what}: durou {ms} ms (mínimo {min} ms para a pessoa ver)"
                    );
                } else if ms > max {
                    eprintln!("script: FALHOU dwell {what}: durou {ms} ms (máximo {max} ms)");
                }
            }
        }
        Ok(())
    }

    async fn shot(&mut self, cx: &mut AsyncWindowContext, name: &str) -> Result<(), String> {
        // Deixa a interação assentar (animações de 150 ms).
        wait(cx, 400).await;
        let capture = |cx: &mut AsyncWindowContext, path: &Path, capture: &Capture| {
            cx.update(|window, _| capture(window, path))
                .map_err(|e| format!("captura: {e}"))?
        };
        if self.input.is_some() {
            for line in bounds_text().lines() {
                say(&format!("bounds {line}"));
            }
            if let (Some(dir), Some(cap)) = (&self.config.shot_dir, &self.config.capture) {
                let path = dir.join(format!("{name}.png"));
                capture(cx, &path, cap)?;
                say(&format!("saved {name}"));
            } else {
                say(&format!("shot {name}"));
                match self.next_line(cx).await {
                    Some(line) if line.trim() == "ok" => {}
                    other => return Err(format!("captura de {name} sem `ok`: {other:?}")),
                }
            }
            return Ok(());
        }
        if self.config.bounds {
            let path = self.config.marker_dir.join(format!("{name}.bounds"));
            std::fs::write(path, bounds_text()).ok();
        }
        if let (Some(dir), Some(cap)) = (&self.config.shot_dir, &self.config.capture) {
            let path = dir.join(format!("{name}.png"));
            return capture(cx, &path, cap);
        }
        let marker = self.config.marker_dir.join(format!(".shot-{name}"));
        if std::fs::write(&marker, b"").is_ok() {
            for _ in 0..200 {
                if !marker.exists() {
                    break;
                }
                wait(cx, 50).await;
            }
        }
        Ok(())
    }

    /// Volta a janela ao estado de quando abriu, sem abrir outro processo:
    /// solta o botão, tira o ponteiro e o foco, desenha um quadro sem a página
    /// (o estado dos elementos some) e constrói a página de novo, com
    /// `reveal` à vista. Espera a caixa dele parar de mudar.
    async fn reset(
        &mut self,
        cx: &mut AsyncWindowContext,
        reveal: Option<String>,
    ) -> Result<(), String> {
        let Some(build) = self.config.build.clone() else {
            return Err("reset: esta janela não sabe se reconstruir".into());
        };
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
        // Com 12 janelas dividindo a GPU, um quadro passou de 2 s duas vezes;
        // 5 s ainda acusa uma janela que parou de desenhar.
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
        let wanted = reveal.clone();
        cx.update(move |window, cx| {
            let view = build(wanted, window, cx);
            window.replace_root(cx, |window, cx| Root::new(view, window, cx));
        })
        .map_err(|e| format!("reset: {e}"))?;
        wait(cx, 300).await;
        match reveal {
            Some(id) => {
                let mut last = None;
                let mut same = 0;
                for _ in 0..54 {
                    let now = bounds_of(&id);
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
                    return Err(format!("reset: a caixa `{id}` não foi desenhada"));
                }
            }
            None => wait(cx, 1200).await,
        }
        dispatch(cx, mouse_move(PARKED, None));
        wait(cx, 200).await;
        Ok(())
    }
}

/// Quantos passos tem o último trecho animado de um movimento: os do fim
/// até o último salto. Um salto é um passo de mais de 48 px e 2,5 vezes
/// maior que os dois vizinhos (ou sem vizinho): numa animação os passos
/// crescem e diminuem aos poucos; um salto seco é um passo sozinho.
fn animated_tail(steps: &[f32]) -> usize {
    let size: Vec<f32> = steps.iter().map(|s| s.abs()).collect();
    let jump = |ix: usize| {
        let prev = ix.checked_sub(1).map(|p| size[p]);
        let next = size.get(ix + 1).copied();
        size[ix] > 48.
            && prev.is_none_or(|p| size[ix] > p * 2.5)
            && next.is_none_or(|n| size[ix] > n * 2.5)
    };
    (0..size.len()).rev().take_while(|&ix| !jump(ix)).count()
}

fn pos(at: Point<f32>) -> Point<Pixels> {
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

#[cfg(test)]
mod tests {
    use super::parse;

    #[test]
    fn the_conversation_suite_parses() {
        for (name, script) in super::CONVERSATION_SUITE {
            let (steps, errors) = parse(script);
            assert!(errors.is_empty(), "{name}: {errors:?}");
            assert!(!steps.is_empty(), "{name}");
        }
    }

    /// O verificador da rolagem: a curva de 300 ms do botão de ir ao fim (os
    /// passos medidos na documentação) passa; um salto seco, o salto seguido
    /// de um ajuste e só o ajuste no fim reprovam; saltar para perto e
    /// animar o resto passa.
    #[test]
    fn the_glide_check_tells_animation_from_jumps() {
        use super::animated_tail;
        let ease = [83., 354., 736., 592., 366., 218., 122., 62., 18.];
        assert_eq!(animated_tail(&ease), ease.len());
        assert_eq!(animated_tail(&[1500.]), 0);
        assert!(animated_tail(&[1500., 120.]) < 3);
        let mut far = vec![2400.];
        far.extend([12., 40., 90., 80., 50., 25., 8.]);
        assert_eq!(animated_tail(&far), 7);
    }

    #[test]
    fn unknown_steps_are_errors() {
        let (_, errors) = parse("hover-part; glide x; frobnicate 1");
        assert_eq!(errors.len(), 3, "{errors:?}");
    }
}
