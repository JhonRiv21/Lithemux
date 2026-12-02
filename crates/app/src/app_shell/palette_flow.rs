//! What the main window does with the palette and the keys of the
//! sessions: opens it, jumps where it says, and steps through the sidebar.

use std::collections::HashMap;
use std::rc::Rc;

use gpui::{AppContext, Context, Div, Window, prelude::*};

use super::session_keys::{FindSession, GoToSession, NextSession, PreviousSession, SessionMenu};
use super::window::MainWindow;
use crate::palette::entries::entries;
use crate::palette::{Palette, PaletteEvent};
use crate::sidebar::keyboard_order::{step_from, visible_order, whole_order};
use crate::sidebar::status::session_status;
use crate::sidebar::status_text::status_text;

impl MainWindow {
    pub(super) fn open_palette(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.palette.is_some() {
            return;
        }
        let live = self.live.read(cx);
        let found = entries(live.categories(), live.sessions());
        let texts = Rc::clone(&live.texts);
        let statuses: HashMap<String, String> = live
            .sessions()
            .iter()
            .map(|session| {
                let status = session_status(&|id| live.shown_phase(id), session);
                (session.id.clone(), status_text(&status, &texts))
            })
            .collect();
        let palette = cx.new(|cx| Palette::new(found, statuses, texts, window, cx));
        cx.subscribe_in(&palette, window, |this, _, event, window, cx| {
            this.palette = None;
            match event {
                PaletteEvent::Jump(id) => this.show_session(id, window, cx),
                PaletteEvent::Close => this.workspace.update(cx, |workspace, cx| {
                    workspace.focus_what_is_shown(window, cx)
                }),
            }
            cx.notify();
        })
        .detach();
        self.palette = Some(palette);
        cx.notify();
    }

    /// The same as a click on its card: shown, and woken if it hibernates.
    fn show_session(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.workspace
            .update(cx, |workspace, cx| workspace.show_session(id, window, cx));
    }

    fn step_session(&mut self, by: isize, window: &mut Window, cx: &mut Context<Self>) {
        // What the sidebar shows, its filter and search applied; a session
        // that a filter hid when it started steps from where it was.
        let shown = visible_order(&self.sidebar.read(cx).shown_tree(cx));
        let whole = whole_order(&self.live.read(cx).tree());
        let current = self
            .workspace
            .read(cx)
            .session_in_focus()
            .map(str::to_string);
        if let Some(id) = step_from(&shown, &whole, current.as_deref(), by) {
            self.show_session(&id, window, cx);
        }
    }

    fn open_the_session_menu(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(id) = self
            .workspace
            .read(cx)
            .session_in_focus()
            .map(str::to_string)
        else {
            return;
        };
        self.sidebar
            .update(cx, |sidebar, cx| sidebar.open_session_menu(&id, window, cx));
    }

    /// cmd+f: what covers the window closes first, and a page of the
    /// browser spike gives the keyboard back, as when the palette opens.
    fn find_in_the_sidebar(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.palette = None;
        #[cfg(all(feature = "webview-spike", target_os = "macos"))]
        self.workspace
            .update(cx, |workspace, _| workspace.browsers.focus(None));
        self.sidebar
            .update(cx, |sidebar, cx| sidebar.focus_search(window, cx));
        cx.notify();
    }

    pub(super) fn handle_session_keys(&self, root: Div, cx: &mut Context<Self>) -> Div {
        root.on_action(cx.listener(|this, _: &GoToSession, window, cx| {
            this.open_palette(window, cx);
        }))
        .on_action(cx.listener(|this, _: &NextSession, window, cx| {
            this.step_session(1, window, cx);
        }))
        .on_action(cx.listener(|this, _: &PreviousSession, window, cx| {
            this.step_session(-1, window, cx);
        }))
        .on_action(cx.listener(|this, _: &SessionMenu, window, cx| {
            this.open_the_session_menu(window, cx);
        }))
        .on_action(cx.listener(|this, _: &FindSession, window, cx| {
            this.find_in_the_sidebar(window, cx);
        }))
    }
}
