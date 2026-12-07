//! Closing tabs and panes, and moving the focus (PLAN §2.3, 3F-d).

use crate::modules::workspace::domain::layout::Layout;
use crate::modules::workspace::domain::split_tree::{Axis, Node};

use super::layout_support::{pane_ids, tabs_of};

// PLAN §2.3: shortcut to close a tab.
#[test]
fn closing_a_tab_shows_its_neighbour() {
    let mut layout = Layout::single();
    for session in ["a", "b", "c"] {
        layout.open(session);
    }
    layout.close_tab("c");
    assert_eq!(layout.active_pane().active_session(), Some("b"));
    layout.open("a");
    layout.close_tab("a");
    assert_eq!(layout.active_pane().tabs, ["b"]);
    assert_eq!(layout.active_pane().active_session(), Some("b"));
}

// PLAN §2.3
#[test]
fn closing_a_tab_that_is_not_shown_keeps_the_one_that_is() {
    let mut layout = Layout::single();
    for session in ["a", "b", "c"] {
        layout.open(session);
    }
    layout.close_tab("a");
    assert_eq!(layout.active_pane().active_session(), Some("c"));
}

// PLAN §2.3: one pane by default; a split lives while it is used.
#[test]
fn closing_the_last_tab_of_a_split_pane_removes_the_pane() {
    let mut layout = Layout::single();
    let first = layout.active_pane().id;
    layout.open("a");
    layout.split(first, Axis::Horizontal).unwrap();
    layout.open("b");
    layout.close_tab("b");
    assert_eq!(pane_ids(&layout), [first]);
    assert_eq!(layout.active_pane().id, first);
    assert!(matches!(layout.root(), Node::Pane(_)));
}

// PLAN §2.3
#[test]
fn the_only_pane_stays_when_its_last_tab_closes() {
    let mut layout = Layout::single();
    layout.open("a");
    layout.close_tab("a");
    assert_eq!(layout.panes_in_order().len(), 1);
    assert!(layout.active_pane().tabs.is_empty());
}

// PLAN §2.3: shortcut to close a pane.
#[test]
fn closing_a_pane_gives_back_its_sessions_and_its_room() {
    let mut layout = Layout::single();
    let first = layout.active_pane().id;
    layout.open("a");
    let right = layout.split(first, Axis::Horizontal).unwrap();
    layout.open("b");
    layout.open("c");
    let below = layout.split(right, Axis::Vertical).unwrap();
    layout.open("d");

    assert_eq!(layout.close_pane(right), ["b", "c"]);
    assert_eq!(pane_ids(&layout), [first, below]);
    assert_eq!(tabs_of(&layout, below), ["d"]);
}

// 3F-d: «Que el foco pase a un panel vecino» when the pane in focus closes:
// the one before it in reading order, or the one after the first.
#[test]
fn closing_the_pane_in_focus_gives_the_focus_to_a_neighbour() {
    let mut layout = Layout::single();
    let first = layout.active_pane().id;
    let second = layout.split(first, Axis::Horizontal).unwrap();
    let third = layout.split(second, Axis::Horizontal).unwrap();
    layout.focus_pane(third);
    layout.close_pane(third);
    assert_eq!(layout.active_pane().id, second);

    layout.focus_pane(first);
    layout.close_pane(first);
    assert_eq!(layout.active_pane().id, second);
}

// 3F-d: closing a pane that is not in focus leaves the focus where it was.
#[test]
fn closing_another_pane_keeps_the_focus() {
    let mut layout = Layout::single();
    let first = layout.active_pane().id;
    let second = layout.split(first, Axis::Horizontal).unwrap();
    let third = layout.split(second, Axis::Vertical).unwrap();
    layout.focus_pane(first);
    layout.close_pane(third);
    assert_eq!(layout.active_pane().id, first);
}

// PLAN §2.3
#[test]
fn closing_the_only_pane_empties_it() {
    let mut layout = Layout::single();
    let only = layout.active_pane().id;
    layout.open("a");
    assert_eq!(layout.close_pane(only), ["a"]);
    assert_eq!(pane_ids(&layout), [only]);
    assert!(layout.active_pane().tabs.is_empty());
}

// PLAN §2.3: shortcuts to change focus.
#[test]
fn focus_goes_round_the_panes_in_reading_order() {
    let mut layout = Layout::single();
    let first = layout.active_pane().id;
    let right = layout.split(first, Axis::Horizontal).unwrap();
    let below = layout.split(first, Axis::Vertical).unwrap();
    layout.focus_pane(first);
    layout.focus_next_pane();
    assert_eq!(layout.active_pane().id, below);
    layout.focus_next_pane();
    assert_eq!(layout.active_pane().id, right);
    layout.focus_next_pane();
    assert_eq!(layout.active_pane().id, first);
    layout.focus_previous_pane();
    assert_eq!(layout.active_pane().id, right);
}

// PLAN §2.3: shortcuts to change tab.
#[test]
fn tabs_go_round_within_the_active_pane() {
    let mut layout = Layout::single();
    for session in ["a", "b", "c"] {
        layout.open(session);
    }
    layout.next_tab();
    assert_eq!(layout.active_pane().active_session(), Some("a"));
    layout.previous_tab();
    assert_eq!(layout.active_pane().active_session(), Some("c"));
    layout.previous_tab();
    assert_eq!(layout.active_pane().active_session(), Some("b"));
}
