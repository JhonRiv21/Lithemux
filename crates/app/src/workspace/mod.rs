//! The workspace: up to four panes in a split tree, each with tabs. The
//! layout itself is `core`'s (`modules::workspace`), kept in the database.
//! `view` is the entity, `changes` what the user does to it, `shortcuts` the
//! keyboard and `lifecycle` the sleep and waking of the sessions;
//! `start_policy` and `read_policy` are its decisions, without gpui;
//! `split_view`, `pane_view`, `tab_view` and `tab_drag` paint it. The
//! browser tab (PLAN §3H) is `browser_tab`, `browser_bar`, `browser_view`
//! and `browser_measure`.

mod browser_bar;
mod browser_measure;
mod browser_tab;
mod browser_view;
mod changes;
pub mod close_policy;
pub mod dictation;
pub mod dictation_policy;
mod icon_buttons;
mod lifecycle;
mod pane_view;
pub mod read_policy;
pub mod shortcuts;
mod shown;
mod split_view;
pub mod start_policy;
mod tab_drag;
mod tab_view;
mod view;

#[cfg(test)]
mod test;

pub use shortcuts::bind_keys;
pub use view::Workspace;
