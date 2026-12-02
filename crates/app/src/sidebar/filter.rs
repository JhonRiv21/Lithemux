//! The sidebar once filtered by state and by text (PLAN §3.8): the rule is
//! `core`'s, applied here to the cards. No gpui.

use std::collections::HashMap;

use lithemux_core::modules::session::{
    FilterCounts, Listed, ListedCategory, Visibility, filter_counts, sidebar_view,
};
use lithemux_core::modules::settings::SidebarFilter;

use super::tree::{Card, Group, Tree};

/// Every card, in the order of the sidebar.
fn every_card(tree: &Tree) -> impl Iterator<Item = &Card> {
    let in_groups = tree
        .groups
        .iter()
        .flat_map(|group| group.header.iter().chain(&group.cards));
    tree.pinned.iter().chain(in_groups)
}

fn listed(card: &Card) -> Listed<'_> {
    let slug = card
        .address
        .split_once('/')
        .map_or(card.address.as_str(), |(_, slug)| slug);
    Listed {
        category_id: &card.category_id,
        is_coordinator: card.is_coordinator,
        is_active: card.status.is_active(),
        is_pinned: card.is_pinned,
        title: &card.title,
        slug,
    }
}

/// How many sessions each filter would show.
pub fn counts(tree: &Tree) -> FilterCounts {
    let listed: Vec<Listed<'_>> = every_card(tree).map(listed).collect();
    filter_counts(&listed)
}

/// What the sidebar shows, as `core`'s rule says: the sessions and the
/// categories it leaves, each category folded as the rule says for now.
pub fn filtered(tree: &Tree, filter: SidebarFilter, text: &str) -> Tree {
    let cards: Vec<&Card> = every_card(tree).collect();
    let listed: Vec<Listed<'_>> = cards.iter().map(|card| listed(card)).collect();
    let categories: Vec<ListedCategory<'_>> = tree
        .groups
        .iter()
        .map(|group| ListedCategory {
            id: &group.category_id,
            collapsed: group.collapsed,
        })
        .collect();
    let view = sidebar_view(&categories, &listed, filter, text);
    let seen: HashMap<&str, Visibility> = cards
        .iter()
        .map(|card| card.session_id.as_str())
        .zip(view.sessions)
        .collect();
    let kept = |card: &Card| match seen.get(card.session_id.as_str()) {
        Some(Visibility::Shown) => Some(card.clone()),
        Some(Visibility::Dimmed) => Some(Card {
            dimmed: true,
            ..card.clone()
        }),
        _ => None,
    };
    let groups = tree
        .groups
        .iter()
        .zip(view.categories)
        .filter(|(_, category)| category.shown)
        .map(|(group, category)| Group {
            collapsed: category.collapsed,
            header: group.header.as_ref().and_then(kept),
            cards: group.cards.iter().filter_map(kept).collect(),
            ..group.clone()
        });
    Tree {
        pinned: tree.pinned.iter().filter_map(kept).collect(),
        groups: groups.collect(),
    }
}
