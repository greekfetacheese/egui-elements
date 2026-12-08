//! A data-driven table container: a header plus one row per item, with the column extents shared by
//! every line.
//!
//! The table resolves its [`Column`] specs once with [`resolve_columns`], measures a header plus every
//! cell in an invisible sizing pass, and then places the header and every row into the same column
//! bands.
//!
//! # The measure pass
//!
//! Measuring takes two passes on the frame a table first appears (or when the row count, the available
//! space, the column specs or [`Table::key`] change): the first pass measures into a `sizing_pass()`
//! `invisible()` child `Ui` and requests a discard, the second places. The cell and row closures
//! therefore run **twice** on a measuring frame. The measuring `Ui` is invisible and disabled, so no
//! widget can report an interaction from it, but a closure that mutates host state outside a widget
//! response would apply twice.
//!
//! The measuring pass reserves the table's whole footprint — the header plus the rows, or the rows'
//! viewport when the table scrolls — so a host that shrink-wraps around the table (a modal, a card)
//! measures the same height on both passes and does not move on the frame after the cache is
//! invalidated.
//!
//! # `key`
//!
//! The cache sees the row count and the `id_salt`, not the row *content*. Pass something that changes
//! with the content (a page index, a filter hash, a sort order) to [`Table::key`] and the table
//! measures again on the frame that value changes.
//!
//! # Columns and cells
//!
//! An [`Column::Auto`] column is as wide as its widest measured cell in the header or the body; a
//! [`Column::Fr`] column shares the space left over by the fixed and auto columns; a
//! [`Column::Fixed`] column keeps its width. Cells are **not clipped** — chrome such as a button's
//! hover expansion or a badge may paint outside its cell, so budget the gap for it.
//!
//! # Uniform rows
//!
//! Every body row is placed at one height: the tallest cell measured anywhere in the list, so a row
//! whose tallest cell is a `Button` cannot run taller than a text-only row. [`Table::row_height`]
//! pins that height instead of measuring it, and [`Table::row_divider`] draws a rule in the middle of
//! the gap under each row.
//!
//! [`Table::row_frame`] draws every row inside a frame instead — one card per row. The frame's margins
//! join the pitch and inset the cells, so the card never squeezes a row and the header still shares the
//! cells' columns; a cell is still not clipped, so a card's own chrome overhang is the host's to
//! budget.
//!
//! # Sticky header
//!
//! [`Table::scroll`] puts the rows in a vertical [`egui::ScrollArea`] and leaves the header outside
//! it, so the header stays put while the rows scroll. It is still one table: the measure pass covers
//! the whole list, so a [`Column::Auto`] column fits its widest body cell instead of settling on the
//! header's width, and the header and the rows share one set of column extents.
//!
//! # The viewport
//!
//! Only the rows the clip rect shows are laid out, so a table inside a `ScrollArea` — the host's or
//! the table's own — costs its viewport, not its list. The band still spans every row — the space an
//! off-screen row would take is reserved from the cached row height — so the scroll extent and the
//! column extents (measured over the whole list) stay correct. A row that is scrolled out of view
//! costs one height lookup and nothing else; the host needs no API for it, because only the table
//! knows the row heights.
//!
//! # Accessibility
//!
//! The table is one [`Role::Table`] node carrying the row and column counts, the header line and
//! every body row are [`Role::Row`] nodes under it, and every cell is a [`Role::Cell`] (the header's
//! are [`Role::ColumnHeader`]) under its row. A screen reader therefore reads a table of rows rather
//! than a flat run of labels.
//!
//! Each of those nodes is a child `Ui` that claims no space in its parent: the table's and the rows'
//! carry the role and nothing else, the cells' hold their widget. The measuring pass creates none of
//! them, so the sizes it measures are unchanged, and a row the viewport skips has no node at all —
//! it is not laid out.

use std::hash::{DefaultHasher, Hash, Hasher};

use egui::{
   Align, Color32, Id, InnerResponse, Layout, Margin, Rangef, Rect, Response, Role, ScrollArea,
   Sense, Ui, UiBuilder, Vec2, pos2, vec2,
};

use super::solver::{Column, resolve_columns};
use super::state::TableState;
use crate::widgets::Frame;

/// A header-plus-rows table over a slice of data.
///
/// The table measures once, then places on every frame: the header and every row share the same column
/// extents, `Auto` columns fit their widest measured cell, and `Fr` columns share the leftover width.
/// Every row is placed at one height — the tallest measured row, or [`Table::row_height`] — and
/// [`Table::scroll`] keeps the header above a rows-only scroll area.
/// The table is also one node in the accessibility tree, with a row node per row; see the [module
/// docs](self) for the tree, the measure-pass contract and [`Table::key`].
#[must_use = "You should call .show()"]
pub struct Table<'a, T> {
   id: Id,
   rows: &'a [T],
   columns: Vec<Column>,
   gap: Option<f32>,
   row_gap: Option<f32>,
   row_height: Option<f32>,
   row_divider: bool,
   row_frame: Option<Frame>,
   scroll: Option<TableScroll>,
   header_rule: bool,
   key: u64,
}

/// Whether the table is placing its cached sizes or measuring for the first time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
   Placing,
   Measuring,
}

