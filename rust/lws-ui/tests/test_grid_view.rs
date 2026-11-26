//! Unit tests for lws-ui GridView (mirrors C++ grid tests).

#![allow(warnings)]

use lws_core::result::Result as LwsResult;
use lws_ui::grid_view::{Column, GridView, Row, SelectionMode};
use std::cell::RefCell;
use std::rc::Rc;

#[test]
fn grid_view_default_empty() {
    let grid = GridView::new();
    assert_eq!(grid.columns.len(), 0);
    assert_eq!(grid.rows.len(), 0);
    assert_eq!(grid.selection_mode, SelectionMode::None);
    assert!(grid.selected_cell.is_none());
}

#[test]
fn grid_add_column_and_row() {
    let mut grid = GridView::new();
    let col_idx = grid.add_column("Name");
    assert_eq!(col_idx, 0);
    assert_eq!(grid.columns[0].header, "Name");
    let row_idx = grid.add_row();
    assert_eq!(row_idx, 0);
    assert_eq!(grid.rows[0].cells.len(), 1);
}

#[test]
fn grid_add_column_updates_existing_rows() {
    let mut grid = GridView::new();
    grid.add_column("A");
    grid.add_row();
    grid.add_column("B");
    assert_eq!(grid.rows[0].cells.len(), 2);
}

#[test]
fn grid_set_and_get_cell_value() {
    let mut grid = GridView::new();
    grid.add_column("Name");
    grid.add_row();
    assert_eq!(grid.set_cell_value(0, 0, "Zulu"), LwsResult::Success);
    assert_eq!(grid.cell_value(0, 0), Some("Zulu"));
}

#[test]
fn grid_set_cell_value_out_of_bounds() {
    let mut grid = GridView::new();
    grid.add_column("Name");
    assert_eq!(grid.set_cell_value(0, 0, "X"), LwsResult::InvalidArgument);
    grid.add_row();
    assert_eq!(grid.set_cell_value(0, 1, "X"), LwsResult::InvalidArgument);
}

#[test]
fn grid_select_row() {
    let mut grid = GridView::new();
    grid.add_column("Name");
    grid.add_row();
    grid.add_row();
    grid.selection_mode = SelectionMode::Single;
    grid.select_row(1);
    assert_eq!(grid.selected_rows, vec![1]);
    assert_eq!(grid.selected_cell, Some((1, 0)));
}

#[test]
fn grid_select_row_multi_mode() {
    let mut grid = GridView::new();
    grid.add_column("Name");
    grid.add_row();
    grid.add_row();
    grid.selection_mode = SelectionMode::Multi;
    grid.select_row(0);
    grid.select_row(1);
    assert_eq!(grid.selected_rows, vec![0, 1]);
}

#[test]
fn grid_select_row_none_mode() {
    let mut grid = GridView::new();
    grid.add_column("Name");
    grid.add_row();
    grid.selection_mode = SelectionMode::None;
    grid.select_row(0);
    assert!(grid.selected_rows.is_empty());
}

#[test]
fn grid_sort_by() {
    let mut grid = GridView::new();
    grid.add_column("Name");
    grid.add_row();
    grid.add_row();
    grid.set_cell_value(0, 0, "Zulu");
    grid.set_cell_value(1, 0, "Alpha");
    grid.sort_by(0, true);
    assert_eq!(grid.cell_value(0, 0), Some("Alpha"));
    assert_eq!(grid.cell_value(1, 0), Some("Zulu"));
    assert_eq!(grid.sort_column, Some(0));
    assert!(grid.sort_ascending);
}

#[test]
fn grid_sort_by_out_of_bounds() {
    let mut grid = GridView::new();
    grid.add_column("Name");
    grid.sort_by(5, true);
    assert_eq!(grid.sort_column, None);
}

#[test]
fn grid_cell_edit_commit() {
    let mut grid = GridView::new();
    grid.add_column("Name");
    grid.add_row();
    grid.set_cell_value(0, 0, "Zulu");
    grid.start_cell_edit(0, 0);
    assert_eq!(grid.cell_editing, Some((0, 0)));
    grid.edit_buffer = "Alpha".to_string();
    grid.commit_cell_edit();
    assert_eq!(grid.cell_editing, None);
    assert_eq!(grid.cell_value(0, 0), Some("Alpha"));
}

#[test]
fn grid_cell_edit_cancel() {
    let mut grid = GridView::new();
    grid.add_column("Name");
    grid.add_row();
    grid.set_cell_value(0, 0, "Zulu");
    grid.start_cell_edit(0, 0);
    grid.cancel_cell_edit();
    assert_eq!(grid.cell_editing, None);
    assert_eq!(grid.edit_buffer, "");
    assert_eq!(grid.cell_value(0, 0), Some("Zulu"));
}

#[test]
fn grid_on_cell_changed() {
    let mut grid = GridView::new();
    grid.add_column("Name");
    grid.add_row();
    let changes = Rc::new(RefCell::new(Vec::new()));
    let changes_c = Rc::clone(&changes);
    grid.on_cell_changed = Some(Box::new(move |row, col, value| {
        changes_c.borrow_mut().push((row, col, value.to_string()));
    }));
    grid.set_cell_value(0, 0, "New");
    assert_eq!(*changes.borrow(), vec![(0, 0, "New".to_string())]);
}

#[test]
fn grid_desired_size() {
    let mut grid = GridView::new();
    grid.add_column("A");
    grid.add_column("B");
    grid.add_row();
    grid.add_row();
    let size = grid.desired_size();
    assert_eq!(size.x, 200);
    assert_eq!(size.y, 48);
}

#[test]
fn grid_column_defaults() {
    let col = Column::new("Header");
    assert_eq!(col.header, "Header");
    assert_eq!(col.width, 100);
    assert!(col.resizable);
    assert!(col.sortable);
}

#[test]
fn grid_row_defaults() {
    let row = Row::new(3);
    assert_eq!(row.cells.len(), 3);
    for cell in &row.cells {
        assert!(cell.editable);
        assert_eq!(cell.value, "");
    }
}
