//! The browser tab of a pane (PLAN §3.7, §3H). `state` keeps the pages and
//! when they show; `page` is the WebKit page itself; `address_policy` says
//! what an address is and where a page may go. What the workspace
//! does with them lives in `workspace/browser_*`.
#![cfg(target_os = "macos")]

pub mod address_policy;
pub mod page;
pub mod place_policy;
pub mod requests;
pub mod state;
pub mod zoom_policy;

#[cfg(test)]
mod test;
