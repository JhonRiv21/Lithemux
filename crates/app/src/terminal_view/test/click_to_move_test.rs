//! 3F-e: «si oprimo en una parte del texto, me lleve a ella». A plain click
//! inside the prompt sends ← or → until the cursor reaches the clicked
//! character. Indents, «❯ » and wrapped rows count as for ⌫ (D-78).

use crate::terminal_view::click_to_move::{
    Arrows, Click, MOST_ARROWS, MOST_ROWS, arrow_bytes, arrows_for_click, click_moves,
};
use crate::terminal_view::prompt_rows::Row;

/// Characters that take two cells.
const WIDE: [char; 5] = ['日', '本', '語', 'で', 'す'];

/// The columns of the test screen.
const WIDTH: usize = 40;

fn width_of(c: char) -> usize {
    if WIDE.contains(&c) { 2 } else { 1 }
}

/// A row as the terminal shows it: one cell per character, two for a wide
/// one, and blanks up to the width.
fn row(text: &str) -> Row {
    let mut cells = Vec::new();
    let mut column = 0;
    for c in text.chars() {
        cells.push((column, c));
        column += width_of(c);
    }
    while column < WIDTH {
        cells.push((column, ' '));
        column += 1;
    }
    Row {
        cells,
        wrapped: false,
        after_wrap: false,
        dim: Vec::new(),
    }
}

/// The column right after the text of a row.
fn end_of(text: &str) -> usize {
    text.chars().map(width_of).sum()
}

/// The column of the `nth` match of `word` in `text`.
fn column_of(text: &str, word: &str) -> usize {
    let at = text.find(word).unwrap_or(text.len());
    end_of(&text[..at])
}

fn chars(text: &str) -> usize {
    text.chars().count()
}

const FIRST: &str = "❯ corrige esto dos veces y";
const SECOND: &str = "  revisa el resto por favor";

/// The border of Claude Code's box.
fn border() -> Row {
    row(&"─".repeat(WIDTH))
}

/// Jhon's case in Claude Code classic: a prompt of two rows in its box,
/// with the cursor at its end. The prompt is rows 1 and 2.
fn two_rows() -> ([Row; 4], (usize, usize)) {
    (
        [border(), row(FIRST), row(SECOND), border()],
        (2, end_of(SECOND)),
    )
}

// PLAN §3F-e, 3: a click before the cursor sends as many ← as characters.
#[test]
fn a_click_on_a_word_before_the_cursor_moves_left_to_it() {
    let (rows, cursor) = two_rows();
    let click = (1, column_of(FIRST, "veces"));
    assert_eq!(
        arrows_for_click(&rows, cursor, click),
        Some(Arrows::Left(
            chars("veces y") + 1 + chars("revisa el resto por favor")
        ))
    );
}

#[test]
fn a_click_after_the_cursor_moves_right_to_it() {
    let text = "❯ revisa el diseño";
    let rows = [row(text)];
    let cursor = (0, column_of(text, "revisa"));
    let click = (0, column_of(text, "diseño"));
    assert_eq!(
        arrows_for_click(&rows, cursor, click),
        Some(Arrows::Right(chars("revisa el ")))
    );
}

#[test]
fn a_click_on_the_cursor_sends_nothing() {
    let text = "❯ hola mundo";
    let rows = [row(text)];
    let at = (0, column_of(text, "mundo"));
    assert_eq!(arrows_for_click(&rows, at, at), None);
}

// PLAN §3F-e, 3: the indent does not count; each hard break counts one.
#[test]
fn a_click_in_the_indent_lands_on_the_first_letter_of_its_row() {
    let (rows, cursor) = two_rows();
    assert_eq!(
        arrows_for_click(&rows, cursor, (2, 0)),
        Some(Arrows::Left(chars("revisa el resto por favor")))
    );
}

#[test]
fn a_click_on_the_prompt_sign_lands_on_the_first_letter() {
    let (rows, cursor) = two_rows();
    let to_the_start = chars("corrige esto dos veces y") + 1 + chars("revisa el resto por favor");
    for column in [0, 1] {
        assert_eq!(
            arrows_for_click(&rows, cursor, (1, column)),
            Some(Arrows::Left(to_the_start)),
            "column {column}"
        );
    }
}

#[test]
fn a_click_right_of_a_row_lands_at_the_end_of_its_text() {
    let (rows, cursor) = two_rows();
    // Right after «y», before the space Claude Code split the line at.
    assert_eq!(
        arrows_for_click(&rows, cursor, (1, WIDTH - 1)),
        Some(Arrows::Left(1 + chars("revisa el resto por favor")))
    );
}

