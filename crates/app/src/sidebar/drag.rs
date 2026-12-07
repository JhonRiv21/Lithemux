//! What travels with the pointer while a card or a category is dragged to
//! another place of its list.

use gpui::{Context, IntoElement, Render, SharedString, Window, div, prelude::*, rgb};

use super::drop_policy::Dragged;
use crate::theme;

#[derive(Clone)]
pub(super) struct CardDrag {
    pub session_id: String,
    pub title: SharedString,
    pub category_id: String,
    pub is_pinned: bool,
}

impl CardDrag {
    pub fn dragged(&self) -> Dragged<'_> {
        Dragged {
            category_id: &self.category_id,
            is_pinned: self.is_pinned,
        }
    }
}

#[derive(Clone)]
pub(super) struct CategoryDrag {
    pub category_id: String,
    pub name: SharedString,
}

fn label(text: SharedString) -> impl IntoElement {
    div()
        .px_2()
        .py_1()
        .rounded_sm()
        .bg(rgb(theme::colors().surface_active))
        .text_sm()
        .text_color(rgb(theme::colors().text))
        .child(text)
}

impl Render for CardDrag {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        label(self.title.clone())
    }
}

impl Render for CategoryDrag {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        label(self.name.clone())
    }
}
