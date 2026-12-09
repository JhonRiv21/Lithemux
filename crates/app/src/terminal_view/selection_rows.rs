//! The rows of the selection, as `erase_selection` reads them (3F-c).

use alacritty_terminal::grid::Dimensions;
use alacritty_terminal::index::{Column, Line};
use alacritty_terminal::term::cell::Flags;
use alacritty_terminal::term::{Term, TermMode};

use super::erase_selection::Selected;
use super::prompt_rows::Row;

/// A selection this tall is not a prompt being edited.
const MOST_ROWS: i32 = 256;

/// The selected rows, where the selection starts and ends, and the cursor
/// as its row among them and its column. `None` without a selection, for
/// a block one, for one too tall, or with the cursor hidden.
pub(super) fn selection_rows<T>(term: &Term<T>) -> Option<(Vec<Row>, Selected, (usize, usize))> {
    // A hidden cursor is not where the user types (audit of 3F-c, 9).
    if !term.mode().contains(TermMode::SHOW_CURSOR) {
        return None;
    }
    let range = term.selection.as_ref()?.to_range(term)?;
    let (first, last) = (range.start.line.0, range.end.line.0);
    if range.is_block || last - first >= MOST_ROWS {
        return None;
    }
    let rows = (first..=last).map(|line| row_at(term, line)).collect();
    let cursor = term.grid().cursor.point;
    let cursor_row = usize::try_from(cursor.line.0 - first).ok()?;
    let cursor_column = cursor_column(term);
    let selected = Selected {
        start_column: range.start.column.0,
        end_column: range.end.column.0,
    };
    Some((rows, selected, (cursor_row, cursor_column)))
}

/// The cursor's column. Past the last column it waits to wrap: it is after
/// the last letter, not on it (audit of 3F-e, 9).
pub(super) fn cursor_column<T>(term: &Term<T>) -> usize {
    let cursor = &term.grid().cursor;
    cursor.point.column.0 + usize::from(cursor.input_needs_wrap)
}

/// The row at `line` of the grid, as the prompt rules read it.
pub(super) fn row_at<T>(term: &Term<T>, line: i32) -> Row {
    let columns = term.columns();
    let row = &term.grid()[Line(line)];
    let cells = (0..columns)
        .filter_map(|column| {
            let cell = &row[Column(column)];
            let spacer = cell
                .flags
                .intersects(Flags::WIDE_CHAR_SPACER | Flags::LEADING_WIDE_CHAR_SPACER);
            (!spacer).then_some((column, cell.c))
        })
        .collect();
    let wrapped = columns > 0 && row[Column(columns - 1)].flags.contains(Flags::WRAPLINE);
    let after_wrap = line > term.topmost_line().0
        && term.grid()[Line(line - 1)][Column(columns - 1)]
            .flags
            .contains(Flags::WRAPLINE);
    let dim = (0..columns)
        .filter(|column| row[Column(*column)].flags.contains(Flags::DIM))
        .collect();
    Row {
        cells,
        wrapped,
        after_wrap,
        dim,
    }
}