#[test]
fn a_click_past_the_end_of_the_text_lands_at_the_end() {
    let text = "❯ hola mundo";
    let rows = [row(text)];
    let cursor = (0, column_of(text, "hola"));
    assert_eq!(
        arrows_for_click(&rows, cursor, (0, WIDTH - 1)),
        Some(Arrows::Right(chars("hola mundo")))
    );
}

#[test]
fn a_row_the_terminal_wrapped_is_full_and_its_break_counts_nothing() {
    // zsh: «% » and 38 letters fill the row, three more go on below.
    let mut first = row(&format!("% {}", "a".repeat(38)));
    first.wrapped = true;
    let mut second = row("bbb");
    second.after_wrap = true;
    let rows = [first, second];
    assert_eq!(
        arrows_for_click(&rows, (1, 3), (0, 10)),
        Some(Arrows::Left(30 + 3))
    );
}

#[test]
fn the_blanks_that_open_a_wrapped_row_are_typed_spaces() {
    let mut first = row(&format!("% {}", "a".repeat(38)));
    first.wrapped = true;
    let mut second = row("  bb");
    second.after_wrap = true;
    let rows = [first, second];
    assert_eq!(
        arrows_for_click(&rows, (1, 4), (1, 0)),
        Some(Arrows::Left(4))
    );
}

#[test]
fn wide_and_accented_letters_are_one_arrow_each() {
    let text = "❯ diseño 日本語です";
    let rows = [row(text)];
    let cursor = (0, end_of(text));
    assert_eq!(
        arrows_for_click(&rows, cursor, (0, column_of(text, "diseño"))),
        Some(Arrows::Left(chars("diseño 日本語です")))
    );
    // Either half of a wide letter is that letter.
    let half = column_of(text, "本") + 1;
    assert_eq!(
        arrows_for_click(&rows, cursor, (0, half)),
        Some(Arrows::Left(chars("本語です")))
    );
}

#[test]
fn the_cursor_on_a_new_empty_row_still_counts_its_break() {
    let rows = [border(), row("❯ hola"), row("  ")];
    assert_eq!(
        arrows_for_click(&rows, (2, 2), (1, 2)),
        Some(Arrows::Left(chars("hola") + 1))
    );
}

// PLAN §3F-e, 2: the block is cut at an empty row and at Claude Code's
// border; a click outside it does nothing.
#[test]
fn a_click_outside_the_prompt_box_sends_nothing() {
    let rows = [
        row("total 48"),
        row(""),
        row("● Listo, revisé el diseño"),
        row("────────────────────────────────────────"),
        row("❯ hola mundo"),
        row("────────────────────────────────────────"),
        row("  ? for shortcuts"),
    ];
    let cursor = (4, end_of("❯ hola mundo"));
    for click in [(0, 2), (1, 0), (2, 4), (3, 5), (5, 5), (6, 4)] {
        assert_eq!(arrows_for_click(&rows, cursor, click), None, "{click:?}");
    }
    assert_eq!(
        arrows_for_click(&rows, cursor, (4, 2)),
        Some(Arrows::Left(chars("hola mundo")))
    );
}

#[test]
fn the_output_right_above_a_prompt_sign_is_not_the_prompt() {
    let rows = [row("total 48"), row("❯ hola")];
    assert_eq!(arrows_for_click(&rows, (1, 6), (0, 3)), None);
}

// Audit of 3F-e, 5: in zsh the output of `ls` sits right above the prompt,
// with no empty row between them. Without a box above, the prompt is the
// cursor's row and the rows the terminal wrapped into it.
#[test]
fn the_output_of_ls_right_above_zsh_is_not_the_prompt() {
    let prompt = "% git status";
    let rows = [
        row("Cargo.toml  docs  src"),
        row("README.md   findings"),
        row(prompt),
    ];
    let cursor = (2, end_of(prompt));
    for click in [(0, 0), (0, 5), (1, 3)] {
        assert_eq!(arrows_for_click(&rows, cursor, click), None, "{click:?}");
    }
    assert_eq!(
        arrows_for_click(&rows, cursor, (2, column_of(prompt, "status"))),
        Some(Arrows::Left(chars("status")))
    );
}

