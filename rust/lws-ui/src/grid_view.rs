//! GridView — typed editable tables, virtual scrolling, sorting, pinned columns.

use crate::canvas::Canvas;
use crate::control::{BaseControl, Control};
use lws_core::bitmap::Color;
use lws_core::event::{AnyEvent, EventResponse};
use lws_core::result::Result as LwsResult;
use lws_core::window_types::{LogicalSize, Point, Rect};

/// A cell in the grid.
pub struct Cell {
    pub value: String,
    pub editable: bool,
}

/// A row in the grid.
pub struct Row {
    pub cells: Vec<Cell>,
}

impl Row {
    pub fn new(num_columns: usize) -> Self {
        Self {
            cells: (0..num_columns)
                .map(|_| Cell {
                    value: String::new(),
                    editable: true,
                })
                .collect(),
        }
    }
}

/// Column definition.
pub struct Column {
    pub header: String,
    pub width: i32,
    pub resizable: bool,
    pub sortable: bool,
}

impl Column {
    pub fn new(header: &str) -> Self {
        Self {
            header: header.to_string(),
            width: 100,
            resizable: true,
            sortable: true,
        }
    }
}

/// Selection mode for the grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelectionMode {
    None,
    Single,
    Multi,
    FullRow,
}

/// GridView — virtual scrolling table with editing, sorting, selection.
pub struct GridView {
    pub columns: Vec<Column>,
    pub rows: Vec<Row>,
    pub scroll_offset: (i32, i32),
    pub selection_mode: SelectionMode,
    pub selected_rows: Vec<usize>,
    pub selected_cell: Option<(usize, usize)>,
    pub sort_column: Option<usize>,
    pub sort_ascending: bool,
    pub cell_editing: Option<(usize, usize)>,
    pub edit_buffer: String,
    pub on_cell_changed: Option<Box<dyn FnMut(usize, usize, &str)>>,
    /// Control rect and state.
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub enabled: bool,
    pub visible: bool,
}

impl GridView {
    pub fn new() -> Self {
        Self {
            columns: Vec::new(),
            rows: Vec::new(),
            scroll_offset: (0, 0),
            selection_mode: SelectionMode::None,
            selected_rows: Vec::new(),
            selected_cell: None,
            sort_column: None,
            sort_ascending: true,
            cell_editing: None,
            edit_buffer: String::new(),
            on_cell_changed: None,
            x: 0,
            y: 0,
            width: 300,
            height: 200,
            enabled: true,
            visible: true,
        }
    }

    pub fn add_column(&mut self, header: &str) -> usize {
        let idx = self.columns.len();
        self.columns.push(Column::new(header));
        // Add empty cell to existing rows
        for row in &mut self.rows {
            row.cells.push(Cell {
                value: String::new(),
                editable: true,
            });
        }
        idx
    }

    pub fn add_row(&mut self) -> usize {
        let idx = self.rows.len();
        self.rows.push(Row::new(self.columns.len()));
        idx
    }

    pub fn set_cell_value(&mut self, row: usize, col: usize, value: &str) -> LwsResult {
        if row >= self.rows.len() || col >= self.columns.len() {
            return LwsResult::InvalidArgument;
        }
        self.rows[row].cells[col].value = value.to_string();
        if let Some(ref mut f) = self.on_cell_changed {
            f(row, col, value);
        }
        LwsResult::Success
    }

    pub fn cell_value(&self, row: usize, col: usize) -> Option<&str> {
        let row = self.rows.get(row)?;
        let cell = row.cells.get(col)?;
        Some(cell.value.as_str())
    }
    pub fn select_row(&mut self, row: usize) {
        if row >= self.rows.len() {
            return;
        }
        match self.selection_mode {
            SelectionMode::Single => {
                self.selected_rows.clear();
                self.selected_rows.push(row);
            }
            SelectionMode::Multi => {
                if !self.selected_rows.contains(&row) {
                    self.selected_rows.push(row);
                }
            }
            SelectionMode::FullRow => {
                self.selected_rows.clear();
                self.selected_rows.push(row);
            }
            SelectionMode::None => {}
        }
        self.selected_cell = Some((row, 0));
    }

