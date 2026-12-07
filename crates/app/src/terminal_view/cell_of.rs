//! The cell under the pointer, without gpui.

use super::session::GridPoint;

/// `offset` is the pointer from the grid's top left corner, `cell` the size
/// of a cell in points and `grid` the columns and lines. Past the grid it
/// is the nearest cell of it (audit of 3F-c, 7).
pub fn cell_of(offset: (f32, f32), cell: (f32, f32), grid: (u16, u16)) -> GridPoint {
    let x = offset.0.max(0.0);
    let y = offset.1.max(0.0);
    let column = x / cell.0;
    let last_column = usize::from(grid.0.max(1) - 1);
    let last_line = usize::from(grid.1.max(1) - 1);
    GridPoint {
        line: ((y / cell.1) as usize).min(last_line),
        column: (column as usize).min(last_column),
        right_half: column.fract() > 0.5,
    }
}
