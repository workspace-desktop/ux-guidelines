use super::{Field, focus_ring, lines, own_id, ring_around, room, short, text};
use crate::desktop::Side;
use crate::icon;
use crate::menu::{self, Row};
use crate::style::{self, Kind, Lift, hollow, mark, off, raised, veil};
use crate::tip::Tip;
use egui::{
    Align, Align2, Color32, EventFilter, Galley, Id, Key, Popup, Rect, RectAlign, Response, Role,
    Sense, Stroke, StrokeKind, Ui, Vec2, WidgetInfo, pos2, vec2,
};
use std::cell::{Cell, RefCell};
use std::sync::Arc;

/// The box of a checkbox, and the circle of a radio button.
const MARK: f32 = 18.0;
const SWITCH: Vec2 = vec2(40.0, 22.0);
const GAP: f32 = 9.0;
/// How high one choice is. (S4)
const ROW: f32 = 30.0;
/// A longer list can be searched.
const SHORT: usize = 8;

/// How high a choice with this name is, which can need several lines.
fn height(name: &Galley) -> f32 {
    ROW.max(name.size().y + 12.0)
}

/// Something that is on or off. (F9) Use a [switch](Check::switch) for what happens at once, such as
/// in the settings, and a [checkbox](Check::show) for what is only used later, such as in a form, or
/// for several things in a list. The words can be clicked too.
#[must_use = "it is only there after `show` or `switch`"]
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
        if !has {
            self.missing.get_or_insert(missing);
        }
        self
    }

    /// A checkbox. Returns whether the person changed it.
    pub fn show(self, ui: &mut Ui) -> bool {
        self.add(ui, false)
    }

    /// A switch. Returns whether the person changed it.
    pub fn switch(self, ui: &mut Ui) -> bool {
        self.add(ui, true)
    }

    fn add(self, ui: &mut Ui, is_switch: bool) -> bool {
        let can_run = self.missing.is_none();
        let mark = if is_switch { SWITCH.x } else { MARK };
        let name = lines(ui, self.name, room(ui) - mark - GAP - 6.0);
        // (a few below each other are as close as radio buttons, without gaps that do nothing)
        let gap = ui.spacing().item_spacing.y.min(8.0);
        let size = vec2(mark + GAP + name.size().x + 6.0, height(&name) - gap);
        // (it stays the same one when something appears above it)
        let id = own_id(ui, self.name);
        let (_, rect) = ui.allocate_space(size);
        let rect = rect.expand2(vec2(0.0, gap / 2.0));
        let item = ui.interact(rect, id, Sense::click());
        let is_changed = item.clicked() && can_run;
        *self.on ^= is_changed;
        let on = *self.on;
        let role = if is_switch {
            Role::Switch
        } else {
            Role::CheckBox
        };
        item.widget_info(|| WidgetInfo::selected(role, can_run, on, self.name));
        if is_switch {
            let middle = pos2(rect.left() + SWITCH.x / 2.0 + 1.0, rect.top() + ROW / 2.0);
            let at = Rect::from_center_size(middle, SWITCH);
            switch(ui, &item, at, on, can_run);
            words(ui, &item, at, name, can_run);
        } else {
            option(ui, &item, rect, name, on, can_run, 5.0);
        }
        if let Some(missing) = self.missing {
            item.tip(missing);
        }
        is_changed
    }
}

