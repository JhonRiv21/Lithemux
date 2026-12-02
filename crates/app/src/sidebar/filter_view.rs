//! The top of the sidebar (PLAN §3.8): the filter by state, each choice
//! with its number, and the search by name.

use std::rc::Rc;

use gpui::{
    Action, AnyElement, App, Context, Entity, Focusable, Stateful, Window, div, prelude::*, px, rgb,
};
use lithemux_core::modules::session::FilterCounts;
use lithemux_core::modules::settings::{SettingKey, SidebarFilter};

use super::card_view::id_of;
use super::filter::filtered;
use super::keyboard_order::first_shown;
use super::menu::MenuCommand;
use super::tree::Tree;
use super::view::Sidebar;
use crate::i18n::Texts;
use crate::text_field::{TextField, TextFieldEvent};
use crate::theme;
use crate::workspace::shortcuts::{
    self, ClosePane, CloseTab, NewTerminal, NextPane, NextTab, PreviousPane, PreviousTab, ShowTab1,
    ShowTab2, ShowTab3, ShowTab4, ShowTab5, ShowTab6, ShowTab7, ShowTab8, ShowTab9, SplitDown,
    SplitRight,
};

/// Each action, from the search to the workspace.
macro_rules! hand_to_the_workspace {
    ($root:expr, $cx:expr, $($action:ident),+ $(,)?) => {
        $root$(.on_action($cx.listener(|this, action: &$action, window, cx| {
            this.hand_to_the_workspace(action, window, cx);
        })))+
    };
}

const FILTERS: [(SidebarFilter, &str); 3] = [
    (SidebarFilter::All, "sidebar.filter_all"),
    (SidebarFilter::Active, "sidebar.filter_active"),
    (SidebarFilter::Inactive, "sidebar.filter_inactive"),
];

fn count_of(counts: FilterCounts, filter: SidebarFilter) -> usize {
    match filter {
        SidebarFilter::All => counts.all,
        SidebarFilter::Active => counts.active,
        SidebarFilter::Inactive => counts.inactive,
    }
}

impl Sidebar {
    /// The search, made once with the sidebar. What is typed filters at
    /// every key; Esc empties it and gives the keyboard back.
    pub(super) fn search_field(
        texts: &Rc<Texts>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<TextField> {
        let field = cx.new(|cx| TextField::new("", texts.get("sidebar.search"), cx));
        cx.subscribe_in(
            &field,
            window,
            |this, field, event, window, cx| match event {
                TextFieldEvent::Cancelled => {
                    field.update(cx, |field, cx| field.set_text("", cx));
                    this.give_back_the_keyboard(window, cx);
                }
                // The first session shown, as Enter in the palette; the
                // workspace takes the keyboard with it.
                TextFieldEvent::Submitted => {
                    if let Some(id) = first_shown(&this.shown_tree(cx)) {
                        this.run(MenuCommand::Open(id), window, cx);
                        this.give_back_the_keyboard(window, cx);
                    }
                }
            },
        )
        .detach();
        cx.observe(&field, |this, field, cx| {
            let text = field.read(cx).text();
            if text != this.search_text {
                this.search_text = text.to_string();
                cx.notify();
            }
        })
        .detach();
        field
    }

    /// cmd+f: the keyboard goes to the search, a menu that was open
    /// closed first.
    pub fn focus_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.menu = None;
        window.focus(&self.search.focus_handle(cx), cx);
        cx.notify();
    }

    /// The sidebar as it is shown: what the filter and the search leave.
    pub fn shown_tree(&self, cx: &App) -> Tree {
        let live = self.live.read(cx);
        filtered(
            &live.tree(),
            live.preferences().sidebar_filter,
            &self.search_text,
        )
    }

    /// Neither a filter nor a search: the sidebar shows every session.
    pub(super) fn is_unfiltered(&self, cx: &App) -> bool {
        self.search_text.trim().is_empty()
            && self.live.read(cx).preferences().sidebar_filter == SidebarFilter::All
    }

    pub(super) fn render_filters(
        &self,
        counts: FilterCounts,
        chosen: SidebarFilter,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let choices = FILTERS.map(|(filter, label)| {
            self.filter_choice(
                filter,
                label,
                count_of(counts, filter),
                filter == chosen,
                cx,
            )
        });
        div()
            .flex()
            .flex_col()
            .flex_none()
            .gap_1()
            .p_2()
            .border_b_1()
            .border_color(rgb(theme::colors().border))
            .child(div().flex().gap_1().children(choices))
            .child(self.search_box(cx))
            .into_any_element()
    }

    /// The search, where the shortcuts of the workspace keep working: they
    /// are handed to it as if its keyboard had them.
    fn search_box(&self, cx: &mut Context<Self>) -> gpui::Div {
        let search = div()
            .key_context(shortcuts::CONTEXT)
            .child(self.search.clone());
        hand_to_the_workspace!(
            search,
            cx,
            NewTerminal,
            SplitRight,
            SplitDown,
            CloseTab,
            ClosePane,
            NextPane,
            PreviousPane,
            NextTab,
            PreviousTab,
            ShowTab1,
            ShowTab2,
            ShowTab3,
            ShowTab4,
            ShowTab5,
            ShowTab6,
            ShowTab7,
            ShowTab8,
            ShowTab9
        )
    }

    fn hand_to_the_workspace(
        &mut self,
        action: &dyn Action,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let workspace = self.workspace.read(cx).focus_handle(cx);
        workspace.dispatch_action(action, window, cx);
    }

    fn filter_choice(
        &self,
        filter: SidebarFilter,
        label: &str,
        count: usize,
        is_chosen: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<gpui::Div> {
        let colors = theme::colors();
        div()
            .id(id_of("filter", filter.as_str()))
            .flex()
            .flex_1()
            .justify_center()
            .gap_1()
            .py(px(2.0))
            .rounded_sm()
            .text_xs()
            .bg(rgb(if is_chosen {
                colors.surface_active
            } else {
                colors.sidebar
            }))
            .text_color(rgb(if is_chosen {
                colors.text
            } else {
                colors.text_muted
            }))
            .hover(|style| style.bg(rgb(theme::colors().surface_hover)))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.live.update(cx, |live, cx| {
                    live.set_setting(SettingKey::SidebarFilter, filter.as_str(), cx);
                });
            }))
            .child(self.texts.get(label))
            .child(
                div()
                    .text_color(rgb(colors.text_faint))
                    .child(count.to_string()),
            )
    }
}
