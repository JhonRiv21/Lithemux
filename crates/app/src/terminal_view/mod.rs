//! A terminal as a gpui view. `view`, `pointer`, `ime` (with its `ime_log`),
//! `dictation` and `paint` are the gpui side;
//! `session`, `emulator`, `pump`, `grid`, `pty` and `child_env` hold the state; `keys`,
//! `paste` and `composition` turn input into bytes.

mod cell_of;
mod child_env;
mod composition;
mod dictation;
mod echo_guard;
mod emulator;
mod erase_selection;
mod error;
mod font_probe;
mod grid;
mod ime;
mod ime_log;
mod keys;
mod listening;
mod look;
mod mode_log;
mod paint;
mod palette;
mod paste;
mod pointer;
mod pty;
mod pump;
mod selection_rows;
mod session;
mod view;
mod wheel;

#[cfg(test)]
mod test;

pub use dictation::{DictationChanged, let_go_of_the_dictation};
pub use error::TerminalError;
pub use font_probe::probe_text_rendering;
pub use grid::{CellStyle, CursorSnapshot, GridSnapshot, RunSnapshot};
pub use keys::{KeyModifiers, KeyPress};
pub use look::{DEFAULT_FONT_FAMILY, set_look};
pub use pty::{GridSize, ShellCommand};
pub use session::{GridPoint, SelectionKind, SessionModes, TerminalSession};
pub use view::TerminalView;
