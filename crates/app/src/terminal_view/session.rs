//! A running terminal: the emulator grid plus the process that feeds it.

use std::cell::Cell;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::thread;

use alacritty_terminal::grid::{Dimensions, Scroll};
use alacritty_terminal::index::{Column, Line, Point, Side};
use alacritty_terminal::selection::{Selection, SelectionType};
use alacritty_terminal::sync::FairMutex;
use alacritty_terminal::term::{Term, TermMode, viewport_to_point};

use super::emulator::{Emulator, TermDimensions};
use super::erase_selection::dels_for_selection;
use super::error::TerminalError;
use super::grid::{GridSnapshot, snapshot};
use super::keys::{KeyModes, KeyPress, key_bytes};
use super::paste::paste_bytes;
use super::pty::{GridSize, PtyProcess, PtyStreams, ShellCommand};
use super::pump::{end_stalled_syncs, read_output, write_input};
use super::selection_rows::selection_rows;
use super::wheel::WheelModes;

/// A one-column grid makes alacritty's reflow of wide characters run away.
const MIN_COLUMNS: u16 = 2;
const FOCUS_IN: &[u8] = b"\x1b[I";
const FOCUS_OUT: &[u8] = b"\x1b[O";

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SessionModes {
    pub app_cursor: bool,
    pub bracketed_paste: bool,
    pub focus_events: bool,
    /// What the wheel does depends on these (3F-c).
    pub wheel: WheelModes,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GridPoint {
    pub line: usize,
    pub column: usize,
    /// The pointer is on the right half of the cell.
    pub right_half: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelectionKind {
    Cells,
    Words,
    Lines,
}

fn normalized(size: GridSize) -> GridSize {
    GridSize {
        columns: size.columns.max(MIN_COLUMNS),
        lines: size.lines.max(1),
        ..size
    }
}

pub struct TerminalSession {
    emulator: Arc<FairMutex<Emulator>>,
    input: mpsc::Sender<Vec<u8>>,
    pty: PtyProcess,
    exited: Arc<AtomicBool>,
    size: Cell<GridSize>,
}

impl TerminalSession {
    /// The receiver gets a message whenever there is something new to paint.
    pub fn spawn(
        command: &ShellCommand,
        size: GridSize,
    ) -> Result<(Self, async_channel::Receiver<()>), TerminalError> {
        Self::spawn_observed(command, size, Box::new(|| {}))
    }

    /// Like `spawn`; `on_exit` runs, on another thread, once the program and
    /// whatever it left in its process group are gone.
    pub fn spawn_observed(
        command: &ShellCommand,
        size: GridSize,
        on_exit: Box<dyn FnOnce() + Send>,
    ) -> Result<(Self, async_channel::Receiver<()>), TerminalError> {
        let size = normalized(size);
        let (pty, streams) = PtyProcess::spawn(command, size, on_exit)?;
        let PtyStreams { reader, writer } = streams;
        let (input, pending_input) = mpsc::channel();
        let (wake, wakes) = async_channel::bounded(1);
        let (sync_deadline, sync_deadlines) = mpsc::channel();
        let emulator = Arc::new(FairMutex::new(Emulator::new(size, input.clone())));
        let exited = Arc::new(AtomicBool::new(false));

        thread::spawn(move || write_input(writer, pending_input));
        thread::spawn({
            let emulator = Arc::clone(&emulator);
            let wake = wake.clone();
            move || end_stalled_syncs(&sync_deadlines, &emulator, &wake)
        });
        thread::spawn({
            let emulator = Arc::clone(&emulator);
            let exited = Arc::clone(&exited);
            move || {
                read_output(reader, &emulator, &wake, &sync_deadline);
                exited.store(true, Ordering::Release);
                let _ = wake.try_send(());
            }
        });

        Ok((
            Self {
                emulator,
                input,
                pty,
                exited,
                size: Cell::new(size),
            },
            wakes,
        ))
    }

    pub fn write(&self, bytes: Vec<u8>) {
        if !bytes.is_empty() {
            let _ = self.input.send(bytes);
        }
    }

    pub fn size(&self) -> GridSize {
        self.size.get()
    }

    /// The pid of the program, while it is known.
    pub fn process_id(&self) -> Option<u32> {
        self.pty.process_id()
    }

    /// Whether the program and everything it left in its group have ended.
    pub fn process_is_gone(&self) -> bool {
        self.pty.is_gone()
    }

    /// Ends the program: a hangup for its whole group, then a kill for
    /// whatever ignored it. The screen stays readable.
    pub fn terminate(&self) {
        self.pty.hang_up();
    }

    /// Like `terminate`, giving the program `grace` to leave by itself: for
    /// a program that has something to save on its way out.
    pub fn terminate_within(&self, grace: std::time::Duration) {
        self.pty.hang_up_within(grace);
    }

    /// Kills the program and what it left, at once.
    pub fn kill_now(&self) {
        self.pty.kill_now();
    }

    /// Typed text or a paste, as the program asked to receive pastes.
    pub fn paste(&self, text: &str) {
        self.write(paste_bytes(text, self.modes().bracketed_paste));
    }

    /// Sends the key if it is one the program handles; text keys are not.
    pub fn press(&self, press: KeyPress<'_>) -> bool {
        let modes = KeyModes {
            app_cursor: self.modes().app_cursor,
        };
        let Some(bytes) = key_bytes(press, modes) else {
            return false;
        };
        self.write(bytes);
        true
    }

    /// Tells the program the view gained or lost focus, if it asked to know.
    pub fn report_focus(&self, focused: bool) {
        if self.modes().focus_events {
            let sequence = if focused { FOCUS_IN } else { FOCUS_OUT };
            self.write(sequence.to_vec());
        }
    }

    pub fn resize(&self, size: GridSize) {
        let size = normalized(size);
        if size == self.size.get() {
            return;
        }
        self.size.set(size);
        self.emulator.lock().term.resize(TermDimensions::from(size));
        self.pty.resize(size);
    }

    pub fn has_exited(&self) -> bool {
        self.exited.load(Ordering::Acquire)
    }

    pub fn snapshot(&self) -> GridSnapshot {
        snapshot(&self.emulator.lock().term)
    }

    pub fn modes(&self) -> SessionModes {
        let mode = *self.emulator.lock().term.mode();
        SessionModes {
            app_cursor: mode.contains(TermMode::APP_CURSOR),
            bracketed_paste: mode.contains(TermMode::BRACKETED_PASTE),
            focus_events: mode.contains(TermMode::FOCUS_IN_OUT),
            wheel: WheelModes {
                alt_screen: mode.contains(TermMode::ALT_SCREEN),
                mouse_report: mode.intersects(TermMode::MOUSE_MODE),
                sgr: mode.contains(TermMode::SGR_MOUSE),
                utf8: mode.contains(TermMode::UTF8_MOUSE),
            },
        }
    }

    /// Positive moves towards older output.
    pub fn scroll(&self, lines: i32) {
        self.emulator
            .lock()
            .term
            .scroll_display(Scroll::Delta(lines));
    }

    pub fn scroll_to_bottom(&self) {
        self.emulator.lock().term.scroll_display(Scroll::Bottom);
    }

    pub fn start_selection(&self, kind: SelectionKind, at: GridPoint) {
        let term = &mut self.emulator.lock().term;
        let (point, side) = locate(term, at);
        let kind = match kind {
            SelectionKind::Cells => SelectionType::Simple,
            SelectionKind::Words => SelectionType::Semantic,
            SelectionKind::Lines => SelectionType::Lines,
        };
        term.selection = Some(Selection::new(kind, point, side));
    }

    pub fn extend_selection(&self, to: GridPoint) {
        let term = &mut self.emulator.lock().term;
        let (point, side) = locate(term, to);
        if let Some(selection) = term.selection.as_mut() {
            selection.update(point, side);
        }
    }

    pub fn clear_selection(&self) {
        self.emulator.lock().term.selection = None;
    }

    /// How many DEL erase the selection with ⌫ (3F-c), if it ends at the
    /// cursor.
    pub fn dels_to_erase_selection(&self) -> Option<usize> {
        let term = &self.emulator.lock().term;
        let (rows, selected, cursor) = selection_rows(term)?;
        dels_for_selection(&rows, selected, cursor)
    }

    pub fn selected_text(&self) -> Option<String> {
        self.emulator
            .lock()
            .term
            .selection_to_string()
            .filter(|text| !text.is_empty())
    }
}

fn locate<T>(term: &Term<T>, at: GridPoint) -> (Point, Side) {
    let line = at.line.min(term.screen_lines().saturating_sub(1));
    let column = at.column.min(term.columns().saturating_sub(1));
    let point = viewport_to_point(
        term.grid().display_offset(),
        Point::new(line, Column(column)),
    );
    let side = if at.right_half {
        Side::Right
    } else {
        Side::Left
    };
    (Point::new(Line(point.line.0), point.column), side)
}
