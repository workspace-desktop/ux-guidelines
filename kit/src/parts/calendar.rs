use super::choice::name_above;
use super::day::{Day, region};
use super::{Button, OneOf, keep, kept, own_id, text};
use crate::desktop::Side;
use crate::icon;
use crate::menu;
use crate::style::{self, Kind, Lift, accent, dim, off, raised};
use crate::tip::Tip;
use egui::{
    Align2, Color32, EventFilter, FontId, Galley, Id, Key, Popup, Rect, RectAlign, Response, Role,
    Sense, Stroke, StrokeKind, Ui, Vec2, WidgetInfo, pos2, vec2,
};
use std::sync::Arc;

const CELL: Vec2 = vec2(42.0, 36.0);
/// The column for the numbers of the weeks, and the row for the names of the days.
const WEEKS: f32 = 34.0;
const NAMES: f32 = 26.0;
const HEAD: f32 = 42.0;
/// There are always so many weeks, so that it keeps its height. (N2)
const ROWS: i32 = 6;
/// Between a day and what can be seen of it when it is lit.
const APART: f32 = 2.0;

/// A month, to look at or to choose a day. A click on the name of the month shows all months, and one
/// more shows years, so that a day long ago is a few clicks away.
///
/// The names, and the day that a week starts with, are those of the region in the settings of the
/// desktop. Where weeks start on Monday, it has their numbers.
///
/// It is one stop for the Tab key. The arrow keys go from day to day, Page Up and Page Down to another
/// month, Home and End to the ends of a week, and Enter chooses.
#[must_use = "it is only there after `show` or `field`"]
pub struct Calendar<'a> {
    name: &'a str,
    day: &'a mut Option<Day>,
    from: Option<Day>,
    until: Option<Day>,
    events: Option<Box<dyn Fn(Day) -> usize + 'a>>,
    has_weeks: bool,
    today: Day,
    title: Title,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Page {
    Days,
    Months,
    Years,
}

/// How people get to another month or year. Only for trying.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Title {
    /// One button for the month, and then for the year.
    #[default]
    One,
    /// A list for the month and another one for the year.
    Lists,
    /// Arrows for the month and others for the year.
    Arrows,
    /// All months are always there.
    Months,
}

impl Title {
    fn height(self) -> f32 {
        match self {
            Self::Months => HEAD + 2.0 * MONTH + 8.0,
            _ => HEAD,
        }
    }
}

const MONTH: f32 = 32.0;

/// What it remembers as long as it is there.
#[derive(Clone, Copy)]
struct View {
    page: Page,
    /// Where the keyboard is, or goes. The page is the one with that day.
    at: Day,
    /// What was chosen in the frame before.
    chosen: Option<Day>,
}

/// One of the things on a page.
struct Cell {
    day: Day,
    words: Arc<Galley>,
    /// What screen readers say.
    label: String,
    is_chosen: bool,
    is_now: bool,
    /// It belongs to another month.
    is_other: bool,
    /// Why it can't be chosen.
    missing: Option<String>,
    events: usize,
}

impl<'a> Calendar<'a> {
    /// `name` is such as "Day of birth". People see it above a [field](Self::field), and screen readers
    /// say it.
    pub fn new(name: &'a str, day: &'a mut Option<Day>) -> Self {
        Self {
            name,
            day,
            from: None,
            until: None,
            events: None,
            has_weeks: region().first == 0,
            today: Day::today(),
            title: Title::One,
        }
    }

    pub fn title(mut self, title: Title) -> Self {
        self.title = title;
        self
    }

    /// The first day that can be chosen.
    pub fn from(mut self, day: Day) -> Self {
        self.from = Some(day);
        self
    }

    /// The last day that can be chosen.
    pub fn until(mut self, day: Day) -> Self {
        self.until = Some(day);
        self
    }

    /// How many things happen on a day. It shows a dot for each, and not more than three.
    pub fn events(mut self, events: impl Fn(Day) -> usize + 'a) -> Self {
        self.events = Some(Box::new(events));
        self
    }

    pub fn weeks(mut self, has_weeks: bool) -> Self {
        self.has_weeks = has_weeks;
        self
    }

    #[cfg(test)]
    pub(super) fn now(mut self, today: Day) -> Self {
        self.today = today;
        self
    }

