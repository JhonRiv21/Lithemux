//! PLAN §3.8, 3: changing the theme in Settings or in «View → Theme»
//! changes the app without a restart. From the real menu: what each entry
//! stores is what `Live::set_setting` stores (as `lithemux config set
//! theme` does), and the app reads the settings back and takes its palette
//! from them. That is checked here against a real database, from the name
//! the user sees to the palette. What gpui repaints is checked by hand
//! (docs/fases/F3-prueba-manual.md, Bloque 3D).

use gpui::MenuItem;
use lithemux_app::app_shell::theme_menu::{stored_by, theme_submenu};
use lithemux_app::i18n::{Language, Texts};
use lithemux_app::settings_window::form::{Input, rows};
use lithemux_app::theme::is_light_for;
use lithemux_core::modules::settings::{
    SettingKey, SqliteSettingsRepository, ThemeChoice, load_preferences, set_config,
};

use crate::hosted_world::HostedWorld;

/// The entries of the menu as the user sees them, in English, with what
/// each one stores.
fn menu_entries() -> Vec<(String, &'static str)> {
    let texts = Texts::of(Language::English);
    let text = |key: &str| texts.get(&format!("menu_bar.{key}"));
    let MenuItem::Submenu(menu) = theme_submenu(&text, ThemeChoice::System) else {
        panic!("the theme is a submenu");
    };
    menu.items
        .iter()
        .map(|item| match item {
            MenuItem::Action { name, action, .. } => {
                let stored = stored_by(action.as_ref());
                (name.to_string(), stored.unwrap_or("nothing"))
            }
            _ => panic!("only the three choices"),
        })
        .collect()
}

fn settings_choices() -> Vec<&'static str> {
    let row = rows().into_iter().find(|row| row.key == SettingKey::Theme);
    match row.map(|row| row.input) {
        Some(Input::Choices(choices)) => choices.iter().map(|choice| choice.value).collect(),
        other => panic!("the theme is a choice in Settings: {other:?}"),
    }
}

#[test]
fn settings_and_the_menu_offer_the_same_three_themes() {
    let in_the_menu: Vec<&str> = menu_entries().iter().map(|(_, stored)| *stored).collect();
    assert_eq!(settings_choices(), in_the_menu);
}

#[test]
fn each_entry_of_the_menu_paints_the_app_with_the_theme_it_names() {
    let world = HostedWorld::new();
    let db = world.db();
    let settings = SqliteSettingsRepository::new(&db);
    for (name, stored) in menu_entries() {
        set_config(&settings, SettingKey::Theme.as_str(), stored).unwrap();

        let in_use = load_preferences(&settings).theme;

        for system_is_dark in [false, true] {
            let expected_light = match name.as_str() {
                "Light" => true,
                "Dark" => false,
                "System" => !system_is_dark,
                other => panic!("unexpected entry {other:?}"),
            };
            assert_eq!(
                is_light_for(in_use, system_is_dark),
                expected_light,
                "«{name}», dark system: {system_is_dark}"
            );
        }
    }
}
