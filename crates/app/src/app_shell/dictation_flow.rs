//! The dictation button, «Edit → Dictate» and its shortcut, from anywhere in the
//! main window (PLAN §3F): what covers the window closes first, as with
//! cmd+f, and the workspace dictates into the button's pane or the one in
//! focus.

use gpui::{Context, Div, prelude::*};

use super::window::MainWindow;
use crate::workspace::dictation::Dictate;

impl MainWindow {
    pub(super) fn handle_dictation(&self, root: Div, cx: &mut Context<Self>) -> Div {
        root.on_action(cx.listener(|this, action: &Dictate, window, cx| {
            this.palette = None;
            this.workspace.update(cx, |workspace, cx| {
                workspace.dictate(action.pane, window, cx)
            });
            cx.notify();
        }))
    }
}
