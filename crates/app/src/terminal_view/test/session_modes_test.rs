//! 3F-e: the left button follows the mouse modes the program set. Jhon's
//! mode log in Claude Code fullscreen showed 1049, 1003 and 1006.

use alacritty_terminal::event::VoidListener;
use alacritty_terminal::grid::Dimensions;
use alacritty_terminal::term::{Config, Term};
use alacritty_terminal::vte::ansi::Processor;

use crate::terminal_view::pointer_policy::Tracking;
use crate::terminal_view::session_modes::session_modes;

struct Screen;

impl Dimensions for Screen {
    fn total_lines(&self) -> usize {
        4
    }

    fn screen_lines(&self) -> usize {
        4
    }

    fn columns(&self) -> usize {
        20
    }
}

fn after(output: &str) -> Term<VoidListener> {
    let mut term = Term::new(Config::default(), &Screen, VoidListener);
    let mut parser: Processor = Processor::new();
    parser.advance(&mut term, output.as_bytes());
    term
}

#[test]
fn claude_code_fullscreen_asks_for_every_move_in_sgr_on_the_alternate_screen() {
    let term = after("\x1b[?1049h\x1b[?1003h\x1b[?1006h");
    let pointer = session_modes(*term.mode()).pointer;
    assert_eq!(pointer.tracking, Tracking::Motion);
    assert!(pointer.alt_screen);
    assert!(pointer.encoding.sgr);
}

#[test]
fn each_mouse_mode_is_its_own_tracking() {
    for (mode, tracking) in [
        ("", Tracking::Off),
        ("\x1b[?1000h", Tracking::Clicks),
        ("\x1b[?1002h", Tracking::Drags),
        ("\x1b[?1003h", Tracking::Motion),
        ("\x1b[?1003h\x1b[?1003l", Tracking::Off),
    ] {
        let term = after(mode);
        assert_eq!(
            session_modes(*term.mode()).pointer.tracking,
            tracking,
            "{mode:?}"
        );
    }
}

#[test]
fn utf8_coordinates_are_the_classic_form_with_1005() {
    let term = after("\x1b[?1000h\x1b[?1005h");
    let encoding = session_modes(*term.mode()).pointer.encoding;
    assert!(encoding.utf8 && !encoding.sgr);
}
