//! What the host does once, before it listens: the database, and the
//! sessions an earlier app left as running.

use std::cell::OnceCell;

use lithemux_core::modules::launch::{
    CONVERSATION_FLAGS, FlockSessionLocks, SessionLocks, runs_conversation,
};
use lithemux_core::modules::session::{SqliteSessionRepository, hibernate_what_was_left_running};
use lithemux_core::platform::clock::system_clock::now_unix;
use lithemux_core::platform::log::app_log::{AppLog, Level};
use lithemux_core::platform::process::command_lines::{CommandLine, read_command_lines_with};
use lithemux_core::platform::store::connection::Db;

use super::config::HostConfig;
use super::error::HostError;

/// Opens, and migrates, the database; what it found and what it made of it
/// go to the log.
pub(super) fn open_the_database(config: &HostConfig, log: &AppLog) -> Result<Db, HostError> {
    let found = match Db::open_existing(&config.home) {
        Ok(None) => Found::Nothing,
        Ok(Some(db)) => db.schema_version().map_or(Found::Unreadable, Found::Schema),
        Err(_) => Found::Unreadable,
    };
    let db = Db::open(&config.home).inspect_err(|error| {
        let line = format!("could not open the database: {error}");
        log.write(Level::Error, &line, now_unix());
    })?;
    if let Some(note) = migration_note(found, db.schema_version().ok()) {
        log.write(Level::Info, &note, now_unix());
    }
    Ok(db)
}

/// What there was before the app opened the database.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Found {
    Nothing,
    Schema(i64),
    /// A file that could not be read: it was there, so it was not created.
    Unreadable,
}

/// A database that was made, or moved to a newer schema, says so in the log.
pub fn migration_note(found: Found, now: Option<i64>) -> Option<String> {
    match (found, now?) {
        (Found::Schema(before), now) if before != now => {
            Some(format!("database migrated from schema v{before} to v{now}"))
        }
        (Found::Nothing, now) => Some(format!("database created at schema v{now}")),
        _ => None,
    }
}

/// Nothing of this app runs yet: what the database still has as running
/// was cut short, and is hibernated (PLAN §2.5).
pub(super) fn settle_what_was_left_running(config: &HostConfig, db: &Db) -> Result<(), HostError> {
    let locks = FlockSessionLocks::new(&config.home);
    // Read once, and only if some lock that could be taken kept a live pid:
    // it lists every process.
    let lines: OnceCell<Option<Vec<CommandLine>>> = OnceCell::new();
    hibernate_what_was_left_running(&SqliteSessionRepository::new(db), |session| {
        // The pid is read first: taking the lock writes ours over it. And
        // it is the lock, not the pid, that says whether it is free.
        let pid = locks.holder(&session.id);
        let lock = locks.acquire(&session.id).ok()?;
        let Some(pid) = pid else {
            return Some(lock);
        };
        // A live pid that is still the `claude` of this conversation is an
        // orphan of an app that died, or a terminal: not ours to settle.
        // One the system gave to another process says nothing (PLAN §3E).
        // If the processes cannot be read, the session is left as it is.
        let lines = lines
            .get_or_init(|| read_command_lines_with(&CONVERSATION_FLAGS))
            .as_ref()?;
        let processes = lines.iter().map(|line| (line.pid, line.args.as_slice()));
        let its_claude_runs =
            runs_conversation(pid, session.claude_session_id.as_deref(), processes);
        (!its_claude_runs).then_some(lock)
    })?;
    Ok(())
}
