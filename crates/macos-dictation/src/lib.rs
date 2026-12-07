//! The dictation of macOS (PLAN §3F, D-71). The system writes what it hears
//! into the text input client that has the keyboard, as an IME would: the
//! terminal of lithemux already is one. `start` asks the system to begin or
//! to stop; `input` makes it let go of what it was composing.

#![cfg(target_os = "macos")]

pub mod input;
pub mod start;
