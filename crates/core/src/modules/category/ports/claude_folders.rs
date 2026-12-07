/// Where Claude Code keeps its own files: never a place to work in.
pub trait ClaudeFolders {
    /// Whether `folder` is Claude Code's own folder, or inside it.
    fn is_claude_folder(&self, folder: &str) -> bool;
}
