use super::{focus_ring, text};
use crate::style::{self, Kind, Lift, dim, mark, off, veil};
use crate::tip::Tip;
use egui::{EventFilter, Key, Rect, Sense, Stroke, Ui, WidgetInfo, pos2, vec2};
use std::ops::RangeInclusive;

/// A number between two others that people choose by feel, such as a volume. For an exact one, use a
/// [`super::Field`].
#[must_use = "it is only there after `show`"]
pub struct Slider<'a> {
    name: &'a str,
    value: &'a mut f64,
    range: RangeInclusive<f64>,
    step: f64,
    unit: &'a str,
    missing: Option<&'a str>,
}

impl<'a> Slider<'a> {
    pub fn new(name: &'a str, value: &'a mut f64, range: RangeInclusive<f64>) -> Self {
        Self {
            name,
            value,
            range,
            step: 1.0,
            unit: "",
            missing: None,
        }
    }

    /// How far an arrow key goes, 1 otherwise. There is nothing between two steps.
    pub fn step(mut self, step: f64) -> Self {
        self.step = step;
        self
    }

    /// What is after the number, such as "%" or " px".
    pub fn unit(mut self, unit: &'a str) -> Self {
        self.unit = unit;
        self
    }

    /// See [`super::Button::needs`].
    pub fn needs(mut self, has: bool, missing: &'a str) -> Self {
        self.missing = (!has).then_some(missing);
        self
    }

    /// Returns whether the person changed it.
    pub fn show(self, ui: &mut Ui) -> bool {
        const HANDLE: f32 = 18.0;
        let (can_run, before) = (self.missing.is_none(), *self.value);
        let size = vec2(ui.available_width().min(320.0), 18.0 + 28.0);
        let (rect, item) = ui.allocate_exact_size(size, Sense::hover());
        let hit = rect.with_min_y(rect.top() + 18.0);
        let item = ui.interact(hit, item.id.with("slider"), Sense::click_and_drag());
        let way = hit.x_range().shrink(HANDLE / 2.0);
        let (from, to) = (*self.range.start(), *self.range.end());
        let mut value = *self.value;
        if can_run {
            let is_held = item.is_pointer_button_down_on() || item.clicked();
            if let Some(at) = item.interact_pointer_pos().filter(|_| is_held) {
                let part = ((at.x - way.min) / way.span()).clamp(0.0, 1.0);
                value = from + f64::from(part) * (to - from);
            }
            value += f64::from(steps(ui, &item)) * self.step;
            if value != before {
                value = from + ((value - from) / self.step).round() * self.step;
            }
            *self.value = value.clamp(from, to);
        }
        let value = *self.value;
        item.widget_info(|| WidgetInfo::slider(can_run, value, self.name));

        let (painter, visuals) = (ui.painter(), ui.visuals());
        let (color, weak) = match can_run {
            true => (visuals.text_color(), dim(visuals)),
            false => (off(visuals), off(visuals)),
        };
        // (as many digits as a step has)
        let digits = (0..4).find(|n| (self.step * 10f64.powi(*n)).fract().abs() < 1e-6);
        let digits = digits.unwrap_or(4) as usize;
        let number = text(ui, &format!("{value:.digits$}{}", self.unit));
        painter.galley(rect.min, text(ui, self.name), weak);
        let at = pos2(rect.right() - number.size().x, rect.top());
        painter.galley(at, number, color);

        let middle = hit.center().y;
        let bar = Rect::from_x_y_ranges(hit.x_range(), middle - 3.0..=middle + 3.0);
        let round = style::round(ui.ctx(), 3.0);
        style::hollow(painter, visuals, bar, round, Some(mark(visuals, 0.35)));
        let part = ((value - from) / (to - from)).clamp(0.0, 1.0) as f32;
        let x = way.min + part * way.span();
        if can_run {
            let full = bar.with_max_x(x);
            painter.rect_filled(full, round, style::accent(visuals));
        }
        let handle = Rect::from_center_size(pos2(x, middle), vec2(HANDLE, HANDLE));
        let round = egui::CornerRadius::same((HANDLE / 2.0) as u8);
        if can_run {
            let lift = match item.dragged() {
                // (it stays under the pointer, and doesn't go into the surface)
                true => Lift::Over,
                false => Lift::of(&item),
            };
            let lift = if lift == Lift::Down { Lift::Over } else { lift };
            style::block(painter, visuals, handle, round, Kind::Plain, lift);
            let edge = Stroke::new(1.5, style::accent(visuals));
            painter.circle_stroke(handle.center(), HANDLE / 2.0 - 0.75, edge);
        } else {
            painter.rect_filled(handle, round, visuals.window_fill);
            let edge = Stroke::new(1.0, veil(visuals, 0.35));
            painter.circle_stroke(handle.center(), HANDLE / 2.0 - 0.5, edge);
        }
        focus_ring(ui, &item, handle.expand(4.0), egui::CornerRadius::same(13));
        if let Some(missing) = self.missing {
            item.tip(missing);
        }
        *self.value != before
    }
}

/// What the keyboard and screen readers did, in steps.
fn steps(ui: &Ui, item: &egui::Response) -> i32 {
    use egui::accesskit::Action;
    let asked = |action| ui.input(|i| i.num_accesskit_action_requests(item.id, action)) as i32;
    let mut steps = asked(Action::Increment) - asked(Action::Decrement);
    if item.has_focus() {
        let arrows = EventFilter {
            horizontal_arrows: true,
            vertical_arrows: true,
            ..Default::default()
        };
        ui.memory_mut(|m| m.set_focus_lock_filter(item.id, arrows));
        let count = |key| ui.input(|i| i.num_presses(key)) as i32;
        steps += count(Key::ArrowRight) + count(Key::ArrowUp);
        steps -= count(Key::ArrowLeft) + count(Key::ArrowDown);
    }
    steps
}
