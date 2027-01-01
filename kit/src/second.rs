//! The second row: what belongs to the open page or tab, such as back, the path of a folder and its
//! actions. (H2, H14, L3)

use crate::frame::Side;
use crate::header::{self, BUTTON};
use crate::icon;
use crate::look::look;
use crate::menu::{self, Command, Item};
use crate::own::{self, Bar, Fixed, FromShown, Own, Row, Size, Slot};
use crate::parts::{Field, short};
use crate::style::{self, dim, veil};
use crate::tip::Tip;
use egui::accesskit::AriaCurrent;
use egui::{
    Frame, Id, Panel, Popup, Rect, Role, Sense, Stroke, StrokeKind, Ui, WidgetInfo, pos2, vec2,
};

const HEIGHT: f32 = 46.0;
const SHAPE: f32 = 30.0;
const MARGIN: f32 = 8.0;
/// How narrow the path gets before the actions leave.
const PATH: f32 = 180.0;
/// How wide the search for only this page is. In a narrow window, it gives way to the path.
const SEARCH: f32 = 190.0;
const LEAST_SEARCH: f32 = 120.0;

/// The row below the header bar.
#[must_use = "it is only there after `show`"]
pub struct Second<'a, C> {
    nav: Vec<Command<C>>,
    path: Vec<Command<C>>,
    actions: Vec<Command<C>>,
    search: Option<(&'a str, &'a mut String)>,
    own: Option<Row<'a, C>>,
}

impl<C: Clone + PartialEq> Default for Second<'_, C> {
    fn default() -> Self {
        Self::new()
    }
}

impl<'a, C: Clone + PartialEq> Second<'a, C> {
    pub fn new() -> Self {
        Self {
            nav: Vec::new(),
            path: Vec::new(),
            actions: Vec::new(),
            search: None,
            own: None,
        }
    }

    /// Back, forward and up. Then they aren't in the header bar. (H3)
    pub fn nav(mut self, buttons: impl IntoIterator<Item = Command<C>>) -> Self {
        self.nav = buttons.into_iter().collect();
        self
    }

    /// The folders that lead to the open one, which is the last. Each opens what it names. If they
    /// have no room, the first ones are in a menu.
    pub fn path(mut self, parts: impl IntoIterator<Item = Command<C>>) -> Self {
        self.path = parts.into_iter().collect();
        self
    }

    /// Buttons with a word, the most used one first. What doesn't fit leaves, the last one first. All
    /// of them are in the main menu too. (M1)
    pub fn actions(mut self, buttons: impl IntoIterator<Item = Command<C>>) -> Self {
        self.actions = buttons.into_iter().collect();
        self
    }

    /// Buttons that people choose themselves, instead of `actions`. Call it after everything else. `all` is the
    /// main menu. (H20)
    pub fn own(mut self, own: &'a mut Own<C>, all: &[Item<C>]) -> Self {
        let fixed = |it: &Command<C>| Slot::Fixed(Fixed::Command(it.id.clone()));
        let before = self.nav.iter().map(fixed);
        let before = before.chain([Slot::Fixed(Fixed::Path)]).collect();
        let after = self.search.iter().map(|_| Slot::Fixed(Fixed::Search));
        let row = own.row(Bar::Top, all, before, after.collect());
        self.actions = row.commands();
        self.own = Some(row);
        self
    }

    /// A search for less than the whole app. `what` says what it searches, such as "Search this
    /// folder". (L3)
    pub fn search(mut self, what: &'a str, text: &'a mut String) -> Self {
        self.search = Some((what, text));
        self
    }

    /// Call it after the header bar. Returns what was clicked.
    pub fn show(self, ui: &mut Ui) -> Option<C> {
        let panel = Panel::top("kit-second")
            .exact_size(HEIGHT)
            .show_separator_line(false)
            .frame(Frame::NONE);
        let mut own = None;
        let chosen = panel.show(ui, |ui| self.row(ui, &mut own)).inner;
        if let Some(mut own) = own {
            own.note(ui);
        }
        chosen
    }

