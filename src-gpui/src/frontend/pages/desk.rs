//! The frame the Localhost and Intelligence pages share, laid out as the
//! process page is: a strip with the page's tabs and its buttons, then the
//! tab. A tab is either a table of groups with a pane for the row selected
//! (`desk_table`), or cards (`section_page`, without its list of sections).
//! The title bar's search filters whichever shows.

use super::*;
use crate::frontend::layout::anchor_probe;
use crate::frontend::widgets::{self, Tone};
use argus_view_logic::desk_table::{self, Key, Line, Sort};
use argus_view_logic::section_search;
use gpui_kit::base::ElementExt;

const ROW: f32 = 36.;
const HEADER: f32 = 30.;
const NAME_MIN: f32 = 170.;
/// The pane's width beside the table, and the page width it needs: below
/// that it goes under the table.
const PANE: f32 = 320.;
const PANE_BESIDE: f32 = 860.;
/// Lower than this, the page leaves out its tiles; a second row of them
/// needs more.
const TILES_LEAST: f32 = 600.;
/// How many rows a group shows at first; the AI router lists hundreds of
/// models, and every row is laid out on each frame.
const MOST_ROWS: usize = 60;
/// The least room for a tile across the page.
const TILE_LEAST: f32 = 165.;

/// What a page of this kind remembers.
#[derive(Default)]
pub(in crate::frontend) struct Desk {
    /// The tab shown.
    pub tab: &'static str,
    sort: Sort,
    /// The row whose pane shows.
    pub selected: Option<String>,
    /// Rows a group shows beyond the first [`MOST_ROWS`], as asked for.
    more: usize,
    /// The rows as last drawn, for the arrow keys.
    rows: Vec<String>,
    /// The page's width, as last laid out.
    width: Rc<Cell<Pixels>>,
}

impl Desk {
    pub(in crate::frontend) fn at(tab: &'static str) -> Self {
        Self {
            tab,
            ..Self::default()
        }
    }
}

pub(super) struct DeskTab {
    pub key: &'static str,
    pub name: String,
    pub icon: &'static str,
    /// An accent dot: something here wants a look.
    pub dot: bool,
}

pub(super) struct DeskColumn {
    pub name: String,
    /// None: what the other columns leave.
    pub width: Option<f32>,
    /// Figures: on the right, and sorted from the highest first.
    pub figures: bool,
    /// The page width below which the column is left out.
    pub least: f32,
}

