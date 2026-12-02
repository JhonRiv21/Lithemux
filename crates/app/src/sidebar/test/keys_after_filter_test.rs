//! Audit of 3D (5, 6 and 8): the keys and the scroll of the sidebar once
//! it is filtered.

use crate::sidebar::keyboard_order::{first_shown, step_from, whole_order};
use crate::sidebar::reveal::reveal;
use crate::sidebar::status::Status;
use crate::sidebar::tree::{Card, Group, Tree};

fn ids(list: &[&str]) -> Vec<String> {
    list.iter().map(|id| id.to_string()).collect()
}

// Audit of 3D (6): with «Inactive», going to a session starts it and it
// leaves the sidebar; the next step goes on from where it was, not from
// an end.
#[test]
fn a_step_goes_on_from_where_a_hidden_session_was() {
    let whole = ids(&["a", "b", "c", "d"]);
    let shown = ids(&["a", "c"]);

    assert_eq!(
        step_from(&shown, &whole, Some("b"), 1).as_deref(),
        Some("c")
    );
    assert_eq!(
        step_from(&shown, &whole, Some("b"), -1).as_deref(),
        Some("a")
    );
    assert_eq!(
        step_from(&shown, &whole, Some("d"), 1).as_deref(),
        Some("a")
    );
    assert_eq!(
        step_from(&shown, &whole, Some("d"), -1).as_deref(),
        Some("c")
    );
}

// What shows steps as before; with nothing in focus, or one unknown, it
// starts at an end (PLAN §3.5).
#[test]
fn a_step_among_what_shows_is_as_before() {
    let whole = ids(&["a", "b", "c"]);
    let shown = ids(&["a", "c"]);

    assert_eq!(
        step_from(&shown, &whole, Some("a"), 1).as_deref(),
        Some("c")
    );
    assert_eq!(
        step_from(&shown, &whole, Some("c"), 1).as_deref(),
        Some("a")
    );
    assert_eq!(step_from(&shown, &whole, None, 1).as_deref(), Some("a"));
    assert_eq!(
        step_from(&shown, &whole, Some("zz"), -1).as_deref(),
        Some("c")
    );
    assert_eq!(step_from(&[], &whole, Some("b"), 1), None);
}

fn card(id: &str, collapsed_away: bool) -> Card {
    Card {
        session_id: id.to_string(),
        address: format!("c/{id}"),
        category_id: "c".to_string(),
        title: id.to_string(),
        preview: None,
        status: Status::Idle,
        unread: 0,
        cwd: String::new(),
        ports: Vec::new(),
        memory: None,
        is_coordinator: collapsed_away,
        is_pinned: false,
        keep_alive: false,
        is_shell: false,
        dimmed: false,
    }
}

// The whole order keeps every session, folded or dimmed too.
#[test]
fn the_whole_order_leaves_nothing_out() {
    let tree = Tree {
        pinned: vec![card("p", false)],
        groups: vec![Group {
            category_id: "c".to_string(),
            name: "c".to_string(),
            collapsed: true,
            notify: true,
            header: Some(Card {
                dimmed: true,
                ..card("lead", true)
            }),
            cards: vec![card("x", false)],
        }],
    };
    assert_eq!(whole_order(&tree), ids(&["p", "lead", "x"]));
}

// Audit of 3D (5): Enter in the search opens the first session that shows,
// the dimmed coordinator aside; with none, nothing.
#[test]
fn enter_in_the_search_opens_the_first_session_shown() {
    let tree = Tree {
        pinned: Vec::new(),
        groups: vec![Group {
            category_id: "c".to_string(),
            name: "c".to_string(),
            collapsed: false,
            notify: true,
            header: Some(Card {
                dimmed: true,
                ..card("lead", true)
            }),
            cards: vec![card("x", false), card("y", false)],
        }],
    };
    assert_eq!(first_shown(&tree).as_deref(), Some("x"));
    assert_eq!(first_shown(&Tree::default()), None);
}

// Audit of 3D (8): a filter that hid the session in focus is removed: the
// list scrolls to it once it shows again.
#[test]
fn the_list_scrolls_to_the_focused_session_when_it_shows_again() {
    // It comes into focus and shows: scrolled to.
    let (scroll, revealed) = reveal(Some("a"), None, Some(3));
    assert_eq!(scroll, Some(3));
    // The next frames, nothing.
    let (scroll, revealed) = reveal(Some("a"), revealed.as_deref(), Some(3));
    assert_eq!(scroll, None);
    // A filter hides it.
    let (scroll, revealed) = reveal(Some("a"), revealed.as_deref(), None);
    assert_eq!(scroll, None);
    // The filter goes: it shows again, at another place.
    let (scroll, _) = reveal(Some("a"), revealed.as_deref(), Some(7));
    assert_eq!(scroll, Some(7));
}
