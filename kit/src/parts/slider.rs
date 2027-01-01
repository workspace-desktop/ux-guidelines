use super::{focus_ring, own_id, room, text};
use crate::style::{self, Kind, Lift, mark, off, veil};
use crate::tip::Tip;
use egui::accesskit::{Action, ActionData};
use egui::{EventFilter, Key, Rect, Sense, Stroke, Ui, WidgetInfo, pos2, vec2};
use std::ops::RangeInclusive;

/// A number between two others that people choose by feel, such as a volume. For an exact one, use a
/// [`super::Number`].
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
        if !has {
            self.missing.get_or_insert(missing);
        }
        self
    }

    /// Returns whether the person changed it.
    pub fn show(self, ui: &mut Ui) -> bool {
        const HANDLE: f32 = 18.0;
        let id = own_id(ui, self.name);
        let size = vec2(room(ui).min(320.0), 18.0 + 28.0);
        let (_, rect) = ui.allocate_space(size);
        let hit = rect.with_min_y(rect.top() + 18.0);
        let item = ui.interact(hit, id, Sense::click_and_drag());
        let way = hit.x_range().shrink(HANDLE / 2.0);
        let from = *self.range.start();
        // (with nothing between the two, it stays where it is)
        let to = self.range.end().max(from);
        let can_run = self.missing.is_none();
        let grid = Grid {
            from,
            to,
            step: if self.step > 0.0 { self.step } else { 1.0 },
        };
        // An app can have a value that is outside, and it only changes if somebody does something.
        let is_outside = !(from..=to).contains(&*self.value);
        let mut value = match is_outside {
            true => self.value.max(from).min(to),
            false => *self.value,
        };
        let mut does_something = false;
        if can_run {
            let is_held = item.is_pointer_button_down_on() || item.clicked();
            if let Some(at) = item.interact_pointer_pos().filter(|_| is_held) {
                does_something = true;
                let part = ((at.x - way.min) / way.span()).clamp(0.0, 1.0);
                value = grid.nearest(from + f64::from(part) * (to - from));
            }
            if let Some(asked) = asked(ui, &item) {
                does_something = true;
                value = grid.nearest(asked);
            }
            let steps = steps(ui, &item);
            does_something |= steps != 0;
            value = grid.go(value, steps);
        }
        let is_changed = does_something && value != *self.value;
        if is_changed {
            *self.value = value;
        }
        // (as many digits as the steps and the two ends have)
        let digits = digits(from).max(digits(to)).max(digits(grid.step));
        let shown = format!("{value:.digits$}{}", self.unit);
        item.widget_info(|| WidgetInfo {
            current_text_value: Some(shown.clone()),
            ..WidgetInfo::slider(can_run, value, self.name)
        });
        ui.ctx().accesskit_node_builder(item.id, |node| {
            node.set_min_numeric_value(from);
            node.set_max_numeric_value(to);
            node.set_numeric_value_step(grid.step);
            if can_run {
                node.add_action(Action::SetValue);
                node.add_action(Action::Increment);
                node.add_action(Action::Decrement);
            }
        });

        let (painter, visuals) = (ui.painter(), ui.visuals());
        let color = match can_run {
            true => visuals.text_color(),
            false => off(visuals),
        };
        let number = text(ui, &shown);
        painter.galley(rect.min, text(ui, self.name), color);
        let at = pos2(rect.right() - number.size().x, rect.top());
        painter.galley(at, number, color);

        let middle = hit.center().y;
        let bar = Rect::from_x_y_ranges(hit.x_range(), middle - 3.0..=middle + 3.0);
        let round = style::round(ui.ctx(), 3.0);
        style::hollow(painter, visuals, bar, round, Some(mark(visuals, 0.35)));
        let part = match to > from {
            true => ((value - from) / (to - from)).clamp(0.0, 1.0) as f32,
            false => 0.0,
        };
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
        is_changed
    }
}

/// Where a slider can stop: on each step, and at its end.
pub(super) struct Grid {
    pub from: f64,
    pub to: f64,
    pub step: f64,
}

impl Grid {
    pub fn nearest(&self, value: f64) -> f64 {
        let value = value.max(self.from).min(self.to);
        let on_step = self.from + ((value - self.from) / self.step).round() * self.step;
        match on_step > self.to || self.to - value < (value - on_step).abs() {
            true => self.to,
            false => on_step,
        }
    }

    /// `count` steps on from `value`, which doesn't have to be on one.
    pub fn go(&self, value: f64, count: i32) -> f64 {
        let at = (value - self.from) / self.step;
        // (a step isn't always exact in binary numbers)
        let at = match count {
            0 => return value,
            1.. => (at + 1e-6).floor(),
            _ => (at - 1e-6).ceil(),
        };
        let value = self.from + (at + f64::from(count)) * self.step;
        value.max(self.from).min(self.to)
    }
}

/// How many digits this has after the point. More than four are too many to read.
pub(super) fn digits(number: f64) -> usize {
    let is_whole = |n: &i32| {
        let number = number * 10f64.powi(*n);
        (number - number.round()).abs() < 1e-6
    };
    (0..4).find(is_whole).unwrap_or(4) as usize
}

/// The value that a screen reader wants.
fn asked(ui: &Ui, item: &egui::Response) -> Option<f64> {
    ui.input(|i| {
        let all = i.accesskit_action_requests(item.id, Action::SetValue);
        let all = all.filter_map(|request| match request.data {
            Some(ActionData::NumericValue(value)) => Some(value),
            _ => None,
        });
        all.last()
    })
}

/// What the keyboard and screen readers did, in steps.
fn steps(ui: &Ui, item: &egui::Response) -> i32 {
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
