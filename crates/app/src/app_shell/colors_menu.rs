//! «View → Theme → Dark colors / Light colors» (PLAN §3G): the palettes of
//! each mode, the one stored checked. Choosing one stores it like Settings
//! and `lithemux config set dark_colors midnight` do.

use gpui::{Action, Menu, MenuItem};
use lithemux_core::modules::settings::{Appearance, Preferences, SettingKey};

use crate::theme::every_appearance;

/// The one action of every entry of colors, with the palette it chooses:
/// a new palette gets its entry and its handler with no list to update.
#[derive(Clone, PartialEq, Debug, Action)]
#[action(namespace = lithemux, no_json)]
pub struct UseColors(pub Appearance);

/// The palette an action of the menu chooses.
pub fn colors_chosen_by(action: &dyn Action) -> Option<Appearance> {
    action
        .as_any()
        .downcast_ref::<UseColors>()
        .map(|UseColors(palette)| *palette)
}

/// What choosing a palette stores: its mode's setting and its name.
pub fn stored_for(palette: Appearance) -> (SettingKey, &'static str) {
    match palette {
        Appearance::Dark(dark) => (SettingKey::DarkColors, dark.as_str()),
        Appearance::Light(light) => (SettingKey::LightColors, light.as_str()),
    }
}

fn entry(text: &dyn Fn(&str) -> String, palette: Appearance, stored: &[Appearance; 2]) -> MenuItem {
    let (_, name) = stored_for(palette);
    MenuItem::Action {
        name: text(&format!("colors_{name}")).into(),
        action: Box::new(UseColors(palette)),
        os_action: None,
        checked: stored.contains(&palette),
        disabled: false,
    }
}

/// The two submenus, «Dark colors» and «Light colors».
pub fn colors_submenus(text: &dyn Fn(&str) -> String, preferences: &Preferences) -> [MenuItem; 2] {
    let stored = [
        Appearance::Dark(preferences.dark_colors),
        Appearance::Light(preferences.light_colors),
    ];
    let of_mode = |dark: bool| -> Vec<MenuItem> {
        every_appearance()
            .filter(|palette| matches!(palette, Appearance::Dark(_)) == dark)
            .map(|palette| entry(text, palette, &stored))
            .collect()
    };
    [
        MenuItem::submenu(Menu::new(text("dark_colors")).items(of_mode(true))),
        MenuItem::submenu(Menu::new(text("light_colors")).items(of_mode(false))),
    ]
}
