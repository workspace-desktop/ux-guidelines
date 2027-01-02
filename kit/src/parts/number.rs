use super::choice::name_above;
use super::slider::{Grid, digits};
use super::{Field, keep, kept, own_id};
use crate::icon::Icon;
use crate::style::{self, off, raised, veil};
use crate::tip::Tip;
use egui::accesskit::Action;
use egui::{Event, Key, Rect, Role, Sense, Stroke, Ui, WidgetInfo, pos2, vec2};
use egui_phosphor::regular;
use std::ops::RangeInclusive;
use std::time::Duration;

/// How long a button has to be held until it goes on by itself, and how long one step takes then.
const HOLD: f64 = 0.4;
const STEP: f64 = 0.06;

/// An exact number. People write it, or press the buttons for less and more. Those go on while they
/// are held. In the field, the up and down keys do the same.
#[must_use = "it is only there after `show`"]
pub struct Number<'a> {
    name: &'a str,
    value: &'a mut f64,
    range: RangeInclusive<f64>,
    step: f64,
    unit: &'a str,
    width: f32,
    missing: Option<&'a str>,
}

impl<'a> Number<'a> {
    pub fn new(name: &'a str, value: &'a mut f64, range: RangeInclusive<f64>) -> Self {
        Self {
            name,
            value,
            range,
            step: 1.0,
            unit: "",
            width: 150.0,
            missing: None,
        }
    }

    /// How far one press goes, 1 otherwise. People can write what is between two steps.
    pub fn step(mut self, step: f64) -> Self {
        self.step = step;
        self
    }

