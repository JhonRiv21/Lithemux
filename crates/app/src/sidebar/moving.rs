//! Moving a session to another category from the sidebar (PLAN §3I.2):
//! the menu of the categories it can go to, and the move itself.

use gpui::{Context, Pixels, Point, Window, point, px};

use super::drag::CardDrag;
use super::drop_policy::{CardDrop, DropTarget, card_drop};
use super::menu::move_menu;
use super::move_notice::move_notice;
use super::view::{KEYBOARD_MENU_AT, Sidebar};
use crate::i18n::Message;

/// What a card can be dropped on, owned by the listener that waits for it.
#[derive(Clone)]
pub(super) enum DropOn {
    Category(String),
    /// Of that category, and pinned or not.
    Card(String, bool),
}

impl DropOn {
    fn target(&self) -> DropTarget<'_> {
        match self {
            DropOn::Category(id) => DropTarget::Category(id),
            DropOn::Card(category_id, is_pinned) => DropTarget::Card {
                category_id,
                is_pinned: *is_pinned,
            },
        }
    }
}

impl Sidebar {
    /// A card dropped on `on`, which is the card `on_card` when it is one.
    pub(super) fn drop_card(
        &mut self,
        drag: &CardDrag,
        on: &DropOn,
        on_card: Option<&str>,
        cx: &mut Context<Self>,
    ) {
        match (card_drop(drag.dragged(), on.target()), on_card) {
            (CardDrop::MoveTo(category_id), _) => {
                self.move_session_to(&drag.session_id, &category_id, cx);
            }
            (CardDrop::Reorder, Some(target)) => {
                self.change(cx, |actions| {
                    actions.drop_session_on(&drag.session_id, target)
                });
            }
            _ => {}
        }
    }

    /// Whether a card being dragged would land somewhere on `on`.
    pub(super) fn takes(drag: &CardDrag, on: &DropOn) -> bool {
        card_drop(drag.dragged(), on.target()) != CardDrop::Nothing
    }

    /// «Move to category ›», where the card's menu was.
    pub(super) fn show_move_targets(
        &mut self,
        session_id: &str,
        at: Option<Point<Pixels>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let tree = self.live.read(cx).tree();
        let Some(card) = tree.card(session_id) else {
            return;
        };
        let items = move_menu(card, &tree.groups);
        if items.is_empty() {
            self.say(&[Message::plain("sidebar.no_other_category")], cx);
            return;
        }
        let (x, y) = KEYBOARD_MENU_AT;
        self.open_menu(items, at.unwrap_or(point(px(x), px(y))), window, cx);
    }

    /// Moves it, and says where it went and what changed with it.
    pub(super) fn move_session_to(
        &mut self,
        session_id: &str,
        category_id: &str,
        cx: &mut Context<Self>,
    ) {
        let tree = self.live.read(cx).tree();
        let is_active = tree
            .card(session_id)
            .is_some_and(|card| card.status.is_active());
        let moved = self.change(cx, |actions| actions.move_session(session_id, category_id));
        if let Some(Some(moved)) = moved {
            self.say(&move_notice(&moved, is_active), cx);
        }
    }

    fn say(&mut self, messages: &[Message], cx: &mut Context<Self>) {
        self.live.update(cx, |live, cx| {
            let said: Vec<String> = messages.iter().map(|m| live.texts.say(m)).collect();
            live.notice = Some(said.join(" "));
            cx.notify();
        });
    }
}
