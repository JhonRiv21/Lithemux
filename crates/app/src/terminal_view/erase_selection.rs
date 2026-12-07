//! ⌫ with the text the user typed selected erases all of it (3F-c), as in
//! cmux. The terminal cannot edit the program's line: it sends as many DEL
//! as the selection has characters, and only when the selection ends at
//! the cursor. Without gpui.
//!
//! Claude Code draws its prompt in hard rows: a row that goes on below is
//! indented by two spaces, and the space it was split at is gone. So no row
//! counts its indent, and each break of a row counts one. A row the
//! terminal wrapped by itself (zsh) is full and goes on as it is.
//! A DEL too many at the start of a prompt does nothing; one too few
//! leaves letters behind, so when in doubt the count is high.

/// One ⌫ never sends more than this many DEL.
pub const MOST_DELS: usize = 4096;

/// A row of the selection, as the terminal shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    /// Each character with its column; blank cells are spaces. A wide
    /// character is one entry, at its first cell.
    pub cells: Vec<(usize, char)>,
    /// The terminal wrapped it into the next row: that break is no
    /// character, and the next row has no indent.
    pub wrapped: bool,
    /// It goes on from a row the terminal wrapped: its leading blanks are
    /// typed spaces, not an indent.
    pub after_wrap: bool,
}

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
        let after_wrap = row.after_wrap || (index > 0 && rows[index - 1].wrapped);
        // An indent is never erased: it is not the user's (audit of 3F-c, 2).
        let indent_ends = if after_wrap {
            0
        } else {
            first_written(row).unwrap_or(usize::MAX)
        };
        let from = match index {
            0 => selected.start_column.max(indent_ends),
            _ => indent_ends,
        };
        let until = if index == last {
            cursor_column
        } else if row.wrapped {
            // A full row: a space typed at its end is a character.
            row.cells.last().map_or(0, |(column, _)| column + 1)
        } else {
            last_written(row).map_or(0, |column| column + 1)
        };
        count += row
            .cells
            .iter()
            .filter(|(column, _)| (from..until).contains(column))
            .count();
        if index < last && !row.wrapped {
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

fn first_written(row: &Row) -> Option<usize> {
    row.cells
        .iter()
        .find(|(_, c)| *c != ' ')
        .map(|(column, _)| *column)
}

fn last_written(row: &Row) -> Option<usize> {
    row.cells
        .iter()
        .rev()
        .find(|(_, c)| *c != ' ')
        .map(|(column, _)| *column)
}
