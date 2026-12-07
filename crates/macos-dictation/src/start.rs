//! The single place of this crate allowed to use `unsafe` (D-71): sending an
//! action through AppKit's responder chain is an `unsafe fn` in
//! `objc2-app-kit`.

use objc2::MainThreadMarker;
use objc2::runtime::Sel;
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
pub fn start_dictation() -> bool {
    send_to_the_responder_chain(sel!(startDictation:))
}

/// Asks macOS to stop listening (D-71, 3F-b). `stopDictation:` is the
/// action `NSApplication` answers next to `startDictation:`; like it, it is
/// not in the public headers, and the answer says whether something took it.
pub fn stop_dictation() -> bool {
    send_to_the_responder_chain(sel!(stopDictation:))
}

#[allow(unsafe_code)]
fn send_to_the_responder_chain(action: Sel) -> bool {
    let Some(mtm) = MainThreadMarker::new() else {
        return false;
    };
    let application = NSApplication::sharedApplication(mtm);
    // SAFETY: `action` is one of the two dictation selectors above, which
    // take a sender; no target means the responder chain chooses it, and no
    // sender is what the menu entry of macOS sends too. `mtm` proves this
    // runs on the main thread.
    unsafe { application.sendAction_to_from(action, None, None) }
}
