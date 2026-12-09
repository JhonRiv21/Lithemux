//! 3F-c: «la rueda nunca se traduce en teclas». With mouse reports the
//! program gets the wheel as buttons 64 and 65 at the pointer's cell; on
//! the normal screen it moves the scrollback; on the alternate screen
//! without reports it does nothing.

use crate::terminal_view::wheel::{WheelAction, WheelModes, wheel_action};

const UP: &[u8] = b"\x1b[A";
const DOWN: &[u8] = b"\x1b[B";
const APP_UP: &[u8] = b"\x1bOA";
const APP_DOWN: &[u8] = b"\x1bOB";

fn sends_an_arrow(action: &WheelAction) -> bool {
    let WheelAction::Report(bytes) = action else {
        return false;
    };
    [UP, DOWN, APP_UP, APP_DOWN]
        .iter()
        .any(|arrow| bytes.windows(arrow.len()).any(|window| window == *arrow))
}

// The bug: Claude Code on the alternate screen, with alternate scroll
// (1007) and no mouse reports. The touchpad walked the prompt history.
#[test]
fn the_wheel_on_the_alternate_screen_without_reports_does_nothing() {
    let modes = WheelModes {
        alt_screen: true,
        ..WheelModes::default()
    };
    for lines in [1, 3, -1, -3] {
        let action = wheel_action(lines, modes, (4, 2));
        assert_eq!(action, WheelAction::Nothing);
        assert!(!sends_an_arrow(&action));
    }
}

#[test]
fn the_wheel_on_the_normal_screen_moves_the_scrollback() {
    let modes = WheelModes::default();
    assert_eq!(wheel_action(3, modes, (0, 0)), WheelAction::Scrollback(3));
    assert_eq!(wheel_action(-2, modes, (0, 0)), WheelAction::Scrollback(-2));
}

#[test]
fn no_movement_is_nothing() {
    assert_eq!(
        wheel_action(0, WheelModes::default(), (0, 0)),
        WheelAction::Nothing
    );
}

// SGR (1006): «ESC [ < 64 ; x ; y M», one report per line, cells from 1.
#[test]
fn with_sgr_reports_the_wheel_is_buttons_64_and_65_at_the_pointer() {
    let modes = WheelModes {
        alt_screen: true,
        mouse_report: true,
        sgr: true,
        ..WheelModes::default()
    };
    assert_eq!(
        wheel_action(1, modes, (9, 4)),
        WheelAction::Report(b"\x1b[<64;10;5M".to_vec())
    );
    assert_eq!(
        wheel_action(-2, modes, (0, 0)),
        WheelAction::Report(b"\x1b[<65;1;1M\x1b[<65;1;1M".to_vec())
    );
}

// The classic form: «ESC [ M» and three bytes, each one plus 32.
#[test]
fn with_classic_reports_the_wheel_is_three_bytes_plus_32() {
    let modes = WheelModes {
        mouse_report: true,
        ..WheelModes::default()
    };
    assert_eq!(
        wheel_action(1, modes, (9, 4)),
        WheelAction::Report(vec![0x1b, b'[', b'M', 64 + 32, 10 + 32, 5 + 32])
    );
    assert_eq!(
        wheel_action(-1, modes, (0, 0)),
        WheelAction::Report(vec![0x1b, b'[', b'M', 65 + 32, 33, 33])
    );
}

// Audit of 3F-e, 3: the classic form cannot say a column or line past
// 223; like xterm, it says 223 there instead of saying nothing.
#[test]
fn past_223_the_classic_form_says_223() {
    let modes = WheelModes {
        mouse_report: true,
        ..WheelModes::default()
    };
    assert_eq!(
        wheel_action(1, modes, (300, 400)),
        WheelAction::Report(vec![0x1b, b'[', b'M', 64 + 32, 255, 255])
    );
    let utf8 = WheelModes {
        utf8: true,
        ..modes
    };
    let WheelAction::Report(bytes) = wheel_action(1, utf8, (300, 0)) else {
        panic!("UTF-8 coordinates reach past 223");
    };
    assert_eq!(&bytes[..4], &[0x1b, b'[', b'M', 64 + 32]);
    assert_eq!(String::from_utf8(bytes[4..].to_vec()).unwrap(), "\u{14d}!");
}

// The program asked for reports on the normal screen too: it gets them.
#[test]
fn reports_win_over_the_scrollback() {
    let modes = WheelModes {
        mouse_report: true,
        sgr: true,
        ..WheelModes::default()
    };
    assert!(matches!(
        wheel_action(1, modes, (0, 0)),
        WheelAction::Report(_)
    ));
}

// A fling of the touchpad does not flood the program.
#[test]
fn one_move_sends_a_bounded_number_of_reports() {
    let modes = WheelModes {
        mouse_report: true,
        sgr: true,
        ..WheelModes::default()
    };
    let WheelAction::Report(bytes) = wheel_action(10_000, modes, (0, 0)) else {
        panic!("a report");
    };
    let one = b"\x1b[<64;1;1M".len();
    assert!(bytes.len() / one <= 64);
}
