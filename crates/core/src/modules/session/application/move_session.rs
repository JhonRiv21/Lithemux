use crate::modules::category::{
    Category, CategoryError, CategoryRepository, free_slug, list_categories,
};
use crate::modules::session::domain::kind::Kind;
use crate::modules::session::domain::messaging_name::{messaging_name, name_owner};
use crate::modules::session::domain::profile::Profile;
use crate::modules::session::domain::session::Session;
use crate::modules::session::error::SessionError;
use crate::modules::session::ports::session_repository::SessionRepository;
use crate::modules::session::ports::session_transaction::SessionTransaction;

pub struct MovePorts<'a> {
    pub categories: &'a dyn CategoryRepository,
    pub sessions: &'a dyn SessionRepository,
    /// `categories` and `sessions` read and write inside it.
    pub transaction: &'a dyn SessionTransaction,
}

/// Why a moved session got a number after its name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RenameCause {
    /// Another session of the category has its name.
    TakenInCategory,
    /// Its messaging name `<category>-<slug>` is another session's.
    MessagingName,
}

/// A session that went to another category.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Moved {
    pub from: Category,
    pub to: Category,
    /// As it was before the move.
    pub before: Session,
    /// As it is now.
    pub session: Session,
    /// Set when it got a number.
    pub rename: Option<RenameCause>,
}

impl Moved {
    /// Its name was taken in `to` and it got a number.
    pub fn renamed(&self) -> bool {
        self.rename.is_some()
    }

    /// It was the coordinator of `from`, which now has none.
    pub fn left_without_coordinator(&self) -> bool {
        self.before.kind != self.session.kind
    }
}

/// PLAN §3I. `None` when the session is already in that category.
///
/// Everything is read and written inside one transaction. The session keeps
/// its id, conversation, folder and card; it goes to the end of the new
/// list, with a number when its name is taken there, and as a member.
pub fn move_session(
    ports: &MovePorts<'_>,
    session_id: &str,
    to_category_id: &str,
) -> Result<Option<Moved>, SessionError> {
    let mut outcome = None;
    ports.transaction.atomically(&mut || {
        outcome = planned_move(ports, session_id, to_category_id)?;
        if let Some(moved) = &outcome {
            ports.sessions.relocate(&moved.session)?;
        }
        Ok(())
    })?;
    Ok(outcome)
}

fn planned_move(
    ports: &MovePorts<'_>,
    session_id: &str,
    to_category_id: &str,
) -> Result<Option<Moved>, SessionError> {
    let before = ports
        .sessions
        .find_by_id(session_id)?
        .ok_or_else(|| SessionError::NotFound(session_id.to_string()))?;
    let to = category(ports, to_category_id)?;
    if before.category_id == to.id {
        return Ok(None);
    }
    let from = category(ports, &before.category_id)?;
    let (slug, rename) = free_slug_in(ports, &to, &before)?;
    let session = Session {
        category_id: to.id.clone(),
        slug,
        kind: Kind::Member,
        sort: ports.sessions.next_sort(&to.id)?,
        cwd: kept_cwd(&before, &from),
        ..before.clone()
    };
    Ok(Some(Moved {
        from,
        to,
        before,
        session,
        rename,
    }))
}

fn category(ports: &MovePorts<'_>, id: &str) -> Result<Category, SessionError> {
    Ok(ports
        .categories
        .find_by_id(id)?
        .ok_or_else(|| CategoryError::NotFound(id.to_string()))?)
}

/// A conversation depends on the folder it was started in: one that used
/// its category's root keeps that root as its own (D-82).
fn kept_cwd(session: &Session, from: &Category) -> Option<String> {
    let has_conversation =
        session.profile == Profile::Claude && session.claude_session_id.is_some();
    match &session.cwd {
        None if has_conversation => Some(from.root_dir.clone()),
        cwd => cwd.clone(),
    }
}

/// Its slug, or the first numbered one that no session of `to` has and
/// that no other session answers to as a messaging name; with why its own
/// would not do.
fn free_slug_in(
    ports: &MovePorts<'_>,
    to: &Category,
    moving: &Session,
) -> Result<(String, Option<RenameCause>), SessionError> {
    let categories = list_categories(ports.categories)?;
    let others: Vec<(String, String)> = ports
        .sessions
        .list_all()?
        .into_iter()
        .filter(|session| session.id != moving.id)
        .filter_map(|session| {
            let category = categories.iter().find(|c| c.id == session.category_id)?;
            Some((category.slug.clone(), session.slug))
        })
        .collect();
    let in_to = |slug: &str| {
        others
            .iter()
            .any(|(category, other)| *category == to.slug && other == slug)
    };
    let answers = |slug: &str| {
        let pairs = others.iter().map(|(c, s)| (c.as_str(), s.as_str()));
        name_owner(&messaging_name(&to.slug, slug), pairs).is_some()
    };
    let cause = if in_to(&moving.slug) {
        Some(RenameCause::TakenInCategory)
    } else if answers(&moving.slug) {
        Some(RenameCause::MessagingName)
    } else {
        None
    };
    let slug = free_slug(&moving.slug, |slug| in_to(slug) || answers(slug));
    Ok((slug, cause))
}
