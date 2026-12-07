//! What the wheel and the touchpad do in a terminal (3F-c), without gpui.
//! They never become keys: arrows from the wheel walked Claude Code's
//! prompt history (H-014). A program that asked for mouse reports gets the
//! wheel as one, as xterm and Ghostty send it; otherwise the wheel moves
//! the scrollback, and on the alternate screen it does nothing.

/// The modes of the terminal the wheel depends on.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct WheelModes {
    pub alt_screen: bool,
    /// The program asked for mouse reports: 1000, 1002 or 1003.
    pub mouse_report: bool,
    /// Reports in SGR form (1006).
    pub sgr: bool,
    /// Coordinates as UTF-8 characters (1005), in the classic form.
    pub utf8: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WheelAction {
    /// Positive moves towards older output.
    Scrollback(i32),
    /// Bytes for the program.
    Report(Vec<u8>),
    Nothing,
}

/// Wheel up and down, as xterm numbers them in a mouse report.
const WHEEL_UP: u32 = 64;
const WHEEL_DOWN: u32 = 65;
/// The classic form adds 32 to every number and cannot go past one byte.
const CLASSIC_OFFSET: u32 = 32;
const CLASSIC_LIMIT: u32 = 255;
/// One move of the wheel never sends more than this many reports.
const MOST_REPORTS: u32 = 64;

/// `lines` is positive towards older output (the wheel turned up); `cell`
/// is where the pointer is, from 0, as column and line.
pub fn wheel_action(lines: i32, modes: WheelModes, cell: (usize, usize)) -> WheelAction {
    if lines == 0 {
        return WheelAction::Nothing;
    }
    if modes.mouse_report {
        let button = if lines > 0 { WHEEL_UP } else { WHEEL_DOWN };
        let Some(report) = mouse_report(button, modes, cell) else {
            return WheelAction::Nothing;
        };
        let times = lines.unsigned_abs().min(MOST_REPORTS) as usize;
        return WheelAction::Report(report.repeat(times));
    }
    if modes.alt_screen {
        return WheelAction::Nothing;
    }
    WheelAction::Scrollback(lines)
}

/// A press of `button` at `cell`. `None` where the classic form cannot say
/// the place.
fn mouse_report(button: u32, modes: WheelModes, (column, line): (usize, usize)) -> Option<Vec<u8>> {
    let x = u32::try_from(column).ok()?.checked_add(1)?;
    let y = u32::try_from(line).ok()?.checked_add(1)?;
    if modes.sgr {
        return Some(format!("\x1b[<{button};{x};{y}M").into_bytes());
    }
    let mut report = b"\x1b[M".to_vec();
    for value in [button, x, y] {
        let value = value.checked_add(CLASSIC_OFFSET)?;
        if modes.utf8 {
            let mut buffer = [0; 4];
            report.extend_from_slice(char::from_u32(value)?.encode_utf8(&mut buffer).as_bytes());
        } else if value <= CLASSIC_LIMIT {
            report.push(u8::try_from(value).ok()?);
        } else {
            return None;
        }
    }
    Some(report)
}