/// The scroll area a [`Table`] puts its rows in, with the header left outside it.
///
/// Pass to [`Table::scroll`]. The default fills the space the table has left and shrinks in height to
/// its rows, so a short list does not leave a blank viewport under the last row.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TableScroll {
   max_height: Option<f32>,
   auto_shrink: [bool; 2],
   content_margin: Option<Margin>,
}

impl TableScroll {
   pub fn new() -> Self {
      Self {
         max_height: None,
         auto_shrink: [false, true],
         content_margin: None,
      }
   }

   /// Cap the viewport's height. Default: the space the table has left when the rows are added.
   pub fn max_height(mut self, max_height: f32) -> Self {
      self.max_height = Some(max_height);
      self
   }

   /// Shrink the viewport to its content on an axis. Default `[false, true]`: fill the width, shrink
   /// the height.
   pub fn auto_shrink(mut self, auto_shrink: [bool; 2]) -> Self {
      self.auto_shrink = auto_shrink;
      self
   }

   /// Pad the rows inside the viewport. The left/right insets also apply to the header band, so the
   /// two bands keep one set of column extents; the top/bottom insets sit between the rows and the
   /// viewport's edges. Default: the installed [`egui::ScrollStyle`]`::content_margin`.
   pub fn content_margin(mut self, content_margin: impl Into<Margin>) -> Self {
      self.content_margin = Some(content_margin.into());
      self
   }
}

impl Default for TableScroll {
   fn default() -> Self {
      Self::new()
   }
}

/// The layout every cell's child `Ui` starts from: left-to-right, vertically centred, not clipped.
fn cell_layout() -> Layout {
   Layout::left_to_right(Align::Center)
}

/// Report `ui`'s own node with `role` in the accessibility tree.
///
/// Every `Ui` is a node there already (a `GenericContainer`, set when the `Ui` was created), so this
/// upgrades the role of that node instead of adding one: what is built inside `ui` afterwards hangs
/// under it, which is what nests the table's rows and their cells.
fn report_role(ui: &Ui, role: Role) {
   ui.ctx().accesskit_node_builder(ui.unique_id(), |node| node.set_role(role));
}

/// Name `ui`'s own node.
///
/// A cell has no name of its own otherwise: ARIA derives a cell's name from its contents, and egui
/// offers no public way to read the widgets a `Ui` added, so the host supplies the text it can see.
fn name_cell(ui: &Ui, name: String) {
   ui.ctx().accesskit_node_builder(ui.unique_id(), |node| node.set_label(name));
}

/// Add a child `Ui` over `rect` as a node of its own with `role`, nested under `parent`.
///
/// The `Ui` claims no space in `parent` — a child `Ui` allocates nothing — and holds no cells, so it
/// cannot change what the table measures or places. Its id is explicit, so a row keeps the same node
/// id from one frame to the next.
fn node_ui(parent: &mut Ui, id: Id, rect: Rect, role: Role) -> Ui {
   let node = parent.new_child(UiBuilder::new().scope_id(id).max_rect(rect));
   report_role(&node, role);
   node
}

/// The height of the whole table band: the header, the pad under it, and every row plus the gaps
/// between them. `row_pitch` is one row's full height, its cells included.
fn band_height(
   has_header: bool,
   header_height: f32,
   header_pad: f32,
   rows: usize,
   row_pitch: f32,
   row_gap: f32,
) -> f32 {
   let mut height = header_height + header_pad;
   if has_header && rows > 0 {
      height += row_gap;
   }
   height += row_pitch * rows as f32;
   if rows > 1 {
      height += row_gap * (rows - 1) as f32;
   }
   height
}

/// The space one row frame adds around that row's cells.
#[derive(Clone, Copy, Debug, Default)]
struct FrameMargin {
   /// Left + right: taken out of the width the columns resolve against, so a card fits the table.
   x: f32,
   /// Top + bottom: added to every row's pitch, so a card pads its cells instead of squeezing them.
   y: f32,
   /// How far a row's cells start from its band's left edge, which is the header's left edge too.
   left: f32,
}

impl FrameMargin {
   /// All zeros for a table with no row frame.
   fn of(row_frame: Option<Frame>) -> Self {
      let Some(frame) = row_frame else {
         return Self::default();
      };
      let margin = frame.total_margin();
      Self {
         x: margin.left + margin.right,
         y: margin.top + margin.bottom,
         left: margin.left,
      }
   }
}

/// Fill `cells` with one rect per column, in column order, starting at `content`'s left edge.
fn place_cells(cells: &mut Vec<Rect>, widths: &[f32], content: Rect, height: f32, gap: f32) {
   cells.clear();
   let mut x = content.min.x;
   for width in widths {
      cells.push(Rect::from_min_size(
         pos2(x, content.min.y),
         vec2(*width, height),
      ));
      x += *width + gap;
   }
}

/// The column a cell call belongs to. A call past the column count is a host bug: it is asserted in
/// debug builds and rendered at the last column's extent instead of panicking.
fn column_index(i: usize, len: usize) -> Option<usize> {
   debug_assert!(
      i < len || len == 0,
      "Table cell {i} is past the {len} configured columns"
   );
   (len > 0).then(|| i.min(len - 1))
}

/// What a cell records while the table measures.
struct Measure<'a> {
   widths: &'a mut [f32],
   height: &'a mut f32,
}

impl<'a, T> Table<'a, T> {
   pub fn new(id_salt: impl Hash + std::fmt::Debug, rows: &'a [T]) -> Self {
      Self {
         id: Id::unique(id_salt),
         rows,
         columns: Vec::new(),
         gap: None,
         row_gap: None,
         row_height: None,
         row_divider: false,
         row_frame: None,
         scroll: None,
         header_rule: false,
         key: 0,
      }
   }

