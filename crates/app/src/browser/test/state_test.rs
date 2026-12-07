//! PLAN §3H: the pages of the workspace follow its page tabs. A page is
//! made the first time its tab shows, kept while the tab exists wherever it
//! moves, and on screen only while its tab is the one on show and nothing
//! of gpui covers it (D-64).

use std::cell::{Cell, RefCell};
use std::convert::Infallible;
use std::rc::Rc;
use std::time::{Duration, Instant};

use lithemux_core::modules::workspace::{Axis, Layout};

use crate::browser::state::{Browsers, Surface};

/// What the user would see of a page.
#[derive(Default)]
struct Seen {
    visible: Cell<bool>,
    alive: Cell<bool>,
    focused: Cell<bool>,
}

struct FakePage(Rc<Seen>);

impl Surface for FakePage {
    fn show(&self, visible: bool) {
        self.0.visible.set(visible);
    }
    fn focus(&self) {
        self.0.focused.set(true);
    }
    fn give_back_focus(&self) {
        self.0.focused.set(false);
    }
}

impl Drop for FakePage {
    fn drop(&mut self) {
        self.0.alive.set(false);
    }
}

/// The pages made, by tab and the URL each was made with.
#[derive(Default)]
struct Maker {
    made: RefCell<Vec<(String, String, Rc<Seen>)>>,
}

impl Maker {
    fn follow(&self, browsers: &mut Browsers<FakePage>, layout: &Layout) {
        let errors = browsers.follow(layout, Instant::now(), |tab, url| {
            let seen = Rc::new(Seen::default());
            seen.alive.set(true);
            let made = (tab.to_string(), url.to_string(), Rc::clone(&seen));
            self.made.borrow_mut().push(made);
            Ok::<_, Infallible>(FakePage(seen))
        });
        assert!(errors.is_empty());
    }

    fn count(&self) -> usize {
        self.made.borrow().len()
    }

    fn seen(&self, tab: &str) -> Rc<Seen> {
        let made = self.made.borrow();
        let found = made.iter().find(|(made, _, _)| made == tab).unwrap();
        Rc::clone(&found.2)
    }
}

/// One pane with a session and a page, the page on show.
fn a_page_on_show() -> (Layout, String) {
    let mut layout = Layout::single();
    let pane = layout.open("a");
    let page = layout.open_page(pane, "http://localhost:3000/");
    (layout, page)
}

// «Al arrancar: las pestañas guardadas vuelven con su URL, pero la página
// carga solo cuando su pestaña se muestra por primera vez»
#[test]
fn a_page_is_made_only_when_its_tab_first_shows() {
    let (mut layout, page) = a_page_on_show();
    layout.select_tab("a");
    let (mut browsers, maker) = (Browsers::default(), Maker::default());
    maker.follow(&mut browsers, &layout);
    assert_eq!(maker.count(), 0);

    layout.select_tab(&page);
    maker.follow(&mut browsers, &layout);
    maker.follow(&mut browsers, &layout);
    let made = maker.made.borrow();
    assert_eq!(made.len(), 1);
    assert_eq!(
        (made[0].0.as_str(), made[0].1.as_str()),
        (page.as_str(), "http://localhost:3000/")
    );
}

// «la página no se recarga al moverla»
#[test]
fn a_page_moved_to_another_pane_is_the_same_page() {
    let (mut layout, page) = a_page_on_show();
    let (mut browsers, maker) = (Browsers::default(), Maker::default());
    maker.follow(&mut browsers, &layout);
    let to = layout.split(1, Axis::Horizontal).unwrap();
    layout.move_tab(&page, to, None);
    maker.follow(&mut browsers, &layout);
    assert_eq!(maker.count(), 1);
    assert!(maker.seen(&page).alive.get());
    assert!(maker.seen(&page).visible.get());
}

#[test]
fn closing_its_tab_takes_the_page_away() {
    let (mut layout, page) = a_page_on_show();
    let (mut browsers, maker) = (Browsers::default(), Maker::default());
    maker.follow(&mut browsers, &layout);
    layout.close_tab(&page);
    maker.follow(&mut browsers, &layout);
    assert!(!maker.seen(&page).alive.get());
}

