//! 3F-b: the dictation button is pressed while macOS listens, and lets go
//! as soon as the dictation ends, whatever ends it: macOS also stops on its
//! own after a silence, without saying so.

use std::time::{Duration, Instant};

use crate::terminal_view::listening::{Listening, QUIET_END};

#[test]
fn a_dictation_is_on_from_the_moment_the_app_asks_for_it() {
    let mut listening = Listening::default();
    assert!(!listening.is_on());
    listening.start(Instant::now());
    assert!(listening.is_on());
    listening.end();
    assert!(!listening.is_on());
}

// macOS stops after a silence and tells no one: the button lets go too.
#[test]
fn a_silent_dictation_counts_as_ended() {
    let start = Instant::now();
    let mut listening = Listening::default();
    listening.start(start);
    assert!(!listening.end_if_quiet(start + Duration::from_secs(5), false));
    assert!(listening.is_on());
    assert!(listening.end_if_quiet(start + QUIET_END, false));
    assert!(!listening.is_on());
}

// What the system hears keeps it on: a long dictation is not cut short.
#[test]
fn speaking_keeps_the_dictation_on() {
    let start = Instant::now();
    let mut listening = Listening::default();
    listening.start(start);
    let later = start + QUIET_END - Duration::from_secs(1);
    listening.heard(later);
    assert!(!listening.end_if_quiet(start + QUIET_END, false));
    assert!(listening.is_on());
    assert!(listening.end_if_quiet(later + QUIET_END, false));
}

// While the system composes, the words are not lost to a timer.
#[test]
fn a_dictation_with_text_being_composed_does_not_end_by_silence() {
    let start = Instant::now();
    let mut listening = Listening::default();
    listening.start(start);
    assert!(!listening.end_if_quiet(start + QUIET_END * 2, true));
    assert!(listening.is_on());
}

// Hearing something after it ended does not turn it back on by itself.
#[test]
fn what_is_heard_after_the_end_does_not_restart_it() {
    let start = Instant::now();
    let mut listening = Listening::default();
    listening.heard(start);
    assert!(!listening.is_on());
}

// Audit of 3F-b, 10: a stop that comes before the deferred start runs
// cancels it, and an old start does not count for a new dictation.
#[test]
fn a_stop_before_the_start_runs_cancels_it() {
    let now = Instant::now();
    let mut listening = Listening::default();
    let first = listening.start(now);
    assert!(listening.is_current(first));
    listening.end();
    assert!(!listening.is_current(first));
    let second = listening.start(now);
    assert!(listening.is_current(second));
    assert!(!listening.is_current(first));
}