   pub fn columns(mut self, columns: impl IntoIterator<Item = Column>) -> Self {
      self.columns = columns.into_iter().collect();
      self
   }

   /// The gap between columns. Defaults to [`egui::Spacing::item_spacing`]`.x`.
   pub fn gap(mut self, gap: f32) -> Self {
      self.gap = Some(gap);
      self
   }

   /// The gap between rows. Defaults to [`egui::Spacing::item_spacing`]`.y`.
   pub fn row_gap(mut self, row_gap: f32) -> Self {
      self.row_gap = Some(row_gap);
      self
   }

   /// Place every body row at this height. Default: the tallest row measured anywhere in the list, so
   /// all rows share one height.
   ///
   /// Set this to a pixel value when the host wants one pitch regardless of its content, and note that
   /// a cell taller than it is clipped by the column, not by the row.
   pub fn row_height(mut self, row_height: f32) -> Self {
      self.row_height = Some(row_height.max(0.0));
      self
   }

   /// Draw a 1px separator in the middle of the gap under every body row, in the header rule's stroke,
   /// so the space above and below the rule is equal. The last row has no gap under it and gets no
   /// rule. Default: `false`.
   pub fn row_divider(mut self, row_divider: bool) -> Self {
      self.row_divider = row_divider;
      self
   }

   /// Draw every body row inside `frame` — one card per row — instead of a rule or a zebra fill.
   ///
   /// The frame's margins join the row pitch — a row occupies its cells' height plus the margins'
   /// top and bottom — and inset its cells by their left and right, so the columns fit inside the
   /// card and the header keeps sharing their left edge. The card is as wide as the resolved
   /// columns, so a table with no `Fr` column keeps its intrinsic width.
   ///
   /// Takes the crate's own [`Frame`] (hover / selected / gradient fills) or an
   /// [`egui::Frame`](egui::Frame) through `Into`, so a themed card needs no new type.
   ///
   /// Independent of [`Table::row_divider`], which a framed list normally turns off. The frame is
   /// host chrome, not a selection state — [`TableRow::fill`] still paints behind the cells.
   pub fn row_frame(mut self, frame: impl Into<Frame>) -> Self {
      self.row_frame = Some(frame.into());
      self
   }

   /// Put the rows in a vertical [`egui::ScrollArea`], leaving the header above it so it stays put
   /// while the rows scroll. See [`TableScroll`].
   ///
   /// The header and the rows are still one table: the measure pass covers the whole list, so an
   /// `Auto` column fits its widest body cell. Do not also wrap the table in a host `ScrollArea` —
   /// that one would scroll the header too.
   pub fn scroll(mut self, scroll: TableScroll) -> Self {
      self.scroll = Some(scroll);
      self
   }

   /// Draw a 1px separator at the bottom of the header band. Default: `false`.
   ///
   /// The rule reserves one [`egui::Spacing::item_spacing`]`.y` step under the header text and draws
   /// the line there, so it never touches the text's descenders.
   pub fn header_rule(mut self, header_rule: bool) -> Self {
      self.header_rule = header_rule;
      self
   }

   /// Mix a content key into the cache key. See the [module docs](self).
   pub fn key(mut self, key: impl Hash) -> Self {
      let mut hasher = DefaultHasher::new();
      key.hash(&mut hasher);
      self.key = hasher.finish();
      self
   }

   /// Show the table, running `add` against its header and rows.
   ///
   /// `add` runs **twice** on a measuring frame: the table first measures its header and every cell in
   /// an invisible, disabled sizing pass, then places them into shared column extents on the second
   /// pass. Widget responses from the measuring pass cannot report an interaction, but a closure that
   /// mutates host state outside a response would apply twice. Pass [`Table::key`] when the row
   /// *content* changes without changing the row count.
   ///
   /// The header and every row are placed into the same column extents: `Auto` columns fit their
   /// widest measured cell, `Fr` columns share the width left over by the fixed and auto columns, and
   /// `Fixed` columns keep their width.
   ///
   /// Rows outside `ui.clip_rect()` are skipped, which is what makes a table inside a `ScrollArea`
   /// cost its viewport rather than its list — see the [module docs](self).
   pub fn show<R>(
      self,
      ui: &mut Ui,
      add: impl FnOnce(&mut TableUi<'_, '_, T>) -> R,
   ) -> InnerResponse<R> {
      let id = ui.make_persistent_id(self.id);
      let prev = TableState::load(ui.ctx(), id);
      // The header band sits outside the scroll area, so the columns resolve against the width the
      // rows will actually get: the viewport minus a solid scroll bar and the content margin. A
      // floating bar takes nothing by default, which is egui's default style.
      let content_margin = self
         .scroll
         .map(|scroll| scroll.content_margin.unwrap_or(ui.spacing().scroll.content_margin))
         .unwrap_or(Margin::ZERO);
      let scroll_bar = ui.spacing().scroll.allocated_width();
      let avail = if self.scroll.is_some() {
         vec2(
            (ui.available_width()
               - scroll_bar
               - content_margin.left as f32
               - content_margin.right as f32)
               .max(0.0),
            ui.available_height(),
         )
      } else {
         ui.available_size()
      };
      // A row frame insets its cells, so the columns resolve against the card's content width. The
      // margins ride in `avail`, which is also the cache's space key: changing the frame re-measures.
      let row_margin = FrameMargin::of(self.row_frame);
      let avail = vec2((avail.x - row_margin.x).max(0.0), avail.y);

      let gap = self.gap.unwrap_or(ui.spacing().item_spacing.x);
      let row_gap = self.row_gap.unwrap_or(ui.spacing().item_spacing.y);
      let header_pad = if self.header_rule {
         ui.spacing().item_spacing.y
      } else {
         0.0
      };

      let placing = prev.as_ref().is_some_and(|p| {
         p.same_space(avail)
            && p.columns == self.columns
            && p.row_count == self.rows.len()
            && p.key == self.key
      });
      let mode = if placing {
         Mode::Placing
      } else {
         Mode::Measuring
      };
      let widths = if mode == Mode::Measuring {
         vec![0.0; self.columns.len()]
      } else {
         Vec::new()
      };
      let row_height =
         self.row_height.unwrap_or_else(|| prev.as_ref().map_or(0.0, |p| p.row_height));

      let mut table = TableUi {
         ui,
         id,
         data: self.rows,
         columns: self.columns,
         widths,
         scratch: Vec::new(),
         mode,
         prev,
         gap,
         row_gap,
         row_height,
         row_divider: self.row_divider,
         row_frame: self.row_frame,
         content_margin,
         scroll: self.scroll,
         header_rule: self.header_rule,
         header_pad,
         key: self.key,
         avail,
         heights: Vec::new(),
         header_height: 0.0,
         has_header: false,
         band: None,
         rows_rect: None,
         rows_added: false,
         node: None,
      };
      let inner = add(&mut table);
      let response = table.teardown(id, avail);
      InnerResponse { response, inner }
   }
}