#[test]
fn without_a_box_the_rows_wrapped_into_the_cursors_are_the_prompt() {
    let mut first = row(&format!("% {}", "a".repeat(38)));
    first.wrapped = true;
    let mut second = row("bbb");
    second.after_wrap = true;
    let rows = [row("total 48"), first, second];
    assert_eq!(arrows_for_click(&rows, (2, 3), (0, 3)), None);
    assert_eq!(
        arrows_for_click(&rows, (2, 3), (1, 10)),
        Some(Arrows::Left(30 + 3))
    );
}

#[test]
fn a_border_more_than_the_limit_up_is_not_the_box() {
    let mut rows = vec![border(), row("❯ a")];
    rows.extend((0..MOST_ROWS + 10).map(|_| row("  a")));
    let cursor = (rows.len() - 1, 3);
    assert_eq!(arrows_for_click(&rows, cursor, (rows.len() - 2, 2)), None);
    let near = &rows[..MOST_ROWS - 10];
    let cursor = (near.len() - 1, 3);
    assert!(arrows_for_click(near, cursor, (1, 2)).is_some());
}

#[test]
fn one_click_sends_a_bounded_number_of_arrows() {
    let mut rows = vec![border(), row(&format!("❯ {}", "a".repeat(37)))];
    rows.extend((0..200).map(|_| row(&format!("  {}", "a".repeat(37)))));
    let cursor = (rows.len() - 1, 39);
    assert_eq!(
        arrows_for_click(&rows, cursor, (1, 2)),
        Some(Arrows::Left(MOST_ARROWS))
    );
}

// Audit of 3F-e, 7: right of the cursor, a grey suggestion (fish,
// zsh-autosuggestions) ends the text: a click on it must not send → and
// accept it.
#[test]
fn a_click_on_a_grey_suggestion_does_not_accept_it() {
    let typed = "% git sta";
    let suggested = "tus --short";
    let mut first = row(&format!("{typed}{suggested}"));
    first.dim = (end_of(typed)..end_of(typed) + chars(suggested)).collect();
    let rows = [first];
    let cursor = (0, end_of(typed));
    for column in [end_of(typed), end_of(typed) + 4, WIDTH - 1] {
        assert_eq!(
            arrows_for_click(&rows, cursor, (0, column)),
            None,
            "{column}"
        );
    }
    assert_eq!(
        arrows_for_click(&rows, cursor, (0, column_of(typed, "git"))),
        Some(Arrows::Left(chars("git sta")))
    );
}

#[test]
fn a_grey_suggestion_that_goes_on_below_is_not_text_either() {
    let typed = "% git sta";
    let mut first = row(&format!("{typed}{}", "x".repeat(WIDTH - 9)));
    first.wrapped = true;
    first.dim = (end_of(typed)..WIDTH).collect();
    let mut second = row("xxxx");
    second.after_wrap = true;
    second.dim = (0..4).collect();
    let rows = [first, second];
    let cursor = (0, end_of(typed));
    for click in [(1, 0), (1, 2), (1, 30)] {
        assert_eq!(arrows_for_click(&rows, cursor, click), None, "{click:?}");
    }
}

// PLAN §3F-e, 4: only ← and →, as the keyboard sends them.
#[test]
fn the_arrows_are_the_keyboards_left_and_right() {
    assert_eq!(arrow_bytes(Arrows::Left(2), false), b"\x1b[D\x1b[D");
    assert_eq!(arrow_bytes(Arrows::Right(1), false), b"\x1b[C");
    assert_eq!(arrow_bytes(Arrows::Left(1), true), b"\x1bOD");
    assert_eq!(arrow_bytes(Arrows::Right(2), true), b"\x1bOC\x1bOC");
}

#[test]
fn a_click_never_sends_up_or_down() {
    for arrows in [Arrows::Left(3), Arrows::Right(3)] {
        for app_cursor in [false, true] {
            let bytes = arrow_bytes(arrows, app_cursor);
            assert!(!bytes.is_empty());
            assert!(
                !bytes.contains(&b'A') && !bytes.contains(&b'B'),
                "{arrows:?} {app_cursor}"
            );
        }
    }
}

// PLAN §3F-e, 1: only a plain single click without a drag.
#[test]
fn only_a_plain_single_click_moves_the_cursor() {
    let plain = Click {
        count: 1,
        ..Click::default()
    };
    assert!(click_moves(plain));
    for click in [
        Click { count: 2, ..plain },
        Click { count: 3, ..plain },
        Click {
            dragged: true,
            ..plain
        },
        Click {
            modifiers: true,
            ..plain
        },
        Click {
            marked: true,
            ..plain
        },
        Click {
            focusing: true,
            ..plain
        },
    ] {
        assert!(!click_moves(click), "{click:?}");
    }
}
