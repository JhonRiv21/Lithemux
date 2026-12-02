//! The single place of this crate allowed to use `unsafe` (D-71): sending an
//! action through AppKit's responder chain is an `unsafe fn` in
//! `objc2-app-kit`.

use objc2::MainThreadMarker;
use objc2::sel;
use objc2_app_kit::NSApplication;

/// Asks macOS to start dictating into what has the keyboard. False when
/// nothing took the request: off the main thread, or no part of the app
/// or of the system answers to it.
///
/// `startDictation:` is the action of the «Start Dictation…» entry that
/// macOS adds to Edit menus. Sent with no target, it goes up from the view
/// that has the keyboard to the application, as that entry does, and the
/// answer says whether something took it, instead of failing on a method
/// that is not there.
#[allow(unsafe_code)]
pub fn start_dictation() -> bool {
    let Some(mtm) = MainThreadMarker::new() else {
        return false;
    };
    let application = NSApplication::sharedApplication(mtm);
    // SAFETY: `startDictation:` is a valid selector; no target means the
    // responder chain chooses it, and no sender is what the menu entry of
    // macOS sends too. `mtm` proves this runs on the main thread.
    unsafe { application.sendAction_to_from(sel!(startDictation:), None, None) }
}
