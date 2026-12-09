//! A click inside the prompt moves the cursor there (3F-e, D-83). The
//! terminal cannot edit the program's line: it sends ← or → until the
//! cursor reaches the click. Never ↑ or ↓, which open Claude Code's prompt
//! history (H-014, H-016). Without gpui.

use std::cmp::Ordering;

use super::keys::{KeyModes, KeyPress, key_bytes};
use super::prompt_rows::{
    Row, break_counts, characters_between, first_written, goes_on_from_a_wrap, indent_ends,
    text_ends,
};

/// One click never sends more than this many arrows.
pub const MOST_ARROWS: usize = 4096;

/// A prompt this tall is not being edited.
pub const MOST_ROWS: usize = 256;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arrows {
    Left(usize),
    Right(usize),
}

/// What the view knows of the click when the button comes up.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Click {
    pub count: usize,
    pub modifiers: bool,
    /// The selection is not empty: the button went up after a drag.
    pub dragged: bool,
    /// Dictation or an input method has text marked.
    pub marked: bool,
    /// The click gave the view the keyboard it did not have.
    pub focusing: bool,
}

/// Only a plain single click without a drag moves the cursor.
pub fn click_moves(click: Click) -> bool {
    click.count == 1 && !click.modifiers && !click.dragged && !click.marked && !click.focusing
}

/// The arrows that take the cursor to the clicked character, or `None`
/// when nothing is sent. `cursor` and `click` are a row in `rows` and a
/// column.
pub fn arrows_for_click(
    rows: &[Row],
    cursor: (usize, usize),
    click: (usize, usize),
) -> Option<Arrows> {
    let (first, last) = prompt_block(rows, cursor.0)?;
    if !(first..=last).contains(&click.0) {
        return None;
    }
    let from = position(rows, first, cursor, cursor);
    let to = position(rows, first, click, cursor);
    match to.cmp(&from) {
        Ordering::Less => Some(Arrows::Left((from - to).min(MOST_ARROWS))),
        Ordering::Greater => Some(Arrows::Right((to - from).min(MOST_ARROWS))),
        Ordering::Equal => None,
    }
}

/// The bytes of the arrows, as the keyboard's ← and → send them.
pub fn arrow_bytes(arrows: Arrows, app_cursor: bool) -> Vec<u8> {
    let (key, count) = match arrows {
        Arrows::Left(count) => ("left", count),
        Arrows::Right(count) => ("right", count),
    };
    let press = KeyPress {
        key,
        modifiers: Default::default(),
    };
    key_bytes(press, KeyModes { app_cursor })
        .unwrap_or_default()
        .repeat(count)
}

/// The first and last rows of the prompt around the cursor's row (audit
/// of 3F-e, 5). With the border of Claude Code's box above, before an
/// empty row and within the limit, it is the box down to its other border.
/// Otherwise it is the cursor's row and the rows the terminal wrapped into
/// it: the output of a command sits right above zsh's prompt.
fn prompt_block(rows: &[Row], cursor_row: usize) -> Option<(usize, usize)> {
    if cursor_row >= rows.len() {
        return None;
    }
    let (mut first, mut last) = (cursor_row, cursor_row);
    if let Some(border) = border_above(rows, cursor_row) {
        first = border + 1;
        while last - first + 1 < MOST_ROWS
            && last + 1 < rows.len()
            && !is_blank(&rows[last + 1])
            && !is_border(&rows[last + 1])
        {
            last += 1;
        }
        return Some((first, last));
    }
    while last - first + 1 < MOST_ROWS && first > 0 && rows[first - 1].wrapped {
        first -= 1;
    }
    while last - first + 1 < MOST_ROWS && last + 1 < rows.len() && rows[last].wrapped {
        last += 1;
    }
    Some((first, last))
}

/// The border of a box above the cursor's row, before an empty row.
fn border_above(rows: &[Row], cursor_row: usize) -> Option<usize> {
    let lowest = (cursor_row + 1).saturating_sub(MOST_ROWS);
    for index in (lowest..cursor_row).rev() {
        if is_border(&rows[index]) {
            return Some(index);
        }
        if is_blank(&rows[index]) {
            return None;
        }
    }
    None
}

fn is_blank(row: &Row) -> bool {
    row.cells.iter().all(|(_, c)| *c == ' ')
}

/// Only the lines of a box, and at least one.
fn is_border(row: &Row) -> bool {
    !is_blank(row)
        && row
            .cells
            .iter()
            .all(|(_, c)| *c == ' ' || ('\u{2500}'..='\u{257F}').contains(c))
}

/// The column after «❯ », when the row starts with it.
fn after_the_prompt_sign(row: &Row) -> Option<usize> {
    let sign = first_written(row)?;
    let mut cells = row.cells.iter().skip_while(|(column, _)| *column < sign);
    match (cells.next(), cells.next()) {
        (Some((_, '❯')), Some((space, ' '))) => Some(space + 1),
        _ => None,
    }
}

/// Where the row's text starts and ends. The cursor's row holds the
/// cursor, even past its last letter or on a row with none. Right of the
/// cursor, the text ends at a faint cell: a grey suggestion of the shell
/// (audit of 3F-e, 7).
fn span(rows: &[Row], index: usize, cursor: (usize, usize)) -> (usize, usize) {
    let row = &rows[index];
    let mut start = indent_ends(rows, index);
    if let Some(after) = after_the_prompt_sign(row).filter(|_| !goes_on_from_a_wrap(rows, index)) {
        start = after;
    }
    let mut end = text_ends(row);
    if index == cursor.0 {
        start = start.min(cursor.1);
        end = end.max(cursor.1);
    }
    let suggested = row
        .dim
        .iter()
        .find(|column| index > cursor.0 || (index == cursor.0 && **column >= cursor.1));
    if let Some(column) = suggested {
        end = end
            .min(*column)
            .max(if index == cursor.0 { cursor.1 } else { 0 });
    }
    let start = start.min(end);
    (start, end)
}

/// How many characters of the prompt come before the one at `at`. A click
/// in the indent or on «❯ » is the row's first letter, and one past its
/// text is the end of that text.
fn position(rows: &[Row], first: usize, at: (usize, usize), cursor: (usize, usize)) -> usize {
    let mut count = 0;
    for index in first..at.0 {
        let (start, end) = span(rows, index, cursor);
        count += characters_between(&rows[index], start, end);
        if break_counts(&rows[index]) {
            count += 1;
        }
    }
    let row = &rows[at.0];
    let (start, end) = span(rows, at.0, cursor);
    let column = at.1.clamp(start, end);
    // Either half of a wide letter is that letter.
    let letter = row
        .cells
        .iter()
        .map(|(column, _)| *column)
        .filter(|cell| *cell <= column)
        .max()
        .map_or(start, |cell| cell.max(start));
    let until = if column >= end { end } else { letter };
    count + characters_between(row, start, until)
}
