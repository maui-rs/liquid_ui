//! Collections with bounded viewports and lazy item builders.
use crate::{Glass, GlassSurface, GlassTheme, Selection, focus, motion};
use maui::{
    AnyElement, App, ElementId, Role, ScrollHandle, SharedString, StyleRefinement,
    UniformListScrollHandle, Window, accesskit::SortDirection, div, prelude::*, px, ui,
    uniform_list,
};
use std::rc::Rc;

type Tile = Box<dyn Fn(usize, &mut Window, &mut App) -> AnyElement>;
type Cell = Box<dyn Fn(usize, usize, &mut Window, &mut App) -> AnyElement>;
type Change<T> = Rc<dyn Fn(T, &mut Window, &mut App)>;

/// A scrolling grid of equal-height tiles. Rows are built as they enter the
/// viewport. A single column gives a virtual list. Use `h` to set the viewport height.
#[derive(maui::IntoElement)]
pub struct GlassGrid {
    id: ElementId,
    label: SharedString,
    count: usize,
    columns: u16,
    height: f32,
    gap: f32,
    build: Tile,
    handle: Option<UniformListScrollHandle>,
    style: StyleRefinement,
}
impl GlassGrid {
    pub fn new<E: IntoElement>(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        count: usize,
        columns: u16,
        build: impl Fn(usize, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            count,
            columns: columns.max(1),
            height: 100.,
            gap: 8.,
            build: Box::new(move |i, w, cx| build(i, w, cx).into_any_element()),
            handle: None,
            style: Default::default(),
        }
    }
    pub fn tile_height(mut self, height: f32) -> Self {
        self.height = height.max(1.);
        self
    }
    pub fn spacing(mut self, gap: f32) -> Self {
        self.gap = gap.max(0.);
        self
    }
    /// The handle addresses rows, starting at zero.
    pub fn track_scroll(mut self, handle: &UniformListScrollHandle) -> Self {
        self.handle = Some(handle.clone());
        self
    }
}
impl Styled for GlassGrid {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}
impl RenderOnce for GlassGrid {
    fn render(self, w: &mut Window, _: &mut App) -> impl IntoElement {
        let n = usize::from(self.columns);
        let mut tiles = uniform_list("rows", self.count.div_ceil(n), move |range, w, cx| {
            range
                .map(|r| {
                    let start = r * n;
                    let mut row = div()
                        .grid()
                        .grid_cols(self.columns)
                        .gap(px(self.gap))
                        .w_full()
                        .h(px(self.height + self.gap))
                        .py(px(self.gap / 2.));
                    for i in start..start.saturating_add(n).min(self.count) {
                        row = row.child(
                            div()
                                .id(i)
                                .role(Role::ListItem)
                                .aria_position_in_set(i + 1)
                                .aria_size_of_set(self.count)
                                .min_w_0()
                                .h(px(self.height))
                                .child((self.build)(i, w, cx)),
                        );
                    }
                    row
                })
                .collect()
        })
        .size_full();
        if let Some(handle) = self.handle {
            tiles = tiles.track_scroll(&handle);
        }
        let mut root = div()
            .id(self.id)
            .role(Role::List)
            .aria_label(self.label)
            .text_color(GlassTheme::current(w).foreground)
            .w_full()
            .h(px(260.))
            .flex_none();
        root.style().refine(&self.style);
        root.child(tiles)
    }
}

/// Column width is measured in logical pixels. Columns scroll together on narrow screens.
pub struct GlassColumn {
    label: SharedString,
    width: f32,
    flexible: bool,
    numeric: bool,
    sortable: bool,
}
impl GlassColumn {
    pub fn new(label: impl Into<SharedString>, width: f32) -> Self {
        Self {
            label: label.into(),
            width: width.max(44.),
            flexible: false,
            numeric: false,
            sortable: false,
        }
    }
    /// Share spare viewport width with other flexible columns. The configured
    /// width remains the minimum when the table scrolls horizontally.
    pub fn flexible(mut self) -> Self {
        self.flexible = true;
        self
    }
    pub fn numeric(mut self) -> Self {
        self.numeric = true;
        self
    }
    pub fn sortable(mut self) -> Self {
        self.sortable = true;
        self
    }
}

/// The application owns sorting so that remote data can use the same controls.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GlassSort {
    pub column: usize,
    pub ascending: bool,
}

