//! PLAN §3I: a session moves to another category and keeps everything that
//! makes it the same session: its conversation, its folder, its place
//! among the pinned ones and what its card says.

use lithemux_core::modules::category::{CategoryError, CategoryRepository};
use lithemux_core::modules::session::{
    Kind, MovePorts, Profile, RenameCause, Session, SessionError, SessionRepository, State,
    move_session, pin_session,
};

use crate::support::in_memory_store::{InMemoryBoards, InMemoryStore};
use crate::support::sample_data::{add_category, add_session, new_session};

fn store_with(categories: &[&str]) -> InMemoryStore {
    let store = InMemoryStore::new();
    for slug in categories {
        add_category(&store, &InMemoryBoards::default(), slug);
    }
    store
}

fn ports(store: &InMemoryStore) -> MovePorts<'_> {
    MovePorts {
        categories: store,
        sessions: store,
        transaction: store,
    }
}

fn category_id(store: &InMemoryStore, slug: &str) -> String {
    store.find_by_slug(slug).unwrap().unwrap().id
}

fn stored(store: &InMemoryStore, id: &str) -> Session {
    SessionRepository::find_by_id(store, id).unwrap().unwrap()
}

/// A session that has lived: everything set to something else than when
/// it was made.
fn lived_session(store: &InMemoryStore, target: &str) -> Session {
    let session = add_session(store, store, target, Kind::Member);
    store
        .update_title(&session.id, Some("Selektal ejecutor"))
        .unwrap();
    store.update_model(&session.id, Some("opus")).unwrap();
    store.update_keep_alive(&session.id, true).unwrap();
    store
        .update_state(&session.id, State::Working, Some(1_800_000_100), None)
        .unwrap();
    store
        .note_message(&session.id, Some("last line"), true)
        .unwrap();
    store
        .update_notice(&session.id, Some("asks for permission"))
        .unwrap();
    store
        .update_claude_version(&session.id, Some("2.1.330"))
        .unwrap();
    pin_session(store, &session.id).unwrap();
    stored(store, &session.id)
}

// §3I.3: «Se conserva todo»; only the category and the place change.
#[test]
fn a_moved_session_keeps_everything_but_its_category_and_place() {
    let store = store_with(&["jhonrivero", "selektal"]);
    add_session(&store, &store, "selektal/prototipo", Kind::Member);
    let before = lived_session(&store, "jhonrivero/selektal-ejecutor");
    let to = category_id(&store, "selektal");

    let moved = move_session(&ports(&store), &before.id, &to)
        .unwrap()
        .unwrap();

    let after = stored(&store, &before.id);
    assert_eq!(after, moved.session);
    assert_eq!(after.category_id, to);
    assert_eq!(moved.from.slug, "jhonrivero");
    assert_eq!(moved.to.slug, "selektal");
    let expected = Session {
        category_id: to.clone(),
        // The folder it worked in, which its conversation depends on.
        cwd: Some("/work/jhonrivero".to_string()),
        sort: after.sort,
        ..before.clone()
    };
    assert_eq!(after, expected);
    assert!(!moved.renamed());
    assert!(!moved.left_without_coordinator());
}

// §3I.4: «el orden en el destino es al final de su lista»
#[test]
fn a_moved_session_goes_to_the_end_of_its_new_list() {
    let store = store_with(&["a", "b"]);
    add_session(&store, &store, "b/first", Kind::Member);
    add_session(&store, &store, "b/second", Kind::Member);
    let session = add_session(&store, &store, "a/third", Kind::Member);
    move_session(&ports(&store), &session.id, &category_id(&store, "b")).unwrap();
    let order: Vec<String> = store
        .list_in(&category_id(&store, "b"))
        .unwrap()
        .into_iter()
        .map(|s| s.slug)
        .collect();
    assert_eq!(order, ["first", "second", "third"]);
}

// §3I.3 and D-82: with no folder of its own, a session with a conversation
// worked in its category's root. Moving it must not send it elsewhere.
#[test]
fn a_session_without_a_folder_of_its_own_keeps_the_root_it_worked_in() {
    let store = store_with(&["demo", "selektal"]);
    let session = add_session(&store, &store, "demo/api", Kind::Member);
    assert_eq!(session.cwd, None);
    let moved = move_session(
        &ports(&store),
        &session.id,
        &category_id(&store, "selektal"),
    )
    .unwrap()
    .unwrap();
    let (from, to) = (&moved.from, &moved.to);
    assert_ne!(from.root_dir, to.root_dir);
    assert_eq!(moved.session.effective_cwd(to), from.root_dir);
    assert_eq!(
        stored(&store, &session.id).cwd.as_deref(),
        Some("/work/demo")
    );
}

#[test]
fn a_session_with_its_own_folder_keeps_it_as_it_was() {
    let store = store_with(&["demo", "selektal"]);
    let mut new = new_session("demo/api", Kind::Member);
    new.cwd = Some("/work/demo/api".to_string());
    let (_, session) =
        lithemux_core::modules::session::create_session(&store, &store, new, 1).unwrap();
    move_session(
        &ports(&store),
        &session.id,
        &category_id(&store, "selektal"),
    )
    .unwrap();
    assert_eq!(
        stored(&store, &session.id).cwd.as_deref(),
        Some("/work/demo/api")
    );
}

