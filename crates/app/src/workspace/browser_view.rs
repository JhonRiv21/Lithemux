//! How a page tab is painted (PLAN §3H): its name in the tab bar, and the
//! place of its page, measured on every frame.
#![cfg(target_os = "macos")]

use gpui::{AnyElement, Context, canvas, div, prelude::*, px, rgb};
use lithemux_webview::page::{Page, Place};

use super::browser_bar::PageCommand;
use super::tab_view::{TabInfo, id_of};
use super::view::Workspace;
use crate::browser::place_policy::in_whole_points;
use crate::i18n::Message;
use crate::sidebar::status::Status;
use crate::theme;

impl Workspace {
    /// A page tab is named by its page's title, or by its address until
    /// the page says one.
    pub(super) fn page_tab_info(&self, tab: &str) -> TabInfo {
        let title = self
            .browsers
            .title(tab)
            .or_else(|| self.layout.page_url(tab))
            .map(str::to_string)
            .unwrap_or_else(|| self.texts.get("workspace.browser_tab"));
        TabInfo {
            session_id: tab.to_string(),
            title: title.into(),
            status: Status::NotRunning,
            is_page: true,
        }
    }

    /// The bar of the page, then the page.
    pub(super) fn render_page_content(&self, tab: &str, cx: &mut Context<Self>) -> AnyElement {
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .child(self.render_page_bar(tab, cx))
            .child(self.render_page_place(tab))
            .into_any_element()
    }

    fn render_page_bar(&self, tab: &str, cx: &mut Context<Self>) -> impl IntoElement {
        let page = self.browsers.page(tab);
        let can = |ask: fn(&Page) -> bool| page.as_deref().is_some_and(ask);
        let reload_or_stop = if self.browsers.is_loading(tab) {
            (PageCommand::Stop, "✕", "workspace.page_stop", true)
        } else {
            (PageCommand::Reload, "⟳", "workspace.page_reload", true)
        };
        let before_the_address = [
            (
                PageCommand::Back,
                "←",
                "workspace.page_back",
                can(Page::can_go_back),
            ),
            (
                PageCommand::Forward,
                "→",
                "workspace.page_forward",
                can(Page::can_go_forward),
            ),
            reload_or_stop,
        ];
        let outside = (
            PageCommand::OpenOutside,
            "↗",
            "workspace.page_open_outside",
            self.is_web(tab),
        );
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap_1()
            .px_1()
            .py_1()
            .bg(rgb(theme::colors().sidebar))
            .border_b_1()
            .border_color(rgb(theme::colors().border))
            .children(before_the_address.map(|button| self.page_button(tab, button, cx)))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .children(self.addresses.get(tab).cloned()),
            )
            .child(self.page_button(tab, outside, cx))
    }

    /// Only a web address goes to the user's browser.
    fn is_web(&self, tab: &str) -> bool {
        self.layout
            .page_url(tab)
            .is_some_and(|url| url.starts_with("http://") || url.starts_with("https://"))
    }

    fn page_button(
        &self,
        tab: &str,
        (command, glyph, label, enabled): (PageCommand, &'static str, &str, bool),
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let owner = tab.to_string();
        div()
            .id(id_of("page-button", 0, &format!("{tab}-{command:?}")))
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .w(px(26.0))
            .h(px(22.0))
            .rounded_sm()
            .text_sm()
            .text_color(rgb(theme::colors().text_muted))
            .tooltip(crate::app_shell::tooltip::over_pages(self.texts.get(label)))
            .when(!enabled, |button| button.opacity(0.35))
            .when(enabled, |button| {
                button
                    .hover(|style| {
                        style
                            .bg(rgb(theme::colors().surface_active))
                            .text_color(rgb(theme::colors().text))
                    })
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.page_command(&owner, command, cx);
                    }))
            })
            .child(glyph)
            .into_any_element()
    }

    /// Where the page goes: the pane's content, measured as gpui lays it
    /// out on every frame, so the page follows any change of size.
    fn render_page_place(&self, tab: &str) -> AnyElement {
        let page = self.browsers.shown_page(tab);
        let kept_place = self.browsers.place_of(tab);
        let place = canvas(
            |_, _, _| {},
            move |bounds, _, _, _| {
                let place = in_whole_points(Place {
                    x: f64::from(bounds.origin.x),
                    y: f64::from(bounds.origin.y),
                    width: f64::from(bounds.size.width),
                    height: f64::from(bounds.size.height),
                });
                // Where a click must fall to count (audit of 3H, 2).
                if let Some(kept) = &kept_place {
                    kept.set(Some(place));
                }
                if let Some(page) = &page {
                    let _ = page.place(place);
                }
            },
        )
        .size_full();
        div()
            .flex_1()
            .min_h_0()
            .bg(rgb(theme::colors().window))
            .child(place)
            .into_any_element()
    }

    /// A download a page offered (audit of 3H, 3): it opens in the user's
    /// browser only on the user's click.
    pub(super) fn render_download_offer(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let url = self.offered_download.clone()?;
        let action = |id: &'static str, label: String| {
            div()
                .id(id)
                .px_2()
                .rounded_sm()
                .bg(rgb(theme::colors().surface_active))
                .text_color(rgb(theme::colors().text))
                .hover(|style| style.bg(rgb(theme::colors().surface_hover)))
                .child(label)
        };
        let message = Message::with("workspace.download_offered", "address", url);
        Some(
            div()
                .flex()
                .items_center()
                .gap_2()
                .px_2()
                .py_1()
                .text_sm()
                .text_color(rgb(theme::colors().text_muted))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .child(self.texts.say(&message)),
                )
                .child(
                    action("download-open", self.texts.get("workspace.download_open"))
                        .on_click(cx.listener(|this, _, _, cx| this.open_the_offered_download(cx))),
                )
                .child(
                    action(
                        "download-dismiss",
                        self.texts.get("workspace.download_dismiss"),
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.offered_download = None;
                        cx.notify();
                    })),
                )
                .into_any_element(),
        )
    }
}
