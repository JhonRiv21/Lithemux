//! What the left button does in a terminal (3F-e, D-83), without gpui. A
//! program that asked for the mouse gets the clicks, as xterm and Ghostty
//! send them; Shift keeps the local selection. Never keys (H-014).

use super::mouse_report::{Encoding, press_report, release_report};

/// The left button, a move with it held, and a move without a button, as
/// xterm numbers them.
const LEFT: u32 = 0;
const DRAG: u32 = 32 + LEFT;
const HOVER: u32 = 35;

/// The mouse reports the program asked for.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Tracking {
    #[default]
    Off,
    /// 1000: presses and releases.
    Clicks,
    /// 1002: also moves with a button held.
    Drags,
    /// 1003: also moves without a button.
    Motion,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PointerModes {
    pub tracking: Tracking,
    pub alt_screen: bool,
    pub encoding: Encoding,
}

/// What a press of the left button does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LeftPress {
    /// The program gets it.
    Report(Vec<u8>),
    /// The terminal's own selection.
    Local,
}

pub fn left_press(modes: PointerModes, shift: bool, cell: (usize, usize)) -> LeftPress {
    if modes.tracking == Tracking::Off || shift {
        return LeftPress::Local;
    }
    LeftPress::Report(press_report(LEFT, modes.encoding, cell).unwrap_or_default())
}

/// The release of a press the program got.
pub fn left_release(modes: PointerModes, cell: (usize, usize)) -> Vec<u8> {
    release_report(LEFT, modes.encoding, cell).unwrap_or_default()
}

/// A move of the pointer to `cell`. `held` says the program got the press
/// and the button is still down; `last` is the cell of the last report.
pub fn pointer_motion(
    modes: PointerModes,
    held: bool,
    cell: (usize, usize),
    last: Option<(usize, usize)>,
) -> Option<Vec<u8>> {
    if last == Some(cell) {
        return None;
    }
    let button = match (modes.tracking, held) {
        (Tracking::Drags | Tracking::Motion, true) => DRAG,
        (Tracking::Motion, false) => HOVER,
        _ => return None,
    };
    press_report(button, modes.encoding, cell)
}

/// A plain click may move the cursor with arrows (D-83): only for a
/// program that did not ask for the mouse, on the normal screen.
pub fn click_may_move_the_cursor(modes: PointerModes) -> bool {
    modes.tracking == Tracking::Off && !modes.alt_screen
}
