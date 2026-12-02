//! When the list scrolls to the session in focus. No gpui.

/// What the list does in a frame, given the session in focus, the one it
/// last scrolled to and where the focused one is in the list, if shown.
/// Returns the place to scroll to, if any, and the session scrolled to.
/// Each session is scrolled to once when it comes into focus, and once
/// again when it shows after a filter hid it (audit of 3D).
pub fn reveal(
    in_focus: Option<&str>,
    revealed: Option<&str>,
    at: Option<usize>,
) -> (Option<usize>, Option<String>) {
    match at {
        Some(at) => {
            let scroll = (in_focus != revealed).then_some(at);
            (scroll, in_focus.map(str::to_string))
        }
        // Not shown: forgotten, so that it is scrolled to when it shows.
        None => (None, None),
    }
}
