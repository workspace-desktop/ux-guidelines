use super::{Field, focus_ring, text};
use crate::desktop::Side;
use crate::icon;
use crate::menu::{self, Row};
use crate::style::{self, Kind, Lift, dim, hollow, mark, off, raised, veil};
use crate::tip::Tip;
use egui::{
    Align, Align2, EventFilter, Galley, Id, Key, Popup, Rect, RectAlign, Response, Role,
    ScrollArea, Sense, Stroke, StrokeKind, Ui, WidgetInfo, pos2, vec2,
};
use std::sync::Arc;

/// The box of a checkbox, and the circle of a radio button.
const MARK: f32 = 18.0;
const GAP: f32 = 9.0;
/// How high one choice is. (S4)
const ROW: f32 = 30.0;
/// A longer list can be searched.
const SHORT: usize = 8;

/// A checkbox, for something that is on or off. (F9) The words can be clicked too.
#[must_use = "it is only there after `show`"]
pub struct Check<'a> {
    name: &'a str,
    on: &'a mut bool,
    missing: Option<&'a str>,
}

impl<'a> Check<'a> {
    pub fn new(name: &'a str, on: &'a mut bool) -> Self {
        Self {
            name,
            on,
            missing: None,
        }
    }

    /// See [`super::Button::needs`].
    pub fn needs(mut self, has: bool, missing: &'a str) -> Self {
        self.missing = (!has).then_some(missing);
        self
    }

    /// Returns whether the person changed it.
    pub fn show(self, ui: &mut Ui) -> bool {
        let can_run = self.missing.is_none();
        let name = text(ui, self.name);
        // (a few below each other are as close as radio buttons, without gaps that do nothing)
        let gap = ui.spacing().item_spacing.y.min(8.0);
        let size = vec2(MARK + GAP + name.size().x + 6.0, ROW - gap);
        let (id, rect) = ui.allocate_space(size);
        let rect = rect.expand2(vec2(0.0, gap / 2.0));
        let item = ui.interact(rect, id, Sense::click());
        let is_changed = item.clicked() && can_run;
        *self.on ^= is_changed;
        let on = *self.on;
        item.widget_info(|| WidgetInfo::selected(Role::CheckBox, can_run, on, self.name));
        option(ui, &item, rect, name, on, can_run, 5.0);
        if let Some(missing) = self.missing {
            item.tip(missing);
        }
        is_changed
    }
}

/// The mark and the words of a checkbox or a radio button. `round` is the radius of the mark.
fn option(
    ui: &Ui,
    item: &Response,
    rect: Rect,
    name: Arc<Galley>,
    on: bool,
    can_run: bool,
    round: f32,
) {
    let (painter, visuals) = (ui.painter(), ui.visuals());
    let middle = pos2(rect.left() + MARK / 2.0 + 1.0, rect.center().y);
    let at = Rect::from_center_size(middle, vec2(MARK, MARK));
    let is_circle = round > 8.0;
    let round = match is_circle {
        // (a radio button stays a circle with square corners too, or it would be a checkbox)
        true => egui::CornerRadius::same(round as u8),
        false => style::round(ui.ctx(), round),
    };
    let ink = match (on, can_run) {
        (true, true) => {
            let lift = Lift::of(item);
            style::block(painter, visuals, at, round, Kind::Accent, lift)
        }
        _ => {
            let edge = (!can_run).then(|| veil(visuals, 0.3));
            hollow(painter, visuals, at, round, edge);
            if item.hovered() && can_run {
                painter.add(raised(painter, visuals, at, round, 0.13));
            }
            off(visuals)
        }
    };
    if on && is_circle {
        painter.circle_filled(at.center(), 3.5, ink);
    } else if on {
        icon::CHECK.paint(painter, at, 12.0, ink);
    }
    let color = if can_run {
        visuals.text_color()
    } else {
        off(visuals)
    };
    let words = pos2(at.right() + GAP - 1.0, rect.center().y);
    let words = Align2::LEFT_CENTER.anchor_size(words, name.size());
    painter.galley(words.min, name, color);
    let around = Rect::from_min_max(at.min, pos2(words.right(), at.bottom())).expand(5.0);
    focus_ring(ui, item, around, style::round(ui.ctx(), 7.0));
}