    fn row(mut self, ui: &mut Ui, after: &mut Option<Row<'a, C>>) -> Option<C> {
        crate::glass::is_at(ui, "kit-second");
        let row = ui.max_rect();
        let visuals = ui.visuals().clone();
        ui.painter().rect_filled(row, 0.0, veil(&visuals, 0.04));
        let line = Stroke::new(1.0, veil(&visuals, 0.12));
        ui.painter().hline(row.x_range(), row.bottom() - 0.5, line);

        let mut own = self.own.take();
        if let Some(own) = &mut own {
            own.of_bar(ui, row);
        }
        let is_on = own.as_ref().is_some_and(Row::is_on);
        let gap = own::gap(is_on, row.width());
        let mut slots: Vec<(usize, Part)> = match &own {
            Some(own) => own.parts(|it| match it {
                Fixed::Command(id) => self.nav.iter().position(|it| it.id == *id).map(Part::Nav),
                Fixed::Path => Some(Part::Path),
                Fixed::Search => Some(Part::Search),
                _ => None,
            }),
            None => {
                let nav = (0..self.nav.len()).map(Part::Nav);
                let actions = (0..self.actions.len()).map(Part::Action);
                let all = nav.chain([Part::Path]).chain(actions);
                let search = self.search.as_ref().map(|_| Part::Search);
                all.chain(search).enumerate().collect()
            }
        };
        let end = own.as_ref().map_or(0, |own| own.place_in_list(usize::MAX));
        let widths: Vec<f32> = (self.actions.iter().map(|it| own::width(ui, it))).collect();
        let size = |part: &Part| match part {
            Part::Nav(_) => Size::Is(BUTTON),
            Part::Path => Size::Fill(PATH),
            Part::Action(n) => Size::Is(widths[*n]),
            Part::Search => Size::Is(LEAST_SEARCH),
            Part::Space => own::space(is_on),
        };
        // (the edit mode has a dot at both ends, too)
        let lead = if is_on { gap } else { 0.0 };
        let room = row.width() - 2.0 * (MARGIN + lead);
        // The path gets narrower first, then the search, and then the actions leave. (H14)
        let left = |slots: &[(usize, Part)]| {
            let all = slots.iter().map(|(_, part)| size(part).least() + gap);
            room + gap - all.sum::<f32>()
        };
        while left(&slots) < 0.0
            && let Some(last) = slots.iter().rposition(|it| matches!(it.1, Part::Action(_)))
        {
            slots.remove(last);
        }
        let search = (LEAST_SEARCH + left(&slots)).clamp(LEAST_SEARCH, SEARCH);
        let size = |part: &Part| match part {
            Part::Search => Size::Is(search),
            // (a very narrow window has even less room for it)
            Part::Path => Size::Fill((PATH + left(&slots)).clamp(0.0, PATH)),
            part => size(part),
        };

        // The row is mirrored, but not the path and the arrows. (H18, H19)
        let is_mirrored = look(ui.ctx()).side == Side::Left;
        let all = slots.iter().map(|it| (it.0, matches!(it.1, Part::Nav(_))));
        let (order, gaps) = own::arrange(&all.collect::<Vec<_>>(), end, is_mirrored);
        let sizes: Vec<Size> = order.iter().map(|n| size(&slots[*n].1)).collect();
        let start = MARGIN + lead;
        let shares = own::share(&sizes, gap, room, row.width() / 2.0 - start);
        let (mut x, mut chosen, mut field) = (row.left() + start, None, self.search);
        let mut dots = vec![(x - gap / 2.0, gaps[0])];
        for ((n, width), next) in order.into_iter().zip(shares).zip(&gaps[1..]) {
            let (at, part) = slots[n];
            let place = Rect::from_min_size(pos2(x, row.top()), vec2(width, row.height()));
            let shape = Rect::from_center_size(place.center(), vec2(width, SHAPE));
            x += width + gap;
            dots.push((x - gap / 2.0, *next));
            let (command, name, id) = match part {
                Part::Path => {
                    let way = path(ui, shape, &self.path);
                    let Some(own) = own.as_mut().filter(|own| own.is_on()) else {
                        chosen = chosen.or(way);
                        continue;
                    };
                    own::mark(ui, shape, false);
                    let item = header::button(ui, place, shape, "second path", None, "", true);
                    item.widget_info(|| WidgetInfo::labeled(Role::Button, true, "Path"));
                    own.change(ui, item, at, "Path");
                    continue;
                }
                Part::Search => {
                    let Some((what, text)) = field.take() else {
                        continue;
                    };
                    if let Some(own) = own.as_mut().filter(|own| own.is_on()) {
                        own::mark(ui, shape, false);
                        let (id, icon) = ("second search", Some(icon::SEARCH));
                        let item = header::button(ui, place, shape, id, icon, "", true);
                        item.widget_info(|| WidgetInfo::labeled(Role::Button, true, what));
                        own.change(ui, item, at, what);
                        continue;
                    }
                    let id = Id::unique("kit-second-search");
                    let edit = Field::search(what, text).hint(what).id(id);
                    edit.at(ui, shape, place);
                    continue;
                }
                Part::Space => {
                    if let Some(own) = &mut own {
                        own.space(ui, place, shape, at);
                    }
                    continue;
                }
                Part::Nav(n) => (&self.nav[n], "", ("second nav", n)),
                Part::Action(n) => {
                    let action = &self.actions[n];
                    (action, action.label(), ("second action", n))
                }
            };
            let can_run = command.can_run() || is_on;
            match &own {
                Some(own) if is_on => own::mark(ui, shape, own.is_held(at)),
                _ => header::on(ui, shape, command),
            }
            let item = header::button(ui, place, shape, id, command.icon, name, can_run);
            item.widget_info(|| WidgetInfo::labeled(Role::Button, can_run, &command.name));
            if let Some(own) = &mut own {
                if is_on {
                    header::arrow(ui, shape, command);
                    own.change(ui, item, at, &command.name);
                    continue;
                }
                own.context(ui, &item, at);
            }
            chosen = chosen.or(header::press(ui, &item, shape, command));
            item.tip(header::about(ui, command));
        }
        if let Some(own) = &mut own {
            own.dots(ui, row, gap, &dots);
        }
        *after = own;
        chosen
    }
}

