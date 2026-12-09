//! 3F-e, audit: each press of the left button is paired with its release.
//! A double or triple click never sends the arrows of its first click; a
//! release goes to the program only while it still wants the mouse; a
//! local press forgets an old reported one.

use alacritty_terminal::event::VoidListener;
use alacritty_terminal::grid::Dimensions;
use alacritty_terminal::index::{Column, Line, Point, Side};
use alacritty_terminal::selection::{Selection, SelectionType};
use alacritty_terminal::term::{Config, Term};
use alacritty_terminal::vte::ansi::Processor;

use crate::terminal_view::erase_selection::dels_for_selection;
use crate::terminal_view::mouse_report::Encoding;
use crate::terminal_view::pointer_policy::{PointerModes, Tracking};
use crate::terminal_view::pointer_state::{Pointer, PointerState, Press, Pressed, Released};
use crate::terminal_view::selection_rows::selection_rows;

const ZSH: PointerModes = PointerModes {
    tracking: Tracking::Off,
    alt_screen: false,
    encoding: Encoding {
        sgr: false,
        utf8: false,
    },
};

const FULLSCREEN: PointerModes = PointerModes {
    tracking: Tracking::Motion,
    alt_screen: true,
    encoding: Encoding {
        sgr: true,
        utf8: false,
    },
};

fn click(count: usize, cell: (usize, usize)) -> Press {
    Press {
        cell,
        count,
        ..Press::default()
    }
}

/// A local click that comes up without a drag: the token its arrows wait
/// with.
fn plain_click(state: &mut PointerState, count: usize, cell: (usize, usize)) -> Option<u64> {
    assert_eq!(state.button_down(ZSH, click(count, cell)), Pressed::Select);
    match state.release(ZSH, cell, count > 1, false) {
        Released::Local { arrows } => arrows,
        other => panic!("a local click came up as {other:?}"),
    }
}

// Audit of 3F-e, 1: the arrows of a single click wait for a second one.
#[test]
fn a_single_click_moves_the_cursor_once_the_wait_is_over() {
    let mut state = PointerState::default();
    let token = plain_click(&mut state, 1, (4, 0)).expect("arrows wait");
    assert_eq!(state.arrows_due(token), Some((4, 0)));
    assert_eq!(state.arrows_due(token), None);
}

#[test]
fn a_second_press_in_time_cancels_the_arrows_of_the_first() {
    let mut state = PointerState::default();
    let first = plain_click(&mut state, 1, (4, 0)).expect("arrows wait");
    assert_eq!(plain_click(&mut state, 2, (4, 0)), None);
    assert_eq!(plain_click(&mut state, 3, (4, 0)), None);
    assert_eq!(state.arrows_due(first), None);
}

struct Screen;

impl Dimensions for Screen {
    fn total_lines(&self) -> usize {
        4
    }

    fn screen_lines(&self) -> usize {
        4
    }

    fn columns(&self) -> usize {
        24
    }
}

// Audit of 3F-e, 1, in zsh: click, then a triple click on «hola», then ⌫
// erases the whole selection, because the cursor never moved.
#[test]
fn click_then_triple_click_then_backspace_erases_the_whole_row() {
    let mut term = Term::new(Config::default(), &Screen, VoidListener);
    let mut parser: Processor = Processor::new();
    parser.advance(&mut term, "% hola".as_bytes());

    let mut state = PointerState::default();
    let first = plain_click(&mut state, 1, (3, 0)).expect("arrows wait");
    plain_click(&mut state, 2, (3, 0));
    plain_click(&mut state, 3, (3, 0));
    assert_eq!(state.arrows_due(first), None, "the cursor must not move");

    let mut selection = Selection::new(
        SelectionType::Lines,
        Point::new(Line(0), Column(3)),
        Side::Left,
    );
    selection.update(Point::new(Line(0), Column(3)), Side::Right);
    term.selection = Some(selection);
    let (rows, selected, cursor) = selection_rows(&term).expect("a selection");
    assert_eq!(
        dels_for_selection(&rows, selected, cursor),
        Some("% hola".chars().count())
    );
}