/// A two-axis virtual table. The builder receives zero-based data indices,
/// excluding the header. Use a stable row key when reordering stateful cells.
#[derive(maui::IntoElement)]
pub struct GlassTable {
    id: ElementId,
    label: SharedString,
    columns: Vec<GlassColumn>,
    glass: Glass,
    rows: usize,
    height: f32,
    build: Cell,
    key: Option<Box<dyn Fn(usize) -> ElementId>>,
    sort: Option<GlassSort>,
    on_sort: Option<Change<GlassSort>>,
    selection: Option<(Rc<Selection>, Change<Selection>)>,
    handle: Option<ScrollHandle>,
    style: StyleRefinement,
}
impl GlassTable {
    pub fn new<E: IntoElement>(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        columns: impl IntoIterator<Item = GlassColumn>,
        rows: usize,
        build: impl Fn(usize, usize, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            columns: columns.into_iter().collect(),
            glass: Glass::regular().rounded(20.),
            rows,
            height: 44.,
            build: Box::new(move |r, c, w, cx| build(r, c, w, cx).into_any_element()),
            key: None,
            sort: None,
            on_sort: None,
            selection: None,
            handle: None,
            style: Default::default(),
        }
    }
    /// Use `Glass::identity()` to embed a table in an existing glass panel.
    pub fn glass(mut self, glass: Glass) -> Self {
        self.glass = glass;
        self
    }
    pub fn row_height(mut self, height: f32) -> Self {
        self.height = height.max(1.);
        self
    }
    pub fn row_key(mut self, key: impl Fn(usize) -> ElementId + 'static) -> Self {
        self.key = Some(Box::new(key));
        self
    }
    pub fn track_scroll(mut self, handle: &ScrollHandle) -> Self {
        self.handle = Some(handle.clone());
        self
    }
    /// Sorting is enabled on headers marked with [GlassColumn::sortable].
    pub fn sort(
        mut self,
        order: Option<GlassSort>,
        change: impl Fn(GlassSort, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.sort = order;
        self.on_sort = Some(Rc::new(change));
        self
    }
    /// Selection refers to indices in the current display order.
    pub fn selection(
        mut self,
        selection: Selection,
        change: impl Fn(Selection, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.selection = Some((Rc::new(selection), Rc::new(change)));
        self
    }
}
impl Styled for GlassTable {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}
// Sample under VirtualGrid's stable cell ID, including when rows are reordered.
#[derive(maui::IntoElement)]
struct CellHighlight(bool);
impl RenderOnce for CellHighlight {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let emphasis = motion::state("selected", self.0, w, cx);
        div()
            .absolute()
            .left_0()
            .top_0()
            .size_full()
            .bg(motion::opacity(GlassTheme::current(w).selected, emphasis))
    }
}

impl GlassTable {
    fn grid(self, viewport: f32, theme: GlassTheme) -> ui::VirtualGrid {
        let rows = self.rows.saturating_add(1);
        let minimum: f32 = self.columns.iter().map(|col| col.width).sum();
        let flexible = self.columns.iter().filter(|col| col.flexible).count();
        let extra = (viewport - minimum).max(0.) / flexible.max(1) as f32;
        let widths = self
            .columns
            .iter()
            .map(|col| {
                px(if col.flexible {
                    col.width + extra
                } else {
                    col.width
                })
            })
            .collect::<Vec<_>>();
        let mut grid = ui::VirtualGrid::new(
            "cells",
            rows,
            px(self.height),
            widths,
            move |r, c, w, cx| {
                let col = &self.columns[c];
                let cell =
                    if r == 0 {
                        let order = self.sort.filter(|v| v.column == c);
                        let header =
                            if let Some(sort) = self.on_sort.clone().filter(|_| col.sortable) {
                                let next = GlassSort {
                                    column: c,
                                    ascending: !order.is_some_and(|v| v.ascending),
                                };
                                ui::pressable(
                                    "title",
                                    Role::ColumnHeader,
                                    col.label.clone(),
                                    false,
                                    move |_, w, cx| sort(next, w, cx),
                                )
                                .hover(|s| s.bg(theme.selected))
                            } else {
                                div()
                                    .id("title")
                                    .role(Role::ColumnHeader)
                                    .aria_label(col.label.clone())
                            };
                        header
                            .bg(theme.separator)
                            .font_weight(maui::FontWeight::SEMIBOLD)
                            .child(div().min_w_0().truncate().child(col.label.clone()))
                            .when_some(order, |el, order| {
                                el.aria_sort_direction(if order.ascending {
                                    SortDirection::Ascending
                                } else {
                                    SortDirection::Descending
                                })
                                .child(if order.ascending { "↑" } else { "↓" })
                            })
                    } else {
                        let index = r - 1;
                        let cell = if let Some((selection, change)) = &self.selection {
                            let selected = selection.contains(index);
                            let change = change.clone();
                            let selection = selection.clone();
                            ui::pressable(
                                "cell",
                                Role::GridCell,
                                col.label.clone(),
                                false,
                                move |_, w, cx| change(selection.choosing(index), w, cx),
                            )
                            .aria_selected(selected)
                            .relative()
                            .child(CellHighlight(selected))
                            .hover(|s| s.bg(theme.separator))
                        } else {
                            div().id("cell").role(Role::Cell)
                        };
                        cell.child((self.build)(index, c, w, cx))
                    };
                cell.aria_row_index(r)
                    .aria_column_index(c)
                    .size_full()
                    .flex()
                    .items_center()
                    .gap(px(5.))
                    .px(px(10.))
                    .when(col.numeric, |el| el.justify_end())
                    .border_b_1()
                    .border_color(theme.separator)
                    .focus_visible(focus)
            },
        )
        .keyboard_navigation(true);
        if let Some(key) = self.key {
            grid = grid.row_key(move |r| {
                if r == 0 {
                    "head".into()
                } else {
                    (key(r - 1), "data").into()
                }
            });
        }
        if let Some(handle) = self.handle {
            grid = grid.track(&handle);
        }
        grid
    }
}
impl RenderOnce for GlassTable {
    fn render(self, w: &mut Window, _: &mut App) -> impl IntoElement {
        let theme = GlassTheme::current(w);
        let rows = self.rows.saturating_add(1);
        let padding = if self.glass.material() == crate::Material::Identity {
            0.
        } else {
            8.
        };
        let mut root = div()
            .id(self.id.clone())
            .role(if self.selection.is_some() {
                Role::Grid
            } else {
                Role::Table
            })
            .aria_label(self.label.clone())
            .aria_row_count(rows)
            .aria_column_count(self.columns.len())
            .text_color(theme.foreground)
            .w_full()
            .h(px((self.height * rows as f32).min(300.) + 2. * padding))
            .flex_none();
        root.style().refine(&self.style);
        root.child(
            GlassSurface::new("background")
                .glass(self.glass)
                .size_full()
                .p(px(padding))
                .child(maui::container_query(move |size, _, _| {
                    self.grid(size.width.into(), theme)
                })),
        )
    }
}
