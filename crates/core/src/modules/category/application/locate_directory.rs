use std::path::Path;

use crate::modules::category::error::CategoryError;
use crate::modules::category::ports::claude_folders::ClaudeFolders;
use crate::modules::category::ports::directories::Directories;

/// The directory a category or a session works in, as it is stored: an
/// absolute path that exists when it is registered.
pub fn locate_directory(
    directories: &dyn Directories,
    path: &Path,
) -> Result<String, CategoryError> {
    Ok(directories.existing(path)?.display().to_string())
}

/// The root of a category, as `locate_directory`; Claude Code's own folder
/// is refused (D-82).
pub fn locate_root(
    directories: &dyn Directories,
    claude: &dyn ClaudeFolders,
    path: &Path,
) -> Result<String, CategoryError> {
    let root = locate_directory(directories, path)?;
    if claude.is_claude_folder(&root) {
        return Err(CategoryError::ClaudeFolder(root));
    }
    Ok(root)
}
