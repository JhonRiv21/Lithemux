//! The browser tab of lithemux (PLAN §3.7, §3H): a web page in a pane, as a `WKWebView`
//! that is a child of the window's view. Made with `wry`; the only thing
//! `wry` does not offer, the WebKit configuration, is in `configuration`.
//! In every build of the app on macOS.

#![cfg(target_os = "macos")]

mod configuration;
mod message;
pub mod page;

#[cfg(test)]
mod test;
