//! The gpui clipboard, as `clipboard_paste` reads it (3F-e).

use gpui::{ClipboardEntry, ClipboardItem};

use super::clipboard_paste::ClipboardContents;

/// A copied file comes as its path, which is text.
pub fn clipboard_contents(item: Option<&ClipboardItem>) -> ClipboardContents {
    let Some(item) = item else {
        return ClipboardContents::default();
    };
    ClipboardContents {
        text: item.text(),
        image: item
            .entries()
            .iter()
            .any(|entry| matches!(entry, ClipboardEntry::Image(_))),
    }
}
