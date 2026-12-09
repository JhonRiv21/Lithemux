//! 3F-c, on a real emulator: Claude Code's prompt in two hard rows, and a
//! zsh line the terminal wrapped, selected with the mouse up to the cursor.

use alacritty_terminal::event::VoidListener;
use alacritty_terminal::grid::Dimensions;
use alacritty_terminal::index::{Column, Line, Point, Side};
use alacritty_terminal::selection::{Selection, SelectionType};
use alacritty_terminal::term::{Config, Term};
use alacritty_terminal::vte::ansi::Processor;

use crate::terminal_view::erase_selection::dels_for_selection;
use crate::terminal_view::selection_rows::selection_rows;

struct Screen;

impl Dimensions for Screen {
    fn total_lines(&self) -> usize {
        6
    }

    fn screen_lines(&self) -> usize {
        6
    }

    fn columns(&self) -> usize {
        24
    }
}

fn after(output: &str) -> Term<VoidListener> {
    let mut term = Term::new(Config::default(), &Screen, VoidListener);
    let mut parser: Processor = Processor::new();
    parser.advance(&mut term, output.as_bytes());
    term
}

/// A drag of the mouse from the left half of one cell to the right half of
/// another, as `TerminalSession` makes it.
fn select(term: &mut Term<VoidListener>, from: (i32, usize), to: (i32, usize)) {
    let mut selection = Selection::new(
        SelectionType::Simple,
        Point::new(Line(from.0), Column(from.1)),
        Side::Left,
    );
    selection.update(Point::new(Line(to.0), Column(to.1)), Side::Right);
    term.selection = Some(selection);
}

fn dels(term: &Term<VoidListener>) -> Option<usize> {
    let (rows, selected, cursor) = selection_rows(term)?;
    dels_for_selection(&rows, selected, cursor)
}

#[test]
fn jhons_prompt_of_two_rows_is_erased_whole() {
    let mut term = after("❯ revisa el diseño del\r\n  botón por favor");
    select(&mut term, (0, 2), (1, 16));
    assert_eq!(
        dels(&term),
        Some("revisa el diseño del botón por favor".chars().count())
    );
}

#[test]
fn wide_letters_are_one_del_each_on_a_real_grid() {
    let mut term = after("❯ 日本語");
    select(&mut term, (0, 2), (0, 7));
    assert_eq!(dels(&term), Some(3));
}

#[test]
fn a_line_the_terminal_wrapped_counts_no_break() {
    // 24 columns: «% » and 22 letters fill the first row, two go on below.
    let text = format!("% {}", "a".repeat(24));
    let mut term = after(&text);
    select(&mut term, (0, 2), (1, 1));
    assert_eq!(dels(&term), Some(24));
}

#[test]
fn the_output_above_the_prompt_is_not_erased() {
    let mut term = after("total 48\r\n❯ hola");
    select(&mut term, (0, 0), (0, 4));
    assert_eq!(dels(&term), None);
}

// Audit of 3F-c, 9: with the cursor hidden (DECTCEM off) its place says
// nothing of where the user types: ⌫ does what it always does.
#[test]
fn with_the_cursor_hidden_the_selection_is_not_erased() {
    let mut term = after("❯ hola mundo\x1b[?25l");
    select(&mut term, (0, 7), (0, 11));
    assert_eq!(dels(&term), None);
}

// Audit of 3F-e, 9: a row filled to its last column leaves the cursor
// waiting to wrap, after the last letter: the whole selection is erased.
#[test]
fn a_full_row_with_the_cursor_waiting_to_wrap_is_erased_whole() {
    let mut term = after(&format!("% {}", "a".repeat(22)));
    select(&mut term, (0, 2), (0, 23));
    assert_eq!(dels(&term), Some(22));
}
