//! Audit of 3F-c, 7: the pointer past the grid (its margin, the edge of the
//! pane) still names a cell of the grid, so a mouse report never points
//! outside of it.

use crate::terminal_view::cell_of::cell_of;

const CELL: (f32, f32) = (8.0, 16.0);
const GRID: (u16, u16) = (80, 24);

#[test]
fn a_pointer_on_the_grid_names_its_cell() {
    let at = cell_of((8.0 * 10.0 + 6.0, 16.0 * 3.0 + 1.0), CELL, GRID);
    assert_eq!((at.column, at.line), (10, 3));
    assert!(at.right_half);
}

#[test]
fn a_pointer_past_the_right_or_the_bottom_names_the_last_cell() {
    let at = cell_of((8.0 * 200.0, 16.0 * 100.0), CELL, GRID);
    assert_eq!((at.column, at.line), (79, 23));
}

#[test]
fn a_pointer_before_the_grid_names_the_first_cell() {
    let at = cell_of((-30.0, -5.0), CELL, GRID);
    assert_eq!((at.column, at.line), (0, 0));
}
