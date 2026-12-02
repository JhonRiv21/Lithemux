//! PLAN §3G, 2: «Cada paleta trae […] los colores por defecto de la
//! terminal: fondo, texto, cursor y selección. Los 16 ANSI pueden quedarse
//! compartidos por modo, ajustados si no se leen bien sobre el nuevo
//! fondo.»

use lithemux_core::modules::settings::{Appearance, LightColors};

use super::color_math::contrast;
use crate::theme::{every_appearance, scheme_of};

/// Red, green, yellow, blue, magenta, cyan, and their bright versions.
/// Black and white are left out: on a dark background black is meant to
/// fade, and so is white on a light one.
const COLORED: [usize; 12] = [1, 2, 3, 4, 5, 6, 9, 10, 11, 12, 13, 14];

// What a program writes without colors, the cursor and what is selected
// can be read, and a selection can be seen.
#[test]
fn the_text_of_the_terminal_can_be_read_in_every_palette() {
    for appearance in every_appearance() {
        let terminal = scheme_of(appearance).terminal;
        let on_background = contrast(terminal.foreground, terminal.background);
        assert!(on_background >= 7.0, "{appearance:?}: {on_background:.1}");
        let on_selection = contrast(terminal.foreground, terminal.selection);
        assert!(on_selection >= 4.5, "{appearance:?}: {on_selection:.1}");
        let cursor = contrast(terminal.cursor, terminal.background);
        assert!(cursor >= 4.5, "{appearance:?}: cursor {cursor:.1}");
        // Paper's, today, is 1.58.
        let selection = contrast(terminal.selection, terminal.background);
        assert!(selection >= 1.5, "{appearance:?}: selection {selection:.2}");
    }
}

// Each palette has its 16 ANSI colors, and the colored ones can be told on
// its background: 3:1, what WCAG asks of what must be told apart.
#[test]
fn each_palette_has_its_ansi_colors_readable() {
    for appearance in every_appearance() {
        let terminal = scheme_of(appearance).terminal;
        for index in COLORED {
            let ratio = contrast(terminal.ansi[index], terminal.background);
            assert!(ratio >= 3.0, "{appearance:?}: ansi {index} is {ratio:.1}");
        }
    }
}

// Audit of 3G, 7: the new light palettes reach 4.5:1 with every colored
// ANSI entry. Paper keeps today's colors, whose yellow is at 4.2.
#[test]
fn the_new_light_palettes_reach_aa_with_their_ansi_colors() {
    let new = LightColors::ALL
        .into_iter()
        .filter(|light| *light != LightColors::default());
    for light in new {
        let terminal = scheme_of(Appearance::Light(light)).terminal;
        for index in COLORED {
            let ratio = contrast(terminal.ansi[index], terminal.background);
            assert!(ratio >= 4.5, "{light:?}: ansi {index} is {ratio:.1}");
        }
    }
}
