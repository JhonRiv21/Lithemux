//! PLAN §3G, 1: «Los valores por defecto son las paletas de hoy, así que a
//! quien no toque nada no le cambia nada.» Every color of the dark and the
//! light palette of before §3G, as they were (the interface's `DARK` and
//! `LIGHT`, and the terminal's defaults), written out here.

use lithemux_core::modules::settings::{Appearance, DarkColors, LightColors};

use crate::theme::{Palette, Scheme, TerminalColors, scheme_of};

#[test]
fn graphite_is_the_dark_palette_of_today() {
    assert_eq!(
        *scheme_of(Appearance::Dark(DarkColors::default())),
        Scheme {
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
                ansi: [
                    0x1d1f21, 0xcc6666, 0xb5bd68, 0xf0c674, 0x81a2be, 0xb294bb, 0x8abeb7, 0xc5c8c6,
                    0x666666, 0xd54e53, 0xb9ca4a, 0xe7c547, 0x7aa6da, 0xc397d8, 0x70c0b1, 0xeaeaea,
                ],
            },
        }
    );
}

#[test]
fn paper_is_the_light_palette_of_today() {
    assert_eq!(
        *scheme_of(Appearance::Light(LightColors::default())),
        Scheme {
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
                ansi: [
                    0x1d1f21, 0xc82829, 0x5a7a00, 0x9a7600, 0x2f66c8, 0x8959a8, 0x2a8086, 0x6e706c,
                    0x666666, 0xc82829, 0x5a7a00, 0x9a7600, 0x2f66c8, 0x8959a8, 0x2a8086, 0x4d4d4c,
                ],
            },
        }
    );
}
