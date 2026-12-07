//! The images the app draws, inside the binary (3F-b): nothing is read
//! from the disk while it runs.

use std::borrow::Cow;

use gpui::{AssetSource, SharedString};

/// The dictation button's microphone: a stroke drawing of our own, painted
/// with the text color so it follows the theme.
pub const MICROPHONE: &str = "icons/microphone.svg";

/// The button that closes a pane: a pane with a cross inside, apart from
/// the cross of a tab (3F-d).
pub const CLOSE_PANE: &str = "icons/close-pane.svg";

const EMBEDDED: [(&str, &[u8]); 2] = [
    (
        MICROPHONE,
        include_bytes!("../../assets/icons/microphone.svg"),
    ),
    (
        CLOSE_PANE,
        include_bytes!("../../assets/icons/close-pane.svg"),
    ),
];

pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
        Ok(EMBEDDED
            .iter()
            .find(|(name, _)| *name == path)
            .map(|(_, bytes)| Cow::Borrowed(*bytes)))
    }

    fn list(&self, path: &str) -> gpui::Result<Vec<SharedString>> {
        Ok(EMBEDDED
            .iter()
            .filter(|(name, _)| name.starts_with(path))
            .map(|(name, _)| SharedString::from(*name))
            .collect())
    }
}