// A terminal has no conversation to lose: it follows its new category.
#[test]
fn a_terminal_without_a_folder_of_its_own_follows_its_new_category() {
    let store = store_with(&["demo", "selektal"]);
    let mut new = new_session("demo/term", Kind::Member);
    new.profile = Profile::Shell;
    let (_, session) =
        lithemux_core::modules::session::create_session(&store, &store, new, 1).unwrap();
    move_session(
        &ports(&store),
        &session.id,
        &category_id(&store, "selektal"),
    )
    .unwrap();
    assert_eq!(stored(&store, &session.id).cwd, None);
}

// §3I.4: «slug repetido en el destino: agregar sufijo -2, -3…»
#[test]
fn a_name_taken_in_the_new_category_gets_a_number() {
    let store = store_with(&["a", "b"]);
    add_session(&store, &store, "b/api", Kind::Member);
    add_session(&store, &store, "b/api-2", Kind::Member);
    let session = add_session(&store, &store, "a/api", Kind::Member);
    let moved = move_session(&ports(&store), &session.id, &category_id(&store, "b"))
        .unwrap()
        .unwrap();
    assert_eq!(moved.session.slug, "api-3");
    assert!(moved.renamed());
    assert_eq!(moved.rename, Some(RenameCause::TakenInCategory));
    assert_eq!(moved.before.slug, "api");
    assert_eq!(stored(&store, &session.id).slug, "api-3");
}

// §3I.4: the messaging name `<category>-<slug>` cannot answer for two
// sessions: «a-b»/«c» and «a»/«b-c» are both «a-b-c».
#[test]
fn a_messaging_name_another_session_answers_to_gets_a_number() {
    let store = store_with(&["a-b", "a", "x"]);
    add_session(&store, &store, "a-b/c", Kind::Member);
    let session = add_session(&store, &store, "x/b-c", Kind::Member);
    let moved = move_session(&ports(&store), &session.id, &category_id(&store, "a"))
        .unwrap()
        .unwrap();
    assert_eq!(moved.session.slug, "b-c-2");
    assert_eq!(moved.session.messaging_name(&moved.to), "a-b-c-2");
    // Audit of 3I, 2: the cause is the messaging name, not the category.
    assert_eq!(moved.rename, Some(RenameCause::MessagingName));
}

// §3I.4: «una coordinadora que se mueve llega como miembro»
#[test]
fn a_coordinator_arrives_as_a_member_and_leaves_its_category_without_one() {
    let store = store_with(&["a", "b"]);
    add_session(&store, &store, "b/boss", Kind::Coordinator);
    let session = add_session(&store, &store, "a/planner", Kind::Coordinator);
    let moved = move_session(&ports(&store), &session.id, &category_id(&store, "b"))
        .unwrap()
        .unwrap();
    assert_eq!(moved.session.kind, Kind::Member);
    assert!(moved.left_without_coordinator());
    assert_eq!(
        store.find_coordinator(&category_id(&store, "a")).unwrap(),
        None
    );
    let boss = store.find_coordinator(&category_id(&store, "b")).unwrap();
    assert_eq!(boss.map(|s| s.slug).as_deref(), Some("boss"));
}

// Even where there is no coordinator: it arrives as a member all the same.
#[test]
fn a_coordinator_arrives_as_a_member_even_where_there_is_none() {
    let store = store_with(&["a", "b"]);
    let session = add_session(&store, &store, "a/planner", Kind::Coordinator);
    move_session(&ports(&store), &session.id, &category_id(&store, "b")).unwrap();
    assert_eq!(stored(&store, &session.id).kind, Kind::Member);
}

// «Soltar en la misma categoría no hace nada.»
#[test]
fn moving_to_its_own_category_changes_nothing() {
    let store = store_with(&["a"]);
    let session = add_session(&store, &store, "a/planner", Kind::Coordinator);
    let moved = move_session(&ports(&store), &session.id, &category_id(&store, "a")).unwrap();
    assert!(moved.is_none());
    assert_eq!(stored(&store, &session.id), session);
}

#[test]
fn a_category_that_does_not_exist_is_said_and_nothing_changes() {
    let store = store_with(&["a"]);
    let session = add_session(&store, &store, "a/api", Kind::Member);
    let moved = move_session(&ports(&store), &session.id, "no-such-category");
    assert!(matches!(
        moved,
        Err(SessionError::Category(CategoryError::NotFound(_)))
    ));
    assert_eq!(stored(&store, &session.id), session);
}

#[test]
fn a_session_that_does_not_exist_is_said() {
    let store = store_with(&["a"]);
    let moved = move_session(&ports(&store), "no-such-session", &category_id(&store, "a"));
    assert!(matches!(moved, Err(SessionError::NotFound(_))));
}

// §3I.6: «Si falla, nada cambia.» The work runs inside the transaction:
// one that refuses to commit leaves the session where it was.
#[test]
fn a_move_whose_transaction_fails_leaves_nothing_changed() {
    let store = store_with(&["a", "b"]);
    let session = add_session(&store, &store, "a/planner", Kind::Coordinator);
    store.fail_the_next_commit();
    let moved = move_session(&ports(&store), &session.id, &category_id(&store, "b"));
    assert!(moved.is_err());
    assert_eq!(stored(&store, &session.id), session);
}
