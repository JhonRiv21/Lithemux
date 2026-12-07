//! The keys that go from session to session (PLAN §3.5). Each one is a
//! letter or an arrow, the same key on every keyboard layout (D-38): on a
//! Latin American keyboard a bracket needs Option and never arrives as
//! `cmd-]`.

use gpui::{App, KeyBinding, actions};

actions!(
    lithemux,
    [
        GoToSession,
        NextSession,
        PreviousSession,
        SessionMenu,
        FindSession
    ]
);

pub fn bindings() -> Vec<KeyBinding> {
    vec![
        KeyBinding::new("cmd-p", GoToSession, None),
        KeyBinding::new("cmd-alt-down", NextSession, None),
        KeyBinding::new("cmd-alt-up", PreviousSession, None),
        KeyBinding::new("cmd-shift-m", SessionMenu, None),
        // The search of the sidebar (PLAN §3.8).
        KeyBinding::new("cmd-f", FindSession, None),
    ]
}

pub fn bind_keys(cx: &mut App) {
    cx.bind_keys(bindings());
}