    /// The calendar itself. It has no surface of its own. Returns whether the person chose a day.
    pub fn show(mut self, ui: &mut Ui) -> bool {
        let id = own_id(ui, self.name);
        self.add(ui, id, false)
    }

    /// A button with the day on it. The calendar opens below it. Returns whether the person chose a
    /// day.
    pub fn field(mut self, ui: &mut Ui) -> bool {
        const GAP: f32 = 4.0;
        name_above(ui, self.name);
        let empty = "Choose a day";
        let words = self.day.map_or(empty.into(), Day::short);
        // (the widest day: it never changes its size)
        let widest = Day::new(2028, 12, 28).map_or(String::new(), Day::short);
        let button = Button::new(words).icon(icon::CALENDAR);
        let item = ui.push_id(self.name, |ui| button.room_for(&[empty, &widest]).add(ui));
        let item = item.inner;
        item.widget_info(|| WidgetInfo {
            current_text_value: self.day.map(Day::long),
            ..WidgetInfo::labeled(Role::ComboBox, true, self.name)
        });
        let id = item.id.with("calendar");
        if item.clicked() {
            ui.data_mut(|d| d.insert_temp(id.with("is new"), true));
        }
        let mut is_changed = false;
        let popup = Popup::menu(&item).align(RectAlign::BOTTOM_START).gap(GAP);
        menu::show(
            popup,
            Some(item.id),
            Side::Below,
            GAP,
            |_| {},
            |ui| {
                let is_new = !ui.is_sizing_pass()
                    && ui
                        .data_mut(|d| d.remove_temp::<bool>(id.with("is new")))
                        .is_some();
                is_changed = self.add(ui, id, is_new);
                if is_changed {
                    ui.close();
                }
            },
        );
        is_changed
    }

    fn add(&mut self, ui: &mut Ui, id: Id, is_new: bool) -> bool {
        let start = self.day.unwrap_or(self.within(self.today));
        let before = kept::<View>(ui.ctx(), id).filter(|_| !is_new);
        let mut view = before.unwrap_or(View {
            page: Page::Days,
            at: start,
            chosen: *self.day,
        });
        if view.chosen != *self.day {
            // (the app has changed it)
            (view.at, view.page) = (start, Page::Days);
        }
        let weeks = if self.has_weeks { WEEKS } else { 0.0 };
        let size = vec2(
            weeks + 7.0 * CELL.x,
            self.title.height() + NAMES + ROWS as f32 * CELL.y,
        );
        let (_, rect) = ui.allocate_space(size);
        let builder = egui::UiBuilder::new().max_rect(rect).scope_id(id);
        // (the space is taken already, and a scope would move what comes next)
        let mut inner = ui.new_child(builder);
        let chosen = self.inside(&mut inner, rect, id, &mut view, is_new);
        if let Some(day) = chosen {
            *self.day = Some(day);
        }
        view.chosen = *self.day;
        keep(ui.ctx(), id, view);
        chosen.is_some()
    }

    fn inside(
        &self,
        ui: &mut Ui,
        rect: Rect,
        id: Id,
        view: &mut View,
        is_new: bool,
    ) -> Option<Day> {
        let name = self.name;
        ui.ctx().accesskit_node_builder(ui.unique_id(), |node| {
            node.set_role(Role::Grid);
            node.set_label(name);
        });
        let (head, body) = rect.split_top_bottom_at_y(rect.top() + self.title.height());
        match self.title {
            Title::One => self.head(ui, head, view),
            _ => self.other_head(ui, head, view),
        }
        let chosen = self.page(ui, body, id, view, is_new);
        if let Some(day) = chosen.filter(|_| view.page == Page::Days) {
            view.at = day;
            return Some(day);
        }
        if let Some(day) = chosen {
            view.at = self.within(day);
            view.page = match view.page {
                Page::Years => Page::Months,
                _ => Page::Days,
            };
            ui.ctx().request_repaint();
        }
        None
    }

    fn within(&self, day: Day) -> Day {
        let day = self.from.map_or(day, |from| day.max(from));
        self.until.map_or(day, |until| day.min(until))
    }

