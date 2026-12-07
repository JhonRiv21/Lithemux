//! PLAN §3I.2, from the sidebar: dragging a card onto another category, or
//! choosing one from «Move to category ›», and what the sidebar says after.

use lithemux_core::modules::category::Category;
use lithemux_core::modules::session::{Kind, Moved, Profile, RenameCause, Session, State};

use crate::i18n::{Language, Texts};
use crate::sidebar::drop_policy::{CardDrop, Dragged, DropTarget, card_drop};
use crate::sidebar::menu::{MenuCommand, card_menu, move_menu};
use crate::sidebar::move_notice::move_notice;
use crate::sidebar::status::Status;
use crate::sidebar::tree::{Card, Group};

fn dragged(category_id: &str, is_pinned: bool) -> Dragged<'_> {
    Dragged {
        category_id,
        is_pinned,
    }
}

fn card_in(category_id: &str, is_pinned: bool) -> DropTarget<'_> {
    DropTarget::Card {
        category_id,
        is_pinned,
    }
}

// «arrastrar la tarjeta sobre el encabezado de una categoría o sobre su
// lista»: either one moves it there.
#[test]
fn a_card_dropped_on_another_category_moves_there() {
    let to_b = CardDrop::MoveTo("b".to_string());
    assert_eq!(
        card_drop(dragged("a", false), DropTarget::Category("b")),
        to_b
    );
    assert_eq!(card_drop(dragged("a", false), card_in("b", false)), to_b);
}

// «Soltar en la misma categoría no hace nada»: on its header, nothing; on
// a card of its list, the order it always had.
#[test]
fn a_card_dropped_in_its_own_category_does_not_move() {
    assert_eq!(
        card_drop(dragged("a", false), DropTarget::Category("a")),
        CardDrop::Nothing
    );
    assert_eq!(
        card_drop(dragged("a", false), card_in("a", false)),
        CardDrop::Reorder
    );
}

// «Funciona … desde Fijadas»: a pinned card moves too, and among the
// pinned ones it is still only reordered.
#[test]
fn a_pinned_card_moves_to_another_category_and_reorders_among_the_pinned() {
    assert_eq!(
        card_drop(dragged("a", true), DropTarget::Category("b")),
        CardDrop::MoveTo("b".to_string())
    );
    assert_eq!(
        card_drop(dragged("a", true), card_in("b", false)),
        CardDrop::MoveTo("b".to_string())
    );
    assert_eq!(
        card_drop(dragged("a", true), card_in("b", true)),
        CardDrop::Reorder
    );
    assert_eq!(
        card_drop(dragged("a", true), card_in("a", false)),
        CardDrop::Nothing
    );
}

// The pinned list is no category: a card dropped on it does not move.
#[test]
fn a_card_dropped_among_the_pinned_ones_does_not_move() {
    assert_eq!(
        card_drop(dragged("a", false), card_in("b", true)),
        CardDrop::Nothing
    );
}

fn card() -> Card {
    Card {
        session_id: "s1".to_string(),
        address: "a/api".to_string(),
        category_id: "a".to_string(),
        title: "api".to_string(),
        preview: None,
        status: Status::Hibernated,
        unread: 0,
        cwd: "~/a".to_string(),
        ports: Vec::new(),
        memory: None,
        is_coordinator: false,
        is_pinned: false,
        keep_alive: false,
        is_shell: false,
        dimmed: false,
    }
}

fn group(id: &str, name: &str) -> Group {
    Group {
        category_id: id.to_string(),
        name: name.to_string(),
        collapsed: false,
        notify: true,
        header: None,
        cards: Vec::new(),
    }
}

// «Menú contextual de la tarjeta: Mover a categoría › con las otras
// categorías.»
#[test]
fn the_menu_of_a_card_offers_the_other_categories_in_their_order() {
    assert!(
        card_menu(&card())
            .iter()
            .any(|item| item.command == MenuCommand::ShowMoveTargets("s1".to_string()))
    );
    let groups = [
        group("b", "Selektal"),
        group("a", "Jhon"),
        group("c", "Demo"),
    ];
    let targets: Vec<_> = move_menu(&card(), &groups)
        .into_iter()
        .map(|item| (item.name, item.command))
        .collect();
    assert_eq!(
        targets,
        [
            (
                Some("Selektal".to_string()),
                MenuCommand::MoveSession("s1".to_string(), "b".to_string())
            ),
            (
                Some("Demo".to_string()),
                MenuCommand::MoveSession("s1".to_string(), "c".to_string())
            ),
        ]
    );
}

#[test]
fn every_entry_about_moving_has_its_text_in_both_languages() {
    let (english, spanish) = (Texts::of(Language::English), Texts::of(Language::Spanish));
    let labels = card_menu(&card())
        .into_iter()
        .chain(move_menu(&card(), &[group("b", "B")]))
        .map(|item| item.label);
    let notices = [
        "sidebar.moved",
        "sidebar.moved_renamed",
        "sidebar.moved_renamed_messaging",
        "sidebar.left_without_coordinator",
        "sidebar.applies_on_resume",
        "sidebar.no_other_category",
    ];
    for key in labels.chain(notices) {
        assert_ne!(english.get(key), key, "{key}");
        assert!(spanish.is_translated(key), "{key}");
    }
}

