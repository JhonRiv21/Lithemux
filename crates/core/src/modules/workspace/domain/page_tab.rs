//! A browser tab in a pane (PLAN §3H): one more tab of the pane, named by an
//! id of its own. A session's id is a UUID, so it never takes this form.

const PREFIX: &str = "page-";

pub fn is_page_tab(tab: &str) -> bool {
    tab.starts_with(PREFIX)
}

pub(super) fn page_tab_id(number: u32) -> String {
    format!("{PREFIX}{number}")
}

/// The number of a page's id, to never give it again.
pub(super) fn page_number(tab: &str) -> Option<u32> {
    tab.strip_prefix(PREFIX)?.parse().ok()
}
