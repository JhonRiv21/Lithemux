//! What cmd+v pastes (3F-e, D-83). Claude Code reads an image from the
//! clipboard itself when it gets ctrl+v, so a clipboard with an image and
//! no text sends that key to a Claude Code session. Without gpui.

/// What ctrl+v sends: the key Claude Code reads an image with.
pub const CTRL_V: u8 = 0x16;

/// What the clipboard holds, as cmd+v needs to know it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ClipboardContents {
    pub text: Option<String>,
    pub image: bool,
}

/// What the session runs, as cmd+v needs to know it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Pasting {
    IntoClaude,
    /// A shell, or a session whose profile is unknown.
    #[default]
    IntoShell,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PasteAction {
    /// Pasted as always, bracketed if the program asked.
    Text(String),
    /// ctrl+v, alone and never bracketed.
    AttachImage,
    Nothing,
}

/// Text wins, even with an image: a file copied in Finder brings its name.
/// An image alone goes only to Claude Code: in zsh, ctrl+v is
/// quoted-insert (audit of 3F-e, 10).
pub fn paste_action(contents: ClipboardContents, into: Pasting) -> PasteAction {
    match contents.text.filter(|text| !text.is_empty()) {
        Some(text) => PasteAction::Text(text),
        None if contents.image && into == Pasting::IntoClaude => PasteAction::AttachImage,
        None => PasteAction::Nothing,
    }
}
