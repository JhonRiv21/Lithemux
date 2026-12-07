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

// PLAN §1.2 test 2: an input method that takes back what it was
// composing (it marks nothing) leaves nothing to send.
#[test]
fn a_composition_the_input_method_takes_back_sends_nothing() {
    let mut composition = Composition::default();
    composition.mark("´");
    composition.mark("");
    assert!(!composition.is_composing());
    assert_eq!(composition.marked_range_utf16(), None);
    assert_eq!(composition.confirm(), b"");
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

// 3F-b: «al pulsar el mismo botón para detenerlo se borra lo que dijo».
// Losing the focus with text marked confirms it, as AppKit's `unmarkText`
// does: its bytes go to the program, once, and it is no longer marked.
#[test]
fn losing_the_focus_with_dictated_text_marked_keeps_it() {
    let mut composition = Composition::default();
    composition.mark("revisa el diseño, por favor");
    let sent = composition.confirm();
    assert_eq!(sent, "revisa el diseño, por favor".as_bytes());
    assert!(!composition.is_composing());
    assert_eq!(composition.marked_range_utf16(), None);
    assert_eq!(composition.confirm(), b"", "confirmed twice");
}

// 3F-b: what is confirmed this way follows the rules of the final text:
// a dictated line break never reaches the program as Enter.
#[test]
fn confirmed_text_never_carries_a_line_break() {
    let mut composition = Composition::default();
    composition.mark("hola\nmundo\r");
    assert_eq!(composition.confirm(), b"hola mundo ");
}

// 3F-b and its audit, 1: the system giving the same text as final over the
// range it had marked sends nothing: it is already written.
#[test]
fn the_system_finishing_a_confirmed_dictation_does_not_repeat_it() {
    let mut composition = Composition::default();
    composition.mark("hola");
    assert_eq!(composition.confirm(), b"hola");
    assert_eq!(composition.commit(Some(0..4), "hola"), b"");
}

// Audit of 3F-b, 1: «a» typed, «hola» dictated and stopped with the
// button; macOS then sends the final text over the range it had marked,
// which starts after «a». It reaches the program once.
#[test]
fn the_final_text_after_something_typed_is_not_written_twice() {
    let mut composition = Composition::default();
    assert_eq!(composition.commit(None, "a"), b"a");
    composition.mark("hola");
    assert_eq!(composition.marked_range_utf16(), Some(1..5));
    assert_eq!(composition.confirm(), b"hola");
    assert_eq!(composition.commit(Some(1..5), "hola"), b"");
}

// Audit of 3F-b, 1: continuous dictation, a sentence already final and the
// next one confirmed by the button: the system repeating it sends nothing.
#[test]
fn a_confirmed_sentence_after_a_final_one_is_not_written_twice() {
    let mut composition = Composition::default();
    composition.mark("Frase uno.");
    assert_eq!(composition.commit(None, "Frase uno."), b"Frase uno.");
    composition.mark("frase dos");
    let marked = composition.marked_range_utf16().unwrap();
    assert_eq!(composition.confirm(), b"frase dos");
    assert_eq!(composition.commit(Some(marked), "frase dos"), b"");
}

// Audit of 3F-b, 1: what the system gives over the confirmed range in other
// words replaces what was confirmed.
#[test]
fn a_different_final_text_replaces_the_confirmed_one() {
    let mut composition = Composition::default();
    composition.commit(None, "a");
    composition.mark("ola");
    composition.confirm();
    let mut expected = vec![0x7f; 3];
    expected.extend_from_slice("hola".as_bytes());
    assert_eq!(composition.commit(Some(1..4), "hola"), expected);
}
