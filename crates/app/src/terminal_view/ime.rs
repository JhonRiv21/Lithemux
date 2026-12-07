//! The view as a text input client, so dead keys, the accent menu and IMEs
//! work. The "document" the system sees is only what is being composed.

use std::ops::Range;

use gpui::{Bounds, Context, EntityInputHandler, Pixels, Point, UTF16Selection, Window, point};

use super::ime_log::{size_of, trace};
use super::view::TerminalView;

impl EntityInputHandler for TerminalView {
    fn text_for_range(
        &mut self,
        range_utf16: Range<usize>,
        adjusted_range: &mut Option<Range<usize>>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<String> {
        let units: Vec<u16> = self.composition.document().encode_utf16().collect();
        let end = range_utf16.end.min(units.len());
        let start = range_utf16.start.min(end);
        adjusted_range.replace(start..end);
        let text = String::from_utf16_lossy(&units[start..end]);
        trace(format_args!(
            "text_for_range {range_utf16:?} -> {}",
            size_of(&text)
        ));
        Some(text)
    }

    fn selected_text_range(
        &mut self,
        _: bool,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        let cursor = self.composition.cursor_utf16();
        trace(format_args!("selected_text_range -> {cursor}"));
        Some(UTF16Selection {
            range: cursor..cursor,
            reversed: false,
        })
    }

    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> {
        let marked = self.composition.marked_range_utf16();
        trace(format_args!("marked_text_range -> {marked:?}"));
        marked
    }

    fn unmark_text(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        trace(format_args!(
            "unmark_text (composing {})",
            size_of(self.composition.marked())
        ));
        // `unmarkText` accepts the marked text as it stands: it is written,
        // and it is the system's confirmation of a dictation (D-71, 3F-b).
        let was = self.is_dictating();
        let bytes = self.composition.confirm();
        if !bytes.is_empty() {
            self.end_listening();
        }
        self.send(bytes, cx);
        self.tell_if_changed(was, cx);
        cx.notify();
    }

    fn replace_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        text: &str,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let composing = size_of(self.composition.marked());
        if !self.writes_final_text(text) {
            trace(format_args!(
                "replace_text_in_range {range_utf16:?} {} -> dropped, a blur confirmed it",
                size_of(text)
            ));
            return;
        }
        let was = self.is_dictating();
        // The final text of what the system composed: a dictation ends so.
        if self.composition.is_composing() {
            self.end_listening();
        }
        let bytes = self.composition.commit(range_utf16.clone(), text);
        trace(format_args!(
            "replace_text_in_range {range_utf16:?} {} (composing {composing}) -> {} bytes sent",
            size_of(text),
            bytes.len()
        ));
        self.send(bytes, cx);
        self.tell_if_changed(was, cx);
        cx.notify();
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        selected_utf16: Option<Range<usize>>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        trace(format_args!(
            "replace_and_mark_text_in_range {range_utf16:?} {} selected {selected_utf16:?}",
            size_of(new_text)
        ));
        let was = self.is_dictating();
        self.composition.mark(new_text);
        self.listening.heard(std::time::Instant::now());
        self.tell_if_changed(was, cx);
        cx.notify();
    }

    // Where the system places the accent menu and the IME candidates.
    fn bounds_for_range(
        &mut self,
        _: Range<usize>,
        element_bounds: Bounds<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let placement = self.placement?;
        let cursor = placement.cursor?;
        Some(Bounds::new(
            point(
                element_bounds.origin.x + placement.cell.width * cursor.column as f32,
                element_bounds.origin.y + placement.cell.height * cursor.line as f32,
            ),
            placement.cell,
        ))
    }

    fn character_index_for_point(
        &mut self,
        _: Point<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<usize> {
        None
    }
}
