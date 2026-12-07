//! The buttons of a pane's bar drawn with an icon (PLAN §3F): the
//! microphone, which starts the dictation and, while it listens, looks
//! pressed and stops it (3F-b); and the one that closes the pane (3F-d).

use gpui::{Context, MouseButton, SharedString, Stateful, div, prelude::*, px, rgb, svg};

use super::dictation::Dictate;
use super::tab_view::id_of;
use super::view::Workspace;
use crate::app_shell::assets::{CLOSE_PANE, MICROPHONE};
use crate::theme;

impl Workspace {
    /// What every icon button has: its place, its size and its tooltip.
    fn icon_button(
        &self,
        pane_id: u32,
        name: &'static str,
        label_key: &str,
    ) -> Stateful<gpui::Div> {
        div()
            .id(id_of("button", pane_id, name))
            .group(group_of(name))
            .flex()
            .items_center()
            .justify_center()
            .flex_none()
            .w(px(26.0))
            .h(px(22.0))
            .rounded_sm()
            .tooltip(crate::app_shell::tooltip::over_pages(
                self.texts.get(label_key),
            ))
    }

    pub(super) fn dictation_button(
        &self,
        pane_id: u32,
        cx: &mut Context<Self>,
    ) -> Stateful<gpui::Div> {
        let colors = theme::colors();
        let pressed = colors.pressed();
        let dictating = self.is_dictating_in_pane(pane_id, cx);
        let label = if dictating {
            "workspace.stop_dictation"
        } else {
            "workspace.dictate"
        };
        let button = self
            .icon_button(pane_id, "dictate", label)
            // Pressed while it listens, the same with the pointer away.
            .when(dictating, |button| {
                button
                    .bg(rgb(pressed.background))
                    .border_1()
                    .border_color(rgb(pressed.edge))
            })
            .when(!dictating, |button| {
                button.hover(|style| style.bg(rgb(colors.surface_active)))
            })
            // The terminal keeps the keyboard: losing it would end the
            // dictation before the click says whether to stop it.
            .on_mouse_down(MouseButton::Left, |_, window, _| {
                window.prevent_default();
            })
            .on_click(move |_, window, cx| {
                let pane = Some(pane_id);
                window.dispatch_action(Box::new(Dictate { pane }), cx);
            });
        let icon = icon(
            MICROPHONE,
            if dictating {
                pressed.icon
            } else {
                colors.text_muted
            },
        );
        button.child(if dictating {
            icon
        } else {
            icon.group_hover(group_of("dictate"), |style| {
                style.text_color(rgb(colors.text))
            })
        })
    }

    /// Does what «Close Pane» and cmd+shift+w do (3F-d).
    pub(super) fn close_pane_button(
        &self,
        pane_id: u32,
        cx: &mut Context<Self>,
    ) -> Stateful<gpui::Div> {
        let colors = theme::colors();
        self.icon_button(pane_id, "close-pane", "workspace.close_pane")
            .hover(|style| style.bg(rgb(colors.surface_active)))
            .on_click(cx.listener(move |this, _, window, cx| {
                this.close_pane(pane_id, window, cx);
            }))
            .child(
                icon(CLOSE_PANE, colors.text_muted).group_hover(group_of("close-pane"), |style| {
                    style.text_color(rgb(colors.text))
                }),
            )
    }
}

/// Keeps the close button apart from the others and from a tab's cross.
pub(super) fn divider() -> gpui::Div {
    div()
        .flex_none()
        .w(px(1.0))
        .h(px(14.0))
        .mx_1()
        .bg(rgb(theme::colors().border))
}

fn icon(path: &'static str, color: u32) -> gpui::Svg {
    svg()
        .path(path)
        .size(px(16.0))
        .flex_none()
        .text_color(rgb(color))
}

fn group_of(name: &'static str) -> SharedString {
    SharedString::from(format!("icon-button-{name}"))
}
