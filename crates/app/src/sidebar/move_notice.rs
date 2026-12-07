//! What the sidebar says after moving a session (PLAN §3I.4, §3I.5).

use lithemux_core::modules::session::{Moved, Profile, RenameCause};

use crate::i18n::Message;

/// Where it went; its new name, and why, when its own was taken; that its
/// old category has no coordinator now; and, while a Claude session runs,
/// that its name and context change only when it is resumed.
pub fn move_notice(moved: &Moved, is_active: bool) -> Vec<Message> {
    let title = moved.session.display_title().to_string();
    let mut said =
        vec![Message::with("sidebar.moved", "name", title).and("category", &moved.to.name)];
    match moved.rename {
        Some(RenameCause::TakenInCategory) => said.push(
            Message::with("sidebar.moved_renamed", "name", &moved.session.slug)
                .and("category", &moved.to.name),
        ),
        Some(RenameCause::MessagingName) => said.push(
            Message::with(
                "sidebar.moved_renamed_messaging",
                "name",
                &moved.session.slug,
            )
            .and("taken", moved.before.messaging_name(&moved.to)),
        ),
        None => {}
    }
    if moved.left_without_coordinator() {
        said.push(Message::with(
            "sidebar.left_without_coordinator",
            "category",
            &moved.from.name,
        ));
    }
    // A terminal has no name or context of its own to apply.
    if is_active && moved.session.profile == Profile::Claude {
        said.push(Message::plain("sidebar.applies_on_resume"));
    }
    said
}
