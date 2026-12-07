//! 3F-b and 3F-d: the icons are SVG inside the binary; the app reads none
//! from the disk while it runs.

use gpui::AssetSource;

use crate::app_shell::assets::{Assets, CLOSE_PANE, MICROPHONE};

#[test]
fn the_icons_of_the_pane_bar_are_embedded_svg() {
    for path in [MICROPHONE, CLOSE_PANE] {
        let bytes = Assets.load(path).unwrap().expect(path);
        let text = std::str::from_utf8(&bytes).unwrap();
        assert!(text.trim_start().starts_with("<svg"), "{path}");
        assert!(text.contains("viewBox"), "{path}");
    }
}

#[test]
fn a_path_that_is_not_embedded_is_not_found() {
    assert!(Assets.load("icons/nothing.svg").unwrap().is_none());
    assert!(Assets.load("../Cargo.toml").unwrap().is_none());
}

#[test]
fn the_embedded_icons_are_listed() {
    let listed = Assets.list("icons/").unwrap();
    assert!(listed.iter().any(|path| path.as_ref() == MICROPHONE));
    assert!(listed.iter().any(|path| path.as_ref() == CLOSE_PANE));
}
