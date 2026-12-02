//! PLAN §3.8 and the audit of 3D: what the sidebar shows of each category,
//! the search, and the spaces in it.

use crate::modules::session::domain::sidebar_filter_policy::{
    CategoryView, Listed, ListedCategory, Visibility, is_searching, sidebar_view, visibility,
};
use crate::modules::settings::SidebarFilter;

use Visibility::{Dimmed, Hidden, Shown};

fn session(
    category: &'static str,
    title: &'static str,
    active: bool,
    coordinator: bool,
) -> Listed<'static> {
    Listed {
        category_id: category,
        is_coordinator: coordinator,
        is_active: active,
        is_pinned: false,
        title,
        slug: title,
    }
}

fn coordinator(category: &'static str, title: &'static str, active: bool) -> Listed<'static> {
    session(category, title, active, true)
}

fn member(category: &'static str, title: &'static str, active: bool) -> Listed<'static> {
    session(category, title, active, false)
}

fn category(id: &'static str, collapsed: bool) -> ListedCategory<'static> {
    ListedCategory { id, collapsed }
}

const SHOWN_OPEN: CategoryView = CategoryView {
    shown: true,
    collapsed: false,
};
const HIDDEN: CategoryView = CategoryView {
    shown: false,
    collapsed: false,
};

// PLAN §3.8: with «Todas» and no text the sidebar is as it was: every
// session, every category (empty ones too), each fold as stored.
#[test]
fn with_all_and_no_text_nothing_changes() {
    let categories = [
        category("a", true),
        category("b", false),
        category("empty", false),
    ];
    let listed = [member("a", "api", false), member("b", "web", true)];
    let view = sidebar_view(&categories, &listed, SidebarFilter::All, "  ");
    assert_eq!(view.sessions, [Shown, Shown]);
    assert_eq!(
        view.categories,
        [
            CategoryView {
                shown: true,
                collapsed: true,
            },
            SHOWN_OPEN,
            SHOWN_OPEN,
        ]
    );
}

// PLAN §3.8: «se oculta si no le queda ninguna». With a filter, that goes
// for a category without sessions too.
#[test]
fn a_category_the_filter_leaves_empty_hides() {
    let categories = [
        category("a", false),
        category("b", false),
        category("empty", false),
    ];
    let listed = [member("a", "api", true), member("b", "web", false)];
    let view = sidebar_view(&categories, &listed, SidebarFilter::Active, "");
    assert_eq!(view.categories, [SHOWN_OPEN, HIDDEN, HIDDEN]);
}

// A pinned session shows among the pinned ones, not under its category:
// it does not keep the category in view on its own.
#[test]
fn a_pinned_match_does_not_keep_its_category_in_view() {
    let mut pinned = member("b", "api", true);
    pinned.is_pinned = true;
    let view = sidebar_view(
        &[category("b", false)],
        &[pinned, member("b", "web", true)],
        SidebarFilter::All,
        "api",
    );
    assert_eq!(view.sessions, [Shown, Hidden]);
    assert_eq!(view.categories, [HIDDEN]);
}

// Planner, 3D, 3: while there is text, a folded category with matches
// opens; its stored fold is not the policy's to change.
#[test]
fn a_folded_category_opens_only_while_searching() {
    let categories = [category("a", true)];
    let listed = [member("a", "api", true)];
    let searching = sidebar_view(&categories, &listed, SidebarFilter::All, "api");
    assert_eq!(searching.categories, [SHOWN_OPEN]);
    let by_state = sidebar_view(&categories, &listed, SidebarFilter::Active, "");
    assert_eq!(
        by_state.categories,
        [CategoryView {
            shown: true,
            collapsed: true,
        }]
    );
}

// Blank text is no search.
#[test]
fn only_text_that_is_not_blank_searches() {
    assert!(!is_searching(""));
    assert!(!is_searching(" \t "));
    assert!(is_searching(" a "));
}

// Audit of 3D (9): spaces repeated in the middle count as one, in what is
// typed and in the title compared.
#[test]
fn repeated_spaces_count_as_one() {
    let listed = [
        member("b", "Revisión de pagos", false),
        member("b", "Notas   del  día", false),
    ];
    assert_eq!(
        visibility(&listed, SidebarFilter::All, "revision   de"),
        [Shown, Hidden]
    );
    assert_eq!(
        visibility(&listed, SidebarFilter::All, "notas del dia"),
        [Hidden, Shown]
    );
}

// Audit of 3D, a limit that stays (D-69): a pinned coordinator that heads a
// match shows dimmed among the pinned ones, away from the match.
#[test]
fn a_pinned_coordinator_of_a_match_shows_dimmed_where_it_is_pinned() {
    let mut lead = coordinator("a", "lead", true);
    lead.is_pinned = true;
    let view = sidebar_view(
        &[category("a", false)],
        &[lead, member("a", "api", true)],
        SidebarFilter::All,
        "api",
    );
    assert_eq!(view.sessions, [Dimmed, Shown]);
    assert_eq!(view.categories, [SHOWN_OPEN]);
}
