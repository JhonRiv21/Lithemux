//! The order in which the keyboard goes through the sessions: the one of
//! the sidebar, cards that a folded category hides and dimmed coordinators
//! left out. No gpui.

use super::tree::Tree;

/// The sessions as the sidebar shows them, top to bottom.
pub fn visible_order(tree: &Tree) -> Vec<String> {
    let open = tree.groups.iter().filter(|group| !group.collapsed);
    tree.pinned
        .iter()
        .chain(open.flat_map(|group| group.header.iter().chain(&group.cards)))
        .filter(|card| !card.dimmed)
        .map(|card| card.session_id.clone())
        .collect()
}

/// The session `by` places away from `current` (-1 the one above, 1 the
/// one below), going round at the ends. Without a current one, or with one
/// the sidebar does not show, the first going down and the last going up.
pub fn step(order: &[String], current: Option<&str>, by: isize) -> Option<String> {
    let count = order.len() as isize;
    if count == 0 {
        return None;
    }
    let at = current.and_then(|current| order.iter().position(|id| id == current));
    let next = match at {
        Some(at) => (at as isize + by).rem_euclid(count),
        None if by < 0 => count - 1,
        None => 0,
    };
    order.get(next as usize).cloned()
}

/// Every session in the order of the sidebar, nothing left out: where each
/// one was before a filter or a fold hid it.
pub fn whole_order(tree: &Tree) -> Vec<String> {
    let in_groups = tree
        .groups
        .iter()
        .flat_map(|group| group.header.iter().chain(&group.cards));
    tree.pinned
        .iter()
        .chain(in_groups)
        .map(|card| card.session_id.clone())
        .collect()
}

/// Like `step`, among what `shown` has; but a current session the sidebar
/// no longer shows (a filter hid it when it started) steps from where it
/// is in `whole`, to the nearest one shown that way.
pub fn step_from(
    shown: &[String],
    whole: &[String],
    current: Option<&str>,
    by: isize,
) -> Option<String> {
    let hidden_at = current
        .filter(|current| !shown.iter().any(|id| id == current))
        .and_then(|current| whole.iter().position(|id| id == current));
    let Some(at) = hidden_at else {
        return step(shown, current, by);
    };
    let count = whole.len() as isize;
    (1..count)
        .map(|away| &whole[(at as isize + by.signum() * away).rem_euclid(count) as usize])
        .find(|id| shown.contains(id))
        .cloned()
}

/// What Enter in the search opens: the first session the sidebar shows.
pub fn first_shown(tree: &Tree) -> Option<String> {
    visible_order(tree).into_iter().next()
}
