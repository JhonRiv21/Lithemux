mod application;
mod domain;
mod error;
mod infrastructure;
mod ports;

pub use application::claude_inspection::{ClaudeInspection, ClaudeInstallation};
pub use application::ensure_closed::ensure_closed;
pub use application::hook_inspection::HookInspection;
pub use application::inspect_claude::inspect_claude;
pub use application::inspect_hook::inspect_hook;
pub use application::installed_claude::installed_claude_version;
pub use application::launch_ports::LaunchPorts;
pub use application::open_session::open_session;
pub use application::plan_launch::plan_launch;
pub use application::prepare_launch::prepare_launch;
pub use application::prepared_launch::PreparedLaunch;
pub use application::resolve_claude::resolve_claude;
pub use application::resolved_claude::ResolvedClaude;
pub use application::session_folders::{
    Candidates, FolderPorts, MisplacedSession, check_session_folder, misplaced_sessions,
    put_back_sessions, set_session_folder,
};
pub use domain::claude_candidates::{TEMPORARY_ROOTS, candidate_paths, is_injected_wrapper};
pub use domain::claude_path_policy::{ClaudePathProblem, PathKind, claude_path_problem};
pub use domain::claude_plan::{ClaudeLaunch, claude_plan};
pub use domain::claude_update::{LiveSession, Update, is_newer_version, sessions_to_update};
pub use domain::claude_version::parse_version_output;
pub use domain::conversation_in_use::{
    CLAUDE_PROGRAM, CONVERSATION_FLAGS, conversation_in, runs_conversation,
};
pub use domain::hook_dry_run::{HookDryRun, HookRunOutput};
pub use domain::hooks_settings::{HOOK_BIN_NAME, HOOK_BINDINGS, HookBinding, hooks_settings_json};
pub use domain::launch_environment::LaunchEnvironment;
pub use domain::launch_plan::LaunchPlan;
pub use domain::shell_plan::shell_plan;
pub use error::LaunchError;
pub use infrastructure::command_line_conversations::CommandLineConversations;
pub use infrastructure::flock_session_locks::FlockSessionLocks;
pub use infrastructure::login_shell_probe::{LoginShellProbe, path_kind_on_disk};
pub use infrastructure::process_hook_probe::ProcessHookProbe;
pub use infrastructure::sibling_hook_binary::SiblingHookBinary;
pub use infrastructure::terminal_session_runner::TerminalSessionRunner;
pub use infrastructure::transcript_locator::ClaudeProjectsTranscriptLocator;
pub use ports::conversation_processes::ConversationProcesses;
pub use ports::hook_binary::HookBinary;
pub use ports::hook_probe::HookProbe;
pub use ports::launch_notices::LaunchNotices;
pub use ports::session_locks::{HeldSessionLock, SessionLocks};
pub use ports::session_runner::SessionRunner;
pub use ports::shell_probe::{ShellMode, ShellProbe};
pub use ports::transcript_locator::TranscriptLocator;
