//! The real page: a WebKit view of the `webview` crate.

use lithemux_webview::page::{FraudWarning, Page, PageError, PageEvent};

use super::address_policy::may_load;
use super::state::{Browsers, Surface};

/// `on` turns the fraudulent website warning on, to measure it (D-74).
const FRAUD_WARNING_VARIABLE: &str = "LITHEMUX_BROWSER_FRAUD_WARNING";

pub type WebBrowsers = Browsers<Page>;

/// A page on the window at `url`, hidden until it is placed and shown.
/// What it does goes to `events`; it, and its frames, only load what `may_load` allows.
pub fn open_page(
    window: &gpui::Window,
    url: &str,
    events: impl Fn(PageEvent) + 'static,
) -> Result<Page, PageError> {
    let warning = match std::env::var(FRAUD_WARNING_VARIABLE).as_deref() {
        Ok("on") => FraudWarning::On,
        _ => FraudWarning::Off,
    };
    Page::open(window, url, warning, events, may_load)
}

/// What WebKit refuses is left as it was: there is no one to tell in the
/// middle of a frame, and the next change tries again.
impl Surface for Page {
    fn show(&self, visible: bool) {
        let _ = Page::show(self, visible);
    }

    fn focus(&self) {
        let _ = Page::focus(self);
    }

    fn give_back_focus(&self) {
        let _ = Page::give_back_focus(self);
    }
}
