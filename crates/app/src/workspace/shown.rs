//! A session's terminal on screen, as the workspace keeps it.

use std::rc::Rc;

use gpui::Entity;

use crate::terminal_view::{TerminalSession, TerminalView};

pub(super) struct Shown {
    terminal: Rc<TerminalSession>,
    pub view: Entity<TerminalView>,
}

impl Shown {
    pub(super) fn new(terminal: Rc<TerminalSession>, view: Entity<TerminalView>) -> Self {
        Shown { terminal, view }
    }

    /// Whether it shows this very terminal: a session started again has
    /// another one.
    pub(super) fn shows(&self, terminal: &Rc<TerminalSession>) -> bool {
        Rc::ptr_eq(&self.terminal, terminal)
    }
}
