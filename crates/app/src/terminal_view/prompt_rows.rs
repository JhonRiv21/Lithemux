//! How the rows of a prompt hold the text the user typed (D-78, D-83),
//! shared by ⌫ over a selection and the click that moves the cursor.
//! Without gpui.
//!
//! Claude Code draws its prompt in hard rows: a row that goes on below is
//! indented by two spaces, and the space it was split at is gone. So no row
//! counts its indent, and each break of a row counts one. A row the
//! terminal wrapped by itself (zsh) is full and goes on as it is.

/// A row, as the terminal shows it.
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
    /// The columns drawn faint (DIM): a grey suggestion of the shell is
    /// not typed text (D-83).
    pub dim: Vec<usize>,
}

/// The row at `index` goes on from one the terminal wrapped.
pub fn goes_on_from_a_wrap(rows: &[Row], index: usize) -> bool {
    rows[index].after_wrap || (index > 0 && rows[index - 1].wrapped)
}

/// The column where the row's text starts: its indent is not the user's.
/// `usize::MAX` for a row with nothing written.
pub fn indent_ends(rows: &[Row], index: usize) -> usize {
    if goes_on_from_a_wrap(rows, index) {
        0
    } else {
        first_written(&rows[index]).unwrap_or(usize::MAX)
    }
}

/// The column right after the row's text. A full row the terminal wrapped
/// ends at its last column: a space typed there is a character.
pub fn text_ends(row: &Row) -> usize {
    if row.wrapped {
        row.cells.last().map_or(0, |(column, _)| column + 1)
    } else {
        last_written(row).map_or(0, |column| column + 1)
    }
}

/// The characters of the row from column `from` up to, not including,
/// column `until`. A wide one counts once, a combining one not at all.
pub fn characters_between(row: &Row, from: usize, until: usize) -> usize {
    row.cells
        .iter()
        .filter(|(column, _)| (from..until).contains(column))
        .count()
}

/// The break after the row is a character: the row was not wrapped by the
/// terminal.
pub fn break_counts(row: &Row) -> bool {
    !row.wrapped
}

pub fn first_written(row: &Row) -> Option<usize> {
    row.cells
        .iter()
        .find(|(_, c)| *c != ' ')
        .map(|(column, _)| *column)
}

pub fn last_written(row: &Row) -> Option<usize> {
    row.cells
        .iter()
        .rev()
        .find(|(_, c)| *c != ' ')
        .map(|(column, _)| *column)
}
