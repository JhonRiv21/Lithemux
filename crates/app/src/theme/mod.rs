//! Every color of the app, the interface and the terminals: a palette per
//! mode, chosen in the settings (PLAN §3G), and which one is in use. The
//! whole app has one at a time.

mod ansi;
mod dark_schemes;
mod light_schemes;
mod palette;

#[cfg(test)]
mod test;

use std::sync::atomic::{AtomicU8, Ordering};

use lithemux_core::modules::settings::{Appearance, DarkColors, LightColors};

pub use palette::{Palette, Pressed, Scheme, TerminalColors};

/// The appearance in use, as its place in `every_appearance`.
static IN_USE: AtomicU8 = AtomicU8::new(0);

pub fn scheme_of(appearance: Appearance) -> &'static Scheme {
    match appearance {
        Appearance::Dark(DarkColors::Graphite) => &dark_schemes::GRAPHITE,
        Appearance::Dark(DarkColors::Midnight) => &dark_schemes::MIDNIGHT,
        Appearance::Dark(DarkColors::Forest) => &dark_schemes::FOREST,
        Appearance::Dark(DarkColors::Ember) => &dark_schemes::EMBER,
        Appearance::Light(LightColors::Paper) => &light_schemes::PAPER,
        Appearance::Light(LightColors::Sand) => &light_schemes::SAND,
        Appearance::Light(LightColors::Mist) => &light_schemes::MIST,
    }
}

/// Every palette of both modes, as the settings list them.
pub fn every_appearance() -> impl Iterator<Item = Appearance> {
    DarkColors::ALL
        .into_iter()
        .map(Appearance::Dark)
        .chain(LightColors::ALL.into_iter().map(Appearance::Light))
}

/// Puts `appearance` in use. Returns whether it changed.
pub fn use_appearance(appearance: Appearance) -> bool {
    let place = every_appearance()
        .position(|each| each == appearance)
        .and_then(|place| u8::try_from(place).ok())
        .unwrap_or(0);
    IN_USE.swap(place, Ordering::AcqRel) != place
}

pub fn appearance() -> Appearance {
    let place = usize::from(IN_USE.load(Ordering::Acquire));
    every_appearance()
        .nth(place)
        .unwrap_or(Appearance::Dark(DarkColors::default()))
}

/// The palette of the interface in use.
pub fn colors() -> &'static Palette {
    &scheme_of(appearance()).ui
}

/// The colors of the terminals in use.
pub fn terminal_colors() -> &'static TerminalColors {
    &scheme_of(appearance()).terminal
}
