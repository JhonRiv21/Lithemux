//! Where a dictation writes (PLAN §3F), without gpui.

use lithemux_core::modules::workspace::Layout;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DictationTarget {
    /// The session on show in the pane, whose program takes the text.
    Terminal(String),
    /// The pane has no tab.
    EmptyPane,
    /// Its session's program is not running here: starting, ended, failed
    /// or open elsewhere.
    NotRunning,
    /// The button's pane is gone: nothing changes.
    NoPane,
}

/// Asked from the 🎤 button of `button`, that pane takes the focus, as a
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
    match layout.active_pane().active_session() {
        None => DictationTarget::EmptyPane,
        Some(session) if is_running(session) => DictationTarget::Terminal(session.to_string()),
        Some(_) => DictationTarget::NotRunning,
    }
}