fn category(id: &str, slug: &str) -> Category {
    Category {
        id: id.to_string(),
        slug: slug.to_string(),
        name: slug.to_uppercase(),
        root_dir: format!("/work/{slug}"),
        color: None,
        sort: 1,
        created_at: 1,
        collapsed: false,
        notify: true,
    }
}

fn moved(slug_after: &str, kind_before: Kind) -> Moved {
    let rename = (slug_after != "api").then_some(RenameCause::TakenInCategory);
    moved_as(slug_after, kind_before, rename, Profile::Claude)
}

fn moved_as(
    slug_after: &str,
    kind_before: Kind,
    rename: Option<RenameCause>,
    profile: Profile,
) -> Moved {
    let before = Session {
        id: "s1".to_string(),
        category_id: "a".to_string(),
        slug: "api".to_string(),
        role: "api".to_string(),
        kind: kind_before,
        profile,
        cwd: None,
        claude_session_id: Some("c".to_string()),
        model: None,
        keep_alive: false,
        state: State::Hibernated,
        claude_version: None,
        last_activity_at: None,
        created_at: 1,
        sort: 1,
        title: Some("Selektal ejecutor".to_string()),
        pin_sort: None,
        preview: None,
        notice: None,
        unread: 0,
    };
    Moved {
        from: category("a", "jhonrivero"),
        to: category("b", "selektal"),
        session: Session {
            category_id: "b".to_string(),
            slug: slug_after.to_string(),
            kind: Kind::Member,
            ..before.clone()
        },
        before,
        rename,
    }
}

fn keys(moved: &Moved, is_active: bool) -> Vec<&'static str> {
    move_notice(moved, is_active)
        .into_iter()
        .map(|message| message.key)
        .collect()
}

// §3I.4 and §3I.5: what the sidebar says after a move.
#[test]
fn a_plain_move_says_where_it_went() {
    let said = move_notice(&moved("api", Kind::Member), false);
    assert_eq!(said.len(), 1);
    assert_eq!(said[0].key, "sidebar.moved");
    assert!(
        said[0]
            .values
            .contains(&("category", "SELEKTAL".to_string()))
    );
}

#[test]
fn a_new_name_a_category_left_without_coordinator_and_a_live_session_are_said() {
    assert_eq!(
        keys(&moved("api-2", Kind::Member), false),
        ["sidebar.moved", "sidebar.moved_renamed"]
    );
    let renamed = &move_notice(&moved("api-2", Kind::Member), false)[1];
    assert!(renamed.values.contains(&("name", "api-2".to_string())));
    assert_eq!(
        keys(&moved("api", Kind::Coordinator), false),
        ["sidebar.moved", "sidebar.left_without_coordinator"]
    );
    assert_eq!(
        keys(&moved("api", Kind::Member), true),
        ["sidebar.moved", "sidebar.applies_on_resume"]
    );
}

// Audit of 3I, 2: a number that came from the messaging name says so, and
// does not blame the category.
#[test]
fn a_number_from_the_messaging_name_says_that_is_why() {
    let by_name = moved_as(
        "api-2",
        Kind::Member,
        Some(RenameCause::MessagingName),
        Profile::Claude,
    );
    let said = move_notice(&by_name, false);
    assert_eq!(said[1].key, "sidebar.moved_renamed_messaging");
    assert!(said[1].values.contains(&("name", "api-2".to_string())));
    assert!(
        said[1]
            .values
            .contains(&("taken", "selektal-api".to_string()))
    );
}

// Audit of 3I, 6: a terminal has no name or context to apply on resuming.
#[test]
fn a_moved_terminal_says_nothing_about_resuming() {
    let terminal = moved_as("api", Kind::Member, None, Profile::Shell);
    assert_eq!(keys(&terminal, true), ["sidebar.moved"]);
}

// Audit of 3I, 4: the notice of a session imported without its
// conversation is said in the user's language, and other lines as they are.
#[test]
fn the_notice_of_a_conversation_not_found_is_said_in_each_language() {
    use crate::sidebar::status_text::card_line_text;
    use lithemux_core::modules::session::CONVERSATION_NOT_FOUND;
    let (english, spanish) = (Texts::of(Language::English), Texts::of(Language::Spanish));
    let said_in = |texts: &Texts| card_line_text(CONVERSATION_NOT_FOUND, texts);
    assert_eq!(
        said_in(&english),
        english.get("sidebar.conversation_not_found")
    );
    assert_eq!(
        said_in(&spanish),
        spanish.get("sidebar.conversation_not_found")
    );
    assert_ne!(said_in(&english), said_in(&spanish));
    assert!(spanish.is_translated("sidebar.conversation_not_found"));
    assert_eq!(
        card_line_text("Wrote the tests", &spanish),
        "Wrote the tests"
    );
}
