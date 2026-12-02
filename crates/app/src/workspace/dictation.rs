//! Dictating into a session (PLAN §3F): the 🎤 button of each pane, and
//! «Edit → Dictate» with its shortcut. The words come in through the
//! terminal's input client (`terminal_view/ime.rs`), as typed text does;
//! nothing here writes to the program, so nothing here can send Return.

use gpui::{Action, App, Context, KeyBinding, Window};

use super::dictation_policy::{DictationTarget, dictation_target};
use super::view::Workspace;

/// The button, the menu and the shortcut all send this one action, handled
/// by the main window, so they take a single path.
#[derive(Clone, PartialEq, Default, Debug, Action)]
#[action(namespace = workspace, no_json)]
pub struct Dictate {
    /// The pane of the 🎤 button that asked; `None` from the menu or the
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
    /// dictating into it.
    pub fn dictate(&mut self, button: Option<u32>, window: &mut Window, cx: &mut Context<Self>) {
        let target = {
            let live = self.live.read(cx);
            let shown = &self.shown;
            dictation_target(&mut self.layout, button, |session| {
                shown.contains_key(session) && live.host.is_running(session)
            })
        };
        let notice = match target {
            DictationTarget::NoPane => return,
            DictationTarget::EmptyPane => Some("workspace.nothing_to_dictate_into"),
            DictationTarget::NotRunning => Some("workspace.session_not_running"),
            DictationTarget::Terminal(_) => None,
        };
        self.notice = notice.map(|key| self.texts.get(key));
        #[cfg(all(feature = "webview-spike", target_os = "macos"))]
        if notice.is_none() {
            self.browsers.choose(self.layout.active_pane().id, false);
        }
        self.changed(window, cx);
        if notice.is_none() {
            Self::start_dictation_soon(window, cx);
        }
    }

    /// Once a frame with the terminal in focus is drawn, it is the text
    /// input client the system finds. The call goes in a task of its own,
    /// outside every borrow of gpui: AppKit may call the view back at once,
    /// or open its own alert with a run loop inside, as gpui's own
    /// platform code defers such calls.
    fn start_dictation_soon(window: &mut Window, cx: &mut Context<Self>) {
        cx.on_next_frame(window, |_, window, cx| {
            cx.on_next_frame(window, |_, window, cx| {
                cx.spawn_in(window, async move |this, cx| {
                    if !start_dictation() {
                        let _ = this.update(cx, |this, cx| {
                            this.notice = Some(this.texts.get("workspace.dictation_unavailable"));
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
