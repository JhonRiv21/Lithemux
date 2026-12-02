//! Which sessions the sidebar shows (PLAN §3.8): by state, where the
//! coordinator decides for its whole category, and by text.

use std::collections::{HashMap, HashSet};

use crate::modules::category::fold_latin;
use crate::modules::settings::SidebarFilter;

/// A session as the filter sees it, in the order of the sidebar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Listed<'a> {
    pub category_id: &'a str,
    pub is_coordinator: bool,
    /// Its program is alive, here or elsewhere.
    pub is_active: bool,
    /// Shown among the pinned ones, not under its category.
    pub is_pinned: bool,
    pub title: &'a str,
    pub slug: &'a str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Visibility {
    Shown,
    /// A coordinator that does not match, over a session of its category
    /// that does: it keeps the hierarchy in view.
    Dimmed,
    Hidden,
}

/// A category as the filter sees it, in the order of the sidebar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListedCategory<'a> {
    pub id: &'a str,
    /// As stored.
    pub collapsed: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CategoryView {
    pub shown: bool,
    /// For the view only: the stored fold is not changed here.
    pub collapsed: bool,
}

/// What the sidebar shows: each session and each category, in the order
/// they were given.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SidebarView {
    pub sessions: Vec<Visibility>,
    pub categories: Vec<CategoryView>,
}

/// How many sessions each filter shows, without the text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FilterCounts {
    pub all: usize,
    pub active: usize,
    pub inactive: usize,
}

/// Whether each session counts as active for the filter: its category's
/// coordinator decides when there is one.
fn counted_active(listed: &[Listed<'_>]) -> Vec<bool> {
    let coordinators: HashMap<&str, bool> = listed
        .iter()
        .filter(|session| session.is_coordinator)
        .map(|session| (session.category_id, session.is_active))
        .collect();
    listed
        .iter()
        .map(|session| {
            coordinators
                .get(session.category_id)
                .copied()
                .unwrap_or(session.is_active)
        })
        .collect()
}

fn passes(filter: SidebarFilter, active: bool) -> bool {
    match filter {
        SidebarFilter::All => true,
        SidebarFilter::Active => active,
        SidebarFilter::Inactive => !active,
    }
}

/// Lowercase, without accents, and with every run of spaces as one: the
/// palette's folding, spaces aside.
fn folded(text: &str) -> String {
    let words: Vec<String> = text
        .split_whitespace()
        .map(|word| fold_latin(word).to_lowercase())
        .collect();
    words.join(" ")
}

/// Whether there is something to search for: blank text is none.
pub fn is_searching(text: &str) -> bool {
    !text.trim().is_empty()
}

/// The sidebar once filtered. With «All» and no text it is as it was;
/// otherwise a category with nothing left under it hides, and while
/// searching one with matches opens.
pub fn sidebar_view(
    categories: &[ListedCategory<'_>],
    listed: &[Listed<'_>],
    filter: SidebarFilter,
    text: &str,
) -> SidebarView {
    let searching = is_searching(text);
    let sessions = visibility(listed, filter, text);
    let filters = filter != SidebarFilter::All || searching;
    let with_something: HashSet<&str> = listed
        .iter()
        .zip(&sessions)
        .filter(|(session, seen)| !session.is_pinned && **seen != Visibility::Hidden)
        .map(|(session, _)| session.category_id)
        .collect();
    let categories = categories
        .iter()
        .map(|category| CategoryView {
            shown: !filters || with_something.contains(category.id),
            collapsed: category.collapsed && !searching,
        })
        .collect();
    SidebarView {
        sessions,
        categories,
    }
}

/// What the sidebar does with each of `listed`, in the same order.
pub fn visibility(listed: &[Listed<'_>], filter: SidebarFilter, text: &str) -> Vec<Visibility> {
    let wanted = folded(text);
    let found = |session: &Listed<'_>| {
        wanted.is_empty()
            || folded(session.title).contains(&wanted)
            || folded(session.slug).contains(&wanted)
    };
    let kept: Vec<bool> = listed
        .iter()
        .zip(counted_active(listed))
        .map(|(session, active)| passes(filter, active) && found(session))
        .collect();
    let with_a_match: HashSet<&str> = listed
        .iter()
        .zip(&kept)
        .filter(|(_, kept)| **kept)
        .map(|(session, _)| session.category_id)
        .collect();
    listed
        .iter()
        .zip(&kept)
        .map(|(session, &is_kept)| {
            if is_kept {
                Visibility::Shown
            } else if session.is_coordinator && with_a_match.contains(session.category_id) {
                Visibility::Dimmed
            } else {
                Visibility::Hidden
            }
        })
        .collect()
}

pub fn filter_counts(listed: &[Listed<'_>]) -> FilterCounts {
    let active = counted_active(listed)
        .into_iter()
        .filter(|active| *active)
        .count();
    FilterCounts {
        all: listed.len(),
        active,
        inactive: listed.len() - active,
    }
}
