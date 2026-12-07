//! The only place that knows where Claude Code keeps its files. The transcript
//! path is documented; its format is not, so only existence is checked.

use std::fs;
use std::path::{Component, Path, PathBuf};

use uuid::Uuid;

use crate::modules::category::ClaudeFolders;
use crate::modules::launch::ports::transcript_locator::TranscriptLocator;

pub struct ClaudeProjectsTranscriptLocator {
    config_dir: Option<PathBuf>,
}

impl ClaudeProjectsTranscriptLocator {
    /// `CLAUDE_CONFIG_DIR` when set, otherwise `~/.claude`.
    pub fn from_env() -> Self {
        let config_dir = std::env::var_os("CLAUDE_CONFIG_DIR")
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
            .or_else(|| std::env::home_dir().map(|home| home.join(".claude")));
        ClaudeProjectsTranscriptLocator { config_dir }
    }

    pub fn in_config_dir(config_dir: impl Into<PathBuf>) -> Self {
        ClaudeProjectsTranscriptLocator {
            config_dir: Some(config_dir.into()),
        }
    }
}

impl ClaudeProjectsTranscriptLocator {
    fn transcript_name(claude_session_id: &str) -> Option<String> {
        Uuid::parse_str(claude_session_id)
            .ok()
            .map(|_| format!("{claude_session_id}.jsonl"))
    }
}

/// The name of a folder's project: every character that is not a letter or
/// a digit becomes `-`. Observed, not documented (D-82): when it does not
/// match, a transcript is not found, which is only ever warned about.
fn project_of(folder: &str) -> String {
    folder
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect()
}

/// `path` with `.` and `..` resolved, and its longest existing part as the
/// system has it (symlinks followed): what `claude` started there sees.
fn normalized(path: &Path) -> PathBuf {
    let mut lexical = PathBuf::new();
    for part in path.components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir => {
                lexical.pop();
            }
            other => lexical.push(other),
        }
    }
    let mut existing = lexical.as_path();
    let mut missing = Vec::new();
    loop {
        if let Ok(real) = fs::canonicalize(existing) {
            return missing
                .iter()
                .rev()
                .fold(real, |path, part| path.join(part));
        }
        match (existing.parent(), existing.file_name()) {
            (Some(parent), Some(name)) => {
                missing.push(name.to_os_string());
                existing = parent;
            }
            _ => return lexical,
        }
    }
}

/// Whether `path` is `base` or inside it, letter case aside: macOS does not
/// tell `.claude` and `.CLAUDE` apart.
fn is_within(path: &Path, base: &Path) -> bool {
    let folded = |path: &Path| -> Vec<String> {
        path.components()
            .map(|part| part.as_os_str().to_string_lossy().to_lowercase())
            .collect()
    };
    folded(path).starts_with(&folded(base))
}

impl TranscriptLocator for ClaudeProjectsTranscriptLocator {
    fn exists_for(&self, claude_session_id: &str, folder: &str) -> bool {
        let (Some(config_dir), Some(file_name)) = (
            self.config_dir.as_deref(),
            Self::transcript_name(claude_session_id),
        ) else {
            return false;
        };
        config_dir
            .join("projects")
            .join(project_of(&normalized(Path::new(folder)).to_string_lossy()))
            .join(file_name)
            .is_file()
    }

    fn is_claude_folder(&self, folder: &str) -> bool {
        let Some(config_dir) = self.config_dir.as_deref() else {
            return false;
        };
        is_within(&normalized(Path::new(folder)), &normalized(config_dir))
    }

    fn exists(&self, claude_session_id: &str) -> bool {
        let Some(config_dir) = self.config_dir.as_deref() else {
            return false;
        };
        let Some(file_name) = Self::transcript_name(claude_session_id) else {
            return false;
        };
        let Ok(projects) = fs::read_dir(config_dir.join("projects")) else {
            return false;
        };
        projects
            .flatten()
            .any(|project| project.path().join(&file_name).is_file())
    }
}

impl ClaudeFolders for ClaudeProjectsTranscriptLocator {
    fn is_claude_folder(&self, folder: &str) -> bool {
        TranscriptLocator::is_claude_folder(self, folder)
    }
}
