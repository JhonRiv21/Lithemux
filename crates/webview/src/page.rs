use std::rc::Rc;

use objc2::MainThreadMarker;
use raw_window_handle::HasWindowHandle;
use wry::dpi::{LogicalPosition, LogicalSize};
use wry::{
    NewWindowResponse, PageLoadEvent, Rect, WebView, WebViewBuilder, WebViewBuilderExtMacos,
    WebViewExtMacOS,
};

use objc2_app_kit::{NSEvent, NSEventModifierFlags};

use crate::configuration::configuration;
use crate::message::{Hands, Message, TELL_THE_APP, heard};

#[derive(Debug, thiserror::Error)]
pub enum PageError {
    #[error("a web page can only be made on the main thread")]
    NotMainThread,
    #[error(transparent)]
    WebView(#[from] wry::Error),
}

/// What the page tells the app, through WebKit's own delegates and its
/// message handler (no network).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PageEvent {
    /// A click in the page: the window's own view does not see it.
    Clicked,
    Title(String),
    /// It started loading this address.
    Loading(String),
    /// It finished loading this address.
    Loaded(String),
    /// A link with `target=_blank`, or `window.open`, asked for this.
    OpenInTab(String),
    /// A download, left to the system's browser.
    Download(String),
    /// A navigation to an address the page may not go to.
    Refused(String),
    /// A shortcut of the app pressed while the page has the keyboard, which
    /// AppKit gives to the page and not to the app: `cmd-1` … `cmd-9`.
    Key(String),
}

/// Whether WebKit's fraudulent website warning (Safe Browsing) is on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FraudWarning {
    On,
    Off,
}

/// Where the page goes, in logical pixels from the top left of the window's
/// content.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Place {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// A web page on top of the window's view. Dropping it takes it away.
pub struct Page {
    webview: WebView,
}

/// What the user's hands are doing now, as AppKit sees it: a script that
/// posts a click or a shortcut by itself would otherwise take the keyboard
/// or change the tab (PLAN §3H).
fn hands() -> Hands {
    Hands {
        button_down: NSEvent::pressedMouseButtons() != 0,
        command_down: NSEvent::modifierFlags_class().contains(NSEventModifierFlags::Command),
    }
}

fn event_of(text: &str) -> Option<PageEvent> {
    match heard(text, hands())? {
        Message::Click => Some(PageEvent::Clicked),
        Message::Key(key) => Some(PageEvent::Key(key)),
    }
}

/// What WebKit tells, as events of the page.
fn telling(
    builder: WebViewBuilder<'_>,
    events: Rc<dyn Fn(PageEvent)>,
    allows: impl Fn(&str) -> bool + 'static,
) -> WebViewBuilder<'_> {
    let on_message = Rc::clone(&events);
    let on_title = Rc::clone(&events);
    let on_load = Rc::clone(&events);
    let on_window = Rc::clone(&events);
    let on_download = Rc::clone(&events);
    let on_navigation = events;
    builder
        .with_ipc_handler(move |request| {
            if let Some(event) = event_of(request.body()) {
                on_message(event);
            }
        })
        .with_document_title_changed_handler(move |title| on_title(PageEvent::Title(title)))
        .with_on_page_load_handler(move |event, url| {
            on_load(match event {
                PageLoadEvent::Started => PageEvent::Loading(url),
                PageLoadEvent::Finished => PageEvent::Loaded(url),
            });
        })
        .with_new_window_req_handler(move |url, _| {
            on_window(PageEvent::OpenInTab(url));
            NewWindowResponse::Deny
        })
        .with_download_started_handler(move |url, _| {
            on_download(PageEvent::Download(url));
            false
        })
        .with_navigation_handler(move |url| {
            let allowed = allows(&url);
            if !allowed {
                on_navigation(PageEvent::Refused(url));
            }
            allowed
        })
}

impl Page {
    /// Opens `url` hidden; it shows once it is placed and shown. What the
    /// page does goes to `events`; it, and every frame in it, may only
    /// load what `allows` says.
    pub fn open(
        window: &impl HasWindowHandle,
        url: &str,
        fraud_warning: FraudWarning,
        events: impl Fn(PageEvent) + 'static,
        allows: impl Fn(&str) -> bool + 'static,
    ) -> Result<Page, PageError> {
        let mtm = MainThreadMarker::new().ok_or(PageError::NotMainThread)?;
        let builder = WebViewBuilder::new()
            .with_webview_configuration(configuration(mtm, fraud_warning == FraudWarning::On))
            .with_initialization_script_for_main_only(TELL_THE_APP, false);
        let webview = telling(builder, Rc::new(events), allows)
            .with_url(url)
            .with_visible(false)
            .with_focused(false)
            .with_accept_first_mouse(true)
            .build_as_child(window)?;
        Ok(Page { webview })
    }

    /// `wry` takes the window for granted when placing or focusing (it
    /// unwraps it): a view that is not in a window is left alone, rather
    /// than panicking in the middle of a frame.
    fn is_in_a_window(&self) -> bool {
        self.webview.webview().window().is_some()
    }

    pub fn place(&self, place: Place) -> Result<(), PageError> {
        if !self.is_in_a_window() {
            return Ok(());
        }
        self.webview.set_bounds(Rect {
            position: LogicalPosition::new(place.x, place.y).into(),
            size: LogicalSize::new(place.width, place.height).into(),
        })?;
        Ok(())
    }

    pub fn show(&self, visible: bool) -> Result<(), PageError> {
        self.webview.set_visible(visible)?;
        Ok(())
    }

    /// The keyboard goes to the page.
    pub fn focus(&self) -> Result<(), PageError> {
        if !self.is_in_a_window() {
            return Ok(());
        }
        self.webview.focus()?;
        Ok(())
    }

    /// The keyboard goes back to the window's own view.
    pub fn give_back_focus(&self) -> Result<(), PageError> {
        self.webview.focus_parent()?;
        Ok(())
    }

    pub fn url(&self) -> Option<String> {
        self.webview.url().ok()
    }

    pub fn load(&self, url: &str) -> Result<(), PageError> {
        self.webview.load_url(url)?;
        Ok(())
    }

    pub fn back(&self) -> Result<(), PageError> {
        self.webview.go_back()?;
        Ok(())
    }

    pub fn forward(&self) -> Result<(), PageError> {
        self.webview.go_forward()?;
        Ok(())
    }

    pub fn can_go_back(&self) -> bool {
        self.webview.can_go_back().unwrap_or(false)
    }

    pub fn can_go_forward(&self) -> bool {
        self.webview.can_go_forward().unwrap_or(false)
    }

    pub fn reload(&self) -> Result<(), PageError> {
        self.webview.reload()?;
        Ok(())
    }

    /// Stops what is loading, as the page's own `window.stop()` does.
    pub fn stop(&self) -> Result<(), PageError> {
        self.webview.evaluate_script("window.stop()")?;
        Ok(())
    }

    /// The page's zoom: 1 is its own size.
    pub fn zoom(&self, scale: f64) -> Result<(), PageError> {
        self.webview.zoom(scale)?;
        Ok(())
    }
}
