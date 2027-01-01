//! What is in a window: buttons, text fields, choices, cards, notices and questions. They look and
//! react the same in every app. `examples/parts.rs` shows each of them in every state.
//!
//! All of them take their colors and their corners from the desktop, tell screen readers what they
//! are (C4), and keep their size in every state (N2). What can't be used now stays in its place, is
//! dimmed, and its tooltip says what is missing (H6).

mod button;
mod card;
mod choice;
mod dialog;
mod field;
mod notice;
mod slider;
mod work;

pub use button::Button;
pub use card::{badge, card, heading, line};
pub use choice::{Check, OneOf};
pub use dialog::Dialog;
pub use field::Field;
pub use notice::Notices;
pub use slider::Slider;
pub use work::{Progress, spinner};

use crate::style;
use egui::{CornerRadius, Galley, Rect, Response, Stroke, StrokeKind, TextStyle, Ui};
use std::sync::Arc;

/// The ring around what has the keyboard. (K6)
fn focus_ring(ui: &Ui, item: &Response, rect: Rect, round: CornerRadius) {
    if item.has_focus() {
        let ring = style::ring(ui.visuals());
        ui.painter()
            .rect_stroke(rect, round, ring, StrokeKind::Inside);
    }
}

/// What can't be used now has no light and no shadow.
fn flat(painter: &egui::Painter, visuals: &egui::Visuals, rect: Rect, round: CornerRadius) {
    painter.rect_filled(rect, round, style::veil(visuals, 0.05));
    let edge = Stroke::new(1.0, style::veil(visuals, 0.16));
    painter.rect_stroke(rect, round, edge, StrokeKind::Inside);
}

/// A line of text. Its color comes when it is painted.
fn text(ui: &Ui, text: &str) -> Arc<Galley> {
    let font = TextStyle::Button.resolve(ui.style());
    ui.painter()
        .layout_no_wrap(text.to_owned(), font, egui::Color32::PLACEHOLDER)
}

#[cfg(test)]
mod tests;