/// One of several things, shown as [radio buttons](OneOf::radios) for a few choices, as
/// [tabs](OneOf::tabs) for views of the same thing, or as a [list](OneOf::list) for many. (F9)
///
/// It is one stop for the Tab key, and the arrow keys go through the choices. (K5)
#[must_use = "it is only there after `radios`, `tabs` or `list`"]
pub struct OneOf<'a, T> {
    name: &'a str,
    now: &'a mut T,
    all: Vec<(T, String)>,
    missing: Option<&'a str>,
}

impl<'a, T: PartialEq> OneOf<'a, T> {
    /// `name` is what the choice is about, such as "Sort by".
    pub fn new<S: Into<String>>(
        name: &'a str,
        now: &'a mut T,
        all: impl IntoIterator<Item = (T, S)>,
    ) -> Self {
        let all = all.into_iter().map(|(value, name)| (value, name.into()));
        Self {
            name,
            now,
            all: all.collect(),
            missing: None,
        }
    }

    /// See [`super::Button::needs`].
    pub fn needs(mut self, has: bool, missing: &'a str) -> Self {
        self.missing = (!has).then_some(missing);
        self
    }

    fn chosen(&self) -> Option<usize> {
        self.all.iter().position(|(value, _)| value == self.now)
    }

    fn choose(mut self, n: usize) -> bool {
        let is_new = self.chosen() != Some(n);
        *self.now = self.all.swap_remove(n).0;
        is_new
    }

    /// What the arrow keys chose, which then has the keyboard.
    fn by_arrows(&self, ui: &Ui, id: Id) -> Option<usize> {
        let at = (0..self.all.len()).find(|n| ui.memory(|m| m.has_focus(id.with(*n))))?;
        let arrows = EventFilter {
            horizontal_arrows: true,
            vertical_arrows: true,
            ..Default::default()
        };
        ui.memory_mut(|m| m.set_focus_lock_filter(id.with(at), arrows));
        let is = |keys: [Key; 2]| ui.input(|i| keys.iter().any(|key| i.key_pressed(*key)));
        let to = match (
            is([Key::ArrowLeft, Key::ArrowUp]),
            is([Key::ArrowRight, Key::ArrowDown]),
        ) {
            (true, false) => at.checked_sub(1)?,
            (false, true) if at + 1 < self.all.len() => at + 1,
            _ => return None,
        };
        if self.missing.is_some() {
            return None;
        }
        ui.memory_mut(|m| m.request_focus(id.with(to)));
        Some(to)
    }

    /// Only what is chosen can be reached with the Tab key.
    fn sense(n: usize, now: Option<usize>) -> Sense {
        match n == now.unwrap_or(0) {
            true => Sense::click(),
            false => Sense::CLICK,
        }
    }

