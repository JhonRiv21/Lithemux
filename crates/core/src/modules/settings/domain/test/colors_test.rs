//! PLAN §3G: `theme` stays the mode; `dark_colors` and `light_colors`
//! choose the palette of each mode.

use std::collections::HashMap;

use crate::modules::settings::domain::appearance_policy::appearance_for;
use crate::modules::settings::domain::colors::{Appearance, DarkColors, LightColors};
use crate::modules::settings::domain::config_policy::{checked_value, configurable_key};
use crate::modules::settings::domain::preferences::{Preferences, ThemeChoice};
use crate::modules::settings::domain::setting_key::SettingKey;

fn from(values: &[(SettingKey, &str)]) -> Preferences {
    let stored: HashMap<&str, String> = values
        .iter()
        .map(|(key, value)| (key.as_str(), (*value).to_string()))
        .collect();
    Preferences::from_stored(|key| stored.get(key.as_str()).cloned())
}

// PLAN §3G, 2: the names of the palettes, dark and light.
#[test]
fn the_palettes_of_each_mode_are_those_of_the_plan() {
    let dark: Vec<&str> = DarkColors::ALL.iter().map(|c| c.as_str()).collect();
    let light: Vec<&str> = LightColors::ALL.iter().map(|c| c.as_str()).collect();
    assert_eq!(dark, ["graphite", "midnight", "forest", "ember"]);
    assert_eq!(light, ["paper", "sand", "mist"]);
}

// PLAN §3G, 5: «resolver modo y paleta es una política pura: los tres
// modos por los dos estados de macOS y por cada paleta».
#[test]
fn the_mode_decides_which_palette_applies() {
    for dark in DarkColors::ALL {
        for light in LightColors::ALL {
            for system_is_dark in [true, false] {
                let at = |theme| appearance_for(theme, dark, light, system_is_dark);
                assert_eq!(at(ThemeChoice::Dark), Appearance::Dark(dark));
                assert_eq!(at(ThemeChoice::Light), Appearance::Light(light));
                let system = if system_is_dark {
                    Appearance::Dark(dark)
                } else {
                    Appearance::Light(light)
                };
                assert_eq!(at(ThemeChoice::System), system);
            }
        }
    }
}

// PLAN §3G, 1: «Los valores por defecto son las paletas de hoy».
#[test]
fn with_nothing_set_the_palettes_are_those_of_today() {
    let preferences = from(&[]);
    assert_eq!(preferences.dark_colors, DarkColors::Graphite);
    assert_eq!(preferences.light_colors, LightColors::Paper);
    assert_eq!(DarkColors::default(), DarkColors::Graphite);
    assert_eq!(LightColors::default(), LightColors::Paper);
}

// PLAN §3G, 1
#[test]
fn the_palette_stored_is_the_one_the_app_uses() {
    for dark in DarkColors::ALL {
        for light in LightColors::ALL {
            let preferences = from(&[
                (SettingKey::DarkColors, dark.as_str()),
                (SettingKey::LightColors, light.as_str()),
            ]);
            assert_eq!(
                (preferences.dark_colors, preferences.light_colors),
                (dark, light)
            );
        }
    }
}

// PLAN §3G, 5: «un valor desconocido en la BD cae a la paleta por defecto
// sin error».
#[test]
fn an_unknown_palette_in_the_database_is_the_default() {
    let preferences = from(&[
        (SettingKey::DarkColors, "neon"),
        (SettingKey::LightColors, "graphite"),
    ]);
    assert_eq!(preferences.dark_colors, DarkColors::Graphite);
    assert_eq!(preferences.light_colors, LightColors::Paper);
}

// PLAN §3G, 3: «`lithemux config set dark_colors midnight`». Each mode
// takes only its own palettes.
#[test]
fn the_command_line_sets_the_palette_of_each_mode() {
    assert_eq!(
        configurable_key("dark_colors"),
        Some(SettingKey::DarkColors)
    );
    assert_eq!(
        configurable_key("light_colors"),
        Some(SettingKey::LightColors)
    );
    for dark in DarkColors::ALL {
        assert_eq!(
            checked_value(SettingKey::DarkColors, dark.as_str()),
            Ok(dark.as_str().to_string())
        );
        assert!(checked_value(SettingKey::LightColors, dark.as_str()).is_err());
    }
    for light in LightColors::ALL {
        assert_eq!(
            checked_value(SettingKey::LightColors, light.as_str()),
            Ok(light.as_str().to_string())
        );
        assert!(checked_value(SettingKey::DarkColors, light.as_str()).is_err());
    }
    assert_eq!(
        checked_value(SettingKey::DarkColors, " Midnight "),
        Ok("midnight".to_string())
    );
    for value in ["", "dark", "neon"] {
        assert!(
            checked_value(SettingKey::DarkColors, value).is_err(),
            "{value:?}"
        );
        assert!(
            checked_value(SettingKey::LightColors, value).is_err(),
            "{value:?}"
        );
    }
}

// Audit of 3G, 5: what `lithemux config` answers to a wrong palette names
// every palette of the mode, from the same list.
#[test]
fn a_wrong_palette_is_answered_with_every_palette_of_its_mode() {
    let Err(dark) = checked_value(SettingKey::DarkColors, "neon") else {
        panic!("neon is not a palette");
    };
    assert_eq!(dark, "expected `graphite`, `midnight`, `forest` or `ember`");
    let Err(light) = checked_value(SettingKey::LightColors, "neon") else {
        panic!("neon is not a palette");
    };
    for light_colors in LightColors::ALL {
        assert!(
            light.contains(&format!("`{}`", light_colors.as_str())),
            "{light}"
        );
    }
}
