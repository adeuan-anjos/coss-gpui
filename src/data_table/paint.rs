//! As linhas e os títulos da [`DataTable`](super::DataTable), pintados direto na
//! janela — **Não existe no coss ui** (extensão do coss-gpui).

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::hash::{Hash as _, Hasher as _};
use std::ops::Range;
use std::rc::Rc;

use super::columns::{Place, TableColumn, place};
use super::header::visible_titles;
use super::{
    DataTableState, Handlers, Options, RowCells, RowSource, Select, Shared, activate, check,
    end_resize, open_row, select,
};
use crate::checkbox::{CheckState, CheckboxMark, SIZE as CHECK_SIZE};
use crate::kit::{
    AnyElement, App, AvailableSpace, Bounds, ContentMask, CursorStyle, DispatchPhase, Element,
    ElementId, Entity, FontWeight, GlobalElementId, Hitbox, HitboxBehavior, Hsla,
    InspectorElementId, LayoutId, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
    Pixels, Point, Role, ScrollEvent, ShapedLine, SharedString, Style, TextAlign, TextStyle,
    Window, accesskit, point, px, relative, size,
};
use crate::scroll_area::{FADE_SIZE, GUTTER, paint_fade};
use crate::table::{
    CELL_PADDING, HEAD_HEIGHT, RowLook, TEXT_SIZE, paint_column_line, paint_divider, paint_row,
};
use crate::theme::{ActiveTheme, with_alpha};

/// A coluna das caixas: `p-2.5` à esquerda e nada à direita, como no coss.
const CHECK_COLUMN: f32 = CELL_PADDING + CHECK_SIZE;

/// O que as linhas deixam livre para a barra: o espaço dela no coss e, do lado
/// de dentro, a mesma folga de 4 px (`m-1`) que ela tem até a borda. Lá o
/// conteúdo traz o próprio respiro; aqui uma coluna pode ser cortada no limite.
const BAR_ROOM: f32 = GUTTER + 4.;

/// Se a coluna aparece numa área de `width` px rolada `left` px.
pub(super) fn shown(place: &Place, left: f32, width: f32) -> bool {
    place.right() > left && place.left < left + width
}

/// O que muda o texto composto de todas as colunas.
#[derive(Clone, PartialEq)]
struct Look {
    columns: Rc<Vec<TableColumn>>,
    text: TextStyle,
    muted: Hsla,
    version: u64,
}

/// O texto de uma célula, composto para uma largura de coluna. Guarda a posição
/// dentro da coluna: mudar a coluna de lugar não refaz nada.
struct ReadyCell {
    width: f32,
    x: f32,
    line: ShapedLine,
}

/// Uma linha à vista. As células são compostas quando a coluna delas aparece.
struct ReadyRow {
    ix: usize,
    texts: Vec<SharedString>,
    cells: Vec<Option<ReadyCell>>,
}

#[derive(Default)]
pub(super) struct Cache {
    look: Option<Look>,
    /// Em ordem, sem buracos: exatamente as linhas à vista.
    rows: VecDeque<ReadyRow>,
    titles: Vec<Option<ReadyCell>>,
    buffer: RowCells,
}

/// O que o leitor de tela recebe neste quadro.
#[derive(Default)]
pub(super) struct Nodes {
    pub nodes: Vec<(accesskit::NodeId, accesskit::Node)>,
    pub active: Option<accesskit::NodeId>,
}

