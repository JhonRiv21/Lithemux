//! Where a dictation writes (PLAN §3F), without gpui.

use lithemux_core::modules::workspace::{Layout, is_page_tab};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DictationTarget {
    /// The session on show in the pane, whose program takes the text.
    Terminal(String),
    /// The pane has no tab.
    EmptyPane,
    /// A page is on show (PLAN §3H): neither it nor the terminal hidden
    /// behind it is written into.
    PageOnShow,
    /// Its session's program is not running here: starting, ended, failed
    /// or open elsewhere.
    NotRunning,
    /// The button's pane is gone: nothing changes.
    NoPane,
}

/// Asked from the dictation button of `button`, that pane takes the focus, as a
/// click on it does; asked from the menu or the shortcut (`None`), the pane
/// in focus stays.
pub fn dictation_target(
    layout: &mut Layout,
    button: Option<u32>,
    is_running: impl Fn(&str) -> bool,
) -> DictationTarget {
    if let Some(pane) = button {
        if layout.pane(pane).is_none() {
            return DictationTarget::NoPane;
        }
        layout.focus_pane(pane);
    }
    let pane = layout.active_pane();
    if pane.active_tab().is_some_and(is_page_tab) {
        return DictationTarget::PageOnShow;
    }
    match pane.active_session() {
        None => DictationTarget::EmptyPane,
        Some(session) if is_running(session) => DictationTarget::Terminal(session.to_string()),
        Some(_) => DictationTarget::NotRunning,
    }
}

/// What a terminal says of a dictation into it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Dictation {
    /// The app asked macOS to dictate there, and no end has been seen.
    pub asked: bool,
    /// The input method has text marked there. Alone it is no dictation:
    /// a dead key, an IME or the dictation key of macOS mark text too.
    pub composing: bool,
}

impl Dictation {
    /// In progress: the app asked for it and has not seen it end (3F-b and
    /// its audit, 4).
    pub fn in_progress(self) -> bool {
        self.asked
    }
}

/// What the button, the menu or the shortcut do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DictationStep {
    /// Ask macOS to dictate into the session's terminal.
    Start(String),
    /// Confirm what was said in the session's terminal and stop.
    Stop(String),
    /// Nowhere to dictate: the reason, as `dictation_target` gives it.
    Nowhere(DictationTarget),
}

/// The same button stops what it started: a dictation in progress in the
/// target's terminal stops; otherwise one starts there. A dictation in
/// another pane does not count: that pane loses the focus, and with it
/// the dictation.
pub fn dictation_step(
    target: DictationTarget,
    dictation_in: impl Fn(&str) -> Dictation,
) -> DictationStep {
    match target {
        DictationTarget::Terminal(session) if dictation_in(&session).in_progress() => {
            DictationStep::Stop(session)
        }
        DictationTarget::Terminal(session) => DictationStep::Start(session),
        nowhere => DictationStep::Nowhere(nowhere),
    }
}