#[derive(Clone, Copy)]
enum Part {
    Nav(usize),
    Path,
    Action(usize),
    Search,
    Space,
}

impl FromShown for Part {
    fn own(n: usize) -> Self {
        Part::Action(n)
    }

    fn space() -> Self {
        Part::Space
    }
}

/// The path in its field. Its end matters most, so the start goes into a menu if it has no room.
fn path<C: Clone>(ui: &mut Ui, place: Rect, parts: &[Command<C>]) -> Option<C> {
    const PADDING: f32 = 8.0;
    const ARROW: f32 = 14.0;
    const ICON: f32 = 22.0;
    const REST: f32 = 30.0;
    let last = parts.len().checked_sub(1)?;
    let visuals = ui.visuals().clone();
    let round = style::round(ui.ctx(), 8.0);
    style::hollow(ui.painter(), &visuals, place, round, None);
    let name = |part: &Command<C>, room: f32| short(ui, &part.name, room.max(20.0));
    let width = |n: usize| {
        let icon = parts[n].icon.map_or(0.0, |_| ICON);
        let arrow = if n < last { ARROW } else { 0.0 };
        name(&parts[n], 220.0).size().x + 2.0 * PADDING + icon + arrow
    };
    let inner = place.shrink2(vec2(3.0, 0.0));
    let sum = |from: usize| (from..=last).map(width).sum::<f32>();
    let fits = |from: &usize| {
        let rest = if *from > 0 { REST } else { 0.0 };
        sum(*from) + rest <= inner.width()
    };
    let first = (0..=last).find(fits).unwrap_or(last);
    let (mut x, mut chosen) = (inner.left(), None);
    let id = Id::unique("kit-path");
    if first > 0 {
        let at = Rect::from_min_size(pos2(x, place.top()), vec2(REST, place.height()));
        x += REST;
        let item = ui.interact(at, id.with("rest"), Sense::click());
        item.widget_info(|| WidgetInfo::labeled(Role::Button, true, "Folders before this"));
        back(ui, &item, at);
        icon::REST.paint(ui.painter(), at, 17.0, visuals.text_color());
        let items: Vec<Item<C>> = parts[..first].iter().cloned().map(Item::Command).collect();
        chosen = menu::button(&item, false, &items);
        if !Popup::is_any_open(ui.ctx()) {
            item.tip("Folders before this");
        }
    }
    for (n, part) in parts.iter().enumerate().skip(first) {
        let is_last = n == last;
        let room = width(n).min(inner.right() - x);
        let arrow = if is_last { 0.0 } else { ARROW };
        let at = Rect::from_min_size(pos2(x, place.top()), vec2(room - arrow, place.height()));
        x += room;
        let item = ui.interact(at, id.with(n), Sense::click());
        let can_run = part.can_run();
        item.widget_info(|| WidgetInfo::labeled(Role::Link, can_run, &part.name));
        if is_last {
            ui.ctx().accesskit_node_builder(item.id, |node| {
                node.set_aria_current(AriaCurrent::Page);
            });
        }
        if can_run || item.has_focus() {
            back(ui, &item, at);
        }
        let color = match (can_run, is_last) {
            (false, _) => style::off(&visuals),
            (_, true) => visuals.text_color(),
            _ => dim(&visuals),
        };
        let mut left = at.left() + PADDING;
        if let Some(icon) = part.icon {
            let slot = Rect::from_min_size(pos2(left, at.top()), vec2(16.0, at.height()));
            icon.paint(ui.painter(), slot, 16.0, color);
            left += ICON;
        }
        let words = name(part, (at.right() - left - PADDING + 1.0).min(220.0));
        let is_cut = words.elided;
        let y = at.center().y - words.size().y / 2.0;
        ui.painter().galley(pos2(left, y), words, color);
        if !is_last {
            let slot = Rect::from_min_size(at.right_top(), vec2(ARROW, at.height()));
            icon::MORE.paint(ui.painter(), slot, 11.0, dim(&visuals));
        }
        if item.clicked() && !is_last && can_run {
            chosen = Some(part.id.clone());
        }
        if !can_run {
            item.tip(part.about(ui.ctx()));
        } else if is_cut {
            item.tip(&part.name);
        }
    }
    chosen
}

fn back(ui: &Ui, item: &egui::Response, rect: Rect) {
    let (painter, visuals) = (ui.painter(), ui.visuals());
    let (shape, round) = (rect.shrink2(vec2(1.0, 3.0)), style::round(ui.ctx(), 6.0));
    if item.hovered() {
        let part = if item.is_pointer_button_down_on() {
            0.24
        } else {
            0.13
        };
        painter.add(style::raised(painter, visuals, shape, round, part));
    }
    if style::has_ring(item) {
        painter.rect_stroke(shape, round, style::ring(visuals), StrokeKind::Inside);
    }
}
