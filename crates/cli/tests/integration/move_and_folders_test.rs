//! PLAN §3I from the command line: `lithemux mv`, and the folder of each
//! conversation (D-82): a root inside Claude Code's folder is refused,
//! `doctor` finds a conversation out of its folder and `set --cwd` and
//! `doctor --fix` put it back.

use std::fs;
use std::path::{Path, PathBuf};

use lithemux_core::modules::category::{CategoryRepository, SqliteCategoryRepository};
use lithemux_core::modules::session::{
    CONVERSATION_NOT_FOUND, Kind, Session, SessionRepository, SqliteSessionRepository, State,
};
use lithemux_core::platform::paths::home::Home;
use lithemux_core::platform::store::connection::Db;

use crate::sandbox::Sandbox;

/// The demo category, and «otra» rooted in a folder of its own.
fn with_two_categories() -> (Sandbox, PathBuf) {
    let sandbox = Sandbox::new().with_demo();
    let other = sandbox.work().join("otra");
    fs::create_dir_all(&other).unwrap();
    let root = other.to_str().unwrap();
    sandbox.run(&["cat", "add", "otra", "--name", "Otra", "--root", root]);
    (sandbox, other)
}

fn stored(sandbox: &Sandbox, category: &str, slug: &str) -> Session {
    let db = Db::open(&Home::new(sandbox.home())).unwrap();
    let category = SqliteCategoryRepository::new(&db)
        .find_by_slug(category)
        .unwrap()
        .unwrap();
    SqliteSessionRepository::new(&db)
        .find(&category.id, slug)
        .unwrap()
        .unwrap()
}

/// The project folder Claude Code keeps a folder's conversations in: every
/// character that is not a letter or a digit becomes `-` (D-82).
fn project_of(folder: &Path) -> String {
    folder
        .to_string_lossy()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect()
}

/// Claude Code keeping the conversation of `session` for `folder`.
fn keep_for(sandbox: &Sandbox, session: &Session, folder: &str) {
    let id = session.claude_session_id.clone().unwrap();
    let dir = sandbox.claude_config().join("projects").join(folder);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join(format!("{id}.jsonl")), "{}\n").unwrap();
}

fn user_home(sandbox: &Sandbox) -> PathBuf {
    let home = sandbox.claude_config().parent().unwrap().join("user");
    fs::create_dir_all(&home).unwrap();
    home
}

// §3I.2c: `lithemux mv <cat>/<session> <category>`
#[test]
fn a_session_moves_and_keeps_its_conversation_and_folder() {
    let (sandbox, _) = with_two_categories();
    let before = stored(&sandbox, "demo", "ejecutora");
    let said = sandbox.run(&["mv", "demo/ejecutora", "otra"]);
    assert!(
        said.contains("Moved demo/ejecutora to otra/ejecutora"),
        "{said}"
    );
    let after = stored(&sandbox, "otra", "ejecutora");
    assert_eq!(after.id, before.id);
    assert_eq!(after.claude_session_id, before.claude_session_id);
    let demo_root = sandbox.work().display().to_string();
    assert_eq!(after.cwd.as_deref(), Some(demo_root.as_str()));
    let status = sandbox.run(&["status", "--json"]);
    assert!(status.contains("\"name\": \"otra-ejecutora\""), "{status}");
}

// §3I.4: a taken name gets a number, and a coordinator arrives as a
// member; both are said.
#[test]
fn a_taken_name_and_a_moved_coordinator_are_said() {
    let (sandbox, _) = with_two_categories();
    sandbox.run(&["new", "otra/planificadora", "--role", "Otra"]);
    let said = sandbox.run(&["mv", "demo/planificadora", "otra"]);
    assert!(said.contains("otra/planificadora-2"), "{said}");
    assert!(said.contains("demo has no coordinator now"), "{said}");
    let moved = stored(&sandbox, "otra", "planificadora-2");
    assert_eq!(moved.kind, Kind::Member);
}

