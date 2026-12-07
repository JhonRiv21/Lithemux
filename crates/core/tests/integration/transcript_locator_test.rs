use std::fs;
use std::path::PathBuf;

use lithemux_core::modules::category::get_category;
use lithemux_core::modules::launch::{
    ClaudeProjectsTranscriptLocator, LaunchEnvironment, LaunchPorts, ShellMode, TranscriptLocator,
    plan_launch,
};
use lithemux_core::modules::session::Kind;

use crate::support::fake_shell_probe::FakeShellProbe;
use crate::support::in_memory_launch_ports::{
    FixedHookBinary, HOOK_PATH, InMemoryConversations, InMemoryLocks,
};
use crate::support::in_memory_store::{InMemoryBoards, InMemoryStore};
use crate::support::recording_ports::RecordingNotices;
use crate::support::sample_data::{add_category, add_session};

const ID: &str = "7d1c3f52-9a7e-4c1b-8f3e-2b9d5a6c2222";

fn write_transcript(home: &std::path::Path, project: &str, id: &str) {
    let dir = home.join(".claude/projects").join(project);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join(format!("{id}.jsonl")), "{}\n").unwrap();
}

// PLAN §0.3: ~/.claude/projects/*/<claude_session_id>.jsonl
#[test]
fn a_transcript_is_found_in_any_project_folder() {
    let home = tempfile::tempdir().unwrap();
    let locator = ClaudeProjectsTranscriptLocator::in_config_dir(home.path().join(".claude"));
    assert!(!locator.exists(ID), "no projects folder yet");

    write_transcript(
        home.path(),
        "-Users-x-other",
        "ffffffff-0000-4000-8000-000000000000",
    );
    assert!(!locator.exists(ID));

    write_transcript(home.path(), "-Users-x-work", ID);
    assert!(locator.exists(ID));
}

// PLAN principle 4: only a well-formed id is ever turned into a path
#[test]
fn a_malformed_id_never_matches() {
    let home = tempfile::tempdir().unwrap();
    write_transcript(home.path(), "p", "x");
    fs::write(home.path().join(".claude/secret.jsonl"), "{}").unwrap();
    let locator = ClaudeProjectsTranscriptLocator::in_config_dir(home.path().join(".claude"));
    assert!(!locator.exists("x"));
    assert!(!locator.exists("../secret"));
    assert!(!locator.exists(""));
}

// PLAN §0.7: --session-id vs --resume depending on the transcript, with a temporary HOME
#[test]
fn the_launcher_resumes_only_when_the_transcript_exists_on_disk() {
    let home = tempfile::tempdir().unwrap();
    let store = InMemoryStore::new();
    add_category(&store, &InMemoryBoards::default(), "demo");
    let session = add_session(&store, &store, "demo/ejecutora", Kind::Member);
    let claude_id = session.claude_session_id.clone().unwrap();
    let category = get_category(&store, "demo").unwrap();

    let probe = FakeShellProbe::new()
        .executable("/bin/claude")
        .executable(HOOK_PATH)
        .answers(
            ShellMode::LoginInteractive,
            "command -v claude",
            "/bin/claude",
        );
    let locator = ClaudeProjectsTranscriptLocator::in_config_dir(home.path().join(".claude"));
    let ports = LaunchPorts {
        categories: &store,
        sessions: &store,
        settings: &store,
        shell: &probe,
        notices: &RecordingNotices::default(),
        hook_binary: &FixedHookBinary,
        transcripts: &locator,
        locks: &InMemoryLocks::default(),
        conversations: &InMemoryConversations::default(),
    };
    let environment = LaunchEnvironment {
        shell: PathBuf::from("/fake/zsh"),
        lithemux_home: None,
    };

    let fresh = plan_launch(&ports, &environment, &category, &session).unwrap();
    assert_eq!(
        fresh.args[..2],
        ["--session-id".to_string(), claude_id.clone()]
    );

    write_transcript(home.path(), "-work-demo", &claude_id);
    let resumed = plan_launch(&ports, &environment, &category, &session).unwrap();
    assert_eq!(resumed.args[..2], ["--resume".to_string(), claude_id]);
}

// PLAN §3I.8 (D-82): `--resume` run in a folder finds the conversation
// kept for that folder, `~/.claude/projects/<folder coded>/<id>.jsonl`,
// with every character that is not a letter or a digit coded as `-`.
#[test]
fn a_transcript_is_found_for_the_folder_it_was_started_in() {
    let home = tempfile::tempdir().unwrap();
    let locator = ClaudeProjectsTranscriptLocator::in_config_dir(home.path().join(".claude"));
    write_transcript(home.path(), "-Users-x-work", ID);
    assert!(locator.exists_for(ID, "/Users/x/work"));
    assert!(!locator.exists_for(ID, "/Users/x"));
    assert!(!locator.exists_for(ID, "/Users/x/work/api"));
    assert!(!locator.exists_for("../secret", "/Users/x/work"));
}

