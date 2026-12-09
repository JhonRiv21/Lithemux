//! The modes of the terminal that input depends on.

use alacritty_terminal::term::TermMode;

use super::mouse_report::Encoding;
use super::pointer_policy::{PointerModes, Tracking};
use super::wheel::WheelModes;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SessionModes {
    pub app_cursor: bool,
    pub bracketed_paste: bool,
    pub focus_events: bool,
    /// What the wheel does depends on these (3F-c).
    pub wheel: WheelModes,
    /// And what the left button does, on these (3F-e).
    pub pointer: PointerModes,
}

pub(super) fn session_modes(mode: TermMode) -> SessionModes {
    SessionModes {
        app_cursor: mode.contains(TermMode::APP_CURSOR),
        bracketed_paste: mode.contains(TermMode::BRACKETED_PASTE),
        focus_events: mode.contains(TermMode::FOCUS_IN_OUT),
        wheel: WheelModes {
            alt_screen: mode.contains(TermMode::ALT_SCREEN),
            mouse_report: mode.intersects(TermMode::MOUSE_MODE),
            sgr: mode.contains(TermMode::SGR_MOUSE),
            utf8: mode.contains(TermMode::UTF8_MOUSE),
        },
        pointer: PointerModes {
            tracking: tracking(mode),
            alt_screen: mode.contains(TermMode::ALT_SCREEN),
            encoding: Encoding {
                sgr: mode.contains(TermMode::SGR_MOUSE),
                utf8: mode.contains(TermMode::UTF8_MOUSE),
            },
        },
    }
}

fn tracking(mode: TermMode) -> Tracking {
    if mode.contains(TermMode::MOUSE_MOTION) {
        Tracking::Motion
    } else if mode.contains(TermMode::MOUSE_DRAG) {
        Tracking::Drags
    } else if mode.contains(TermMode::MOUSE_REPORT_CLICK) {
        Tracking::Clicks
    } else {
        Tracking::Off
    }
}
