//! `COSS_DOCS_BENCH_WHEEL=1`: mede a [`RadialMenu`] e o menu do título da
//! [`SortableList`], quadro a quadro (`tools/parity/sort-bench.ps1 -Wheel`
//! prepara tudo; a janela nunca aparece).
//!
//! O que importa aqui é o tempo ser constante: além do comum, sai o pior
//! quadro e quantos passaram de 1 ms (1000 FPS) e de 2 ms (500 FPS). "Janela
//! vazia" é o custo do próprio GPUI, dentro de todas as outras linhas.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use coss_gpui::ActiveTheme as _;
use coss_gpui::kit::{
    AnyElement, App, AppContext as _, Context, Entity, InteractiveElement as _, IntoElement,
    MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement as _, Pixels,
    PlatformInput, Point, Render, Styled as _, Window, WindowOptions, div, point,
    prelude::FluentBuilder as _, px,
};
use coss_gpui::{
    IconName, MenuItem, RadialMenu, RadialMenuItem, RadialMenuStyle, SortableGroup, SortableList,
    SortableListState,
};

pub fn on() -> bool {
    std::env::var_os("COSS_DOCS_BENCH_WHEEL").is_some()
}

#[derive(Clone, Copy, PartialEq)]
enum Shown {
    Nothing,
    /// Doze ícones: um disco, em fatias, ou em fatias de vidro.
    Wheel(Kind),
    /// Mil grupos, com ou sem o menu do título.
    Groups(bool),
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Disc,
    Slices,
    Glass,
}

struct Bench {
    shown: Shown,
    groups: Entity<SortableListState>,
}

const ICONS: [IconName; 12] = [
    IconName::Search,
    IconName::Pencil,
    IconName::Copy,
    IconName::Share2,
    IconName::Download,
    IconName::Archive,
    IconName::Link,
    IconName::Play,
    IconName::Mic,
    IconName::Film,
    IconName::Music,
    IconName::Settings,
];
const NAMES: [&str; 12] = [
    "Search", "Edit", "Copy", "Share", "Download", "Archive", "Link", "Play", "Record", "Film",
    "Music", "Settings",
];

/// O meio da roda: o gatilho cobre um tabuleiro, como no uso de verdade.
const CENTER: (f32, f32) = (360., 400.);

fn wheel(kind: Kind) -> AnyElement {
    // O que o vidro desfoca: um tabuleiro.
    let board = div().id("board").children((0..8).map(|row| {
        div().flex().children((0..8).map(move |col| {
            div()
                .size(px(80.))
                .bg(coss_gpui::kit::rgb(if (row + col) % 2 == 0 {
                    0xeeeeee
                } else {
                    0x557755
                }))
        }))
    }));
    let menu = RadialMenu::new("wheel", board)
        .show_labels(false)
        .separated(kind != Kind::Disc)
        .translucent(kind == Kind::Glass)
        .center_on(|_, _| point(px(CENTER.0), px(CENTER.1)))
        .style(RadialMenuStyle {
            start_angle: 15.,
            ..Default::default()
        })
        .on_remove(|_, _| {})
        .items(
            NAMES
                .into_iter()
                .zip(ICONS)
                .map(|(name, icon)| RadialMenuItem::new(name).icon(icon)),
        );
    div()
        .absolute()
        .left(px(40.))
        .top(px(80.))
        .child(menu)
        .into_any_element()
}

impl Render for Bench {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        RENDERS.fetch_add(1, Ordering::Relaxed);
        let root = div()
            .size_full()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .font_family(coss_gpui::FONT_SANS);
        match self.shown {
            Shown::Nothing => root,
            Shown::Wheel(kind) => root.child(wheel(kind)),
            Shown::Groups(menu) => root.child(
                SortableList::new("groups", &self.groups, |row, _, _| {
                    div().h(px(30.)).child(row.handle())
                })
                .when(menu, |list| {
                    list.group_menu(|_, menu| {
                        menu.item(MenuItem::new("Import").icon(IconName::FolderInput))
                            .item(MenuItem::new("Export").icon(IconName::FileDown))
                    })
                }),
            ),
        }
    }
}

pub fn open(options: WindowOptions, title: Option<String>, cx: &mut App) {
    let window = coss_gpui::kit::open_window(options, cx, |_, cx| {
        let groups = cx.new(|_| {
            SortableListState::new((0..1000u64).map(|group| {
                SortableGroup::new(group, format!("Group {group}"))
                    .items((0..3u64).map(|item| 10_000 + group * 10 + item))
                    .collapsed(group % 2 == 0)
            }))
        });
        cx.new(|_| Bench {
            shown: Shown::Nothing,
            groups,
        })
    });
    cx.spawn(async move |cx| {
        let (window, bench) = window.await.expect("não foi possível abrir a janela");
        if let Some(title) = &title {
            crate::offscreen::park(title, 720., 900.);
        }
        let wait = Duration::from_millis(500);
        cx.background_executor().timer(wait).await;
        window
            .update(cx, |_, window, cx| {
                window.defer(cx, move |window, cx| {
                    let text = run(&bench, window, cx);
                    live(bench, text, 0, window, cx);
                });
            })
            .ok();
    })
    .detach();
}