    /// The name of the page, which goes to the larger one, and the buttons for the pages beside it.
    fn head(&self, ui: &mut Ui, rect: Rect, view: &mut View) {
        let all = region();
        let year = view.at.year();
        let (title, larger, by, what) = match view.page {
            Page::Days => {
                let month = &all.months[usize::from(view.at.month() - 1)];
                (format!("{month} {year}"), Page::Months, 1, "month")
            }
            Page::Months => (year.to_string(), Page::Years, 12, "year"),
            Page::Years => {
                let first = first_year(year);
                let title = format!("{first} to {}", first + 11);
                (title, Page::Days, 144, "12 years")
            }
        };
        let side = ui.spacing().interact_size.y;
        let line = Rect::from_min_size(rect.min, vec2(rect.width(), side));
        let builder = egui::UiBuilder::new()
            .max_rect(line)
            .layout(egui::Layout::right_to_left(egui::Align::Center));
        self.turn(&mut ui.new_child(builder), view, by, what);
        // The name of the month is a button too, with a mark that says so.
        let words = ui.painter().layout_no_wrap(
            title.clone(),
            FontId::proportional(17.0),
            Color32::PLACEHOLDER,
        );
        let size = vec2(words.size().x + 34.0, side);
        let at = Rect::from_min_size(rect.min, size);
        let item = ui.interact(at, ui.scope_id().with("larger"), Sense::click());
        let about = match view.page {
            Page::Days => "Show all months",
            Page::Months => "Show years",
            Page::Years => "Show days",
        };
        item.widget_info(|| WidgetInfo::labeled(Role::Button, true, format!("{title}, {about}")));
        let (painter, visuals) = (ui.painter(), ui.visuals());
        let round = style::round(ui.ctx(), 9.0);
        let part = match Lift::of(&item) {
            Lift::Rest => 0.0,
            Lift::Over => 0.13,
            Lift::Down => 0.22,
        };
        if part > 0.0 {
            painter.add(raised(painter, visuals, at, round, part));
            painter.rect_stroke(at, round, style::rim(visuals), StrokeKind::Inside);
        }
        super::focus_ring(ui, &item, at, round);
        let middle = pos2(at.left() + 8.0, at.center().y);
        let words_at = Align2::LEFT_CENTER.anchor_size(middle, words.size());
        painter.galley(words_at.min, words, visuals.text_color());
        let caret = pos2(at.right() - 15.0, at.center().y);
        let caret = Rect::from_center_size(caret, Vec2::splat(14.0));
        icon::DOWN.paint(painter, caret, 14.0, dim(visuals));
        if item.clicked() {
            view.page = larger;
        }
        item.tip(about);
    }

    fn other_head(&self, ui: &mut Ui, rect: Rect, view: &mut View) {
        let all = region();
        let side = ui.spacing().interact_size.y;
        let line = Rect::from_min_size(rect.min, vec2(rect.width(), side));
        let right = egui::Layout::right_to_left(egui::Align::Center);
        let left = egui::Layout::left_to_right(egui::Align::Center);
        let builder = |layout| egui::UiBuilder::new().max_rect(line).layout(layout);
        let mut end = ui.new_child(builder(right));
        end.spacing_mut().item_spacing.x = 2.0;
        if self.title == Title::Lists {
            self.turn(&mut end, view, 1, "month");
        } else {
            let today = Button::only_icon(icon::TODAY, "Today").quiet();
            let is_there = view.at.first_of_month() == self.today.first_of_month();
            if today.needs(!is_there, "It is on this page").show(&mut end) {
                view.at = self.today;
            }
        }
        let mut start = ui.new_child(builder(left));
        let ui = &mut start;
        ui.spacing_mut().item_spacing.x = 4.0;
        let (month, year) = (view.at.month(), view.at.year());
        match self.title {
            Title::One => {}
            Title::Lists => {
                let mut to = (i32::from(month), year);
                let months = (1..).zip(all.months.iter().cloned());
                OneOf::new("Month", &mut to.0, months).bare().list(ui);
                let first = self.from.map_or(self.today.year() - 100, Day::year);
                let last = self.until.map_or(self.today.year() + 20, Day::year);
                let years = (first.min(year)..=last.max(year)).map(|year| (year, year.to_string()));
                OneOf::new("Year", &mut to.1, years).bare().list(ui);
                let by = to.0 - i32::from(month) + 12 * (to.1 - year);
                view.at = view.at.plus_months(by);
            }
            Title::Arrows => {
                let name = &all.months[usize::from(month - 1)];
                let widest = all.months.iter().map(|name| text(ui, name).size().x);
                let widest = widest.fold(0.0, f32::max);
                step(ui, view, name, widest, 1, "month");
                ui.add_space(6.0);
                let widest = text(ui, "2000").size().x;
                step(ui, view, &year.to_string(), widest, 12, "year");
            }
            Title::Months => {
                let widest = text(ui, "2000").size().x;
                step(ui, view, &year.to_string(), widest, 12, "year");
                self.months(ui, rect, view);
            }
        }
    }

