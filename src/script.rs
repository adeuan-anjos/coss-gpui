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
//! - `until TIPO`: espera uma parte do tipo aparecer, no tempo de verdade também
//!   sem janela, onde o relógio é simulado: para o que uma linha de execução
//!   própria faz (a busca do `chat-search`). Reprova depois de 10 s;
//! - `shot NOME`: captura a janela ([`ScriptConfig::capture`]) ou pede a
//!   captura a quem rodou o roteiro (cria `MARCADOR/.shot-NOME` e espera o
//!   arquivo sumir);
//! - `focus`: imprime se algum elemento tem o foco;
//! - `expect-focus CONTEXTO`: o foco está num elemento dentro de um
//!   `key_context` com esse nome (`Popover`, `Input`…); reprova sem foco ou
//!   fora dele;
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
//! - `drop-part SEL A|B`: solta os arquivos A e B (caminhos, separados por
//!   `|`) no meio da parte, como um arraste do Explorer; precisa mudar algo.
//! - `click-part SEL [FX FY]`, `hover-part SEL [FX FY]`: clica (ou só
//!   passa o ponteiro) no ponto FX, FY da caixa da parte (frações; padrão, o
//!   centro). **Um gesto sem efeito reprova**: se nenhuma parte medida mudar
//!   (caixa, valor, partes novas ou que somem) em 600 ms, `FALHOU gesto sem
//!   efeito`. Um botão que não faz nada é um defeito. **E o ponteiro só não
//!   muda caixa nenhuma**: chegar com o ponteiro (antes do clique, ou no
//!   `hover-part`) e ficar parado não pode mover nem redimensionar parte
//!   alguma que já existia (a barra de rolagem encolhia só com o ponteiro
//!   em cima);
//! - `down-part SEL [FX FY]`, `up-part SEL [FX FY]`: aperta (ou solta) o
//!   botão esquerdo no ponto da parte; com o botão apertado, o ponteiro
//!   chega à parte seguinte arrastando (o "apertar no gatilho, arrastar até
//!   o item e soltar" do Menu);
//! - `bar-sweep [SEL]`: o ponteiro desce linha a linha por cada área com
//!   rolagem vertical à vista (ou a que contém SEL); destaque que entra no
//!   espaço da barra reprova ([`crate::bar_space`], conferida também depois
//!   de todo passo de todo roteiro, sem janela);
//! - `hover-all SEL`: passa o ponteiro por toda parte com gesto e toda
//!   trilha de barra de rolagem dentro da parte SEL, uma por vez, com a
//!   mesma regra;
//! - `rigid TIPO,TIPO…` … `end-rigid`: entre os dois, a cada quadro, as
//!   partes desses tipos à vista não andam (nem na vertical) nem mudam de
//!   tamanho, e nenhuma some da tela; no `end-rigid`, todas na caixa do
//!   começo (abrir e cancelar uma ação não desloca bolhas);
//! - `smooth TIPO,TIPO… MS MAX`: por MS ms, em **todo quadro desenhado**, o passo
//!   das bordas das partes desses tipos não muda mais de MAX
//!   px de um quadro para o seguinte: o que cresce ou empurra desliza, não salta;
//! - `type-steady TIPO,TIPO… TEXTO`: digita o texto letra por letra e confere
//!   **todo quadro desenhado** ([`crate::probe::record_frames`]): o primeiro
//!   quadro com a letra já tem cada parte desses tipos no lugar e no tamanho
//!   finais. O campo pode crescer com a letra que quebra a linha, uma vez;
//!   não pode encolher e voltar, nem acertar a altura num quadro depois. Cada
//!   `⌫` do texto apaga uma letra;
//! - `roll-steady SEL N [VEZES] [MS]`: N entalhes da roda sobre a parte, VEZES
//!   vezes a cada MS ms (padrão 1 e 50), conferindo todo quadro desenhado: as
//!   mensagens à vista andam juntas, só para o lado do giro, e nenhuma muda
//!   de tamanho nem some no meio da tela. No fim, a conversa andou os 100 px
//!   de cada entalhe, nem mais (um salto) nem menos (a rolagem interrompida):
//!   comece longe da borda para onde rola;
//! - `reply-check SEL`: põe a mensagem que contém a parte longe da borda de
//!   baixo, vigia as mensagens (`rigid`) e responde a ela: a mensagem
//!   levantada (`reply-bubble`) tem a caixa do balão do lugar (`bubble`, ou
//!   `bare` sem balão), a mesma largura, altura e coluna, e as mesmas peças
//!   dentro (citação, mídia, frente do arquivo, onda, texto do anexo); Esc a
//!   devolve, e no último quadro dela ela está no balão do lugar, que volta
//!   a aparecer no mesmo quadro em que ela sai (sem salto nem quadro vazio).
//!   Com `send`, responde de novo e envia: a enviada tem a citação;
//! - `ink SEL` / `ink-center SEL`: na captura do quadro (`grab`), a tinta
//!   de cada parte (um tipo: todas à vista; um seletor: aquela) fica à mesma
//!   distância, a 1 px lógico, das bordas da esquerda e da direita e das de
//!   cima e de baixo. `ink` (ícone com texto) mede embaixo até a linha de
//!   base (sem as pernas do p, do ç); `ink-center` (ícone sozinho), a tinta
//!   inteira;
//! - `drag-part SEL FX1 FX2 [y]`: arrasta na altura do meio da parte (com
//!   `y`, no meio da largura, das frações FX1 a FX2 da altura);
//! - `wheel-part SEL DY [N]`: N giros de DY px da roda sobre a parte;
//! - `notch-part SEL FX FY N [ctrl]`: N entalhes da roda de um mouse comum
//!   (as linhas do sistema cada, como o Windows manda; positivo sobe) no ponto FX, FY da parte, com Ctrl se
//!   `ctrl`; `pixels-part SEL FX FY DY [ctrl]`: a rolagem precisa do
//!   trackpad (DY px); `pinch-part SEL FX FY DELTA`: a pinça do trackpad
//!   (0.25 = +25 %). Os três precisam mudar alguma parte;
//! - `anchor SEL [PARTE FX FY]` e `expect-anchor`: o ponto da caixa da parte
//!   que está sob o ponteiro no `anchor` continua sob ele (±0,5 px) no
//!   `expect-anchor` (o zoom ancorado no cursor); com PARTE, o ponteiro vai
//!   antes ao ponto FX, FY dela; `expect-anchor x` (ou `y`) confere só esse
//!   eixo (a mídia que cabe no palco num eixo fica centrada nele);
//! - em `click-part`, `notch-part`, `pixels-part` e `pinch-part`, as partes
//!   que já mudavam sozinhas antes do gesto (um vídeo tocando) não contam
//!   como efeito (no `drag-part` contam: a busca arrastada muda a sonda que
//!   já andava; confira o ponto com `expect`);
//! - `drag-thumb SEL F [MS]`: arrasta o polegar da barra vertical de dentro
//!   da parte SEL, um movimento por quadro, até a fração F da trilha (0: o
//!   alto; 1: o fim), segura MS ms (padrão 800) e solta; reprova o polegar
//!   que sai de baixo do ponteiro (mais de 4 px), recua ou não chega à ponta;
//! - `fling SEL DY [N]`: N giros rápidos (padrão 30) de DY px sobre a parte;
//!   reprova a rolagem que volta contra o giro ou salta (página que entra);
//! - `expect SEL OP [VALOR]`: confere o estado da parte; OP é `==`, `>`, `<`,
//!   `~` (a 0,06), `present` ou `absent`;
//! - `expect-height SEL OP VALOR`: a altura da caixa da parte (um campo que
//!   cresce com o texto e para no limite);
//! - `expect-any TIPO OP [VALOR]`: alguma parte desse tipo satisfaz (com
//!   `absent`, nenhuma é desenhada);
//! - `mark TIPO` e `expect-count TIPO +N|-N|!N|==N|>N|<N`: quantas partes do
//!   tipo (+N/-N em relação ao `mark`; `!0`: mudou desde ele); `expect-sum` faz o mesmo com a soma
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
    ParentElement as _, PinchEvent, Pixels, PlatformInput, Point, Render, ScrollDelta, ScrollEvent,
    Styled as _, TouchPhase, Window, canvas, div, point, px,
};
use crate::probe::Part;

