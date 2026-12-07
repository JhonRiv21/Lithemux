//! The page tabs of the workspace (PLAN §3H): open one, keep the pages in
//! step with the layout, and take what each page tells.
#![cfg(target_os = "macos")]

use std::time::Instant;

use gpui::{Context, Task, Window};
use lithemux_core::modules::workspace::is_page_tab;
use lithemux_core::platform::process::local_page::{local_page_url, open_in_the_browser};
use lithemux_webview::page::PageEvent;

use super::view::Workspace;
use crate::browser::address_policy::may_open;
use crate::browser::page::open_page;
use crate::i18n::Message;

/// What a new tab opens.
const BLANK: &str = "about:blank";

/// Where the pages tell what they do: the sender each page keeps, with its
/// tab, and the task that hands every event to the workspace.
pub(super) type PageEvents = async_channel::Sender<(String, PageEvent)>;

impl Workspace {
    pub(super) fn listen_to_the_pages(
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> (PageEvents, Task<()>) {
        let (events, received) = async_channel::unbounded::<(String, PageEvent)>();
        let listening = cx.spawn_in(window, async move |this, cx| {
            while let Ok((tab, event)) = received.recv().await {
                let handed = this.update_in(cx, |this, window, cx| {
                    this.page_did(&tab, event, window, cx);
                });
                if handed.is_err() {
                    return;
                }
            }
        });
        (events, listening)
    }

    /// A blank page as a new tab of the pane (◎, cmd+shift+B), with the
    /// keyboard in its address.
    pub(super) fn open_browser(&mut self, pane: u32, window: &mut Window, cx: &mut Context<Self>) {
        let tab = self.open_page_in(pane, BLANK, window, cx);
        self.focus_the_address(&tab, window, cx);
    }

    /// A port of a session (PLAN §2.2, §3H): its page as a tab of the pane
    /// the session is in, or of the focused one.
    pub fn open_port_of(
        &mut self,
        session: &str,
        port: u16,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let pane = self
            .layout
            .pane_of(session)
            .unwrap_or(self.layout.active_pane().id);
        let url = local_page_url(port);
        let tab = match self.page_of_pane_at(pane, &url) {
            Some(open) => {
                self.layout.select_tab(&open);
                self.changed(window, cx);
                open
            }
            None => self.open_page_in(pane, &url, window, cx),
        };
        self.give_the_page_the_keyboard(&tab, window, cx);
    }

    /// A page tab of the pane already at `url` (WebKit adds a final slash).
    fn page_of_pane_at(&self, pane: u32, url: &str) -> Option<String> {
        let same = |other: &str| other.trim_end_matches('/') == url.trim_end_matches('/');
        let pane = self.layout.pane(pane)?;
        pane.tabs
            .iter()
            .find(|tab| self.layout.page_url(tab).is_some_and(same))
            .cloned()
    }

    /// `url` as a new page tab of the pane, on show. Returns its tab.
    pub fn open_page_in(
        &mut self,
        pane: u32,
        url: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> String {
        let tab = self.layout.open_page(pane, url);
        self.changed(window, cx);
        tab
    }

    /// The pages follow the layout: made when their tab first shows, gone
    /// with their tab. On every change and every frame, so that no way of
    /// changing the layout can leave a page behind.
    pub(super) fn follow_the_pages(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.follow_the_addresses(window, cx);
        let window: &Window = window;
        let events = self.page_events.clone();
        let refused = self
            .browsers
            .follow(&self.layout, Instant::now(), |tab, url| {
                let (events, tab) = (events.clone(), tab.to_string());
                open_page(window, url, move |event| {
                    let _ = events.try_send((tab.clone(), event));
                })
            });
        if let Some(error) = refused.first() {
            let problem = Message::with("error.internal", "detail", error.to_string());
            self.notice = Some(self.texts.say(&problem));
        }
    }

    fn page_did(
        &mut self,
        tab: &str,
        event: PageEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(pane) = self.layout.pane_of(tab) else {
            return;
        };
        match event {
            PageEvent::Clicked => self.page_clicked(tab, pane, window, cx),
            PageEvent::Title(title) => self.browsers.set_title(tab, &title),
            PageEvent::Loading(url) => {
                self.browsers.set_loading(tab, true);
                self.page_went_to(tab, &url, cx);
                self.show_the_address(tab, &url, window, cx);
            }
            PageEvent::Loaded(url) => {
                self.browsers.set_loading(tab, false);
                self.page_went_to(tab, &url, cx);
                self.show_the_address(tab, &url, window, cx);
            }
            PageEvent::OpenInTab(url) => {
                if self.browsers.accepts_new_tab(tab, Instant::now()) {
                    if may_open(&url) {
                        self.open_page_in(pane, &url, window, cx);
                    } else {
                        self.refused(&url);
                    }
                }
            }
            PageEvent::Refused(url) => {
                if self.browsers.shown_page(tab).is_some() {
                    self.refused(&url);
                }
            }
            // The first offer stays until it is opened or ignored: a page
            // must not change the address just before the click.
            PageEvent::Download(url) => {
                if self.offered_download.is_none()
                    && self.browsers.accepts_download(tab, Instant::now())
                {
                    self.offered_download = Some(url);
                }
            }
            PageEvent::Key(key) => {
                if self.browsers.accepts_key(tab) {
                    self.key_from_a_page(pane, &key, window, cx);
                }
            }
        }
        cx.notify();
    }

    /// A click a page tells of: only with the pointer on that page, on
    /// screen (audit of 3H, 2). Its pane takes the focus, and gpui's focus
    /// leaves whatever field had it.
    fn page_clicked(&mut self, tab: &str, pane: u32, window: &mut Window, cx: &mut Context<Self>) {
        let pointer = window.mouse_position();
        let pointer = (f64::from(pointer.x), f64::from(pointer.y));
        if !self.browsers.accepts_click(tab, pointer) {
            return;
        }
        self.browsers.clicked(tab);
        self.end_the_dictations_for_a_click(cx);
        window.focus(&self.focus_handle, cx);
        if self.layout.active_pane().id != pane {
            self.layout.focus_pane(pane);
            self.changed(window, cx);
        }
    }

    /// The download a page offered, opened in the user's browser by the
    /// user's own click.
    pub(super) fn open_the_offered_download(&mut self, cx: &mut Context<Self>) {
        if let Some(url) = self.offered_download.take() {
            self.hand_to_the_system(&url);
        }
        cx.notify();
    }

    fn page_went_to(&mut self, tab: &str, url: &str, cx: &mut Context<Self>) {
        if self.layout.page_url(tab) != Some(url) {
            self.layout.set_page_url(tab, url);
            self.save_soon(cx);
        }
    }

    pub(super) fn refused(&mut self, url: &str) {
        let message = Message::with("workspace.page_refused", "address", url);
        self.notice = Some(self.texts.say(&message));
    }

    /// To the user's browser; what it cannot take is said.
    pub(super) fn hand_to_the_system(&mut self, url: &str) {
        if open_in_the_browser(url).is_err() {
            self.refused(url);
        }
    }

    /// cmd+1…9 pressed in a page: the tab at that place of its pane.
    fn key_from_a_page(
        &mut self,
        pane: u32,
        key: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let place = key
            .strip_prefix("cmd-")
            .and_then(|digit| digit.parse::<usize>().ok())
            .filter(|place| (1..=9).contains(place));
        if let Some(place) = place {
            self.layout.focus_pane(pane);
            self.layout.show_tab_at(place - 1);
            self.changed(window, cx);
        }
    }

    /// The page tab on show in the focused pane.
    pub(super) fn page_in_focus(&self) -> Option<String> {
        let tab = self.layout.active_pane().active_tab()?;
        is_page_tab(tab).then(|| tab.to_string())
    }

    /// What covers the window (the palette, a menu, a dragged tab) hides
    /// every page: they are drawn over gpui (D-64).
    pub fn cover_the_pages(&mut self, covered: bool) {
        self.browsers.set_covered(covered);
    }

    /// Where a tooltip of the workspace is: the page under it hides, and
    /// the keyboard stays where it was (audit of 3H, 8).
    pub fn show_the_tooltip_over_the_pages(
        &mut self,
        tooltip: Option<lithemux_webview::page::Place>,
    ) {
        self.browsers.set_tooltip(tooltip);
    }

    /// The keyboard leaves the pages for gpui, as when the palette opens.
    pub fn take_the_keyboard_from_the_pages(&mut self) {
        self.browsers.focus(None);
    }
}
