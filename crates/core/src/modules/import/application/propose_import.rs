use crate::modules::category::list_categories;
use crate::modules::import::application::import_ports::ImportPorts;
use crate::modules::import::domain::proposal::{Destination, Proposal};
use crate::modules::import::domain::proposal_policy::{Known, propose};
use crate::modules::import::error::ImportError;

/// What importing cmux's sessions would do. Writes nothing.
pub fn propose_import(
    ports: &ImportPorts<'_>,
    home: Option<&str>,
) -> Result<Proposal, ImportError> {
    let panels = ports.cmux.panels()?;
    let categories = list_categories(ports.categories)?;
    let sessions = ports.sessions.list_all()?;
    let has_conversation = |id: &str| ports.transcripts.exists(id);
    let is_claude_folder = |folder: &str| ports.transcripts.is_claude_folder(folder);
    Ok(propose(
        &panels,
        &Known {
            categories: &categories,
            sessions: &sessions,
            home,
            has_conversation: &has_conversation,
            is_claude_folder: &is_claude_folder,
        },
    ))
}

/// Whether the sessions can go to `destination`: never into Claude Code's
/// own folder (D-82). Writes nothing.
pub fn check_destination(
    ports: &ImportPorts<'_>,
    destination: &Destination,
) -> Result<(), ImportError> {
    let root = match destination {
        Destination::Existing { category_id } => ports
            .categories
            .find_by_id(category_id)?
            .map(|category| category.root_dir),
        Destination::New { root_dir } => Some(root_dir.clone()),
        Destination::Unassigned => None,
    };
    match root {
        Some(root) if ports.transcripts.is_claude_folder(&root) => {
            Err(ImportError::ClaudeFolder(root))
        }
        _ => Ok(()),
    }
}
