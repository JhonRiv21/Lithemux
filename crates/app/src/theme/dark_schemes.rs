//! The palettes of the dark mode (PLAN §3G).

use super::ansi::DARK_ANSI;
use super::palette::{Palette, Scheme, TerminalColors};

/// The dark palette of today, and the default.
pub const GRAPHITE: Scheme = Scheme {
    ui: Palette {
        window: 0x161618,
        sidebar: 0x1c1c1f,
        surface: 0x232327,
        surface_hover: 0x2b2b30,
        surface_active: 0x33333a,
        border: 0x2a2a2e,
        accent: 0x3f6fd0,
        text: 0xe6e6ea,
        text_muted: 0xb4b4bc,
        text_faint: 0x9c9cab,
        attention: 0xe5a50a,
        working: 0x57a773,
        danger: 0xf07a75,
        link: 0x8fb4f5,
        badge: 0x3d6fd6,
        on_accent: 0xffffff,
        field: 0x101012,
    },
    terminal: TerminalColors {
        foreground: 0xd8d8d8,
        background: 0x161618,
        cursor: 0xe6e6e6,
        selection: 0x2f4f7a,
        ansi: DARK_ANSI,
    },
};

/// Indigo, as the icon.
pub const MIDNIGHT: Scheme = Scheme {
    ui: Palette {
        window: 0x14162a,
        sidebar: 0x191c33,
        surface: 0x20233d,
        surface_hover: 0x272a47,
        surface_active: 0x2f3352,
        border: 0x2a2e4a,
        accent: 0x7aa2ff,
        text: 0xe6e8f5,
        text_muted: 0xb6bad6,
        text_faint: 0x9fa5cc,
        attention: 0xe5a50a,
        working: 0x5fb07c,
        danger: 0xf28a85,
        link: 0x9dbcff,
        badge: 0x7aa2ff,
        on_accent: 0x101223,
        field: 0x0f1122,
    },
    terminal: TerminalColors {
        foreground: 0xd8dbee,
        background: 0x14162a,
        cursor: 0xe6e8f5,
        selection: 0x2e3a6e,
        ansi: DARK_ANSI,
    },
};

/// Blue green. «working» is a yellow green, apart from the accent.
pub const FOREST: Scheme = Scheme {
    ui: Palette {
        window: 0x121a17,
        sidebar: 0x17211d,
        surface: 0x1d2824,
        surface_hover: 0x24302b,
        surface_active: 0x2b3933,
        border: 0x26332d,
        accent: 0x4fb38a,
        text: 0xe3ece8,
        text_muted: 0xb2c4bc,
        text_faint: 0x9bb0a7,
        attention: 0xe5a50a,
        working: 0x9ccc65,
        danger: 0xf28a85,
        link: 0x86cfe0,
        badge: 0x4fb38a,
        on_accent: 0x0b1210,
        field: 0x0d1411,
    },
    terminal: TerminalColors {
        foreground: 0xd4e0da,
        background: 0x121a17,
        cursor: 0xe3ece8,
        selection: 0x24483a,
        ansi: DARK_ANSI,
    },
};

/// Warm. «danger» leans to pink, apart from the orange accent.
pub const EMBER: Scheme = Scheme {
    ui: Palette {
        window: 0x1a1514,
        sidebar: 0x211b19,
        surface: 0x29211f,
        surface_hover: 0x312826,
        surface_active: 0x3a2f2c,
        border: 0x332a27,
        accent: 0xe0875a,
        text: 0xede6e3,
        text_muted: 0xc6b8b2,
        text_faint: 0xb09f98,
        attention: 0xe5b04a,
        working: 0x6cb37f,
        danger: 0xff6b7a,
        link: 0xf0b48f,
        badge: 0xe0875a,
        on_accent: 0x1a1110,
        field: 0x140f0e,
    },
    terminal: TerminalColors {
        foreground: 0xe4dad6,
        background: 0x1a1514,
        cursor: 0xede6e3,
        selection: 0x55332a,
        ansi: DARK_ANSI,
    },
};
