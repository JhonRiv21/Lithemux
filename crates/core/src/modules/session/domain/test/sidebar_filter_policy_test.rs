//! PLAN §3.8: the filter of the sidebar, by state and by text.

use crate::modules::session::domain::sidebar_filter_policy::{
    FilterCounts, Listed, Visibility, filter_counts, visibility,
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

fn by_state(listed: &[Listed<'_>], filter: SidebarFilter) -> Vec<Visibility> {
    visibility(listed, filter, "")
}

// PLAN §3.8: with «All» and no text, everything shows, as before.
#[test]
fn with_no_filter_every_session_shows() {
    let listed = [
        coordinator("a", "lead", false),
        member("a", "api", true),
        member("b", "web", false),
    ];
    assert_eq!(by_state(&listed, SidebarFilter::All), [Shown, Shown, Shown]);
}

// PLAN §3.8: «Una categoría con coordinadora entra entera en "Activas" si la
// coordinadora está activa, con todas sus sesiones debajo, vivas o no.»
#[test]
fn an_active_coordinator_takes_its_whole_category_into_active() {
    let listed = [
        coordinator("a", "lead", true),
        member("a", "api", false),
        member("a", "web", false),
    ];
    assert_eq!(
        by_state(&listed, SidebarFilter::Active),
        [Shown, Shown, Shown]
    );
    assert_eq!(
        by_state(&listed, SidebarFilter::Inactive),
        [Hidden, Hidden, Hidden]
    );
}

// PLAN §3.8: «Si la coordinadora no está activa, la categoría entera va a
// "Inactivas", aunque alguna sesión siga viva.»
#[test]
fn a_hibernated_coordinator_takes_its_whole_category_into_inactive() {
    let listed = [
        coordinator("a", "lead", false),
        member("a", "api", true),
        member("a", "web", false),
    ];
    assert_eq!(
        by_state(&listed, SidebarFilter::Inactive),
        [Shown, Shown, Shown]
    );
    assert_eq!(
        by_state(&listed, SidebarFilter::Active),
        [Hidden, Hidden, Hidden]
    );
}

// PLAN §3.8: «Una categoría sin coordinadora se filtra sesión por sesión.»
#[test]
fn without_a_coordinator_each_session_goes_by_its_own_state() {
    let listed = [member("b", "api", true), member("b", "web", false)];
    assert_eq!(by_state(&listed, SidebarFilter::Active), [Shown, Hidden]);
    assert_eq!(by_state(&listed, SidebarFilter::Inactive), [Hidden, Shown]);
}

// PLAN §3.8: the rule is per category; one category does not decide for
// another.
#[test]
fn each_category_follows_its_own_rule() {
    let listed = [
        coordinator("a", "lead", true),
        member("a", "api", false),
        member("b", "web", false),
        member("b", "cli", true),
    ];
    assert_eq!(
        by_state(&listed, SidebarFilter::Active),
        [Shown, Shown, Hidden, Shown]
    );
}

// PLAN §3.8: «"Abierta en otro lado" cuenta como activa». The app says so
// with `is_active`; here, such a coordinator takes its category along.
#[test]
fn a_coordinator_open_elsewhere_counts_as_active() {
    let open_elsewhere = coordinator("a", "lead", true);
    let listed = [open_elsewhere, member("a", "api", false)];
    assert_eq!(by_state(&listed, SidebarFilter::Active), [Shown, Shown]);
}

// PLAN §3.8: «no distingue tildes ni mayúsculas, con el mismo plegado que
// la paleta».
#[test]
fn the_text_finds_a_session_without_minding_accents_or_case() {
    let listed = [
        member("b", "Revisión de PAGOS", false),
        member("b", "deploy", false),
    ];
    for typed in ["revision", "REVISIÓN", "pagos", "de pa", "visio"] {
        assert_eq!(
            visibility(&listed, SidebarFilter::All, typed),
            [Shown, Hidden],
            "{typed:?}"
        );
    }
}

// Answer of the planner (3D, 5): the slug finds it too; the name of the
// category does not.
#[test]
fn the_text_looks_at_the_title_and_the_slug_only() {
    let mut by_slug = member("pagos", "Revisión", false);
    by_slug.slug = "rev-api";
    assert_eq!(
        visibility(&[by_slug.clone()], SidebarFilter::All, "rev-api"),
        [Shown]
    );
    assert_eq!(
        visibility(&[by_slug], SidebarFilter::All, "pagos"),
        [Hidden]
    );
}

// PLAN §3.8: «si una sesión coincide, su coordinadora se muestra como
// cabecera atenuada, aunque no coincida».
#[test]
fn the_coordinator_of_a_match_shows_dimmed() {
    let listed = [
        coordinator("a", "lead", true),
        member("a", "api", true),
        member("a", "web", true),
        coordinator("c", "boss", true),
        member("c", "docs", true),
    ];
    assert_eq!(
        visibility(&listed, SidebarFilter::All, "api"),
        [Dimmed, Shown, Hidden, Hidden, Hidden]
    );
}

// A coordinator that matches is a match, not a dimmed header.
#[test]
fn a_coordinator_that_matches_shows_in_full() {
    let listed = [coordinator("a", "lead", true), member("a", "api", true)];
    assert_eq!(
        visibility(&listed, SidebarFilter::All, "lead"),
        [Shown, Hidden]
    );
}

// PLAN §3.8: the text «se combina con el filtro por estado».
#[test]
fn the_two_filters_combine() {
    let listed = [
        member("b", "api one", true),
        member("b", "api two", false),
        member("b", "web", true),
        coordinator("a", "lead", false),
        member("a", "api three", true),
    ];
    assert_eq!(
        visibility(&listed, SidebarFilter::Active, "api"),
        [Shown, Hidden, Hidden, Hidden, Hidden]
    );
    assert_eq!(
        visibility(&listed, SidebarFilter::Inactive, "api"),
        [Hidden, Shown, Hidden, Dimmed, Shown]
    );
}

// Blank text filters nothing.
#[test]
fn blank_text_is_no_text() {
    let listed = [member("b", "api", true), member("b", "web", false)];
    assert_eq!(
        visibility(&listed, SidebarFilter::All, "   "),
        [Shown, Shown]
    );
}

// Answer of the planner (3D, 4): each number counts what the sidebar would
// show with that filter, the coordinator's rule applied and without the
// text; a coordinator active with three hibernated sessions counts four
// active.
#[test]
fn each_number_counts_what_its_filter_would_show() {
    let listed = [
        coordinator("a", "lead", true),
        member("a", "api", false),
        member("a", "web", false),
        member("a", "cli", false),
        coordinator("c", "boss", false),
        member("c", "docs", true),
        member("b", "free", true),
        member("b", "idle", false),
    ];
    assert_eq!(
        filter_counts(&listed),
        FilterCounts {
            all: 8,
            active: 5,
            inactive: 3,
        }
    );
}

// Answer of the planner (3D, 4): every session falls in one group only, so
// «Activas» + «Inactivas» = «Todas».
#[test]
fn active_and_inactive_add_up_to_all() {
    let cases: [&[Listed<'static>]; 3] = [
        &[],
        &[coordinator("a", "lead", false), member("a", "api", true)],
        &[
            member("b", "x", true),
            member("b", "y", false),
            coordinator("a", "z", true),
        ],
    ];
    for listed in cases {
        let counts = filter_counts(listed);
        assert_eq!(counts.active + counts.inactive, counts.all);
        for (filter, count) in [
            (SidebarFilter::All, counts.all),
            (SidebarFilter::Active, counts.active),
            (SidebarFilter::Inactive, counts.inactive),
        ] {
            let shown = by_state(listed, filter);
            assert_eq!(shown.iter().filter(|v| **v == Shown).count(), count);
        }
    }
}
