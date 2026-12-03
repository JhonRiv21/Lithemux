//! What a page says to the app through WebKit's message handler, and the
//! script that says it. Any script of the page can post the same messages,
//! so the app checks each one against what it can see (PLAN §3H).

/// Runs in every frame, iframes included, so a click anywhere in the page
/// is told; listening on `window` with capture, before the page's own
/// handlers. It speaks to WebKit's handler directly: `window.ipc` is only
/// defined in the main frame.
pub const TELL_THE_APP: &str = r#"
(() => {
  const tell = (message) => window.webkit.messageHandlers.ipc.postMessage(message);
  window.addEventListener('mousedown', () => tell('click'), true);
  window.addEventListener('keydown', (event) => {
    if (!event.metaKey || event.ctrlKey || event.altKey || event.shiftKey) return;
    if (!/^[1-9]$/.test(event.key)) return;
    event.preventDefault();
    event.stopPropagation();
    tell('key:cmd-' + event.key);
  }, true);
})();
"#;

/// What a message of the page asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Message {
    Click,
    /// `cmd-1` … `cmd-9`.
    Key(String),
}

/// Anything else a page posts is ignored.
pub fn message_of(text: &str) -> Option<Message> {
    if text == "click" {
        return Some(Message::Click);
    }
    let key = text.strip_prefix("key:")?;
    let digit = key.strip_prefix("cmd-")?;
    let is_a_tab = digit.len() == 1 && ('1'..='9').contains(&digit.chars().next()?);
    is_a_tab.then(|| Message::Key(key.to_string()))
}

/// What AppKit sees of the user when a message arrives.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Hands {
    pub button_down: bool,
    pub command_down: bool,
}

/// A message the user's hand made: a click while a mouse button is down,
/// a shortcut while the command key is (audit of 3H). A script posting
/// either by itself is not heard.
pub fn heard(text: &str, hands: Hands) -> Option<Message> {
    match message_of(text)? {
        Message::Click if hands.button_down => Some(Message::Click),
        Message::Key(key) if hands.command_down => Some(Message::Key(key)),
        _ => None,
    }
}
