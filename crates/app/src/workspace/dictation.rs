//! Dictating into a session (PLAN §3F): the dictation button of each pane,
//! and «Edit → Dictate» with its shortcut. The same button stops what it
//! started (3F-b). The words come in through the terminal's input client
//! (`terminal_view/ime.rs`), as typed text does; nothing here writes to the
//! program, so nothing here can send Return.

use gpui::{Action, App, Context, Entity, KeyBinding, Window};

use super::dictation_policy::{
    Dictation, DictationStep, DictationTarget, dictation_step, dictation_target,
};
use super::shown::Shown;
use super::view::Workspace;
use crate::terminal_view::{TerminalView, let_go_of_the_dictation};

/// The button, the menu and the shortcut all send this one action, handled
/// by the main window, so they take a single path.
#[derive(Clone, PartialEq, Default, Debug, Action)]
#[action(namespace = workspace, no_json)]
pub struct Dictate {
    /// The pane of the button that asked; `None` from the menu or the
    /// shortcut, for the pane in focus.
    pub pane: Option<u32>,
}

/// With no key context, so that it also works with the keyboard in the
/// sidebar's search or in the palette.
pub fn bindings() -> Vec<KeyBinding> {
    vec![KeyBinding::new("cmd-alt-m", Dictate::default(), None)]
}

pub fn bind_keys(cx: &mut App) {
    cx.bind_keys(bindings());
}

impl Workspace {
    /// The keyboard goes to the terminal of the pane, and macOS starts
    /// dictating into it; if it already was, the dictation stops there and
    /// what was said stays.
    pub fn dictate(&mut self, button: Option<u32>, window: &mut Window, cx: &mut Context<Self>) {
        let target = {
            let live = self.live.read(cx);
            let shown = &self.shown;
            dictation_target(&mut self.layout, button, |session| {
                shown.contains_key(session) && live.host.is_running(session)
            })
        };
        let step = dictation_step(target, |session| self.dictation_in(session, cx));
        let notice = match &step {
            DictationStep::Nowhere(DictationTarget::NoPane) => return,
            DictationStep::Nowhere(DictationTarget::EmptyPane) => {
                Some("workspace.nothing_to_dictate_into")
            }
            DictationStep::Nowhere(DictationTarget::PageOnShow) => {
                Some("workspace.no_dictation_into_a_page")
            }
            DictationStep::Nowhere(_) => Some("workspace.session_not_running"),
            DictationStep::Start(_) | DictationStep::Stop(_) => None,
        };
        self.notice = notice.map(|key| self.texts.get(key));
        self.changed(window, cx);
        match step {
            DictationStep::Start(session) => {
                if let Some(shown) = self.shown.get(&session) {
                    let token = shown.view.update(cx, |view, cx| view.listen(cx));
                    Self::start_dictation_soon(session, token, window, cx);
                }
            }
            DictationStep::Stop(session) => {
                if let Some(shown) = self.shown.get(&session) {
                    shown.view.update(cx, |view, cx| view.stop_dictating(cx));
                }
            }
            DictationStep::Nowhere(_) => {}
        }
    }

    /// What the terminal of a session says of a dictation into it.
    pub(super) fn dictation_in(&self, session: &str, cx: &App) -> Dictation {
        self.shown
            .get(session)
            .map(|shown| {
                let view = shown.view.read(cx);
                Dictation {
                    asked: view.asked_to_dictate(),
                    composing: view.is_composing(),
                }
            })
            .unwrap_or_default()
    }

    /// Whether the session on show in a pane is being dictated into: its
    /// button looks pressed and offers to stop. Not once its program ended.
    pub(super) fn is_dictating_in_pane(&self, pane: u32, cx: &App) -> bool {
        let live = self.live.read(cx);
        self.layout
            .pane(pane)
            .and_then(|pane| pane.active_session())
            .filter(|session| live.host.is_running(session))
            .is_some_and(|session| self.dictation_in(session, cx).in_progress())
    }

