//! The Edit menu's actions, so that the menu and the keyboard ask for the
//! same thing and whatever has the focus answers. Copy and paste are
//! answered by the terminal and the text fields; cut, select all, undo and
//! redo only by a page (PLAN §3H), which AppKit gives them to as the menu's
//! standard actions. A terminal or a field does nothing with them, as before.

use gpui::{App, KeyBinding, actions};

actions!(edit, [Copy, Paste, Cut, SelectAll, Undo, Redo]);

pub fn bindings() -> Vec<KeyBinding> {
    vec![
        KeyBinding::new("cmd-c", Copy, None),
        KeyBinding::new("cmd-v", Paste, None),
        KeyBinding::new("cmd-x", Cut, None),
        KeyBinding::new("cmd-a", SelectAll, None),
        KeyBinding::new("cmd-z", Undo, None),
        KeyBinding::new("cmd-shift-z", Redo, None),
    ]
}

pub fn bind_keys(cx: &mut App) {
    cx.bind_keys(bindings());
}