    /// All months of the year, in two rows.
    fn months(&self, ui: &Ui, rect: Rect, view: &mut View) {
        let size = vec2(rect.width() / 6.0, MONTH);
        for n in 0..12_u8 {
            let corner = vec2(f32::from(n % 6), f32::from(n / 6)) * size;
            let at = Rect::from_min_size(rect.min + vec2(0.0, HEAD - 2.0) + corner, size);
            let item = ui.interact(at, ui.unique_id().with(("month", n)), Sense::click());
            let on = view.at.month() == n + 1;
            let name = &region().months[usize::from(n)];
            item.widget_info(|| WidgetInfo::selected(Role::Tab, true, on, name));
            let (painter, visuals) = (ui.painter(), ui.visuals());
            let (shape, round) = (at.shrink(2.0), style::round(ui.ctx(), 8.0));
            if on {
                style::chip(painter, visuals, shape, round);
            } else if item.hovered() {
                painter.add(raised(painter, visuals, shape, round, 0.14));
            }
            super::ring_around(ui, &item, shape, round);
            let words = text(ui, &name.chars().take(3).collect::<String>());
            let words_at = Align2::CENTER_CENTER.anchor_size(at.center(), words.size());
            painter.galley(words_at.min, words, visuals.text_color());
            if item.clicked() {
                let by = i32::from(n) + 1 - i32::from(view.at.month());
                view.at = view.at.plus_months(by);
            }
        }
        let y = rect.bottom() - 2.0;
        let line = Stroke::new(1.0, style::veil(ui.visuals(), 0.16));
        ui.painter().hline(rect.x_range(), y, line);
    }

    /// The buttons for the page before, that with today, and the next one. `by` is how many months are
    /// on a page.
    fn turn(&self, ui: &mut Ui, view: &mut View, by: i32, what: &str) {
        ui.spacing_mut().item_spacing.x = 2.0;
        let go = |months: i32| {
            let to = view.at.plus_months(months);
            ((to.year(), to.month()) != (view.at.year(), view.at.month())).then_some(to)
        };
        let (earlier, later) = (go(-by), go(by));
        let next = Button::only_icon(icon::FORWARD, format!("Next {what}")).quiet();
        if next
            .needs(later.is_some(), "There is nothing later")
            .show(ui)
        {
            view.at = later.unwrap_or(view.at);
        }
        let is_there = match view.page {
            Page::Days => view.at.first_of_month() == self.today.first_of_month(),
            _ => false,
        };
        let today = Button::only_icon(icon::TODAY, "Today").quiet();
        if today.needs(!is_there, "It is on this page").show(ui) {
            (view.at, view.page) = (self.today, Page::Days);
        }
        let last = Button::only_icon(icon::BACK, format!("Previous {what}")).quiet();
        if last
            .needs(earlier.is_some(), "There is nothing earlier")
            .show(ui)
        {
            view.at = earlier.unwrap_or(view.at);
        }
    }

