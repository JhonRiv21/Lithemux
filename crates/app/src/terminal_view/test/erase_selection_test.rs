//! 3F-c: «⌫ con el prompt seleccionado lo borra completo». Only DEL, as
//! many as the selection has characters, and only when it ends at the
//! cursor; in Claude Code the rows after the first are indented two spaces
//! and each break of a row is one character.

use crate::terminal_view::erase_selection::{MOST_DELS, Selected, dels_for_selection};
use crate::terminal_view::prompt_rows::Row;

/// Characters that take two cells.
const WIDE: [char; 3] = ['日', '本', '語'];

/// A row as the terminal shows it: one cell per character, two for a wide
/// one, and blanks up to `width`.
fn row(text: &str, wrapped: bool) -> Row {
    let mut cells = Vec::new();
    let mut column = 0;
    for c in text.chars() {
        cells.push((column, c));
        column += if WIDE.contains(&c) { 2 } else { 1 };
    }
    while column < WIDTH {
        cells.push((column, ' '));
        column += 1;
    }
    Row {
        cells,
        wrapped,
        after_wrap: false,
        dim: Vec::new(),
    }
}

/// The columns of the test screen.
const WIDTH: usize = 40;

/// A row that goes on from one the terminal wrapped.
fn after_a_wrap(mut row: Row) -> Row {
    row.after_wrap = true;
    row
}

/// The column right after the text of a row: where the cursor is.
fn end_of(text: &str) -> usize {
    text.chars()
        .map(|c| if WIDE.contains(&c) { 2 } else { 1 })
        .sum()
}

fn chars(text: &str) -> usize {
    text.chars().count()
}

// Jhon's capture: the prompt of Claude Code in two rows, selected from its
// first letter to the cursor.
#[test]
fn a_prompt_of_two_rows_selected_up_to_the_cursor_is_erased_whole() {
    let first = "❯ revisa el diseño del";
    let second = "  botón por favor";
    let rows = [row(first, false), row(second, false)];
    let cursor = (1, end_of(second));
    let selected = Selected {
        start_column: 2,
        end_column: end_of(second) - 1,
    };
    assert_eq!(
        dels_for_selection(&rows, selected, cursor),
        Some(chars("revisa el diseño del botón por favor"))
    );
}

// Starting on «❯ » or before the prompt only counts more: a DEL too many
// at the start of a prompt does nothing.
#[test]
fn a_selection_from_the_prompt_sign_counts_more_never_fewer() {
    let first = "❯ revisa el diseño del";
    let second = "  botón por favor";
    let rows = [row(first, false), row(second, false)];
    let selected = Selected {
        start_column: 0,
        end_column: end_of(second) - 1,
    };
    let dels = dels_for_selection(&rows, selected, (1, end_of(second))).unwrap();
    assert!(dels >= chars("revisa el diseño del botón por favor"));
}

#[test]
fn a_selection_within_one_row_erases_its_characters() {
    let text = "❯ hola mundo";
    let selected = Selected {
        start_column: 7,
        end_column: 11,
    };
    assert_eq!(
        dels_for_selection(&[row(text, false)], selected, (0, end_of(text))),
        Some(5)
    );
}

// The selection may end on the cursor's cell or on the character before it.
#[test]
fn ending_on_the_cursor_or_just_before_it_is_the_same() {
    let text = "❯ hola mundo";
    let rows = [row(text, false)];
    let on_the_cursor = Selected {
        start_column: 7,
        end_column: end_of(text),
    };
    assert_eq!(
        dels_for_selection(&rows, on_the_cursor, (0, end_of(text))),
        Some(5)
    );
}

// Text of the output above, or text that stops before the cursor: ⌫ does
// what it always does.
#[test]
fn a_selection_that_does_not_end_at_the_cursor_erases_nothing() {
    let output = row("total 48", false);
    let prompt = "❯ hola";
    let rows = [output, row(prompt, false)];
    let in_the_output = Selected {
        start_column: 0,
        end_column: 4,
    };
    assert_eq!(
        dels_for_selection(&rows[..1], in_the_output, (1, end_of(prompt))),
        None
    );
    let text = "❯ hola mundo";
    let before_the_end = Selected {
        start_column: 2,
        end_column: 5,
    };
    assert_eq!(
        dels_for_selection(&[row(text, false)], before_the_end, (0, end_of(text))),
        None
    );
}

