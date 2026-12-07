//! Closing from the keyboard and from a pane's bar (3F-d), without gpui.

use lithemux_core::modules::workspace::Layout;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CloseStep {
    /// The tab of the session in focus closes.
    Tab(String),
    /// The pane in focus closes: it has no tabs and is not the only one.
    Pane(u32),
    Nothing,
}

/// cmd+w: the tab in focus; in a pane without tabs, the pane itself,
/// unless it is the only one.
pub fn close_tab_step(layout: &Layout) -> CloseStep {
    let pane = layout.active_pane();
    match pane.active_session() {
        Some(session) => CloseStep::Tab(session.to_string()),
        None if pane.tabs.is_empty() && can_close_panes(layout) => CloseStep::Pane(pane.id),
        None => CloseStep::Nothing,
    }
}

/// A pane can be closed from its bar only when there is more than one.
pub fn can_close_panes(layout: &Layout) -> bool {
    layout.panes_in_order().len() > 1
}
