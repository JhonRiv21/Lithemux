//! Audit of 3H, 8: a tooltip of the workspace hides the page it falls on
//! while it is on screen, and nothing can keep the pages hidden after it.

use crate::app_shell::tooltip::TooltipWatch;

const POINTER: (f64, f64) = (300.0, 40.0);

#[test]
fn a_tooltip_counts_while_it_is_drawn_and_its_view_lives() {
    let mut watch = TooltipWatch::default();
    assert_eq!(watch.new_frame(), None);
    watch.made();
    assert!(
        watch.drawn(POINTER),
        "the first drawing asks for one more frame"
    );
    assert_eq!(watch.new_frame(), Some(POINTER));
    assert!(!watch.drawn(POINTER));
    assert_eq!(watch.new_frame(), Some(POINTER));
    watch.gone();
    assert_eq!(watch.new_frame(), None);
}

// A view that gpui never lets go of is not drawn any more: it stops
// counting in the next frame.
#[test]
fn a_tooltip_that_is_no_longer_drawn_stops_counting() {
    let mut watch = TooltipWatch::default();
    watch.made();
    watch.drawn(POINTER);
    assert_eq!(watch.new_frame(), Some(POINTER));
    assert_eq!(watch.new_frame(), None);
    assert_eq!(watch.new_frame(), None);
}

// More drops than views cannot leave the watch below zero.
#[test]
fn the_watch_cannot_be_left_unbalanced() {
    let mut watch = TooltipWatch::default();
    watch.gone();
    watch.gone();
    watch.made();
    watch.drawn(POINTER);
    assert_eq!(watch.new_frame(), Some(POINTER));
}