/// The per-call state of a [`Table`]; the header and the rows are added through it.
pub struct TableUi<'a, 'ui, T> {
   ui: &'ui mut Ui,
   id: Id,
   data: &'a [T],
   columns: Vec<Column>,
   /// The resolved column extents when placing, the measured natural widths when measuring.
   widths: Vec<f32>,
   /// Reused per-row cell rects.
   scratch: Vec<Rect>,
   mode: Mode,
   prev: Option<TableState>,
   gap: f32,
   row_gap: f32,
   /// The height every body row's cells are placed at: [`Table::row_height`] or the tallest
   /// measured row.
   row_height: f32,
   row_divider: bool,
   /// The card drawn around every body row, when the host asked for one.
   row_frame: Option<Frame>,
   /// The padding inside the table's own scroll viewport; the horizontal part is applied to the
   /// header band too, so the columns stay aligned.
   content_margin: Margin,
   scroll: Option<TableScroll>,
   header_rule: bool,
   /// The gap the header rule reserves under the header text: one `item_spacing.y` step when
   /// `header_rule` is on, `0.0` otherwise.
   header_pad: f32,
   key: u64,
   avail: Vec2,
   heights: Vec<f32>,
   header_height: f32,
   has_header: bool,
   band: Option<(Rect, Response)>,
   /// The rows' viewport when the table owns the scroll area; the table's response spans the header
   /// band and this rect.
   rows_rect: Option<Rect>,
   /// Whether the host added rows this pass. A table that never calls [`TableUi::rows`] keeps the
   /// header-only reservation the measuring pass has always made.
   rows_added: bool,
   /// The table's own node in the accessibility tree, created on the placing pass over the table's
   /// rect. See [`TableUi::table_node`].
   node: Option<Ui>,
}

impl<T> TableUi<'_, '_, T> {
   /// The number of columns this table was built with.
   pub fn columns(&self) -> usize {
      self.columns.len()
   }

   /// The height one body row occupies: its cells plus a row frame's vertical margins.
   fn row_pitch(&self) -> f32 {
      self.row_height + FrameMargin::of(self.row_frame).y
   }

   /// Resolve the cached widths and header height into this pass's extents. Returns the table's
   /// width.
   fn resolve(&mut self) -> f32 {
      let prev = self.prev.as_ref().expect("placing requires a cache");
      let out = resolve_columns(
         &self.columns,
         &prev.widths,
         self.avail.x,
         self.gap,
      );
      self.widths = out.widths;
      self.header_height = prev.header_height;
      out.total
   }

   /// Resolve the cached extents and allocate the header band — or the whole table band when the
   /// table is not scrolling — on the first `header()` or `rows()` call.
   fn ensure_band(&mut self) {
      if self.band.is_some() {
         return;
      }
      let total = self.resolve();
      let margin = FrameMargin::of(self.row_frame);
      let height = if self.scroll.is_some() {
         self.header_height + self.header_pad
      } else {
         band_height(
            self.has_header,
            self.header_height,
            self.header_pad,
            self.data.len(),
            self.row_pitch(),
            self.row_gap,
         )
      };
      let width = if self.scroll.is_some() {
         total + self.content_margin.left as f32 + self.content_margin.right as f32 + margin.x
      } else {
         total + margin.x
      };
      let (rect, response) = self.ui.allocate_exact_size(vec2(width, height), Sense::hover());
      self.band = Some((rect, response));
   }