    /// What can be chosen on a page. Returns the day of what was.
    fn page(&self, ui: &mut Ui, rect: Rect, id: Id, view: &mut View, is_new: bool) -> Option<Day> {
        let cells = self.cells(ui, view);
        let (columns, free) = match view.page {
            Page::Days => (7, days_around(view.at, region().first).0),
            _ => (3, 0),
        };
        let place = match view.page {
            Page::Days => {
                let weeks = if self.has_weeks { WEEKS } else { 0.0 };
                let place = Rect::from_min_max(rect.min + vec2(weeks, NAMES), rect.max);
                self.names(ui, place, free, &cells);
                place
            }
            _ => rect,
        };
        let rows = match view.page {
            Page::Days => ROWS as usize,
            _ => cells.len().div_ceil(columns),
        };
        let size = place.size() / vec2(columns as f32, rows as f32);
        // (each page has its own, as January 1 is on all three)
        let (grid, id) = (id, id.with(view.page as u8));
        let has_focus = cells
            .iter()
            .any(|cell| ui.memory(|m| m.has_focus(id.with(cell.day))));
        let by_keys = has_focus
            .then(|| self.by_keys(ui, id, view, &cells))
            .flatten();
        let mut chosen = None;
        for (n, cell) in cells.iter().enumerate() {
            let n = n + free;
            let corner = vec2((n % columns) as f32, (n / columns) as f32) * size;
            let at = Rect::from_min_size(place.min + corner, size);
            // (only one of them can be reached with the Tab key)
            let sense = match self.is_at(view, cell.day) {
                true => Sense::click(),
                false => Sense::CLICK,
            };
            let item = ui.interact(at, id.with(cell.day), sense);
            if item.clicked() && cell.missing.is_none() {
                chosen = Some(cell.day);
            }
            self.paint(ui, &item, at, cell);
            if let Some(missing) = &cell.missing {
                item.tip(missing);
            }
        }
        if let Some(to) = by_keys {
            view.at = to;
        }
        if is_new || by_keys.is_some() {
            let cell = self.start_of(view.page, view.at);
            ui.memory_mut(|m| m.request_focus(id.with(cell)));
            ui.ctx().request_repaint();
        }
        // (on the next page, the keyboard is where it was)
        if chosen.is_some() && has_focus && view.page != Page::Days {
            let (next, day) = match view.page {
                Page::Years => (Page::Months, view.at),
                _ => (Page::Days, view.at),
            };
            let day = chosen.map_or(day, |day| self.within(day));
            let id = grid.with(next as u8).with(self.start_of(next, day));
            ui.memory_mut(|m| m.request_focus(id));
        }
        chosen
    }

    /// The day that stands for a whole month or year on a page with those.
    fn start_of(&self, page: Page, day: Day) -> Day {
        match page {
            Page::Days => day,
            Page::Months => day.first_of_month(),
            Page::Years => Day::new(day.year(), 1, 1).unwrap_or(day),
        }
    }

    fn is_at(&self, view: &View, day: Day) -> bool {
        self.start_of(view.page, view.at) == day
    }

    fn by_keys(&self, ui: &Ui, id: Id, view: &View, cells: &[Cell]) -> Option<Day> {
        let focused = cells.iter().map(|cell| id.with(cell.day));
        let focused = focused
            .into_iter()
            .find(|id| ui.memory(|m| m.has_focus(*id)))?;
        let arrows = EventFilter {
            horizontal_arrows: true,
            vertical_arrows: true,
            ..Default::default()
        };
        ui.memory_mut(|m| m.set_focus_lock_filter(focused, arrows));
        let is = |key| ui.input(|i| i.key_pressed(key));
        let (right, down) = (
            i32::from(is(Key::ArrowRight)) - i32::from(is(Key::ArrowLeft)),
            i32::from(is(Key::ArrowDown)) - i32::from(is(Key::ArrowUp)),
        );
        let pages = i32::from(is(Key::PageDown)) - i32::from(is(Key::PageUp));
        let to = match view.page {
            Page::Days => {
                let in_week = i32::from((view.at.weekday() + 7 - region().first) % 7);
                let ends = match (is(Key::Home), is(Key::End)) {
                    (true, false) => -in_week,
                    (false, true) => 6 - in_week,
                    _ => 0,
                };
                view.at
                    .plus_days(right + 7 * down + ends)
                    .plus_months(pages)
            }
            Page::Months => view.at.plus_months(right + 3 * down + 12 * pages),
            Page::Years => view.at.plus_months(12 * (right + 3 * down + 12 * pages)),
        };
        (to != view.at).then_some(to)
    }

