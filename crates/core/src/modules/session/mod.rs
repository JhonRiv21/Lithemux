mod application;
mod domain;
mod error;
mod infrastructure;
mod ports;

pub use application::arrange_sessions::{
    pin_session, reorder_pins, reorder_sessions, set_title, unpin_session,
};
pub use application::create_session::create_session;
pub use application::find_session::{
    find_session_by_id, get_session, list_all_sessions, list_sessions,
};
pub use application::follow_claude_session::follow_claude_session;
pub use application::move_session::{MovePorts, Moved, RenameCause, move_session};
pub use application::note_message::{mark_read, note_message, note_request};
pub use application::record_activity::{
    apply_state, forget_claude_version, move_state, record_activity, record_claude_version,
};
pub use application::remove_session::remove_session;
pub use application::settle_after_restart::hibernate_what_was_left_running;
pub use application::update_session::{set_cwd, set_keep_alive, set_kind, set_model, set_role};
pub use domain::activity_age::ActivityAge;
pub use domain::conversation_folder_policy::{CONVERSATION_NOT_FOUND, conversation_folder};
pub use domain::hibernation_policy::{
    Pressure, Running, VALVE_INTERVAL_SECONDS, VALVE_WARNING_QUIET_SECONDS, is_due_for_hibernation,
    pick_for_memory_valve,
};
pub use domain::kind::Kind;
pub use domain::messaging_name::messaging_name;
pub use domain::profile::Profile;
pub use domain::session::{NewSession, Session};
pub use domain::session_ref::SessionRef;
pub use domain::sidebar_filter_policy::{
    CategoryView, FilterCounts, Listed, ListedCategory, SidebarView, Visibility, filter_counts,
    is_searching, sidebar_view, visibility,
};
pub use domain::state::State;
pub use error::SessionError;
pub use infrastructure::sqlite_session_repository::SqliteSessionRepository;
pub use infrastructure::sqlite_session_transaction::SqliteSessionTransaction;
pub use ports::session_repository::SessionRepository;
pub use ports::session_transaction::SessionTransaction;
