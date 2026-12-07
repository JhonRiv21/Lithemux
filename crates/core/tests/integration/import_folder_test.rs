//! PLAN §3I.8 (D-82): every imported session with a conversation keeps, as
//! its own, the folder where Claude Code has that conversation. cmux's
//! folder is the terminal's, which need not be where it started.

use std::fs;
use std::path::Path;

use lithemux_core::modules::category::{
    FsBoardStore, NewCategory, Slug, SqliteCategoryRepository, create_category,
};
use lithemux_core::modules::import::{
    Choices, CmuxSessionFile, ImportPorts, SqliteImportStore, apply_import, choose, propose_import,
};
use lithemux_core::modules::launch::ClaudeProjectsTranscriptLocator;
use lithemux_core::modules::session::{Session, SessionRepository, SqliteSessionRepository};

use crate::temp_home::TempHome;

const HOME: &str = "/Users/someone";
const ROOT: &str = "/Users/someone/work/alpha";

/// A workspace of cmux with one Claude panel.
fn workspace(title: &str, folder: &str, id: &str) -> String {
    format!(
        r#"{{ "customTitle": "{title}", "currentDirectory": "{folder}", "panels": [
            {{ "id": "{id}", "type": "terminal",
               "terminal": {{ "agent": {{ "kind": "claude", "sessionId": "{id}" }} }} }} ] }}"#
    )
}

/// Claude Code keeping a conversation for the project folder `project`.
fn keep(config: &Path, project: &str, id: &str) {
    let dir = config.join("projects").join(project);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join(format!("{id}.jsonl")), "{}\n").unwrap();
}

const IN_FOLDER: &str = "a1111111-1111-4111-8111-111111111111";
const IN_ROOT: &str = "a2222222-2222-4222-8222-222222222222";
const IN_HOME: &str = "a3333333-3333-4333-8333-333333333333";
const LOST: &str = "a4444444-4444-4444-8444-444444444444";

/// Imports four sessions into «alpha» and returns them, with the names
/// the import said it found no conversation for.
fn imported() -> (Vec<Session>, Vec<String>) {
    let temp = TempHome::new();
    let db = temp.db();
    let config = temp.dir.path().join("claude-config");
    keep(&config, "-Users-someone-work-alpha-api", IN_FOLDER);
    keep(&config, "-Users-someone-work-alpha", IN_ROOT);
    keep(&config, "-Users-someone", IN_HOME);
    keep(&config, "-Users-someone-elsewhere", LOST);
    let cmux = temp.dir.path().join("cmux.json");
    let workspaces = [
        workspace("api", &format!("{ROOT}/api"), IN_FOLDER),
        workspace("web", &format!("{ROOT}/web"), IN_ROOT),
        workspace("docs", &format!("{ROOT}/docs"), IN_HOME),
        workspace("lost", &format!("{ROOT}/lost"), LOST),
    ];
    fs::write(
        &cmux,
        format!(
            r#"{{ "version": 1, "windows": [ {{ "tabManager": {{ "workspaces": [ {} ] }} }} ] }}"#,
            workspaces.join(",")
        ),
    )
    .unwrap();
    let (categories, sessions) = (
        SqliteCategoryRepository::new(&db),
        SqliteSessionRepository::new(&db),
    );
    let boards = FsBoardStore::new(&temp.home);
    let alpha = NewCategory {
        slug: Slug::parse("alpha").unwrap(),
        name: "Alpha".to_string(),
        root_dir: ROOT.to_string(),
        color: None,
    };
    create_category(&categories, &boards, alpha, 1).unwrap();
    let ports = ImportPorts {
        cmux: &CmuxSessionFile::at(&cmux),
        categories: &categories,
        sessions: &sessions,
        transcripts: &ClaudeProjectsTranscriptLocator::in_config_dir(config),
        boards: &boards,
        store: &SqliteImportStore::new(&db),
    };
    let proposal = propose_import(&ports, Some(HOME)).unwrap();
    let chosen = choose(&proposal, &Choices::default()).unwrap();
    let done = apply_import(&ports, &chosen, Some(HOME), 50).unwrap();
    (sessions.list_all().unwrap(), done.not_found)
}

fn named<'a>(sessions: &'a [Session], slug: &str) -> &'a Session {
    sessions.iter().find(|s| s.slug == slug).unwrap()
}

// Candidates in order: cmux's folder, the category's root, the home.
#[test]
fn the_folder_kept_is_the_first_one_claude_has_the_conversation_for() {
    let (sessions, _) = imported();
    let cwd = |slug: &str| named(&sessions, slug).cwd.clone();
    assert_eq!(cwd("api").as_deref(), Some("/Users/someone/work/alpha/api"));
    assert_eq!(cwd("web").as_deref(), Some(ROOT));
    assert_eq!(cwd("docs").as_deref(), Some(HOME));
    assert!(sessions.iter().all(|s| s.cwd.is_some()));
}

// «Si ninguno tiene el transcript, la sesión se importa marcada con un
// aviso en vez de en silencio.»
#[test]
fn a_session_whose_conversation_is_in_none_of_them_is_marked() {
    let (sessions, not_found) = imported();
    let lost = named(&sessions, "lost");
    assert_eq!(lost.cwd.as_deref(), Some("/Users/someone/work/alpha/lost"));
    assert!(lost.notice.is_some());
    assert_eq!(not_found, ["alpha/lost"]);
    let marked = sessions.iter().filter(|s| s.notice.is_some()).count();
    assert_eq!(marked, 1);
}
