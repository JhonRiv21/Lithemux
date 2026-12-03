//! Audit of 3H, 1 to 3: any script of a page can post what the page tells
//! the app. What a page asks for is taken only when the app can see that
//! the user asked: the page is on show, nothing covers it, the pointer is
//! on it, it has the keyboard, and not more often than a person would.

use std::time::{Duration, Instant};

use lithemux_core::modules::workspace::{Axis, Layout};
use lithemux_webview::page::Place;

use crate::browser::state::{Browsers, Surface};

struct Quiet;

impl Surface for Quiet {
    fn show(&self, _: bool) {}
    fn focus(&self) {}
    fn give_back_focus(&self) {}
}

const AREA: Place = Place {
    x: 200.0,
    y: 40.0,
    width: 600.0,
    height: 400.0,
};

/// Two panes: a session on the left, and on the right a page on show in
/// `AREA`, and a second page of the same pane, not on show.
fn two_pages() -> (Layout, Browsers<Quiet>, String, String) {
    let mut layout = Layout::single();
    layout.open("a");
    let right = layout.split(1, Axis::Horizontal).unwrap();
    let hidden = layout.open_page(right, "http://localhost:3000/");
    let shown = layout.open_page(right, "http://localhost:4000/");
    let mut browsers = Browsers::default();
    layout.select_tab(&hidden);
    let errors = browsers.follow(&layout, Instant::now(), |_, _| Ok::<_, ()>(Quiet));
    assert!(errors.is_empty());
    layout.select_tab(&shown);
    let errors = browsers.follow(&layout, Instant::now(), |_, _| Ok::<_, ()>(Quiet));
    assert!(errors.is_empty());
    browsers.placed(&shown, AREA);
    (layout, browsers, shown, hidden)
}

// «una página que no está a la vista no puede quedarse con el teclado»
#[test]
fn a_page_not_on_show_cannot_take_the_keyboard() {
    let (_, mut browsers, shown, hidden) = two_pages();
    assert!(!browsers.accepts_click(&hidden, (300.0, 100.0)));
    browsers.set_covered(true);
    assert!(!browsers.accepts_click(&shown, (300.0, 100.0)));
    browsers.set_covered(false);
    assert!(browsers.accepts_click(&shown, (300.0, 100.0)));
}

// «un clic fuera de su área no cuenta»: a page cannot move the pointer.
#[test]
fn a_click_outside_its_area_does_not_count() {
    let (_, browsers, shown, _) = two_pages();
    for outside in [
        (100.0, 100.0),
        (900.0, 100.0),
        (300.0, 10.0),
        (300.0, 500.0),
    ] {
        assert!(!browsers.accepts_click(&shown, outside), "{outside:?}");
    }
    assert!(browsers.accepts_click(&shown, (200.0, 40.0)));
}

// A page that was never placed has no area to be clicked in.
#[test]
fn a_page_never_placed_takes_no_click() {
    let mut layout = Layout::single();
    let page = layout.open_page(1, "about:blank");
    let mut browsers: Browsers<Quiet> = Browsers::default();
    browsers.follow(&layout, Instant::now(), |_, _| Ok::<_, ()>(Quiet));
    assert!(!browsers.accepts_click(&page, (0.0, 0.0)));
}

// The keys a page forwards count only from the page that has the keyboard.
#[test]
fn only_the_page_with_the_keyboard_forwards_keys() {
    let (_, mut browsers, shown, hidden) = two_pages();
    assert!(!browsers.accepts_key(&shown));
    browsers.focus(Some(&shown));
    assert!(browsers.accepts_key(&shown));
    assert!(!browsers.accepts_key(&hidden));
    browsers.set_covered(true);
    assert!(!browsers.accepts_key(&shown));
}

// window.open: from the page on show only, and once a second at most.
#[test]
fn a_page_opens_tabs_only_on_show_and_not_in_a_burst() {
    let (_, mut browsers, shown, hidden) = two_pages();
    let now = Instant::now();
    assert!(!browsers.accepts_new_tab(&hidden, now));
    assert!(browsers.accepts_new_tab(&shown, now));
    assert!(!browsers.accepts_new_tab(&shown, now + Duration::from_millis(200)));
    assert!(browsers.accepts_new_tab(&shown, now + Duration::from_millis(1100)));
}

// A download is offered only from the page that has the keyboard, and not
// in a burst; the user still has to click to open it.
#[test]
fn a_download_is_offered_only_from_the_page_in_use() {
    let (_, mut browsers, shown, hidden) = two_pages();
    let now = Instant::now();
    assert!(!browsers.accepts_download(&shown, now));
    browsers.focus(Some(&shown));
    assert!(browsers.accepts_download(&shown, now));
    assert!(!browsers.accepts_download(&shown, now + Duration::from_millis(500)));
    assert!(!browsers.accepts_download(&hidden, now + Duration::from_secs(5)));
    assert!(browsers.accepts_download(&shown, now + Duration::from_secs(5)));
}

// Audit of 3H, 8: a tooltip hides only the page it falls on.
#[test]
fn a_tooltip_hides_only_the_page_it_falls_on() {
    let (_, mut browsers, shown, _) = two_pages();
    let away = Place {
        x: 0.0,
        y: 500.0,
        width: 150.0,
        height: 30.0,
    };
    browsers.set_tooltip(Some(away));
    assert!(browsers.shown_page(&shown).is_some());
    let over = Place {
        x: 180.0,
        y: 20.0,
        width: 150.0,
        height: 30.0,
    };
    browsers.set_tooltip(Some(over));
    assert!(browsers.shown_page(&shown).is_none());
    browsers.set_tooltip(None);
    assert!(browsers.shown_page(&shown).is_some());
}
