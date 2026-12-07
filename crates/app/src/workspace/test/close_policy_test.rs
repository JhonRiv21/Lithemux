//! 3F-d: a pane is closed from its own bar when there is more than one, and
//! cmd+w closes a pane without tabs unless it is the only one.

use lithemux_core::modules::workspace::{Axis, Layout};

use crate::workspace::close_policy::{CloseStep, can_close_panes, close_tab_step};

#[test]
fn a_single_pane_shows_no_close_button() {
    let mut layout = Layout::single();
    assert!(!can_close_panes(&layout));
    layout.open("a");
    assert!(!can_close_panes(&layout));
}

#[test]
fn with_more_than_one_pane_each_shows_its_close_button() {
    let mut layout = Layout::single();
    let first = layout.active_pane().id;
    layout.split(first, Axis::Horizontal).unwrap();
    assert!(can_close_panes(&layout));
}

// cmd+w with a tab in focus closes that tab, as before.
#[test]
fn cmd_w_closes_the_tab_in_focus() {
    let mut layout = Layout::single();
    layout.open("a");
    assert_eq!(close_tab_step(&layout), CloseStep::Tab("a".to_string()));
}

// «cmd+w en un panel SIN pestañas cierra ese panel, salvo que sea el único».
#[test]
fn cmd_w_in_an_empty_pane_closes_the_pane() {
    let mut layout = Layout::single();
    let first = layout.active_pane().id;
    layout.open("a");
    let empty = layout.split(first, Axis::Vertical).unwrap();
    layout.focus_pane(empty);
    assert_eq!(close_tab_step(&layout), CloseStep::Pane(empty));
}

#[test]
fn cmd_w_in_the_only_pane_without_tabs_does_nothing() {
    let layout = Layout::single();
    assert_eq!(close_tab_step(&layout), CloseStep::Nothing);
}
