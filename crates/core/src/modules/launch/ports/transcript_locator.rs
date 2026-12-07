pub trait TranscriptLocator {
    /// Whether Claude Code already has a conversation with this session id.
    fn exists(&self, claude_session_id: &str) -> bool;
    /// Whether Claude Code keeps that conversation for `folder`: what
    /// `--resume` run there finds.
    fn exists_for(&self, claude_session_id: &str, folder: &str) -> bool;
    /// Whether `folder` is Claude Code's own folder, or inside it.
    fn is_claude_folder(&self, folder: &str) -> bool;
}
