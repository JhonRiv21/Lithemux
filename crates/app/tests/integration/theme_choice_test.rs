//! PLAN §3.8, 3 and §3G: changing the theme or its colors in Settings or in
//! «View → Theme» changes the app without a restart. From the real menu:
//! what each entry stores is what `Live::set_setting` stores (as `lithemux
//! config set` does), and the app reads the settings back and takes its
//! palette from them. That is checked here against a real database, from
//! the name the user sees to the palette. What gpui repaints is checked by
//! hand (docs/fases/F3-prueba-manual.md, Bloques 3D y 3G).

use gpui::MenuItem;
use lithemux_app::app_shell::theme_menu::{stored_by, theme_submenu};
use lithemux_app::i18n::{Language, Texts};
use lithemux_app::settings_window::form::{Input, rows};
use lithemux_app::theme::scheme_of;
use lithemux_core::modules::settings::{
    Appearance, DarkColors, LightColors, Preferences, SettingKey, SqliteSettingsRepository,
    appearance_for, load_preferences, set_config,
};

use crate::hosted_world::HostedWorld;

/// What an entry of the menu is: its name in English, and what it stores.
type Entry = (String, (SettingKey, &'static str));

fn as_entries(items: &[MenuItem]) -> Vec<Entry> {
    items
        .iter()
        .filter_map(|item| match item {
            MenuItem::Action { name, action, .. } => {
                let stored = stored_by(action.as_ref()).expect("every entry stores something");
                Some((name.to_string(), stored))
            }
            _ => None,
        })
        .collect()
}

/// The modes of the menu, and then each submenu of colors.
fn menu_entries() -> (Vec<Entry>, Vec<Vec<Entry>>) {
    let texts = Texts::of(Language::English);
    let text = |key: &str| texts.get(&format!("menu_bar.{key}"));
    let MenuItem::Submenu(menu) = theme_submenu(&text, &Preferences::default()) else {
        panic!("the theme is a submenu");
    };
    let colors = menu
        .items
        .iter()
        .filter_map(|item| match item {
            MenuItem::Submenu(colors) => Some(as_entries(&colors.items)),
            _ => None,
        })
        .collect();
    (as_entries(&menu.items), colors)
}

fn settings_choices(key: SettingKey) -> Vec<(SettingKey, &'static str)> {
    let row = rows().into_iter().find(|row| row.key == key);
    match row.map(|row| row.input) {
        Some(Input::Choices(choices)) => choices.iter().map(|choice| (key, choice.value)).collect(),
        other => panic!("{key:?} is a choice in Settings: {other:?}"),
    }
}

fn stored(entries: &[Entry]) -> Vec<(SettingKey, &'static str)> {
    entries.iter().map(|(_, stored)| *stored).collect()
}

#[test]
fn settings_and_the_menu_offer_the_same_themes_and_colors() {
    let (modes, colors) = menu_entries();
    assert_eq!(settings_choices(SettingKey::Theme), stored(&modes));
    assert_eq!(settings_choices(SettingKey::DarkColors), stored(&colors[0]));
    assert_eq!(
        settings_choices(SettingKey::LightColors),
        stored(&colors[1])
    );
}

#[test]
fn each_mode_of_the_menu_paints_the_app_in_the_mode_it_names() {
    let world = HostedWorld::new();
    let db = world.db();
    let settings = SqliteSettingsRepository::new(&db);
    for (name, (key, value)) in menu_entries().0 {
        set_config(&settings, key.as_str(), value).unwrap();
        let in_use = load_preferences(&settings);

        for system_is_dark in [false, true] {
            let expected_light = match name.as_str() {
                "Light" => true,
                "Dark" => false,
                "System" => !system_is_dark,
                other => panic!("unexpected entry {other:?}"),
            };
            let appearance = appearance_for(
                in_use.theme,
                in_use.dark_colors,
                in_use.light_colors,
                system_is_dark,
            );
            assert_eq!(
                matches!(appearance, Appearance::Light(_)),
                expected_light,
                "«{name}», dark system: {system_is_dark}"
            );
        }
    }
}

/// The palette an entry of colors names, by the name the user sees, and
/// the background of its window: today's for Graphite and Paper, the
/// plan's (§3G, 2) for the rest.
fn named(name: &str) -> (Appearance, u32) {
    match name {
        "Graphite" => (Appearance::Dark(DarkColors::Graphite), 0x161618),
        "Midnight" => (Appearance::Dark(DarkColors::Midnight), 0x14162a),
        "Forest" => (Appearance::Dark(DarkColors::Forest), 0x121a17),
        "Ember" => (Appearance::Dark(DarkColors::Ember), 0x1a1514),
        "Paper" => (Appearance::Light(LightColors::Paper), 0xffffff),
        "Sand" => (Appearance::Light(LightColors::Sand), 0xfbf7ef),
        "Mist" => (Appearance::Light(LightColors::Mist), 0xf4f7fb),
        other => panic!("unexpected entry {other:?}"),
    }
}

// PLAN §3G, 1: with «system», macOS decides the mode and the app uses the
// palette chosen for it.
#[test]
fn each_entry_of_colors_paints_the_app_with_the_palette_it_names() {
    let world = HostedWorld::new();
    let db = world.db();
    let settings = SqliteSettingsRepository::new(&db);
    set_config(&settings, SettingKey::Theme.as_str(), "system").unwrap();
    for (name, (key, value)) in menu_entries().1.concat() {
        set_config(&settings, key.as_str(), value).unwrap();
        let in_use = load_preferences(&settings);
        let (expected, window) = named(&name);
        let system_is_dark = matches!(expected, Appearance::Dark(_));
        let appearance = appearance_for(
            in_use.theme,
            in_use.dark_colors,
            in_use.light_colors,
            system_is_dark,
        );
        assert_eq!(appearance, expected, "«{name}»");
        assert_eq!(scheme_of(appearance).ui.window, window, "«{name}»");
    }
}
