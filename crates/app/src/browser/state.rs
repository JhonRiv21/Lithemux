//! The pages of the workspace, by the page tab they belong to (PLAN §3H).
//! The layout says which tabs exist and which are on show; this keeps the
//! WebKit page of each, made the first time its tab shows, and whether it
//! is on screen and has the keyboard. What a page asks for is weighed in
//! `requests`.

use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;
use std::time::{Duration, Instant};

use lithemux_core::modules::workspace::Layout;
use lithemux_webview::page::Place;

use super::place_policy::overlaps;

/// How long a page that could not be made waits before another try.
const RETRY_AFTER: Duration = Duration::from_secs(2);

/// What the workspace does with a page. The real one is a WebKit view; a
/// test's only remembers.
pub trait Surface {
    fn show(&self, visible: bool);
    fn focus(&self);
    fn give_back_focus(&self);
}

pub(super) struct Kept<P> {
    pub(super) page: Rc<P>,
    /// What the page was last told: it is told again only on a change.
    visible: bool,
    /// What the page calls itself, once it has said it.
    title: Option<String>,
    loading: bool,
    /// The page's zoom, 1 being its own size.
    zoom: f64,
    /// Where the page was put last, by the frame that measured it.
    pub(super) place: Rc<Cell<Option<Place>>>,
    pub(super) last_new_tab: Option<Instant>,
    pub(super) last_download: Option<Instant>,
}

pub struct Browsers<P> {
    pub(super) pages: HashMap<String, Kept<P>>,
    /// Something of gpui is drawn where a page could be: every page hides,
    /// since the page is drawn over gpui (D-64).
    pub(super) covered: bool,
    /// Where a tooltip of the workspace is: the page it falls on hides.
    tooltip: Option<Place>,
    /// The tab whose page has the keyboard, or should have it once nothing
    /// covers it.
    pub(super) keyboard: Option<String>,
    /// The page tabs on show, as the layout said last.
    on_show: Vec<String>,
    /// When each page that could not be made was last tried.
    refused_at: HashMap<String, Instant>,
    /// A page does not take the keyboard yet: the system is letting go of
    /// a dictation (audit of the merge, 1).
    held: u32,
}

impl<P> Default for Browsers<P> {
    fn default() -> Self {
        Browsers {
            pages: HashMap::new(),
            covered: false,
            tooltip: None,
            keyboard: None,
            on_show: Vec::new(),
            refused_at: HashMap::new(),
            held: 0,
        }
    }
}

impl<P: Surface> Browsers<P> {
    /// After any change of the layout: the page of a tab that is gone goes
    /// with it; a tab on show without its page gets one from `make` (tab
    /// and URL), so a page loads only once it is seen; and each page is on
    /// screen only while its tab is on show. Returns what `make` refused;
    /// it is tried again a while later, not on every frame.
    pub fn follow<E>(
        &mut self,
        layout: &Layout,
        now: Instant,
        mut make: impl FnMut(&str, &str) -> Result<P, E>,
    ) -> Vec<E> {
        self.pages.retain(|tab, _| layout.page_url(tab).is_some());
        self.refused_at
            .retain(|tab, _| layout.page_url(tab).is_some());
        self.on_show = layout
            .visible_pages()
            .into_iter()
            .map(str::to_string)
            .collect();
        let mut refused = Vec::new();
        for tab in self.on_show.clone() {
            let waiting = self
                .refused_at
                .get(&tab)
                .is_some_and(|at| now.saturating_duration_since(*at) < RETRY_AFTER);
            if self.pages.contains_key(&tab) || waiting {
                continue;
            }
            let Some(url) = layout.page_url(&tab) else {
                continue;
            };
            match make(&tab, url) {
                Ok(page) => {
                    self.refused_at.remove(&tab);
                    self.pages.insert(tab, Kept::new(page));
                }
                Err(error) => {
                    self.refused_at.insert(tab, now);
                    refused.push(error);
                }
            }
        }
        if self
            .keyboard
            .as_ref()
            .is_some_and(|tab| !self.pages.contains_key(tab))
        {
            self.keyboard = None;
        }
        self.show_what_is_on_show();
        refused
    }

    pub(super) fn is_on_show(&self, tab: &str) -> bool {
        self.on_show.iter().any(|shown| shown == tab)
    }

    /// On screen: on show, nothing covers it and no tooltip falls on it.
    fn is_visible(&self, tab: &str, kept: &Kept<P>) -> bool {
        let under_the_tooltip = match (self.tooltip, kept.place.get()) {
            (Some(tooltip), Some(place)) => overlaps(tooltip, place),
            _ => false,
        };
        !self.covered && !under_the_tooltip && self.is_on_show(tab)
    }

    /// The page of a tab on screen.
    pub fn shown_page(&self, tab: &str) -> Option<Rc<P>> {
        let kept = self.pages.get(tab)?;
        self.is_visible(tab, kept).then(|| Rc::clone(&kept.page))
    }

