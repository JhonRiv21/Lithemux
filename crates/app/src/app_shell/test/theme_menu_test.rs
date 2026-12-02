//! PLAN §3.8: «Visualización → Tema» with the three choices, the one in use
//! checked. PLAN §3G, 3: «los tres modos, una línea separadora y los
//! submenús "Colores oscuros" y "Colores claros", cada opción marcada como
//! ya se hace con el modo».

use gpui::MenuItem;
use lithemux_core::modules::settings::{
    DarkColors, LightColors, Preferences, SettingKey, ThemeChoice,
};

use crate::app_shell::theme_menu::{stored_by, theme_submenu};
use crate::i18n::{Language, Texts};

const CHOICES: [ThemeChoice; 3] = [ThemeChoice::System, ThemeChoice::Light, ThemeChoice::Dark];

/// One entry as the user sees it: its name and whether it is checked.
type Entry = (String, bool);

/// What the theme menu shows: its name, the modes, whether a separator
/// follows them, and each submenu of colors with its name and entries.
struct Shown {
    name: String,
    modes: Vec<Entry>,
    separated: bool,
    submenus: Vec<(String, Vec<Entry>)>,
}

fn entries(items: &[MenuItem]) -> Vec<Entry> {
    items
        .iter()
        .filter_map(|item| match item {
            MenuItem::Action { name, checked, .. } => Some((name.to_string(), *checked)),
            _ => None,
        })
        .collect()
}

fn shown(texts: &Texts, preferences: &Preferences) -> Shown {
    let text = |key: &str| texts.get(&format!("menu_bar.{key}"));
    let MenuItem::Submenu(menu) = theme_submenu(&text, preferences) else {
        panic!("the theme is a submenu");
    };
    let submenus = menu
        .items
        .iter()
        .filter_map(|item| match item {
            MenuItem::Submenu(sub) => Some((sub.name.to_string(), entries(&sub.items))),
            _ => None,
        })
        .collect();
    Shown {
        name: menu.name.to_string(),
        modes: entries(&menu.items[..3]),
        separated: matches!(menu.items.get(3), Some(MenuItem::Separator)),
        submenus,
    }
}

fn with_theme(theme: ThemeChoice) -> Preferences {
    Preferences {
        theme,
        ..Preferences::default()
    }
}

fn checked(entries: &[Entry]) -> Vec<bool> {
    entries.iter().map(|(_, checked)| *checked).collect()
}

#[test]
fn the_theme_menu_checks_the_choice_in_use() {
    let texts = Texts::of(Language::English);
    for (at, chosen) in CHOICES.into_iter().enumerate() {
        let mut expected = [false; 3];
        expected[at] = true;
        assert_eq!(
            checked(&shown(&texts, &with_theme(chosen)).modes),
            expected,
            "{chosen:?}"
        );
    }
}

#[test]
fn the_theme_menu_is_said_in_both_languages() {
    let spanish = shown(&Texts::of(Language::Spanish), &Preferences::default());
    assert_eq!(spanish.name, "Tema");
    let names: Vec<&str> = spanish
        .modes
        .iter()
        .map(|(name, _)| name.as_str())
        .collect();
    assert_eq!(names, ["Sistema", "Claro", "Oscuro"]);
    let english = shown(&Texts::of(Language::English), &Preferences::default());
    assert_eq!(english.name, "Theme");
}

// PLAN §3G, 3: the modes, a separator, then the two submenus of colors,
// with every palette of each mode.
#[test]
fn the_colors_of_each_mode_follow_the_modes() {
    let english = shown(&Texts::of(Language::English), &Preferences::default());
    assert!(english.separated);
    let names: Vec<(&str, Vec<&str>)> = english
        .submenus
        .iter()
        .map(|(name, entries)| {
            let entries = entries.iter().map(|(name, _)| name.as_str()).collect();
            (name.as_str(), entries)
        })
        .collect();
    assert_eq!(
        names,
        [
            (
                "Dark colors",
                vec!["Graphite", "Midnight", "Forest", "Ember"]
            ),
            ("Light colors", vec!["Paper", "Sand", "Mist"]),
        ]
    );
    let spanish = shown(&Texts::of(Language::Spanish), &Preferences::default());
    let titles: Vec<&str> = spanish
        .submenus
        .iter()
        .map(|(name, _)| name.as_str())
        .collect();
    assert_eq!(titles, ["Colores oscuros", "Colores claros"]);
    let (english_names, spanish_names) = (&english.submenus, &spanish.submenus);
    for (english, spanish) in english_names.iter().zip(spanish_names) {
        for ((english, _), (spanish, _)) in english.1.iter().zip(&spanish.1) {
            assert_ne!(english, spanish, "{english} has no Spanish name");
        }
    }
}

// PLAN §3G, 5: «el menú marca la paleta guardada», in each mode.
#[test]
fn the_menu_checks_the_palette_stored_for_each_mode() {
    let texts = Texts::of(Language::English);
    for (at, dark) in DarkColors::ALL.into_iter().enumerate() {
        for (light_at, light) in LightColors::ALL.into_iter().enumerate() {
            let preferences = Preferences {
                dark_colors: dark,
                light_colors: light,
                ..Preferences::default()
            };
            let menu = shown(&texts, &preferences);
            let mut dark_expected = vec![false; DarkColors::ALL.len()];
            dark_expected[at] = true;
            let mut light_expected = vec![false; LightColors::ALL.len()];
            light_expected[light_at] = true;
            assert_eq!(checked(&menu.submenus[0].1), dark_expected, "{dark:?}");
            assert_eq!(checked(&menu.submenus[1].1), light_expected, "{light:?}");
        }
    }
}

// PLAN §3G, 3: an entry of colors stores what `lithemux config set
// dark_colors midnight` would.
#[test]
fn each_entry_of_colors_stores_its_palette_for_its_mode() {
    let texts = Texts::of(Language::English);
    let text = |key: &str| texts.get(&format!("menu_bar.{key}"));
    let MenuItem::Submenu(menu) = theme_submenu(&text, &Preferences::default()) else {
        panic!("the theme is a submenu");
    };
    let mut stored = Vec::new();
    for item in &menu.items {
        if let MenuItem::Submenu(colors) = item {
            for entry in &colors.items {
                if let MenuItem::Action { action, .. } = entry {
                    stored.push(stored_by(action.as_ref()));
                }
            }
        }
    }
    let expected: Vec<_> = DarkColors::ALL
        .iter()
        .map(|dark| Some((SettingKey::DarkColors, dark.as_str())))
        .chain(
            LightColors::ALL
                .iter()
                .map(|light| Some((SettingKey::LightColors, light.as_str()))),
        )
        .collect();
    assert_eq!(stored, expected);
}