#[test]
fn moving_to_its_own_category_changes_nothing() {
    let (sandbox, _) = with_two_categories();
    let said = sandbox.run(&["mv", "demo/ejecutora", "demo"]);
    assert!(said.contains("already in demo"), "{said}");
    assert!(stored(&sandbox, "demo", "ejecutora").cwd.is_none());
}

#[test]
fn moving_to_a_category_that_does_not_exist_fails_with_the_reason() {
    let (sandbox, _) = with_two_categories();
    let said = sandbox.fail(&["mv", "demo/ejecutora", "nope"]);
    assert!(said.contains("category \"nope\" not found"), "{said}");
    let said = sandbox.fail(&["mv", "demo-ejecutora", "otra"]);
    assert!(said.contains("invalid reference"), "{said}");
}

// §3I.8.3: Claude Code's folder is no category's root.
#[test]
fn a_root_inside_claude_codes_folder_is_refused() {
    let sandbox = Sandbox::new();
    let memory = sandbox.claude_config().join("projects/-Users-x/memory");
    fs::create_dir_all(&memory).unwrap();
    let said = sandbox.fail(&[
        "cat",
        "add",
        "memory",
        "--name",
        "Memory",
        "--root",
        memory.to_str().unwrap(),
    ]);
    assert!(said.contains("Claude Code"), "{said}");
    assert!(!sandbox.run(&["cat", "list"]).contains("memory"));
}

// §3I.8.4: `set --cwd` checks that the conversation is kept there.
#[test]
fn a_folder_is_set_only_where_its_conversation_is() {
    let (sandbox, other) = with_two_categories();
    let session = stored(&sandbox, "demo", "ejecutora");
    // What `claude` started there sees as its folder: the real path.
    let home = user_home(&sandbox).canonicalize().unwrap();
    keep_for(&sandbox, &session, &project_of(&home));
    let refused = sandbox.fail(&["set", "demo/ejecutora", "--cwd", other.to_str().unwrap()]);
    assert!(refused.contains("conversation"), "{refused}");
    assert_eq!(stored(&sandbox, "demo", "ejecutora").cwd, None);

    sandbox.run(&["set", "demo/ejecutora", "--cwd", home.to_str().unwrap()]);
    let home = home.display().to_string();
    assert_eq!(stored(&sandbox, "demo", "ejecutora").cwd, Some(home));

    // One without a conversation yet takes any folder.
    sandbox.run(&["set", "demo/documental", "--cwd", other.to_str().unwrap()]);
}

// §3I.8.4: `doctor` warns, and `doctor --fix` finds the folder among the
// candidates or leaves the session alone.
#[test]
fn doctor_finds_a_conversation_out_of_its_folder_and_fix_puts_it_back() {
    let (sandbox, _) = with_two_categories();
    let in_home = stored(&sandbox, "demo", "ejecutora");
    let lost = stored(&sandbox, "demo", "documental");
    let home = user_home(&sandbox);
    // Claude Code keeps it under the real path; HOME names it through
    // `/var`, a symlink on macOS (audit of 3I, 5).
    keep_for(
        &sandbox,
        &in_home,
        &project_of(&home.canonicalize().unwrap()),
    );
    keep_for(&sandbox, &lost, "-somewhere-else");

    let checked = sandbox.lithemux(&["doctor"]).output().unwrap();
    let said = String::from_utf8_lossy(&checked.stdout);
    assert!(said.contains("demo/ejecutora"), "{said}");
    assert!(said.contains("demo/documental"), "{said}");
    assert!(!said.contains("demo/planificadora"), "{said}");
    assert_eq!(stored(&sandbox, "demo", "ejecutora").cwd, None);

    let fixed = sandbox.lithemux(&["doctor", "--fix"]).output().unwrap();
    let said = String::from_utf8_lossy(&fixed.stdout);
    // The home as the user's environment names it.
    let home = home.display().to_string();
    assert!(said.contains(&home), "{said}");
    assert_eq!(stored(&sandbox, "demo", "ejecutora").cwd, Some(home));
    assert_eq!(stored(&sandbox, "demo", "documental").cwd, None);
}

