//! The page tabs of a layout (PLAN §3H): opened, followed to where they go
//! and found among the tabs on show.

use crate::modules::workspace::domain::layout::Layout;
use crate::modules::workspace::domain::page_tab::{is_page_tab, page_number, page_tab_id};
use crate::modules::workspace::domain::pane::Pane;

impl Layout {
    /// Opens a page at `url` as the last tab of `pane`, or of the focused
    /// one if that pane is gone, shown and focused. Returns its tab.
    pub fn open_page(&mut self, pane: u32, url: &str) -> String {
        let highest = self.pages.keys().filter_map(|tab| page_number(tab)).max();
        self.last_page = self.last_page.max(highest.unwrap_or(0)) + 1;
        let tab = page_tab_id(self.last_page);
        let pane = if self.pane(pane).is_some() {
            pane
        } else {
            self.active_pane
        };
        if let Some(opened) = self.pane_mut(pane) {
            opened.insert(&tab, None);
        }
        self.pages.insert(tab.clone(), url.to_string());
        self.active_pane = pane;
        tab
    }

    pub fn page_url(&self, tab: &str) -> Option<&str> {
        self.pages.get(tab).map(String::as_str)
    }

    /// Where the page went; a tab that is not a page changes nothing.
    pub fn set_page_url(&mut self, tab: &str, url: &str) {
        if let Some(kept) = self.pages.get_mut(tab) {
            *kept = url.to_string();
        }
    }

    /// The page on show in each pane.
    pub fn visible_pages(&self) -> Vec<&str> {
        self.panes_in_order()
            .into_iter()
            .filter_map(Pane::active_tab)
            .filter(|tab| is_page_tab(tab))
            .collect()
    }
}
