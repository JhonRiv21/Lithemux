use std::path::PathBuf;

use crate::platform::paths::fs_error::FsError;
use crate::platform::store::error::StoreError;

#[derive(Debug, thiserror::Error)]
#[error(
    "invalid slug \"{0}\": use lowercase letters, digits and hyphens, without a leading or trailing hyphen"
)]
pub struct InvalidSlug(pub String);

#[derive(Debug, thiserror::Error)]
pub enum CategoryError {
    #[error(transparent)]
    InvalidSlug(#[from] InvalidSlug),

    #[error("category \"{0}\" already exists")]
    AlreadyExists(String),

    #[error("a category needs a name")]
    EmptyName,

    #[error("category \"{0}\" not found")]
    NotFound(String),

    #[error("{0} is not an existing directory")]
    NotADirectory(PathBuf),

    #[error(
        "{0} is inside Claude Code's own folder, which is not a working folder: choose the folder you work in"
    )]
    ClaudeFolder(String),

    #[error(transparent)]
    Store(#[from] StoreError),

    #[error(transparent)]
    Fs(#[from] FsError),
}
