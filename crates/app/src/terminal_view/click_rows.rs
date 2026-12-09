//! The rows around the cursor, as `click_to_move` reads them (3F-e).

use alacritty_terminal::grid::Dimensions;
use alacritty_terminal::term::{Term, TermMode};

use super::click_to_move::{MOST_ROWS, arrow_bytes, arrows_for_click};
use super::prompt_rows::Row;
use super::selection_rows::{cursor_column, row_at};
use super::session::GridPoint;

/// The ← or → that take the cursor to a click in the prompt, with the
/// cursor keys the program asked for.
pub(super) fn arrows_to_click<T>(term: &Term<T>, at: GridPoint) -> Option<Vec<u8>> {
    let read = click_rows(term, at)?;
    let arrows = arrows_for_click(&read.rows, read.cursor, read.click)?;
    Some(arrow_bytes(
        arrows,
        term.mode().contains(TermMode::APP_CURSOR),
    ))
}

/// The cursor and the click are a row among `rows` and a column.
struct ClickRows {
    rows: Vec<Row>,
    cursor: (usize, usize),
    click: (usize, usize),
}

/// The rows a prompt around the cursor can span. `None` with the cursor hidden
/// or the view scrolled into the history: then a click moves nothing.
fn click_rows<T>(term: &Term<T>, click: GridPoint) -> Option<ClickRows> {
    if !term.mode().contains(TermMode::SHOW_CURSOR) || term.grid().display_offset() != 0 {
        return None;
    }
    let cursor = term.grid().cursor.point;
    let reach = i32::try_from(MOST_ROWS).ok()? - 1;
    let first = (cursor.line.0 - reach).max(term.topmost_line().0);
    let last = (cursor.line.0 + reach).min(term.bottommost_line().0);
    // Not scrolled: the line on screen is the line of the grid.
    let click_line = i32::try_from(click.line).ok()?;
    if !(first..=last).contains(&click_line) {
        return None;
    }
    let rows = (first..=last).map(|line| row_at(term, line)).collect();
    let row_of = |line: i32| usize::try_from(line - first).ok();
    Some(ClickRows {
        rows,
        cursor: (row_of(cursor.line.0)?, cursor_column(term)),
        click: (row_of(click_line)?, click.column),
    })
}
