//! 3F-c: the trace names the alternate screen and the mouse modes a program
//! turns on and off, and nothing else.

use alacritty_terminal::term::TermMode;

use crate::terminal_view::mode_log::mode_changes;

#[test]
fn turning_on_the_alternate_screen_and_sgr_mouse_is_named() {
    let before = TermMode::empty();
    let after = TermMode::ALT_SCREEN | TermMode::SGR_MOUSE;
    assert_eq!(
        mode_changes(before, after),
        "+alternate screen (1049), +SGR mouse (1006)"
    );
}

#[test]
fn turning_a_mode_off_is_named_with_a_minus() {
    let before = TermMode::MOUSE_REPORT_CLICK | TermMode::ALTERNATE_SCROLL;
    let after = TermMode::ALTERNATE_SCROLL;
    assert_eq!(mode_changes(before, after), "-mouse clicks (1000)");
}

#[test]
fn modes_that_are_not_watched_say_nothing() {
    let before = TermMode::empty();
    let after = TermMode::BRACKETED_PASTE | TermMode::APP_CURSOR | TermMode::FOCUS_IN_OUT;
    assert_eq!(mode_changes(before, after), "");
    assert_eq!(mode_changes(after, after), "");
}

// Audit of 3F-c, 9: ⌫ over a selection needs the cursor shown; the trace
// says whether the program hides it.
#[test]
fn hiding_the_cursor_is_named() {
    let shown = TermMode::SHOW_CURSOR;
    assert_eq!(mode_changes(shown, TermMode::empty()), "-cursor shown (25)");
}