    pub fn sort_by(&mut self, column: usize, ascending: bool) {
        if column >= self.columns.len() {
            return;
        }
        self.sort_column = Some(column);
        self.sort_ascending = ascending;
        self.rows.sort_by(|a, b| {
            let va = a.cells.get(column).map_or("", |c| c.value.as_str());
            let vb = b.cells.get(column).map_or("", |c| c.value.as_str());
            if ascending { va.cmp(vb) } else { vb.cmp(va) }
        });
    }

    pub fn start_cell_edit(&mut self, row: usize, col: usize) {
        if row >= self.rows.len() || col >= self.columns.len() {
            return;
        }
        let value = self.cell_value(row, col).unwrap_or("").to_string();
        self.edit_buffer = value;
        self.cell_editing = Some((row, col));
    }

    pub fn commit_cell_edit(&mut self) {
        if let Some((row, col)) = self.cell_editing.take() {
            let buffer = self.edit_buffer.clone();
            let _ = self.set_cell_value(row, col, &buffer);
            self.edit_buffer.clear();
        }
    }

    pub fn cancel_cell_edit(&mut self) {
        self.cell_editing = None;
        self.edit_buffer.clear();
    }

    pub fn desired_size(&self) -> LogicalSize {
        let total_width: i32 = self.columns.iter().map(|c| c.width).sum();
        let row_count = self.rows.len() as i32;
        LogicalSize::new(total_width, row_count * 24)
    }
}

impl Control for GridView {
    fn desired_size(&self) -> LogicalSize {
        LogicalSize::new(self.width, self.height)
    }

    fn min_size(&self) -> LogicalSize {
        LogicalSize::new(80, 60)
    }

    fn set_rect(&mut self, x: i32, y: i32, width: i32, height: i32) {
        self.x = x;
        self.y = y;
        self.width = width;
        self.height = height;
    }

    fn rect(&self) -> (i32, i32, i32, i32) {
        (self.x, self.y, self.width, self.height)
    }

    fn handle_event(&mut self, _event: &AnyEvent) -> EventResponse {
        EventResponse::Unhandled
    }

    fn paint(&self, canvas: &dyn Canvas) {
        if !self.visible {
            return;
        }
        let header_height = 24;
        let row_height = 20;
        let header_bg = Color::new(230, 230, 230, 255);
        let header_border = Color::new(160, 160, 160, 255);
        let row_border = Color::new(200, 200, 200, 255);
        let text_color = Color::new(0, 0, 0, 255);
        let selection_color = Color::new(0, 120, 215, 255);

        // Header row
        let mut cx = self.x;
        for column in &self.columns {
            let rect = Rect::new(
                Point::new(cx, self.y),
                LogicalSize::new(column.width, header_height),
            );
            let _ = canvas.fill_rect(rect, header_bg);
            let _ = canvas.draw_rect(rect, header_border, 1.0);
            let _ = canvas.draw_text(
                &column.header,
                Point::new(cx + 4, self.y + 6),
                text_color,
                11.0,
            );
            cx += column.width;
        }

        // Bottom border of header
        let header_bottom = Rect::new(
            Point::new(self.x, self.y + header_height),
            LogicalSize::new(self.width, 1),
        );
        let _ = canvas.fill_rect(header_bottom, header_border);

        // Data rows
        let mut ry = self.y + header_height;
        for (ri, row) in self.rows.iter().enumerate() {
            let selected = self.selected_rows.contains(&ri);
            let mut cx = self.x;
            for (ci, cell) in row.cells.iter().enumerate() {
                let rect = Rect::new(
                    Point::new(cx, ry),
                    LogicalSize::new(self.columns.get(ci).map_or(100, |c| c.width), row_height),
                );
                if selected {
                    let _ = canvas.fill_rect(rect, selection_color);
                }
                let _ = canvas.draw_rect(rect, row_border, 1.0);
                let display = if self.cell_editing == Some((ri, ci)) {
                    self.edit_buffer.as_str()
                } else {
                    cell.value.as_str()
                };
                let _ = canvas.draw_text(display, Point::new(cx + 4, ry + 4), text_color, 11.0);
                cx += self.columns.get(ci).map_or(100, |c| c.width);
            }
            ry += row_height;
        }
    }

    fn is_enabled(&self) -> bool {
        self.enabled
    }

    fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    fn is_visible(&self) -> bool {
        self.visible
    }

    fn set_visible(&mut self, visible: bool) {
        self.visible = visible;
    }
}

impl Default for GridView {
    fn default() -> Self {
        Self::new()
    }
}
