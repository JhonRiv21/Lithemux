//! The native menu bar of macOS (PLAN §2.6): the app's own menu, then
//! File, Edit, View, Window and Help. Every entry is an action that the
//! keyboard can ask for too.

use std::cell::Cell;
use std::rc::Rc;

use gpui::{App, Entity, KeyBinding, Menu, MenuItem, OsAction, actions};
use lithemux_core::modules::settings::Preferences;

use super::live::Live;
use super::session_keys::{FindSession, GoToSession, NextSession, PreviousSession, SessionMenu};
use super::theme_menu::theme_submenu;
use crate::edit_actions::{Copy, Cut, Paste, Redo, SelectAll, Undo};
use crate::i18n::Texts;
use crate::workspace::dictation::Dictate;
use crate::workspace::shortcuts::{
    ClosePane, CloseTab, NewBrowserTab, NewTerminal, NextPane, NextTab, PreviousPane, PreviousTab,
    ResetPageZoom, SplitDown, SplitRight, ZoomInPage, ZoomOutPage,
};

actions!(
    lithemux,
    [
        Quit,
        OpenSettings,
        About,
        OpenDataFolder,
        Minimize,
        Zoom,
        ImportFromCmux
    ]
);

pub fn bindings() -> Vec<KeyBinding> {
    vec![
        KeyBinding::new("cmd-q", Quit, None),
        KeyBinding::new("cmd-,", OpenSettings, None),
        KeyBinding::new("cmd-m", Minimize, None),
    ]
}

pub fn bind_keys(cx: &mut App) {
    cx.bind_keys(bindings());
}

/// Sets the menus, in the language of `texts`, with the theme and the
/// colors in use checked. Called again when any of them changes.
pub fn set_menus(cx: &mut App, texts: &Texts, preferences: &Preferences) {
    let text = |key: &str| texts.get(&format!("menu_bar.{key}"));
    cx.set_menus(vec![
        // The first one is the app's own menu, whatever its name.
        Menu::new("lithemux").items(app_items(&text)),
        Menu::new(text("file")).items(vec![
            MenuItem::action(text("new_terminal"), NewTerminal),
            MenuItem::action(text("new_browser_tab"), NewBrowserTab),
            MenuItem::separator(),
            MenuItem::action(text("import_cmux"), ImportFromCmux),
            MenuItem::separator(),
            MenuItem::action(text("close_tab"), CloseTab),
            MenuItem::action(text("close_pane"), ClosePane),
        ]),
        Menu::new(text("edit")).items(edit_items(&text)),
        Menu::new(text("view")).items(view_items(&text, preferences)),
        Menu::new(text("window")).items(vec![
            MenuItem::action(text("minimize"), Minimize),
            MenuItem::action(text("zoom"), Zoom),
        ]),
        Menu::new(text("help")).items(vec![MenuItem::action(
            text("open_data_folder"),
            OpenDataFolder,
        )]),
    ]);
}

fn app_items(text: &dyn Fn(&str) -> String) -> Vec<MenuItem> {
    vec![
        MenuItem::action(text("about"), About),
        MenuItem::separator(),
        MenuItem::action(text("settings"), OpenSettings),
        MenuItem::separator(),
        MenuItem::action(text("quit"), Quit),
    ]
}

pub(crate) fn edit_items(text: &dyn Fn(&str) -> String) -> Vec<MenuItem> {
    vec![
        MenuItem::os_action(text("undo"), Undo, OsAction::Undo),
        MenuItem::os_action(text("redo"), Redo, OsAction::Redo),
        MenuItem::separator(),
        MenuItem::os_action(text("cut"), Cut, OsAction::Cut),
        MenuItem::os_action(text("copy"), Copy, OsAction::Copy),
        MenuItem::os_action(text("paste"), Paste, OsAction::Paste),
        MenuItem::os_action(text("select_all"), SelectAll, OsAction::SelectAll),
        MenuItem::separator(),
        MenuItem::action(text("dictate"), Dictate::default()),
    ]
}

fn view_items(text: &dyn Fn(&str) -> String, preferences: &Preferences) -> Vec<MenuItem> {
    vec![
        theme_submenu(text, preferences),
        MenuItem::separator(),
        MenuItem::action(text("go_to_session"), GoToSession),
        MenuItem::action(text("find_session"), FindSession),
        MenuItem::action(text("next_session"), NextSession),
        MenuItem::action(text("previous_session"), PreviousSession),
        MenuItem::action(text("session_menu"), SessionMenu),
        MenuItem::separator(),
        MenuItem::action(text("zoom_in_page"), ZoomInPage),
        MenuItem::action(text("zoom_out_page"), ZoomOutPage),
        MenuItem::action(text("reset_page_zoom"), ResetPageZoom),
        MenuItem::separator(),
        MenuItem::action(text("split_right"), SplitRight),
        MenuItem::action(text("split_down"), SplitDown),
        MenuItem::separator(),
        MenuItem::action(text("next_tab"), NextTab),
        MenuItem::action(text("previous_tab"), PreviousTab),
        MenuItem::action(text("next_pane"), NextPane),
        MenuItem::action(text("previous_pane"), PreviousPane),
    ]
}

/// The menus are set in the language of the interface, with the theme and
/// the colors in use checked, and again whenever any of them changes.
pub fn keep_the_menus_up_to_date(live: &Entity<Live>, cx: &mut App) {
    let shown_with = |live: &Live| {
        let preferences = live.preferences();
        (
            live.texts.language(),
            preferences.theme,
            preferences.dark_colors,
            preferences.light_colors,
        )
    };
    let shown = Cell::new(shown_with(live.read(cx)));
    let set = |live: &Entity<Live>, cx: &mut App| {
        let texts = Rc::clone(&live.read(cx).texts);
        let preferences = live.read(cx).preferences().clone();
        set_menus(cx, &texts, &preferences);
    };
    set(live, cx);
    cx.observe(live, move |live, cx| {
        let now = shown_with(live.read(cx));
        if shown.replace(now) != now {
            set(&live, cx);
        }
    })
    .detach();
}
