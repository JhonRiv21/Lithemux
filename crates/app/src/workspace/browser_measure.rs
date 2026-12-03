//! Measuring the browser without touching the keyboard or the mouse: a
//! page opened, closed and the app quit at times the environment says.
#![cfg(target_os = "macos")]

use gpui::{Context, Window};

use super::view::Workspace;

impl Workspace {
    /// For measuring without touching the keyboard or the mouse:
    /// `LITHEMUX_BROWSER_OPEN=1` opens a page in the focused pane at start
    /// (`LITHEMUX_BROWSER_URL`, or a blank one),
    /// `LITHEMUX_BROWSER_CLOSE_AFTER=<s>` closes it and
    /// `LITHEMUX_BROWSER_QUIT_AFTER=<s>` quits the app after that many seconds,
    /// with a page or without one.
    pub(super) fn measure_from_environment(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let seconds = |name: &str| {
            std::env::var(name)
                .ok()
                .and_then(|value| value.parse::<u64>().ok())
                .map(std::time::Duration::from_secs)
        };
        // The quit comes first: a measurement without a page must end too.
        if let Some(after) = seconds("LITHEMUX_BROWSER_QUIT_AFTER") {
            cx.spawn(async move |_, cx| {
                cx.background_executor().timer(after).await;
                cx.update(|cx| cx.quit());
            })
            .detach();
        }
        if std::env::var("LITHEMUX_BROWSER_OPEN").as_deref() != Ok("1") {
            return;
        }
        let pane = self.layout.active_pane().id;
        let url = std::env::var("LITHEMUX_BROWSER_URL").unwrap_or_else(|_| "about:blank".into());
        let tab = self.open_page_in(pane, &url, window, cx);
        if let Some(after) = seconds("LITHEMUX_BROWSER_CLOSE_AFTER") {
            cx.spawn_in(window, async move |this, cx| {
                cx.background_executor().timer(after).await;
                let _ = this.update_in(cx, |this, window, cx| this.close_tab(&tab, window, cx));
            })
            .detach();
        }
    }
}