pub(super) enum DeskShown {
    Text(String),
    /// A dot and a word, as `state_pill` colours them.
    State(String, &'static str),
    /// Buttons: a click on them does not select the row.
    Buttons(AnyElement),
    /// A drawing, such as a curve; it does not sort.
    Drawing(AnyElement),
    /// A figure and the heat it takes (`theme::heat_alpha`).
    Heat(String, &'static str, f64),
}

pub(super) struct DeskCell {
    shown: DeskShown,
    key: Key,
}

impl DeskCell {
    pub fn text(text: impl Into<String>) -> Self {
        let text = text.into();
        Self {
            key: Key::Text(text.clone()),
            shown: DeskShown::Text(text),
        }
    }

    /// Text that sorts by a figure.
    pub fn counted(text: String, value: f64) -> Self {
        Self {
            shown: DeskShown::Text(text),
            key: Key::Number(value),
        }
    }

    pub fn state(text: String, tone: &'static str) -> Self {
        Self {
            key: Key::Text(text.clone()),
            shown: DeskShown::State(text, tone),
        }
    }

    pub fn heat(text: String, field: &'static str, value: f64) -> Self {
        Self {
            shown: DeskShown::Heat(text, field, value),
            key: Key::Number(value),
        }
    }

    pub fn drawing(drawing: AnyElement) -> Self {
        Self {
            shown: DeskShown::Drawing(drawing),
            key: Key::None,
        }
    }

    pub fn buttons(buttons: AnyElement) -> Self {
        Self {
            shown: DeskShown::Buttons(buttons),
            key: Key::None,
        }
    }

    /// Text in the place of a figure that is not known yet: sorts last.
    pub fn pending(text: &str) -> Self {
        Self {
            shown: DeskShown::Text(text.into()),
            key: Key::None,
        }
    }

    pub fn none() -> Self {
        Self {
            shown: DeskShown::Text(String::new()),
            key: Key::None,
        }
    }
}

pub(super) struct DeskRow {
    pub key: String,
    pub icon: AnyElement,
    pub name: String,
    /// The columns after the name.
    pub cells: Vec<DeskCell>,
    /// The words the search finds it by, besides its name.
    pub terms: Vec<String>,
    /// A button at the end of the row.
    pub button: Option<AnyElement>,
    /// Drawn indented, as part of the row above it.
    pub nested: bool,
}

pub(super) struct DeskGroup {
    pub title: String,
    pub rows: Vec<DeskRow>,
    /// Buttons at the end of the group's heading.
    pub controls: Vec<AnyElement>,
    /// What stands in for the rows when there are none.
    pub empty: String,
}

/// The selected row's pane.
pub(super) struct DeskPane {
    pub icon: AnyElement,
    pub name: String,
    pub about: String,
    pub facts: Vec<(String, String)>,
    pub more: Vec<AnyElement>,
}

impl Desktop {
    pub(super) fn desk(&self, page: &str) -> &Desk {
        match page {
            "ai" => &self.nav.ai_desk,
            "devices" => &self.nav.devices_desk,
            "chat" => &self.nav.chat_desk,
            _ => &self.nav.stack_desk,
        }
    }

    fn desk_mut(&mut self, page: &str) -> &mut Desk {
        match page {
            "ai" => &mut self.nav.ai_desk,
            "devices" => &mut self.nav.devices_desk,
            "chat" => &mut self.nav.chat_desk,
            _ => &mut self.nav.stack_desk,
        }
    }

    /// The page shown, when it is one of these.
    pub(in crate::frontend) fn desk_page(&self) -> Option<&'static str> {
        match self.nav.page {
            Page::Stack => Some("stack"),
            Page::Ai => Some("ai"),
            Page::Devices => Some("devices"),
            _ => None,
        }
    }

    pub(super) fn desk_open(
        &mut self,
        page: &'static str,
        tab: &'static str,
        cx: &mut Context<Self>,
    ) {
        let desk = self.desk_mut(page);
        if desk.tab == tab {
            return;
        }
        desk.tab = tab;
        desk.sort = None;
        desk.selected = None;
        desk.more = 0;
        desk.rows.clear();
        self.section_rail(page).reset_scroll();
        self.drop_menu(cx);
    }

    /// Selects a row, or with none closes the pane; whether that changed
    /// anything.
    pub(in crate::frontend) fn desk_select(
        &mut self,
        page: &'static str,
        row: Option<String>,
    ) -> bool {
        let desk = self.desk_mut(page);
        let changed = desk.selected != row;
        desk.selected = row;
        changed
    }

    /// ↑ and ↓ on the table; the row comes into view.
    pub(in crate::frontend) fn desk_step(&mut self, page: &'static str, down: bool) {
        let desk = self.desk(page);
        let Some(next) = desk_table::step(&desk.rows, desk.selected.as_deref(), down).cloned()
        else {
            return;
        };
        let anchor = format!("{page}-row-{next}");
        let bounds = self.nav.anchors.borrow().get(anchor.as_str()).copied();
        self.desk_select(page, Some(next));
        if let Some(bounds) = bounds {
            self.section_rail(page).bring_into_view(bounds);
        }
    }

    /// The rows a page drew without `desk_table`, for the arrow keys.
    pub(super) fn desk_drawn(&mut self, page: &'static str, rows: Vec<String>) {
        self.desk_mut(page).rows = rows;
    }

    /// The page's width as last laid out.
    pub(super) fn desk_width(&self, page: &'static str, window: &Window) -> f32 {
        let measured = f32::from(self.desk(page).width.get());
        if measured > 0. {
            measured
        } else {
            f32::from(window.viewport_size().width)
        }
    }

    /// Whether a selected row's pane has room beside the table.
    pub(super) fn desk_beside(&self, page: &'static str, window: &Window) -> bool {
        self.desk_width(page, window) >= PANE_BESIDE
    }

    /// The table as tests read it.
    pub(in crate::frontend) fn desk_state(&self, page: &str) -> Value {
        let desk = self.desk(page);
        json!({"tab": desk.tab, "rows": desk.rows, "selected": desk.selected})
    }

    /// The page: its tabs on the left and `actions` on the right, then
    /// `body`.
    pub(super) fn desk_frame(
        &self,
        page: &'static str,
        tabs: Vec<DeskTab>,
        actions: Vec<AnyElement>,
        body: AnyElement,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let p = self.nav.palette;
        // Some of Intelligence's tabs show inside another.
        let current = match self.desk(page).tab {
            tab if page == "ai" => super::ai::strip_tab(tab),
            tab => tab,
        };
        let has_tabs = !tabs.is_empty();
        let track = div()
            .flex()
            .flex_wrap()
            .max_w_full()
            .gap(px(2.))
            .p(px(3.))
            .rounded(px(8.))
            .border_1()
            .border_color(p.stroke)
            .bg(p.layer)
            .children(tabs.into_iter().map(|tab| {
                let on = tab.key == current;
                let id = SharedString::from(format!("{page}-nav-{}", tab.key));
                let key = tab.key;
                gpui_kit::base::Button::new(id.clone())
                    .relative()
                    .h(px(28.))
                    .px(px(12.))
                    .gap(px(7.))
                    .rounded(px(5.))
                    .line_height(theme::line_height())
                    .text_color(if on { p.ink } else { p.muted })
                    .when(on, |b| {
                        b.bg(p.layer_strong).font_weight(theme::LABEL_WEIGHT)
                    })
                    .when(!on, |b| b.hover(move |s| s.bg(p.hover).text_color(p.ink)))
                    .role(Role::Tab)
                    .accessibility_label(tab.name.clone())
                    .child(icon(tab.icon, if on { p.accent } else { p.muted }).size(px(15.)))
                    .child(div().whitespace_nowrap().child(tab.name))
                    .when(tab.dot, |b| {
                        b.child(div().size(px(6.)).rounded_full().bg(p.accent))
                    })
                    .child(anchor_probe(id, self.nav.anchors.clone()))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.desk_open(page, key, cx);
                        // What the tab shows is read while it is open.
                        this.poll_page(window, cx);
                        cx.notify();
                    }))
            }));
        let width = self.desk(page).width.clone();
        let owner = cx.entity().downgrade();
        div()
            .size_full()
            .min_h_0()
            .flex()
            .flex_col()
            .on_prepaint(move |bounds, window, cx| {
                if width.replace(bounds.size.width) != bounds.size.width {
                    window.defer(cx, {
                        let owner = owner.clone();
                        move |_, cx| {
                            let _ = owner.update(cx, |_, cx| cx.notify());
                        }
                    });
                }
            })
            .child(
                div()
                    .flex()
                    // In a narrow window the buttons go under the tabs.
                    .flex_wrap()
                    .items_center()
                    .gap(px(8.))
                    .px(px(12.))
                    .pt(px(4.))
                    .pb(px(10.))
                    .flex_shrink_0()
                    .when(has_tabs, |d| d.child(track))
                    .child(
                        div()
                            .ml_auto()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap(px(8.))
                            .children(actions),
                    ),
            )
            .child(div().flex_1().min_h_0().child(body))
            .into_any_element()
    }

    /// The page's tiles, all of one width, in as many rows as they need;
    /// none when the window is too low for them and the table.
    pub(super) fn desk_tiles(
        &self,
        page: &'static str,
        tiles: Vec<AnyElement>,
        window: &Window,
    ) -> Option<AnyElement> {
        let (across, rows) = self.desk_tile_grid(page, tiles.len(), window);
        (rows > 0).then(|| {
            div()
                .id(SharedString::from(format!("{page}-tiles")))
                .grid()
                .grid_cols(across as u16)
                .gap(px(10.))
                .children(tiles)
                .into_any_element()
        })
    }

    /// How many tiles go in a row and how many rows they take; no rows when
    /// the window is too low for them and the table.
    pub(super) fn desk_tile_grid(
        &self,
        page: &'static str,
        count: usize,
        window: &Window,
    ) -> (usize, usize) {
        let width = self.desk_width(page, window);
        let across = [count, count.div_ceil(2), 2]
            .into_iter()
            .find(|across| width >= *across as f32 * TILE_LEAST)
            .unwrap_or(2)
            .max(1);
        let rows = count.div_ceil(across);
        let least = TILES_LEAST + (rows.saturating_sub(1) * 100) as f32;
        let shown = f32::from(window.viewport_size().height) >= least;
        (across, if shown { rows } else { 0 })
    }

    /// How the page's subject stands, as the heading over its Overview:
    /// plain text beside a dot, so it does not read as a button.
    pub(super) fn desk_status(&self, text: String, tone: &str, note: String) -> AnyElement {
        let p = self.nav.palette;
        let mark = if tone == "busy" {
            self.spinner(12., p.accent)
        } else {
            div()
                .size(px(10.))
                .flex_shrink_0()
                .rounded_full()
                .bg(self.tone_color(tone))
                .into_any_element()
        };
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_x(px(10.))
            .gap_y(px(2.))
            .px(px(4.))
            .child(mark)
            .child(
                div()
                    .text_size(theme::font(18.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(text),
            )
            .child(div().min_w_0().text_color(p.muted).child(note))
            .into_any_element()
    }

    /// A line over the table: why something is off, or what is wrong.
    pub(super) fn desk_note(&self, text: String, wrong: bool) -> AnyElement {
        let p = self.nav.palette;
        let color = if wrong { p.danger } else { p.muted };
        div()
            .flex()
            .items_center()
            .gap(px(10.))
            .px(px(14.))
            .py(px(9.))
            .rounded(px(8.))
            .border_1()
            .border_color(p.stroke)
            .bg(p.layer)
            .child(icon("InfoIcon", color).size(px(16.)))
            .child(div().flex_1().min_w_0().text_color(color).child(text))
            .into_any_element()
    }

    /// What is over the table (`above`), then the table, whose first column
    /// is the name, and the selected row's pane beside or under it.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn desk_table(
        &mut self,
        page: &'static str,
        above: Vec<AnyElement>,
        mut columns: Vec<DeskColumn>,
        groups: Vec<DeskGroup>,
        pane: Option<DeskPane>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let p = self.nav.palette;
        let tokens = section_search::parse_query(&self.process.query);
        let width = self.desk_width(page, window);
        let beside = self.desk_beside(page, window);
        let table_width = if pane.is_some() && beside {
            width - PANE
        } else {
            width
        };
        let sort = self.desk(page).sort;
        let selected = self.desk(page).selected.clone();
        let most = MOST_ROWS + self.desk(page).more;
        columns.insert(
            0,
            DeskColumn {
                name: label("common.name"),
                width: None,
                figures: false,
                least: 0.,
            },
        );
        let shown: Vec<bool> = columns.iter().map(|c| table_width >= c.least).collect();

        let mut keys = Vec::new();
        let mut body: Vec<AnyElement> = Vec::new();
        for group in groups {
            let lines: Vec<Line> = group
                .rows
                .iter()
                .map(|row| Line {
                    keys: std::iter::once(Key::Text(row.name.clone()))
                        .chain(row.cells.iter().map(|c| c.key.clone()))
                        .collect(),
                    terms: std::iter::once(row.name.clone())
                        .chain(row.terms.iter().cloned())
                        .collect(),
                })
                .collect();
            let order = desk_table::order(&group.title, &lines, &tokens, sort);
            if order.is_empty() && !tokens.is_empty() {
                continue;
            }
            body.push(self.desk_heading(&group.title, order.len(), group.controls));
            if order.is_empty() {
                body.push(
                    div()
                        .px(px(16.))
                        .py(px(10.))
                        .text_color(p.muted)
                        .child(group.empty)
                        .into_any_element(),
                );
            }
            let mut rows: Vec<Option<DeskRow>> = group.rows.into_iter().map(Some).collect();
            let left = order.len().saturating_sub(most);
            for at in order.into_iter().take(most) {
                let Some(row) = rows[at].take() else { continue };
                let on = selected.as_deref() == Some(row.key.as_str());
                keys.push(row.key.clone());
                body.push(self.desk_row(page, row, on, &columns, &shown, cx));
            }
            if left > 0 {
                let id = format!("{page}-more-{}", group.title);
                let button = self
                    .btn_small(
                        SharedString::from(id),
                        tr!("stack.ai.routed.more", count = left.min(MOST_ROWS)),
                        Some("ChevronDown"),
                        Tone::Ghost,
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.desk_mut(page).more += MOST_ROWS;
                        cx.notify();
                    }));
                body.push(
                    div()
                        .px(px(12.))
                        .py(px(6.))
                        .flex()
                        .child(button)
                        .into_any_element(),
                );
            }
        }
        if body.is_empty() {
            body.push(
                div()
                    .py(px(36.))
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(12.))
                    .child(icon("SearchIcon", p.faint).size(px(20.)))
                    .child(
                        div()
                            .text_color(p.muted)
                            .child(label("settings.search.noMatch")),
                    )
                    .child(
                        self.btn(
                            SharedString::from(format!("{page}-search-clear")),
                            label("shell.search.clear"),
                            Some("CloseIcon"),
                            Tone::Plain,
                        )
                        .on_click(cx.listener(
                            move |this, _, window, cx| {
                                this.clear_section_search(page, window, cx);
                                cx.notify();
                            },
                        )),
                    )
                    .into_any_element(),
            );
        }
        self.desk_mut(page).rows = keys;

        let head = div()
            .h(px(HEADER))
            .flex_shrink_0()
            .flex()
            .items_center()
            .pl(px(12.))
            .pr(px(12. + scrollbar::SIZE))
            .border_b_1()
            .border_color(p.stroke)
            .text_size(theme::font(12.))
            .text_color(p.muted)
            .children(
                columns
                    .iter()
                    .enumerate()
                    .filter(|(at, _)| shown[*at])
                    .map(|(at, column)| self.desk_head_cell(page, at, column, sort, cx)),
            )
            // Where the rows have their button.
            .child(div().w(px(40.)).flex_shrink_0());
        let scroll = self.section_rail(page).scroll_handle();
        let filtered = !tokens.is_empty();
        let table = div()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .relative()
            .flex()
            .flex_col()
            .rounded(px(8.))
            .border_1()
            .border_color(if filtered {
                p.accent.opacity(0.7)
            } else {
                p.stroke
            })
            .bg(p.layer)
            .overflow_hidden()
            .child(head)
            .child(
                div()
                    .id(SharedString::from(format!("{page}-content")))
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .track_scroll(&scroll)
                    .pr(px(scrollbar::SIZE))
                    .pb(px(8.))
                    .children(body),
            )
            .child(scrollbar::scrollbar(
                SharedString::from(format!("{page}-scrollbar")),
                &scroll,
                p.dark,
            ));
        let pane = pane.map(|pane| self.desk_pane(page, pane, beside, cx));
        div()
            .size_full()
            .min_h_0()
            .px(px(12.))
            .pb(px(12.))
            .flex()
            .flex_col()
            .gap(px(12.))
            .children(
                above
                    .into_iter()
                    .map(|element| div().flex_shrink_0().child(element)),
            )
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .when(!beside, |d| d.flex_col())
                    .gap(px(12.))
                    .child(table)
                    .children(pane),
            )
            .into_any_element()
    }

    fn desk_heading(&self, title: &str, count: usize, controls: Vec<AnyElement>) -> AnyElement {
        let p = self.nav.palette;
        div()
            .min_h(px(ROW))
            .px(px(12.))
            .py(px(4.))
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(8.))
            .child(
                div()
                    .font_weight(theme::LABEL_WEIGHT)
                    .text_color(p.accent)
                    .child(title.to_owned()),
            )
            .child(
                div()
                    .text_size(theme::font(12.))
                    .text_color(p.muted)
                    .child(theme::count(count as f64)),
            )
            .child(
                div()
                    .ml_auto()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .children(controls),
            )
            .into_any_element()
    }

    /// A column's place in the header and in the rows.
    fn desk_place(column: &DeskColumn, first: bool) -> Div {
        div()
            .px(px(8.))
            .when_some(column.width, |d, width| d.w(px(width)).flex_shrink_0())
            .when(column.width.is_none(), |d| {
                d.flex_1()
                    .flex_basis(px(0.))
                    .min_w(px(if first { NAME_MIN } else { 100. }))
            })
            .flex()
            .items_center()
            .when(column.figures, |d| d.justify_end())
    }

    fn desk_head_cell(
        &self,
        page: &'static str,
        at: usize,
        column: &DeskColumn,
        sort: Sort,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let p = self.nav.palette;
        let arrow = match sort {
            Some((by, true)) if by == at => " ↓",
            Some((by, false)) if by == at => " ↑",
            _ => "",
        };
        let figures = column.figures;
        let id = SharedString::from(format!("{page}-head-{at}"));
        Self::desk_place(column, at == 0)
            .id(id.clone())
            .relative()
            .h_full()
            .cursor_pointer()
            .when(!arrow.is_empty(), |d| d.text_color(p.ink))
            .hover(move |s| s.text_color(p.ink))
            .child(div().truncate().child(format!("{}{arrow}", column.name)))
            .child(anchor_probe(id, self.nav.anchors.clone()))
            .on_click(cx.listener(move |this, _, _, cx| {
                let desk = this.desk_mut(page);
                desk.sort = desk_table::pressed(desk.sort, at, figures);
                cx.notify();
            }))
            .into_any_element()
    }

    fn desk_row(
        &self,
        page: &'static str,
        row: DeskRow,
        on: bool,
        columns: &[DeskColumn],
        shown: &[bool],
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let p = self.nav.palette;
        let id = SharedString::from(format!("{page}-row-{}", row.key));
        let key = row.key;
        let name = Self::desk_place(&columns[0], true)
            .gap(px(10.))
            .when(row.nested, |place| place.pl(px(30.)))
            .child(
                div()
                    .w(px(20.))
                    .flex_shrink_0()
                    .flex()
                    .justify_center()
                    .child(row.icon),
            )
            .child(div().min_w_0().truncate().child(row.name));
        let cells = row
            .cells
            .into_iter()
            .enumerate()
            .filter(|(at, _)| shown.get(at + 1) == Some(&true))
            .map(|(at, cell)| {
                let place = Self::desk_place(&columns[at + 1], false).h_full();
                match cell.shown {
                    DeskShown::Text(text) => place
                        .text_color(p.muted)
                        .child(div().min_w_0().truncate().child(text)),
                    DeskShown::State(text, tone) => place
                        .gap(px(7.))
                        .child(
                            div()
                                .size(px(8.))
                                .flex_shrink_0()
                                .rounded_full()
                                .bg(self.tone_color(tone)),
                        )
                        .child(div().min_w_0().truncate().child(text)),
                    DeskShown::Drawing(drawing) => {
                        place.child(div().w_full().h(px(20.)).child(drawing))
                    }
                    DeskShown::Buttons(buttons) => place.child(
                        div()
                            .id(SharedString::from(format!("{id}-buttons-{at}")))
                            .on_click(|_, _, cx| cx.stop_propagation())
                            .child(buttons),
                    ),
                    DeskShown::Heat(text, field, value) => place
                        .bg(p.heat.opacity(theme::heat_alpha(field, value)))
                        .child(text),
                }
            });
        div()
            .id(id.clone())
            .relative()
            .h(px(ROW))
            .px(px(12.))
            .flex()
            .items_center()
            .border_t_1()
            .border_color(p.stroke)
            .when(on, |d| d.bg(p.accent.opacity(0.14)))
            .when(!on, |d| d.hover(move |s| s.bg(p.hover)))
            .child(name)
            .children(cells)
            .child(
                div()
                    .w(px(40.))
                    .flex_shrink_0()
                    .flex()
                    .justify_end()
                    .children(row.button),
            )
            .child(anchor_probe(id, self.nav.anchors.clone()))
            .on_click(cx.listener(move |this, _, _, cx| {
                // Again on the same row closes its pane.
                let next = (!on).then(|| key.clone());
                this.desk_select(page, next);
                cx.notify();
            }))
            .into_any_element()
    }

    fn desk_pane(
        &self,
        page: &'static str,
        pane: DeskPane,
        beside: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let p = self.nav.palette;
        let close = label("common.close");
        let id = SharedString::from(format!("{page}-pane-close"));
        div()
            .id(SharedString::from(format!("{page}-pane")))
            .when(beside, |d| d.w(px(PANE)).h_full())
            .when(!beside, |d| d.w_full().max_h(relative(0.5)))
            .flex_shrink_0()
            .overflow_y_scroll()
            .p(px(16.))
            .rounded(px(8.))
            .border_1()
            .border_color(p.stroke)
            .bg(p.layer)
            .flex()
            .flex_col()
            .gap(px(14.))
            .child(
                div()
                    .flex()
                    .flex_shrink_0()
                    .items_center()
                    .gap(px(12.))
                    .child(pane.icon)
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .truncate()
                                    .text_size(theme::font(15.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(pane.name),
                            )
                            .child(
                                div()
                                    .text_size(theme::font(12.))
                                    .text_color(p.muted)
                                    .child(pane.about),
                            ),
                    )
                    .child(
                        self.btn(
                            id.clone(),
                            SharedString::default(),
                            Some("DismissIcon"),
                            Tone::Ghost,
                        )
                        .accessibility_label(close.clone())
                        .tooltip(move |window, cx| widgets::tooltip(close.clone(), window, cx))
                        .child(anchor_probe(id, self.nav.anchors.clone()))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.desk_select(page, None);
                            cx.notify();
                        })),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_shrink_0()
                    .children(pane.facts.into_iter().map(|(name, value)| {
                        div()
                            .py(px(6.))
                            .flex()
                            .gap(px(12.))
                            .border_t_1()
                            .border_color(p.stroke)
                            .child(
                                div()
                                    .w(px(104.))
                                    .flex_shrink_0()
                                    .text_color(p.muted)
                                    .child(name),
                            )
                            .child(div().flex_1().min_w_0().child(value))
                    })),
            )
            .children(
                pane.more
                    .into_iter()
                    .map(|element| div().flex_shrink_0().child(element)),
            )
            .into_any_element()
    }

    /// A choice between a few things a tab can show: one track, the one
    /// chosen raised, like the page's tabs.
    pub(super) fn desk_choice<T: Clone + PartialEq + 'static>(
        &self,
        id: &'static str,
        choices: Vec<(T, String)>,
        chosen: &T,
        pick: impl Fn(&mut Desktop, T, &mut Window, &mut Context<Desktop>) + Clone + 'static,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let p = self.nav.palette;
        div()
            .flex()
            .flex_wrap()
            .gap(px(2.))
            .p(px(3.))
            .rounded(px(8.))
            .border_1()
            .border_color(p.stroke)
            .bg(p.layer)
            .children(choices.into_iter().enumerate().map(|(at, (value, name))| {
                let on = value == *chosen;
                let id = SharedString::from(format!("{id}-{at}"));
                let pick = pick.clone();
                gpui_kit::base::Button::new(id.clone())
                    .relative()
                    .h(px(24.))
                    .px(px(10.))
                    .rounded(px(5.))
                    .line_height(theme::line_height())
                    .text_color(if on { p.ink } else { p.muted })
                    .when(on, |b| {
                        b.bg(p.layer_strong).font_weight(theme::LABEL_WEIGHT)
                    })
                    .when(!on, |b| b.hover(move |s| s.bg(p.hover).text_color(p.ink)))
                    .role(Role::Tab)
                    .accessibility_label(name.clone())
                    .child(div().whitespace_nowrap().child(name))
                    .child(anchor_probe(id, self.nav.anchors.clone()))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        pick(this, value.clone(), window, cx);
                        cx.notify();
                    }))
            }))
            .into_any_element()
    }

    /// Back to the top with the first rows, for another list on the same tab.
    pub(super) fn desk_restart(&mut self, page: &'static str) {
        let desk = self.desk_mut(page);
        desk.selected = None;
        desk.more = 0;
        self.section_rail(page).reset_scroll();
    }

    /// A curve with its name, in a pane.
    pub(super) fn desk_curve(&self, name: String, curve: AnyElement) -> AnyElement {
        div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(
                div()
                    .text_size(theme::font(12.))
                    .text_color(self.nav.palette.muted)
                    .child(name),
            )
            .child(div().h(px(56.)).child(curve))
            .into_any_element()
    }

    /// Buttons in a pane, side by side as far as they fit.
    pub(super) fn desk_buttons(&self, buttons: Vec<AnyElement>) -> AnyElement {
        div()
            .flex()
            .flex_wrap()
            .gap(px(8.))
            .children(buttons)
            .into_any_element()
    }
}
