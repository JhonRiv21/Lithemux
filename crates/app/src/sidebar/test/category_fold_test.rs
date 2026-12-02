//! Folding a category (PLAN §2.2) and, after the audit of 3D (1), not
//! folding it while the sidebar searches: a category opens to show its
//! matches, and the fold the user stored is not touched; a click on its
//! name, or its menu, cannot change it unseen.

use crate::sidebar::menu::{MenuCommand, category_menu, fold_command};
use crate::sidebar::tree::Group;

fn folded(collapsed: bool) -> Group {
    Group {
        category_id: "pay".to_string(),
        name: "Pay".to_string(),
        collapsed,
        notify: true,
        header: None,
        cards: Vec::new(),
    }
}

fn folds(command: &MenuCommand) -> bool {
    matches!(command, MenuCommand::SetCollapsed(..))
}

// «Categorías colapsables» (moved here from menu_test.rs)
#[test]
fn a_category_can_be_collapsed_and_expanded_again() {
    let offers = |group: &Group, collapsed: bool| {
        category_menu(group, false)
            .iter()
            .any(|item| item.command == MenuCommand::SetCollapsed("pay".to_string(), collapsed))
    };
    assert!(offers(&folded(false), true));
    assert!(offers(&folded(true), false));
    assert!(!offers(&folded(true), true));
}

#[test]
fn a_click_on_a_category_folds_it_when_there_is_no_search() {
    assert_eq!(
        fold_command(&folded(false), false),
        Some(MenuCommand::SetCollapsed("pay".to_string(), true))
    );
    assert_eq!(
        fold_command(&folded(true), false),
        Some(MenuCommand::SetCollapsed("pay".to_string(), false))
    );
}

#[test]
fn while_searching_a_click_on_a_category_leaves_its_stored_fold() {
    for collapsed in [false, true] {
        assert_eq!(fold_command(&folded(collapsed), true), None);
    }
}

#[test]
fn while_searching_the_category_menu_offers_no_fold() {
    assert!(
        category_menu(&folded(false), false)
            .iter()
            .any(|item| folds(&item.command))
    );
    assert!(
        !category_menu(&folded(false), true)
            .iter()
            .any(|item| folds(&item.command))
    );
}
