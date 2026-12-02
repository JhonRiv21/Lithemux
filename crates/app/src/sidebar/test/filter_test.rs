//! PLAN §3.8: the sidebar once filtered, by state and by text, and how the
//! keyboard goes through it.

use lithemux_core::modules::session::FilterCounts;
use lithemux_core::modules::settings::SidebarFilter;

use crate::sidebar::filter::{counts, filtered};
use crate::sidebar::keyboard_order::visible_order;
use crate::sidebar::status::Status;
use crate::sidebar::tree::{Card, Group, Tree};

fn card(category: &str, id: &str, title: &str, status: Status) -> Card {
    Card {
        session_id: id.to_string(),
        address: format!("{category}/{id}"),
        category_id: category.to_string(),
        title: title.to_string(),
        preview: None,
        status,
        unread: 0,
        cwd: String::new(),
        ports: Vec::new(),
        memory: None,
        is_coordinator: false,
        is_pinned: false,
        keep_alive: false,
        is_shell: false,
        dimmed: false,
    }
}

fn lead(category: &str, id: &str, status: Status) -> Card {
    Card {
        is_coordinator: true,
        ..card(category, id, id, status)
    }
}

fn group(id: &str, header: Option<Card>, cards: Vec<Card>) -> Group {
    Group {
        category_id: id.to_string(),
        name: id.to_string(),
        collapsed: false,
        notify: true,
        header,
        cards,
    }
}

/// «pay»: coordinator working, two hibernated sessions. «web»: no
/// coordinator, one idle and one ended. «empty»: no sessions.
fn tree() -> Tree {
    Tree {
        pinned: Vec::new(),
        groups: vec![
            group(
                "pay",
                Some(lead("pay", "lead", Status::Working)),
                vec![
                    card("pay", "refunds", "Refunds", Status::Hibernated),
                    card("pay", "invoices", "Facturación", Status::Hibernated),
                ],
            ),
            group(
                "web",
                None,
                vec![
                    card("web", "landing", "Landing", Status::Idle),
                    card("web", "blog", "Blog", Status::Ended),
                ],
            ),
            group("empty", None, Vec::new()),
        ],
    }
}

fn shown(tree: &Tree) -> Vec<String> {
    let mut ids: Vec<String> = tree.pinned.iter().map(|c| c.session_id.clone()).collect();
    for group in &tree.groups {
        ids.extend(group.header.iter().map(|c| c.session_id.clone()));
        ids.extend(group.cards.iter().map(|c| c.session_id.clone()));
    }
    ids
}

fn categories(tree: &Tree) -> Vec<&str> {
    tree.groups.iter().map(|g| g.category_id.as_str()).collect()
}

// PLAN §3.8: with «Todas» and no text the sidebar is as it was, empty
// categories included.
#[test]
fn with_no_filter_the_sidebar_is_unchanged() {
    assert_eq!(filtered(&tree(), SidebarFilter::All, ""), tree());
}

// PLAN §3.8: an active coordinator takes its category whole into
// «Activas»; a category without one goes session by session and hides when
// nothing is left of it.
#[test]
fn active_keeps_the_coordinators_whole_category_and_hides_what_empties() {
    let active = filtered(&tree(), SidebarFilter::Active, "");
    assert_eq!(shown(&active), ["lead", "refunds", "invoices", "landing"]);
    assert_eq!(categories(&active), ["pay", "web"]);

    let inactive = filtered(&tree(), SidebarFilter::Inactive, "");
    assert_eq!(shown(&inactive), ["blog"]);
    assert_eq!(categories(&inactive), ["web"]);
}

// PLAN §3.8: a pinned session goes by its category's coordinator too.
#[test]
fn a_pinned_session_follows_its_categorys_coordinator() {
    let mut tree = tree();
    let pinned = Card {
        is_pinned: true,
        ..card("pay", "pinned", "Pinned", Status::Hibernated)
    };
    tree.pinned.push(pinned);
    assert_eq!(
        shown(&filtered(&tree, SidebarFilter::Active, ""))[0],
        "pinned"
    );
    assert!(
        filtered(&tree, SidebarFilter::Inactive, "")
            .pinned
            .is_empty()
    );
}

// PLAN §3.8: the coordinator of a match heads it, dimmed; accents and case
// do not matter.
#[test]
fn a_match_brings_its_coordinator_dimmed() {
    let found = filtered(&tree(), SidebarFilter::All, "FACTURACION");
    assert_eq!(shown(&found), ["lead", "invoices"]);
    let pay = &found.groups[0];
    assert!(pay.header.as_ref().is_some_and(|lead| lead.dimmed));
    assert!(!pay.cards[0].dimmed);
}

// PLAN §3.8: the slug finds a session too (planner, 3D, 5).
#[test]
fn the_slug_finds_a_session() {
    assert_eq!(
        shown(&filtered(&tree(), SidebarFilter::All, "invoic")),
        ["lead", "invoices"]
    );
}

// PLAN §3.8: the two filters combine.
#[test]
fn text_and_state_combine() {
    let mut tree = tree();
    tree.groups[1]
        .cards
        .push(card("web", "blog-2", "Blog two", Status::Idle));
    assert_eq!(
        shown(&filtered(&tree, SidebarFilter::Active, "blog")),
        ["blog-2"]
    );
    assert_eq!(
        shown(&filtered(&tree, SidebarFilter::Inactive, "blog")),
        ["blog"]
    );
}

// Planner, 3D, 3: while there is text, a folded category with matches
// opens; with no text it keeps its fold.
#[test]
fn a_folded_category_opens_while_its_sessions_match() {
    let mut tree = tree();
    tree.groups[1].collapsed = true;
    let found = filtered(&tree, SidebarFilter::All, "landing");
    assert!(!found.groups[0].collapsed);
    assert_eq!(visible_order(&found), ["landing"]);

    let by_state = filtered(&tree, SidebarFilter::Active, "");
    assert!(by_state.groups[1].collapsed);
}

// Planner, 3D, 2: cmd+alt+↑/↓ go through what the sidebar shows, and skip
// the dimmed coordinator.
#[test]
fn the_keyboard_goes_through_what_shows_and_skips_the_dimmed() {
    let found = filtered(&tree(), SidebarFilter::All, "re");
    assert_eq!(shown(&found), ["lead", "refunds"]);
    assert_eq!(visible_order(&found), ["refunds"]);

    let active = filtered(&tree(), SidebarFilter::Active, "");
    assert_eq!(
        visible_order(&active),
        ["lead", "refunds", "invoices", "landing"]
    );
}

// Planner, 3D, 4: the numbers count what each filter shows, the rule of
// the coordinator applied, without the text.
#[test]
fn the_numbers_count_what_each_filter_shows() {
    assert_eq!(
        counts(&tree()),
        FilterCounts {
            all: 5,
            active: 4,
            inactive: 1,
        }
    );
}

// What nothing matches leaves no category behind.
#[test]
fn text_that_matches_nothing_leaves_nothing() {
    let found = filtered(&tree(), SidebarFilter::All, "zzz");
    assert!(found.pinned.is_empty() && found.groups.is_empty());
}
