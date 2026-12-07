//! PLAN §3F, option A: «Un atajo y una entrada de menú: "Edición → Dictar"»,
//! which ask for the same thing as the dictation button of a pane.

use gpui::{Keystroke, MenuItem, Modifiers};

use crate::app_shell::menus::{self, edit_items};
use crate::app_shell::session_keys;
use crate::edit_actions;
use crate::i18n::{Language, Texts};
use crate::workspace::dictation::{Dictate, bindings};
use crate::workspace::shortcuts;

/// The names of the Edit menu's entries that dictate.
fn dictation_entries(texts: &Texts) -> Vec<String> {
    let text = |key: &str| texts.get(&format!("menu_bar.{key}"));
    edit_items(&text)
        .iter()
        .filter_map(|item| match item {
            MenuItem::Action { name, action, .. } if action.as_any().is::<Dictate>() => {
                Some(name.to_string())
            }
            _ => None,
        })
        .collect()
}

fn command_option(key: &str) -> Keystroke {
    Keystroke {
        modifiers: Modifiers {
            platform: true,
            alt: true,
            ..Modifiers::default()
        },
        key: key.to_string(),
        key_char: None,
    }
}

#[test]
fn the_edit_menu_has_one_entry_to_dictate_in_both_languages() {
    assert_eq!(dictation_entries(&Texts::of(Language::Spanish)), ["Dictar"]);
    assert_eq!(
        dictation_entries(&Texts::of(Language::English)),
        ["Dictate"]
    );
}

// The shortcut is a letter with cmd (D-38: the same key on every layout)
// and is the dictation, not another action.
#[test]
fn the_shortcut_dictates() {
    let pressed = command_option("m");
    let found: Vec<_> = bindings()
        .into_iter()
        .filter(|binding| binding.match_keystrokes(std::slice::from_ref(&pressed)) == Some(false))
        .collect();
    assert_eq!(found.len(), 1);
    assert!(found[0].action().as_any().is::<Dictate>());
}

// The shortcut must not take a key the app already uses: the workspace,
// the sessions, the menu bar or copy and paste.
#[test]
fn the_shortcut_is_not_one_the_app_already_uses() {
    let others = shortcuts::bindings()
        .into_iter()
        .chain(session_keys::bindings())
        .chain(menus::bindings())
        .chain(edit_actions::bindings());
    let mut checked = 0;
    for other in others {
        for dictation in bindings() {
            assert_ne!(dictation.keystrokes(), other.keystrokes(), "{other:?}");
        }
        checked += 1;
    }
    assert!(checked > 30, "only {checked} shortcuts were compared");
}

// PLAN §3F: the menu and the button send the same action; the menu, with no
// pane of its own, for the pane in focus.
#[test]
fn the_menu_entry_sends_the_action_of_the_button_for_the_pane_in_focus() {
    let texts = Texts::of(Language::English);
    let text = |key: &str| texts.get(&format!("menu_bar.{key}"));
    let sent: Vec<Option<Dictate>> = edit_items(&text)
        .iter()
        .filter_map(|item| match item {
            MenuItem::Action { action, .. } => {
                Some(action.as_any().downcast_ref::<Dictate>().cloned())
            }
            _ => None,
        })
        .filter(Option::is_some)
        .collect();
    assert_eq!(sent, [Some(Dictate { pane: None })]);
}

// PLAN §3F criterion 7: the texts of the button and of what it can say.
#[test]
fn the_texts_of_the_dictation_are_in_both_languages() {
    let (english, spanish) = (Texts::of(Language::English), Texts::of(Language::Spanish));
    for key in [
        "workspace.dictate",
        "workspace.nothing_to_dictate_into",
        "workspace.session_not_running",
        "workspace.dictation_unavailable",
    ] {
        assert_ne!(english.get(key), key, "{key}");
        assert!(spanish.is_translated(key), "{key}");
    }
}