// The folder of the bug: Claude Code's memory folder, dots and all.
#[test]
fn a_folder_with_dots_is_coded_like_any_other_character() {
    let home = tempfile::tempdir().unwrap();
    let locator = ClaudeProjectsTranscriptLocator::in_config_dir(home.path().join(".claude"));
    write_transcript(home.path(), "-Users-x--claude-projects--Users-x-memory", ID);
    assert!(locator.exists_for(ID, "/Users/x/.claude/projects/-Users-x/memory"));
    assert!(!locator.exists_for(ID, "/Users/x/memory"));
}

// PLAN §3I.8: Claude Code's folder is no place to work in.
#[test]
fn claude_codes_own_folder_and_what_is_inside_it_are_told_apart() {
    let home = tempfile::tempdir().unwrap();
    let config = home.path().join(".claude");
    fs::create_dir_all(config.join("projects/-Users-x/memory")).unwrap();
    let locator = ClaudeProjectsTranscriptLocator::in_config_dir(&config);
    let text = |path: PathBuf| path.to_string_lossy().into_owned();
    assert!(locator.is_claude_folder(&text(config.clone())));
    assert!(locator.is_claude_folder(&text(config.join("projects/-Users-x/memory"))));
    assert!(!locator.is_claude_folder(&text(home.path().to_path_buf())));
    assert!(!locator.is_claude_folder(&text(home.path().join(".claude-notes"))));
}

/// The project folder of a real path: every character that is not a letter
/// or a digit becomes `-` (D-82).
fn project_of(folder: &std::path::Path) -> String {
    folder
        .to_string_lossy()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect()
}

// Audit of 3I, 5: `claude` started through a symlink works in the real
// folder, and keeps its conversation there.
#[test]
fn a_folder_reached_through_a_symlink_is_looked_up_by_its_real_path() {
    let home = tempfile::tempdir().unwrap();
    let real = home.path().join("work/api");
    fs::create_dir_all(&real).unwrap();
    let link = home.path().join("api-link");
    std::os::unix::fs::symlink(&real, &link).unwrap();
    let real = real.canonicalize().unwrap();
    write_transcript(home.path(), &project_of(&real), ID);
    let locator = ClaudeProjectsTranscriptLocator::in_config_dir(home.path().join(".claude"));
    assert!(locator.exists_for(ID, &link.to_string_lossy()));
    assert!(locator.exists_for(ID, &real.to_string_lossy()));
}

// Audit of 3I, 6: Claude Code's folder is told apart however the path is
// written: a trailing slash, `..`, other letter case (macOS does not tell
// them apart) or a symlink.
#[test]
fn claude_codes_folder_is_told_apart_however_the_path_is_written() {
    let home = tempfile::tempdir().unwrap();
    let config = home.path().join(".claude");
    fs::create_dir_all(config.join("projects/memory")).unwrap();
    fs::create_dir_all(home.path().join("work")).unwrap();
    let link = home.path().join("notes");
    std::os::unix::fs::symlink(config.join("projects"), &link).unwrap();
    let locator = ClaudeProjectsTranscriptLocator::in_config_dir(&config);
    let base = home.path().to_string_lossy().into_owned();
    for inside in [
        format!("{base}/.claude/projects/"),
        format!("{base}/.claude/projects/../projects/memory"),
        format!("{base}/work/../.claude/projects"),
        format!("{base}/.CLAUDE/Projects/memory"),
        link.to_string_lossy().into_owned(),
    ] {
        assert!(locator.is_claude_folder(&inside), "{inside}");
    }
    for outside in [
        format!("{base}/.claude/../work"),
        format!("{base}/.claude/../not-there"),
        format!("{base}/work/"),
    ] {
        assert!(!locator.is_claude_folder(&outside), "{outside}");
    }
}

// The same, through `locate_root`: what a category would get as its root.
#[test]
fn a_root_inside_claude_codes_folder_is_refused_however_it_is_written() {
    use lithemux_core::modules::category::{CategoryError, FsDirectories, locate_root};
    let home = tempfile::tempdir().unwrap();
    let config = home.path().join(".claude");
    fs::create_dir_all(config.join("projects")).unwrap();
    fs::create_dir_all(home.path().join("work")).unwrap();
    let locator = ClaudeProjectsTranscriptLocator::in_config_dir(&config);
    let refused = |path: PathBuf| {
        matches!(
            locate_root(&FsDirectories, &locator, &path),
            Err(CategoryError::ClaudeFolder(_))
        )
    };
    assert!(refused(home.path().join(".claude/projects/../projects/")));
    assert!(refused(home.path().join(".CLAUDE/projects")));
    assert!(!refused(home.path().join(".claude/../work")));
}