// Count by character: an accented letter or a wide one is one DEL each.
#[test]
fn accented_and_wide_letters_are_one_del_each() {
    let text = "❯ canción ñandú";
    let selected = Selected {
        start_column: 2,
        end_column: end_of(text) - 1,
    };
    assert_eq!(
        dels_for_selection(&[row(text, false)], selected, (0, end_of(text))),
        Some(chars("canción ñandú"))
    );
    let wide = "❯ 日本語";
    let selected = Selected {
        start_column: 2,
        end_column: end_of(wide) - 1,
    };
    assert_eq!(
        dels_for_selection(&[row(wide, false)], selected, (0, end_of(wide))),
        Some(3)
    );
}

// Selected from the middle of the text, the count is exact when no word
// was cut by the row break.
#[test]
fn a_selection_from_the_middle_of_the_prompt_is_exact() {
    let first = "❯ revisa el diseño del";
    let second = "  botón por favor";
    let rows = [row(first, false), row(second, false)];
    let selected = Selected {
        start_column: end_of("❯ revisa el "),
        end_column: end_of(second) - 1,
    };
    assert_eq!(
        dels_for_selection(&rows, selected, (1, end_of(second))),
        Some(chars("diseño del botón por favor"))
    );
}

// A row the terminal wrapped by itself (zsh) is full and goes on as it
// is: the break is no character, the next row has no indent, and a space
// typed at the end of the full row is a character (audit of 3F-c, 8).
#[test]
fn a_row_wrapped_by_the_terminal_counts_no_break() {
    let first = format!("% echo {} ", "a".repeat(WIDTH - 8));
    assert_eq!(end_of(&first), WIDTH);
    let second = "bbbb";
    let rows = [row(&first, true), after_a_wrap(row(second, false))];
    let selected = Selected {
        start_column: 2,
        end_column: end_of(second) - 1,
    };
    let typed = format!("echo {} bbbb", "a".repeat(WIDTH - 8));
    assert_eq!(
        dels_for_selection(&rows, selected, (1, end_of(second))),
        Some(chars(&typed))
    );
}

// Audit of 3F-c, 2: a triple click or a drag from the edge over a row that
// goes on below «❯ » takes its indent too; only the letters are erased.
#[test]
fn the_indent_of_a_row_that_goes_on_is_not_erased() {
    let text = "  botón por favor";
    let rows = [row(text, false)];
    for start_column in [0, 1, 2] {
        let selected = Selected {
            start_column,
            end_column: WIDTH - 1,
        };
        assert_eq!(
            dels_for_selection(&rows, selected, (0, end_of(text))),
            Some(chars("botón por favor")),
            "from column {start_column}"
        );
    }
}

// Audit of 3F-c, 2: the same over several rows that all go on from «❯ ».
#[test]
fn a_selection_from_the_edge_of_a_continuation_row_counts_no_indent() {
    let first = "  diseño del";
    let second = "  botón por favor";
    let rows = [row(first, false), row(second, false)];
    let selected = Selected {
        start_column: 0,
        end_column: end_of(second) - 1,
    };
    assert_eq!(
        dels_for_selection(&rows, selected, (1, end_of(second))),
        Some(chars("diseño del botón por favor"))
    );
}

// The leading blanks of a row the terminal wrapped into are typed spaces.
#[test]
fn the_blanks_that_open_a_wrapped_row_are_characters() {
    let text = "  bb";
    let rows = [after_a_wrap(row(text, false))];
    let selected = Selected {
        start_column: 0,
        end_column: end_of(text) - 1,
    };
    assert_eq!(
        dels_for_selection(&rows, selected, (0, end_of(text))),
        Some(4)
    );
}

#[test]
fn one_backspace_sends_a_bounded_number_of_dels() {
    let long = "x".repeat(39);
    let rows: Vec<Row> = (0..300).map(|_| row(&long, false)).collect();
    let selected = Selected {
        start_column: 0,
        end_column: 38,
    };
    assert_eq!(
        dels_for_selection(&rows, selected, (299, 39)),
        Some(MOST_DELS)
    );
}

// Dragging past the end of the text selects blanks after the cursor:
// still the text up to the cursor.
#[test]
fn a_selection_past_the_cursor_over_blanks_ends_at_the_cursor() {
    let text = "❯ hola mundo";
    let selected = Selected {
        start_column: 7,
        end_column: 30,
    };
    assert_eq!(
        dels_for_selection(&[row(text, false)], selected, (0, end_of(text))),
        Some(5)
    );
}
