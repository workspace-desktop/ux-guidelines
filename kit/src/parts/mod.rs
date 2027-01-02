//! What is in a window: buttons, text fields, choices, cards, notices and questions. They look and
//! react the same in every app. `examples/parts.rs` shows each of them in every state.
//!
//! All of them take their colors and their corners from the desktop, tell screen readers what they
//! are (C4), and keep their size in every state (N2). What can't be used now stays in its place, is
//! dimmed, and its tooltip says what is missing (H6).

mod about;
mod button;
mod calendar;
mod card;
mod choice;
mod color;
mod day;
mod dialog;
mod field;
mod fold;
mod folder;
mod keys;
mod list;
mod message;
mod notice;
mod number;
mod person;
mod picture;
mod slider;
mod split;
mod thing;
mod work;

pub use about::About;
pub use button::Button;
pub use calendar::{Calendar, Title};
pub use card::{badge, card, heading, line};
pub use choice::{Check, OneOf};
pub use color::PickColor;
pub use day::Day;
pub use dialog::Dialog;
pub use field::Field;
pub use fold::fold;
pub use folder::{Card, Folder};
pub use keys::shortcuts;
pub use list::{Column, Did, List, Order, Picked};
pub use message::{banner, empty, link};
pub use notice::Notices;
pub use number::Number;
pub use person::person;
pub use picture::Picture;
pub use slider::Slider;
pub use split::Split;
pub(crate) use split::{LINE, Moved, handle};
pub use thing::{Doing, How, Thing};
pub use work::{Progress, spinner};

use crate::style;
use egui::text::{LayoutJob, TextWrapping};
use egui::{Context, CornerRadius, Galley, Id, Rect, Response, Stroke, StrokeKind, TextStyle, Ui};
use std::sync::Arc;

/// The ring around what has the keyboard, for what has the background of the window. (K6)
fn focus_ring(ui: &Ui, item: &Response, rect: Rect, round: CornerRadius) {
    if style::has_ring(item) {
        let ring = style::ring(ui.visuals());
        ui.painter()
            .rect_stroke(rect, round, ring, StrokeKind::Inside);
    }
}

/// The same a little outside of `rect`, for what has a color of its own. The ring couldn't always be
/// seen on that.
fn ring_around(ui: &Ui, item: &Response, rect: Rect, round: CornerRadius) {
    let outer = match round == CornerRadius::ZERO {
        true => round,
        false => round + CornerRadius::same(3),
    };
    focus_ring(ui, item, rect.expand(3.0), outer);
}

/// Screen readers say "selected" for what is chosen in a list. egui would tell them that it is a
/// checkbox with a check mark. Call it after [`Response::widget_info`].
pub(crate) fn tell_chosen(item: &Response, is_chosen: bool) {
    item.ctx.accesskit_node_builder(item.id, |node| {
        node.clear_toggled();
        node.set_selected(is_chosen);
    });
}

/// Something with this name keeps its ID when other things come and go before it. If the same name
/// is there again, such as in a second card, that gets another ID.
pub(crate) fn own_id(ui: &Ui, name: &str) -> Id {
    let id = ui.make_persistent_id(name);
    let (uses, pass) = (id.with("uses"), ui.ctx().cumulative_pass_nr());
    let count = ui.data_mut(|d| {
        let before = d.get_temp::<(u64, u32)>(uses);
        let count = before.map_or(0, |(at, count)| if at == pass { count + 1 } else { 0 });
        d.insert_temp(uses, (pass, count));
        count
    });
    if count == 0 { id } else { id.with(count) }
}

/// What a part remembers, and the frame in which it did.
#[derive(Clone)]
pub(crate) struct Kept<T>(u64, T);

/// What a part remembers from the frame before. If it wasn't there then, it starts afresh.
pub(crate) fn kept<T: Clone + Send + Sync + 'static>(ctx: &Context, id: Id) -> Option<T> {
    let Kept(at, value) = ctx.data(|d| d.get_temp::<Kept<T>>(id))?;
    (at + 1 >= ctx.cumulative_frame_nr()).then_some(value)
}

pub(crate) fn keep<T: Clone + Send + Sync + 'static>(ctx: &Context, id: Id, value: T) {
    let now = ctx.cumulative_frame_nr();
    ctx.data_mut(|d| d.insert_temp(id, Kept(now, value)));
}

/// How wide something can be here, or in a row of its own if it can go to the next one.
fn room(ui: &Ui) -> f32 {
    let width = match ui.layout().main_wrap {
        true => ui.max_rect().width(),
        false => ui.available_width(),
    };
    width.max(60.0)
}

/// What can't be used now has no light and no shadow.
fn flat(painter: &egui::Painter, visuals: &egui::Visuals, rect: Rect, round: CornerRadius) {
    painter.rect_filled(rect, round, style::veil(visuals, 0.05));
    let edge = Stroke::new(1.0, style::veil(visuals, 0.16));
    painter.rect_stroke(rect, round, edge, StrokeKind::Inside);
}

/// From 0 to 1. Nothing if it isn't a number, such as for 0 of 0 bytes.
fn known_part(part: Option<f32>) -> Option<f32> {
    let part = part.filter(|part| part.is_finite());
    part.map(|part| part.clamp(0.0, 1.0))
}

/// Text that goes on in the next line if it is wider than that.
fn lines(ui: &Ui, text: &str, width: f32) -> Arc<Galley> {
    let font = TextStyle::Button.resolve(ui.style());
    ui.painter()
        .layout(text.to_owned(), font, egui::Color32::PLACEHOLDER, width)
}

/// A line of text that ends with three dots if it is wider than that.
pub(crate) fn short(ui: &Ui, text: &str, width: f32) -> Arc<Galley> {
    let font = TextStyle::Button.resolve(ui.style());
    let color = egui::Color32::PLACEHOLDER;
    let mut job = LayoutJob::simple_singleline(text.to_owned(), font, color);
    job.wrap = TextWrapping::truncate_at_width(width.max(0.0));
    ui.painter().layout_job(job)
}

/// A line of text. Its color comes when it is painted.
fn text(ui: &Ui, text: &str) -> Arc<Galley> {
    let font = TextStyle::Button.resolve(ui.style());
    ui.painter()
        .layout_no_wrap(text.to_owned(), font, egui::Color32::PLACEHOLDER)
}

/// Whether the last thing that somebody used was the keyboard. After a click, a ring somewhere else
/// would only be in the way. Call it in each frame.
pub(crate) fn uses_keys(ctx: &Context) -> bool {
    use egui::Event;
    let id = Id::unique("kit-uses-keys");
    let last = ctx.input(|i| {
        let mut all = i.events.iter().rev();
        all.find_map(|event| match event {
            Event::PointerButton { .. } => Some(false),
            Event::Key { pressed: true, .. } => Some(true),
            _ => None,
        })
    });
    if let Some(last) = last {
        ctx.data_mut(|d| d.insert_temp(id, last));
    }
    last.unwrap_or_else(|| ctx.data(|d| d.get_temp(id)).unwrap_or(true))
}

#[cfg(test)]
mod tests;
