/// The notice of a session whose conversation was not found in any folder
/// tried. A key, not a text: each interface says it in its language.
pub const CONVERSATION_NOT_FOUND: &str = "lithemux:conversation-not-found";

/// The first of `candidates` that Claude Code keeps the conversation for,
/// as `kept_for` says; empty candidates are skipped (D-82).
pub fn conversation_folder<'a>(
    candidates: &[&'a str],
    kept_for: impl Fn(&str) -> bool,
) -> Option<&'a str> {
    candidates
        .iter()
        .copied()
        .filter(|folder| !folder.is_empty())
        .find(|folder| kept_for(folder))
}
