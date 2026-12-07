//! A dictation into this terminal (PLAN §3F, D-71): whether the app asked
//! macOS to dictate here and has not seen it end, and how it ends without
//! losing what was said.

use std::cell::RefCell;
use std::time::{Duration, Instant};

use gpui::{Context, EventEmitter, Task};

use super::echo_guard::EchoGuard;
use super::view::TerminalView;

/// How often a dictation the app asked for is checked for a silence.
const CHECK_THE_SILENCE_EVERY: Duration = Duration::from_secs(2);

/// After the system was told to stop, what it still has marked is
/// confirmed this much later: what it gives as final comes first.
const CONFIRM_WHAT_IS_LEFT_AFTER: Duration = Duration::from_millis(150);

thread_local! {
    /// What the last terminal to lose the focus confirmed: the terminal
    /// that gets it sees it (audit of 3F-b, 3b).
    static ECHOES: RefCell<EchoGuard> = RefCell::new(EchoGuard::default());
}

/// The terminal started or stopped dictating, or dropped what it was
/// composing: the dictation button of its pane changes.
pub struct DictationChanged;

impl EventEmitter<DictationChanged> for TerminalView {}

impl TerminalView {
    /// The app asked macOS to dictate here, and no end has been seen.
    pub fn asked_to_dictate(&self) -> bool {
        self.listening.is_on()
    }

    /// The input method has text marked here: a dictation that the system
    /// started too.
    pub fn is_composing(&self) -> bool {
        self.composition.is_composing()
    }

    /// The app is about to ask macOS to dictate here. Returns the token
    /// the deferred start checks before it asks.
    pub fn listen(&mut self, cx: &mut Context<Self>) -> u64 {
        let was = self.is_dictating();
        let token = self.listening.start(Instant::now());
        self.silence_watch = Some(Self::watch_the_silence(cx));
        self.tell_if_changed(was, cx);
        token
    }

    /// The start that gave `token` is still wanted: no stop came first.
    pub fn still_listening(&self, token: u64) -> bool {
        self.listening.is_current(token)
    }

    /// Something saw the dictation end: macOS refused to start it, it
    /// confirmed what it composed, or Esc reached the terminal.
    pub fn dictation_ended(&mut self, cx: &mut Context<Self>) {
        let was = self.is_dictating();
        self.end_listening();
        self.tell_if_changed(was, cx);
    }

    /// The button, the menu or the shortcut stop the dictation; the focus
    /// stays. The system stops and lets go first, so what it gives as final
    /// comes in its normal way, once; what it still has marked a moment
    /// later is confirmed here (audit of 3F-b, 3a).
    pub fn stop_dictating(&mut self, cx: &mut Context<Self>) {
        let was = self.is_dictating();
        self.end_listening();
        self.tell_if_changed(was, cx);
        cx.spawn(async move |view, cx| {
            stop_and_let_go();
            cx.background_executor()
                .timer(CONFIRM_WHAT_IS_LEFT_AFTER)
                .await;
            let _ = view.update(cx, |view, cx| {
                let bytes = view.composition.confirm();
                view.send(bytes, cx);
            });
        })
        .detach();
    }

    /// There is one text input client per window: what was being composed
    /// here is confirmed here, and the system lets go of it, instead of
    /// finishing it in whatever has the focus next; if it still does, that
    /// terminal drops the repeat. A dictation the app asked for ends with
    /// the focus; one started with the key of macOS does not (D-71).
    pub(super) fn lost_the_keyboard(&mut self, cx: &mut Context<Self>) {
        if let Some(stop) = self.confirm_on_leaving(cx) {
            // Outside every borrow of gpui: the input method may call the
            // view back at once (D-71).
            cx.spawn(async move |_, _| let_go_of_the_dictation(stop))
                .detach();
        }
    }

