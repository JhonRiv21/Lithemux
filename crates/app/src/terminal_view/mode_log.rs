//! Diagnostic trace of the modes a program turns on and off (3F-c): the
//! alternate screen, the mouse modes and whether the cursor shows, to learn what Claude Code asks for
//! without running it in tests. Off unless `LITHEMUX_MODE_LOG=1`. It never
//! prints what the program writes, only the names of the modes.

use std::sync::OnceLock;
use std::time::Instant;

use alacritty_terminal::term::TermMode;

use super::ime_log::is_switched_on;

const SWITCH: &str = "LITHEMUX_MODE_LOG";

/// The modes watched, with the number a program sets them by.
const WATCHED: [(TermMode, &str); 8] = [
    (TermMode::SHOW_CURSOR, "cursor shown (25)"),
    (TermMode::ALT_SCREEN, "alternate screen (1049)"),
    (TermMode::MOUSE_REPORT_CLICK, "mouse clicks (1000)"),
    (TermMode::MOUSE_DRAG, "mouse drags (1002)"),
    (TermMode::MOUSE_MOTION, "mouse motion (1003)"),
    (TermMode::SGR_MOUSE, "SGR mouse (1006)"),
    (TermMode::UTF8_MOUSE, "UTF-8 mouse (1005)"),
    (TermMode::ALTERNATE_SCROLL, "alternate scroll (1007)"),
];

fn started() -> Option<Instant> {
    static STARTED: OnceLock<Option<Instant>> = OnceLock::new();
    *STARTED.get_or_init(|| is_switched_on(std::env::var_os(SWITCH).as_deref()).then(Instant::now))
}

/// The watched modes that changed, each with `+` when it was turned on
/// and `-` when off, in a fixed order. Empty when none changed.
pub(super) fn mode_changes(before: TermMode, after: TermMode) -> String {
    WATCHED
        .iter()
        .filter(|(mode, _)| before.contains(*mode) != after.contains(*mode))
        .map(|(mode, name)| {
            let sign = if after.contains(*mode) { '+' } else { '-' };
            format!("{sign}{name}")
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// One line on stderr when a watched mode changed, if the trace is on.
pub(super) fn trace_modes(before: TermMode, after: TermMode) {
    let Some(started) = started() else {
        return;
    };
    let changes = mode_changes(before, after);
    if !changes.is_empty() {
        eprintln!("mode {:>7} ms  {changes}", started.elapsed().as_millis());
    }
}
