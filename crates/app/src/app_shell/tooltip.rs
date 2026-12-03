//! A small label next to the pointer, for the buttons that are only a sign.

use std::cell::RefCell;

use gpui::{
    AnyView, App, Context, IntoElement, Render, SharedString, Window, div, prelude::*, rgb,
};

use crate::theme;

struct Tooltip(SharedString);

/// Which tooltip that can fall over a page is on screen, by frames
/// (PLAN §3H). One counts while its view lives and was drawn in the frame
/// before: a view gpui never lets go of stops counting as soon as it is
/// not drawn, so nothing can keep the pages hidden.
#[derive(Debug, Default)]
pub struct TooltipWatch {
    frame: u64,
    /// The frame it was last drawn in, and where the pointer was.
    drawn: Option<(u64, (f64, f64))>,
    alive: usize,
}

impl TooltipWatch {
    /// A frame of the main window starts: where the tooltip drawn in the
    /// frame before is, if one was.
    pub fn new_frame(&mut self) -> Option<(f64, f64)> {
        let before = self.frame;
        self.frame += 1;
        let (frame, pointer) = self.drawn?;
        (self.alive > 0 && frame == before).then_some(pointer)
    }

    /// A tooltip was drawn in this frame. True the first time, for the
    /// window to draw once more and hide the page under it.
    pub fn drawn(&mut self, pointer: (f64, f64)) -> bool {
        let first = self.drawn.is_none_or(|(frame, _)| frame + 1 < self.frame);
        self.drawn = Some((self.frame, pointer));
        first
    }

    pub fn made(&mut self) {
        self.alive += 1;
    }

    pub fn gone(&mut self) {
        self.alive = self.alive.saturating_sub(1);
        if self.alive == 0 {
            self.drawn = None;
        }
    }
}

thread_local! {
    static WATCH: RefCell<TooltipWatch> = RefCell::new(TooltipWatch::default());
}

/// A tooltip that can fall over a page, watched while it is on screen: a
/// page is drawn over gpui and would hide it (PLAN §3H).
struct OverPages(Tooltip);

impl OverPages {
    fn new(label: SharedString) -> Self {
        WATCH.with(|watch| watch.borrow_mut().made());
        OverPages(Tooltip(label))
    }
}

impl Drop for OverPages {
    fn drop(&mut self) {
        WATCH.with(|watch| watch.borrow_mut().gone());
    }
}

impl Render for OverPages {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let pointer = window.mouse_position();
        let pointer = (f64::from(pointer.x), f64::from(pointer.y));
        if WATCH.with(|watch| watch.borrow_mut().drawn(pointer)) {
            window.request_animation_frame();
        }
        label_of(&self.0.0, window, cx)
    }
}

/// Called once per frame of the main window: where the pointer was under a
/// tooltip of the workspace in the frame before, if one is on screen.
pub fn tooltip_over_the_pages() -> Option<(f64, f64)> {
    WATCH.with(|watch| watch.borrow_mut().new_frame())
}

fn label_of<T>(label: &SharedString, _: &mut Window, _: &mut Context<T>) -> gpui::Div {
    div()
        .px_2()
        .py_1()
        .rounded_sm()
        .bg(rgb(theme::colors().surface_active))
        .border_1()
        .border_color(rgb(theme::colors().border))
        .text_xs()
        .text_color(rgb(theme::colors().text))
        .child(label.clone())
}

impl Render for Tooltip {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        label_of(&self.0, window, cx)
    }
}

/// For `.tooltip(...)`.
pub fn text(label: String) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    let label = SharedString::from(label);
    move |_, cx| cx.new(|_| Tooltip(label.clone())).into()
}

/// For `.tooltip(...)` on what sits next to a page: the tab bar and the bar
/// of the page.
pub fn over_pages(label: String) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    let label = SharedString::from(label);
    move |_, cx| cx.new(|_| OverPages::new(label.clone())).into()
}
