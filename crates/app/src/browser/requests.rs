//! What a page asks of the app, weighed (audit of 3H). Any script of a
//! page, even a hidden one or one in an iframe, can post what the page
//! tells: a request is taken only when the app can see that the user is
//! there to ask for it.

use std::time::{Duration, Instant};

use super::place_policy::contains;
use super::state::{Browsers, Surface};

/// A page opens a tab at most this often: a person does not click faster.
const NEW_TAB_EVERY: Duration = Duration::from_secs(1);
const DOWNLOAD_EVERY: Duration = Duration::from_secs(2);

/// A page is in use: on show, and nothing covers it.
fn in_use<P: Surface>(browsers: &Browsers<P>, tab: &str) -> bool {
    !browsers.covered && browsers.is_on_show(tab)
}

fn has_the_keyboard<P: Surface>(browsers: &Browsers<P>, tab: &str) -> bool {
    browsers.keyboard.as_deref() == Some(tab)
}

/// `last` was long enough ago; if so, `now` becomes it.
fn not_too_soon(last: &mut Option<Instant>, now: Instant, every: Duration) -> bool {
    let ready = last.is_none_or(|at| now.saturating_duration_since(at) >= every);
    if ready {
        *last = Some(now);
    }
    ready
}

impl<P: Surface> Browsers<P> {
    /// A click a page tells of counts only if the page is in use and the
    /// pointer is on it: a page cannot move the pointer.
    pub fn accepts_click(&self, tab: &str, pointer: (f64, f64)) -> bool {
        let place = self.pages.get(tab).and_then(|kept| kept.place.get());
        in_use(self, tab) && place.is_some_and(|place| contains(place, pointer))
    }

    /// The shortcuts a page forwards count only from the page in use that
    /// has the keyboard.
    pub fn accepts_key(&self, tab: &str) -> bool {
        in_use(self, tab) && has_the_keyboard(self, tab)
    }

    /// `target=_blank` and `window.open`: from the page in use, at most
    /// once a second.
    pub fn accepts_new_tab(&mut self, tab: &str, now: Instant) -> bool {
        if !in_use(self, tab) {
            return false;
        }
        self.pages
            .get_mut(tab)
            .is_some_and(|kept| not_too_soon(&mut kept.last_new_tab, now, NEW_TAB_EVERY))
    }

    /// A download is offered to the user only from the page in use that
    /// has the keyboard, and not in a burst.
    pub fn accepts_download(&mut self, tab: &str, now: Instant) -> bool {
        if !in_use(self, tab) || !has_the_keyboard(self, tab) {
            return false;
        }
        self.pages
            .get_mut(tab)
            .is_some_and(|kept| not_too_soon(&mut kept.last_download, now, DOWNLOAD_EVERY))
    }
}
