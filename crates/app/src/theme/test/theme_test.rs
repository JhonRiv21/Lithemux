//! PLAN §2.6 and §3G: every palette of each mode can be read. The tests walk
//! `every_appearance`, the list the app itself uses, so a new palette
//! cannot skip them.

use lithemux_core::modules::settings::{Appearance, DarkColors, LightColors};

use super::color_math::{contrast, delta_e, delta_e_2000, luminance};
use crate::theme::{Palette, every_appearance, scheme_of};

/// Every background a text can be drawn on.
fn backgrounds(palette: &Palette) -> [(&'static str, u32); 5] {
    [
        ("window", palette.window),
        ("sidebar", palette.sidebar),
        ("surface", palette.surface),
        ("surface_hover", palette.surface_hover),
        ("surface_active", palette.surface_active),
    ]
}

// PLAN §3G, 5: «el contraste de `text` y de `text_faint` contra `window`,
// `sidebar` y `surface` llega como mínimo a 4,5:1 en todas las paletas».
// Since §2.6 the same holds for every color used for text, on every
// background it is drawn on (audit of block 4, 10). WCAG AA is 4.5:1.
#[test]
fn text_can_be_read_on_its_backgrounds_in_every_palette() {
    for appearance in every_appearance() {
        let palette = &scheme_of(appearance).ui;
        let texts = [
            ("text", palette.text),
            ("text_muted", palette.text_muted),
            ("text_faint", palette.text_faint),
            ("attention", palette.attention),
            ("link", palette.link),
            ("danger", palette.danger),
        ];
        for (text, color) in texts {
            for (background, behind) in backgrounds(palette) {
                let ratio = contrast(color, behind);
                assert!(
                    ratio >= 4.5,
                    "{appearance:?}: {text} on {background} is {ratio:.1}"
                );
            }
        }
        assert!(
            contrast(palette.text, palette.window) >= 7.0,
            "{appearance:?}"
        );
    }
}

// What is written on the accent color: the option in use in Settings, a
// menu entry or a button under the pointer, the unread badge.
#[test]
fn text_on_the_accent_colors_can_be_read_in_every_palette() {
    for appearance in every_appearance() {
        let palette = &scheme_of(appearance).ui;
        for (background, behind) in [("accent", palette.accent), ("badge", palette.badge)] {
            let ratio = contrast(palette.on_accent, behind);
            assert!(
                ratio >= 4.5,
                "{appearance:?}: on_accent on {background} is {ratio:.1}"
            );
        }
    }
}

// 3F-b: while it listens, the dictation button looks pressed, not only
// lit as under the pointer, and its icon reads at 4.5:1 (H-012) in every
// palette.
#[test]
fn a_pressed_button_can_be_read_and_told_from_one_under_the_pointer() {
    for appearance in every_appearance() {
        let palette = &scheme_of(appearance).ui;
        let pressed = palette.pressed();
        let ratio = contrast(pressed.icon, pressed.background);
        assert!(ratio >= 4.5, "{appearance:?}: pressed icon is {ratio:.1}");
        assert_ne!(pressed.background, palette.surface_active, "{appearance:?}");
        assert_ne!(pressed.background, palette.sidebar, "{appearance:?}");
        assert_ne!(pressed.edge, pressed.background, "{appearance:?}");
    }
}

// Audit of 3G, 2: the dots of the cards say working, waiting for an
// answer, idle and failed with these four colors; each one must be told
// from the others at a glance. 15 in CIEDE2000 is a clear difference.
#[test]
fn the_colors_of_the_states_can_be_told_apart_in_every_palette() {
    for appearance in every_appearance() {
        let palette = &scheme_of(appearance).ui;
        let states = [
            ("attention", palette.attention),
            ("working", palette.working),
            ("accent", palette.accent),
            ("danger", palette.danger),
        ];
        for (at, (one, a)) in states.iter().enumerate() {
            for (other, b) in &states[at + 1..] {
                let difference = delta_e(*a, *b);
                assert!(
                    difference >= 15.0,
                    "{appearance:?}: {one} and {other} differ by {difference:.1}"
                );
            }
        }
    }
}

// The measure above is the published one: the reference pairs of Sharma,
// Wu and Dalal (2005), from CIELAB, to four decimals.
#[test]
fn the_color_difference_is_ciede2000() {
    for (a, b, expected) in [
        ([50.0, 2.6772, -79.7751], [50.0, 0.0, -82.7485], 2.0425),
        ([50.0, 0.0, 0.0], [50.0, -1.0, 2.0], 2.3669),
        ([50.0, 2.5, 0.0], [73.0, 25.0, -18.0], 27.1492),
        ([50.0, 2.5, 0.0], [50.0, 3.2592, 0.3350], 1.0000),
        (
            [60.2574, -34.0099, 36.2677],
            [60.4626, -34.1751, 39.4387],
            1.2644,
        ),
        (
            [2.0776, 0.0795, -1.1350],
            [0.9033, -0.0636, -0.5514],
            0.9082,
        ),
    ] {
        let found = delta_e_2000(a, b);
        assert!((found - expected).abs() < 1e-4, "{a:?} {b:?}: {found}");
    }
}

// PLAN §3G, 2: a dark palette is dark and a light one is light, and each
// one is its own.
#[test]
fn each_palette_is_of_its_mode_and_its_own() {
    let schemes: Vec<_> = every_appearance()
        .map(|appearance| (appearance, scheme_of(appearance)))
        .collect();
    for (appearance, scheme) in &schemes {
        let is_dark = luminance(scheme.ui.window) < 0.1;
        assert_eq!(
            is_dark,
            matches!(appearance, Appearance::Dark(_)),
            "{appearance:?}"
        );
        let others = schemes.iter().filter(|(_, other)| other.ui == scheme.ui);
        assert_eq!(others.count(), 1, "{appearance:?}");
    }
}

// PLAN §3G, 2: the plan's backgrounds and accents, near enough. The accent
// may darken or lighten a little so that what is written on it reads.
#[test]
fn the_new_palettes_have_the_colors_of_the_plan() {
    let near = |a: u32, b: u32| {
        (0..3).all(|at| {
            let (x, y) = ((a >> (at * 8)) & 0xff, (b >> (at * 8)) & 0xff);
            x.abs_diff(y) <= 0x14
        })
    };
    for (appearance, window, accent) in [
        (Appearance::Dark(DarkColors::Midnight), 0x14162a, 0x7aa2ff),
        (Appearance::Dark(DarkColors::Forest), 0x121a17, 0x4fb38a),
        (Appearance::Dark(DarkColors::Ember), 0x1a1514, 0xe0875a),
        (Appearance::Light(LightColors::Sand), 0xfbf7ef, 0xb5651d),
        (Appearance::Light(LightColors::Mist), 0xf4f7fb, 0x2f6fb3),
    ] {
        let palette = &scheme_of(appearance).ui;
        assert!(near(palette.window, window), "{appearance:?} window");
        assert!(near(palette.accent, accent), "{appearance:?} accent");
    }
}

// Every palette the settings know is one the app can put in use.
#[test]
fn every_palette_of_the_settings_is_listed() {
    let listed: Vec<Appearance> = every_appearance().collect();
    assert_eq!(listed.len(), DarkColors::ALL.len() + LightColors::ALL.len());
    for dark in DarkColors::ALL {
        assert!(listed.contains(&Appearance::Dark(dark)), "{dark:?}");
    }
    for light in LightColors::ALL {
        assert!(listed.contains(&Appearance::Light(light)), "{light:?}");
    }
}
