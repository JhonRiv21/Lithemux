//! Where a dragged card can go (PLAN §3I.2): another category moves it,
//! its own list reorders it, anything else does nothing.

/// The card being dragged.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Dragged<'a> {
    pub category_id: &'a str,
    pub is_pinned: bool,
}

/// What it is dropped on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DropTarget<'a> {
    /// A category's header, or the hint of an empty one.
    Category(&'a str),
    /// Another card, in a category's list or among the pinned ones.
    Card {
        category_id: &'a str,
        is_pinned: bool,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CardDrop {
    /// It takes the place of the card it fell on, in the same list.
    Reorder,
    /// It goes to the end of that category.
    MoveTo(String),
    Nothing,
}

pub fn card_drop(dragged: Dragged<'_>, target: DropTarget<'_>) -> CardDrop {
    match target {
        DropTarget::Category(id) if id != dragged.category_id => CardDrop::MoveTo(id.to_string()),
        DropTarget::Category(_) => CardDrop::Nothing,
        // The pinned ones are a list of their own, of no category.
        DropTarget::Card {
            is_pinned: true, ..
        } if dragged.is_pinned => CardDrop::Reorder,
        DropTarget::Card {
            is_pinned: true, ..
        } => CardDrop::Nothing,
        DropTarget::Card { category_id, .. } if category_id != dragged.category_id => {
            CardDrop::MoveTo(category_id.to_string())
        }
        DropTarget::Card { .. } if dragged.is_pinned => CardDrop::Nothing,
        DropTarget::Card { .. } => CardDrop::Reorder,
    }
}
