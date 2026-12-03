//! The bar of a page tab (PLAN §3H, «Barra de la página»): back, forward,
//! reload or stop, the address field, and «open in your browser».
#![cfg(target_os = "macos")]

use gpui::{Context, Entity, Focusable, Window, prelude::*};

use super::view::Workspace;
use crate::browser::address_policy::{AddressProblem, address_of};
use crate::text_field::{TextField, TextFieldEvent};

/// What the bar of a page asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum PageCommand {
    Back,
    Forward,
    Reload,
    Stop,
    OpenOutside,
}

impl Workspace {
    /// The address field of each page tab on show, made the first time it
    /// shows; the fields of tabs that are gone go with them.
    pub(super) fn follow_the_addresses(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let layout = &self.layout;
        self.addresses
            .retain(|tab, _| layout.page_url(tab).is_some());
        let missing: Vec<(String, String)> = self
            .layout
            .visible_pages()
            .into_iter()
            .filter(|tab| !self.addresses.contains_key(*tab))
            .filter_map(|tab| Some((tab.to_string(), self.layout.page_url(tab)?.to_string())))
            .collect();
        for (tab, url) in missing {
            let field = self.address_field(&tab, &url, window, cx);
            self.addresses.insert(tab, field);
        }
    }

    fn address_field(
        &mut self,
        tab: &str,
        url: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<TextField> {
        let placeholder = self.texts.get("workspace.page_address");
        let field = cx.new(|cx| TextField::new(url, placeholder, cx));
        let owner = tab.to_string();
        cx.subscribe_in(&field, window, move |this, field, event, window, cx| {
            this.address_did(&owner, field, event, window, cx);
        })
        .detach();
        // The page had AppKit's keyboard: the field needs it back.
        let handle = field.focus_handle(cx);
        cx.on_focus(&handle, window, |this, _, _| this.browsers.focus(None))
            .detach();
        field
    }

    fn address_did(
        &mut self,
        tab: &str,
        field: &Entity<TextField>,
        event: &TextFieldEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            TextFieldEvent::Submitted => {
                let typed = field.read(cx).text().to_string();
                match address_of(&typed) {
                    Ok(url) => {
                        if let Some(page) = self.browsers.page(tab) {
                            let _ = page.load(&url);
                        }
                        self.layout.set_page_url(tab, &url);
                        self.save_soon(cx);
                        field.update(cx, |field, cx| field.set_text(&url, cx));
                        self.give_the_page_the_keyboard(tab, window, cx);
                    }
                    Err(AddressProblem::Empty) => {}
                    Err(AddressProblem::NotAllowed(_)) => self.refused(&typed),
                }
            }
            TextFieldEvent::Cancelled => {
                let url = self.layout.page_url(tab).unwrap_or_default().to_string();
                field.update(cx, |field, cx| field.set_text(&url, cx));
                self.give_the_page_the_keyboard(tab, window, cx);
            }
        }
        cx.notify();
    }

    pub(super) fn give_the_page_the_keyboard(
        &mut self,
        tab: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        window.focus(&self.focus_handle, cx);
        self.browsers.focus(Some(tab));
    }

    /// The field follows the page, unless the user is typing in it.
    pub(super) fn show_the_address(
        &mut self,
        tab: &str,
        url: &str,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let Some(field) = self.addresses.get(tab) else {
            return;
        };
        if !field.focus_handle(cx).is_focused(window) {
            field.update(cx, |field, cx| field.set_text(url, cx));
        }
    }

    /// The keyboard in the address of the page tab, as a new tab opens.
    pub(super) fn focus_the_address(
        &mut self,
        tab: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(field) = self.addresses.get(tab) {
            self.browsers.focus(None);
            window.focus(&field.focus_handle(cx), cx);
        }
    }

    /// The zoom of the page in focus; nothing without one.
    pub(super) fn zoom_the_page(&mut self, to: impl Fn(f64) -> f64, cx: &mut Context<Self>) {
        let Some(tab) = self.page_in_focus() else {
            return;
        };
        let Some(page) = self.browsers.page(&tab) else {
            return;
        };
        let zoom = to(self.browsers.zoom(&tab));
        if page.zoom(zoom).is_ok() {
            self.browsers.set_zoom(&tab, zoom);
        }
        cx.notify();
    }

    pub(super) fn page_command(&mut self, tab: &str, command: PageCommand, cx: &mut Context<Self>) {
        let Some(page) = self.browsers.page(tab) else {
            return;
        };
        let _ = match command {
            PageCommand::Back => page.back(),
            PageCommand::Forward => page.forward(),
            PageCommand::Reload => page.reload(),
            PageCommand::Stop => {
                // WebKit does not say that a stopped load ended.
                self.browsers.set_loading(tab, false);
                page.stop()
            }
            PageCommand::OpenOutside => {
                let url = page
                    .url()
                    .or_else(|| self.layout.page_url(tab).map(str::to_string));
                self.hand_to_the_system(&url.unwrap_or_default());
                Ok(())
            }
        };
        cx.notify();
    }
}