/// O comum, os piores e quantos passaram da conta, em ms.
fn stats(name: &str, times: &[f64]) -> String {
    let mut sorted = times.to_vec();
    sorted.sort_by(f64::total_cmp);
    let at = |p: f64| sorted[((sorted.len() - 1) as f64 * p) as usize];
    let over = |limit: f64| times.iter().filter(|time| **time > limit).count();
    format!(
        "{name}: comum {:.3}, p99 {:.3}, p99,9 {:.3}, pior {:.3}; acima de 1 ms: {}, de 2 ms: {} (em {})\n",
        at(0.5),
        at(0.99),
        at(0.999),
        at(1.),
        over(1.),
        over(2.),
        times.len()
    )
}

fn draw(window: &mut Window, cx: &mut App) {
    window.draw(cx).clear(cx);
}

/// O gesto e o quadro que ele provoca, em ms.
fn timed(event: Option<PlatformInput>, window: &mut Window, cx: &mut App) -> f64 {
    let start = Instant::now();
    if let Some(event) = event {
        window.dispatch_event(event, cx);
    }
    draw(window, cx);
    start.elapsed().as_secs_f64() * 1000.
}

fn at(x: f32, y: f32) -> Point<Pixels> {
    point(px(x), px(y))
}

fn moved(position: Point<Pixels>) -> PlatformInput {
    PlatformInput::MouseMove(MouseMoveEvent {
        position,
        ..Default::default()
    })
}

fn down(position: Point<Pixels>) -> PlatformInput {
    PlatformInput::MouseDown(MouseDownEvent {
        position,
        button: MouseButton::Left,
        click_count: 1,
        ..Default::default()
    })
}

fn up(position: Point<Pixels>) -> PlatformInput {
    PlatformInput::MouseUp(MouseUpEvent {
        position,
        button: MouseButton::Left,
        click_count: 1,
        ..Default::default()
    })
}

/// Em volta da roda, por todas as opções, a `i` passos.
fn around(i: usize) -> Point<Pixels> {
    let (sin, cos) = (i as f32 * 0.03).sin_cos();
    at(CENTER.0 + sin * 90., CENTER.1 - cos * 90.)
}

/// Desenha por `time`, com o relógio de verdade: as animações andam.
fn rest(time: u64, window: &mut Window, cx: &mut App) -> Vec<f64> {
    let start = Instant::now();
    let mut times = Vec::new();
    while start.elapsed() < Duration::from_millis(time) {
        times.push(timed(None, window, cx));
    }
    times
}

fn click(position: Point<Pixels>, window: &mut Window, cx: &mut App) -> [f64; 3] {
    [moved(position), down(position), up(position)].map(|event| timed(Some(event), window, cx))
}

fn show(bench: &Entity<Bench>, shown: Shown, cx: &mut App) {
    bench.update(cx, |bench, cx| {
        bench.shown = shown;
        cx.notify();
    })
}

const KINDS: [(&str, Kind); 3] = [
    ("um disco", Kind::Disc),
    ("fatias", Kind::Slices),
    ("vidro", Kind::Glass),
];

fn run(bench: &Entity<Bench>, window: &mut Window, cx: &mut App) -> String {
    let mut text = format!(
        "janela de {:?} a {}x; tempos em ms por quadro\n",
        window.viewport_size(),
        window.scale_factor()
    );
    let sweep = |window: &mut Window, cx: &mut App| -> Vec<f64> {
        (0..4000)
            .map(|i| timed(Some(moved(around(i))), window, cx))
            .collect()
    };
    rest(300, window, cx);
    text += &stats("janela vazia", &sweep(window, cx));
    for (name, kind) in KINDS {
        show(bench, Shown::Wheel(kind), cx);
        rest(300, window, cx);
        text += &stats(&format!("{name}, fechada"), &sweep(window, cx));
        let center = at(CENTER.0, CENTER.1);
        // Abre e fecha 40 vezes: o primeiro quadro e os da entrada.
        let (mut gestures, mut entering) = (Vec::new(), Vec::new());
        for i in 0..40 {
            let times = click(center, window, cx);
            // A primeira vez carrega ícones e letras.
            if i == 0 {
                text += &format!("{name}, a primeira abertura do app: {:.3}\n", times[1]);
            } else {
                gestures.extend(times);
            }
            entering.extend(rest(170, window, cx));
            gestures.extend(click(around(i * 9), window, cx));
        }
        text += &stats(&format!("{name}, cliques de abrir e escolher"), &gestures);
        text += &stats(&format!("{name}, entrando"), &entering);
        click(center, window, cx);
        rest(300, window, cx);
        text += &stats(&format!("{name}, ponteiro passando"), &sweep(window, cx));
        // O pior caso: o app em volta muda a cada quadro.
        let busy: Vec<f64> = (0..4000)
            .map(|i| {
                let start = Instant::now();
                show(bench, Shown::Wheel(kind), cx);
                timed(Some(moved(around(i))), window, cx);
                start.elapsed().as_secs_f64() * 1000.
            })
            .collect();
        text += &stats(&format!("{name}, com o app mudando junto"), &busy);
        click(around(0), window, cx);
    }
    for (name, menu) in [("sem", false), ("com", true)] {
        show(bench, Shown::Groups(menu), cx);
        rest(300, window, cx);
        let list = bench.read(cx).groups.read(cx).list_state().clone();
        let times: Vec<f64> = (0..3000)
            .map(|_| {
                let start = Instant::now();
                list.scroll_by(px(20.));
                show(bench, Shown::Groups(menu), cx);
                draw(window, cx);
                start.elapsed().as_secs_f64() * 1000.
            })
            .collect();
        text += &stats(&format!("mil grupos rolando, {name} o menu"), &times);
        list.scroll_to(Default::default());
    }
    text
}