    fn cells(&self, ui: &Ui, view: &View) -> Vec<Cell> {
        let all = region();
        let day_of = |day: Day, words: &str, label: String| Cell {
            words: text(ui, words),
            label,
            is_chosen: false,
            is_now: false,
            is_other: false,
            missing: None,
            events: 0,
            day,
        };
        match view.page {
            Page::Days => {
                let first = view.at.first_of_month();
                let (_, days) = days_around(first, all.first);
                let of = |day: Day| {
                    let count = self.events.as_ref().map_or(0, |events| events(day));
                    let mut label = day.long();
                    if day == self.today {
                        label += ", today";
                    }
                    match count {
                        0 => {}
                        1 => label += ", 1 event",
                        _ => label += &format!(", {count} events"),
                    }
                    Cell {
                        is_chosen: *self.day == Some(day),
                        is_now: day == self.today,
                        is_other: day.first_of_month() != first,
                        missing: self.missing(day, day),
                        events: count,
                        ..day_of(day, &day.day().to_string(), label)
                    }
                };
                days.into_iter().map(of).collect()
            }
            Page::Months => {
                let months = (1..=12).filter_map(|month| Day::new(view.at.year(), month, 1));
                let of = |month: Day| {
                    let name = &all.months[usize::from(month.month() - 1)];
                    let is_it = |day: Day| day.first_of_month() == month;
                    Cell {
                        is_chosen: self.day.is_some_and(is_it),
                        is_now: is_it(self.today),
                        missing: self.missing(month, month.last_of_month()),
                        ..day_of(month, name, format!("{name} {}", month.year()))
                    }
                };
                months.map(of).collect()
            }
            Page::Years => {
                let first = first_year(view.at.year());
                let years = (first..first + 12).filter_map(|year| Day::new(year, 1, 1));
                let of = |year: Day| {
                    let name = year.year().to_string();
                    let is_it = |day: Day| day.year() == year.year();
                    Cell {
                        is_chosen: self.day.is_some_and(is_it),
                        is_now: is_it(self.today),
                        missing: self.missing(year, year.plus_months(11).last_of_month()),
                        ..day_of(year, &name, name.clone())
                    }
                };
                years.map(of).collect()
            }
        }
    }

    /// Why nothing from `first` to `last` can be chosen.
    fn missing(&self, first: Day, last: Day) -> Option<String> {
        let early = self.from.filter(|from| last < *from);
        let late = self.until.filter(|until| first > *until);
        let early = early.map(|from| format!("Only from {} on", from.short()));
        early.or(late.map(|until| format!("Only until {}", until.short())))
    }

    /// The names of the days above, and the numbers of the weeks at the left.
    fn names(&self, ui: &Ui, place: Rect, free: usize, cells: &[Cell]) {
        let (all, painter) = (region(), ui.painter());
        let (font, color) = (FontId::proportional(12.0), dim(ui.visuals()));
        for column in 0..7 {
            let name = &all.short_days[(usize::from(all.first) + column) % 7];
            let x = place.left() + (column as f32 + 0.5) * CELL.x;
            let at = pos2(x, place.top() - NAMES / 2.0);
            painter.text(at, Align2::CENTER_CENTER, name, font.clone(), color);
        }
        if !self.has_weeks {
            return;
        }
        // (the week is that of its Thursday, whatever day it starts with)
        let all = cells.iter().enumerate();
        for (n, cell) in all.filter(|(_, cell)| cell.day.weekday() == 3) {
            let week = cell.day.week();
            let y = place.top() + (((n + free) / 7) as f32 + 0.5) * CELL.y;
            let at = pos2(place.left() - WEEKS / 2.0 - 4.0, y);
            painter.text(at, Align2::CENTER_CENTER, week, font.clone(), color);
        }
        let line = Stroke::new(1.0, style::veil(ui.visuals(), 0.16));
        let down = place.y_range().shrink(6.0);
        painter.vline(place.left() - 4.0, down, line);
    }

