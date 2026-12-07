//! Mouse and wheel on the view: selection, focus on click and scrolling.

use gpui::{
    Context, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point, ScrollEvent,
    Window,
};

use super::cell_of::cell_of;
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
        window.focus(&self.focus_handle, cx);
        let Some(at) = self.cell_at(event.position) else {
            return;
        };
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
        if !self.selecting || event.pressed_button != Some(MouseButton::Left) {
            return;
        }
        if let Some(to) = self.cell_at(event.position) {
            self.session.extend_selection(to);
            cx.notify();
        }
    }

    pub(super) fn on_mouse_up(&mut self, _: &MouseUpEvent, _: &mut Window, cx: &mut Context<Self>) {
        self.selecting = false;
        // A click without a drag leaves an empty selection behind.
        if self.session.selected_text().is_none() {
            self.session.clear_selection();
        }
        cx.notify();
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