/// Quantas vezes a janela foi montada.
static RENDERS: AtomicUsize = AtomicUsize::new(0);

/// Quadros de cada medida ao vivo.
const LIVE: usize = 600;

/// No ritmo do monitor, com a placa de vídeo: a cada quadro o ponteiro anda na
/// roda aberta. O que passa de uma vez e meia o comum é um engasgo.
fn live(bench: Entity<Bench>, text: String, step: usize, window: &mut Window, cx: &mut App) {
    let shown = match step {
        0 => Some(("janela vazia", Shown::Nothing)),
        _ => KINDS
            .get(step - 1)
            .map(|(name, kind)| (*name, Shown::Wheel(*kind))),
    };
    let Some((name, shown)) = shown else {
        // Aberta e sem ninguém mexer, a roda não deve pedir quadro nenhum.
        show(&bench, Shown::Wheel(Kind::Glass), cx);
        draw(window, cx);
        click(at(CENTER.0, CENTER.1), window, cx);
        rest(400, window, cx);
        window
            .spawn(cx, async move |cx| {
                let wait = Duration::from_millis(500);
                cx.background_executor().timer(wait).await;
                let before = RENDERS.load(Ordering::Relaxed);
                cx.background_executor().timer(2 * wait).await;
                let idle = RENDERS.load(Ordering::Relaxed) - before;
                let text = text + &format!("roda aberta e parada: {idle} quadro(s) em 1 s\n");
                if let Some(path) = std::env::var_os("COSS_DOCS_BENCH_OUT") {
                    std::fs::write(path, text).ok();
                }
                cx.update(|_, cx| cx.quit()).ok();
            })
            .detach();
        return;
    };
    show(&bench, shown, cx);
    draw(window, cx);
    draw(window, cx);
    click(at(CENTER.0, CENTER.1), window, cx);
    let done: Done = Box::new(move |times, asked, window, cx| {
        let gaps: Vec<f64> = times
            .windows(2)
            .skip(60)
            .map(|pair| (pair[1] - pair[0]).as_secs_f64() * 1000.)
            .collect();
        let mut sorted = gaps.clone();
        sorted.sort_by(f64::total_cmp);
        let at = |p: f64| sorted[((sorted.len() - 1) as f64 * p) as usize];
        let late = gaps.iter().filter(|gap| **gap > 1.5 * at(0.5)).count();
        let work = asked.iter().copied().fold(0., f64::max);
        let line = format!(
            "ao vivo, {name}: um quadro a cada {:.2} ms ({:.0} Hz), p99 {:.2}, pior {:.2}; {late} engasgo(s) em {}; o gesto mais lento {work:.3}\n",
            at(0.5),
            1000. / at(0.5),
            at(0.99),
            at(1.),
            gaps.len(),
        );
        click(around(0), window, cx);
        live(bench, text + &line, step + 1, window, cx);
    });
    tick(Vec::with_capacity(LIVE), Vec::new(), done, window);
}

type Done = Box<dyn FnOnce(Vec<Instant>, Vec<f64>, &mut Window, &mut App)>;

fn tick(mut times: Vec<Instant>, mut work: Vec<f64>, done: Done, window: &mut Window) {
    window.on_next_frame(move |window, cx| {
        times.push(Instant::now());
        if times.len() == LIVE {
            return window.defer(cx, move |window, cx| done(times, work, window, cx));
        }
        let to = around(times.len());
        window.defer(cx, move |window, cx| {
            let start = Instant::now();
            window.dispatch_event(moved(to), cx);
            work.push(start.elapsed().as_secs_f64() * 1000.);
            // Sem isto, um quadro em que nada muda não sai, e o intervalo mentiria.
            window.refresh();
            tick(times, work, done, window);
        });
    });
}
