//! A final text that repeats what a blur just confirmed (audit of 3F-b, 3).
//! When a terminal loses the focus mid-dictation, it writes what was marked
//! and the system is told to let go; if the system still gives that text
//! as final, it reaches whatever has the focus now. Without gpui.

use std::time::{Duration, Instant};

/// How long after a blur its text counts as repeated.
pub const ECHO_WINDOW: Duration = Duration::from_secs(1);

#[derive(Debug, Default)]
pub struct EchoGuard {
    /// What the last blur confirmed, and when.
    last: Option<(String, Instant)>,
}

impl EchoGuard {
    /// A terminal that lost the focus confirmed `text`. A blur with
    /// nothing to confirm leaves the last one as it was (audit of the
    /// merge, 2).
    pub fn confirmed_on_blur(&mut self, text: &str, now: Instant) {
        if !text.is_empty() {
            self.last = Some((text.to_string(), now));
        }
    }

    /// Whether a final text the system gives is written. Not when the
    /// terminal composed nothing of its own and it is exactly what a blur
    /// confirmed a moment ago; that repeat is dropped once.
    pub fn writes(&mut self, text: &str, composing_here: bool, now: Instant) -> bool {
        let Some((confirmed, at)) = self.last.take() else {
            return true;
        };
        let recent = now.saturating_duration_since(at) <= ECHO_WINDOW;
        if composing_here || !recent || confirmed != text {
            if recent && composing_here {
                self.last = Some((confirmed, at));
            }
            return true;
        }
        false
    }
}
