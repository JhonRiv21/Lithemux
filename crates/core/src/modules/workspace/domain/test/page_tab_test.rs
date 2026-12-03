//! PLAN §3H, «La pestaña», 1: «Una pestaña más del panel: vive en
//! `pane.tabs` y en la disposición guardada, con su URL; se mueve, se
//! reordena y se cierra como las de sesión […]; cerrar la última pestaña de
//! un panel funciona igual, tenga página o no».

use crate::modules::workspace::domain::layout::Layout;
use crate::modules::workspace::domain::page_tab::is_page_tab;
use crate::modules::workspace::domain::split_tree::Axis;
use crate::modules::workspace::domain::stored_layout::{from_stored, to_stored};

const SESSION: &str = "0b9f4f8e-9d1c-4c4f-9a59-3f1c2d7e8a10";
const OTHER: &str = "1c0a5a9f-0e2d-4d5a-8b6a-4a2d3e8f9b21";

fn tabs_of(layout: &Layout, pane: u32) -> Vec<&str> {
    let pane = layout.pane(pane).unwrap();
    pane.tabs.iter().map(String::as_str).collect()
}

/// A pane with a session, and a page opened in it.
fn with_a_page() -> (Layout, u32, String) {
    let mut layout = Layout::single();
    let pane = layout.open(SESSION);
    let page = layout.open_page(pane, "http://localhost:3000/");
    (layout, pane, page)
}

#[test]
fn a_page_opens_as_the_tab_on_show_of_its_pane() {
    let (layout, pane, page) = with_a_page();
    assert_eq!(tabs_of(&layout, pane), [SESSION, page.as_str()]);
    assert_eq!(layout.active_pane().active_tab(), Some(page.as_str()));
    assert_eq!(layout.page_url(&page), Some("http://localhost:3000/"));
}

// A page is not a session: what runs, wakes and reads sessions skips it.
#[test]
fn a_page_on_show_is_not_a_session_on_show() {
    let (layout, _, page) = with_a_page();
    assert_eq!(layout.active_pane().active_session(), None);
    assert!(layout.visible_sessions().is_empty());
    assert_eq!(layout.visible_pages(), [page.as_str()]);
}

#[test]
fn page_ids_never_repeat_nor_look_like_a_session() {
    let (mut layout, pane, first) = with_a_page();
    layout.close_tab(&first);
    let second = layout.open_page(pane, "about:blank");
    assert_ne!(first, second);
    assert!(is_page_tab(&first) && is_page_tab(&second));
    assert!(!is_page_tab(SESSION));
}

#[test]
fn a_page_keeps_the_address_it_was_taken_to() {
    let (mut layout, _, page) = with_a_page();
    layout.set_page_url(&page, "http://localhost:3000/docs");
    assert_eq!(layout.page_url(&page), Some("http://localhost:3000/docs"));
    layout.set_page_url("page-999", "http://elsewhere/");
    assert_eq!(layout.page_url("page-999"), None);
}

// «se mueve, se reordena»: as a session's tab, and with its URL.
#[test]
fn a_page_moves_to_another_pane_with_its_url() {
    let (mut layout, from, page) = with_a_page();
    let to = layout.split(from, Axis::Horizontal).unwrap();
    layout.open(OTHER);
    layout.move_tab(&page, to, Some(0));
    assert_eq!(tabs_of(&layout, to), [page.as_str(), OTHER]);
    assert_eq!(tabs_of(&layout, from), [SESSION]);
    assert_eq!(layout.page_url(&page), Some("http://localhost:3000/"));
}

// «cerrar la última pestaña de un panel funciona igual, tenga página o no»
#[test]
fn closing_the_last_tab_of_a_pane_closes_it_whether_it_is_a_page_or_not() {
    let mut layout = Layout::single();
    let first = layout.open(SESSION);
    let second = layout.split(first, Axis::Vertical).unwrap();
    let page = layout.open_page(second, "about:blank");
    layout.close_tab(&page);
    assert!(layout.pane(second).is_none());
    assert_eq!(layout.page_url(&page), None);

    let mut only = Layout::single();
    let pane = only.active_pane().id;
    let page = only.open_page(pane, "about:blank");
    only.close_tab(&page);
    assert!(only.pane(pane).unwrap().tabs.is_empty());
}

// Closing a pane gives back the sessions it had, for the app to close; its
// pages simply go.
#[test]
fn closing_a_pane_gives_back_only_its_sessions() {
    let (mut layout, pane, page) = with_a_page();
    assert_eq!(layout.close_pane(pane), [SESSION]);
    assert_eq!(layout.page_url(&page), None);
}

// Restoring drops the tabs of sessions that are gone, never the pages.
#[test]
fn restoring_keeps_the_pages() {
    let (mut layout, pane, page) = with_a_page();
    layout.keep_sessions(|_| false);
    assert_eq!(tabs_of(&layout, pane), [page.as_str()]);
    assert_eq!(layout.page_url(&page), Some("http://localhost:3000/"));
}

// «vive […] en la disposición guardada, con su URL»
#[test]
fn a_saved_layout_keeps_its_pages_and_their_urls() {
    let (layout, pane, page) = with_a_page();
    let restored = from_stored(&to_stored(&layout)).unwrap();
    assert_eq!(tabs_of(&restored, pane), [SESSION, page.as_str()]);
    assert_eq!(restored.page_url(&page), Some("http://localhost:3000/"));
    assert_eq!(restored, layout);
}

// A layout saved before pages existed reads as before, and a page whose
// URL went missing is dropped rather than shown blank.
#[test]
fn a_saved_layout_of_before_or_with_a_page_without_url_still_loads() {
    let before =
        r#"{"root":{"Pane":1},"panes":[{"id":1,"tabs":["s1"],"active":0}],"active_pane":1}"#;
    let layout = from_stored(before).unwrap();
    assert_eq!(tabs_of(&layout, 1), ["s1"]);

    let lost = r#"{"root":{"Pane":1},"panes":[{"id":1,"tabs":["s1","page-3"],"active":1}],"active_pane":1}"#;
    let layout = from_stored(lost).unwrap();
    assert_eq!(tabs_of(&layout, 1), ["s1"]);
}

// As D-67 for sessions: when the session of a pane of a split is deleted,
// the pane stays while it still has a page, and the page with its URL.
#[test]
fn a_pane_whose_session_is_deleted_stays_with_its_page() {
    let mut layout = Layout::single();
    let left = layout.open(SESSION);
    let right = layout.split(left, Axis::Horizontal).unwrap();
    layout.open(OTHER);
    let page = layout.open_page(right, "http://localhost:3000/");
    layout.keep_sessions(|session| session != OTHER);
    assert_eq!(tabs_of(&layout, right), [page.as_str()]);
    assert_eq!(layout.page_url(&page), Some("http://localhost:3000/"));
    assert_eq!(layout.active_pane().active_tab(), Some(page.as_str()));

    layout.close_tab(&page);
    assert!(layout.pane(right).is_none());
    assert_eq!(tabs_of(&layout, left), [SESSION]);
}