    /// The page of a tab, made or not yet.
    pub fn page(&self, tab: &str) -> Option<Rc<P>> {
        self.pages.get(tab).map(|kept| Rc::clone(&kept.page))
    }

    /// Where the frame puts the page: the canvas that measures it writes it.
    pub fn place_of(&self, tab: &str) -> Option<Rc<Cell<Option<Place>>>> {
        self.pages.get(tab).map(|kept| Rc::clone(&kept.place))
    }

    pub fn placed(&mut self, tab: &str, place: Place) {
        if let Some(kept) = self.pages.get(tab) {
            kept.place.set(Some(place));
        }
    }

    pub fn title(&self, tab: &str) -> Option<&str> {
        self.pages.get(tab)?.title.as_deref()
    }

    /// A blank title leaves the tab named by its address.
    pub fn set_title(&mut self, tab: &str, title: &str) {
        if let Some(kept) = self.pages.get_mut(tab) {
            let title = title.trim();
            kept.title = (!title.is_empty()).then(|| title.to_string());
        }
    }

    pub fn zoom(&self, tab: &str) -> f64 {
        self.pages.get(tab).map_or(1.0, |kept| kept.zoom)
    }

    pub fn set_zoom(&mut self, tab: &str, zoom: f64) {
        if let Some(kept) = self.pages.get_mut(tab) {
            kept.zoom = zoom;
        }
    }

    pub fn is_loading(&self, tab: &str) -> bool {
        self.pages.get(tab).is_some_and(|kept| kept.loading)
    }

    pub fn set_loading(&mut self, tab: &str, loading: bool) {
        if let Some(kept) = self.pages.get_mut(tab) {
            kept.loading = loading;
        }
    }

    /// What covers the pages needs the keyboard too: a hidden page would
    /// keep it, since AppKit's keyboard is apart from gpui's focus.
    pub fn set_covered(&mut self, covered: bool) {
        if covered == self.covered {
            return;
        }
        self.covered = covered;
        self.show_what_is_on_show();
        let Some(tab) = self.keyboard.clone() else {
            return;
        };
        if covered {
            if let Some(page) = self.page(&tab) {
                page.give_back_focus();
            }
        } else if let Some(page) = self.shown_page(&tab).filter(|_| self.held == 0) {
            page.focus();
        }
    }

    /// Until `release_the_keyboard`, the page chosen for the keyboard waits.
    pub fn hold_the_keyboard(&mut self) {
        self.held += 1;
    }

    /// Each hold is released once; the page takes the keyboard after the
    /// last one.
    pub fn release_the_keyboard(&mut self) {
        self.held = self.held.saturating_sub(1);
        if self.held > 0 {
            return;
        }
        let tab = self.keyboard.clone();
        if let Some(page) = tab.and_then(|tab| self.shown_page(&tab)) {
            page.focus();
        }
    }

    /// A tooltip only hides the page it falls on, and the keyboard stays
    /// where it is: it is gone as soon as the pointer moves.
    pub fn set_tooltip(&mut self, tooltip: Option<Place>) {
        if tooltip != self.tooltip {
            self.tooltip = tooltip;
            self.show_what_is_on_show();
        }
    }

    /// A click in the tab's page, checked in `requests`, gave it the
    /// keyboard.
    pub fn clicked(&mut self, tab: &str) {
        self.keyboard = Some(tab.to_string());
    }

    /// The keyboard goes to the tab's page if it is shown, or back to the
    /// window's view, where gpui has it.
    pub fn focus(&mut self, tab: Option<&str>) {
        self.keyboard = tab
            .filter(|tab| self.pages.contains_key(*tab))
            .map(str::to_string);
        match tab.and_then(|tab| self.shown_page(tab)) {
            Some(_) if self.held > 0 => {}
            Some(page) => page.focus(),
            None if self.covered => {}
            None => {
                if let Some(kept) = self.pages.values().next() {
                    kept.page.give_back_focus();
                }
            }
        }
    }

    /// Each page shows only while it is visible.
    fn show_what_is_on_show(&mut self) {
        let shown: Vec<(String, bool)> = self
            .pages
            .iter()
            .map(|(tab, kept)| (tab.clone(), self.is_visible(tab, kept)))
            .collect();
        for (tab, visible) in shown {
            if let Some(kept) = self.pages.get_mut(&tab)
                && visible != kept.visible
            {
                kept.page.show(visible);
                kept.visible = visible;
            }
        }
    }
}

impl<P> Kept<P> {
    fn new(page: P) -> Self {
        Kept {
            page: Rc::new(page),
            visible: false,
            title: None,
            loading: false,
            zoom: 1.0,
            place: Rc::new(Cell::new(None)),
            last_new_tab: None,
            last_download: None,
        }
    }
}
