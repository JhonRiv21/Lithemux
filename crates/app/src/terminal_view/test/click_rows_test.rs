//! 3F-e on a real emulator: Claude Code's box with a prompt of two hard
//! rows, the output above and the help below, and a zsh line the terminal
//! wrapped. A plain click turns into ← or →, or into nothing.

use alacritty_terminal::event::VoidListener;
use alacritty_terminal::grid::{Dimensions, Scroll};
use alacritty_terminal::term::{Config, Term};
use alacritty_terminal::vte::ansi::Processor;

use crate::terminal_view::click_rows::arrows_to_click;
use crate::terminal_view::session::GridPoint;

struct Screen;

impl Dimensions for Screen {
    fn total_lines(&self) -> usize {
        8
    }

    fn screen_lines(&self) -> usize {
        8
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

/// Claude Code's screen with the cursor after «favor», on the fourth line.
fn claude_code(extra: &str) -> Term<VoidListener> {
    let border = "─".repeat(24);
    after(&format!(
        "● Listo\r\n{border}\r\n❯ revisa el diseño del\r\n  botón por favor\r\n{border}\r\n  ? for shortcuts\x1b[4;18H{extra}"
    ))
}

/// What a click on `line` and `column` sends, as `TerminalSession` does it.
fn sent(term: &Term<VoidListener>, line: usize, column: usize) -> Option<Vec<u8>> {
    let at = GridPoint {
        line,
        column,
        right_half: false,
    };
    arrows_to_click(term, at)
}

fn lefts(count: usize) -> Vec<u8> {
    b"\x1b[D".repeat(count)
}

fn chars(text: &str) -> usize {
    text.chars().count()
}

#[test]
fn a_click_on_a_word_of_the_first_row_moves_back_to_it() {
    let term = claude_code("");
    // «diseño» starts at column 12 of the third line.
    assert_eq!(
        sent(&term, 2, 12),
        Some(lefts(chars("diseño del") + 1 + chars("botón por favor")))
    );
}

#[test]
fn a_click_on_the_indent_or_the_prompt_sign_lands_on_the_first_letter() {
    let term = claude_code("");
    assert_eq!(sent(&term, 3, 0), Some(lefts(chars("botón por favor"))));
    assert_eq!(
        sent(&term, 2, 0),
        Some(lefts(chars("revisa el diseño del botón por favor")))
    );
}

#[test]
fn with_the_programs_cursor_keys_the_arrows_are_ss3() {
    let term = claude_code("\x1b[?1h");
    assert_eq!(sent(&term, 3, 14), Some(b"\x1bOD".repeat(3)));
}

#[test]
fn a_click_outside_the_box_sends_nothing() {
    let term = claude_code("");
    for (line, column) in [(0, 2), (1, 4), (4, 4), (5, 4), (7, 0)] {
        assert_eq!(sent(&term, line, column), None, "{line}, {column}");
    }
}

#[test]
fn with_the_cursor_hidden_a_click_sends_nothing() {
    let term = claude_code("\x1b[?25l");
    assert_eq!(sent(&term, 2, 12), None);
}

#[test]
fn with_the_view_scrolled_into_the_history_a_click_sends_nothing() {
    let lines: String = (0..20).map(|n| format!("line {n}\r\n")).collect();
    let mut term = after(&format!("{lines}❯ hola mundo"));
    assert!(sent(&term, 7, 2).is_some());
    term.scroll_display(Scroll::Delta(2));
    assert_eq!(sent(&term, 7, 2), None);
}

#[test]
fn a_line_the_terminal_wrapped_counts_no_break() {
    // 24 columns: «% » and 22 letters fill the first row, two go on below.
    let term = after(&format!("% {}", "a".repeat(24)));
    assert_eq!(sent(&term, 0, 5), Some(lefts(24 - 5 + 2)));
}

// Audit of 3F-e, 7, on a real grid: zsh-autosuggestions draws the rest in
// faint letters right of the cursor.
#[test]
fn a_faint_suggestion_right_of_the_cursor_is_not_text() {
    let term = after("% git sta\x1b[2mtus\x1b[0m\x1b[3D");
    assert_eq!(sent(&term, 0, 11), None);
    assert_eq!(sent(&term, 0, 2), Some(lefts(chars("git sta"))));
}

// Audit of 3F-e, 9: after the last column the cursor waits to wrap; it is
// after the last letter, not on it.
#[test]
fn a_cursor_waiting_to_wrap_is_after_the_last_letter() {
    let term = after(&format!("% {}", "a".repeat(22)));
    assert_eq!(sent(&term, 0, 2), Some(lefts(22)));
}