/// The track with the knob on it. The side of the knob and the line on it say whether it is on, not
/// only the color. (C1) The line is the sign for "on" that devices have too.
fn switch(ui: &Ui, item: &Response, track: Rect, on: bool, can_run: bool) {
    let (painter, visuals) = (ui.painter(), ui.visuals());
    let round = style::round(ui.ctx(), SWITCH.y / 2.0);
    let way = ui.ctx().animate_bool(item.id.with("knob"), on);
    if !can_run {
        super::flat(painter, visuals, track, round);
    } else {
        hollow(painter, visuals, track, round, None);
        if way > 0.0 {
            style::lit_track(painter, visuals, track, round, way);
        }
    }
    let high = SWITCH.y - 6.0;
    let left = track.left() + 3.0 + way * (SWITCH.x - 6.0 - high);
    let knob = Rect::from_min_size(pos2(left, track.top() + 3.0), vec2(high, high));
    let round = style::round(ui.ctx(), high / 2.0);
    let ink = if can_run {
        style::block(painter, visuals, knob, round, Kind::Plain, Lift::of(item))
    } else {
        super::flat(painter, visuals, knob, round);
        off(visuals)
    };
    if on {
        let line = Rect::from_center_size(knob.center(), vec2(2.0, 8.0));
        painter.rect_filled(line, style::round(ui.ctx(), 1.0), ink);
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
    // (beside the first line)
    let middle = pos2(rect.left() + MARK / 2.0 + 1.0, rect.top() + ROW / 2.0);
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
    words(ui, item, at, name, can_run);
}

/// The words beside the mark `at`, and the focus ring around both.
fn words(ui: &Ui, item: &Response, at: Rect, name: Arc<Galley>, can_run: bool) {
    let (painter, visuals) = (ui.painter(), ui.visuals());
    let color = if can_run {
        visuals.text_color()
    } else {
        off(visuals)
    };
    // (beside the first line)
    let line = name.size().y / name.rows.len().max(1) as f32;
    let words = pos2(at.right() + GAP - 1.0, at.center().y - line / 2.0);
    let words = Rect::from_min_size(words, name.size());
    painter.galley(words.min, name, color);
    let around = Rect::from_min_max(at.min, pos2(words.right(), at.bottom().max(words.bottom())))
        .expand(5.0);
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
    is_bare: bool,
}

impl<'a, T: PartialEq> OneOf<'a, T> {
    /// Without its name above it, and only as wide as it has to be.
    pub(super) fn bare(mut self) -> Self {
        self.is_bare = true;
        self
    }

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
            is_bare: false,
        }
    }

    /// See [`super::Button::needs`].
    pub fn needs(mut self, has: bool, missing: &'a str) -> Self {
        if !has {
            self.missing.get_or_insert(missing);
        }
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

    /// What was chosen just now, with the pointer or the arrow keys. It gets the keyboard if one of
    /// them had it.
    fn moved(&self, ui: &Ui, id: Id) -> Option<usize> {
        let count = self.all.len();
        let at = (0..count).find(|n| ui.memory(|m| m.has_focus(id.with(*n))));
        let mut by_arrows = None;
        if let Some(at) = at {
            let arrows = EventFilter {
                horizontal_arrows: true,
                vertical_arrows: true,
                ..Default::default()
            };
            ui.memory_mut(|m| m.set_focus_lock_filter(id.with(at), arrows));
            let is = |keys: [Key; 2]| ui.input(|i| keys.iter().any(|key| i.key_pressed(*key)));
            by_arrows = match (
                is([Key::ArrowLeft, Key::ArrowUp]),
                is([Key::ArrowRight, Key::ArrowDown]),
            ) {
                (true, false) => at.checked_sub(1),
                (false, true) => Some(at + 1).filter(|next| *next < count),
                _ => None,
            };
        }
        if self.missing.is_some() {
            return None;
        }
        let response = |n: usize| ui.ctx().read_response(id.with(n));
        let clicked = (0..count).find(|n| response(*n).is_some_and(|item| item.clicked()));
        let to = clicked.or(by_arrows)?;
        if at.is_some() {
            ui.memory_mut(|m| m.request_focus(id.with(to)));
        }
        Some(to)
    }

    /// Screen readers say the name when somebody goes to one of the choices in it.
    fn group(&self, ui: &Ui, role: Role) {
        ui.ctx().accesskit_node_builder(ui.unique_id(), |node| {
            node.set_role(role);
            node.set_label(self.name);
        });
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
        let id = own_id(ui, self.name);
        let to = self.moved(ui, id);
        let (now, can_run) = (to.or(self.chosen()), self.missing.is_none());
        name_above(ui, self.name);
        ui.scope(|ui| {
            self.group(ui, Role::RadioGroup);
            ui.spacing_mut().item_spacing.y = 0.0;
            for (n, (_, name)) in self.all.iter().enumerate() {
                let words = lines(ui, name, room(ui) - MARK - GAP - 6.0);
                let size = vec2(MARK + GAP + words.size().x + 6.0, height(&words));
                let (_, rect) = ui.allocate_space(size);
                let item = ui.interact(rect, id.with(n), Self::sense(n, now));
                let on = now == Some(n);
                item.widget_info(|| WidgetInfo::selected(Role::RadioButton, can_run, on, name));
                option(ui, &item, rect, words, on, can_run, MARK / 2.0);
                if let Some(missing) = self.missing {
                    item.tip(missing);
                }
            }
        });
        to.is_some_and(|to| self.choose(to))
    }

    /// Tabs side by side, for views of the same thing. Without enough room for all of them, they are
    /// a [list](OneOf::list). Returns whether the person changed it.
    pub fn tabs(self, ui: &mut Ui) -> bool {
        const PADDING: f32 = 14.0;
        // (what can be clicked has no gaps)
        const APART: f32 = 4.0;
        let names: Vec<_> = self.all.iter().map(|(_, name)| text(ui, name)).collect();
        let width = names
            .iter()
            .map(|name| name.size().x + 2.0 * PADDING + APART);
        let width = width.sum::<f32>() + 2.0;
        if width > room(ui) + 0.5 {
            return self.list(ui);
        }
        let id = own_id(ui, self.name);
        let to = self.moved(ui, id);
        let (now, can_run) = (to.or(self.chosen()), self.missing.is_none());
        ui.scope(|ui| {
            self.group(ui, Role::TabList);
            let (_, rect) = ui.allocate_space(vec2(width, ui.spacing().interact_size.y));
            let (painter, visuals) = (ui.painter().clone(), ui.visuals().clone());
            let whole = style::round(ui.ctx(), 9.0);
            hollow(&painter, &visuals, rect, whole, Some(mark(&visuals, 0.35)));
            // (light on the lower edge, as it lies deeper than what is around it)
            let light = if visuals.dark_mode { 26 } else { 200 };
            let light = Color32::from_white_alpha(light);
            painter.add(style::lip(rect.expand(1.5), whole, light, false));
            let mut x = rect.left() + 1.0;
            for (n, words) in names.into_iter().enumerate() {
                let width = words.size().x + 2.0 * PADDING + APART;
                let hit = Rect::from_min_size(pos2(x, rect.top()), vec2(width, rect.height()));
                x += width;
                let item = ui.interact(hit, id.with(n), Self::sense(n, now));
                let (on, name) = (now == Some(n), &self.all[n].1);
                item.widget_info(|| WidgetInfo::selected(Role::Tab, can_run, on, name));
                super::tell_chosen(&item, on);
                let (shape, round) = (
                    hit.shrink2(vec2(APART / 2.0, 3.0)),
                    style::round(ui.ctx(), 7.0),
                );
                if on && can_run {
                    // (a surface with an outline all around: C2)
                    style::chip(&painter, &visuals, shape, round);
                } else if on {
                    let edge = Stroke::new(1.5, off(&visuals));
                    painter.rect_stroke(shape, round, edge, StrokeKind::Inside);
                } else if item.hovered() && can_run {
                    painter.add(raised(&painter, &visuals, shape, round, 0.1));
                }
                // (around all of them, as what is chosen already has an outline)
                ring_around(ui, &item, rect, whole);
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
        });
        to.is_some_and(|to| self.choose(to))
    }

    /// A button that shows what is chosen and opens the list. The arrow keys open it too. With more
    /// than eight things, people can search in it. Returns whether the person changed it.
    pub fn list(self, ui: &mut Ui) -> bool {
        const PADDING: f32 = 12.0;
        const CARET: f32 = 14.0;
        let id = own_id(ui, self.name);
        let (now, can_run) = (self.chosen(), self.missing.is_none());
        if !self.is_bare {
            name_above(ui, self.name);
        }
        // (as wide as the longest of them, so that it never changes its size: N2)
        let widths = self.all.iter().map(|(_, name)| text(ui, name).size().x);
        let widest = widths.fold(if self.is_bare { 0.0 } else { 80.0 }, f32::max);
        let around = 2.0 * PADDING + 10.0 + CARET;
        let width = (around + widest).min(room(ui));
        let (_, rect) = ui.allocate_space(vec2(width, ui.spacing().interact_size.y));
        let item = ui.interact(rect, id, Sense::click());
        let chosen = now.map_or("", |n| &self.all[n].1);
        item.widget_info(|| WidgetInfo {
            current_text_value: Some(chosen.into()),
            ..WidgetInfo::labeled(Role::ComboBox, can_run, self.name)
        });
        let (painter, visuals) = (ui.painter(), ui.visuals());
        let round = style::round(ui.ctx(), 9.0);
        let popup = Popup::default_response_id(&item);
        let mut opens = item.clicked();
        if item.has_focus() {
            let arrows = EventFilter {
                vertical_arrows: true,
                ..Default::default()
            };
            ui.memory_mut(|m| m.set_focus_lock_filter(id, arrows));
            let is = |key| ui.input(|i| i.key_pressed(key));
            if can_run && (is(Key::ArrowDown) || is(Key::ArrowUp)) {
                Popup::open_id(ui.ctx(), popup);
                opens = true;
            }
        }
        let is_open = Popup::is_id_open(ui.ctx(), popup);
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
        ring_around(ui, &item, rect, round);
        let words = short(ui, chosen, width - around + 0.5);
        let is_short = words.elided;
        let at = pos2(rect.left() + PADDING, rect.center().y);
        let at = Align2::LEFT_CENTER.anchor_size(at, words.size());
        painter.galley(at.min, words, color);
        let caret = pos2(rect.right() - PADDING - CARET / 2.0, rect.center().y);
        let caret = Rect::from_center_size(caret, vec2(CARET, CARET));
        icon::DOWN.paint(painter, caret, CARET, color);
        let Some(missing) = self.missing else {
            let to = self.open(ui, &item, width, opens);
            if is_short && !is_open {
                item.tip(chosen);
            }
            return to.is_some_and(|to| self.choose(to));
        };
        item.tip(missing);
        false
    }

    /// The list itself, which can leave the window as menus do. (M7)
    fn open(&self, ui: &Ui, item: &Response, width: f32, opens: bool) -> Option<usize> {
        const GAP: f32 = 4.0;
        const ROWS: f32 = 32.0;
        let (new_id, filter) = (item.id.with("is new"), item.id.with("filter"));
        if opens {
            ui.data_mut(|d| {
                d.insert_temp(new_id, true);
                d.insert_temp(filter, String::new());
            });
        }
        let can_search = self.all.len() > SHORT;
        // What the field does for the rows below it.
        let (is_new, goes_down) = (Cell::new(false), Cell::new(false));
        let (is_other, takes_first) = (Cell::new(false), Cell::new(false));
        let typed = RefCell::new(String::new());
        let head = |ui: &mut Ui| {
            is_new
                .set(!ui.is_sizing_pass() && ui.data_mut(|d| d.remove_temp(new_id)) == Some(true));
            let width = width.max(200.0);
            ui.set_min_width(width);
            if !can_search {
                return;
            }
            let mut typed = typed.borrow_mut();
            *typed = ui.data(|d| d.get_temp(filter)).unwrap_or_default();
            let field = Field::search("Search", &mut typed).width(width).bare();
            let field = field.show(ui);
            let is = |key| ui.input(|i| i.key_pressed(key));
            let is_done = field.lost_focus() && is(Key::Enter);
            let has = |name: &str| name.to_lowercase().contains(&typed.to_lowercase());
            let has_any = self.all.iter().any(|(_, name)| has(name));
            if is_new.get() || is_done && !has_any {
                field.request_focus();
            }
            goes_down.set(field.has_focus() && is(Key::ArrowDown));
            is_other.set(field.changed());
            takes_first.set(is_done && has_any);
            ui.data_mut(|d| d.insert_temp(filter, typed.clone()));
            ui.add_space(6.0);
        };
        let mut to = None;
        let rows = |ui: &mut Ui| {
            let typed = typed.borrow().to_lowercase();
            // (it stays as high as it was, whatever people type)
            ui.set_min_height(self.all.len() as f32 * ROWS);
            if takes_first.get() && typed.is_empty() {
                // (nobody has looked for anything else)
                ui.close();
                return;
            }
            let found = |n: &usize| self.all[*n].1.to_lowercase().contains(&typed);
            let found: Vec<usize> = (0..self.all.len()).filter(found).collect();
            if found.is_empty() {
                ui.add_space(8.0);
                ui.label("  Nothing found");
            }
            for (at, n) in found.iter().enumerate() {
                let is_chosen = self.chosen() == Some(*n);
                let row = ui.add(Row::new(&self.all[*n].1).one_of(is_chosen));
                if is_new.get() && is_chosen {
                    row.scroll_to_me(Some(Align::Center));
                }
                // (without a search, the keyboard has to be in the list from the start)
                let is_start = is_chosen || self.chosen().is_none() && at == 0;
                if is_new.get() && !can_search && is_start {
                    row.request_focus();
                }
                if is_other.get() && at == 0 {
                    row.scroll_to_me(Some(Align::TOP));
                }
                if goes_down.get() && at == 0 {
                    row.request_focus();
                }
                if row.clicked() || takes_first.get() && at == 0 {
                    to = Some(*n);
                    ui.close();
                }
            }
        };
        let popup = Popup::menu(item).align(RectAlign::BOTTOM_START).gap(GAP);
        menu::show(popup, Some(item.id), Side::Below, GAP, head, rows);
        to
    }
}

/// The name of something above it.
pub(super) fn name_above(ui: &mut Ui, name: &str) {
    let words = text(ui, name);
    let (_, rect) = ui.allocate_space(vec2(words.size().x, 18.0));
    ui.painter()
        .galley(rect.min, words, ui.visuals().text_color());
}
