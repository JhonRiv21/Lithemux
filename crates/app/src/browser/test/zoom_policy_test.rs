//! PLAN §3H, 5: «Zoom de la página con `cmd+=`, `cmd+-` y `cmd+0`».

use crate::browser::zoom_policy::{ACTUAL_SIZE, zoomed_in, zoomed_out};

#[test]
fn zooming_steps_through_the_levels_and_back() {
    assert!(zoomed_in(ACTUAL_SIZE) > ACTUAL_SIZE);
    assert!(zoomed_out(ACTUAL_SIZE) < ACTUAL_SIZE);
    assert_eq!(zoomed_out(zoomed_in(ACTUAL_SIZE)), ACTUAL_SIZE);
    assert_eq!(zoomed_in(zoomed_out(ACTUAL_SIZE)), ACTUAL_SIZE);
}

// It stops at both ends rather than growing or shrinking without limit.
#[test]
fn zoom_stops_at_its_limits() {
    let mut level = ACTUAL_SIZE;
    for _ in 0..50 {
        level = zoomed_in(level);
    }
    assert_eq!(zoomed_in(level), level);
    assert!(level <= 3.0);
    for _ in 0..50 {
        level = zoomed_out(level);
    }
    assert_eq!(zoomed_out(level), level);
    assert!(level >= 0.5);
}

// A level that is not one of the steps goes to the nearest step its way.
#[test]
fn a_level_between_steps_goes_to_the_next_one() {
    assert_eq!(zoomed_in(1.05), 1.1);
    assert_eq!(zoomed_out(1.05), 1.0);
}
