//! ⌫ with the text the user typed selected erases all of it (3F-c), as in
//! cmux. The terminal cannot edit the program's line: it sends as many DEL
//! as the selection has characters, and only when the selection ends at
//! the cursor. Without gpui.
//!
//! The rows count as `prompt_rows` says. A DEL too many at the start of a
//! prompt does nothing; one too few leaves letters behind, so when in doubt
//! the count is high.

use super::prompt_rows::{Row, break_counts, characters_between, indent_ends, text_ends};

/// One ⌫ never sends more than this many DEL.
pub const MOST_DELS: usize = 4096;

/// Where the selection starts and ends, as row and column. Row 0 is the
/// first row of `rows`, and the last row of `rows` is where it ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Selected {
    pub start_column: usize,
    pub end_column: usize,
}

/// How many DEL erase the selection, or `None` when ⌫ must do what it
/// always does: the selection does not end at the cursor, or has nothing
/// to erase. `cursor` is its row in `rows` and its column.
pub fn dels_for_selection(
    rows: &[Row],
    selected: Selected,
    cursor: (usize, usize),
) -> Option<usize> {
    let last = rows.len().checked_sub(1)?;
    let (cursor_row, cursor_column) = cursor;
    if cursor_row != last || !ends_at_the_cursor(&rows[last], selected.end_column, cursor_column) {
        return None;
    }
    let mut count = 0;
    for (index, row) in rows.iter().enumerate() {
        // An indent is never erased: it is not the user's (audit of 3F-c, 2).
        let indent = indent_ends(rows, index);
        let from = match index {
            0 => selected.start_column.max(indent),
            _ => indent,
        };
        let until = if index == last {
            cursor_column
        } else {
            text_ends(row)
        };
        count += characters_between(row, from, until);
        if index < last && break_counts(row) {
            count += 1;
        }
    }
    (count > 0).then_some(count.min(MOST_DELS))
}

/// The selection ends on the cursor's cell, on the character before it,
/// or past it over blank cells only.
fn ends_at_the_cursor(row: &Row, end_column: usize, cursor_column: usize) -> bool {
    let before = row
        .cells
        .iter()
        .map(|(column, _)| *column)
        .filter(|column| *column < cursor_column)
        .max();
    if end_column >= cursor_column {
        return row
            .cells
            .iter()
            .all(|(column, c)| !(cursor_column..=end_column).contains(column) || *c == ' ');
    }
    end_column + 1 == cursor_column || before == Some(end_column)
}
