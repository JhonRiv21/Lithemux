use crate::terminal_view::composition::Composition;

// PLAN §1.2 test 2: ´ + a = á
#[test]
fn a_dead_key_sends_nothing_until_the_letter_completes_it() {
    let mut composition = Composition::default();
    composition.mark("´");
    assert_eq!(composition.marked(), "´");

    let sent = composition.commit(None, "á");
    assert_eq!(sent, "á".as_bytes());
    assert_eq!(composition.marked(), "");
}

// PLAN §1.2 test 2
#[test]
fn spanish_characters_are_sent_as_utf8() {
    let mut composition = Composition::default();
    for text in ["ñ", "¿", "¡", "Ñ", "ü"] {
        assert_eq!(composition.commit(None, text), text.as_bytes());
    }
}

// PLAN §1.2 test 2: holding a vowel types it, and choosing an accent from the
// menu replaces the letter already sent.
#[test]
fn the_accent_menu_replaces_the_letter_it_was_opened_on() {
    let mut composition = Composition::default();
    assert_eq!(composition.commit(None, "a"), b"a");

    let sent = composition.commit(Some(0..1), "á");
    let mut expected = vec![0x7f];
    expected.extend_from_slice("á".as_bytes());
    assert_eq!(sent, expected);
}

// PLAN §1.2 test 2
#[test]
fn an_abandoned_composition_sends_nothing() {
    let mut composition = Composition::default();
    composition.mark("´");
    composition.unmark();
    assert_eq!(composition.marked(), "");
    assert_eq!(composition.marked_range_utf16(), None);
    assert_eq!(composition.commit(None, ""), b"");
}

// PLAN §1.2 test 2: once another key went to the program, the letter typed
// before it is no longer the menu's to delete.
#[test]
fn nothing_is_erased_after_a_key_that_is_not_text() {
    let mut composition = Composition::default();
    composition.commit(None, "a");
    composition.reset();
    assert_eq!(composition.commit(Some(0..1), "á"), "á".as_bytes());
}

// PLAN §1.2 test 2: the system addresses text in UTF-16 units.
#[test]
fn the_text_being_composed_is_reported_in_utf16_units() {
    let mut composition = Composition::default();
    composition.commit(None, "😀");
    composition.mark("´");
    assert_eq!(composition.document(), "😀´");
    assert_eq!(composition.marked_range_utf16(), Some(2..3));
    assert_eq!(composition.cursor_utf16(), 3);
}

// PLAN §2.0 point 20: the very first composition of a view that just got the
// focus, in the shapes macOS may deliver it, is one accented letter
#[test]
fn the_first_dead_key_of_a_fresh_view_composes_like_any_other() {
    for replaced in [None, Some(0..1)] {
        let mut composition = Composition::default();
        assert_eq!(composition.marked_range_utf16(), None);

        composition.mark("´");
        assert_eq!(composition.marked_range_utf16(), Some(0..1));
        assert_eq!(composition.document(), "´");

        assert_eq!(composition.commit(replaced, "á"), "á".as_bytes());
        assert_eq!(composition.marked_range_utf16(), None);
    }
}

// PLAN §2.0 point 20: the same right after text typed without composing
#[test]
fn a_dead_key_after_plain_text_erases_nothing_that_was_sent() {
    let mut composition = Composition::default();
    composition.commit(None, "l");
    composition.mark("´");
    assert_eq!(composition.marked_range_utf16(), Some(1..2));

    assert_eq!(composition.commit(Some(1..2), "á"), "á".as_bytes());
}

// PLAN §3F: the dictation of macOS writes as an IME does. What it shows
// while the person speaks is marked text, and none of it reaches the
// program until the system gives the final text.
#[test]
fn provisional_dictation_reaches_the_program_only_once_final() {
    let mut composition = Composition::default();
    for heard in ["revisa", "revisa el", "revisa el diseño"] {
        composition.mark(heard);
        assert_eq!(composition.marked(), heard);
    }
    let sent = composition.commit(None, "Revisa el diseño, por favor.");
    assert_eq!(sent, "Revisa el diseño, por favor.".as_bytes());
}

// PLAN §3F: «Nunca se manda Enter por su cuenta: Jhon revisa y envía.»
// Saying «nueva línea» gives a line break, and in a shell or in Claude
// Code that would send what is written.
#[test]
fn a_dictated_line_break_never_reaches_the_program_as_enter() {
    let mut composition = Composition::default();
    for text in [
        "hola\n",
        "hola\r",
        "hola\r\nmundo",
        "\u{2028}",
        "uno\u{2029}dos",
    ] {
        let sent = composition.commit(None, text);
        assert!(
            !sent.iter().any(|byte| *byte == b'\n' || *byte == b'\r'),
            "{text:?} -> {sent:?}"
        );
        assert!(!String::from_utf8_lossy(&sent).contains(['\u{2028}', '\u{2029}']));
    }
    assert_eq!(composition.commit(None, "hola\nmundo"), b"hola mundo");
    // A tab would ask the shell to complete what is written.
    assert_eq!(composition.commit(None, "ls\t"), b"ls ");
}
