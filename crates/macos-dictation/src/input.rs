//! The input method's side of a composition (D-71, 3F-b). When the app
//! confirms text the system was still composing, the system has to let go
//! of it too, or it finishes it again in whatever has the keyboard next.

use objc2::MainThreadMarker;
use objc2_app_kit::NSTextInputContext;

/// Tells the input method of the view that has the keyboard to drop the
/// text it was composing, as a text view does when a click confirms it.
/// False off the main thread or with no input context.
pub fn discard_marked_text() -> bool {
    let Some(mtm) = MainThreadMarker::new() else {
        return false;
    };
    let Some(context) = NSTextInputContext::currentInputContext(mtm) else {
        return false;
    };
    context.discardMarkedText();
    true
}
