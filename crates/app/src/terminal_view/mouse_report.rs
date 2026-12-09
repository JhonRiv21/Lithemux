//! Mouse reports as xterm sends them, for the wheel (3F-c) and the left
//! button (3F-e). Without gpui.

/// How the program asked for the reports.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Encoding {
    /// SGR form (1006).
    pub sgr: bool,
    /// Coordinates as UTF-8 characters (1005), in the classic form.
    pub utf8: bool,
}

/// The classic form adds 32 to every number and cannot go past one byte:
/// like xterm, it says 223 for any place past it.
const CLASSIC_OFFSET: u32 = 32;
const CLASSIC_LIMIT: u32 = 255;
const CLASSIC_FARTHEST: u32 = CLASSIC_LIMIT - CLASSIC_OFFSET;
/// A release in the classic form names no button.
const CLASSIC_RELEASE: u32 = 3;

/// A press, or a move, of `button` at `cell`, as column and line from 0.
/// `None` only if the place cannot be a number at all.
pub fn press_report(button: u32, encoding: Encoding, cell: (usize, usize)) -> Option<Vec<u8>> {
    report(button, true, encoding, cell)
}

/// The release of `button` at `cell`.
pub fn release_report(button: u32, encoding: Encoding, cell: (usize, usize)) -> Option<Vec<u8>> {
    if encoding.sgr {
        report(button, false, encoding, cell)
    } else {
        report(CLASSIC_RELEASE, true, encoding, cell)
    }
}

fn report(
    button: u32,
    pressed: bool,
    encoding: Encoding,
    (column, line): (usize, usize),
) -> Option<Vec<u8>> {
    let x = u32::try_from(column).ok()?.checked_add(1)?;
    let y = u32::try_from(line).ok()?.checked_add(1)?;
    if encoding.sgr {
        let end = if pressed { 'M' } else { 'm' };
        return Some(format!("\x1b[<{button};{x};{y}{end}").into_bytes());
    }
    let (x, y) = if encoding.utf8 {
        (x, y)
    } else {
        (x.min(CLASSIC_FARTHEST), y.min(CLASSIC_FARTHEST))
    };
    let mut report = b"\x1b[M".to_vec();
    for value in [button, x, y] {
        let value = value.checked_add(CLASSIC_OFFSET)?;
        if encoding.utf8 {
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
