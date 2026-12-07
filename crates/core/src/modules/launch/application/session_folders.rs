//! PLAN §3I.8 (D-82): each conversation is resumed from the folder Claude
//! Code keeps it for. Finding a session out of its folder, and putting it
//! back, only ever asks `TranscriptLocator`.

use crate::modules::category::{CategoryRepository, list_categories};
use crate::modules::launch::error::LaunchError;
use crate::modules::launch::ports::transcript_locator::TranscriptLocator;
use crate::modules::session::{
    Session, SessionError, SessionRepository, State, conversation_folder, list_all_sessions,
    set_cwd,
};

pub struct FolderPorts<'a> {
    pub categories: &'a dyn CategoryRepository,
    pub sessions: &'a dyn SessionRepository,
    pub transcripts: &'a dyn TranscriptLocator,
}

/// A session whose conversation is not kept for the folder it would be
/// resumed in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MisplacedSession {
    pub session_id: String,
    /// `<category>/<session>`.
    pub address: String,
    /// Where it would be resumed now.
    pub folder: String,
    /// The first candidate Claude Code keeps it for, if any.
    pub found: Option<String>,
}

/// Where else a conversation is looked for: the folder cmux had for it,
/// when cmux names it, and the user's home.
pub struct Candidates<'a> {
    pub cmux_folder: &'a dyn Fn(&str) -> Option<String>,
    pub home: Option<&'a str>,
}

/// Every session whose conversation Claude Code keeps, but not for its
/// folder, and every hibernated one whose conversation it keeps nowhere:
/// it has one to resume. Sessions that never started are left out.
pub fn misplaced_sessions(
    ports: &FolderPorts<'_>,
    candidates: &Candidates<'_>,
) -> Result<Vec<MisplacedSession>, LaunchError> {
    let categories = list_categories(ports.categories).map_err(SessionError::from)?;
    let mut misplaced = Vec::new();
    for session in list_all_sessions(ports.sessions)? {
        let Some(conversation) = session.claude_session_id.as_deref() else {
            continue;
        };
        let Some(category) = categories.iter().find(|c| c.id == session.category_id) else {
            continue;
        };
        let folder = session.effective_cwd(category);
        let kept = |folder: &str| ports.transcripts.exists_for(conversation, folder);
        let has_one = ports.transcripts.exists(conversation) || session.state == State::Hibernated;
        if !has_one || kept(folder) {
            continue;
        }
        let cmux = (candidates.cmux_folder)(conversation).unwrap_or_default();
        let home = candidates.home.unwrap_or_default();
        let found = conversation_folder(&[&cmux, &category.root_dir, home], kept);
        misplaced.push(MisplacedSession {
            session_id: session.id.clone(),
            address: format!("{}/{}", category.slug, session.slug),
            folder: folder.to_string(),
            found: found.map(str::to_string),
        });
    }
    Ok(misplaced)
}

/// Gives each misplaced session the folder found for it; one without a
/// folder found is left alone. Returns the ones changed.
pub fn put_back_sessions(
    ports: &FolderPorts<'_>,
    misplaced: &[MisplacedSession],
) -> Result<Vec<MisplacedSession>, LaunchError> {
    let mut changed = Vec::new();
    for one in misplaced {
        let (Some(found), Some(session)) =
            (&one.found, ports.sessions.find_by_id(&one.session_id)?)
        else {
            continue;
        };
        set_cwd(ports.sessions, &session, Some(found))?;
        changed.push(one.clone());
    }
    Ok(changed)
}

/// Whether the session can take `folder` as its own: one whose conversation
/// Claude Code already keeps takes only a folder it is kept for. Writes
/// nothing.
pub fn check_session_folder(
    ports: &FolderPorts<'_>,
    session: &Session,
    folder: &str,
) -> Result<(), LaunchError> {
    if let Some(conversation) = session.claude_session_id.as_deref()
        && ports.transcripts.exists(conversation)
        && !ports.transcripts.exists_for(conversation, folder)
    {
        return Err(LaunchError::ConversationElsewhere {
            session: session.slug.clone(),
            folder: folder.to_string(),
        });
    }
    Ok(())
}

/// The session's working folder, once `check_session_folder` accepts it.
pub fn set_session_folder(
    ports: &FolderPorts<'_>,
    session: &Session,
    folder: &str,
) -> Result<(), LaunchError> {
    check_session_folder(ports, session, folder)?;
    Ok(set_cwd(ports.sessions, session, Some(folder))?)
}
