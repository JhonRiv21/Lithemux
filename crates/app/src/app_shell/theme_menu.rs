//! «View → Theme» (PLAN §3.8): the same three choices as Settings, the one
//! in use checked, and then the colors of each mode (PLAN §3G). Choosing
//! one stores it like Settings does, so the app, Settings and `lithemux
//! config` say the same.

use gpui::{Action, App, Entity, Menu, MenuItem, actions};
use lithemux_core::modules::settings::{Preferences, SettingKey, ThemeChoice};

use super::colors_menu::{UseColors, colors_chosen_by, colors_submenus, stored_for};
use super::live::Live;

actions!(lithemux, [UseSystemTheme, UseLightTheme, UseDarkTheme]);

/// The theme each action of the menu chooses: the one place that says it,
/// for the menu's marks and for what is stored.
pub fn chosen_by(action: &dyn Action) -> Option<ThemeChoice> {
    let action = action.as_any();
    if action.is::<UseSystemTheme>() {
        Some(ThemeChoice::System)
    } else if action.is::<UseLightTheme>() {
        Some(ThemeChoice::Light)
    } else if action.is::<UseDarkTheme>() {
        Some(ThemeChoice::Dark)
    } else {
        None
    }
}

fn entry(label: String, action: Box<dyn Action>, chosen: ThemeChoice) -> MenuItem {
    let checked = chosen_by(action.as_ref()) == Some(chosen);
    MenuItem::Action {
        name: label.into(),
        action,
        os_action: None,
        checked,
        disabled: false,
    }
}

pub fn theme_submenu(text: &dyn Fn(&str) -> String, preferences: &Preferences) -> MenuItem {
    let chosen = preferences.theme;
    MenuItem::submenu(
        Menu::new(text("theme")).items(
            vec![
                entry(text("theme_system"), Box::new(UseSystemTheme), chosen),
                entry(text("theme_light"), Box::new(UseLightTheme), chosen),
                entry(text("theme_dark"), Box::new(UseDarkTheme), chosen),
                MenuItem::separator(),
            ]
            .into_iter()
            .chain(colors_submenus(text, preferences)),
        ),
    )
}

/// What an entry of the menu stores, as Settings stores it.
pub fn stored_by(action: &dyn Action) -> Option<(SettingKey, &'static str)> {
    chosen_by(action)
        .map(|theme| (SettingKey::Theme, theme.as_str()))
        .or_else(|| colors_chosen_by(action).map(stored_for))
}

fn on_choice<A: Action>(live: &Entity<Live>, cx: &mut App) {
    let live = live.clone();
    cx.on_action(move |action: &A, cx| {
        if let Some((key, value)) = stored_by(action) {
            live.update(cx, |live, cx| {
                live.set_setting(key, value, cx);
            });
        }
    });
}

pub fn handle_theme_actions(live: &Entity<Live>, cx: &mut App) {
    on_choice::<UseSystemTheme>(live, cx);
    on_choice::<UseLightTheme>(live, cx);
    on_choice::<UseDarkTheme>(live, cx);
    on_choice::<UseColors>(live, cx);
}
