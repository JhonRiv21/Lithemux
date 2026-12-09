//! Pairs each press of the left button with its release (3F-e, D-83),
//! without gpui. A press the program got gets its release while the
//! program still wants the mouse; a local press may move the cursor with
//! arrows, but only once no second click came in time.

use super::click_to_move::{Click, click_moves};
use super::pointer_policy::{
    LeftPress, PointerModes, Tracking, click_may_move_the_cursor, left_press, left_release,
    pointer_motion,
};

/// A cell as column and line, as reports name it.
pub type Cell = (usize, usize);

/// How long a click waits for a second one before its arrows go out.
pub const DOUBLE_CLICK_WAIT_MS: u64 = 500;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Press {
    pub cell: Cell,
    pub count: usize,
    pub shift: bool,
    /// Any modifier, Shift included.
    pub modifiers: bool,
    /// The press gave the view the keyboard it did not have.
    pub focusing: bool,
}

/// The left button, during a move of the pointer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pointer {
    Held,
    Free,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Pressed {
    /// For the program; empty when there is nothing to send.
    Report(Vec<u8>),
    /// The terminal's own selection starts.
    Select,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Released {
    /// The release of a press the program got; empty when there is
    /// nothing to send.
    Report(Vec<u8>),
    /// The end of a local selection. With a token, the arrows to the click
    /// wait for `arrows_due` with it.
    Local { arrows: Option<u64> },
}

#[derive(Debug, Default)]
pub struct PointerState {
    /// The program got the last press and not yet its release.
    reported: bool,
    /// A local press waiting for its release.
    local: Option<Press>,
    /// The cell of the last report, so a move within it is not reported
    /// again.
    last_reported: Option<Cell>,
    /// Arrows waiting for the double click wait to end, with their token.
    waiting: Option<(u64, Cell)>,
    tokens: u64,
}

impl PointerState {
    pub fn button_down(&mut self, modes: PointerModes, press: Press) -> Pressed {
        // A second click in time: the first one only selects.
        self.waiting = None;
        match left_press(modes, press.shift, press.cell) {
            LeftPress::Report(bytes) => {
                self.reported = true;
                self.local = None;
                self.last_reported = Some(press.cell);
                Pressed::Report(bytes)
            }
            LeftPress::Local => {
                self.reported = false;
                self.local = Some(press);
                Pressed::Select
            }
        }
    }

    /// `dragged`: the local selection is not empty. `marked`: dictation or
    /// an input method has text marked.
    pub fn release(
        &mut self,
        modes: PointerModes,
        cell: Cell,
        dragged: bool,
        marked: bool,
    ) -> Released {
        if let Some(bytes) = self.reported_release(modes, cell) {
            return Released::Report(bytes);
        }
        let Some(press) = self.local.take() else {
            return Released::Local { arrows: None };
        };
        let click = Click {
            count: press.count,
            modifiers: press.modifiers,
            dragged,
            marked,
            focusing: press.focusing,
        };
        if !click_moves(click) || !click_may_move_the_cursor(modes) {
            return Released::Local { arrows: None };
        }
        self.tokens += 1;
        self.waiting = Some((self.tokens, press.cell));
        Released::Local {
            arrows: Some(self.tokens),
        }
    }

    /// The button came up outside the view.
    pub fn release_outside(&mut self, modes: PointerModes, cell: Cell) -> Option<Vec<u8>> {
        self.local = None;
        self.reported_release(modes, cell)
            .filter(|bytes| !bytes.is_empty())
    }

    /// The wait for a second click is over: the cell to move the cursor
    /// to, unless another press came first.
    pub fn arrows_due(&mut self, token: u64) -> Option<Cell> {
        match self.waiting {
            Some((waiting, cell)) if waiting == token => {
                self.waiting = None;
                Some(cell)
            }
            _ => None,
        }
    }

    /// A move of the pointer to `cell`.
    pub fn motion(&mut self, modes: PointerModes, button: Pointer, cell: Cell) -> Option<Vec<u8>> {
        let held = self.reported && button == Pointer::Held;
        let bytes = pointer_motion(modes, held, cell, self.last_reported)?;
        self.last_reported = Some(cell);
        Some(bytes)
    }

    /// The release of a press the program got: nothing to send if it
    /// turned the mouse off since. `None` if it got no press.
    fn reported_release(&mut self, modes: PointerModes, cell: Cell) -> Option<Vec<u8>> {
        if !std::mem::take(&mut self.reported) {
            return None;
        }
        Some(match modes.tracking {
            Tracking::Off => Vec::new(),
            _ => left_release(modes, cell),
        })
    }
}
