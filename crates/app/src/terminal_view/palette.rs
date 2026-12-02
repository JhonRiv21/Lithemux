//! Terminal colors to RGB. Programs may override entries at runtime (OSC 4,
//! 10, 11); anything not overridden comes from the palette in use, which
//! `theme` owns.

use alacritty_terminal::term::color::Colors;
use alacritty_terminal::vte::ansi::{Color, NamedColor, Rgb};

use crate::theme;

const fn from_hex(color: u32) -> Rgb {
    rgb((color >> 16) as u8, (color >> 8) as u8, color as u8)
}

/// One of the 16 ANSI colors of the palette in use.
fn ansi(index: usize) -> Rgb {
    from_hex(theme::terminal_colors().ansi[index % 16])
}

pub fn foreground() -> Rgb {
    from_hex(theme::terminal_colors().foreground)
}

pub fn background() -> Rgb {
    from_hex(theme::terminal_colors().background)
}

pub fn cursor() -> Rgb {
    from_hex(theme::terminal_colors().cursor)
}

pub fn selection() -> Rgb {
    from_hex(theme::terminal_colors().selection)
}

const DIM_FACTOR: f32 = 0.66;
const CUBE_STEPS: [u8; 6] = [0, 95, 135, 175, 215, 255];

const fn rgb(r: u8, g: u8, b: u8) -> Rgb {
    Rgb { r, g, b }
}

pub fn dim(color: Rgb) -> Rgb {
    let scale = |channel: u8| (f32::from(channel) * DIM_FACTOR) as u8;
    rgb(scale(color.r), scale(color.g), scale(color.b))
}

/// The 256 indexed colors followed by the named entries alacritty keeps at
/// 256 and above (foreground, background, cursor, dim variants).
pub fn default_color(index: usize) -> Rgb {
    match index {
        0..=15 => ansi(index),
        16..=231 => {
            let cube = index - 16;
            rgb(
                CUBE_STEPS[cube / 36],
                CUBE_STEPS[(cube / 6) % 6],
                CUBE_STEPS[cube % 6],
            )
        }
        232..=255 => {
            let level = 8 + 10 * (index - 232) as u8;
            rgb(level, level, level)
        }
        index if index == NamedColor::Background as usize => background(),
        index if index == NamedColor::Cursor as usize => cursor(),
        index if index == NamedColor::DimForeground as usize => dim(foreground()),
        index if index == NamedColor::BrightForeground as usize => ansi(15),
        index
            if (NamedColor::DimBlack as usize..=NamedColor::DimWhite as usize).contains(&index) =>
        {
            dim(ansi(index - NamedColor::DimBlack as usize))
        }
        _ => foreground(),
    }
}

pub fn resolve(color: Color, overrides: &Colors) -> Rgb {
    match color {
        Color::Spec(rgb) => rgb,
        Color::Named(named) => indexed(named as usize, overrides),
        Color::Indexed(index) => indexed(usize::from(index), overrides),
    }
}

fn indexed(index: usize, overrides: &Colors) -> Rgb {
    overrides[index].unwrap_or_else(|| default_color(index))
}