// A page shows while its tab is the one on show, and hides, without being
// dropped, when the pane shows another tab.
#[test]
fn a_page_shows_only_while_its_tab_is_on_show() {
    let (mut layout, page) = a_page_on_show();
    let (mut browsers, maker) = (Browsers::default(), Maker::default());
    maker.follow(&mut browsers, &layout);
    assert!(maker.seen(&page).visible.get());
    layout.select_tab("a");
    maker.follow(&mut browsers, &layout);
    assert!(!maker.seen(&page).visible.get());
    assert!(maker.seen(&page).alive.get());
    assert!(browsers.shown_page(&page).is_none());
}

// D-64: what covers the window hides every page and takes the keyboard
// back; once uncovered, the page that had it gets it again.
#[test]
fn a_covered_page_hides_and_gives_the_keyboard_back() {
    let (layout, page) = a_page_on_show();
    let (mut browsers, maker) = (Browsers::default(), Maker::default());
    maker.follow(&mut browsers, &layout);
    browsers.focus(Some(&page));
    let seen = maker.seen(&page);
    assert!(seen.focused.get());

    browsers.set_covered(true);
    assert!(!seen.visible.get());
    assert!(!seen.focused.get());

    browsers.set_covered(false);
    assert!(seen.visible.get());
    assert!(seen.focused.get());
}

// A page that could not be made says why, and is tried again the next time
// its tab is on show.
#[test]
fn a_page_that_cannot_be_made_is_tried_again() {
    let (layout, page) = a_page_on_show();
    let mut browsers: Browsers<FakePage> = Browsers::default();
    let start = Instant::now();
    let errors = browsers.follow(&layout, start, |_, _| Err("no window"));
    assert_eq!(errors, ["no window"]);
    assert!(browsers.shown_page(&page).is_none());
    // Not on every frame: it waits before trying again.
    let soon = browsers.follow(&layout, start + Duration::from_millis(100), |_, _| {
        Err("again")
    });
    assert!(soon.is_empty());
    let later = browsers.follow(&layout, start + Duration::from_secs(3), |_, _| {
        Ok::<_, &str>(FakePage(Rc::new(Seen::default())))
    });
    assert!(later.is_empty());
    assert!(browsers.shown_page(&page).is_some());
}

// The title of the page names its tab once the page says it.
#[test]
fn the_title_of_a_page_is_kept_for_its_tab() {
    let (layout, page) = a_page_on_show();
    let (mut browsers, maker) = (Browsers::default(), Maker::default());
    maker.follow(&mut browsers, &layout);
    assert_eq!(browsers.title(&page), None);
    browsers.set_title(&page, "Docs");
    assert_eq!(browsers.title(&page), Some("Docs"));
    browsers.set_title(&page, "   ");
    assert_eq!(browsers.title(&page), None);
}

// Audit of the merge, 1: while the system lets go of a dictation, a page
// chosen for the keyboard does not take it yet. Its WebKit view would be
// the input client, and the dictation's final text would land in the page.
#[test]
fn a_held_keyboard_reaches_the_page_only_when_released() {
    let (layout, page) = a_page_on_show();
    let (mut browsers, maker) = (Browsers::default(), Maker::default());
    maker.follow(&mut browsers, &layout);
    browsers.hold_the_keyboard();
    browsers.focus(Some(&page));
    assert!(!maker.seen(&page).focused.get());
    browsers.release_the_keyboard();
    assert!(maker.seen(&page).focused.get());
}

// The keyboard went elsewhere while it was held: releasing gives it to no
// page.
#[test]
fn a_keyboard_that_left_while_held_goes_to_no_page() {
    let (layout, page) = a_page_on_show();
    let (mut browsers, maker) = (Browsers::default(), Maker::default());
    maker.follow(&mut browsers, &layout);
    browsers.hold_the_keyboard();
    browsers.focus(Some(&page));
    browsers.focus(None);
    browsers.release_the_keyboard();
    assert!(!maker.seen(&page).focused.get());
}
