//! Audit of 3F-b, 3b: the panel loses the focus mid-dictation; what was
//! said is written there. If macOS still gives that text as final, within a
//! moment, to a terminal that composed nothing, it is not written again.

use std::time::{Duration, Instant};

use crate::terminal_view::echo_guard::{ECHO_WINDOW, EchoGuard};

#[test]
fn the_text_of_a_blur_given_again_at_once_is_not_written() {
    let now = Instant::now();
    let mut guard = EchoGuard::default();
    guard.confirmed_on_blur("hola mundo", now);
    assert!(!guard.writes("hola mundo", false, now + Duration::from_millis(200)));
}

// Dropped once: the same words said again are written.
#[test]
fn the_repeat_is_dropped_only_once() {
    let now = Instant::now();
    let mut guard = EchoGuard::default();
    guard.confirmed_on_blur("hola", now);
    assert!(!guard.writes("hola", false, now));
    assert!(guard.writes("hola", false, now));
}

#[test]
fn after_the_window_the_same_text_is_written() {
    let now = Instant::now();
    let mut guard = EchoGuard::default();
    guard.confirmed_on_blur("hola", now);
    assert!(guard.writes("hola", false, now + ECHO_WINDOW + Duration::from_millis(1)));
}

#[test]
fn another_text_is_written() {
    let now = Instant::now();
    let mut guard = EchoGuard::default();
    guard.confirmed_on_blur("hola", now);
    assert!(guard.writes("chao", false, now));
}

// A terminal finishing its own composition writes, whatever the blur was.
#[test]
fn a_terminal_finishing_its_own_composition_writes() {
    let now = Instant::now();
    let mut guard = EchoGuard::default();
    guard.confirmed_on_blur("hola", now);
    assert!(guard.writes("hola", true, now));
    assert!(!guard.writes("hola", false, now));
}

#[test]
fn with_no_blur_everything_is_written() {
    let mut guard = EchoGuard::default();
    assert!(guard.writes("hola", false, Instant::now()));
    guard.confirmed_on_blur("", Instant::now());
    assert!(guard.writes("", false, Instant::now()));
}

// Audit of the merge, 2: the blur that comes after the keyboard went to a
// page has nothing left to confirm; it does not wipe what the first one
// confirmed.
#[test]
fn a_blur_with_nothing_to_confirm_keeps_the_last_one() {
    let now = Instant::now();
    let mut guard = EchoGuard::default();
    guard.confirmed_on_blur("hola", now);
    guard.confirmed_on_blur("", now + Duration::from_millis(10));
    assert!(!guard.writes("hola", false, now + Duration::from_millis(300)));
}