/// O texto na coluna, cortado com reticências se não couber.
fn compose(
    text: &SharedString,
    column: &TableColumn,
    width: f32,
    look: &Look,
    header: bool,
    window: &Window,
) -> ReadyCell {
    let mut style = look.text.clone();
    if column.muted || header {
        style.color = look.muted;
    }
    if !header {
        style.color = with_alpha(style.color, column.opacity);
        if let Some(font) = &column.font {
            style.font_family = font.clone();
        }
    }
    if column.medium || header {
        style.font_weight = FontWeight::MEDIUM;
    }
    let shape = |text: SharedString| {
        let run = style.to_run(text.len());
        window
            .text_system()
            .shape_line(text, px(TEXT_SIZE), &[run], None)
    };
    // Uma célula é uma linha só.
    let text = if text.contains(['\n', '\r']) {
        SharedString::from(text.replace(['\n', '\r'], " "))
    } else {
        text.clone()
    };
    let room = px((width - CELL_PADDING * 2.).max(0.));
    // Nenhuma letra tem menos de 1 px: o que passa disso não cabe, e um texto
    // enorme não custa mais que uma coluna cheia.
    let text = match text
        .char_indices()
        .nth((f32::from(room) as usize).saturating_add(1))
    {
        Some((end, _)) => SharedString::from(text[..end].to_owned()),
        None => text,
    };
    let mut line = shape(text.clone());
    if line.width() > room {
        let dots = shape(SharedString::new_static("…"));
        line = if dots.width() > room {
            shape(SharedString::default())
        } else {
            let end = line.index_for_x(room - dots.width()).unwrap_or(text.len());
            shape(SharedString::from(format!("{}…", text[..end].trim_end())))
        };
    }
    let x = if column.right {
        width - CELL_PADDING - f32::from(line.width())
    } else {
        CELL_PADDING
    };
    ReadyCell { width, x, line }
}

