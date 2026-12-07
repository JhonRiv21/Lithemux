//! Whether a dictation the app asked for is still on (PLAN §3F, 3F-b).
//! macOS says nothing when it stops on its own after a silence: better a
//! false «it ended» than a button that stays pressed for ever.

use std::time::{Duration, Instant};

/// macOS stops dictating after this long without speech.
pub const QUIET_END: Duration = Duration::from_secs(30);

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Listening {
    /// When something was last heard, while it is on.
    last_heard: Option<Instant>,
    /// Which start this is: a start deferred to later checks it is still
    /// the one in force (audit of 3F-b, 10).
    started: u64,
}

impl Listening {
    /// Returns the token of this start.
    pub fn start(&mut self, now: Instant) -> u64 {
        self.started = self.started.wrapping_add(1);
        self.last_heard = Some(now);
        self.started
    }

    /// Still on, from the start that gave `token`.
    pub fn is_current(&self, token: u64) -> bool {
        self.is_on() && self.started == token
    }

    pub fn end(&mut self) {
        self.last_heard = None;
    }

    pub fn is_on(&self) -> bool {
        self.last_heard.is_some()
    }

    /// The system composed something: it is still listening.
    pub fn heard(&mut self, now: Instant) {
        if let Some(last) = &mut self.last_heard {
            *last = now;
        }
    }

    /// Ends it after a silence, unless the system is composing. Returns
    /// whether it ended now.
    pub fn end_if_quiet(&mut self, now: Instant, composing: bool) -> bool {
        let quiet = self
            .last_heard
            .is_some_and(|at| now.saturating_duration_since(at) >= QUIET_END);
        if quiet && !composing {
            self.end();
            return true;
        }
        false
    }
}