   /// The table's own node in the accessibility tree: a child `Ui` over the table's rect, reported
   /// as [`Role::Table`] with the row and column counts, and the parent every row's node hangs off.
   ///
   /// The `Ui` claims no space — the band is allocated already — and holds no cells, so it cannot
   /// change what the measuring pass measures or the placing pass places. It is created by the first
   /// of [`TableUi::header`] and [`TableUi::rows`] that places, so `rect` is the table's extent at
   /// that moment, and reused for the rest of the pass.
   fn table_node(&mut self, rect: Rect) -> Id {
      if let Some(node) = &self.node {
         return node.unique_id();
      }
      let scope = self.id.with("table");
      let node = self.ui.new_child(UiBuilder::new().scope_id(scope).max_rect(rect));
      let (rows, columns) = (self.data.len(), self.columns.len());
      node.ctx().accesskit_node_builder(node.unique_id(), |builder| {
         builder.set_role(Role::Table);
         builder.set_row_count(rows);
         builder.set_column_count(columns);
      });
      self.node = Some(node);
      scope
   }

   /// Add the header line. The `i`-th [`TableHeader::cell`] call is column `i`. Add it before
   /// [`TableUi::rows`]: the table band is allocated on the first of those two calls.
   pub fn header(&mut self, add: impl FnOnce(&mut TableHeader<'_>)) {
      self.has_header = true;
      match self.mode {
         Mode::Placing => {
            self.ensure_band();
            let band = self.band.as_ref().expect("the band is allocated above").0;
            let header_height = self.header_height;
            let margin = FrameMargin::of(self.row_frame);
            let mut cells = std::mem::take(&mut self.scratch);
            cells.clear();
            let mut x = band.min.x + self.content_margin.left as f32 + margin.left;
            for width in &self.widths {
               cells.push(Rect::from_min_size(
                  pos2(x, band.min.y),
                  vec2(*width, header_height),
               ));
               x += *width + self.gap;
            }
            if self.header_rule {
               let stroke = self.ui.visuals().widgets.noninteractive.bg_stroke;
               let inset = &self.content_margin;
               let rule = Rangef::new(
                  band.min.x + inset.left as f32,
                  band.max.x - inset.right as f32,
               );
               self.ui.painter().hline(
                  rule,
                  band.min.y + header_height + self.header_pad,
                  stroke,
               );
            }
            // The header line is a row of its own, so the column headers a screen reader steps
            // through hang under a row node instead of straight under the table.
            self.table_node(band);
            let header_node = {
               let parent = self.node.as_mut().expect("the table node is created above");
               let rect = cells.iter().copied().reduce(Rect::union).unwrap_or(band);
               node_ui(parent, self.id.with("header"), rect, Role::Row)
            };
            {
               let mut header = TableHeader {
                  ui: &mut *self.ui,
                  cells: &cells,
                  measure: None,
                  next: 0,
                  node: header_node.unique_id(),
               };
               add(&mut header);
            }
            self.scratch = cells;
         }
         Mode::Measuring => {
            let mut widths = std::mem::take(&mut self.widths);
            let mut height = self.header_height;
            {
               let mut header = TableHeader {
                  ui: &mut *self.ui,
                  cells: &[],
                  measure: Some(Measure {
                     widths: &mut widths,
                     height: &mut height,
                  }),
                  next: 0,
                  // The measuring pass builds no accessibility nodes: its cells are invisible.
                  node: Id::NULL,
               };
               add(&mut header);
            }
            self.widths = widths;
            self.header_height = height;
         }
      }
   }

   /// Add one body row per item. The `i`-th [`TableRow::cell`] call is column `i`; a row that adds
   /// fewer cells than columns leaves the remaining columns empty.
   pub fn rows(&mut self, mut add: impl FnMut(&mut TableRow<'_>, &T)) {
      self.rows_added = true;

      match self.mode {
         Mode::Placing => match self.scroll {
            Some(scroll) => self.rows_scrolling(scroll, &mut add),
            None => {
               self.ensure_band();
               let band = self.band.as_ref().expect("the band is allocated above").0;
               let mut top = band.min.y + self.header_height + self.header_pad;
               if self.has_header {
                  top += self.row_gap;
               }
               self.table_node(band);
               let mut node = self.node.take().expect("the table node is created above");
               let mut placer = RowPlacer {
                  data: self.data,
                  widths: &self.widths,
                  scratch: &mut self.scratch,
                  row_height: self.row_height,
                  row_gap: self.row_gap,
                  gap: self.gap,
                  row_divider: self.row_divider,
                  row_frame: self.row_frame,
                  name: self.id,
               };
               placer.place(
                  &mut *self.ui,
                  &mut node,
                  top,
                  band.min.x,
                  band.width(),
                  &mut add,
               );
               self.node = Some(node);
            }
         },
         Mode::Measuring => {
            let data = self.data;
            let measure_rect = self.ui.available_rect_before_wrap();
            let mut widths = std::mem::take(&mut self.widths);
            for (i, item) in data.iter().enumerate() {
               let mut height = 0.0f32;
               {
                  let mut row = TableRow {
                     ui: &mut *self.ui,
                     cells: &[],
                     measure: Some(Measure {
                        widths: &mut widths,
                        height: &mut height,
                     }),
                     next: 0,
                     rect: measure_rect,
                     index: i,
                     node: Id::NULL,
                  };
                  add(&mut row, item);
               }
               self.heights.push(height);
            }
            self.widths = widths;
         }
      }
   }

   /// Place the rows in the table's own scroll area, under the header `header()` already placed.
   fn rows_scrolling(&mut self, scroll: TableScroll, add: &mut impl FnMut(&mut TableRow<'_>, &T)) {
      self.resolve();
      let content_height = self.content_height();

      // The rows start exactly `row_gap` under the header band, or at the table's top when there is
      // no header. Allocating the scroll area at the cursor would insert `item_spacing.y` instead, so
      // the viewport is placed into a child ui at the rect the table chose.
      let available = self.ui.available_rect_before_wrap();
      let band = self.band.as_ref().map(|(band, _)| *band);
      let top = band.map_or(available.min.y, |band| band.max.y + self.row_gap);
      let viewport = scroll.max_height.unwrap_or_else(|| available.bottom() - top).max(0.0);
      let rect = Rect::from_min_size(
         pos2(available.min.x, top),
         vec2(available.width(), viewport),
      );
      let id = self.id;

      // The table's node covers the header band and the rows viewport it is about to fill.
      self.table_node(band.map_or(rect, |band| band.union(rect)));
      let mut node = self.node.take().expect("the table node is created above");

      let rows_rect = {
         let TableUi {
            ui,
            data,
            widths,
            scratch,
            row_height,
            row_gap,
            gap,
            row_divider,
            row_frame,
            content_margin,
            ..
         } = self;
         let mut placer = RowPlacer {
            data: *data,
            widths: &widths[..],
            scratch,
            row_height: *row_height,
            row_gap: *row_gap,
            gap: *gap,
            row_divider: *row_divider,
            row_frame: *row_frame,
            name: id,
         };
         ui.scope_builder(
            UiBuilder::new().max_rect(rect).layout(Layout::top_down(Align::Min)),
            |ui| {
               ScrollArea::vertical()
                  .id_salt(id.with("rows"))
                  .auto_shrink(scroll.auto_shrink)
                  .max_height(viewport)
                  .content_margin(*content_margin)
                  .show(ui, |ui| {
                     let (band, _) = ui.allocate_exact_size(
                        vec2(ui.available_width(), content_height),
                        Sense::hover(),
                     );
                     placer.place(
                        ui,
                        &mut node,
                        band.min.y,
                        band.min.x,
                        band.width(),
                        add,
                     );
                  })
                  .inner_rect
            },
         )
         .inner
      };
      self.node = Some(node);
      self.rows_rect = Some(rows_rect);
   }

   /// The height of the rows alone, without the header: the scroll area's content extent.
   fn content_height(&self) -> f32 {
      self.content_height_with(self.row_pitch())
   }

   /// [`TableUi::content_height`] at an arbitrary row pitch: the measuring pass has just measured
   /// the rows, and the pitch it measured is not in the cache yet.
   fn content_height_with(&self, pitch: f32) -> f32 {
      let rows = self.data.len();
      let mut height = pitch * rows as f32;
      if rows > 1 {
         height += self.row_gap * (rows - 1) as f32;
      }
      height
   }

   /// The vertical space the table takes when it places, from `top` down: the header band, the gap
   /// under it, then the rows viewport — or the rows themselves when the table does not scroll.
   ///
   /// The measuring pass reserves this instead of the header alone. A host that shrink-wraps
   /// around the table (a modal, a card) sizes itself from what the table allocates on the pass it
   /// is shown in, and the *next* pass anchors to that size: a header-only reservation measures a
   /// host that is much too short, which then visibly grows a frame later. So this mirrors
   /// [`TableUi::rows_scrolling`] and [`TableUi::ensure_band`] exactly.
   fn placed_height(&self, top: f32, bottom: f32, row_height: f32) -> f32 {
      let pitch = row_height + FrameMargin::of(self.row_frame).y;

      let Some(scroll) = self.scroll else {
         return band_height(
            self.has_header,
            self.header_height,
            self.header_pad,
            self.data.len(),
            pitch,
            self.row_gap,
         );
      };

      // Without a header the viewport starts at the table's own top, so there is no gap to add.
      let rows_top = match self.has_header {
         true => top + self.header_height + self.header_pad + self.row_gap,
         false => top,
      };

      let viewport = scroll.max_height.unwrap_or(bottom - rows_top).max(0.0);
      let content = self.content_height_with(pitch)
         + self.content_margin.top as f32
         + self.content_margin.bottom as f32;
      let rows = match scroll.auto_shrink[1] {
         true => viewport.min(content),
         false => viewport,
      };

      rows_top - top + rows
   }

   /// Resolve the column extents, store the cache and return the table's band response.
   fn teardown(mut self, id: Id, avail: Vec2) -> Response {
      let out = resolve_columns(&self.columns, &self.widths, avail.x, self.gap);
      let response = match (self.band.take(), self.rows_rect) {
         (Some((band, _)), Some(rows)) => {
            self.ui.interact(band.union(rows), id.with("band"), Sense::hover())
         }
         (Some((_, response)), None) => response,
         (None, Some(rows)) => self.ui.interact(rows, id.with("band"), Sense::hover()),
         (None, None) => {
            // The measuring pass reserves the table's whole footprint, not just its header: the pass
            // is discarded, but the size a shrink-wrapping host stored from it is what the pass
            // that paints anchors to.
            let measured = self.heights.iter().copied().fold(0.0, f32::max);
            let available = self.ui.available_rect_before_wrap();
            let margin = FrameMargin::of(self.row_frame);

            let height = match self.rows_added {
               true => self.placed_height(available.min.y, available.bottom(), measured),
               false => band_height(
                  self.has_header,
                  self.header_height,
                  self.header_pad,
                  0,
                  self.row_pitch(),
                  self.row_gap,
               ),
            };

            // The rows viewport is placed into the whole width the table was given, so that is what
            // the host sees; a shrinking scroll area only takes its content's width.
            let width = match self.scroll {
               Some(scroll) if !scroll.auto_shrink[0] => available.width(),
               Some(_) => {
                  out.total
                     + self.content_margin.left as f32
                     + self.content_margin.right as f32
                     + margin.x
               }
               None => out.total + margin.x,
            };

            self.ui.allocate_exact_size(vec2(width, height), Sense::hover()).1
         }
      };

      if self.mode == Mode::Measuring {
         let row_height = self.heights.iter().copied().fold(0.0, f32::max);
         let state = TableState {
            columns: self.columns,
            widths: self.widths,
            row_count: self.data.len(),
            row_height,
            header_height: self.header_height,
            key: self.key,
            avail,
         };
         state.store(self.ui.ctx(), id);
         if self.ui.is_visible() {
            self.ui.request_discard("new Table");
         }
      }

      response
   }
}

/// The cached extents one row needs, split out of [`TableUi`] so a scroll area can own the child
/// [`Ui`] while the rows still read the table's cache.
struct RowPlacer<'a, 'x, T> {
   data: &'a [T],
   widths: &'x [f32],
   scratch: &'x mut Vec<Rect>,
   row_height: f32,
   row_gap: f32,
   gap: f32,
   row_divider: bool,
   row_frame: Option<Frame>,
   /// The table's id: every row's node id hangs off it, so a row keeps its node from frame to
   /// frame.
   name: Id,
}

impl<T> RowPlacer<'_, '_, T> {
   /// Stamp every row into a band that starts at `top` / `left`, one node per row under `node` (the
   /// table's own node).
   fn place(
      &mut self,
      ui: &mut Ui,
      node: &mut Ui,
      top: f32,
      left: f32,
      width: f32,
      add: &mut impl FnMut(&mut TableRow<'_>, &T),
   ) {
      let data = self.data;
      let margin = FrameMargin::of(self.row_frame);
      let pitch = self.row_height + margin.y;
      // The cells' own extent, gaps included: a card hugs it, where the band a scroll area hands over
      // is the viewport width and would stretch the card past the columns.
      let content_width =
         self.widths.iter().sum::<f32>() + self.gap * self.widths.len().saturating_sub(1) as f32;
      let band_width = if self.row_frame.is_some() {
         content_width + margin.x
      } else {
         width
      };
      let clip = ui.clip_rect();
      let mut y = top;
      for (i, item) in data.iter().enumerate() {
         let row_band = Rect::from_min_size(pos2(left, y), vec2(band_width, pitch));
         y += pitch + self.row_gap;

         // The band already reserved this row's space, so a row the viewport does not show is
         // skipped rather than placed: no cell is built, no closure runs for it and it gets no
         // accessibility node.
         if !clip.intersects(row_band) {
            continue;
         }

         // The row's own node: a child of the table's node over the row's band, so the cells below
         // hang under their row instead of directly under the table.
         let row_node = node_ui(
            node,
            self.name.with(("row", i)),
            row_band,
            Role::Row,
         );
         let row_node_id = row_node.unique_id();

         let mut cells = std::mem::take(self.scratch);

         match self.row_frame {
            Some(frame) => {
               // The frame owns the row's Ui: it shrinks the band by its own margins and paints
               // behind what it holds, which is exactly the geometry a card needs.
               let mut row_ui = ui.new_child(
                  UiBuilder::new()
                     .max_rect(row_band)
                     .layout(Layout::top_down(Align::Min))
                     .id_salt(("row_frame", i)),
               );
               let widths = self.widths;
               let gap = self.gap;
               let row_height = self.row_height;

               frame.show(&mut row_ui, |ui| {
                  // A frame sizes itself from this Ui's `min_rect`, and a cell's child Ui never grows
                  // it, so the cells' extent is reserved here and the cells are placed inside it.
                  let (content, _) =
                     ui.allocate_exact_size(vec2(content_width, row_height), Sense::hover());
                  place_cells(&mut cells, widths, content, row_height, gap);

                  let mut row = TableRow {
                     ui,
                     cells: &cells,
                     measure: None,
                     next: 0,
                     rect: row_band,
                     index: i,
                     node: row_node_id,
                  };
                  add(&mut row, item);
               });
            }
            None => {
               place_cells(
                  &mut cells,
                  self.widths,
                  row_band,
                  self.row_height,
                  self.gap,
               );

               let mut row = TableRow {
                  ui: &mut *ui,
                  cells: &cells,
                  measure: None,
                  next: 0,
                  rect: row_band,
                  index: i,
                  node: row_node_id,
               };
               add(&mut row, item);
            }
         }

         // The rule sits in the middle of the gap under the row, so the space above and below it is
         // equal. The last row has no gap under it, so it gets no rule.
         if self.row_divider && i + 1 < data.len() {
            let stroke = ui.visuals().widgets.noninteractive.bg_stroke;
            let y = row_band.max.y + self.row_gap * 0.5;
            ui.painter().hline(row_band.x_range(), y, stroke);
         }
         *self.scratch = cells;
      }
   }
}

/// The header line of a [`Table`].
pub struct TableHeader<'a> {
   ui: &'a mut Ui,
   cells: &'a [Rect],
   measure: Option<Measure<'a>>,
   next: usize,
   /// The header row's node in the accessibility tree; its cells hang under it. [`Id::NULL`] on the
   /// measuring pass, which builds no nodes.
   node: Id,
}

impl TableHeader<'_> {
   /// Add one header cell. The cell layout is left-to-right, vertically centred, and not clipped.
   pub fn cell<R>(&mut self, add: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
      self.cell_impl(None, add)
   }

   /// Add one header cell whose node carries `name` as its accessible label.
   ///
   /// Same cell as [`Self::cell`], built from the same content; only the node's name differs. A
   /// reader's table navigation reads it as the column's header.
   pub fn cell_named<R>(
      &mut self,
      name: impl Into<String>,
      add: impl FnOnce(&mut Ui) -> R,
   ) -> InnerResponse<R> {
      self.cell_impl(Some(name.into()), add)
   }

   fn cell_impl<R>(
      &mut self,
      name: Option<String>,
      add: impl FnOnce(&mut Ui) -> R,
   ) -> InnerResponse<R> {
      let i = self.next;
      self.next += 1;

      if let Some(measure) = self.measure.as_mut() {
         let column = column_index(i, measure.widths.len());
         let mut child = self.ui.new_child(
            UiBuilder::new()
               .max_rect(self.ui.available_rect_before_wrap())
               .layout(cell_layout())
               .sizing_pass()
               .invisible(),
         );
         let inner = add(&mut child);
         let measured = child.min_rect();
         if let Some(column) = column {
            measure.widths[column] = measure.widths[column].max(measured.width());
         }
         *measure.height = measure.height.max(measured.height());
         return InnerResponse {
            response: child.response(),
            inner,
         };
      }

      let rect = match column_index(i, self.cells.len()) {
         Some(column) => self.cells[column],
         None => self.ui.available_rect_before_wrap(),
      };
      let mut child = self.ui.new_child(
         UiBuilder::new()
            .max_rect(rect)
            .layout(cell_layout())
            .accessibility_parent(self.node),
      );
      report_role(&child, Role::ColumnHeader);
      if let Some(name) = name {
         name_cell(&child, name);
      }
      let inner = add(&mut child);
      InnerResponse {
         response: child.response(),
         inner,
      }
   }
}

/// One body row of a [`Table`].
pub struct TableRow<'a> {
   ui: &'a mut Ui,
   cells: &'a [Rect],
   measure: Option<Measure<'a>>,
   next: usize,
   rect: Rect,
   index: usize,
   /// The row's node in the accessibility tree; its cells hang under it. [`Id::NULL`] on the
   /// measuring pass, which builds no nodes.
   node: Id,
}

impl TableRow<'_> {
   /// The row's index in the data slice.
   pub fn index(&self) -> usize {
      self.index
   }

