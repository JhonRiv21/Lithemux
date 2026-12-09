//! Mouse and wheel on the view: focus on click, the left button reported to
//! a program that asked for the mouse (3F-e), the local selection, the
//! click that moves the cursor in the prompt and scrolling.

use std::time::Duration;

use gpui::{
    Context, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point, ScrollEvent,
    Window,
};

use super::cell_of::cell_of;
use super::pointer_state::{DOUBLE_CLICK_WAIT_MS, Pointer, Press, Pressed, Released};
use super::session::{GridPoint, SelectionKind};
use super::view::TerminalView;
use super::wheel::{WheelAction, wheel_action};

impl TerminalView {
    fn cell_at(&self, position: Point<Pixels>) -> Option<GridPoint> {
        let placement = self.placement?;
        let offset = (
            f32::from(position.x - placement.bounds.origin.x),
            f32::from(position.y - placement.bounds.origin.y),
        );
        let cell = (
            f32::from(placement.cell.width),
            f32::from(placement.cell.height),
        );
        let size = self.session.size();
        Some(cell_of(offset, cell, (size.columns, size.lines)))
    }

    pub(super) fn on_mouse_down(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let focusing = event.first_mouse || !self.focus_handle.is_focused(window);
        window.focus(&self.focus_handle, cx);
        let Some(at) = self.cell_at(event.position) else {
            return;
        };
        let press = Press {
            cell: cell(at),
            count: event.click_count,
            shift: event.modifiers.shift,
            modifiers: event.modifiers.modified(),
            focusing,
        };
        // The focusing click too: Claude Code expects it (D-83).
        if let Pressed::Report(bytes) = self
            .pointer
            .button_down(self.session.modes().pointer, press)
        {
            self.session.clear_selection();
            self.selecting = false;
            self.write_report(bytes);
            cx.notify();
            return;
        }
        let kind = match event.click_count {
            0 | 1 => SelectionKind::Cells,
            2 => SelectionKind::Words,
            _ => SelectionKind::Lines,
        };
        self.session.start_selection(kind, at);
        self.selecting = true;
        cx.notify();
    }

    pub(super) fn on_mouse_move(
        &mut self,
        event: &MouseMoveEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(at) = self.cell_at(event.position) else {
            return;
        };
        if self.selecting {
            if event.pressed_button == Some(MouseButton::Left) {
                self.session.extend_selection(at);
                cx.notify();
            }
            return;
        }
        let button = match event.pressed_button {
            Some(MouseButton::Left) => Pointer::Held,
            _ => Pointer::Free,
        };
        let modes = self.session.modes().pointer;
        // Nothing on screen changed: no repaint.
        if let Some(bytes) = self.pointer.motion(modes, button, cell(at)) {
            self.write_report(bytes);
        }
    }

    pub(super) fn on_mouse_up(
        &mut self,
        event: &MouseUpEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(at) = self.cell_at(event.position) else {
            return;
        };
        self.selecting = false;
        // A click without a drag leaves an empty selection behind.
        let dragged = self.session.selected_text().is_some();
        let modes = self.session.modes().pointer;
        match self
            .pointer
            .release(modes, cell(at), dragged, self.is_composing())
        {
            Released::Report(bytes) => self.write_report(bytes),
            Released::Local { arrows } => {
                if !dragged {
                    self.session.clear_selection();
                }
                if let Some(token) = arrows {
                    self.wait_for_a_second_click(token, cx);
                }
            }
        }
        cx.notify();
    }

    /// The button came up outside the view: a press the program got still
    /// needs its release, and a local selection ends where it is.
    pub(super) fn on_mouse_up_out(
        &mut self,
        event: &MouseUpEvent,
        _: &mut Window,
        _: &mut Context<Self>,
    ) {
        self.selecting = false;
        if let Some(at) = self.cell_at(event.position) {
            let modes = self.session.modes().pointer;
            if let Some(bytes) = self.pointer.release_outside(modes, cell(at)) {
                self.write_report(bytes);
            }
        }
    }

    fn write_report(&mut self, bytes: Vec<u8>) {
        if !bytes.is_empty() {
            self.session.write(bytes);
        }
    }

    /// The arrows of a single click go out once no second click came in
    /// time: a double or triple click only selects (audit of 3F-e, 1).
    fn wait_for_a_second_click(&mut self, token: u64, cx: &mut Context<Self>) {
        let wait = Duration::from_millis(DOUBLE_CLICK_WAIT_MS);
        self.arrows_wait = Some(cx.spawn(async move |view, cx| {
            cx.background_executor().timer(wait).await;
            let _ = view.update(cx, |view, cx| {
                if let Some((column, line)) = view.pointer.arrows_due(token) {
                    let at = GridPoint {
                        line,
                        column,
                        right_half: false,
                    };
                    view.move_the_cursor_to(at, cx);
                }
            });
        }));
    }

    /// ← or → until the cursor reaches the click, if it is in the prompt.
    fn move_the_cursor_to(&mut self, at: GridPoint, cx: &mut Context<Self>) {
        if let Some(arrows) = self.session.arrows_to(at) {
            self.send(arrows, cx);
        }
    }

    /// Never keys (3F-c): a mouse report if the program asked for one, the
    /// scrollback on the normal screen, nothing on the alternate one.
    pub(super) fn on_scroll(
        &mut self,
        event: &ScrollEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(placement) = self.placement else {
            return;
        };
        let cell_height = f32::from(placement.cell.height);
        let moved = f32::from(event.delta.pixel_delta(placement.cell.height).y);
        let total = self.wheel_remainder + moved / cell_height;
        let lines = total.trunc();
        self.wheel_remainder = total - lines;
        let cell = self
            .cell_at(event.position)
            .map_or((0, 0), |at| (at.column, at.line));
        match wheel_action(lines as i32, self.session.modes().wheel, cell) {
            WheelAction::Scrollback(lines) => self.session.scroll(lines),
            WheelAction::Report(bytes) => self.session.write(bytes),
            WheelAction::Nothing => return,
        }
        cx.notify();
    }
}

/// A cell as column and line, as reports name it.
fn cell(at: GridPoint) -> (usize, usize) {
    (at.column, at.line)
}
