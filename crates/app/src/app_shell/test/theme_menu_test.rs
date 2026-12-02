//! PLAN §3.8: «Visualización → Tema» with the three choices, the one in use
//! checked.

use gpui::MenuItem;
use lithemux_core::modules::settings::ThemeChoice;

use crate::app_shell::theme_menu::theme_submenu;
use crate::i18n::{Language, Texts};

const CHOICES: [ThemeChoice; 3] = [ThemeChoice::System, ThemeChoice::Light, ThemeChoice::Dark];

/// The names of the entries and which one is checked.
fn theme_entries(texts: &Texts, chosen: ThemeChoice) -> (String, Vec<(String, bool)>) {
    let text = |key: &str| texts.get(&format!("menu_bar.{key}"));
    let MenuItem::Submenu(menu) = theme_submenu(&text, chosen) else {
        panic!("the theme is a submenu");
    };
    let entries = menu
        .items
        .iter()
        .map(|item| match item {
            MenuItem::Action { name, checked, .. } => (name.to_string(), *checked),
            _ => panic!("only the three choices"),
        })
        .collect();
    (menu.name.to_string(), entries)
}

#[test]
fn the_theme_menu_checks_the_choice_in_use() {
    let texts = Texts::of(Language::English);
    for (at, chosen) in CHOICES.into_iter().enumerate() {
        let (_, entries) = theme_entries(&texts, chosen);
        let checked: Vec<bool> = entries.iter().map(|(_, checked)| *checked).collect();
        let mut expected = [false; 3];
        expected[at] = true;
        assert_eq!(checked, expected, "{chosen:?}");
    }
}

#[test]
fn the_theme_menu_is_said_in_both_languages() {
    let (name, entries) = theme_entries(&Texts::of(Language::Spanish), ThemeChoice::System);
    assert_eq!(name, "Tema");
    let names: Vec<&str> = entries.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(names, ["Sistema", "Claro", "Oscuro"]);
    let (name, _) = theme_entries(&Texts::of(Language::English), ThemeChoice::System);
    assert_eq!(name, "Theme");
}
