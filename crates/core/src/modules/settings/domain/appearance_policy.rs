//! Which palette applies (PLAN §3G): the mode chooses between the dark and
//! the light one; with «system», macOS chooses the mode.

use crate::modules::settings::domain::colors::{Appearance, DarkColors, LightColors};
use crate::modules::settings::domain::preferences::ThemeChoice;

pub fn appearance_for(
    theme: ThemeChoice,
    dark: DarkColors,
    light: LightColors,
    system_is_dark: bool,
) -> Appearance {
    let is_dark = match theme {
        ThemeChoice::Dark => true,
        ThemeChoice::Light => false,
        ThemeChoice::System => system_is_dark,
    };
    if is_dark {
        Appearance::Dark(dark)
    } else {
        Appearance::Light(light)
    }
}