    /// Radio buttons below each other. Returns whether the person changed it.
    pub fn radios(self, ui: &mut Ui) -> bool {
        let id = ui.make_persistent_id(self.name);
        let by_arrows = self.by_arrows(ui, id);
        let (now, can_run) = (by_arrows.or(self.chosen()), self.missing.is_none());
        let mut to = by_arrows;
        name_above(ui, self.name);
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            for (n, (_, name)) in self.all.iter().enumerate() {
                let words = text(ui, name);
                let size = vec2(MARK + GAP + words.size().x + 6.0, ROW);
                let (_, rect) = ui.allocate_space(size);
                let item = ui.interact(rect, id.with(n), Self::sense(n, now));
                if item.clicked() && can_run {
                    to = Some(n);
                }
                let on = to.or(now) == Some(n);
                item.widget_info(|| WidgetInfo::selected(Role::RadioButton, can_run, on, name));
                option(ui, &item, rect, words, on, can_run, MARK / 2.0);
                if let Some(missing) = self.missing {
                    item.tip(missing);
                }
            }
        });
        to.is_some_and(|to| self.choose(to))
    }

    /// Tabs side by side, for views of the same thing. Returns whether the person changed it.
    pub fn tabs(self, ui: &mut Ui) -> bool {
        const PADDING: f32 = 14.0;
        let id = ui.make_persistent_id(self.name);
        let by_arrows = self.by_arrows(ui, id);
        let (now, can_run) = (by_arrows.or(self.chosen()), self.missing.is_none());
        let mut to = by_arrows;
        let names: Vec<_> = self.all.iter().map(|(_, name)| text(ui, name)).collect();
        let width = names.iter().map(|name| name.size().x + 2.0 * PADDING);
        let size = vec2(width.sum::<f32>() + 4.0, ui.spacing().interact_size.y);
        let (_, rect) = ui.allocate_space(size);
        let (painter, visuals) = (ui.painter().clone(), ui.visuals().clone());
        let round = style::round(ui.ctx(), 9.0);
        hollow(&painter, &visuals, rect, round, Some(mark(&visuals, 0.3)));
        let mut x = rect.left() + 2.0;
        for (n, words) in names.into_iter().enumerate() {
            let width = words.size().x + 2.0 * PADDING;
            let hit = Rect::from_min_size(pos2(x, rect.top()), vec2(width, rect.height()));
            x += width;
            let item = ui.interact(hit, id.with(n), Self::sense(n, now));
            if item.clicked() && can_run {
                to = Some(n);
            }
            let (on, name) = (now == Some(n), &self.all[n].1);
            item.widget_info(|| WidgetInfo::selected(Role::Tab, can_run, on, name));
            let (shape, round) = (hit.shrink2(vec2(1.0, 3.0)), style::round(ui.ctx(), 7.0));
            if on && can_run {
                // (a surface with an outline all around: C2)
                style::block(&painter, &visuals, shape, round, Kind::Plain, Lift::Rest);
                let edge = Stroke::new(1.5, style::accent(&visuals));
                painter.rect_stroke(shape, round, edge, StrokeKind::Inside);
            } else if on {
                let edge = Stroke::new(1.5, off(&visuals));
                painter.rect_stroke(shape, round, edge, StrokeKind::Inside);
            } else if item.hovered() && can_run {
                painter.add(raised(&painter, &visuals, shape, round, 0.1));
            }
            focus_ring(ui, &item, shape, round);
            let color = if can_run {
                visuals.text_color()
            } else {
                off(&visuals)
            };
            let at = Align2::CENTER_CENTER.anchor_size(shape.center(), words.size());
            painter.galley(at.min, words, color);
            if let Some(missing) = self.missing {
                item.tip(missing);
            }
        }
        to.is_some_and(|to| self.choose(to))
    }

    /// A button that shows what is chosen and opens the list. With more than eight things, people
    /// can search in it. Returns whether the person changed it.
    pub fn list(self, ui: &mut Ui) -> bool {
        const PADDING: f32 = 12.0;
        const CARET: f32 = 14.0;
        let id = ui.make_persistent_id(self.name);
        let (now, can_run) = (self.chosen(), self.missing.is_none());
        name_above(ui, self.name);
        // (as wide as the longest of them, so that it never changes its size: N2)
        let widths = self.all.iter().map(|(_, name)| text(ui, name).size().x);
        let widest = widths.fold(80.0, f32::max);
        let size = vec2(
            2.0 * PADDING + widest + 10.0 + CARET,
            ui.spacing().interact_size.y,
        );
        let (_, rect) = ui.allocate_space(size);
        let item = ui.interact(rect, id, Sense::click());
        let chosen = now.map_or("", |n| &self.all[n].1);
        item.widget_info(|| WidgetInfo {
            current_text_value: Some(chosen.into()),
            ..WidgetInfo::labeled(Role::ComboBox, can_run, self.name)
        });
        let (painter, visuals) = (ui.painter(), ui.visuals());
        let round = style::round(ui.ctx(), 9.0);
        let is_open = Popup::is_id_open(ui.ctx(), Popup::default_response_id(&item));
        let color = match can_run {
            true => {
                let lift = if is_open { Lift::Down } else { Lift::of(&item) };
                style::block(painter, visuals, rect, round, Kind::Plain, lift)
            }
            false => {
                super::flat(painter, visuals, rect, round);
                off(visuals)
            }
        };
        focus_ring(ui, &item, rect, round);
        let words = text(ui, chosen);
        let at = pos2(rect.left() + PADDING, rect.center().y);
        let at = Align2::LEFT_CENTER.anchor_size(at, words.size());
        painter.galley(at.min, words, color);
        let caret = pos2(rect.right() - PADDING - CARET / 2.0, rect.center().y);
        let caret = Rect::from_center_size(caret, vec2(CARET, CARET));
        icon::DOWN.paint(painter, caret, CARET, color);
        let Some(missing) = self.missing else {
            let to = self.open(ui, &item, size.x);
            return to.is_some_and(|to| self.choose(to));
        };
        item.tip(missing);
        false
    }

    /// The list itself, which can leave the window as menus do. (M7)
    fn open(&self, ui: &Ui, item: &Response, width: f32) -> Option<usize> {
        const GAP: f32 = 4.0;
        const ROWS: f32 = 32.0;
        let (is_new, filter) = (item.id.with("is new"), item.id.with("filter"));
        if item.clicked() {
            ui.data_mut(|d| {
                d.insert_temp(is_new, true);
                d.insert_temp(filter, String::new());
            });
        }
        let popup = Popup::menu(item).align(RectAlign::BOTTOM_START).gap(GAP);
        let mut to = None;
        menu::show(popup, Some(item.id), Side::Below, GAP, |ui| {
            let is_new =
                !ui.is_sizing_pass() && ui.data_mut(|d| d.remove_temp(is_new)) == Some(true);
            let width = width.max(200.0);
            ui.set_min_width(width);
            let mut typed: String = ui.data(|d| d.get_temp(filter)).unwrap_or_default();
            let mut goes_down = false;
            let mut takes_first = false;
            let can_search = self.all.len() > SHORT;
            if can_search {
                let field = Field::search("Search", &mut typed).width(width).bare();
                let field = field.show(ui);
                if is_new {
                    field.request_focus();
                }
                let is = |key| ui.input(|i| i.key_pressed(key));
                goes_down = field.has_focus() && is(Key::ArrowDown);
                takes_first = field.lost_focus() && is(Key::Enter);
                ui.data_mut(|d| d.insert_temp(filter, typed.clone()));
                ui.add_space(6.0);
            }
            let typed = typed.to_lowercase();
            let found = |n: &usize| self.all[*n].1.to_lowercase().contains(&typed);
            let found: Vec<usize> = (0..self.all.len()).filter(found).collect();
            let most = (ui.ctx().content_rect().height() - 90.0).clamp(ROWS, 10.0 * ROWS);
            // (it stays as high as it was, whatever people type)
            let height = (self.all.len() as f32 * ROWS).min(most);
            let area = ScrollArea::vertical().max_height(height);
            area.show(ui, |ui| {
                ui.set_min_height(height);
                if found.is_empty() {
                    ui.add_space(8.0);
                    ui.label("  Nothing found");
                }
                for (at, n) in found.iter().enumerate() {
                    let is_chosen = self.chosen() == Some(*n);
                    let row = ui.add(Row::new(&self.all[*n].1).one_of(is_chosen));
                    if is_new && is_chosen {
                        row.scroll_to_me(Some(Align::Center));
                        if !can_search {
                            row.request_focus();
                        }
                    }
                    if goes_down && at == 0 {
                        row.request_focus();
                    }
                    if row.clicked() || takes_first && at == 0 {
                        to = Some(*n);
                        ui.close();
                    }
                }
            });
        });
        to
    }
}

/// The name of something above it.
pub(super) fn name_above(ui: &mut Ui, name: &str) {
    let words = text(ui, name);
    let (_, rect) = ui.allocate_space(vec2(words.size().x, 18.0));
    ui.painter().galley(rect.min, words, dim(ui.visuals()));
}
