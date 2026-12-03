//! The zoom of a page (PLAN §3H): cmd+= and cmd+- step through the usual
//! levels, cmd+0 goes back to the page's own size.

pub const ACTUAL_SIZE: f64 = 1.0;

const LEVELS: [f64; 13] = [
    0.5, 0.67, 0.75, 0.8, 0.9, 1.0, 1.1, 1.25, 1.5, 1.75, 2.0, 2.5, 3.0,
];

/// The next level up from `current`, or the last one.
pub fn zoomed_in(current: f64) -> f64 {
    LEVELS
        .into_iter()
        .find(|level| *level > current + f64::EPSILON)
        .unwrap_or(LEVELS[LEVELS.len() - 1])
}

/// The next level down from `current`, or the first one.
pub fn zoomed_out(current: f64) -> f64 {
    LEVELS
        .into_iter()
        .rev()
        .find(|level| *level < current - f64::EPSILON)
        .unwrap_or(LEVELS[0])
}
