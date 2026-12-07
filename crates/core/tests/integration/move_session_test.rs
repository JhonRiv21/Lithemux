//! PLAN §3I.6 with the real database: a move goes in one transaction, and
//! the database itself refuses what the rules of §3I.4 avoid.

use lithemux_core::modules::category::{FsBoardStore, SqliteCategoryRepository};
use lithemux_core::modules::session::{
    Kind, MovePorts, SessionError, SessionRepository, SessionTransaction, SqliteSessionRepository,
    SqliteSessionTransaction, move_session,
};
use lithemux_core::platform::store::connection::Db;

use crate::support::sample_data::{add_category, add_session};
use crate::temp_home::TempHome;

struct World {
    temp: TempHome,
    db: Db,
}

impl World {
    fn new(categories: &[&str]) -> Self {
        let temp = TempHome::new();
        let db = temp.db();
        let world = World { temp, db };
        for slug in categories {
            add_category(&world.categories(), &world.boards(), slug);
        }
        world
    }

    fn categories(&self) -> SqliteCategoryRepository<'_> {
        SqliteCategoryRepository::new(&self.db)
    }

    fn sessions(&self) -> SqliteSessionRepository<'_> {
        SqliteSessionRepository::new(&self.db)
    }

    fn boards(&self) -> FsBoardStore<'_> {
        FsBoardStore::new(&self.temp.home)
    }

    fn category_id(&self, slug: &str) -> String {
        use lithemux_core::modules::category::CategoryRepository;
        self.categories().find_by_slug(slug).unwrap().unwrap().id
    }
}

// The whole move, stored: a coordinator with a taken name arrives in a
// category that has a coordinator, as a member with a number.
#[test]
fn a_move_is_stored_in_the_real_database() {
    let world = World::new(&["a", "b"]);
    let (categories, sessions) = (world.categories(), world.sessions());
    add_session(&categories, &sessions, "b/boss", Kind::Coordinator);
    add_session(&categories, &sessions, "b/planner", Kind::Member);
    let moving = add_session(&categories, &sessions, "a/planner", Kind::Coordinator);
    let ports = MovePorts {
        categories: &categories,
        sessions: &sessions,
        transaction: &SqliteSessionTransaction::new(&world.db),
    };
    let moved = move_session(&ports, &moving.id, &world.category_id("b"))
        .unwrap()
        .unwrap();
    let stored = sessions.find_by_id(&moving.id).unwrap().unwrap();
    assert_eq!(stored, moved.session);
    assert_eq!(
        (stored.slug.as_str(), stored.kind),
        ("planner-2", Kind::Member)
    );
    assert_eq!(stored.cwd.as_deref(), Some("/work/a"));
    assert_eq!(stored.claude_session_id, moving.claude_session_id);
}

// §3I.6: «Si falla, nada cambia.»
#[test]
fn what_a_failed_transaction_wrote_is_rolled_back() {
    let world = World::new(&["a", "b"]);
    let sessions = world.sessions();
    let session = add_session(&world.categories(), &sessions, "a/api", Kind::Member);
    let to = world.category_id("b");
    let failed = SqliteSessionTransaction::new(&world.db).atomically(&mut || {
        let moved = lithemux_core::modules::session::Session {
            category_id: to.clone(),
            ..session.clone()
        };
        sessions.relocate(&moved)?;
        Err(SessionError::NotFound("after writing".to_string()))
    });
    assert!(failed.is_err());
    assert_eq!(sessions.find_by_id(&session.id).unwrap().unwrap(), session);
}

// §3I.4 is backed by `one_coordinator_per_category`: a coordinator written
// as such into a category that has one is refused.
#[test]
fn the_database_refuses_a_second_coordinator_in_a_category() {
    let world = World::new(&["a", "b"]);
    let (categories, sessions) = (world.categories(), world.sessions());
    add_session(&categories, &sessions, "b/boss", Kind::Coordinator);
    let other = add_session(&categories, &sessions, "a/planner", Kind::Coordinator);
    let as_is = lithemux_core::modules::session::Session {
        category_id: world.category_id("b"),
        ..other
    };
    assert!(sessions.relocate(&as_is).is_err());
}

// §3I.4 is backed by `UNIQUE(category_id, slug)`.
#[test]
fn the_database_refuses_a_slug_taken_in_the_category() {
    let world = World::new(&["a", "b"]);
    let (categories, sessions) = (world.categories(), world.sessions());
    add_session(&categories, &sessions, "b/api", Kind::Member);
    let other = add_session(&categories, &sessions, "a/api", Kind::Member);
    let as_is = lithemux_core::modules::session::Session {
        category_id: world.category_id("b"),
        ..other
    };
    assert!(sessions.relocate(&as_is).is_err());
}