    /// What was being composed is confirmed here, and a dictation the app
    /// asked for ends. Returns whether the system must still be told to let
    /// go (and to stop, when true); the caller does it outside every borrow
    /// of gpui, before anything else takes the keyboard.
    pub fn confirm_on_leaving(&mut self, cx: &mut Context<Self>) -> Option<bool> {
        let was = self.is_dictating();
        let stop = self.listening.is_on();
        let had_marked = self.composition.is_composing();
        let bytes = self.composition.confirm();
        let confirmed = String::from_utf8_lossy(&bytes).into_owned();
        ECHOES.with(|echoes| {
            echoes
                .borrow_mut()
                .confirmed_on_blur(&confirmed, Instant::now())
        });
        self.send(bytes, cx);
        self.end_listening();
        self.tell_if_changed(was, cx);
        (had_marked || stop).then_some(stop)
    }

    /// The terminal goes off screen (its tab closed, its session gone or
    /// started again): as when it loses the focus.
    pub fn leave(&mut self, cx: &mut Context<Self>) {
        if self.listening.is_on() || self.composition.is_composing() {
            self.lost_the_keyboard(cx);
        }
    }

    /// Whether a final text the system gives here is written: not a repeat
    /// of what a blur just confirmed, unless this terminal composed it.
    pub(super) fn writes_final_text(&self, text: &str) -> bool {
        let composing = self.composition.is_composing();
        ECHOES.with(|echoes| echoes.borrow_mut().writes(text, composing, Instant::now()))
    }

    /// Something that is not text went to the program, or a paste, or ⌫
    /// over a selection: what was being composed is dropped, and the
    /// system is told so (audit of 3F-b, 5).
    pub(super) fn reset_the_composition(&mut self, cx: &mut Context<Self>) {
        let had_marked = self.composition.is_composing();
        self.composition.reset();
        if had_marked {
            cx.spawn(async move |_, _| let_go_of_the_dictation(false))
                .detach();
            cx.emit(DictationChanged);
        }
    }

    pub(super) fn end_listening(&mut self) {
        self.listening.end();
        self.silence_watch = None;
    }

    /// macOS stops after a silence without telling the app: the watch
    /// ends the dictation too, and itself with it.
    fn watch_the_silence(cx: &mut Context<Self>) -> Task<()> {
        cx.spawn(async move |view, cx| {
            loop {
                cx.background_executor()
                    .timer(CHECK_THE_SILENCE_EVERY)
                    .await;
                let on = view.update(cx, |view, cx| {
                    let was = view.is_dictating();
                    let composing = view.composition.is_composing();
                    if view.listening.end_if_quiet(Instant::now(), composing) {
                        view.tell_if_changed(was, cx);
                    }
                    view.listening.is_on()
                });
                if !matches!(on, Ok(true)) {
                    return;
                }
            }
        })
    }

    /// What the button of the pane shows: only a dictation the app asked
    /// for (audit of 3F-b, 4).
    pub(super) fn is_dictating(&self) -> bool {
        self.listening.is_on()
    }

    pub(super) fn tell_if_changed(&self, was: bool, cx: &mut Context<Self>) {
        if was != self.is_dictating() {
            cx.emit(DictationChanged);
        }
    }
}

/// The button's order: stop listening, then drop what is marked.
#[cfg(target_os = "macos")]
fn stop_and_let_go() {
    lithemux_macos_dictation::start::stop_dictation();
    lithemux_macos_dictation::input::discard_marked_text();
}

/// The blur's order: what is marked was written already; drop it, then
/// stop if the app asked for the dictation.
#[cfg(target_os = "macos")]
pub fn let_go_of_the_dictation(stop: bool) {
    lithemux_macos_dictation::input::discard_marked_text();
    if stop {
        lithemux_macos_dictation::start::stop_dictation();
    }
}

#[cfg(not(target_os = "macos"))]
fn stop_and_let_go() {}

#[cfg(not(target_os = "macos"))]
pub fn let_go_of_the_dictation(_: bool) {}