// Audit of 3I, 3: a refused `--cwd` leaves the rest of the change unwritten.
#[test]
fn a_refused_folder_leaves_the_other_changes_unwritten() {
    let (sandbox, other) = with_two_categories();
    let session = stored(&sandbox, "demo", "ejecutora");
    let home = user_home(&sandbox).canonicalize().unwrap();
    keep_for(&sandbox, &session, &project_of(&home));
    let output = sandbox
        .lithemux(&[
            "set",
            "demo/ejecutora",
            "--role",
            "Something else",
            "--keep-alive",
            "--cwd",
            other.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    let after = stored(&sandbox, "demo", "ejecutora");
    assert_eq!(after.role, session.role);
    assert_eq!(after.keep_alive, session.keep_alive);
    assert_eq!(after.cwd, None);
}

fn with_notice(sandbox: &Sandbox, session: &Session, notice: &str) {
    let db = Db::open(&Home::new(sandbox.home())).unwrap();
    SqliteSessionRepository::new(&db)
        .update_notice(&session.id, Some(notice))
        .unwrap();
}

// Audit of 3I, 4: putting a conversation back in its folder takes away the
// notice that said it was not found.
#[test]
fn setting_the_folder_by_hand_or_by_doctor_clears_the_not_found_notice() {
    let (sandbox, _) = with_two_categories();
    let home = user_home(&sandbox).canonicalize().unwrap();
    let by_hand = stored(&sandbox, "demo", "ejecutora");
    let by_doctor = stored(&sandbox, "demo", "documental");
    for session in [&by_hand, &by_doctor] {
        keep_for(&sandbox, session, &project_of(&home));
        with_notice(&sandbox, session, CONVERSATION_NOT_FOUND);
    }
    sandbox.run(&["set", "demo/ejecutora", "--cwd", home.to_str().unwrap()]);
    sandbox.lithemux(&["doctor", "--fix"]).output().unwrap();
    assert_eq!(stored(&sandbox, "demo", "ejecutora").notice, None);
    assert_eq!(stored(&sandbox, "demo", "documental").notice, None);
}

// Audit of 3I, 4: a hibernated session whose conversation is in no known
// folder is reported, not passed over as fine.
#[test]
fn doctor_reports_a_conversation_found_nowhere() {
    let (sandbox, _) = with_two_categories();
    let session = stored(&sandbox, "demo", "ejecutora");
    let db = Db::open(&Home::new(sandbox.home())).unwrap();
    SqliteSessionRepository::new(&db)
        .update_state(&session.id, State::Hibernated, None, None)
        .unwrap();
    let checked = sandbox.lithemux(&["doctor"]).output().unwrap();
    let said = String::from_utf8_lossy(&checked.stdout);
    let line = said.lines().find(|line| line.contains("demo/ejecutora"));
    assert!(line.is_some_and(|line| line.contains("set")), "{said}");
    assert!(
        !said.contains("every conversation is in its folder"),
        "{said}"
    );
}

// Audit of 3I, 2: a number that came from the messaging name says so.
#[test]
fn a_number_from_the_messaging_name_is_said_as_such() {
    let sandbox = Sandbox::new();
    let root = sandbox.work();
    let root = root.to_str().unwrap();
    for slug in ["a-b", "a", "x"] {
        sandbox.run(&["cat", "add", slug, "--name", slug, "--root", root]);
    }
    sandbox.run(&["new", "a-b/c", "--role", "c"]);
    sandbox.run(&["new", "x/b-c", "--role", "b-c"]);
    let said = sandbox.run(&["mv", "x/b-c", "a"]);
    assert!(said.contains("a/b-c-2"), "{said}");
    assert!(
        said.contains("another session already answers to a-b-c"),
        "{said}"
    );
    assert!(!said.contains("already had a session"), "{said}");
}
