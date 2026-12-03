//! PLAN §3H: what a page may say to the app. Any script of the page can
//! post these, so only these two are taken, and nothing else.

use crate::message::{Hands, Message, heard, message_of};

#[test]
fn a_click_and_the_tab_keys_are_understood() {
    assert_eq!(message_of("click"), Some(Message::Click));
    for digit in 1..=9 {
        let key = format!("cmd-{digit}");
        assert_eq!(message_of(&format!("key:{key}")), Some(Message::Key(key)));
    }
}

#[test]
fn anything_else_a_page_posts_is_ignored() {
    for text in [
        "",
        "Click",
        "click ",
        "key:cmd-0",
        "key:cmd-10",
        "key:cmd-w",
        "key:cmd-q",
        "key:ctrl-1",
        "key:",
        "open:file:///etc/passwd",
        "key:cmd-١",
    ] {
        assert_eq!(message_of(text), None, "{text:?}");
    }
}

// Audit of 3H: a script can post «click» or «key:cmd-1» whenever it wants.
// AppKit says whether a mouse button, or the command key, is down at that
// moment: without it, the message is not the user's.
#[test]
fn a_message_counts_only_with_the_hand_that_makes_it() {
    let nothing = Hands::default();
    let button = Hands {
        button_down: true,
        ..Hands::default()
    };
    let command = Hands {
        command_down: true,
        ..Hands::default()
    };
    assert_eq!(heard("click", nothing), None);
    assert_eq!(heard("click", command), None);
    assert_eq!(heard("click", button), Some(Message::Click));
    assert_eq!(heard("key:cmd-1", nothing), None);
    assert_eq!(heard("key:cmd-1", button), None);
    assert_eq!(
        heard("key:cmd-1", command),
        Some(Message::Key("cmd-1".into()))
    );
    assert_eq!(heard("key:cmd-0", command), None);
}