thread_local! {
    /// As linhas que o roteiro imprimiu (`script: ...`), para quem roda sem
    /// terminal: os testes sem janela ([`take_log`]).
    static LOG: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

/// Imprime na saída padrão e guarda no registro ([`take_log`]).
macro_rules! say_out {
    ($($t:tt)*) => {{
        let line = format!($($t)*);
        println!("{line}");
        LOG.with(|log| log.borrow_mut().push(line));
    }};
}

/// Imprime no erro padrão e guarda no registro ([`take_log`]).
macro_rules! say_err {
    ($($t:tt)*) => {{
        let line = format!($($t)*);
        eprintln!("{line}");
        LOG.with(|log| log.borrow_mut().push(line));
    }};
}

/// As linhas impressas pelo roteiro desde a última chamada (testes sem janela).
pub fn take_log() -> Vec<String> {
    LOG.with(|log| std::mem::take(&mut *log.borrow_mut()))
}

thread_local! {
    /// Variáveis de ambiente desta linha de execução (o teste sem janela roda
    /// vários roteiros ao mesmo tempo, cada um com a própria página).
    static VARS: RefCell<BTreeMap<String, String>> = const { RefCell::new(BTreeMap::new()) };
}

/// A variável de configuração do portão (`COSS_DOCS_PAGE`,
/// `ZAPZAP_FRONTEND_OPEN`…): a desta linha de execução ([`set_vars`]), ou a
/// do processo.
pub fn var(name: &str) -> Option<String> {
    VARS.with(|vars| vars.borrow().get(name).cloned())
        .or_else(|| std::env::var(name).ok())
}

/// [`var`] tem a variável (desta linha de execução ou do processo).
pub fn has_var(name: &str) -> bool {
    var(name).is_some()
}

/// As variáveis desta linha de execução (o teste sem janela, antes de abrir a
/// página); vazias, volta às do processo.
pub fn set_vars(vars: &[(&str, &str)]) {
    VARS.with(|slot| {
        *slot.borrow_mut() = vars
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
    });
}

/// Passos que medem pixels no quadro capturado: só a janela real os faz
/// (o teste sem janela não desenha pixels). Um roteiro com eles roda também
/// no portão de janela.
pub const PIXEL_STEPS: &[&str] = &["ink", "ink-center", "shot"];

/// O roteiro tem um passo de [`PIXEL_STEPS`] (os `suite NOME` expandidos).
pub fn needs_window(script: &str) -> bool {
    has_step(script, PIXEL_STEPS)
}

fn has_step(script: &str, list: &[&str]) -> bool {
    script.split(';').any(|step| {
        let mut words = step.split_whitespace();
        match words.next() {
            Some("suite") => words.next().is_some_and(|name| {
                CONVERSATION_SUITE
                    .iter()
                    .find(|(n, _)| *n == name)
                    .is_some_and(|(_, body)| has_step(body, list))
            }),
            Some(word) => list.contains(&word),
            None => false,
        }
    })
}

/// Passos que medem animação ou a cadência dos quadros (duração mínima,
/// quadros de um movimento, tempo de destaque, polegar quadro a quadro,
/// volta da resposta, nada se mexendo a cada quadro). Os roteiros com eles
/// rodam sozinhos no portão: outros roteiros ao mesmo tempo disputam a placa
/// de vídeo e mudam o ritmo dos quadros.
pub const TIMED_STEPS: &[&str] = &[
    "glide",
    "click-glide",
    "dwell",
    "drag-thumb",
    "fling",
    "reply-check",
    "rigid",
    "type-steady",
    "roll-steady",
];

/// O roteiro usa um passo de [`TIMED_STEPS`] (os `suite NOME` expandidos).
pub fn is_timed(script: &str) -> bool {
    has_step(script, TIMED_STEPS)
}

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
    // Responder: o botão da barra de ações levanta a mensagem acima do
    // compositor (`ChatReplyPreview` do coss), que pega o foco; o lugar dela
    // fica guardado e nenhuma mensagem anda (`rigid`); o botão de cancelar
    // centrado. Enter envia a resposta (uma mensagem a mais, a levantada
    // desce e some). De novo, e o botão de cancelar a devolve.
    (
        "reply",
        "park; wait 300; reply-check kind:message:last; park; wait 400; hover-part kind:message:last 0.5 0.5; wait 400; click-part same:reply; wait 600; expect-any reply-preview == 1; ink-center kind:reply-cancel; type Resposta de teste; mark history; key enter; wait 1200; expect-any reply-preview absent; expect-sum history +1; park; wait 300; hover-part kind:message:last 0.5 0.5; wait 400; click-part same:reply; wait 600; expect-any reply-preview == 1; click-part kind:reply-cancel; wait 800; expect-any reply-preview absent",
    ),
    // A mensagem levantada é a mesma mensagem em todo tipo (texto, foto,
    // vídeo, mapa, áudio, documento, figurinha solta): a mesma caixa, na
    // mesma coluna, com as mesmas peças; abrir e cancelar não mexe em
    // nenhuma mensagem e ela volta exatamente ao balão do lugar.
    (
        "reply-content",
        "park; wait 300; reply-check kind:message:last; reveal media kind:conversation; park; wait 300; reply-check kind:media:last send; reveal waveform kind:conversation; park; wait 300; reply-check kind:waveform:last send; reveal action kind:conversation; park; wait 300; reply-check kind:action:last send; reveal bare kind:conversation; park; wait 300; reply-check kind:bare:last",
    ),
    // Passar o ponteiro por tudo o que tem gesto (mensagens, botões, chips,
    // a barra de rolagem e a trilha dela) não muda a caixa de nada, com a
    // conversa recém-aberta e depois de entrarem as páginas antigas.
    (
        "hover-still",
        "wait 1500; hover-all kind:conversation; wheel-part kind:conversation 600 20; wait 2000; hover-all kind:conversation",
    ),
    // Ícone e texto centrados dentro dos botões, medidos na captura: os da
    // barra de ações e o de ir ao fim (o chip de reação fica fora: o emoji
    // tem respiro próprio do lado dele, igual ao do coss no Chrome, medido
    // pelo `inkdiff`).
    (
        "ink",
        "park; wait 300; hover-part kind:message:last 0.5 0.5; wait 500; ink-center same:react; ink-center same:reply; ink-center same:more; wheel-part kind:conversation 600 10; wait 1200; expect-any jump-latest present; ink kind:jump-latest",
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
/// O último quadro da janela em RGBA (largura, altura, bytes), para os
/// passos que medem a tinta (`ink`).
pub type Grab = Rc<dyn Fn(&mut Window) -> Result<(u32, u32, Vec<u8>), String>>;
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
    /// O quadro em memória (passo `ink`).
    pub grab: Option<Grab>,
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
    /// Teste sem janela (`TestAppContext`, relógio simulado): os passos que
    /// medem pixels (`ink`) ficam com a janela real e são pulados aqui.
    pub headless: bool,
}

thread_local! {
    /// Caixas registradas por [`measured`] no último quadro.
    static BOUNDS: RefCell<BTreeMap<String, Bounds<Pixels>>> = const { RefCell::new(BTreeMap::new()) };
    static BOUNDS_ON: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static BOUNDS_HELD: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// A página vazia do `reset` já foi desenhada.
    static BLANK_DRAWN: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Liga o registro de caixas de [`measured`] (o passo `origin` e os
/// arquivos `.bounds`).
pub fn enable_bounds() {
    BOUNDS_ON.with(|on| on.set(true));
}

/// Enquanto `hold`, os elementos continuam envolvidos, mas nenhuma caixa é
/// registrada: a página ainda não está no lugar, e o `reset` espera por ela.
pub fn hold_bounds(hold: bool) {
    BOUNDS_HELD.with(|held| held.set(hold));
}

fn record_bounds(id: &str, bounds: Bounds<Pixels>) {
    if !BOUNDS_HELD.with(std::cell::Cell::get) {
        BOUNDS.with(|map| map.borrow_mut().insert(id.to_string(), bounds));
    }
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
                    record_bounds(&id, bounds);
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

/// Como [`measured`], sem envolver: um filho `absolute inset-0` que registra
/// a caixa do elemento `relative` em que é posto (o contêiner do exemplo,
/// cujo layout não pode mudar). Nada com o registro desligado.
pub fn mark(id: impl Into<String>) -> Option<AnyElement> {
    if !BOUNDS_ON.with(std::cell::Cell::get) {
        return None;
    }
    let id: String = id.into();
    Some(
        canvas(
            move |bounds, _, _| {
                record_bounds(&id, bounds);
            },
            |_, _, _, _| {},
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .into_any_element(),
    )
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

impl Step {
    /// Passo sem gesto de rolagem: não pode tirar uma área do começo
    /// ([`crate::scroll_start`]). Roda, arrasto, teclado, cliques e
    /// `reveal` podem.
    fn quiet(&self) -> bool {
        matches!(
            self,
            Step::Move(_)
                | Step::Type(_)
                | Step::Wait(_)
                | Step::Until(_)
                | Step::Shot(_)
                | Step::HoverPart(..)
                | Step::Expect(..)
                | Step::ExpectHeight(..)
                | Step::ExpectNear(..)
                | Step::ExpectInside(..)
                | Step::ExpectAny(..)
                | Step::Mark(_)
                | Step::ExpectCount(..)
                | Step::Dwell(..)
                | Step::Parts(_)
                | Step::Pin(_)
                | Step::ExpectPinned
                | Step::Anchor(..)
                | Step::ExpectAnchor(_)
        )
    }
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
    /// `type-steady`: os tipos vigiados e o texto.
    TypeSteady(Vec<String>, String),
    /// `roll-steady`: a parte, os entalhes, quantas vezes e a cada quantos ms.
    RollSteady(String, f32, u32, u64),
    Wait(u64),
    Until(String),
    Shot(String),
    Focus,
    /// O `key_context` em que o foco tem de estar.
    ExpectFocus(String),
    FocusAt(Point<f32>),
    Origin(Option<String>),
    Reset(Option<String>),
    Clock(Option<f32>),
    Motion(bool),
    ClickPart(String, f32, f32),
    /// `right-click-part`, `double-click-part`, `triple-click-part`: o botão
    /// e quantos cliques seguidos.
    ClickPartWith(String, f32, f32, MouseButton, usize),
    /// `expect-clipboard TEXTO`.
    ExpectClipboard(String),
    /// `drop-part SELETOR CAMINHO|CAMINHO…`: arquivos do Explorer soltos
    /// no meio da parte (os eventos de arrastar e soltar do sistema: entra,
    /// passa, solta); precisa mudar alguma parte.
    DropPart(String, Vec<String>),
    HoverPart(String, f32, f32),
    /// Aperta (`true`) ou solta o botão esquerdo no ponto da parte.
    PressPart(String, f32, f32, bool),
    /// `drag-part SELETOR F1 F2 [y]`: na altura do meio, da fração F1 à F2
    /// da largura; com `y`, no meio da largura, ao longo da altura.
    DragPart(String, f32, f32, bool),
    WheelPart(String, f32, u32),
    /// A área, a fração da trilha aonde levar o polegar e se segura o
    /// botão parado no fim antes de soltar (ms).
    DragThumb(String, f32, u64),
    /// A área, os pixels de cada giro e quantos giros seguidos.
    Fling(String, f32, u32),
    Expect(String, String, f32),
    ExpectHeight(String, String, f32),
    /// `expect-near SELETOR PX`: a caixa da parte fica a no máximo PX do
    /// ponteiro (0 = o ponteiro dentro dela). Um popup que abre no ponto do
    /// clique.
    ExpectNear(String, f32),
    /// `expect-inside SELETOR`: a caixa da parte inteira dentro da janela.
    ExpectInside(String),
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
    /// `scene`/`sample`: o exemplo, o nome da amostra e os instantes (ms
    /// depois do último gesto; vazio: o quadro de agora).
    Scene(String, String, Vec<f32>),
    /// `hover-all ÁREA`: o ponteiro passa por cada parte com gesto (e cada
    /// trilha de barra de rolagem) dentro da área, uma por vez; nenhuma
    /// outra parte pode mudar de caixa só com o ponteiro.
    HoverAll(String),
    /// `bar-sweep [SEL]`: o ponteiro desce por cada linha de cada área com
    /// rolagem vertical à vista (ou só a que contém SEL); nenhum destaque
    /// entra no espaço da barra ([`crate::bar_space`]). Imprime a caixa do
    /// destaque e a folga até a barra (comparação numérica entre listas).
    BarSweep(Option<String>),
    /// `rigid TIPO,TIPO`: daqui até `end-rigid`, a cada quadro, as partes
    /// desses tipos não andam para o lado nem mudam de tamanho; podem só
    /// andar juntas na vertical (a lista inteira rolando). `end-rigid`:
    /// tudo de volta à caixa do começo.
    Rigid(Vec<String>),
    EndRigid,
    /// Os tipos, por quantos ms e o maior tranco (`smooth`).
    Smooth(Vec<String>, u64, f32),
    /// `pin SELETOR SELETOR …`: guarda a caixa de cada parte (esperando
    /// parar). `expect-pinned`: cada uma continua na mesma caixa (±0,5 px)
    /// — o lugar fixo do que não pode andar ao trocar de conteúdo.
    Pin(Vec<String>),
    ExpectPinned,
    /// `notch-part SELETOR FX FY N [ctrl]`: N entalhes da roda do mouse (as
    /// linhas do sistema cada; positivo para cima) no ponto (FX, FY) da parte, com Ctrl
    /// se `ctrl`. `pixels-part SELETOR FX FY DY [ctrl]`: a rolagem precisa
    /// do trackpad, DY px. Precisa mudar alguma parte.
    ScrollPart(String, f32, f32, ScrollDelta, bool),
    /// `pinch-part SELETOR FX FY DELTA`: a pinça do trackpad no ponto
    /// (DELTA 0.25 = +25 %). Precisa mudar alguma parte.
    PinchPart(String, f32, f32, f32),
    /// `anchor SELETOR`: guarda onde o ponteiro está dentro da caixa da
    /// parte (em fração dela). `expect-anchor`: na caixa de agora, o mesmo
    /// ponto continua sob o ponteiro (±0,5 px) — o zoom ancorado no cursor.
    /// `anchor SELETOR PARTE FX FY`: antes, leva o ponteiro ao ponto FX, FY
    /// de PARTE (sem pedir efeito), para a âncora valer já no primeiro gesto.
    Anchor(String, Option<(String, f32, f32)>),
    /// `expect-anchor [x|y]`: só nesse eixo (a mídia que cabe no palco num
    /// eixo fica centrada nele, e o ponto anda nesse eixo).
    ExpectAnchor(Option<char>),
    /// `origin-part SELETOR`: as coordenadas dos passos seguintes contam a
    /// partir do canto da parte (sem limitar o ponto a ela, como o
    /// `click-part`: para clicar perto dela, por fora).
    OriginPart(String),
    /// `reply-check SELETOR`: responde à mensagem que contém a parte e
    /// confere que a levantada é a mesma mensagem (caixa, coluna e peças
    /// do balão do lugar); Esc a devolve, e ela pousa no lugar sem salto.
    ReplyCheck(String, bool),
    /// `ink TIPO` (e `ink-center TIPO`): na captura, a tinta (ícone e texto)
    /// de cada parte do tipo fica à mesma distância das bordas da esquerda e
    /// da direita (`ink-center`: também de cima e de baixo).
    Ink(String, bool),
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
            "type-steady" if args.len() >= 2 => steps.push(Step::TypeSteady(
                args[0].split(',').map(str::to_string).collect(),
                raw.trim_start()
                    .split_once(args[0])
                    .map_or("", |(_, text)| text.trim_start())
                    .to_string(),
            )),
            "roll-steady" if args.len() >= 2 => steps.push(Step::RollSteady(
                args[0].to_string(),
                num(1),
                opt(2, 1.).max(1.) as u32,
                opt(3, 50.).max(1.) as u64,
            )),
            "wait" => steps.push(Step::Wait(num(0).max(0.) as u64)),
            "until" if !args.is_empty() => steps.push(Step::Until(args[0].to_string())),
            "shot" => steps.push(Step::Shot(args.join("-"))),
            "focus" if args.len() >= 2 => steps.push(Step::FocusAt(at(0))),
            "focus" => steps.push(Step::Focus),
            "expect-focus" if !args.is_empty() => {
                steps.push(Step::ExpectFocus(args[0].to_string()))
            }
            "origin" => steps.push(Step::Origin(rest())),
            "origin-part" if !args.is_empty() => steps.push(Step::OriginPart(args[0].to_string())),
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
            "drop-part" if args.len() >= 2 => steps.push(Step::DropPart(
                args[0].to_string(),
                raw.trim_start()
                    .strip_prefix("drop-part")
                    .unwrap_or("")
                    .trim_start()
                    .strip_prefix(args[0])
                    .unwrap_or("")
                    .split('|')
                    .map(|p| p.trim().to_string())
                    .filter(|p| !p.is_empty())
                    .collect(),
            )),
            // `right-click-part`: o botão direito (o menu de contexto);
            // `double-click-part` e `triple-click-part`: cliques seguidos no
            // mesmo ponto (cada um com o `click_count` que o sistema manda).
            "right-click-part" | "double-click-part" | "triple-click-part" if !args.is_empty() => {
                let (button, clicks) = match command {
                    "right-click-part" => (MouseButton::Right, 1),
                    "double-click-part" => (MouseButton::Left, 2),
                    _ => (MouseButton::Left, 3),
                };
                steps.push(Step::ClickPartWith(
                    args[0].to_string(),
                    opt(1, 0.5),
                    opt(2, 0.5),
                    button,
                    clicks,
                ))
            }
            // `expect-clipboard TEXTO`: a área de transferência (só no portão
            // sem janela, que tem a própria) tem exatamente o texto.
            "expect-clipboard" => steps.push(Step::ExpectClipboard(rest().unwrap_or_default())),
            "hover-part" if !args.is_empty() => steps.push(Step::HoverPart(
                args[0].to_string(),
                opt(1, 0.5),
                opt(2, 0.5),
            )),
            "down-part" | "up-part" if !args.is_empty() => steps.push(Step::PressPart(
                args[0].to_string(),
                opt(1, 0.5),
                opt(2, 0.5),
                command == "down-part",
            )),
            "drag-part" if args.len() >= 3 => steps.push(Step::DragPart(
                args[0].to_string(),
                num(1),
                num(2),
                args.get(3) == Some(&"y"),
            )),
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
            "expect-near" if args.len() >= 2 => {
                steps.push(Step::ExpectNear(args[0].to_string(), num(1)))
            }
            "expect-inside" if !args.is_empty() => {
                steps.push(Step::ExpectInside(args[0].to_string()))
            }
            "expect-height" if args.len() >= 3 => steps.push(Step::ExpectHeight(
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
            // `scene NOME ID`: a cena desenhada dentro do exemplo ID, em
            // números (laço sem janela); `sample NOME T1,T2,… ID`: o mesmo em
            // cada instante T ms depois do último gesto, exatos. O id vem no
            // fim e pode ter espaços (`tile-Delivery states`).
            "scene" if args.len() >= 2 => steps.push(Step::Scene(
                args[1..].join(" "),
                args[0].to_string(),
                Vec::new(),
            )),
            "sample" if args.len() >= 3 => steps.push(Step::Scene(
                args[2..].join(" "),
                args[0].to_string(),
                args[1].split(',').filter_map(|t| t.parse().ok()).collect(),
            )),
            "hover-all" if !args.is_empty() => steps.push(Step::HoverAll(args[0].to_string())),
            "bar-sweep" => steps.push(Step::BarSweep(args.first().map(|a| a.to_string()))),
            "rigid" if !args.is_empty() => steps.push(Step::Rigid(
                args[0].split(',').map(str::to_string).collect(),
            )),
            "end-rigid" => steps.push(Step::EndRigid),
            "smooth" if args.len() >= 3 => steps.push(Step::Smooth(
                args[0].split(',').map(str::to_string).collect(),
                num(1).max(0.) as u64,
                num(2),
            )),
            "pin" if !args.is_empty() => {
                steps.push(Step::Pin(args.iter().map(|a| a.to_string()).collect()))
            }
            "expect-pinned" => steps.push(Step::ExpectPinned),
            "notch-part" | "pixels-part" if args.len() >= 4 => {
                let amount = num(3);
                let delta = if command == "notch-part" {
                    // Como o Windows manda: o entalhe vezes as linhas do sistema.
                    ScrollDelta::Lines(point(
                        0.,
                        amount * crate::media_stage::wheel_lines_per_notch(),
                    ))
                } else {
                    ScrollDelta::Pixels(point(px(0.), px(amount)))
                };
                steps.push(Step::ScrollPart(
                    args[0].to_string(),
                    num(1),
                    num(2),
                    delta,
                    args.get(4) == Some(&"ctrl"),
                ))
            }
            "pinch-part" if args.len() >= 4 => {
                steps.push(Step::PinchPart(args[0].to_string(), num(1), num(2), num(3)))
            }
            "anchor" if !args.is_empty() => steps.push(Step::Anchor(
                args[0].to_string(),
                (args.len() >= 4).then(|| (args[1].to_string(), num(2), num(3))),
            )),
            "expect-anchor" => steps.push(Step::ExpectAnchor(
                args.first()
                    .and_then(|a| a.chars().next())
                    .filter(|a| matches!(a, 'x' | 'y')),
            )),
            "reply-check" if !args.is_empty() => steps.push(Step::ReplyCheck(
                args[0].to_string(),
                args.get(1) == Some(&"send"),
            )),
            "ink" if !args.is_empty() => steps.push(Step::Ink(args[0].to_string(), false)),
            "ink-center" if !args.is_empty() => steps.push(Step::Ink(args[0].to_string(), true)),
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
    /// `rigid`: as caixas do começo e o que já reprovou.
    rigid: Option<RigidWatch>,
    /// `pin`: as caixas guardadas, por seletor.
    pinned: Vec<(String, Bounds<Pixels>)>,
    /// `anchor`: a parte e o ponto do ponteiro nela, em fração da caixa.
    anchor: Option<(String, Point<f32>)>,
    /// A cena do passo anterior (regra do espaço da barra, sem janela).
    #[cfg(feature = "headless")]
    bar_frame: Option<crate::painted::Frame>,
    /// Os espaços das barras do passo anterior: um espaço que apareceu ou
    /// mudou de lugar (a lista cresceu e a barra surgiu) confere tudo o que
    /// está nele, não só o que é novo.
    #[cfg(feature = "headless")]
    bar_spaces: Vec<crate::bar_space::Space>,
    /// As invasões do espaço da barra já relatadas.
    #[cfg(feature = "headless")]
    bar_found: BTreeSet<String>,
    /// Regra do começo ([`crate::scroll_start`]): as áreas que descansam no
    /// começo e a fração rolada de cada uma no passo anterior, e se ele foi
    /// um passo sem gesto de rolagem.
    start_areas: BTreeMap<String, f32>,
    start_quiet: bool,
}

/// O que uma mensagem tem dentro e a levantada da resposta precisa ter
/// também (`reply-check`).
const REPLY_CONTENT_KINDS: &[&str] = &[
    "quote",
    "media",
    "lead",
    "waveform",
    "row",
    "action",
    "attachment",
    "attachment-text",
];

/// Tipos de parte que nenhum hover pode tirar da tela.
const STEADY_KINDS: &[&str] = &[
    "message",
    "bubble",
    "media",
    "attachment",
    "quote",
    "scrollbar",
    "reaction-chip",
];

/// As partes de uma mensagem que o `roll-steady` acompanha a cada quadro.
const ROLLING_KINDS: &[&str] = &[
    "message",
    "bubble",
    "chat-text",
    "media",
    "attachment",
    "quote",
    "reaction-chip",
    "unread-divider",
];

/// O que o passo `rigid` vigia.
struct RigidWatch {
    kinds: Vec<String>,
    base: BTreeMap<String, Bounds<Pixels>>,
    area: Bounds<Pixels>,
    problems: Vec<String>,
    frames: usize,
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
        Duration::from_millis(6000)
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
        rigid: None,
        pinned: Vec::new(),
        anchor: None,
        #[cfg(feature = "headless")]
        bar_frame: None,
        #[cfg(feature = "headless")]
        bar_spaces: Vec::new(),
        #[cfg(feature = "headless")]
        bar_found: BTreeSet::new(),
        start_areas: BTreeMap::new(),
        start_quiet: true,
    };
    window
        .spawn(cx, async move |cx| {
            // Pronta quando as medidas param de mudar (a página aberta, a
            // conversa carregada), no máximo `settle`; não um tempo fixo.
            settled(cx, settle.as_millis() as u64).await;
            dispatch(cx, mouse_move(PARKED, None));
            next_frame(cx).await;
            if let Some(script) = script {
                let (steps, errors) = parse(&script);
                for error in errors {
                    say_err!("script: FALHOU {error}");
                }
                // A tela de abertura também: o que já vem selecionado.
                runner.bar_check(cx).await;
                runner.start_check(false);
                for step in steps {
                    if runner.skipping {
                        break;
                    }
                    let quiet = step.quiet();
                    // Um passo que não fez o que pedia reprova o roteiro (antes
                    // só era impresso e o roteiro seguia como aprovado).
                    if let Err(error) = runner.step(cx, step).await {
                        say_err!("script: FALHOU {error}");
                    }
                    next_frame(cx).await;
                    runner.bar_check(cx).await;
                    runner.start_check(quiet);
                }
                runner.report_coverage();
            } else {
                say("ready");
                while let Some(line) = runner.next_line(cx).await {
                    if line.trim() == "quit" {
                        break;
                    }
                    // O lote reutiliza a janela. Cada pedido começa com reset e
                    // recebe seu próprio contexto, sem mudar o ambiente global.
                    let batch = line.starts_with("@rgba\t");
                    let script = if let Some(request) = line.strip_prefix("@rgba\t") {
                        let fields: Vec<_> = request.splitn(7, '\t').collect();
                        let [page, theme, place, elapsed, padding, region, script] =
                            fields.as_slice()
                        else {
                            say("error pedido de captura incompleto");
                            continue;
                        };
                        if !matches!(*theme, "light" | "dark")
                            || elapsed.parse::<u32>().is_err()
                            || padding.parse::<u16>().is_err()
                            || region.is_empty()
                            || !script.trim_start_matches("clock 0; ").starts_with("reset ")
                        {
                            say("error captura sem tema ou reset");
                            continue;
                        }
                        crate::clock::freeze(None);
                        runner.clock = None;
                        set_vars(&[
                            ("COSS_DOCS_PAGE", page),
                            ("COSS_DOCS_THEME", theme),
                            ("COSS_DOCS_PLACE", place),
                            ("COSS_DOCS_ELAPSED", elapsed),
                            ("COSS_DOCS_REGION", region),
                            ("COSS_DOCS_PADDING", padding),
                        ]);
                        *script
                    } else {
                        set_vars(&[]);
                        &line
                    };
                    let (steps, errors) = parse(script);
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
                        next_frame(cx).await;
                    }
                    // Até o próximo pedido, a página vazia: fora da tela nada
                    // limita os quadros, e um exemplo com animação (o Spinner)
                    // redesenhava sem parar, tomando um núcleo por janela.
                    if batch {
                        cx.update(|window, cx| {
                            window.replace_root(cx, |_, _| Blank);
                        })
                        .ok();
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

/// A cena do quadro de agora (só no laço sem janela).
#[cfg(feature = "headless")]
fn capture_scene(cx: &mut AsyncWindowContext) -> Option<crate::painted::Frame> {
    cx.update(|window, _| crate::painted::capture(window))
        .ok()
        .flatten()
}

/// Redesenha a janela inteira e espera as medidas do quadro novo.
async fn refresh(cx: &mut AsyncWindowContext) {
    next_frame(cx).await;
}

/// Posição e tamanho de uma caixa: x, y, largura, altura.
fn corners(b: &Bounds<Pixels>) -> [f32; 4] {
    [
        f32::from(b.origin.x),
        f32::from(b.origin.y),
        f32::from(b.size.width),
        f32::from(b.size.height),
    ]
}

/// Meio pixel ou mais de diferença em algum lado.
fn differs(a: &[f32; 4], b: &[f32; 4]) -> bool {
    a.iter().zip(b).any(|(a, b)| (a - b).abs() >= 0.5)
}

fn fmt_box(b: &[f32; 4]) -> String {
    format!("({:.1}, {:.1}; {:.1} × {:.1})", b[0], b[1], b[2], b[3])
}

/// Entalhes da roda de um mouse comum: 3 linhas cada, como o Windows manda.
fn notch(at: Point<f32>, notches: f32) -> PlatformInput {
    PlatformInput::Scroll(ScrollEvent {
        position: pos(at),
        delta: ScrollDelta::Lines(point(0., notches * 3.)),
        ..Default::default()
    })
}

/// Digita um caractere (o `type` e o `type-steady`); `⌫` apaga.
fn type_char(cx: &mut AsyncWindowContext, c: char) {
    let (key, key_char) = match c {
        ' ' => ("space".into(), Some(" ".into())),
        '⌫' => ("backspace".into(), None),
        _ => (c.to_string(), Some(c.to_string())),
    };
    let keystroke = Keystroke {
        modifiers: Modifiers::default(),
        key,
        key_char,
    };
    cx.update(|window, cx| {
        window.dispatch_keystroke(keystroke, cx);
    })
    .ok();
}

/// O maior tranco: quanto o passo de uma das quatro bordas muda de um
/// quadro para o seguinte, nas partes desses tipos. Um movimento contínuo, mesmo
/// rápido, muda pouco a cada quadro; um salto sai do zero e volta a ele. Uma parte
/// que aparece ou some não conta aqui: o que ela empurra, sim. Vê caixas, não
/// tinta: um piscar dentro da mesma caixa, ou um movimento que para no meio do
/// caminho, é coisa para um `expect` ou uma captura.
fn biggest_jerk(frames: &[crate::probe::Frame], kinds: &[String]) -> Option<(f32, String)> {
    let mut worst: Option<(f32, String)> = None;
    let edges = |frame: &crate::probe::Frame, key: &str| {
        frame.parts.get(key).map(|part| {
            let top = f32::from(part.bounds.origin.y);
            let left = f32::from(part.bounds.origin.x);
            [
                top,
                top + f32::from(part.bounds.size.height),
                left,
                left + f32::from(part.bounds.size.width),
            ]
        })
    };
    for (ix, three) in frames.windows(3).enumerate() {
        for (key, part) in &three[1].parts {
            if !kinds.iter().any(|kind| kind == part.kind) {
                continue;
            }
            let (Some(a), Some(b), Some(c)) = (
                edges(&three[0], key),
                edges(&three[1], key),
                edges(&three[2], key),
            ) else {
                continue;
            };
            for side in 0..4 {
                let (before, after) = (b[side] - a[side], c[side] - b[side]);
                let jerk = (after - before).abs();
                if worst.as_ref().is_none_or(|(most, _)| jerk > *most) {
                    let what = format!(
                        "{key}, quadro {}: passo de {before:.1} para {after:.1} px",
                        ix + 2
                    );
                    worst = Some((jerk, what));
                }
            }
        }
    }
    // `GATE_TRACE_FRAMES=CHAVE`: a parte quadro a quadro, para achar o salto.
    if let Some(key) = var("GATE_TRACE_FRAMES") {
        for (ix, frame) in frames.iter().enumerate() {
            if let Some(part) = frame.parts.get(&key) {
                let top = f32::from(part.bounds.origin.y);
                let bottom = top + f32::from(part.bounds.size.height);
                say_out!("script: quadro {ix}: {key} {top:.1}–{bottom:.1}");
            }
        }
    }
    worst
}

/// Redesenha a janela e espera o quadro novo terminar (as medidas dele), no
/// máximo 500 ms. Antes era um tempo fixo de 120 ms.
async fn next_frame(cx: &mut AsyncWindowContext) {
    let before = crate::probe::frame();
    cx.update(|window, _| window.refresh()).ok();
    for _ in 0..125 {
        wait(cx, 4).await;
        if crate::probe::frame() > before {
            // O quadro que começou já terminou de desenhar quando a tarefa
            // volta a rodar (o desenho não cede a vez no meio).
            return;
        }
    }
}

/// A janela pronta: quadros seguidos com as mesmas medidas por 300 ms (a
/// página aberta, a primeira página da conversa entrou), no máximo `max`
/// ms. Antes, a abertura esperava um tempo fixo (1,5 s no motor e mais 2 s
/// em cada roteiro do Zapzap).
async fn settled(cx: &mut AsyncWindowContext, max: u64) {
    let start = crate::clock::instant();
    let mut last = Vec::new();
    let mut since = start;
    while crate::clock::since(start) < Duration::from_millis(max.max(300)) {
        next_frame(cx).await;
        let now = snapshot(&crate::probe::parts());
        if now != last || now.is_empty() {
            last = now;
            since = crate::clock::instant();
        } else if crate::clock::since(since) >= Duration::from_millis(300) {
            return;
        }
        wait(cx, 30).await;
    }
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

/// As partes que existiam em `a` e mudaram de caixa em `b` (mais de meio
/// pixel lógico), fora as de `skip`; com a caixa de antes e a de agora.
fn boxes_moved(
    a: &[(String, [i32; 4], Option<i32>)],
    b: &[(String, [i32; 4], Option<i32>)],
    skip: &BTreeSet<String>,
) -> Vec<String> {
    let now: BTreeMap<&str, [i32; 4]> = b.iter().map(|(k, bx, _)| (k.as_str(), *bx)).collect();
    a.iter()
        .filter(|(k, _, _)| k != "notes" && !skip.contains(k))
        .filter_map(|(k, before, _)| {
            let after = now.get(k.as_str())?;
            let moved = before.iter().zip(after).any(|(x, y)| (x - y).abs() > 1);
            moved.then(|| {
                let lp = |v: &[i32; 4]| {
                    format!(
                        "{} {} {}×{}",
                        v[0] as f32 / 2.,
                        v[1] as f32 / 2.,
                        v[2] as f32 / 2.,
                        v[3] as f32 / 2.
                    )
                };
                format!("{k} ({} → {})", lp(before), lp(after))
            })
        })
        .collect()
}

fn contains(b: &Bounds<Pixels>, (x, y): (f32, f32)) -> bool {
    let (l, t) = (f32::from(b.origin.x), f32::from(b.origin.y));
    x >= l && y >= t && x <= l + f32::from(b.size.width) && y <= t + f32::from(b.size.height)
}

fn area_of(b: &Bounds<Pixels>) -> f32 {
    f32::from(b.size.width) * f32::from(b.size.height)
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

    /// As partes que mudam de caixa sozinhas agora (uma página entrando, a
    /// lista rolando): para as regras de caixa, só a caixa conta (um valor
    /// que muda, como a fração da barra, não isenta a caixa).
    async fn restless_boxes(&mut self, cx: &mut AsyncWindowContext) -> BTreeSet<String> {
        let a = snapshot(&self.parts());
        // Dois quadros (antes, 150 ms + 120 ms): o que muda sozinho em dois
        // quadros fica de fora; o que muda mais devagar ainda reprova no
        // `hold_still` (mais rigoroso, não menos).
        next_frame(cx).await;
        next_frame(cx).await;
        let b = snapshot(&self.parts());
        let strip = |v: Vec<(String, [i32; 4], Option<i32>)>| {
            v.into_iter()
                .map(|(k, b, _)| (k, b, None))
                .collect::<Vec<_>>()
        };
        changed_keys(&strip(a), &strip(b))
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
            self.sample_rigid();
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

    /// Passar o ponteiro não move nem muda o tamanho de nada: as partes que
    /// existiam antes (`before`), fora as que já mudavam sozinhas, ficam com
    /// a mesma caixa por `samples` quadros de 60 ms.
    async fn hold_still(
        &mut self,
        cx: &mut AsyncWindowContext,
        before: &[(String, [i32; 4], Option<i32>)],
        restless: &BTreeSet<String>,
        samples: usize,
        what: &str,
    ) -> Result<(), String> {
        // A cada quadro (16 ms), por `samples` × 60 ms: um movimento de um
        // quadro só também conta.
        let frames = samples * 4;
        for _ in 0..frames {
            wait(cx, 16).await;
            self.sample_rigid();
            let parts = self.parts();
            let now = snapshot(&parts);
            let moved = boxes_moved(before, &now, restless);
            if !moved.is_empty() {
                return Err(format!(
                    "FALHOU {what}: só o ponteiro mudou a caixa de {}",
                    moved.into_iter().take(4).collect::<Vec<_>>().join("; ")
                ));
            }
            // Partes de conteúdo que somem só com o ponteiro.
            let gone: Vec<&str> = before
                .iter()
                .map(|(k, _, _)| k.as_str())
                .filter(|k| {
                    STEADY_KINDS
                        .iter()
                        .any(|kind| k.ends_with(&format!("/{kind}")))
                        && !restless.contains(*k)
                        && !parts.iter().any(|p| p.key == *k)
                })
                .collect();
            if !gone.is_empty() {
                return Err(format!(
                    "FALHOU {what}: só o ponteiro tirou {}",
                    gone.into_iter().take(4).collect::<Vec<_>>().join("; ")
                ));
            }
        }
        Ok(())
    }

    /// Uma amostra do `rigid` (nada sem ele).
    fn sample_rigid(&mut self) {
        let Some(watch) = self.rigid.as_mut() else {
            return;
        };
        let parts = crate::probe::parts();
        if let Some(area) = parts.iter().find(|p| p.kind == "conversation") {
            watch.area = crate::probe::visible(area);
        }
        let now: BTreeMap<&str, Bounds<Pixels>> = parts
            .iter()
            .filter(|p| watch.kinds.iter().any(|k| k == p.kind))
            .map(|p| (p.key.as_str(), p.bounds))
            .collect();
        let mut dys = Vec::new();
        let frame = watch.frames;
        let mut problems = Vec::new();
        for (key, base) in &watch.base {
            let Some(b) = now.get(key.as_str()) else {
                continue;
            };
            let dx = f32::from(b.origin.x) - f32::from(base.origin.x);
            let dw = f32::from(b.size.width) - f32::from(base.size.width);
            let dh = f32::from(b.size.height) - f32::from(base.size.height);
            if dx.abs() > 0.5 {
                problems.push(format!(
                    "{key} andou {dx:.1} px para o lado (quadro {frame})"
                ));
            }
            if dw.abs() > 0.5 || dh.abs() > 0.5 {
                problems.push(format!(
                    "{key} mudou de tamanho ({dw:+.1} × {dh:+.1} px, quadro {frame})"
                ));
            }
            let dy = f32::from(b.origin.y) - f32::from(base.origin.y);
            if dy.abs() > 0.5 {
                problems.push(format!(
                    "{key} andou {dy:.1} px na vertical (quadro {frame})"
                ));
            }
            dys.push((key, dy));
        }
        if let (Some(min), Some(max)) = (
            dys.iter().map(|d| d.1).min_by(f32::total_cmp),
            dys.iter().map(|d| d.1).max_by(f32::total_cmp),
        ) && max - min > 0.5
        {
            problems.push(format!(
                "as mensagens não andaram juntas: deslocamentos de {min:.1} a {max:.1} px (quadro {frame})"
            ));
        }
        // Sumiu: estava à vista e ainda estaria no mesmo lugar.
        let shift = 0.;
        for (key, base) in &watch.base {
            if now.contains_key(key.as_str()) {
                continue;
            }
            let top = f32::from(base.origin.y) + shift;
            let bottom = top + f32::from(base.size.height);
            let (at, ab) = (
                f32::from(watch.area.origin.y),
                f32::from(watch.area.origin.y) + f32::from(watch.area.size.height),
            );
            if top >= at && bottom <= ab {
                problems.push(format!("{key} sumiu da tela (quadro {frame})"));
            }
        }
        for problem in problems {
            if watch.problems.len() < 8 && !watch.problems.contains(&problem) {
                watch.problems.push(problem);
            }
        }
        watch.frames += 1;
    }

    /// Espera `ms` amostrando o `rigid` a cada quadro.
    async fn pause(&mut self, cx: &mut AsyncWindowContext, ms: u64) {
        if self.rigid.is_none() {
            wait(cx, ms).await;
            return;
        }
        let start = crate::clock::instant();
        while crate::clock::since(start) < Duration::from_millis(ms) {
            wait(cx, 16).await;
            self.sample_rigid();
        }
    }

    /// Partes de um tipo à vista (o centro dentro da janela).
    fn on_screen_of(&mut self, cx: &mut AsyncWindowContext, kind: &str) -> Vec<Part> {
        let window = cx
            .update(|window, _| window.viewport_size())
            .ok()
            .map(|s| (f32::from(s.width), f32::from(s.height)));
        self.parts()
            .into_iter()
            .filter(|p| p.kind == kind)
            .filter(|p| {
                let seen = crate::probe::visible(p);
                let (x, y) = center(&seen);
                f32::from(seen.size.height) >= f32::from(p.bounds.size.height) - 0.5
                    && window.is_none_or(|(w, h)| x >= 0. && y >= 0. && x <= w && y <= h)
            })
            .collect()
    }

    async fn hover_all(&mut self, cx: &mut AsyncWindowContext, scope: &str) -> Result<(), String> {
        let area = self.part(cx, scope).await?;
        let seen = crate::probe::visible(&area);
        let mut targets: Vec<Part> = self
            .parts()
            .into_iter()
            .filter(|p| {
                (crate::probe::is_interactive(p) || p.kind.ends_with("scrollbar-track"))
                    && p.key != area.key
                    && contains(&seen, center(&crate::probe::visible(p)))
            })
            .collect();
        targets.sort_by(|a, b| center(&a.bounds).1.total_cmp(&center(&b.bounds).1));
        // Até três de cada tipo (de baixo para cima: as mais novas), para o
        // roteiro caber no prazo; todo tipo com gesto entra.
        let mut per_kind: BTreeMap<&'static str, usize> = BTreeMap::new();
        targets.reverse();
        targets.retain(|p| {
            let n = per_kind.entry(p.kind).or_default();
            *n += 1;
            *n <= 3
        });
        let mut problems = Vec::new();
        for target in &targets {
            dispatch(cx, mouse_move(PARKED, None));
            self.pointer = PARKED;
            // O ponteiro saiu: espera a tela parar (até 250 ms), não 250 ms.
            let mut previous = snapshot(&self.parts());
            for _ in 0..8 {
                next_frame(cx).await;
                let now = snapshot(&self.parts());
                if now == previous {
                    break;
                }
                previous = now;
            }
            let restless = self.restless_boxes(cx).await;
            let Some(now) = self.parts().into_iter().find(|p| p.key == target.key) else {
                continue;
            };
            let before = snapshot(&self.parts());
            #[cfg(feature = "headless")]
            let rest = capture_scene(cx);
            self.pointer_to(cx, &now, 0.5, 0.5).await;
            if let Err(problem) = self
                .hold_still(
                    cx,
                    &before,
                    &restless,
                    6,
                    &format!("ponteiro sobre {}", now.key),
                )
                .await
            {
                problems.push(problem);
            }
            // O destaque desta parte não entra no espaço da barra.
            #[cfg(feature = "headless")]
            if let (Some(rest), Some(lit)) = (rest, capture_scene(cx)) {
                let spaces = crate::bar_space::spaces(&self.parts());
                let found = crate::bar_space::invasions(Some(&rest), &lit, &spaces);
                self.report_bar(found);
            }
        }
        dispatch(cx, mouse_move(PARKED, None));
        self.pointer = PARKED;
        say_out!(
            "script: hover-all {}: {} partes, {} mudaram algo",
            area.key,
            targets.len(),
            problems.len()
        );
        if targets.is_empty() {
            return Err(format!("FALHOU hover-all: nada com gesto em {}", area.key));
        }
        for problem in &problems {
            say_err!("script: {problem}");
        }
        Ok(())
    }

    async fn reply_check(
        &mut self,
        cx: &mut AsyncWindowContext,
        selector: &str,
        send: bool,
    ) -> Result<(), String> {
        let target = self.part(cx, selector).await?;
        let parts = self.parts();
        let middle = center(&target.bounds);
        let Some(message) = parts
            .iter()
            .filter(|p| p.kind == "message" && contains(&p.bounds, middle))
            .min_by(|a, b| area_of(&a.bounds).total_cmp(&area_of(&b.bounds)))
            .cloned()
        else {
            return Err(format!(
                "FALHOU reply-check: {} fora de uma mensagem",
                target.key
            ));
        };
        // Longe da borda de baixo da conversa: lá o botão de ir ao fim fica
        // por cima da barra de ações e levaria o clique. E inteira abaixo da
        // borda de cima: o ponteiro vai ao meio da mensagem, que numa
        // mensagem alta cortada em cima fica fora da área (a de cima ganha).
        let mut message = message;
        if let Some(area) = parts.iter().find(|p| p.kind == "conversation") {
            let seen = crate::probe::visible(area);
            let limit = f32::from(seen.origin.y) + f32::from(seen.size.height) - 140.;
            let top_limit = f32::from(seen.origin.y) + 8.;
            let top = f32::from(message.bounds.origin.y);
            let bottom = top + f32::from(message.bounds.size.height);
            let mut shift = 0.;
            if bottom > limit {
                shift = limit - bottom;
            }
            if top + shift < top_limit {
                shift = top_limit - top;
            }
            // Mais alta que a faixa entre as duas bordas: o meio dela no meio
            // da faixa (nem o topo cortado nem o fundo sob o botão).
            if bottom - top > limit - top_limit {
                shift = (top_limit + limit) / 2. - (top + bottom) / 2.;
            }
            if shift.abs() > 0.5 {
                self.wheel(cx, point(center(&seen).0, center(&seen).1), shift);
                // O ponteiro sai de novo (a roda o pôs sobre uma mensagem).
                dispatch(cx, mouse_move(PARKED, None));
                self.pointer = PARKED;
                self.pause(cx, 500).await;
                refresh(cx).await;
                if let Some(moved) = self.parts().into_iter().find(|p| p.key == message.key) {
                    message = moved;
                }
            }
        }
        // O balão do lugar (ou o conteúdo solto) e as peças dentro dele.
        let parts = self.parts();
        let Some(place) = parts
            .iter()
            .filter(|p| {
                matches!(p.kind, "bubble" | "bare") && contains(&message.bounds, center(&p.bounds))
            })
            .max_by(|a, b| area_of(&a.bounds).total_cmp(&area_of(&b.bounds)))
            .cloned()
        else {
            return Err(format!(
                "FALHOU reply-check {}: a mensagem não tem balão nem conteúdo solto medido",
                message.key
            ));
        };
        // As peças de dentro, cada uma relativa ao balão: tipo, caixa e cantos
        // (a ordem, o tamanho e o raio de cada uma contam, não só o tipo).
        let layout_in =
            |parts: &[Part], within: &Bounds<Pixels>| -> Vec<(&'static str, [f32; 8])> {
                let mut out: Vec<(&'static str, [f32; 8])> = parts
                    .iter()
                    .filter(|p| REPLY_CONTENT_KINDS.contains(&p.kind))
                    .filter(|p| contains(within, center(&p.bounds)))
                    .map(|p| {
                        (
                            p.kind,
                            [
                                f32::from(p.bounds.origin.x) - f32::from(within.origin.x),
                                f32::from(p.bounds.origin.y) - f32::from(within.origin.y),
                                f32::from(p.bounds.size.width),
                                f32::from(p.bounds.size.height),
                                f32::from(p.corners.top_left),
                                f32::from(p.corners.top_right),
                                f32::from(p.corners.bottom_right),
                                f32::from(p.corners.bottom_left),
                            ],
                        )
                    })
                    .collect();
                out.sort_by(|a, b| {
                    a.0.cmp(b.0)
                        .then(a.1[1].total_cmp(&b.1[1]))
                        .then(a.1[0].total_cmp(&b.1[0]))
                });
                out
            };
        let expected = layout_in(&parts, &place.bounds);
        // As peças que já existiam (as da mensagem do lugar): a levantada
        // pode passar por cima delas, e só conta o que é dela.
        let before: BTreeSet<String> = parts.iter().map(|p| p.key.clone()).collect();
        // Abrir e cancelar a resposta não move nem muda o tamanho de nenhuma
        // mensagem: o lugar da levantada fica guardado.
        let rigid: Vec<String> = [
            "message",
            "bubble",
            "bare",
            "media",
            "lead",
            "quote",
            "attachment",
        ]
        .into_iter()
        .map(str::to_string)
        .collect();
        Box::pin(self.step(cx, Step::Rigid(rigid))).await?;
        Box::pin(self.step(cx, Step::HoverPart(message.key.clone(), 0.5, 0.5))).await?;
        self.pause(cx, 400).await;
        Box::pin(self.step(cx, Step::ClickPart("same:reply".into(), 0.5, 0.5))).await?;
        // A entrada leva 350 ms.
        self.pause(cx, 700).await;
        refresh(cx).await;
        let now = self.parts();
        let lifted = now
            .iter()
            .find(|p| p.kind == "reply-bubble" && p.value == Some(1.))
            .cloned();
        let place_now = now
            .iter()
            .find(|p| p.key == place.key)
            .cloned()
            .unwrap_or(place.clone());
        let mut problems = Vec::new();
        match &lifted {
            None => problems.push("a mensagem não foi levantada".to_string()),
            Some(lifted) => {
                if place_now.value != Some(1.) {
                    problems.push("o balão do lugar continua à vista com a levantada".into());
                }
                let dw =
                    f32::from(lifted.bounds.size.width) - f32::from(place_now.bounds.size.width);
                let dh =
                    f32::from(lifted.bounds.size.height) - f32::from(place_now.bounds.size.height);
                let dx = f32::from(lifted.bounds.origin.x) - f32::from(place_now.bounds.origin.x);
                if dw.abs() > 0.5 || dh.abs() > 0.5 {
                    problems.push(format!(
                        "a levantada tem outro tamanho que a do lugar ({dw:+.1} × {dh:+.1} px): falta ou sobra conteúdo"
                    ));
                }
                if dx.abs() > 0.5 {
                    problems.push(format!(
                        "a levantada está {dx:+.1} px para o lado da do lugar"
                    ));
                }
                let fresh: Vec<Part> = now
                    .iter()
                    .filter(|p| !before.contains(&p.key))
                    .cloned()
                    .collect();
                let shown = layout_in(&fresh, &lifted.bounds);
                let kinds =
                    |l: &[(&'static str, [f32; 8])]| l.iter().map(|p| p.0).collect::<Vec<_>>();
                if kinds(&shown) != kinds(&expected) {
                    problems.push(format!(
                        "a levantada tem as peças {:?} e a do lugar {:?}",
                        kinds(&shown),
                        kinds(&expected)
                    ));
                } else {
                    for (a, b) in shown.iter().zip(&expected) {
                        if a.1.iter().zip(&b.1).any(|(x, y)| (x - y).abs() > 0.5) {
                            problems.push(format!(
                                "a peça {} da levantada está em outra caixa ou com outros cantos (x, y, l, a, cantos {:?} contra {:?})",
                                a.0, a.1, b.1
                            ));
                        }
                    }
                }
                // Levantada de verdade: acima do compositor, no fim da
                // conversa (`py-4`: 16 px até a borda de baixo), não parada
                // sobre o lugar dela.
                if let Some(area) = now.iter().find(|p| p.kind == "conversation") {
                    let area = crate::probe::visible(area);
                    let area_bottom = f32::from(area.origin.y) + f32::from(area.size.height);
                    let bottom =
                        f32::from(lifted.bounds.origin.y) + f32::from(lifted.bounds.size.height);
                    let fits =
                        f32::from(lifted.bounds.size.height) + 56. < f32::from(area.size.height);
                    if fits && (area_bottom - 16. - bottom).abs() > 1. {
                        problems.push(format!(
                            "a levantada não está acima do compositor: termina a {:.1} px da borda de baixo da conversa (16 no coss)",
                            area_bottom - bottom
                        ));
                    }
                }
                let shown = kinds(&shown);
                say_out!(
                    "script: reply-check {}: levantada {:.1} × {:.1} em x {:.1} (lugar {:.1} × {:.1} em x {:.1}), peças {:?}",
                    message.key,
                    f32::from(lifted.bounds.size.width),
                    f32::from(lifted.bounds.size.height),
                    f32::from(lifted.bounds.origin.x),
                    f32::from(place_now.bounds.size.width),
                    f32::from(place_now.bounds.size.height),
                    f32::from(place_now.bounds.origin.x),
                    shown
                );
            }
        }
        // Esc: a levantada volta, quadro a quadro, até o balão do lugar.
        Box::pin(self.step(
            cx,
            Step::Key(Keystroke::parse("escape").map_err(|e| e.to_string())?),
        ))
        .await?;
        let mut last: Option<Bounds<Pixels>> = None;
        let mut flight = 0usize;
        let mut nearest = f32::INFINITY;
        let home_y = f32::from(place_now.bounds.origin.y);
        let mut landed = false;
        let start = crate::clock::instant();
        while crate::clock::since(start) < Duration::from_millis(1500) {
            wait(cx, 16).await;
            self.sample_rigid();
            let frame = self.parts();
            let flying = frame.iter().find(|p| p.kind == "reply-bubble");
            let home = frame.iter().find(|p| p.key == place.key);
            match flying {
                Some(flying) => {
                    // A volta só se aproxima do lugar (nada de subir mais
                    // antes de voltar, nem de ir e vir).
                    let away = (f32::from(flying.bounds.origin.y) - home_y).abs();
                    if away > nearest + 0.5 {
                        problems.push(format!(
                            "ao cancelar, a levantada se afastou do lugar ({nearest:.1} → {away:.1} px)"
                        ));
                    }
                    nearest = nearest.min(away);
                    flight += 1;
                    last = Some(flying.bounds);
                }
                None => {
                    match home {
                        Some(home) if home.value == Some(1.) => {
                            problems
                                .push("um quadro sem a levantada e com o lugar ainda vazio".into());
                        }
                        Some(home) => {
                            if let Some(last) = last {
                                let dx = f32::from(last.origin.x) - f32::from(home.bounds.origin.x);
                                let dy = f32::from(last.origin.y) - f32::from(home.bounds.origin.y);
                                if dx.abs() > 0.5 || dy.abs() > 0.5 {
                                    problems.push(format!(
                                        "ao cancelar, a levantada parou a {dx:+.1}, {dy:+.1} px do lugar e saltou para ele"
                                    ));
                                }
                            }
                        }
                        None => problems.push("o balão do lugar sumiu ao cancelar".into()),
                    }
                    landed = true;
                    break;
                }
            }
        }
        if !landed {
            problems.push("Esc não tirou a mensagem levantada".into());
        } else if flight < 3 {
            problems.push(format!(
                "a volta ao lugar não foi vista ({flight} quadros com a levantada saindo)"
            ));
        }
        Box::pin(self.step(cx, Step::EndRigid)).await?;
        if !problems.is_empty() {
            return Err(format!(
                "FALHOU reply-check {}: {}",
                message.key,
                problems.join("; ")
            ));
        }
        say_out!(
            "script: reply-check {}: a mesma mensagem levantada e de volta ao lugar",
            message.key
        );
        if send {
            // Enviar: a nova mensagem cita a respondida e a levantada some.
            dispatch(cx, mouse_move(PARKED, None));
            self.pointer = PARKED;
            self.pause(cx, 300).await;
            let quotes = self.parts().iter().filter(|p| p.kind == "quote").count();
            Box::pin(self.step(cx, Step::HoverPart(message.key.clone(), 0.5, 0.5))).await?;
            self.pause(cx, 400).await;
            Box::pin(self.step(cx, Step::ClickPart("same:reply".into(), 0.5, 0.5))).await?;
            self.pause(cx, 500).await;
            Box::pin(self.step(cx, Step::Type("Resposta de teste".into()))).await?;
            Box::pin(self.step(
                cx,
                Step::Key(Keystroke::parse("enter").map_err(|e| e.to_string())?),
            ))
            .await?;
            self.pause(cx, 1500).await;
            refresh(cx).await;
            let parts = self.parts();
            if parts.iter().any(|p| p.kind == "reply-bubble") {
                return Err(format!(
                    "FALHOU reply-check {}: a levantada ficou depois de enviar",
                    message.key
                ));
            }
            let newest = self
                .on_screen_of(cx, "message")
                .into_iter()
                .max_by(|a, b| center(&a.bounds).1.total_cmp(&center(&b.bounds).1));
            let quoted = newest.as_ref().is_some_and(|newest| {
                parts
                    .iter()
                    .any(|p| p.kind == "quote" && contains(&newest.bounds, center(&p.bounds)))
            });
            if !quoted {
                return Err(format!(
                    "FALHOU reply-check {}: a resposta enviada não tem a citação ({quotes} citações antes)",
                    message.key
                ));
            }
            say_out!(
                "script: reply-check {}: a resposta enviada cita",
                message.key
            );
        }
        Ok(())
    }

    async fn ink(
        &mut self,
        cx: &mut AsyncWindowContext,
        kind: &str,
        vertical: bool,
    ) -> Result<(), String> {
        if self.config.headless {
            // A tinta é pixel: fica com a janela real (portão de janela).
            say_out!("script: ink {kind}: fica na janela real (teste sem janela)");
            return Ok(());
        }
        let Some(grab) = self.config.grab.clone() else {
            return Err("FALHOU ink: esta janela não sabe capturar o quadro".into());
        };
        refresh(cx).await;
        // `TIPO`: todas as do tipo à vista; um seletor (`near:react`,
        // `kind:jump-latest:last`): só aquela.
        let parts = if kind.contains(':') {
            vec![self.part(cx, kind).await?]
        } else {
            self.on_screen_of(cx, kind)
        };
        if parts.is_empty() {
            return Err(format!("FALHOU ink: nenhuma parte `{kind}` à vista"));
        }
        let (frame, viewport) = cx
            .update(|window, _| (grab(window), window.viewport_size()))
            .map_err(|e| format!("ink: {e}"))?;
        let (width, height, data) = frame?;
        let scale = width as f32 / f32::from(viewport.width);
        for part in parts {
            let b = part.bounds;
            let (l, t) = (f32::from(b.origin.x), f32::from(b.origin.y));
            let (w, h) = (f32::from(b.size.width), f32::from(b.size.height));
            // Dentro da borda e do raio: 2 px lógicos para dentro.
            let inset = 2.;
            let radius = f32::from(part.corners.top_left)
                .max(f32::from(part.corners.bottom_left))
                .min(h / 2.)
                .min(w / 2.);
            let r = (radius - inset).max(0.);
            let inside = |x: f32, y: f32| {
                let (il, it, ir, ib) = (l + inset, t + inset, l + w - inset, t + h - inset);
                if x < il || x > ir || y < it || y > ib {
                    return false;
                }
                let cx = x.clamp(il + r, ir - r);
                let cy = y.clamp(it + r, ib - r);
                (x - cx).powi(2) + (y - cy).powi(2) <= r * r
            };
            let x0 = (l * scale).floor().max(0.) as u32;
            let y0 = (t * scale).floor().max(0.) as u32;
            let x1 = (((l + w) * scale).ceil() as u32).min(width);
            let y1 = (((t + h) * scale).ceil() as u32).min(height);
            let pixel = |x: u32, y: u32| {
                let o = ((y * width + x) * 4) as usize;
                [data[o], data[o + 1], data[o + 2]]
            };
            // O fundo: a cor mais comum dentro da parte.
            let mut counts: BTreeMap<[u8; 3], usize> = BTreeMap::new();
            let mut cells = Vec::new();
            for y in y0..y1 {
                for x in x0..x1 {
                    let (lx, ly) = ((x as f32 + 0.5) / scale, (y as f32 + 0.5) / scale);
                    if inside(lx, ly) {
                        let p = pixel(x, y);
                        *counts.entry([p[0] >> 2, p[1] >> 2, p[2] >> 2]).or_default() += 1;
                        cells.push((x, y, p));
                    }
                }
            }
            let Some(bg) = counts.iter().max_by_key(|(_, n)| **n).map(|(c, _)| *c) else {
                continue;
            };
            let bg = [bg[0] << 2, bg[1] << 2, bg[2] << 2];
            let (mut il, mut it, mut ir, mut ib) = (u32::MAX, u32::MAX, 0, 0);
            let mut rows: BTreeMap<u32, usize> = BTreeMap::new();
            for (x, y, p) in cells {
                let diff = (0..3)
                    .map(|i| (p[i] as i32 - bg[i] as i32).abs())
                    .max()
                    .unwrap_or(0);
                if diff > 48 {
                    il = il.min(x);
                    ir = ir.max(x);
                    it = it.min(y);
                    ib = ib.max(y);
                    *rows.entry(y).or_default() += 1;
                }
            }
            // `ink` (ícone com texto): embaixo conta a linha de base, a última
            // linha cheia; as pernas do p e do ç (linhas com menos de um
            // quarto da tinta da linha mais cheia) não são o corpo do texto.
            if !vertical && !rows.is_empty() {
                let full = rows.values().copied().max().unwrap_or(0);
                if let Some((&base, _)) = rows.iter().rev().find(|(_, n)| **n * 4 >= full) {
                    ib = base;
                }
            }
            if il == u32::MAX {
                say_err!(
                    "script: FALHOU ink {}: nenhuma tinta dentro da parte",
                    part.key
                );
                continue;
            }
            // Folgas em pixels lógicos, da borda de fora até a tinta.
            let left = il as f32 / scale - l;
            let right = l + w - (ir + 1) as f32 / scale;
            let top = it as f32 / scale - t;
            let bottom = t + h - (ib + 1) as f32 / scale;
            say_out!(
                "script: ink {}: esquerda {left:.1} direita {right:.1} em cima {top:.1} embaixo {bottom:.1}",
                part.key
            );
            if (left - right).abs() > 1. {
                say_err!(
                    "script: FALHOU ink {}: tinta fora do centro na horizontal ({left:.1} px à esquerda, {right:.1} à direita)",
                    part.key
                );
            }
            if (top - bottom).abs() > 1. {
                say_err!(
                    "script: FALHOU ink {}: tinta fora do centro na vertical ({top:.1} px em cima, {bottom:.1} embaixo)",
                    part.key
                );
            }
        }
        Ok(())
    }

    /// A regra do espaço da barra ([`crate::bar_space`]) no quadro de agora,
    /// contra o do passo anterior. Só sem janela (a cena em números).
    #[cfg(feature = "headless")]
    async fn bar_check(&mut self, cx: &mut AsyncWindowContext) {
        let Some(frame) = capture_scene(cx) else {
            return;
        };
        let spaces = crate::bar_space::spaces(&self.parts());
        let (same, changed): (Vec<_>, Vec<_>) = spaces.iter().cloned().partition(|s| {
            self.bar_spaces
                .iter()
                .any(|b| b.owner == s.owner && b.bar == s.bar)
        });
        let mut found = crate::bar_space::invasions(self.bar_frame.as_ref(), &frame, &same);
        found.extend(crate::bar_space::invasions(None, &frame, &changed));
        // A regra do texto equilibrado ([`crate::text_balance`]), no mesmo
        // quadro: cada linha relatada uma vez.
        for problem in crate::text_balance::unbalanced(&self.parts(), &frame) {
            if self.bar_found.insert(problem.clone()) {
                say_err!("script: FALHOU texto {problem}");
            }
        }
        self.bar_frame = Some(frame);
        self.bar_spaces = spaces;
        self.report_bar(found);
    }

    #[cfg(not(feature = "headless"))]
    async fn bar_check(&mut self, _: &mut AsyncWindowContext) {}

    /// A regra do começo ([`crate::scroll_start`]) depois de um passo: só
    /// quando este e o anterior foram sem gesto de rolagem (`quiet`).
    fn start_check(&mut self, quiet: bool) {
        let areas = crate::scroll_start::areas(&self.parts());
        if quiet && self.start_quiet {
            for problem in crate::scroll_start::moved(&self.start_areas, &areas) {
                say_err!("script: FALHOU começo {problem}");
            }
        }
        self.start_areas = areas;
        self.start_quiet = quiet;
    }

    /// Uma linha `FALHOU barra` por destaque (a mesma forma numa linha mais
    /// abaixo não repete).
    #[cfg(feature = "headless")]
    fn report_bar(&mut self, found: Vec<crate::bar_space::Invasion>) {
        for invasion in found {
            let v = invasion.visible;
            let key = format!(
                "{} {} {:.0} {:.0} {:.0}",
                invasion.owner,
                invasion.what,
                v.left(),
                v.right(),
                v.size.height
            );
            if self.bar_found.insert(key) {
                say_err!("script: FALHOU barra {}", invasion.describe());
            }
        }
    }

    /// `bar-sweep [SEL]`: o ponteiro desce de 10 em 10 px pelo meio e pela
    /// direita de cada área com rolagem vertical à vista (ou da que contém
    /// SEL), e cada quadro passa pela regra do espaço da barra contra o
    /// quadro com o ponteiro fora. Imprime o destaque achado e a folga até
    /// a barra.
    #[cfg(feature = "headless")]
    async fn bar_sweep(
        &mut self,
        cx: &mut AsyncWindowContext,
        selector: Option<String>,
    ) -> Result<(), String> {
        let target = match &selector {
            Some(s) => Some(self.part(cx, s).await?),
            None => None,
        };
        let mut spaces = crate::bar_space::spaces(&self.parts());
        if let Some(t) = &target {
            let (x, y) = center(&t.bounds);
            spaces.retain(|s| {
                let v = s.viewport;
                x >= v.left() && x <= v.right() && y >= v.top() && y <= v.bottom()
            });
        }
        if spaces.is_empty() {
            return Err(format!(
                "FALHOU bar-sweep: nenhuma área com rolagem vertical à vista{}",
                selector.map(|s| format!(" em {s}")).unwrap_or_default()
            ));
        }
        for space in spaces {
            dispatch(cx, mouse_move(PARKED, None));
            self.pointer = PARKED;
            for _ in 0..3 {
                next_frame(cx).await;
            }
            let rest = capture_scene(cx).ok_or("bar-sweep: sem a cena desenhada")?;
            let xs = [
                space.viewport.left() + space.viewport.size.width * 0.5,
                space.bar.left() - 12.,
            ];
            let mut highlight = None;
            // O alto de cada destaque da mesma forma (o passo entre linhas).
            let mut tops: Vec<f32> = Vec::new();
            let mut positions = 0;
            let mut y = space.bar.top() + 4.;
            while y < space.bar.bottom() - 4. {
                for x in xs {
                    let at = point(x, y);
                    self.pointer = at;
                    dispatch(cx, mouse_move(at, None));
                    next_frame(cx).await;
                    next_frame(cx).await;
                    let Some(now) = capture_scene(cx) else {
                        continue;
                    };
                    positions += 1;
                    let lit = crate::bar_space::highlight_at(&rest, &now, &space, (x, y));
                    if let Some(h) = lit {
                        let first = *highlight.get_or_insert(h);
                        if (h.size.height - first.size.height).abs() < 0.5
                            && !tops.iter().any(|t| (t - h.top()).abs() < 0.5)
                        {
                            tops.push(h.top());
                        }
                    }
                    let found = crate::bar_space::invasions(
                        Some(&rest),
                        &now,
                        std::slice::from_ref(&space),
                    );
                    self.report_bar(found);
                }
                y += 10.;
            }
            let v = space.viewport;
            let seen = match highlight {
                Some(h) => format!(
                    "destaque x {:.1}–{:.1} (largura {:.1}, altura {:.1}), {:.1} px da borda esquerda, {:.1} px até o espaço da barra",
                    h.left(),
                    h.right(),
                    h.size.width,
                    h.size.height,
                    h.left() - v.left(),
                    space.bar.left() - h.right()
                ),
                None => "sem destaque de hover".into(),
            };
            tops.sort_by(f32::total_cmp);
            let pitch = tops
                .windows(2)
                .map(|w| w[1] - w[0])
                .fold(f32::INFINITY, f32::min);
            let seen = if pitch.is_finite() {
                let height = highlight.map_or(0., |h| h.size.height);
                format!(
                    "{seen}; passo entre linhas {pitch:.1} px ({:.1} de espaço)",
                    pitch - height
                )
            } else {
                seen
            };
            say_out!(
                "script: bar-sweep {}: área x {:.1}–{:.1}, espaço da barra x {:.1}–{:.1} (trilha {:.1} px da borda); {positions} posições; {seen}",
                space.owner,
                v.left(),
                v.right(),
                space.bar.left(),
                space.bar.right(),
                v.right() - space.bar.left()
            );
        }
        dispatch(cx, mouse_move(PARKED, None));
        self.pointer = PARKED;
        Ok(())
    }

    #[cfg(not(feature = "headless"))]
    async fn bar_sweep(
        &mut self,
        _: &mut AsyncWindowContext,
        _: Option<String>,
    ) -> Result<(), String> {
        Err("bar-sweep: só no laço sem janela (recurso `headless`)".into())
    }

    fn report_coverage(&self) {
        let list = |set: &BTreeSet<&'static str>| set.iter().copied().collect::<Vec<_>>().join(",");
        say_out!(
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
        dispatch(cx, mouse_move(at, self.pressed));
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
                    say_out!("notch {} {notches}", trace_ms());
                }
                let at = self.at(at);
                if at != self.pointer {
                    self.pointer = at;
                    dispatch(cx, mouse_move(at, self.pressed));
                }
                dispatch(cx, notch(at, notches));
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
                    type_char(cx, c);
                }
            }
            Step::TypeSteady(kinds, text) => self.type_steady(cx, &kinds, &text).await?,
            Step::RollSteady(selector, notches, times, every) => {
                self.roll_steady(cx, &selector, notches, times, every)
                    .await?
            }
            Step::Wait(ms) => self.pause(cx, ms).await,
            Step::Until(kind) => {
                let start = std::time::Instant::now();
                while !self.parts().iter().any(|p| p.kind == kind) {
                    if start.elapsed() > Duration::from_secs(10) {
                        return Err(format!("until: `{kind}` não apareceu em 10 s"));
                    }
                    // Sem janela, o tempo do roteiro não passa sozinho.
                    if self.config.headless {
                        std::thread::sleep(Duration::from_millis(5));
                    }
                    next_frame(cx).await;
                }
            }
            Step::Shot(name) => self.shot(cx, &name).await?,
            Step::FocusAt(at) => {
                let at = self.at(at);
                let Some(focus_at) = self.config.focus_at.clone() else {
                    return Err("focus X Y: esta janela não sabe focar por ponto".into());
                };
                LAST_INPUT.with(|last| last.set(Some(crate::clock::instant())));
                let focused = cx
                    .update(|window, cx| focus_at(window, pos(at), cx))
                    .map_err(|e| format!("focus: {e}"))?;
                if !focused {
                    return Err(format!("focus: nada focável em {} {}", at.x, at.y));
                }
            }
            Step::Focus => {
                cx.update(|window, cx| {
                    say_out!(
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
            Step::ExpectFocus(context) => {
                refresh(cx).await;
                let stack = cx
                    .update(|window, cx| {
                        window
                            .focused(cx)
                            .map(|_| window.context_stack())
                            .unwrap_or_default()
                    })
                    .unwrap_or_default();
                if stack.iter().any(|c| c.contains(&context)) {
                    say_out!("script: ok expect-focus {context}");
                } else {
                    let seen: Vec<String> = stack.iter().map(|c| format!("{c:?}")).collect();
                    say_err!(
                        "script: FALHOU expect-focus {context}: foco em [{}]",
                        seen.join(" > ")
                    );
                }
            }
            Step::Origin(None) => self.origin = point(0., 0.),
            Step::OriginPart(selector) => {
                let part = self.part(cx, &selector).await?;
                self.exercised(&part);
                self.origin = point(
                    f32::from(part.bounds.origin.x),
                    f32::from(part.bounds.origin.y),
                );
            }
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
                        _ => *self.clock.insert(crate::clock::instant()),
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
                // Chegar com o ponteiro não muda a caixa de nada.
                let calm = self.restless_boxes(cx).await;
                let arrived = snapshot(&self.parts());
                self.pointer_to(cx, &part, fx, fy).await;
                self.hold_still(
                    cx,
                    &arrived,
                    &calm,
                    4,
                    &format!("ponteiro sobre {}", part.key),
                )
                .await?;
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
            Step::ClickPartWith(selector, fx, fy, button, clicks) => {
                let part = self.part(cx, &selector).await?;
                self.exercised(&part);
                self.pointer_to(cx, &part, fx, fy).await;
                refresh(cx).await;
                self.restless = self.restless(cx).await;
                let before = snapshot(&self.parts());
                let at = self.pointer;
                for count in 1..=clicks {
                    dispatch(cx, mouse_down_with(at, button, count));
                    wait(cx, 30).await;
                    dispatch(cx, mouse_up_with(at, button, count));
                    wait(cx, 30).await;
                }
                let what = match (button, clicks) {
                    (MouseButton::Right, _) => "clique direito",
                    (_, 2) => "duplo clique",
                    _ => "clique triplo",
                };
                self.effect(cx, &before, &format!("{what} em {}", part.key))
                    .await?;
            }
            Step::ExpectClipboard(expected) => {
                // Com janela, a área de transferência é a do usuário: não se
                // lê nem se imprime. Sem janela, é a da plataforma de teste.
                if !self.config.headless {
                    return Err(
                        "expect-clipboard: só no laço sem janela (a área de transferência real é do usuário)"
                            .into(),
                    );
                }
                refresh(cx).await;
                let seen = cx
                    .update(|_, cx| cx.read_from_clipboard().and_then(|item| item.text()))
                    .ok()
                    .flatten();
                if seen.as_deref() == Some(expected.as_str()) {
                    say_out!("script: ok expect-clipboard {expected}");
                } else {
                    // Sem o conteúdo: só o tamanho do que havia.
                    say_err!(
                        "script: FALHOU expect-clipboard {expected}: o conteúdo é outro ({})",
                        seen.map_or("vazia".to_string(), |s| format!(
                            "{} caracteres",
                            s.chars().count()
                        ))
                    );
                }
            }
            Step::DropPart(selector, paths) => {
                let part = self.part(cx, &selector).await?;
                self.exercised(&part);
                self.pointer_to(cx, &part, 0.5, 0.5).await;
                let at = point(px(self.pointer.x), px(self.pointer.y));
                let before = snapshot(&self.parts());
                let paths =
                    crate::kit::ExternalPaths(paths.iter().map(std::path::PathBuf::from).collect());
                dispatch(
                    cx,
                    PlatformInput::FileDrop(crate::kit::FileDropEvent::Entered {
                        position: at,
                        paths,
                    }),
                );
                wait(cx, 30).await;
                dispatch(
                    cx,
                    PlatformInput::FileDrop(crate::kit::FileDropEvent::Pending { position: at }),
                );
                wait(cx, 30).await;
                dispatch(
                    cx,
                    PlatformInput::FileDrop(crate::kit::FileDropEvent::Submit { position: at }),
                );
                wait(cx, 60).await;
                self.effect(cx, &before, &format!("arquivos soltos em {}", part.key))
                    .await?;
            }
            Step::PressPart(selector, fx, fy, down) => {
                let part = self.part(cx, &selector).await?;
                self.exercised(&part);
                self.pointer_to(cx, &part, fx, fy).await;
                let at = self.pointer;
                if down {
                    self.pressed = Some(MouseButton::Left);
                    dispatch(cx, mouse_down(at));
                } else {
                    self.pressed = None;
                    dispatch(cx, mouse_up(at));
                }
                wait(cx, 60).await;
            }
            Step::HoverPart(selector, fx, fy) => {
                let part = self.part(cx, &selector).await?;
                self.exercised(&part);
                self.restless = self.restless(cx).await;
                let before = snapshot(&self.parts());
                let calm = self.restless_boxes(cx).await;
                self.pointer_to(cx, &part, fx, fy).await;
                self.effect(cx, &before, &format!("ponteiro sobre {}", part.key))
                    .await?;
                // O efeito do hover é só aparência (cor, barra que aparece):
                // nenhuma parte que já existia muda de caixa.
                self.hold_still(
                    cx,
                    &before,
                    &calm,
                    6,
                    &format!("ponteiro sobre {}", part.key),
                )
                .await?;
            }
            Step::DragPart(selector, from, to, vertical) => {
                let part = self.part(cx, &selector).await?;
                self.exercised(&part);
                // Sem descontar o que muda sozinho: arrastar a busca de um
                // áudio tocando muda a própria sonda que já andava (o
                // roteiro confere o ponto com `expect`).
                let before = snapshot(&self.parts());
                let b = part.bounds;
                let along = |f: f32| {
                    let middle = point(
                        f32::from(b.origin.x) + f32::from(b.size.width) / 2.,
                        f32::from(b.origin.y) + f32::from(b.size.height) / 2.,
                    );
                    if vertical {
                        point(
                            middle.x,
                            f32::from(b.origin.y) + f32::from(b.size.height) * f,
                        )
                    } else {
                        point(
                            f32::from(b.origin.x) + f32::from(b.size.width) * f,
                            middle.y,
                        )
                    }
                };
                let origin = std::mem::replace(&mut self.origin, point(0., 0.));
                let result = Box::pin(self.step(cx, Step::Drag(along(from), along(to)))).await;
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
                // Espera o estado chegar (a cada quadro, até 500 ms), em vez
                // de ler uma vez depois de um tempo fixo.
                let start = crate::clock::instant();
                let (found, ok) = loop {
                    refresh(cx).await;
                    let found = self.select(cx, &selector);
                    let ok = match (op.as_str(), &found) {
                        ("present", found) => found.is_some(),
                        ("absent", found) => found.is_none(),
                        (_, None) => false,
                        (op, Some(part)) => compare(op, part.value.unwrap_or(f32::NAN), value)?,
                    };
                    if ok || crate::clock::since(start) >= Duration::from_millis(500) {
                        break (found, ok);
                    }
                };
                let seen = found.map_or("ausente".to_string(), |p| {
                    p.value
                        .map_or("sem valor".to_string(), |v| format!("{v:.3}"))
                });
                if ok {
                    say_out!("script: ok {selector} {op} {value} ({seen})");
                } else {
                    say_err!("script: FALHOU expect {selector} {op} {value} (medido: {seen})");
                }
            }
            Step::ExpectNear(selector, max) => {
                refresh(cx).await;
                let pointer = self.pointer;
                let Some(part) = self.select(cx, &selector) else {
                    return Err(format!("expect-near {selector}: ausente"));
                };
                let b = part.bounds;
                let (x0, y0) = (f32::from(b.origin.x), f32::from(b.origin.y));
                let (x1, y1) = (x0 + f32::from(b.size.width), y0 + f32::from(b.size.height));
                let dx = (x0 - pointer.x).max(pointer.x - x1).max(0.);
                let dy = (y0 - pointer.y).max(pointer.y - y1).max(0.);
                let distance = (dx * dx + dy * dy).sqrt();
                if distance <= max {
                    say_out!("script: ok expect-near {selector} {max} ({distance:.1} px)");
                } else {
                    say_err!(
                        "script: FALHOU expect-near {selector} {max}: a {distance:.1} px do ponteiro ({:.0}, {:.0})",
                        pointer.x,
                        pointer.y
                    );
                }
            }
            Step::ExpectInside(selector) => {
                refresh(cx).await;
                let Some(part) = self.select(cx, &selector) else {
                    return Err(format!("expect-inside {selector}: ausente"));
                };
                let (w, h) = cx
                    .update(|window, _| window.viewport_size())
                    .map(|s| (f32::from(s.width), f32::from(s.height)))
                    .unwrap_or((0., 0.));
                let b = part.bounds;
                let (x0, y0) = (f32::from(b.origin.x), f32::from(b.origin.y));
                let (x1, y1) = (x0 + f32::from(b.size.width), y0 + f32::from(b.size.height));
                if x0 >= -0.5 && y0 >= -0.5 && x1 <= w + 0.5 && y1 <= h + 0.5 {
                    say_out!("script: ok expect-inside {selector}");
                } else {
                    say_err!(
                        "script: FALHOU expect-inside {selector}: ({x0:.0}, {y0:.0})–({x1:.0}, {y1:.0}) fora da janela {w:.0}×{h:.0}"
                    );
                }
            }
            Step::ExpectHeight(selector, op, value) => {
                // Como o `expect`, com a altura da caixa no lugar do valor.
                let start = crate::clock::instant();
                let (found, ok) = loop {
                    refresh(cx).await;
                    let found = self.select(cx, &selector);
                    let ok = match &found {
                        None => false,
                        Some(part) => compare(&op, f32::from(part.bounds.size.height), value)?,
                    };
                    if ok || crate::clock::since(start) >= Duration::from_millis(500) {
                        break (found, ok);
                    }
                };
                let seen = found.map_or("ausente".to_string(), |p| {
                    format!("{:.1}", f32::from(p.bounds.size.height))
                });
                if ok {
                    say_out!("script: ok altura {selector} {op} {value} ({seen})");
                } else {
                    say_err!(
                        "script: FALHOU expect-height {selector} {op} {value} (medido: {seen})"
                    );
                }
            }
            Step::ExpectAny(kind, op, value) => {
                // Como o `expect`: até 500 ms pelo estado.
                let start = crate::clock::instant();
                let (parts, ok) = loop {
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
                    if ok || crate::clock::since(start) >= Duration::from_millis(500) {
                        break (parts, ok);
                    }
                };
                let values: Vec<String> = parts
                    .iter()
                    .filter_map(|p| p.value)
                    .take(12)
                    .map(|v| format!("{v:.2}"))
                    .collect();
                if ok {
                    say_out!("script: ok algum {kind} {op} {value}");
                } else {
                    say_err!(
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
                } else if let Some(n) = spec.strip_prefix('!') {
                    // `!0`: mudou desde o `mark` (sem saber para quanto).
                    let n: f32 = n.parse().unwrap_or(0.);
                    (count != base + n, format!("diferente de {}", base + n))
                } else {
                    let (op, n) =
                        spec.split_at(spec.find(|c: char| c.is_ascii_digit()).unwrap_or(0));
                    let n: f32 = n.parse().unwrap_or(0.);
                    (compare(op, count, n)?, format!("{op}{n}"))
                };
                let what = if sum { "expect-sum" } else { "expect-count" };
                if ok {
                    say_out!("script: ok {what} {kind}: {count}");
                } else {
                    say_err!("script: FALHOU {what} {kind}: {count} (esperado {wanted})");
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
                        say_out!("script: ok {kind} à vista");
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
                    say_out!("script: pulado, nenhuma parte {kind} na conversa");
                    self.skipping = true;
                } else {
                    say_err!("script: FALHOU reveal: nenhuma parte {kind} à vista");
                }
            }
            Step::Centered(selector, container, tol) => {
                refresh(cx).await;
                let (Some(part), Some(boxed)) =
                    (self.select(cx, &selector), self.select(cx, &container))
                else {
                    say_err!(
                        "script: FALHOU centered: `{selector}` ou `{container}` não desenhada"
                    );
                    return Ok(());
                };
                let off = center(&part.bounds).1 - center(&boxed.bounds).1;
                if off.abs() <= tol {
                    say_out!("script: ok {} centrada ({off:.1} px)", part.key);
                } else {
                    say_err!(
                        "script: FALHOU centered {}: {off:.1} px do centro de {} (tolerância {tol})",
                        part.key,
                        boxed.key
                    );
                }
            }
            Step::Scene(id, name, times) => self.scene(cx, &id, &name, &times).await?,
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
                    say_out!(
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
            Step::HoverAll(scope) => self.hover_all(cx, &scope).await?,
            Step::BarSweep(selector) => self.bar_sweep(cx, selector).await?,
            Step::Rigid(kinds) => {
                // O começo com tudo parado (uma rolagem animada terminando
                // não conta como deslocamento).
                let mut last = Vec::new();
                for _ in 0..40 {
                    refresh(cx).await;
                    let now: Vec<(String, [i32; 4], Option<i32>)> = snapshot(&self.parts())
                        .into_iter()
                        .map(|(k, b, _)| (k, b, None))
                        .collect();
                    if now == last {
                        break;
                    }
                    last = now;
                }
                let parts = self.parts();
                let area = parts
                    .iter()
                    .find(|p| p.kind == "conversation")
                    .map(crate::probe::visible)
                    .unwrap_or_default();
                let base: BTreeMap<String, Bounds<Pixels>> = parts
                    .iter()
                    .filter(|p| kinds.iter().any(|k| k == p.kind))
                    .filter(|p| {
                        let seen = crate::probe::visible(p);
                        seen.size == p.bounds.size && contains(&area, center(&p.bounds))
                    })
                    .map(|p| (p.key.clone(), p.bounds))
                    .collect();
                if base.is_empty() {
                    return Err(format!(
                        "FALHOU rigid: nenhuma parte {} à vista",
                        kinds.join(",")
                    ));
                }
                self.rigid = Some(RigidWatch {
                    kinds,
                    base,
                    area,
                    problems: Vec::new(),
                    frames: 0,
                });
            }
            Step::EndRigid => {
                refresh(cx).await;
                self.sample_rigid();
                let Some(mut watch) = self.rigid.take() else {
                    return Err("FALHOU end-rigid sem rigid".into());
                };
                // No fim, tudo de volta ao lugar do começo.
                let parts = self.parts();
                for (key, base) in &watch.base {
                    match parts.iter().find(|p| &p.key == key) {
                        Some(p) if p.bounds != *base => {
                            let d = |a: Pixels, b: Pixels| f32::from(a) - f32::from(b);
                            let off = [
                                d(p.bounds.origin.x, base.origin.x),
                                d(p.bounds.origin.y, base.origin.y),
                                d(p.bounds.size.width, base.size.width),
                                d(p.bounds.size.height, base.size.height),
                            ];
                            if off.iter().any(|v| v.abs() > 0.5) {
                                watch.problems.push(format!(
                                    "{key} não voltou ao lugar ({:+.1} {:+.1} {:+.1}×{:+.1})",
                                    off[0], off[1], off[2], off[3]
                                ));
                            }
                        }
                        Some(_) => {}
                        None => watch.problems.push(format!("{key} não voltou à tela")),
                    }
                }
                say_out!(
                    "script: rigid: {} partes vigiadas em {} quadros, {} problemas",
                    watch.base.len(),
                    watch.frames,
                    watch.problems.len()
                );
                for problem in watch.problems.iter().take(8) {
                    say_err!("script: FALHOU rigid: {problem}");
                }
            }
            Step::Pin(selectors) => {
                self.pinned.clear();
                for selector in selectors {
                    let part = self.part(cx, &selector).await?;
                    self.pinned.push((selector, part.bounds));
                }
            }
            Step::ExpectPinned => {
                if self.pinned.is_empty() {
                    return Err("FALHOU expect-pinned sem pin".into());
                }
                let mut problems = Vec::new();
                for (selector, base) in self.pinned.clone() {
                    let part = self.part(cx, &selector).await?;
                    let b = part.bounds;
                    let d = |a: Pixels, b: Pixels| f32::from(a) - f32::from(b);
                    let off = [
                        d(b.origin.x, base.origin.x),
                        d(b.origin.y, base.origin.y),
                        d(b.size.width, base.size.width),
                        d(b.size.height, base.size.height),
                    ];
                    if off.iter().any(|v| v.abs() > 0.5) {
                        problems.push(format!(
                            "{selector} mudou de lugar ({:+.1} {:+.1} {:+.1}×{:+.1})",
                            off[0], off[1], off[2], off[3]
                        ));
                    }
                }
                if !problems.is_empty() {
                    return Err(format!("FALHOU expect-pinned: {}", problems.join("; ")));
                }
                say_out!("script: pinned: {} partes no lugar", self.pinned.len());
            }
            Step::ScrollPart(selector, fx, fy, delta, ctrl) => {
                let part = self.part(cx, &selector).await?;
                self.exercised(&part);
                self.pointer_to(cx, &part, fx, fy).await;
                // O que muda sozinho (um vídeo tocando) não conta como efeito.
                self.restless = self.restless(cx).await;
                let before = snapshot(&self.parts());
                dispatch(
                    cx,
                    PlatformInput::Scroll(ScrollEvent {
                        position: pos(self.pointer),
                        delta,
                        modifiers: Modifiers {
                            control: ctrl,
                            ..Default::default()
                        },
                        ..Default::default()
                    }),
                );
                self.effect(cx, &before, &format!("roda sobre {}", part.key))
                    .await?;
            }
            Step::PinchPart(selector, fx, fy, delta) => {
                let part = self.part(cx, &selector).await?;
                self.exercised(&part);
                self.pointer_to(cx, &part, fx, fy).await;
                self.restless = self.restless(cx).await;
                let before = snapshot(&self.parts());
                dispatch(
                    cx,
                    PlatformInput::Pinch(PinchEvent {
                        position: pos(self.pointer),
                        delta,
                        phase: TouchPhase::Moved,
                        ..Default::default()
                    }),
                );
                self.effect(cx, &before, &format!("pinça sobre {}", part.key))
                    .await?;
            }
            Step::Anchor(selector, on) => {
                if let Some((on, fx, fy)) = on {
                    let target = self.part(cx, &on).await?;
                    self.pointer_to(cx, &target, fx, fy).await;
                }
                let part = self.part(cx, &selector).await?;
                let b = part.bounds;
                let fraction = point(
                    (self.pointer.x - f32::from(b.origin.x)) / f32::from(b.size.width).max(1.),
                    (self.pointer.y - f32::from(b.origin.y)) / f32::from(b.size.height).max(1.),
                );
                self.anchor = Some((selector, fraction));
            }
            Step::ExpectAnchor(axis) => {
                let Some((selector, fraction)) = self.anchor.clone() else {
                    return Err("FALHOU expect-anchor sem anchor".into());
                };
                // Espera a caixa nova (a cada quadro, até 500 ms).
                let start = crate::clock::instant();
                let (dx, dy) = loop {
                    refresh(cx).await;
                    let b = self.part(cx, &selector).await?.bounds;
                    let x = f32::from(b.origin.x) + f32::from(b.size.width) * fraction.x;
                    let y = f32::from(b.origin.y) + f32::from(b.size.height) * fraction.y;
                    let off = (x - self.pointer.x, y - self.pointer.y);
                    let off = (
                        if axis == Some('y') { 0. } else { off.0 },
                        if axis == Some('x') { 0. } else { off.1 },
                    );
                    if (off.0.abs() <= 0.5 && off.1.abs() <= 0.5)
                        || crate::clock::since(start) >= Duration::from_millis(500)
                    {
                        break off;
                    }
                };
                if dx.abs() > 0.5 || dy.abs() > 0.5 {
                    return Err(format!(
                        "FALHOU expect-anchor: o ponto de {selector} sob o ponteiro andou {dx:+.1} {dy:+.1} px"
                    ));
                }
                say_out!("script: âncora: {selector} parado sob o ponteiro ({dx:+.2} {dy:+.2} px)");
            }
            Step::ReplyCheck(selector, send) => self.reply_check(cx, &selector, send).await?,
            Step::Ink(kind, vertical) => self.ink(cx, &kind, vertical).await?,
            Step::Smooth(kinds, ms, limit) => {
                crate::probe::record_frames();
                wait(cx, ms).await;
                let frames = crate::probe::take_frames();
                let report = biggest_jerk(&frames, &kinds);
                match report {
                    None => return Err(format!("smooth {}: nada medido", kinds.join(","))),
                    Some((step, what)) if step > limit => say_err!(
                        "script: FALHOU smooth: tranco de {step:.1} px (regra: {limit}) em {what}; {} quadros",
                        frames.len()
                    ),
                    Some((step, what)) => say_out!(
                        "script: ok smooth: o maior tranco foi {step:.1} px ({what}); {} quadros",
                        frames.len()
                    ),
                }
            }
            Step::Contracts => {
                refresh(cx).await;
                let parts = self.parts();
                let problems = crate::contracts::check(&parts);
                say_out!(
                    "script: contratos: {} partes medidas, {} violações",
                    parts.len(),
                    problems.len()
                );
                for problem in problems {
                    say_err!("script: FALHOU contrato {problem}");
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
                say_out!(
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
        let held = crate::clock::instant();
        while crate::clock::since(held) < Duration::from_millis(hold) {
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
            say_err!(
                "script: FALHOU polegar {key}: a tela andou {:.0} px depois de soltar",
                (b - a).abs()
            );
        }
        say_out!(
            "script: drag-thumb {key} até {to}: {samples} quadros, maior distância do ponteiro {worst:.1} px, maior recuo {against:.1} px, fração {reached:.3}"
        );
        if worst > TOLERANCE || against > 1. {
            say_err!(
                "script: FALHOU polegar {key}: saiu de baixo do ponteiro ({worst:.1} px; recuo {against:.1} px; tolerância {TOLERANCE} px)"
            );
        }
        if (reached - to).abs() > 0.01 || reached.is_nan() {
            say_err!(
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
    /// `type-steady` (ver o começo do módulo).
    async fn type_steady(
        &mut self,
        cx: &mut AsyncWindowContext,
        kinds: &[String],
        text: &str,
    ) -> Result<(), String> {
        let boxes = |frame: &crate::probe::Frame| -> BTreeMap<String, [f32; 4]> {
            frame
                .parts
                .values()
                .filter(|p| kinds.iter().any(|k| k == p.kind))
                .map(|p| (p.key.clone(), corners(&p.bounds)))
                .collect()
        };
        let trace = var("GATE_TRACE_FRAMES").is_some();
        let (mut frames, mut resized, mut problems) = (0, 0, Vec::new());
        let mut watched = 0;
        for (ix, c) in text.chars().enumerate() {
            crate::probe::record_frames();
            type_char(cx, c);
            for _ in 0..6 {
                wait(cx, 8).await;
            }
            next_frame(cx).await;
            let shown = crate::probe::take_frames();
            let Some(last) = shown.last().map(&boxes) else {
                continue;
            };
            watched = watched.max(last.len());
            let first = boxes(&shown[0]);
            resized += usize::from(first != last);
            // O primeiro é o que estava na tela antes da letra.
            for (n, frame) in shown.iter().enumerate().skip(1) {
                frames += 1;
                let now = boxes(frame);
                let off: Vec<String> = last
                    .iter()
                    .filter_map(|(key, end)| {
                        let at = now.get(key)?;
                        differs(at, end)
                            .then(|| format!("{key} {} em vez de {}", fmt_box(at), fmt_box(end)))
                    })
                    .collect();
                if !off.is_empty() {
                    problems.push(format!(
                        "letra {} (`{c}`), quadro {n} de {}: {}",
                        ix + 1,
                        shown.len() - 1,
                        off.into_iter().take(3).collect::<Vec<_>>().join("; ")
                    ));
                }
            }
        }
        if watched == 0 {
            return Err(format!(
                "FALHOU type-steady: nenhuma parte {} à vista",
                kinds.join(",")
            ));
        }
        say_out!(
            "script: type-steady: {} letras, {frames} quadros, {resized} letras mudaram o tamanho, {} quadros fora do lugar",
            text.chars().count(),
            problems.len()
        );
        let shown = if trace { problems.len() } else { 6 };
        for problem in problems.iter().take(shown) {
            say_err!("script: FALHOU type-steady: {problem}");
        }
        Ok(())
    }

    /// `roll-steady` (ver o começo do módulo).
    async fn roll_steady(
        &mut self,
        cx: &mut AsyncWindowContext,
        selector: &str,
        notches: f32,
        times: u32,
        every: u64,
    ) -> Result<(), String> {
        let part = self.part(cx, selector).await?;
        self.exercised(&part);
        let area = crate::probe::visible(&part);
        let (x, y) = center(&area);
        self.pointer = point(x, y);
        dispatch(cx, mouse_move(self.pointer, self.pressed));
        next_frame(cx).await;
        crate::probe::record_frames();
        for _ in 0..times {
            dispatch(cx, notch(point(x, y), notches));
            let start = crate::clock::instant();
            while crate::clock::since(start) < Duration::from_millis(every) {
                wait(cx, 4).await;
            }
        }
        // Até a rolagem suave acabar.
        for _ in 0..150 {
            wait(cx, 4).await;
        }
        next_frame(cx).await;
        let shown = crate::probe::take_frames();
        let trace = var("GATE_TRACE_FRAMES").is_some();
        let direction = notches.signum();
        let (mut moved, mut total, mut problems) = (0, 0f32, Vec::new());
        for (n, pair) in shown.windows(2).enumerate() {
            let (before, now) = (&pair[0], &pair[1]);
            let mut shifts: Vec<(&str, f32)> = Vec::new();
            for (key, a) in before
                .parts
                .iter()
                .filter(|(_, p)| ROLLING_KINDS.contains(&p.kind))
            {
                let seen = |frame: &crate::probe::Frame| {
                    frame
                        .clips
                        .get(key)
                        .is_some_and(|c| f32::from(c.size.height) > 0.5)
                };
                if !seen(before) {
                    continue;
                }
                let Some(b) = now.parts.get(key) else {
                    // Sumiu: só pode quem estava encostado numa borda da área.
                    let (top, bottom) = (f32::from(a.bounds.top()), f32::from(a.bounds.bottom()));
                    if top > f32::from(area.top()) + 200.
                        && bottom < f32::from(area.bottom()) - 200.
                    {
                        problems.push(format!("quadro {n}: {key} sumiu do meio da tela"));
                    }
                    continue;
                };
                let (da, db) = (corners(&a.bounds), corners(&b.bounds));
                if (da[2] - db[2]).abs() > 0.5 || (da[3] - db[3]).abs() > 0.5 {
                    problems.push(format!(
                        "quadro {n}: {key} mudou de tamanho, {} para {}",
                        fmt_box(&da),
                        fmt_box(&db)
                    ));
                }
                shifts.push((key, db[1] - da[1]));
            }
            let Some(&(_, common)) = shifts.get(shifts.len() / 2) else {
                continue;
            };
            let mut sorted: Vec<f32> = shifts.iter().map(|s| s.1).collect();
            sorted.sort_by(f32::total_cmp);
            let common = sorted.get(sorted.len() / 2).copied().unwrap_or(common);
            let apart: Vec<String> = shifts
                .iter()
                .filter(|(_, d)| (d - common).abs() > 0.5)
                .map(|(key, d)| format!("{key} andou {d:.1} px"))
                .collect();
            if !apart.is_empty() {
                problems.push(format!(
                    "quadro {n}: a conversa andou {common:.1} px, mas {}",
                    apart.into_iter().take(4).collect::<Vec<_>>().join("; ")
                ));
            }
            if common * direction < -0.5 {
                problems.push(format!(
                    "quadro {n}: voltou {:.1} px contra o giro",
                    common.abs()
                ));
            }
            if trace {
                say_out!(
                    "script: quadro {n}: {common:.2} px, {} partes",
                    shifts.len()
                );
            }
            moved += usize::from(common.abs() > 0.01);
            total += common;
        }
        // Um entalhe são 3 linhas, 100 px (`notch`).
        let asked = notches * times as f32 * 100.;
        if (total - asked).abs() > 1. {
            problems.push(format!(
                "a conversa andou {total:.1} px, e a roda pediu {asked:.0}"
            ));
        }
        say_out!(
            "script: roll-steady {}: {total:.0} px em {moved} de {} quadros, {} problemas",
            part.key,
            shown.len().saturating_sub(1),
            problems.len()
        );
        let limit = if trace { problems.len() } else { 6 };
        for problem in problems.iter().take(limit) {
            say_err!("script: FALHOU roll-steady: {problem}");
        }
        Ok(())
    }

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
                    say_out!(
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
        say_out!(
            "script: fling {key}: andou {moved:.0} px em {times} giros de {dy} px, maior passo {biggest:.0} px, maior recuo {against:.0} px"
        );
        if against > 2. || biggest > dy.abs() * 4. || moved < dy.abs() {
            say_err!(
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
        let start = crate::clock::instant();
        let mut samples: Vec<f32> = Vec::new();
        let mut times: Vec<Instant> = Vec::new();
        let mut key: Option<String> = None;
        let mut moved_at: Option<Instant> = None;
        while crate::clock::since(start) < Duration::from_millis(ms) {
            if moved_at.is_some_and(|at| crate::clock::since(at) > Duration::from_millis(150)) {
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
                    moved_at = Some(crate::clock::instant());
                }
                samples.push(value);
                times.push(crate::clock::instant());
            }
        }
        let Some(key) = key else {
            say_err!("script: FALHOU glide `{selector}` não desenhada");
            return Ok(());
        };
        if samples.len() < 2 {
            say_err!("script: FALHOU glide {key}: não se moveu");
            return Ok(());
        }
        let steps: Vec<f32> = samples.windows(2).map(|w| w[1] - w[0]).collect();
        let total: f32 = steps.iter().map(|s| s.abs()).sum();
        let frames = animated_tail(&steps);
        let biggest = steps.iter().map(|s| s.abs()).fold(0., f32::max);
        say_out!(
            "script: glide {key}: {} quadros com movimento, {total:.0} px, maior passo {biggest:.0} px, trecho animado final {frames} quadros",
            steps.len()
        );
        if frames < 3 {
            say_err!(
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
        say_out!("script: glide {key}: trecho animado de {lasted} ms");
        if lasted < min_ms {
            say_err!(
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
        let deadline = crate::clock::instant() + Duration::from_millis(max + 2000);
        let mut key: Option<String> = None;
        let mut on_since: Option<Instant> = None;
        let mut lasted = None;
        while crate::clock::instant() < deadline {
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
                (true, None) => on_since = Some(crate::clock::instant()),
                (false, Some(since)) => {
                    lasted = Some(crate::clock::since(since).as_millis() as u64);
                    break;
                }
                _ => {}
            }
        }
        let what = key.unwrap_or_else(|| selector.to_string());
        match (on_since, lasted) {
            (None, _) => say_err!("script: FALHOU dwell {what}: nunca ficou no estado"),
            (Some(_), None) => {
                say_err!("script: FALHOU dwell {what}: não saiu do estado em {max} ms")
            }
            (Some(_), Some(ms)) => {
                say_out!("script: dwell {what}: {ms} ms");
                if ms < min {
                    say_err!(
                        "script: FALHOU dwell {what}: durou {ms} ms (mínimo {min} ms para a pessoa ver)"
                    );
                } else if ms > max {
                    say_err!("script: FALHOU dwell {what}: durou {ms} ms (máximo {max} ms)");
                }
            }
        }
        Ok(())
    }

    async fn shot(&mut self, cx: &mut AsyncWindowContext, name: &str) -> Result<(), String> {
        if self.input.is_some() && has_var("COSS_DOCS_ELAPSED") {
            capture_frame(cx).await?;
        } else {
            wait(cx, 400).await;
        }
        let capture = |cx: &mut AsyncWindowContext, path: &Path, capture: &Capture| {
            cx.update(|window, _| capture(window, path))
                .map_err(|e| format!("captura: {e}"))?
        };
        if self.input.is_some() {
            for line in bounds_text().lines() {
                say(&format!("bounds {line}"));
            }
            if let Some(id) = var("COSS_DOCS_REGION") {
                let grab = self
                    .config
                    .grab
                    .as_ref()
                    .ok_or("captura RGBA indisponível")?;
                let bounds = bounds_of(&id).ok_or_else(|| format!("sem caixa: {id}"))?;
                let padding = var("COSS_DOCS_PADDING")
                    .and_then(|p| p.parse::<u16>().ok())
                    .ok_or("margem RGBA inválida")?;
                let frame = cx
                    .update(|window, _| grab(window))
                    .map_err(|e| e.to_string())??;
                send_pixels(name, frame, bounds, padding)?;
            } else if let (Some(dir), Some(cap)) = (&self.config.shot_dir, &self.config.capture) {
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

    /// `scene`/`sample`: a cena desenhada no exemplo `id`, em números, numa
    /// linha `scene {json}` por amostra (`tools/parity/numbers.mjs` compara
    /// com os números do site do coss). Sem `times`, o quadro de agora; com,
    /// o quadro de cada instante depois do último gesto, desenhado
    /// exatamente nele pelo laço sem janela. Só no laço sem janela.
    #[cfg(feature = "headless")]
    async fn scene(
        &mut self,
        cx: &mut AsyncWindowContext,
        id: &str,
        name: &str,
        times: &[f32],
    ) -> Result<(), String> {
        let zero = LAST_INPUT.with(std::cell::Cell::get);
        let mut frames = Vec::new();
        if times.is_empty() {
            refresh(cx).await;
            let frame = cx
                .update(|window, _| crate::painted::capture(window))
                .ok()
                .flatten()
                .ok_or("scene: sem a cena desenhada (só no laço sem janela)")?;
            frames.push((name.to_string(), frame, None));
        } else {
            let zero = zero.ok_or("sample: nenhum gesto antes")?;
            for t in times {
                crate::painted::schedule(
                    zero + Duration::from_secs_f32(t.max(0.) / 1000.),
                    format!("{name}@{t}"),
                );
            }
            for t in times {
                let label = format!("{name}@{t}");
                let mut got = None;
                for _ in 0..5000 {
                    if let Some(frame) = crate::painted::sample(&label) {
                        got = Some(frame);
                        break;
                    }
                    wait(cx, 4).await;
                }
                let frame = got.ok_or_else(|| format!("sample: {label} não foi desenhada"))?;
                frames.push((label, frame, Some(*t)));
            }
        }
        // `janela`: a tela inteira (as telas de um app, sem exemplo medido).
        let region = if id == "janela" {
            let size = cx
                .update(|window, _| window.viewport_size())
                .map_err(|_| "scene: sem janela")?;
            Bounds::new(gpui::point(px(0.), px(0.)), size)
        } else {
            bounds_of(id).ok_or_else(|| format!("scene: o exemplo `{id}` não foi desenhado"))?
        };
        let fonts = cx
            .update(|_, cx| {
                let mut fonts = std::collections::HashMap::new();
                // Os pesos da família do tema: uma instância resolvida por
                // queda (`Fallback`) não volta por `get_font_for_id`.
                for weight in (1..=9).map(|w| w as f32 * 100.) {
                    let mut font = crate::kit::font(crate::FONT_SANS);
                    font.weight = crate::kit::FontWeight(weight);
                    font.variations = crate::font_variations();
                    let id = cx.text_system().resolve_font(&font);
                    fonts
                        .entry(id)
                        .or_insert_with(|| format!("{}/{weight}", crate::FONT_SANS));
                }
                for (_, frame, _) in &frames {
                    for prim in &frame.prims {
                        if let crate::painted::Prim::Sprite {
                            kind: crate::painted::SpriteKind::Glyph { font, .. },
                            ..
                        } = prim
                            && let Some(f) = cx.text_system().get_font_for_id(*font)
                        {
                            fonts.insert(*font, format!("{}/{}", f.family, f.weight.0));
                        }
                    }
                }
                fonts
            })
            .unwrap_or_default();
        for (label, frame, requested) in frames {
            let observed = match (zero, frame.at) {
                (Some(zero), Some(at)) => at.saturating_duration_since(zero).as_secs_f32() * 1000.,
                _ => 0.,
            };
            let json = crate::painted::to_json(
                &frame,
                region,
                bounds_of(&format!("{id}#preview")),
                &fonts,
                &label,
                requested,
                observed,
            );
            say_out!("scene {json}");
        }
        Ok(())
    }

    #[cfg(not(feature = "headless"))]
    async fn scene(
        &mut self,
        _cx: &mut AsyncWindowContext,
        _id: &str,
        _name: &str,
        _times: &[f32],
    ) -> Result<(), String> {
        Err("scene: só no laço sem janela (recurso `headless`)".into())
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
        let batch = self.input.is_some() && has_var("COSS_DOCS_ELAPSED");
        if batch {
            BLANK_DRAWN.with(|d| d.set(false));
            cx.update(|window, _| window.refresh())
                .map_err(|e| e.to_string())?;
            for _ in 0..500 {
                wait(cx, 4).await;
                if BLANK_DRAWN.with(|d| d.get()) {
                    break;
                }
            }
            if !BLANK_DRAWN.with(|d| d.get()) {
                return Err("reset: segundo quadro vazio ausente".into());
            }
        } else {
            wait(cx, 34).await;
        }
        BOUNDS.with(|map| map.borrow_mut().clear());
        let wanted = reveal.clone();
        cx.update(move |window, cx| {
            let view = build(wanted, window, cx);
            window.replace_root(cx, |window, cx| Root::new(view, window, cx));
        })
        .map_err(|e| format!("reset: {e}"))?;
        if batch && let Some(id) = &reveal {
            let mut last = None;
            let mut same = 0;
            for _ in 0..90 {
                capture_frame(cx).await?;
                let now = bounds_of(id);
                if now.is_some() && now == last {
                    same += 1;
                    if same == 3 {
                        dispatch(cx, mouse_move(PARKED, None));
                        return capture_frame(cx).await;
                    }
                } else {
                    same = 0;
                }
                last = now;
            }
            return Err(format!("reset: caixa instável ou ausente: {id}"));
        }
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
    mouse_down_with(at, MouseButton::Left, 1)
}

fn mouse_up(at: Point<f32>) -> PlatformInput {
    mouse_up_with(at, MouseButton::Left, 1)
}

fn mouse_down_with(at: Point<f32>, button: MouseButton, click_count: usize) -> PlatformInput {
    PlatformInput::MouseDown(MouseDownEvent {
        button,
        position: pos(at),
        modifiers: Modifiers::default(),
        click_count,
        first_mouse: false,
    })
}

fn mouse_up_with(at: Point<f32>, button: MouseButton, click_count: usize) -> PlatformInput {
    PlatformInput::MouseUp(MouseUpEvent {
        button,
        position: pos(at),
        modifiers: Modifiers::default(),
        click_count,
    })
}

thread_local! {
    /// O instante do último gesto (o zero das amostras de `sample`).
    static LAST_INPUT: std::cell::Cell<Option<std::time::Instant>> = const { std::cell::Cell::new(None) };
}

fn dispatch(cx: &mut AsyncWindowContext, input: PlatformInput) {
    LAST_INPUT.with(|at| at.set(Some(crate::clock::instant())));
    cx.update(|window, cx| {
        window.dispatch_event(input, cx);
    })
    .ok();
}

// A janela de paridade usa escala 2. Só o trecho com margem atravessa o
// pipe. A origem física permite refazer exatamente o recorte do comparador.
fn send_pixels(
    name: &str,
    (width, height, rgba): (u32, u32, Vec<u8>),
    bounds: Bounds<Pixels>,
    padding: u16,
) -> Result<(), String> {
    use std::io::Write as _;
    let axis = |origin: Pixels, size: Pixels, limit: u32| {
        let (a, b, pad) = (f32::from(origin), f32::from(size), f32::from(padding));
        let lo = ((a - pad) * 2.).floor() as u32;
        let hi = ((a + b + pad) * 2.).ceil() as u32;
        (lo.min(limit), hi.min(limit))
    };
    let (x, right) = axis(bounds.origin.x, bounds.size.width, width);
    let (y, bottom) = axis(bounds.origin.y, bounds.size.height, height);
    if right <= x || bottom <= y || rgba.len() != width as usize * height as usize * 4 {
        return Err("recorte RGBA inválido".into());
    }
    let mut out = std::io::BufWriter::with_capacity(128 * 1024, std::io::stdout().lock());
    writeln!(
        out,
        "rgba {width} {height} {x} {y} {} {} {name}",
        right - x,
        bottom - y
    )
    .map_err(|e| e.to_string())?;
    for row in y..bottom {
        let offset = row as usize * width as usize;
        out.write_all(&rgba[(offset + x as usize) * 4..(offset + right as usize) * 4])
            .map_err(|e| e.to_string())?;
    }
    out.flush().map_err(|e| e.to_string())
}

async fn capture_frame(cx: &mut AsyncWindowContext) -> Result<(), String> {
    let before = crate::probe::frame();
    next_frame(cx).await;
    if crate::probe::frame() == before {
        return Err("captura: a janela não desenhou o quadro solicitado".into());
    }
    Ok(())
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
