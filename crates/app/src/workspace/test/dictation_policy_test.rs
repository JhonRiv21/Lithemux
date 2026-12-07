//! PLAN §3F, option A: «Al pulsarlo, el foco pasa a la terminal de ese
//! panel»; from «Edición → Dictar» or its shortcut, the pane in focus.

use lithemux_core::modules::workspace::{Axis, Layout};

use crate::workspace::dictation_policy::{
    Dictation, DictationStep, DictationTarget, dictation_step, dictation_target,
};

/// Two panes side by side: pane 1 shows «left», pane 2 shows «right», and
/// the focus is back on pane 1.
fn two_panes() -> (Layout, u32, u32) {
    let mut layout = Layout::single();
    let left_pane = layout.open("left");
    let right_pane = layout.split(left_pane, Axis::Horizontal).unwrap();
    layout.focus_pane(right_pane);
    layout.open("right");
    layout.focus_pane(left_pane);
    (layout, left_pane, right_pane)
}

fn every_session_runs(_: &str) -> bool {
    true
}

fn into(session: &str) -> DictationTarget {
    DictationTarget::Terminal(session.to_string())
}

// PLAN §3F criterion 2: «el texto cae en el panel del botón», even when
// the focus was on another pane.
#[test]
fn the_button_of_a_pane_dictates_into_that_pane() {
    let (mut layout, _, right_pane) = two_panes();
    let target = dictation_target(&mut layout, Some(right_pane), every_session_runs);
    assert_eq!(target, into("right"));
    assert_eq!(layout.active_pane().id, right_pane);
}

// PLAN §3F: the menu and the shortcut have no pane of their own; the
// text goes where the keyboard was.
#[test]
fn the_menu_dictates_into_the_pane_in_focus() {
    let (mut layout, left_pane, _) = two_panes();
    let target = dictation_target(&mut layout, None, every_session_runs);
    assert_eq!(target, into("left"));
    assert_eq!(layout.active_pane().id, left_pane);
}

// PLAN §3F: the button and the menu take one path. From the pane in focus
// both dictate into its session; from another pane, only the button moves.
#[test]
fn the_button_of_the_pane_in_focus_is_the_same_as_the_menu() {
    let (mut by_menu, left_pane, right_pane) = two_panes();
    let (mut by_button, _, _) = two_panes();
    let from_menu = dictation_target(&mut by_menu, None, every_session_runs);
    let from_button = dictation_target(&mut by_button, Some(left_pane), every_session_runs);
    assert_eq!(from_menu, into("left"));
    assert_eq!(from_button, from_menu);
    assert_eq!(by_button.active_pane().id, by_menu.active_pane().id);
    let (mut elsewhere, _, _) = two_panes();
    assert_ne!(
        dictation_target(&mut elsewhere, Some(right_pane), every_session_runs),
        from_menu
    );
}

// An empty pane has nothing to write into, but its button still takes the
// focus there, as a click on the pane does.
#[test]
fn an_empty_pane_takes_the_focus_and_has_nowhere_to_dictate() {
    let mut layout = Layout::single();
    let full = layout.open("only");
    let empty = layout.split(full, Axis::Vertical).unwrap();
    layout.focus_pane(full);
    assert_eq!(
        dictation_target(&mut layout, Some(empty), every_session_runs),
        DictationTarget::EmptyPane
    );
    assert_eq!(layout.active_pane().id, empty);
}

// A session whose program is not running (starting, ended, failed, open
// elsewhere) has no terminal to take the text, and says so apart from an
// empty pane.
#[test]
fn a_session_without_its_program_running_is_not_dictated_into() {
    let (mut layout, _, right_pane) = two_panes();
    let running = |session: &str| session != "right";
    assert_eq!(
        dictation_target(&mut layout, Some(right_pane), running),
        DictationTarget::NotRunning
    );
    assert_eq!(layout.active_pane().id, right_pane);
}

// A pane that no longer exists (closed while the click was on its way)
// changes nothing and says nothing.
#[test]
fn the_button_of_a_closed_pane_changes_nothing() {
    let (mut layout, left_pane, _) = two_panes();
    assert_eq!(
        dictation_target(&mut layout, Some(99), every_session_runs),
        DictationTarget::NoPane
    );
    assert_eq!(layout.active_pane().id, left_pane);
}