    /// What is after the number, such as " px".
    pub fn unit(mut self, unit: &'a str) -> Self {
        self.unit = unit;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// See [`super::Button::needs`].
    pub fn needs(mut self, has: bool, missing: &'a str) -> Self {
        if !has {
            self.missing.get_or_insert(missing);
        }
        self
    }

    /// Returns whether the person changed it. What they write counts when they leave the field or
    /// press Enter. If it is no number, the one from before comes back.
    pub fn show(self, ui: &mut Ui) -> bool {
        const BUTTON: f32 = 32.0;
        name_above(ui, self.name);
        let id = own_id(ui, self.name);
        let side = ui.spacing().interact_size.y;
        let width = self.width.min(super::room(ui)).max(2.0 * BUTTON + 50.0);
        let (_, rect) = ui.allocate_space(vec2(width, side));
        let from = *self.range.start();
        let grid = Grid {
            from,
            to: self.range.end().max(from),
            step: if self.step > 0.0 { self.step } else { 1.0 },
        };
        let can_run = self.missing.is_none();
        // (a number that an app has saved can be anything)
        let before = match self.value.is_finite() {
            true => *self.value,
            false => grid.from,
        };
        let shown = write(before, grid.step, self.unit);
        let typed = id.with("typed");
        // (only while somebody writes)
        let mut text = kept::<String>(ui.ctx(), typed).unwrap_or_else(|| shown.clone());
        let mut steps = 0;
        if can_run && ui.memory(|m| m.has_focus(id)) {
            let count = |key| ui.input_mut(|i| i.count_and_consume_key(Default::default(), key));
            steps = count(Key::ArrowUp) as i32 - count(Key::ArrowDown) as i32;
        }
        let end = Rect::from_min_max(pos2(rect.right() - 2.0 * BUTTON, rect.top()), rect.max);
        let mut field = Field::new(self.name, &mut text).id(id);
        if let Some(missing) = self.missing {
            field = field.needs(false, missing);
        }
        field.end = 2.0 * BUTTON - 8.0;
        let around = rect.with_max_x(end.left());
        let edit = field.at(ui, rect, around);
        ui.ctx().accesskit_node_builder(id, |node| {
            node.set_role(Role::SpinButton);
            node.set_numeric_value(before);
            node.set_min_numeric_value(grid.from);
            node.set_max_numeric_value(grid.to);
            if can_run {
                node.add_action(Action::Increment);
                node.add_action(Action::Decrement);
            }
        });
        let asked = |action| ui.input(|i| i.num_accesskit_action_requests(id, action)) as i32;
        steps += asked(Action::Increment) - asked(Action::Decrement);

        let mut value = before;
        let is_done = edit.lost_focus();
        let is_escape = ui.input(|i| i.key_pressed(Key::Escape));
        // (Enter also takes the number that is shown in place of one that can't be)
        let mut does_something =
            is_done && text == shown && ui.input(|i| i.key_pressed(Key::Enter));
        if (is_done || steps != 0)
            && !is_escape
            && text != shown
            && let Some(written) = read(&text, self.unit)
        {
            value = written.clamp(grid.from, grid.to);
            does_something = true;
        }
        for (n, (icon, name, by)) in [
            (Icon(regular::MINUS), "Less", -1),
            (Icon(regular::PLUS), "More", 1),
        ]
        .into_iter()
        .enumerate()
        {
            let at = pos2(end.left() + n as f32 * BUTTON, rect.top());
            let at = Rect::from_min_size(at, vec2(BUTTON, side));
            // (the field has the keyboard for both, so the Tab key doesn't stop here)
            let item = ui.interact(at, id.with(name), Sense::CLICK);
            let is_end = match by {
                ..0 => value <= grid.from,
                _ => value >= grid.to,
            };
            let can_press = can_run && !is_end;
            item.widget_info(|| WidgetInfo::labeled(Role::Button, can_press, name));
            let (painter, visuals) = (ui.painter(), ui.visuals());
            let line = Stroke::new(1.0, veil(visuals, 0.2));
            painter.vline(at.left(), at.y_range().shrink(8.0), line);
            let is_held = item.is_pointer_button_down_on() && can_press;
            if item.hovered() && can_press {
                let part = if is_held { 0.24 } else { 0.14 };
                let (shape, round) = (at.shrink(3.0), style::round(ui.ctx(), 6.0));
                painter.add(raised(painter, visuals, shape, round, part));
            }
            let color = match can_press {
                true => visuals.text_color(),
                false => off(visuals),
            };
            icon.paint(painter, at, 14.0, color);
            let goes_on = id.with("goes on");
            if is_held {
                let now = ui.input(|i| i.time);
                // (when the next step comes)
                let next = kept::<f64>(ui.ctx(), goes_on).unwrap_or(now + HOLD);
                let count = if now >= next { 1 } else { 0 };
                steps += by * count;
                let next = if count > 0 { now + STEP } else { next };
                keep(ui.ctx(), goes_on, next);
                let wait = Duration::from_secs_f64((next - now).max(0.0));
                ui.ctx().request_repaint_after(wait);
                keep(
                    ui.ctx(),
                    goes_on.with("did"),
                    count > 0 || did_go_on(ui, goes_on),
                );
            } else if item.clicked() && can_press && !did_go_on(ui, goes_on) {
                steps += by;
            }
            item.tip(name);
        }
        if steps != 0 && can_run {
            value = grid.go(value, steps);
        }
        let is_changed = can_run && (does_something || steps != 0) && value != *self.value;
        if is_changed {
            *self.value = value;
        }
        if edit.has_focus() && !is_escape {
            let has_new = is_changed || steps != 0;
            let text = if has_new {
                write(value, grid.step, self.unit)
            } else {
                text
            };
            keep(ui.ctx(), typed, text);
        }
        if edit.gained_focus() {
            // (what people write then takes the place of the number)
            select_all(ui, id, &shown);
        }
        is_changed
    }
}

/// Whether the button has gone on by itself since it was pressed. Then letting it go does nothing.
fn did_go_on(ui: &Ui, id: egui::Id) -> bool {
    kept::<bool>(ui.ctx(), id.with("did")) == Some(true)
}

fn select_all(ui: &Ui, id: egui::Id, text: &str) {
    use egui::text::{CCursor, CCursorRange};
    let is_click = ui.input(|i| {
        let is_button = |event: &Event| matches!(event, Event::PointerButton { .. });
        i.events.iter().any(is_button)
    });
    if let Some(mut state) = egui::TextEdit::load_state(ui.ctx(), id).filter(|_| !is_click) {
        let all = CCursorRange::two(CCursor::new(0), CCursor::new(text.chars().count()));
        state.cursor.set_char_range(Some(all));
        state.store(ui.ctx(), id);
    }
}

/// As many digits as the steps have, and more if the number has them.
fn write(value: f64, step: f64, unit: &str) -> String {
    let digits = digits(step).max(digits(value));
    format!("{value:.digits$}{unit}")
}

/// People write 1.5 or 1,5, with or without the unit.
fn read(text: &str, unit: &str) -> Option<f64> {
    let text = text.trim();
    let text = text.strip_suffix(unit.trim()).unwrap_or(text).trim();
    let number: f64 = text
        .replace(',', ".")
        .replace('\u{2212}', "-")
        .parse()
        .ok()?;
    number.is_finite().then_some(number)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_can_be_written_in_several_ways() {
        for (text, number) in [
            ("12 px", Some(12.0)),
            ("12px", Some(12.0)),
            (" 1,5 ", Some(1.5)),
            ("\u{2212}3", Some(-3.0)),
            ("many", None),
            ("", None),
            ("inf", None),
        ] {
            assert_eq!(read(text, " px"), number, "{text}");
        }
        assert_eq!(write(1.25, 0.5, " px"), "1.25 px");
        assert_eq!(write(2.0, 0.5, ""), "2.0");
    }
}