    fn paint(&self, ui: &Ui, item: &Response, rect: Rect, cell: &Cell) {
        let can_run = cell.missing.is_none();
        item.widget_info(|| {
            WidgetInfo::selected(Role::GridCell, can_run, cell.is_chosen, &cell.label)
        });
        super::tell_chosen(item, cell.is_chosen);
        let (painter, visuals) = (ui.painter(), ui.visuals());
        let shape = rect.shrink2(vec2(APART * 1.5, APART));
        let round = style::round(ui.ctx(), 9.0);
        let mut color = match cell.is_other || !can_run {
            true => off(visuals),
            false => visuals.text_color(),
        };
        if cell.is_chosen {
            color = style::block(painter, visuals, shape, round, Kind::Accent, Lift::of(item));
        } else if item.hovered() && can_run {
            let part = if item.is_pointer_button_down_on() {
                0.24
            } else {
                0.14
            };
            painter.add(raised(painter, visuals, shape, round, part));
            color = visuals.text_color();
        }
        if cell.is_now {
            // (if it is chosen too, the line is inside of it in the color of the number)
            let (at, line) = match cell.is_chosen {
                true => (shape.shrink(2.5), color.gamma_multiply(0.8)),
                false => (shape, accent(visuals)),
            };
            let stroke = Stroke::new(1.5, line);
            painter.rect_stroke(at, round, stroke, StrokeKind::Inside);
        }
        super::ring_around(ui, item, shape.shrink(1.0), round);
        let at = Align2::CENTER_CENTER.anchor_size(shape.center(), cell.words.size());
        if !can_run {
            // (a second sign besides the color: C1)
            let line = Stroke::new(1.0, color);
            painter.hline(at.x_range().expand(3.0), at.center().y, line);
        }
        painter.galley(at.min, cell.words.clone(), color);
        let dots = cell.events.min(3);
        for n in 0..dots {
            let x = shape.center().x + (n as f32 - (dots - 1) as f32 / 2.0) * 6.0;
            let dot = if cell.is_chosen {
                color
            } else {
                accent(visuals)
            };
            painter.circle_filled(pos2(x, shape.bottom() - 5.5), 1.75, dot);
        }
    }
}

/// An arrow, a word and another arrow.
fn step(ui: &mut Ui, view: &mut View, words: &str, widest: f32, by: i32, what: &str) {
    ui.spacing_mut().item_spacing.x = 2.0;
    let last = Button::only_icon(icon::BACK, format!("Previous {what}")).quiet();
    if last.show(ui) {
        view.at = view.at.plus_months(-by);
    }
    let words = text(ui, words);
    let (_, at) = ui.allocate_space(vec2(widest + 4.0, 28.0));
    let at = Align2::CENTER_CENTER.anchor_size(at.center(), words.size());
    ui.painter()
        .galley(at.min, words, ui.visuals().text_color());
    let next = Button::only_icon(icon::FORWARD, format!("Next {what}")).quiet();
    if next.show(ui) {
        view.at = view.at.plus_months(by);
    }
}

/// The first one on the page with that year.
fn first_year(year: i32) -> i32 {
    (year - 1).div_euclid(12) * 12 + 1
}

/// The days on the page with this month, and how many places before them stay free. That is only so
/// in the first month of all, and the last one has fewer days.
fn days_around(month: Day, first_weekday: u8) -> (usize, Vec<Day>) {
    let first = month.first_of_month();
    let before = i32::from((first.weekday() + 7 - first_weekday) % 7);
    // (at the ends of time, the same day comes again and again)
    let all = (-before..7 * ROWS - before).map(|n| first.plus_days(n));
    let mut days: Vec<_> = all.collect();
    let free = days.iter().filter(|day| **day == days[0]).count() - 1;
    days.dedup();
    (free, days)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_day_is_below_its_name() {
        for first_weekday in 0..7 {
            for (year, month) in [(1, 1), (1, 2), (2027, 1), (9999, 12)] {
                let (free, days) = days_around(Day::new(year, month, 9).unwrap(), first_weekday);
                for (n, day) in days.iter().enumerate() {
                    let column = (n + free) % 7;
                    let weekday = (usize::from(first_weekday) + column) % 7;
                    assert_eq!(usize::from(day.weekday()), weekday, "{}", day.long());
                }
                assert!(days.len() + free <= 7 * ROWS as usize);
            }
        }
        // (January 1 of the year 1 is a Monday, and here the weeks start on Sunday)
        assert_eq!(days_around(Day::new(1, 1, 1).unwrap(), 6).0, 1);
    }
}