// Audit of 3F-e, 8: the click that gives a pane the keyboard only gives it.
#[test]
fn the_click_that_focuses_a_pane_does_not_move_its_cursor() {
    let mut state = PointerState::default();
    let press = Press {
        focusing: true,
        ..click(1, (4, 0))
    };
    assert_eq!(state.button_down(ZSH, press), Pressed::Select);
    assert_eq!(
        state.release(ZSH, (4, 0), false, false),
        Released::Local { arrows: None }
    );
}

#[test]
fn the_click_that_focuses_still_reaches_a_program_that_wants_the_mouse() {
    let mut state = PointerState::default();
    let press = Press {
        focusing: true,
        ..click(1, (4, 2))
    };
    assert_eq!(
        state.button_down(FULLSCREEN, press),
        Pressed::Report(b"\x1b[<0;5;3M".to_vec())
    );
    assert_eq!(
        state.release(FULLSCREEN, (4, 2), false, false),
        Released::Report(b"\x1b[<0;5;3m".to_vec())
    );
}

// Audit of 3F-e, 2: fzf or a menu that closes on the press turns the mouse
// off; its release must not land in zsh as text.
#[test]
fn a_release_after_the_program_turned_the_mouse_off_sends_nothing() {
    let mut state = PointerState::default();
    assert!(matches!(
        state.button_down(FULLSCREEN, click(1, (4, 2))),
        Pressed::Report(_)
    ));
    assert_eq!(
        state.release(ZSH, (4, 2), false, false),
        Released::Report(Vec::new())
    );
    // And the next release is a local one again.
    assert_eq!(state.button_down(ZSH, click(2, (4, 2))), Pressed::Select);
    assert_eq!(
        state.release(ZSH, (4, 2), true, false),
        Released::Local { arrows: None }
    );
}

#[test]
fn a_release_outside_after_the_mouse_was_turned_off_sends_nothing() {
    let mut state = PointerState::default();
    state.button_down(FULLSCREEN, click(1, (4, 2)));
    assert_eq!(state.release_outside(ZSH, (4, 2)), None);
}

#[test]
fn a_release_outside_the_view_still_reaches_the_program() {
    let mut state = PointerState::default();
    state.button_down(FULLSCREEN, click(1, (4, 2)));
    assert_eq!(
        state.release_outside(FULLSCREEN, (23, 7)),
        Some(b"\x1b[<0;24;8m".to_vec())
    );
}

// Audit of 3F-e, 4: a reported press whose release never came does not eat
// the release of a Shift selection.
#[test]
fn a_shift_selection_forgets_an_old_reported_press() {
    let mut state = PointerState::default();
    state.button_down(FULLSCREEN, click(1, (4, 2)));
    let shift = Press {
        shift: true,
        modifiers: true,
        ..click(1, (6, 2))
    };
    assert_eq!(state.button_down(FULLSCREEN, shift), Pressed::Select);
    assert_eq!(
        state.release(FULLSCREEN, (9, 2), true, false),
        Released::Local { arrows: None }
    );
}

#[test]
fn a_drag_goes_to_the_program_only_after_a_press_it_got() {
    let mut state = PointerState::default();
    assert_eq!(
        state.motion(FULLSCREEN, Pointer::Held, (6, 2)),
        Some(b"\x1b[<35;7;3M".to_vec()),
        "without a reported press it is a hover"
    );
    state.button_down(FULLSCREEN, click(1, (4, 2)));
    assert_eq!(
        state.motion(FULLSCREEN, Pointer::Held, (5, 2)),
        Some(b"\x1b[<32;6;3M".to_vec())
    );
    assert_eq!(state.motion(FULLSCREEN, Pointer::Held, (5, 2)), None);
}