    /// A terminal that goes off screen (its tab closed, its session gone or
    /// started again) ends the dictation into it: what was said is written
    /// there, and the system stops before it writes in another one.
    pub(super) fn end_the_dictation_of(view: &Entity<TerminalView>, cx: &mut App) {
        view.update(cx, |view, cx| view.leave(cx));
    }

    /// The terminals no longer on screen go, and with them any dictation
    /// into them. `kept` says which stay.
    pub(super) fn forget_the_terminals_gone(
        &mut self,
        kept: impl Fn(&str, &Shown) -> bool,
        cx: &mut App,
    ) {
        let gone: Vec<String> = self
            .shown
            .iter()
            .filter(|(id, shown)| !kept(id, shown))
            .map(|(id, _)| id.clone())
            .collect();
        for id in gone {
            if let Some(shown) = self.shown.remove(&id) {
                Self::end_the_dictation_of(&shown.view, cx);
            }
        }
    }

    /// The keyboard goes to a page (PLAN §3H): a dictation into a terminal
    /// ends as when the terminal loses the focus, and what was said is
    /// written there. Returns whether the system must still let go (and
    /// stop, when true).
    fn let_the_terminals_go(&self, cx: &mut App) -> Option<bool> {
        self.shown
            .values()
            .filter_map(|shown| {
                shown
                    .view
                    .update(cx, |view, cx| view.confirm_on_leaving(cx))
            })
            .reduce(|one, other| one || other)
    }

    /// The page takes the keyboard only once the system let go of a
    /// dictation, or its text could land in the page (audit of the merge,
    /// 1). Every way to a page by the keyboard passes here.
    #[cfg(target_os = "macos")]
    pub(super) fn give_a_page_the_keyboard(&mut self, tab: &str, cx: &mut Context<Self>) {
        let Some(stop) = self.let_the_terminals_go(cx) else {
            self.browsers.focus(Some(tab));
            return;
        };
        self.browsers.hold_the_keyboard();
        self.browsers.focus(Some(tab));
        cx.spawn(async move |this, cx| {
            let_go_of_the_dictation(stop);
            let _ = this.update(cx, |this, _| this.browsers.release_the_keyboard());
        })
        .detach();
    }

    /// A click in a page: WebKit has taken the keyboard already, so what
    /// the system still gives as final may reach the page (D-71).
    #[cfg(target_os = "macos")]
    pub(super) fn end_the_dictations_for_a_click(&self, cx: &mut Context<Self>) {
        if let Some(stop) = self.let_the_terminals_go(cx) {
            cx.spawn(async move |_, _| let_go_of_the_dictation(stop))
                .detach();
        }
    }

    /// Once a frame with the terminal in focus is drawn, it is the text
    /// input client the system finds. The call goes in a task of its own,
    /// outside every borrow of gpui: AppKit may call the view back at once,
    /// or open its own alert with a run loop inside, as gpui's own
    /// platform code defers such calls.
    /// A stop that comes first cancels it (audit of 3F-b, 10).
    fn start_dictation_soon(
        session: String,
        token: u64,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        cx.on_next_frame(window, move |_, window, cx| {
            cx.on_next_frame(window, move |_, window, cx| {
                cx.spawn_in(window, async move |this, cx| {
                    let wanted = this.update(cx, |this, cx| {
                        this.shown
                            .get(&session)
                            .is_some_and(|shown| shown.view.read(cx).still_listening(token))
                    });
                    if !matches!(wanted, Ok(true)) {
                        return;
                    }
                    if !start_dictation() {
                        let _ = this.update(cx, |this, cx| {
                            this.notice = Some(this.texts.get("workspace.dictation_unavailable"));
                            if let Some(shown) = this.shown.get(&session) {
                                shown.view.update(cx, |view, cx| view.dictation_ended(cx));
                            }
                            cx.notify();
                        });
                    }
                })
                .detach();
            });
        });
    }
}

#[cfg(target_os = "macos")]
fn start_dictation() -> bool {
    lithemux_macos_dictation::start::start_dictation()
}

#[cfg(not(target_os = "macos"))]
fn start_dictation() -> bool {
    false
}
