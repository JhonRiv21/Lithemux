//! Audit of 3I, 1 (D-82): a session whose folder is inside Claude Code's
//! own folder never ends up in a category rooted there, by any path: not
//! proposed, not chosen, not made.

use std::fs;
use std::path::PathBuf;

use lithemux_core::modules::category::FsBoardStore;
use lithemux_core::modules::category::{Category, CategoryRepository, SqliteCategoryRepository};
use lithemux_core::modules::import::{
    Chosen, CmuxSessionFile, Destination, ImportError, ImportPorts, SqliteImportStore,
    apply_import, check_destination, propose_import,
};
use lithemux_core::modules::launch::ClaudeProjectsTranscriptLocator;
use lithemux_core::modules::session::{SessionRepository, SqliteSessionRepository};
use lithemux_core::platform::store::connection::Db;

use crate::temp_home::TempHome;

const ID: &str = "b1111111-1111-4111-8111-111111111111";

struct World {
    temp: TempHome,
    db: Db,
    cmux: PathBuf,
    config: PathBuf,
    memory: String,
    /// A category rooted in Claude Code's memory folder, as the import
    /// before D-82 made one.
    rooted_there: Category,
}

impl World {
    fn new() -> Self {
        let temp = TempHome::new();
        let db = temp.db();
        let config = temp.dir.path().join("claude-config");
        let memory_dir = config.join("projects/-Users-someone/memory");
        fs::create_dir_all(&memory_dir).unwrap();
        let memory = memory_dir.canonicalize().unwrap().display().to_string();
        let cmux = temp.dir.path().join("cmux.json");
        fs::write(
            &cmux,
            format!(
                r#"{{ "version": 1, "windows": [ {{ "tabManager": {{ "workspaces": [
                {{ "customTitle": "notes", "currentDirectory": "{memory}", "panels": [
                  {{ "id": "p1", "type": "terminal",
                     "terminal": {{ "agent": {{ "kind": "claude", "sessionId": "{ID}" }} }} }} ] }}
                ] }} }} ] }}"#
            ),
        )
        .unwrap();
        let rooted_there = Category {
            id: "memory-id".to_string(),
            slug: "memory".to_string(),
            name: "memory".to_string(),
            root_dir: memory.clone(),
            color: None,
            sort: 1,
            created_at: 1,
            collapsed: false,
            notify: true,
        };
        SqliteCategoryRepository::new(&db)
            .insert(&rooted_there)
            .unwrap();
        World {
            temp,
            db,
            cmux,
            config,
            memory,
            rooted_there,
        }
    }

    fn run<T>(&self, work: impl FnOnce(&ImportPorts<'_>) -> T) -> T {
        let ports = ImportPorts {
            cmux: &CmuxSessionFile::at(&self.cmux),
            categories: &SqliteCategoryRepository::new(&self.db),
            sessions: &SqliteSessionRepository::new(&self.db),
            transcripts: &ClaudeProjectsTranscriptLocator::in_config_dir(&self.config),
            boards: &FsBoardStore::new(&self.temp.home),
            store: &SqliteImportStore::new(&self.db),
        };
        work(&ports)
    }

    fn chosen(&self, destination: Destination) -> Vec<Chosen> {
        vec![Chosen {
            number: 1,
            name: "notes".to_string(),
            folder: self.memory.clone(),
            pinned: false,
            claude_session_id: ID.to_string(),
            destination,
        }]
    }

    fn nothing_stored(&self) {
        let sessions = SqliteSessionRepository::new(&self.db).list_all().unwrap();
        assert!(sessions.is_empty());
        let categories = SqliteCategoryRepository::new(&self.db).list().unwrap();
        assert_eq!(categories, std::slice::from_ref(&self.rooted_there));
    }
}

// The proposal: neither the category rooted there nor the folder itself is
// a destination.
#[test]
fn the_proposal_offers_no_destination_inside_claude_codes_folder() {
    let world = World::new();
    let proposal = world.run(|ports| propose_import(ports, Some("/Users/someone")).unwrap());
    let session = &proposal.sessions[0];
    assert_eq!(session.destination, Destination::Unassigned);
    assert!(session.folder_is_claude);
    assert_eq!(
        proposal.claude_rooted,
        std::slice::from_ref(&world.rooted_there.id)
    );
    assert!(proposal.new_categories.is_empty());
}

// Chosen anyway (`--into memory`, an old window), the import refuses it.
#[test]
fn an_import_into_a_category_rooted_there_is_refused() {
    let world = World::new();
    let into = Destination::Existing {
        category_id: world.rooted_there.id.clone(),
    };
    let refused = world.run(|ports| apply_import(ports, &world.chosen(into.clone()), None, 1));
    assert!(matches!(refused, Err(ImportError::ClaudeFolder(_))));
    let checked = world.run(|ports| check_destination(ports, &into));
    assert!(matches!(checked, Err(ImportError::ClaudeFolder(_))));
    world.nothing_stored();
}

#[test]
fn a_new_category_rooted_there_is_never_made() {
    let world = World::new();
    let new = Destination::New {
        root_dir: world.memory.clone(),
    };
    let refused = world.run(|ports| apply_import(ports, &world.chosen(new.clone()), None, 1));
    assert!(matches!(refused, Err(ImportError::ClaudeFolder(_))));
    let checked = world.run(|ports| check_destination(ports, &new));
    assert!(matches!(checked, Err(ImportError::ClaudeFolder(_))));
    world.nothing_stored();
}