   /// The row's band: the table's width and the row's height, which with [`Table::row_frame`]
   /// includes the frame's margins.
   pub fn rect(&self) -> Rect {
      self.rect
   }

   /// Paint the row band immediately, behind whatever the row's cells draw.
   pub fn fill(&mut self, color: Color32) {
      self.ui.painter().rect_filled(self.rect, 0.0, color);
   }

   /// Add one cell. The cell layout is left-to-right, vertically centred, and not clipped.
   pub fn cell<R>(&mut self, add: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
      self.cell_impl(None, add)
   }

   /// Add one cell whose node carries `name` as its accessible label.
   ///
   /// Same cell as [`Self::cell`], built from the same content; only the node's name differs. An
   /// unnamed cell is a bare "cell" to a reader's table navigation, because ARIA's name-from-
   /// contents needs the widgets a `Ui` added, which egui does not expose.
   pub fn cell_named<R>(
      &mut self,
      name: impl Into<String>,
      add: impl FnOnce(&mut Ui) -> R,
   ) -> InnerResponse<R> {
      self.cell_impl(Some(name.into()), add)
   }

   fn cell_impl<R>(
      &mut self,
      name: Option<String>,
      add: impl FnOnce(&mut Ui) -> R,
   ) -> InnerResponse<R> {
      let i = self.next;
      self.next += 1;

      if let Some(measure) = self.measure.as_mut() {
         let column = column_index(i, measure.widths.len());
         let mut child = self.ui.new_child(
            UiBuilder::new()
               .max_rect(self.ui.available_rect_before_wrap())
               .layout(cell_layout())
               .sizing_pass()
               .invisible(),
         );
         let inner = add(&mut child);
         let measured = child.min_rect();
         if let Some(column) = column {
            measure.widths[column] = measure.widths[column].max(measured.width());
         }
         *measure.height = measure.height.max(measured.height());
         return InnerResponse {
            response: child.response(),
            inner,
         };
      }

      let rect = match column_index(i, self.cells.len()) {
         Some(column) => self.cells[column],
         None => self.ui.available_rect_before_wrap(),
      };
      let mut child = self.ui.new_child(
         UiBuilder::new()
            .max_rect(rect)
            .layout(cell_layout())
            .accessibility_parent(self.node),
      );
      report_role(&child, Role::Cell);
      if let Some(name) = name {
         name_cell(&child, name);
      }
      let inner = add(&mut child);
      InnerResponse {
         response: child.response(),
         inner,
      }
   }
}