fn nothing_in_progress(_: &str) -> Dictation {
    Dictation::default()
}

const LISTENING: Dictation = Dictation {
    asked: true,
    composing: false,
};

const COMPOSING: Dictation = Dictation {
    asked: false,
    composing: true,
};

// 3F-b: «Si no hay dictado, lo inicia como hoy».
#[test]
fn with_no_dictation_the_button_starts_one_in_its_pane() {
    let (mut layout, _, right_pane) = two_panes();
    let target = dictation_target(&mut layout, Some(right_pane), every_session_runs);
    assert_eq!(
        dictation_step(target, nothing_in_progress),
        DictationStep::Start("right".to_string())
    );
}

// 3F-b: «la app lo pidió y no ha terminado»: the same button stops it,
// without asking macOS to start again.
#[test]
fn the_button_of_the_pane_being_dictated_into_stops_it() {
    let (mut layout, _, right_pane) = two_panes();
    let target = dictation_target(&mut layout, Some(right_pane), every_session_runs);
    let listening_right = |session: &str| {
        if session == "right" {
            LISTENING
        } else {
            Dictation::default()
        }
    };
    assert_eq!(
        dictation_step(target, listening_right),
        DictationStep::Stop("right".to_string())
    );
}

// Audit of 3F-b, 4: text marked without a dictation the app asked for
// (a dead key, an IME, the dictation key of macOS) is not one: the button
// starts a dictation instead of «stopping» it.
#[test]
fn text_being_composed_alone_is_not_a_dictation_in_progress() {
    let (mut layout, left_pane, _) = two_panes();
    let target = dictation_target(&mut layout, Some(left_pane), every_session_runs);
    assert_eq!(
        dictation_step(target, |_| COMPOSING),
        DictationStep::Start("left".to_string())
    );
    assert!(!COMPOSING.in_progress());
    assert!(LISTENING.in_progress());
    assert!(!Dictation::default().in_progress());
}

// 3F-b: «Lo mismo para Editar → Dictar y cmd+alt+M», on the pane in focus.
#[test]
fn the_menu_and_the_shortcut_stop_the_dictation_of_the_pane_in_focus() {
    let (mut layout, _, _) = two_panes();
    let target = dictation_target(&mut layout, None, every_session_runs);
    let listening_left = |session: &str| {
        if session == "left" {
            LISTENING
        } else {
            Dictation::default()
        }
    };
    assert_eq!(
        dictation_step(target, listening_left),
        DictationStep::Stop("left".to_string())
    );
}

// 3F-b: «Solo se ve presionado el botón del panel que está dictando»: a
// dictation in another pane does not make this button stop; this pane
// starts its own, and the other ends as it loses the focus.
#[test]
fn a_dictation_in_another_pane_does_not_stop_this_one() {
    let (mut layout, _, right_pane) = two_panes();
    let target = dictation_target(&mut layout, Some(right_pane), every_session_runs);
    let listening_left = |session: &str| {
        if session == "left" {
            LISTENING
        } else {
            Dictation::default()
        }
    };
    assert_eq!(
        dictation_step(target, listening_left),
        DictationStep::Start("right".to_string())
    );
}

// With nowhere to dictate, the button neither starts nor stops anything.
#[test]
fn nowhere_to_dictate_is_neither_start_nor_stop() {
    for target in [
        DictationTarget::EmptyPane,
        DictationTarget::NotRunning,
        DictationTarget::NoPane,
    ] {
        assert_eq!(
            dictation_step(target.clone(), |_| LISTENING),
            DictationStep::Nowhere(target)
        );
    }
}

// Merge with PLAN §3H: a page on show in the pane is not dictated into, nor
// is the terminal hidden behind it; the button says so, apart from an
// empty pane.
#[test]
fn a_page_on_show_is_not_dictated_into() {
    let (mut layout, left_pane, right_pane) = two_panes();
    layout.open_page(right_pane, "http://localhost:3000");
    layout.focus_pane(left_pane);
    let target = dictation_target(&mut layout, Some(right_pane), every_session_runs);
    assert_eq!(target, DictationTarget::PageOnShow);
    assert_eq!(layout.active_pane().id, right_pane);
    assert_eq!(
        dictation_step(target.clone(), |_| LISTENING),
        DictationStep::Nowhere(target)
    );
}
