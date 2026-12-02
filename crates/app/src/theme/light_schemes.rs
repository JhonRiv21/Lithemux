//! The palettes of the light mode (PLAN §3G).

use super::ansi::{CLEAR_LIGHT_ANSI, LIGHT_ANSI};
use super::palette::{Palette, Scheme, TerminalColors};

/// The light palette of today, and the default.
pub const PAPER: Scheme = Scheme {
    ui: Palette {
        window: 0xffffff,
        sidebar: 0xf3f3f5,
        surface: 0xe9e9ed,
        surface_hover: 0xe0e0e6,
        surface_active: 0xd5d5dd,
        border: 0xd0d0d8,
        accent: 0x2a5fc0,
        text: 0x1c1c1f,
        text_muted: 0x4a4a54,
        text_faint: 0x585862,
        attention: 0x7a5200,
        working: 0x2e7d4f,
        danger: 0xa82a1e,
        link: 0x1f4fa8,
        badge: 0x2a5fc0,
        on_accent: 0xffffff,
        field: 0xffffff,
    },
    terminal: TerminalColors {
        foreground: 0x1c1c1f,
        background: 0xffffff,
        cursor: 0x333338,
        selection: 0xb5d0f5,
        ansi: LIGHT_ANSI,
    },
};

/// Warm. The accent is a little darker than the plan's `#b5651d`, so
/// that white text on it reads (4.5:1), and «attention» leans to olive,
/// apart from it.
pub const SAND: Scheme = Scheme {
    ui: Palette {
        window: 0xfbf7ef,
        sidebar: 0xf3ede1,
        surface: 0xebe3d4,
        surface_hover: 0xe3d9c7,
        surface_active: 0xd9cdb8,
        border: 0xd6cbb6,
        accent: 0xa65a17,
        text: 0x2a2118,
        text_muted: 0x52463a,
        text_faint: 0x5c4f42,
        attention: 0x665000,
        working: 0x2a6f46,
        danger: 0x9a2619,
        link: 0x7f420f,
        badge: 0xa65a17,
        on_accent: 0xffffff,
        field: 0xfffdf8,
    },
    terminal: TerminalColors {
        foreground: 0x2a2118,
        background: 0xfbf7ef,
        cursor: 0x3a2f24,
        selection: 0xe6c79a,
        ansi: CLEAR_LIGHT_ANSI,
    },
};

/// Cold.
pub const MIST: Scheme = Scheme {
    ui: Palette {
        window: 0xf4f7fb,
        sidebar: 0xeaeff6,
        surface: 0xe0e7f0,
        surface_hover: 0xd7dfea,
        surface_active: 0xccd6e3,
        border: 0xc9d3e0,
        accent: 0x2f6fb3,
        text: 0x1a2230,
        text_muted: 0x3e4859,
        text_faint: 0x4a5566,
        attention: 0x6e4a00,
        working: 0x27704a,
        danger: 0x9a2619,
        link: 0x1d4f94,
        badge: 0x2f6fb3,
        on_accent: 0xffffff,
        field: 0xffffff,
    },
    terminal: TerminalColors {
        foreground: 0x1a2230,
        background: 0xf4f7fb,
        cursor: 0x2a3445,
        selection: 0xb3cdee,
        ansi: CLEAR_LIGHT_ANSI,
    },
};
