//! 3F-e: «los clics se reportan al programa que pidió el ratón». The left
//! button as xterm reports it, with drags and hover by mode; Shift keeps
//! the local selection; without the mouse asked for, a click may move the
//! cursor only on the normal screen.

use crate::terminal_view::mouse_report::Encoding;
use crate::terminal_view::pointer_policy::{
    LeftPress, PointerModes, Tracking, click_may_move_the_cursor, left_press, left_release,
    pointer_motion,
};

const SGR: Encoding = Encoding {
    sgr: true,
    utf8: false,
};
const CLASSIC: Encoding = Encoding {
    sgr: false,
    utf8: false,
};
const UTF8: Encoding = Encoding {
    sgr: false,
    utf8: true,
};
const ASKED: [Tracking; 3] = [Tracking::Clicks, Tracking::Drags, Tracking::Motion];

fn modes(tracking: Tracking, encoding: Encoding) -> PointerModes {
    PointerModes {
        tracking,
        alt_screen: true,
        encoding,
    }
}

// PLAN §3F-e, A.1: press is button 0; release is SGR «m», or button 3.
#[test]
fn a_press_and_its_release_reach_the_program_in_every_mode() {
    for tracking in ASKED {
        let sgr = modes(tracking, SGR);
        assert_eq!(
            left_press(sgr, false, (4, 2)),
            LeftPress::Report(b"\x1b[<0;5;3M".to_vec()),
            "{tracking:?}"
        );
        assert_eq!(left_release(sgr, (4, 2)), b"\x1b[<0;5;3m", "{tracking:?}");
    }
}

#[test]
fn the_classic_form_releases_with_button_three() {
    let classic = modes(Tracking::Clicks, CLASSIC);
    assert_eq!(
        left_press(classic, false, (4, 2)),
        LeftPress::Report(vec![0x1b, b'[', b'M', 32, 32 + 5, 32 + 3])
    );
    assert_eq!(
        left_release(classic, (4, 2)),
        vec![0x1b, b'[', b'M', 32 + 3, 32 + 5, 32 + 3]
    );
}

#[test]
// Audit of 3F-e, 3: like xterm, the classic form says 223 past 223, so a
// drag or a release there is never lost and no button stays down.
fn past_223_the_classic_form_says_223_and_utf8_says_the_place() {
    let classic = modes(Tracking::Drags, CLASSIC);
    assert_eq!(
        left_press(classic, false, (222, 0)),
        LeftPress::Report(vec![0x1b, b'[', b'M', 32, 255, 33])
    );
    assert_eq!(
        left_press(classic, false, (300, 250)),
        LeftPress::Report(vec![0x1b, b'[', b'M', 32, 255, 255])
    );
    assert_eq!(
        pointer_motion(classic, true, (301, 250), Some((300, 250))),
        Some(vec![0x1b, b'[', b'M', 64, 255, 255])
    );
    assert_eq!(
        left_release(classic, (300, 250)),
        vec![0x1b, b'[', b'M', 32 + 3, 255, 255]
    );
    let utf8 = modes(Tracking::Clicks, UTF8);
    let mut expected = vec![0x1b, b'[', b'M', 32];
    expected.extend("\u{120}".as_bytes()); // 32 + 256
    expected.push(33);
    assert_eq!(
        left_press(utf8, false, (255, 0)),
        LeftPress::Report(expected)
    );
}

// PLAN §3F-e, A.4: Shift keeps the local selection, as xterm and Ghostty.
#[test]
fn shift_keeps_the_local_selection() {
    for tracking in ASKED {
        assert_eq!(
            left_press(modes(tracking, SGR), true, (4, 2)),
            LeftPress::Local
        );
    }
}

#[test]
fn without_the_mouse_asked_for_the_press_is_local() {
    for screen in [false, true] {
        let off = PointerModes {
            alt_screen: screen,
            ..PointerModes::default()
        };
        assert_eq!(left_press(off, false, (4, 2)), LeftPress::Local);
    }
}

// PLAN §3F-e, A.2: drags with 1002 and 1003, as 32 + button.
#[test]
fn a_drag_is_reported_with_1002_and_1003_only() {
    for tracking in [Tracking::Drags, Tracking::Motion] {
        assert_eq!(
            pointer_motion(modes(tracking, SGR), true, (6, 2), Some((4, 2))),
            Some(b"\x1b[<32;7;3M".to_vec()),
            "{tracking:?}"
        );
    }
    assert_eq!(
        pointer_motion(modes(Tracking::Clicks, SGR), true, (6, 2), Some((4, 2))),
        None
    );
    assert_eq!(
        pointer_motion(modes(Tracking::Drags, CLASSIC), true, (6, 2), None),
        Some(vec![0x1b, b'[', b'M', 32 + 32, 32 + 7, 32 + 3])
    );
}

#[test]
fn hover_is_reported_with_1003_only() {
    assert_eq!(
        pointer_motion(modes(Tracking::Motion, SGR), false, (6, 2), None),
        Some(b"\x1b[<35;7;3M".to_vec())
    );
    for tracking in [Tracking::Clicks, Tracking::Drags] {
        assert_eq!(
            pointer_motion(modes(tracking, SGR), false, (6, 2), None),
            None,
            "{tracking:?}"
        );
    }
    assert_eq!(
        pointer_motion(PointerModes::default(), false, (6, 2), None),
        None
    );
}

#[test]
fn a_move_within_the_same_cell_is_not_reported_again() {
    for held in [false, true] {
        assert_eq!(
            pointer_motion(modes(Tracking::Motion, SGR), held, (6, 2), Some((6, 2))),
            None
        );
    }
}

// PLAN §3F-e, B: arrows only without the mouse, on the normal screen.
#[test]
fn a_click_moves_the_cursor_only_without_the_mouse_on_the_normal_screen() {
    let normal = PointerModes::default();
    assert!(click_may_move_the_cursor(normal));
    let alternate = PointerModes {
        alt_screen: true,
        ..normal
    };
    assert!(!click_may_move_the_cursor(alternate));
    for tracking in ASKED {
        for alt_screen in [false, true] {
            let asked = PointerModes {
                tracking,
                alt_screen,
                ..normal
            };
            assert!(!click_may_move_the_cursor(asked), "{tracking:?}");
        }
    }
}
