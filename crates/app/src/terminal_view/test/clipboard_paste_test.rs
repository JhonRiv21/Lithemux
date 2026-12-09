//! 3F-e, D: «cmd+v pega imágenes». An image alone sends ctrl+v, which
//! Claude Code answers by reading the clipboard; any text is pasted as
//! always; an empty clipboard sends nothing.

use std::path::PathBuf;

use gpui::{ClipboardEntry, ClipboardItem, ExternalPaths, Image, ImageFormat};

use crate::terminal_view::clipboard_paste::{
    CTRL_V, ClipboardContents, PasteAction, Pasting, paste_action,
};
use crate::terminal_view::clipboard_read::clipboard_contents;
use crate::terminal_view::keys::{KeyModes, KeyModifiers, KeyPress, key_bytes};

fn image(format: ImageFormat) -> ClipboardEntry {
    ClipboardEntry::Image(Image::from_bytes(format, vec![1, 2, 3]))
}

fn text(text: &str) -> ClipboardEntry {
    ClipboardItem::new_string(text.to_string()).entries()[0].clone()
}

/// cmd+v in a Claude Code session.
fn action(entries: Vec<ClipboardEntry>) -> PasteAction {
    paste_action(
        clipboard_contents(Some(&ClipboardItem { entries })),
        Pasting::IntoClaude,
    )
}

#[test]
fn an_image_alone_is_attached_with_ctrl_v() {
    for format in [ImageFormat::Png, ImageFormat::Tiff] {
        assert_eq!(action(vec![image(format)]), PasteAction::AttachImage);
    }
}

#[test]
fn empty_text_beside_an_image_is_no_text() {
    let contents = ClipboardContents {
        text: Some(String::new()),
        image: true,
    };
    assert_eq!(
        paste_action(contents, Pasting::IntoClaude),
        PasteAction::AttachImage
    );
}

#[test]
fn text_with_an_image_is_pasted_as_text() {
    assert_eq!(
        action(vec![text("captura.png"), image(ImageFormat::Png)]),
        PasteAction::Text("captura.png".into())
    );
}

#[test]
fn text_alone_is_pasted_as_always() {
    assert_eq!(action(vec![text("hola")]), PasteAction::Text("hola".into()));
}

#[test]
fn a_file_copied_in_finder_pastes_its_path() {
    let paths = ExternalPaths(vec![PathBuf::from("/tmp/captura.png")].into());
    assert_eq!(
        action(vec![ClipboardEntry::ExternalPaths(paths)]),
        PasteAction::Text("/tmp/captura.png".into())
    );
}

#[test]
fn an_empty_clipboard_sends_nothing() {
    assert_eq!(
        paste_action(clipboard_contents(None), Pasting::IntoClaude),
        PasteAction::Nothing
    );
    assert_eq!(action(Vec::new()), PasteAction::Nothing);
    assert_eq!(action(vec![text("")]), PasteAction::Nothing);
    assert_eq!(
        paste_action(ClipboardContents::default(), Pasting::IntoClaude),
        PasteAction::Nothing
    );
}

// Audit of 3F-e, 10: in a shell, 0x16 is zsh's quoted-insert; an image
// alone pastes nothing there, and text pastes as always.
#[test]
fn in_a_shell_an_image_alone_sends_nothing() {
    let image_alone = ClipboardContents {
        text: None,
        image: true,
    };
    assert_eq!(
        paste_action(image_alone, Pasting::IntoShell),
        PasteAction::Nothing
    );
    let text = ClipboardContents {
        text: Some("ls".into()),
        image: true,
    };
    assert_eq!(
        paste_action(text, Pasting::IntoShell),
        PasteAction::Text("ls".into())
    );
}

#[test]
fn ctrl_v_is_the_byte_claude_code_reads_an_image_with() {
    let press = KeyPress {
        key: "v",
        modifiers: KeyModifiers {
            control: true,
            ..KeyModifiers::default()
        },
    };
    assert_eq!(key_bytes(press, KeyModes::default()), Some(vec![CTRL_V]));
}
