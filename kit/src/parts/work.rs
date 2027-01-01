use super::text;
use crate::icon;
use crate::look::look;
use crate::style::{self, Kind, accent, dim, mark};
use egui::{Align2, Color32, Pos2, Rect, Role, Sense, Shape, Stroke, Ui, WidgetInfo, pos2, vec2};
use std::f32::consts::TAU;
use std::time::Duration;

/// How often something that moves is drawn again. More would only use power.
const FRAME: Duration = Duration::from_millis(33);

/// A part of a ring that goes round. Without animations, an hourglass that stands still. (C5)
pub(super) fn turn(ui: &Ui, middle: Pos2, radius: f32, color: Color32) {
    let painter = ui.painter();
    if look(ui.ctx()).is_calm {
        let slot = Rect::from_center_size(middle, vec2(1.0, 1.0));
        return icon::WAIT.paint(painter, slot, 2.0 * radius + 2.0, color);
    }
    ui.ctx().request_repaint_after(FRAME);
    let from = (ui.input(|i| i.time) % 1.0) as f32 * TAU;
    let point = |n: usize| {
        let angle = from + n as f32 / 24.0 * TAU * 0.7;
        middle + radius * vec2(angle.cos(), angle.sin())
    };
    painter.circle_stroke(middle, radius, Stroke::new(2.0, color.gamma_multiply(0.25)));
    let line = (0..=24).map(point).collect();
    painter.add(Shape::line(line, Stroke::new(2.0, color)));
}

/// Something is still running, and nobody knows for how long. `what` is such as "Reading the
/// folder". (Q6)
pub fn spinner(ui: &mut Ui, what: &str) {
    let name = text(ui, what);
    let size = vec2(20.0 + 8.0 + name.size().x, 28.0);
    let (rect, item) = ui.allocate_exact_size(size, Sense::hover());
    item.widget_info(|| WidgetInfo::labeled(Role::ProgressIndicator, true, what));
    turn(
        ui,
        pos2(rect.left() + 10.0, rect.center().y),
        7.0,
        accent(ui.visuals()),
    );
    let at = Align2::RIGHT_CENTER.anchor_size(rect.right_center(), name.size());
    ui.painter().galley(at.min, name, ui.visuals().text_color());
}

/// A bar for something that takes a while. (Q6)
#[must_use = "it is only there after `show`"]
pub struct Progress<'a> {
    what: &'a str,
    part: Option<f32>,
    kind: Kind,
}

impl<'a> Progress<'a> {
    /// `what` is such as "Copying 3 files", and `part` goes from 0 to 1. Nothing means that nobody
    /// knows how far it is.
    pub fn new(what: &'a str, part: impl Into<Option<f32>>) -> Self {
        Self {
            what,
            part: part.into().map(|part| part.clamp(0.0, 1.0)),
            kind: Kind::Accent,
        }
    }

    /// Such as red for something that failed. The text has to say it too. (C1)
    pub fn kind(mut self, kind: Kind) -> Self {
        self.kind = kind;
        self
    }

    /// It is as wide as there is room.
    pub fn show(self, ui: &mut Ui) {
        const BAR: f32 = 8.0;
        let size = vec2(ui.available_width(), 20.0 + BAR + 4.0);
        let (rect, item) = ui.allocate_exact_size(size, Sense::hover());
        item.widget_info(|| WidgetInfo {
            value: self.part.map(|part| f64::from(part * 100.0).round()),
            ..WidgetInfo::labeled(Role::ProgressIndicator, true, self.what)
        });
        let (painter, visuals) = (ui.painter(), ui.visuals());
        let color = style::color(visuals, self.kind);
        let (what, far) = (
            text(ui, self.what),
            text(
                ui,
                &self
                    .part
                    .map_or(String::new(), |part| format!("{:.0}%", part * 100.0)),
            ),
        );
        let far_at = pos2(rect.right() - far.size().x, rect.top());
        painter.galley(rect.min, what, visuals.text_color());
        painter.galley(far_at, far, dim(visuals));
        let bar = Rect::from_min_max(pos2(rect.left(), rect.bottom() - BAR - 2.0), rect.max)
            .with_max_y(rect.bottom() - 2.0);
        let round = style::round(ui.ctx(), BAR / 2.0);
        style::hollow(painter, visuals, bar, round, Some(mark(visuals, 0.3)));
        let full = match self.part {
            Some(part) => bar.with_max_x(bar.left() + part * bar.width()),
            // (without animations, the text says that something is running)
            None if look(ui.ctx()).is_calm => return,
            None => {
                ui.ctx().request_repaint_after(FRAME);
                let wave = ((ui.input(|i| i.time) * 2.2).sin() as f32 + 1.0) / 2.0;
                let width = bar.width() * 0.3;
                let left = bar.left() + wave * (bar.width() - width);
                Rect::from_min_size(pos2(left, bar.top()), vec2(width, BAR))
            }
        };
        if full.width() >= 1.0 {
            painter.rect_filled(full, round, color);
            let light = full.shrink(1.0).with_max_y(full.top() + 3.0);
            painter.rect_filled(light, round, Color32::from_white_alpha(50));
        }
    }
}
