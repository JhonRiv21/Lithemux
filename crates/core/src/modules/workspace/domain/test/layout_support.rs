//! What the layout tests read of a layout.

use crate::modules::workspace::domain::layout::Layout;

pub(super) fn tabs_of(layout: &Layout, pane: u32) -> Vec<&str> {
    layout
        .pane(pane)
        .unwrap()
        .tabs
        .iter()
        .map(String::as_str)
        .collect()
}

pub(super) fn pane_ids(layout: &Layout) -> Vec<u32> {
    layout.panes_in_order().iter().map(|pane| pane.id).collect()
}