/// Compõe `cell` se ela não está pronta para esta largura.
fn ready(
    cell: &mut Option<ReadyCell>,
    text: &SharedString,
    column: &TableColumn,
    width: f32,
    look: &Look,
    header: bool,
    window: &Window,
) {
    if text.is_empty() || cell.as_ref().is_some_and(|cell| cell.width == width) {
        return;
    }
    *cell = Some(compose(text, column, width, look, header, window));
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Part {
    Header,
    Rows,
}

/// O cabeçalho ou as linhas.
pub(super) struct Painter {
    pub id: ElementId,
    pub state: Entity<DataTableState>,
    pub columns: Rc<Vec<TableColumn>>,
    pub source: RowSource,
    pub height: f32,
    pub options: Options,
    pub surface: Option<Hsla>,
    pub part: Part,
    pub shared: Rc<Shared>,
    pub handlers: Handlers,
}

/// O que as linhas guardam entre os quadros.
#[derive(Clone, Default)]
struct Pointer {
    hovered: Rc<Cell<Option<usize>>>,
    /// A linha cuja caixa está apertada.
    pressed: Rc<Cell<Option<usize>>>,
    /// As linhas do último aviso.
    visible: Rc<Cell<(usize, usize)>>,
}

/// As linhas à vista e onde elas estão na janela.
struct Rows {
    /// A área delas, sem o lugar das barras.
    area: Bounds<Pixels>,
    hitbox: Hitbox,
    pointer: Pointer,
    /// A primeira e onde ela começa.
    first: usize,
    top: Pixels,
    len: usize,
}

pub(super) struct Frame {
    places: Vec<Place>,
    /// Quanto as colunas rolaram.
    left: f32,
    cache: Rc<RefCell<Cache>>,
    /// Os elementos do cabeçalho, se há algum.
    header: Option<AnyElement>,
    rows: Option<Rows>,
}

/// A linha na altura `y` da janela. `first` começa em `top`.
fn row_at(
    area: Bounds<Pixels>,
    (first, top): (usize, Pixels),
    height: f32,
    len: usize,
    y: Pixels,
) -> Option<usize> {
    if y < area.top() || y >= area.bottom() {
        return None;
    }
    let ix = first.saturating_add((f32::from(y - top) / height).max(0.) as usize);
    (ix < len).then_some(ix)
}

impl Painter {
    /// Deixa prontas exatamente as linhas `rows`.
    fn fill(&self, cache: &mut Cache, rows: Range<usize>, cx: &mut App) {
        while cache.rows.front().is_some_and(|row| row.ix < rows.start) {
            cache.rows.pop_front();
        }
        while cache.rows.back().is_some_and(|row| row.ix >= rows.end) {
            cache.rows.pop_back();
        }
        let kept = match (cache.rows.front(), cache.rows.back()) {
            (Some(front), Some(back)) => front.ix..back.ix + 1,
            _ => rows.start..rows.start,
        };
        for ix in (rows.start..kept.start).rev() {
            let row = self.ask(cache, ix, cx);
            cache.rows.push_front(row);
        }
        for ix in kept.end..rows.end {
            let row = self.ask(cache, ix, cx);
            cache.rows.push_back(row);
        }
    }

    /// Pede o texto da linha `ix` a quem usa.
    fn ask(&self, cache: &mut Cache, ix: usize, cx: &mut App) -> ReadyRow {
        let buffer = &mut cache.buffer;
        buffer.clear();
        // Quem dá o texto de uma linha pode encolher a lista: as seguintes já
        // não existem.
        let gone = ix >= self.state.read(cx).len;
        if !gone {
            (self.source)(ix, buffer, cx);
        }
        let texts = if buffer.pending {
            Vec::new()
        } else {
            buffer.texts.truncate(self.columns.len());
            buffer.texts.to_vec()
        };
        ReadyRow {
            ix,
            cells: texts.iter().map(|_| None).collect(),
            texts,
        }
    }

    /// Um nó por título e por linha à vista.
    fn speak(&self, frame: &Frame, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
        let Some(rows) = &frame.rows else { return };
        let mut out = self.shared.nodes.borrow_mut();
        *out = Nodes::default();
        let scale = window.scale_factor();
        let name = |part: &str, ix: usize| {
            let mut hasher = std::hash::DefaultHasher::new();
            (&self.id, self.state.entity_id(), part, ix).hash(&mut hasher);
            accesskit::NodeId(hasher.finish())
        };
        let build = |role, area: Bounds<Pixels>, label: String| {
            let mut node = accesskit::Node::new(role);
            let at = |v: Pixels| f64::from(f32::from(v) * scale);
            node.set_bounds(accesskit::Rect {
                x0: at(area.left()),
                y0: at(area.top()),
                x1: at(area.right()),
                y1: at(area.bottom()),
            });
            node.set_label(label);
            node
        };
        let width = f32::from(rows.area.size.width);
        let boxes = usize::from(self.options.selectable);
        for (at, place, title) in visible_titles(self, &frame.places, frame.left, width) {
            let area = Bounds::new(
                point(
                    bounds.left() + px(place.left - frame.left),
                    bounds.top() - px(HEAD_HEIGHT),
                ),
                size(px(place.width), px(HEAD_HEIGHT)),
            );
            let mut node = build(Role::ColumnHeader, area, title.to_string());
            node.set_column_index(at + boxes);
            out.nodes.push((name("title", place.column), node));
        }
        let cache = frame.cache.borrow();
        for row in &cache.rows {
            // Na ordem em que as colunas aparecem: "White: Ibarra, Karl".
            let label = frame
                .places
                .iter()
                .filter_map(|place| {
                    let text = row.texts.get(place.column).filter(|t| !t.is_empty())?;
                    Some(format!("{}: {text}", self.columns[place.column].title))
                })
                .collect::<Vec<_>>()
                .join(", ");
            let area = Bounds::new(
                point(
                    rows.area.left(),
                    rows.top + px((row.ix - rows.first) as f32 * self.height),
                ),
                size(rows.area.size.width, px(self.height)),
            );
            let ix = row.ix;
            let (active, checked) = {
                let state = self.state.read(cx);
                (state.active == Some(ix), state.checked.contains(ix))
            };
            let check_label = format!("Select row {}", ix.saturating_add(1));
            let mut node = build(Role::Row, area, label);
            node.set_row_index(ix);
            let multi = self.options.multi_select;
            node.set_selected(if multi { checked } else { active });
            let id = name("row", ix);
            if active {
                out.active = Some(id);
            }
            node.add_action(accesskit::Action::Click);
            node.add_action(accesskit::Action::Focus);
            for action in [accesskit::Action::Click, accesskit::Action::Focus] {
                let (state, handlers) = (self.state.clone(), self.handlers.clone());
                window.on_a11y_action(id, action, move |_, window, cx| {
                    let focus = state.read(cx).focus.clone();
                    focus.focus(window, cx);
                    if multi && action == accesskit::Action::Click {
                        select(&state, &handlers, ix, Select::Only, window, cx);
                    }
                    activate(&state, &handlers, ix, window, cx);
                });
            }
            out.nodes.push((id, node));
            if self.options.selectable {
                // A caixa é um nó à parte: a ação da linha é ativar.
                let area = Bounds::new(
                    area.origin - point(px(frame.left), px(0.)),
                    size(px(CHECK_COLUMN), px(self.height)),
                );
                let mut node = build(Role::CheckBox, area, check_label);
                node.set_row_index(ix);
                node.set_toggled(checked.into());
                node.add_action(accesskit::Action::Click);
                let id = name("check", ix);
                let (state, handlers) = (self.state.clone(), self.handlers.clone());
                window.on_a11y_action(id, accesskit::Action::Click, move |_, window, cx| {
                    check(&state, &handlers, ix, false, window, cx);
                });
                out.nodes.push((id, node));
            }
        }
    }
}

/// Os textos de uma linha (ou os títulos), só os das colunas à vista.
fn paint_cells(
    cells: &[Option<ReadyCell>],
    places: &[Place],
    origin: Point<Pixels>,
    (left, width): (f32, f32),
    height: f32,
    window: &mut Window,
    cx: &mut App,
) {
    for place in places.iter().filter(|place| shown(place, left, width)) {
        if let Some(Some(cell)) = cells.get(place.column) {
            let x = origin.x + px(place.left - left + cell.x);
            cell.line
                .paint(
                    point(x, origin.y),
                    px(height),
                    TextAlign::Left,
                    None,
                    window,
                    cx,
                )
                .ok();
        }
    }
}

impl Element for Painter {
    type RequestLayoutState = ();
    type PrepaintState = Frame;

    fn id(&self) -> Option<ElementId> {
        let part = match self.part {
            Part::Header => "head",
            Part::Rows => "rows",
        };
        Some((self.id.clone(), part).into())
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let mut style = Style::default();
        style.size.width = relative(1.).into();
        style.size.height = relative(1.).into();
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> Frame {
        let cache = window.with_element_state(
            id.expect("as partes têm id"),
            |kept: Option<(Rc<RefCell<Cache>>, Pointer)>, _| {
                let kept = kept.unwrap_or_default();
                (kept.clone(), kept)
            },
        );
        // De cada tabela, não do estado: duas podem mostrar o mesmo.
        let (cache, pointer) = cache;
        let state = self.state.read(cx);
        let len = state.len;
        let (scroll, wheel) = (state.scroll.clone(), state.wheel.clone());
        let visible = state.visible.clone();
        let look = Look {
            columns: self.columns.clone(),
            text: window.text_style(),
            muted: cx.theme().muted_foreground,
            version: state.version,
        };
        // O espaço da barra fica livre, com ou sem rolagem: as colunas não
        // andam quando ela aparece.
        let wide = bounds.size.width - px(BAR_ROOM);
        let start = if self.options.selectable {
            CHECK_COLUMN
        } else {
            0.
        };
        let places = place(
            &self.columns,
            &state.layout,
            start,
            wide.into(),
            self.options.scroll_x,
        );
        {
            let mut cache = cache.borrow_mut();
            if cache.look.as_ref() != Some(&look) {
                *cache = Cache {
                    titles: self.columns.iter().map(|_| None).collect(),
                    look: Some(look.clone()),
                    ..Default::default()
                };
            }
        }
        let content = match places.last() {
            Some(last) if self.options.scroll_x => f64::from(last.right()),
            _ => 0.,
        };
        // A posição na tela, no pixel do monitor: as divisórias e o texto não
        // tremem ao rolar.
        let scale = window.scale_factor();
        let snap = |v: f32| (v * scale).round() / scale;
        if self.part == Part::Header {
            // As linhas medem e andam depois; a rolagem de lado tem de ser a
            // mesma nos dois, já neste quadro.
            if wheel.advance(&scroll, cx) {
                window.request_animation_frame();
            }
            let most = (content - f64::from(f32::from(wide))).max(0.);
            let left = snap(scroll.left().min(most) as f32);
            self.shared.left.set(Some(left));
            if !self.has_gestures() {
                let mut cache = cache.borrow_mut();
                for place in places.iter().filter(|p| shown(p, left, wide.into())) {
                    let column = &self.columns[place.column];
                    let cell = &mut cache.titles[place.column];
                    ready(
                        cell,
                        &column.title,
                        column,
                        place.width,
                        &look,
                        true,
                        window,
                    );
                }
            }
            let mut header = self.header(&places, left, bounds.size.width, window, cx);
            if let Some(header) = &mut header {
                let space = bounds.size.map(AvailableSpace::Definite);
                header.prepaint_as_root(bounds.origin, space, window, cx);
            }
            return Frame {
                places,
                left,
                cache,
                header,
                rows: None,
            };
        }

        let height = f64::from(self.height);
        // Com a barra de baixo, a última linha para antes dela.
        let bar = content > f64::from(f32::from(wide)) + 0.5;
        let area = Bounds::new(
            bounds.origin,
            size(
                wide,
                bounds.size.height - px(if bar { BAR_ROOM } else { 0. }),
            ),
        );
        scroll.measure(len as f64 * height, content, area.size);
        self.state.read(cx).reveal_now(height);
        // Com cabeçalho, quem anda a animação é ele.
        let above = self.shared.left.take();
        if above.is_none() && wheel.advance(&scroll, cx) {
            window.request_animation_frame();
        }
        let first = ((scroll.top() / height) as usize).min(len);
        let top = area.top() - px(snap((scroll.top() - first as f64 * height) as f32));
        let left = above.unwrap_or_else(|| snap(scroll.left() as f32));
        let room = f32::from(area.bottom() - top);
        let end = first
            .saturating_add((room / self.height).ceil() as usize)
            .min(len);
        // Fora da tabela enquanto quem usa dá o texto: ele pode olhar o estado.
        let mut taken = cache.take();
        self.fill(&mut taken, first..end, cx);
        for row in &mut taken.rows {
            for place in places.iter().filter(|p| shown(p, left, wide.into())) {
                if let Some(text) = row.texts.get(place.column) {
                    let column = &self.columns[place.column];
                    let cell = &mut row.cells[place.column];
                    ready(cell, text, column, place.width, &look, false, window);
                }
            }
        }
        cache.replace(taken);
        visible.set((first, end));
        if pointer.visible.replace((first, end)) != (first, end)
            && let Some(handler) = self.handlers.visible.clone()
        {
            window.defer(cx, move |window, cx| handler(first..end, window, cx));
        }
        let frame = Frame {
            places,
            left,
            cache,
            header: None,
            rows: Some(Rows {
                area,
                hitbox: window.insert_hitbox(bounds, HitboxBehavior::Normal),
                pointer,
                first,
                top,
                len,
            }),
        };
        if window.is_a11y_active() {
            self.speak(&frame, bounds, window, cx);
        }
        frame
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        frame: &mut Frame,
        window: &mut Window,
        cx: &mut App,
    ) {
        let theme = *cx.theme();
        let Some(rows) = frame.rows.take() else {
            self.paint_header(bounds, frame, window, cx);
            return;
        };
        let Rows {
            area,
            first,
            top,
            len,
            ..
        } = rows;
        let height = self.height;
        let (left, wide) = (frame.left, f32::from(area.size.width));
        let mouse = window.mouse_position();
        let hovered = rows
            .hitbox
            .is_hovered(window)
            .then(|| row_at(area, (first, top), height, len, mouse.y))
            .flatten();
        rows.pointer.hovered.set(hovered);

        let cache = frame.cache.clone();
        let cache = cache.borrow();
        let origin =
            |row: &ReadyRow| point(area.left(), top + px((row.ix - first) as f32 * height));
        // As linhas param antes da barra.
        window.with_content_mask(Some(ContentMask { bounds: area }), |window| {
            // Em camadas: o que está numa não se cruza, e o GPUI não precisa
            // ordenar cada letra.
            window.paint_layer(|window| {
                let state = self.state.read(cx);
                let base = self.surface.unwrap_or(theme.background);
                for row in &cache.rows {
                    let bounds = Bounds::new(origin(row), size(area.size.width, px(height)));
                    let look = RowLook {
                        hovered: hovered == Some(row.ix),
                        selected: state.checked.contains(row.ix),
                        active: state.active == Some(row.ix),
                        divider: row.ix.saturating_add(1) < len,
                    };
                    paint_row(window, bounds, &theme, base, look);
                }
            });
            if self.options.column_lines
                && let Some(last) = cache.rows.back()
            {
                let end = (origin(last).y + px(height)).min(area.bottom());
                window.paint_layer(|window| {
                    self.paint_lines(&frame.places, left, area.left(), top..end, wide, window, cx)
                });
            }
            window.paint_layer(|window| {
                for row in &cache.rows {
                    // 1 px embaixo é da divisória.
                    let view = (left, wide);
                    let origin = origin(row);
                    paint_cells(
                        &row.cells,
                        &frame.places,
                        origin,
                        view,
                        height - 1.,
                        window,
                        cx,
                    );
                }
            });
            if self.options.selectable && left < CHECK_COLUMN {
                window.paint_layer(|window| {
                    for row in &cache.rows {
                        let on = self.state.read(cx).checked.contains(row.ix);
                        let state = CheckState::from(on);
                        let place = origin(row)
                            + point(px(CELL_PADDING - left), px((height - 1. - CHECK_SIZE) / 2.));
                        CheckboxMark::new(state, theme.background).paint(
                            Bounds::new(place, size(px(CHECK_SIZE), px(CHECK_SIZE))),
                            &theme,
                            window,
                            cx,
                        );
                    }
                });
            }
        });
        let above = first as f64 * f64::from(height) + f64::from(f32::from(area.top() - top));
        let below = len as f64 * f64::from(height) - above - f64::from(f32::from(area.size.height));
        self.paint_fade(area, frame, [above, below], window, cx);
        if crate::probe::enabled() {
            let state = self.state.read(cx);
            let record = |part: String, kind, bounds, value: usize, window: &Window| {
                let key = format!("{}/{part}", self.id);
                let gesture = kind != "data-table-active";
                crate::probe::record(key, kind, bounds, Some(value as f32), gesture, window);
            };
            for row in &cache.rows {
                let bounds = Bounds::new(origin(row), size(area.size.width, px(height)));
                record(
                    format!("row-{}", row.ix),
                    "data-table-row",
                    bounds,
                    row.ix,
                    window,
                );
                if self.options.selectable {
                    let column = Bounds::new(
                        bounds.origin - point(px(left), px(0.)),
                        size(px(CHECK_COLUMN), px(height)),
                    );
                    let on = state.checked.contains(row.ix) as usize;
                    let part = format!("check-{}", row.ix);
                    record(part, "data-table-check", column, on, window);
                }
                if state.active == Some(row.ix) {
                    record("active".into(), "data-table-active", bounds, row.ix, window);
                }
            }
        }
        drop(cache);
        self.listen(rows, left, window, cx);
    }
}

impl Painter {
    fn paint_header(
        &self,
        bounds: Bounds<Pixels>,
        frame: &mut Frame,
        window: &mut Window,
        cx: &mut App,
    ) {
        let theme = *cx.theme();
        let wide = f32::from(bounds.size.width) - BAR_ROOM;
        let view = (frame.left, wide);
        let area = Bounds::new(bounds.origin, size(px(wide), bounds.size.height));
        window.with_content_mask(Some(ContentMask { bounds: area }), |window| {
            if !self.has_gestures() {
                let cache = frame.cache.borrow();
                // A divisória do cabeçalho tira 1 px da altura do texto.
                let height = HEAD_HEIGHT - 0.5;
                let origin = bounds.origin;
                paint_cells(
                    &cache.titles,
                    &frame.places,
                    origin,
                    view,
                    height,
                    window,
                    cx,
                );
            }
            if self.options.column_lines {
                let y = bounds.top()..bounds.bottom();
                self.paint_lines(
                    &frame.places,
                    frame.left,
                    bounds.left(),
                    y,
                    wide,
                    window,
                    cx,
                );
            }
        });
        paint_divider(window, area, &theme);
        if let Some(header) = &mut frame.header {
            window.with_content_mask(Some(ContentMask { bounds: area }), |window| {
                header.paint(window, cx)
            });
        }
        // Os títulos somem nos lados junto com as linhas.
        self.paint_fade(area, frame, [0., 0.], window, cx);
    }

    /// [`DataTable::scroll_fade`](super::DataTable::scroll_fade) e
    /// [`scroll_fade_x`](super::DataTable::scroll_fade_x): por cima do
    /// conteúdo, a partir de onde ele acaba, e não da borda da área, onde o
    /// espaço da barra esconderia metade. `ends`: o que falta rolar para cima
    /// e para baixo.
    fn paint_fade(
        &self,
        area: Bounds<Pixels>,
        frame: &Frame,
        ends: [f64; 2],
        window: &mut Window,
        cx: &App,
    ) {
        let Options {
            scroll_fade,
            scroll_fade_x,
            scroll_x,
            ..
        } = self.options;
        if !scroll_fade && !scroll_fade_x {
            return;
        }
        let ends = if scroll_fade { ends } else { [0., 0.] };
        let sides = match frame.places.last() {
            Some(last) if scroll_x && scroll_fade_x => {
                let rest = last.right() - f32::from(area.size.width) - frame.left;
                [frame.left, rest]
            }
            _ => [0., 0.],
        };
        let distances = [ends[0] as f32, ends[1] as f32, sides[0], sides[1]].map(px);
        let surface = self.surface.unwrap_or(cx.theme().background);
        paint_fade(window, area, distances, surface, Default::default());
        if self.part == Part::Rows && crate::probe::enabled() {
            for (side, distance) in ["top", "bottom", "left", "right"].iter().zip(distances) {
                let key = format!("{}/fade-{side}", self.id);
                let length = f32::from(distance).clamp(0., FADE_SIZE);
                crate::probe::record(key, "data-table-fade", area, Some(length), false, window);
            }
        }
    }

    /// Uma linha entre cada coluna e a seguinte.
    #[allow(clippy::too_many_arguments)]
    fn paint_lines(
        &self,
        places: &[Place],
        left: f32,
        origin: Pixels,
        y: Range<Pixels>,
        width: f32,
        window: &mut Window,
        cx: &App,
    ) {
        let between = places.len().saturating_sub(1);
        for place in places[..between].iter() {
            let x = place.right() - left;
            if x > 0. && x < width {
                paint_column_line(window, origin + px(x), y.clone(), cx.theme());
            }
        }
    }

    fn listen(&self, rows: Rows, left: f32, window: &mut Window, cx: &mut App) {
        let view = window.current_view();
        let Rows {
            area,
            hitbox,
            pointer,
            first,
            top,
            len,
        } = rows;
        let height = self.height;
        let row_at = move |y: Pixels| row_at(area, (first, top), height, len, y);
        // A área da caixa vai até a metade do espaço antes do texto.
        let selectable = self.options.selectable;
        let multi = self.options.multi_select;
        let on_box = move |x: Pixels| {
            selectable && x < area.left() + px(CHECK_COLUMN + CELL_PADDING / 2. - left)
        };

        window.on_mouse_event({
            let (hitbox, hovered) = (hitbox.clone(), pointer.hovered.clone());
            move |event: &MouseMoveEvent, phase, window, cx| {
                if phase == DispatchPhase::Bubble {
                    let now = hitbox
                        .is_hovered(window)
                        .then(|| row_at(event.position.y))
                        .flatten();
                    if now != hovered.replace(now) {
                        cx.notify(view);
                    }
                }
            }
        });
        window.on_mouse_event({
            let hitbox = hitbox.clone();
            let state = self.state.clone();
            move |event: &ScrollEvent, phase, window, cx| {
                if phase != DispatchPhase::Bubble || !hitbox.should_handle_scroll(window) {
                    return;
                }
                let (scroll, wheel) = {
                    let state = state.read(cx);
                    (state.scroll.clone(), state.wheel.clone())
                };
                // No fim, a roda é da área de fora, como no navegador.
                if wheel.wheel(&scroll, event, cx) {
                    cx.stop_propagation();
                    cx.notify(view);
                }
            }
        });
        window.on_mouse_event({
            let (state, handlers) = (self.state.clone(), self.handlers.clone());
            let hitbox = hitbox.clone();
            let pressed = pointer.pressed.clone();
            move |event: &MouseDownEvent, phase, window, cx| {
                if phase != DispatchPhase::Bubble
                    || event.button != MouseButton::Left
                    || !hitbox.is_hovered(window)
                    || event.position.x >= area.right()
                {
                    return;
                }
                let Some(ix) = row_at(event.position.y) else {
                    return;
                };
                if on_box(event.position.x) {
                    pressed.set(Some(ix));
                    return;
                }
                let how = if event.modifiers.shift {
                    Select::Extend
                } else if event.modifiers.secondary(cx) {
                    Select::Toggle
                } else {
                    Select::Only
                };
                if multi {
                    select(&state, &handlers, ix, how, window, cx);
                }
                activate(&state, &handlers, ix, window, cx);
                // Dois cliques com Ctrl ou Shift ainda são de seleção.
                if event.click_count == 2 && !(multi && how != Select::Only) {
                    open_row(&state, &handlers, ix, window, cx);
                }
            }
        });
        if selectable {
            let (state, handlers) = (self.state.clone(), self.handlers.clone());
            let pressed = pointer.pressed;
            window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
                if phase != DispatchPhase::Bubble || event.button != MouseButton::Left {
                    return;
                }
                // Como num Checkbox: só conta se soltou onde apertou.
                if let Some(ix) = pressed.take()
                    && hitbox.is_hovered(window)
                    && on_box(event.position.x)
                    && row_at(event.position.y) == Some(ix)
                {
                    check(&state, &handlers, ix, event.modifiers.shift, window, cx);
                }
            });
        }
        self.listen_resize(window, cx);
    }

    /// Com a borda de uma coluna na mão, o ponteiro manda nela na janela toda.
    fn listen_resize(&self, window: &mut Window, cx: &mut App) {
        let (state, handlers) = (self.state.clone(), self.handlers.clone());
        let resizing = state.read(cx).resizing.clone();
        // A opção foi desligada, ou a pessoa foi para outra janela.
        let off = !self.options.resizable || !self.options.header;
        if let Some(resize) = resizing.get() {
            let away = resize.focused && !window.is_window_active();
            if off || away {
                window.defer(cx, move |window, cx| {
                    end_resize(&state, &handlers, !off, window, cx);
                });
                return;
            }
            window.set_window_cursor_style(CursorStyle::ResizeColumn);
        }
        if off {
            return;
        }
        // Sempre, e não só com a borda na mão: apertar e soltar antes do próximo
        // quadro não passaria por ouvintes postos depois do aperto.
        let columns = self.columns.clone();
        window.on_mouse_event({
            let (state, handlers, resizing) = (state.clone(), handlers.clone(), resizing.clone());
            move |event: &MouseMoveEvent, phase, window, cx| {
                if phase != DispatchPhase::Capture {
                    return;
                }
                let Some(resize) = resizing.get() else {
                    return;
                };
                let least = columns
                    .get(resize.column)
                    .map_or(0., |column| column.min_width);
                cx.stop_propagation();
                if event.pressed_button != Some(MouseButton::Left) {
                    end_resize(&state, &handlers, true, window, cx);
                    return;
                }
                let by = f32::from(event.position.x) - resize.pointer;
                // De volta ao começo, a coluna volta a ser a de antes: apertar a
                // borda sem andar não fixa a largura dela.
                let width = if by == 0. {
                    resize.before
                } else {
                    Some((resize.width + by).round().max(least))
                };
                state.update(cx, |state, cx| {
                    if state.layout.widths.get(resize.column) != Some(&width) {
                        state.layout.set_width(resize.column, width);
                        cx.notify();
                    }
                });
            }
        });
        window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
            let left = phase == DispatchPhase::Capture && event.button == MouseButton::Left;
            if left && resizing.get().is_some() {
                end_resize(&state, &handlers, true, window, cx);
            }
        });
    }
}
