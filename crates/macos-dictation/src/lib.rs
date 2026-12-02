//! The dictation of macOS (PLAN §3F, D-71). The system writes what it hears
//! into the text input client that has the keyboard, as an IME would: the
//! terminal of lithemux already is one. `start` only asks the system to
//! begin.

#![cfg(target_os = "macos")]

pub mod start;
