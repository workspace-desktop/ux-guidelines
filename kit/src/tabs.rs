//! Tabs for documents, folders and the like, and the overview of all of them. (T1 to T3, T7 to T10)
//!
//! The kit keeps the tabs, so they work the same in every app: the order, which are pinned, and the
//! ones that were closed. An app only says what is in them.

use crate::frame::Side;
use crate::header::{self, BUTTON, Before};
use crate::icon::{self, Icon};
use crate::look::look;
use crate::menu::{self, Command, Item};
use crate::parts::{Button, Field, Folder, Picture, short, tell_chosen, uses_keys};
use crate::style::{self, dim, raised, veil};
use crate::tip::Tip;
use egui::epaint::{ClippedShape, text::TextOptions};
use egui::layers::ShapeIdx;
use egui::{
    Align2, CentralPanel, Context, Event, EventFilter, Frame, Id, Key, Modifiers, PointerButton,
    Popup, Pos2, Rect, Response, Role, ScrollArea, Sense, Shape, Stroke, StrokeKind, Ui, UiBuilder,
    Vec2, Visuals, WidgetInfo, emath::TSTransform, pos2, scroll_area::ScrollBarVisibility, vec2,
};
use std::collections::HashMap;
use std::sync::Arc;

/// How wide a tab is, and how narrow it gets. (H14)
const WIDE: f32 = 210.0;
pub(crate) const LEAST: f32 = 120.0;
/// A pinned tab with a short name, and one with only an icon. (T8, T10)
pub(crate) const PINNED: f32 = 92.0;
const PINNED_ICON: f32 = 40.0;
pub(crate) const APART: f32 = 4.0;
/// The button in a tab that closes it.
const CLOSE: f32 = 28.0;
/// How many closed tabs can be opened again.
const CLOSED: usize = 20;
/// The pictures in the overview.
const PICTURE: f32 = 210.0;
const BELOW: f32 = 40.0;
/// How long a page takes to become its picture there, and the other way round, in seconds. (C5)
const MOVES: f64 = 0.18;

/// What people can do with the open tab. All of it is in the main menu, see [`Tabs::menu`]. (T2, T3)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    Next,
    Previous,
    /// Pin it, or not any more.
    Pin,
    Left,
    Right,
    Duplicate,
    Close,
    CloseOthers,
    /// Open the one again that was closed last.
    Reopen,
    Overview,
}

#[derive(Clone, Debug)]
struct Tab {
    id: u64,
    name: String,
    icon: Option<Icon>,
    is_pinned: bool,
    /// There is something in it that isn't saved.
    is_changed: bool,
}

/// What was in a tab when it was seen last.
#[derive(Clone)]
struct Seen {
    shapes: Vec<ClippedShape>,
    place: Rect,
    /// The colors of that time. With those of another theme, nobody could read it.
    visuals: Arc<Visuals>,
}

/// The tabs without what is in them.
#[derive(Default)]
pub(crate) struct Strip {
    all: Vec<Tab>,
    /// The open one.
    now: u64,
    /// The one that opens after this frame, when there is a picture of the old one.
    next: Option<u64>,
    last_id: u64,
    /// The closed ones, and where they were.
    closed: Vec<(usize, Tab)>,
    /// The new copies, and what each is of.
    copied: Vec<(u64, u64)>,
    can_copy: bool,
    /// The one that somebody wants to close although it isn't saved.
    asks: Option<u64>,
    only_icons: bool,
    /// What a new one has.
    icon: Option<Icon>,
    /// The first one in the row that isn't pinned, if not all of them have room.
    first: usize,
    seen: HashMap<u64, Seen>,
    /// How full the picture with all letters is, and how they are drawn. (The pictures of the tabs
    /// need their letters in there.)
    letters: (f32, Option<(TextOptions, f32)>),
    is_overview: bool,
    /// The overview has just opened: it needs a picture of the open tab, and the keyboard goes to
    /// its search.
    needs_picture: bool,
    is_new: bool,
    search: String,
    /// The one in the overview that has the keyboard while somebody presses Delete.
    closes: Option<u64>,
    /// A command has just ended the overview. If that is the command for it, it stays closed.
    has_ended: bool,
    /// The overview as it was drawn last, and where the picture of each tab was in it.
    grid: Vec<ClippedShape>,
    pictures: HashMap<u64, Rect>,
    /// What had the keyboard before the overview, and what has it in there.
    before: Before,
    focused: Option<Id>,
    /// Where and when a click has opened a tab in the overview.
    clicked: Option<(Pos2, f64)>,
    /// Whether that or the open tab was there in the last frame, and since when.
    was_grid: bool,
    since: Option<f64>,
    /// The one that is pulled, and where in the tab it was grabbed.
    pulled: Option<(u64, f32)>,
}

/// The tabs of a window. `T` is what the app keeps for each of them.
pub struct Tabs<T> {
    pub(crate) strip: Strip,
    pages: HashMap<u64, T>,
    copy: Option<fn(&T) -> T>,
}

impl Strip {
    fn place(&self, id: u64) -> Option<usize> {
        self.all.iter().position(|tab| tab.id == id)
    }

    /// The one that is open, or will be after this frame.
    fn open(&self) -> u64 {
        self.next.unwrap_or(self.now)
    }

    fn at(&self) -> usize {
        self.place(self.open()).unwrap_or(0)
    }

    fn pinned(&self) -> usize {
        self.all.iter().filter(|tab| tab.is_pinned).count()
    }

    fn choose(&mut self, id: u64) {
        if self.is_overview && !self.needs_picture {
            // (nobody sees the old one now, so there is no need to wait)
            (self.now, self.next) = (id, None);
        } else {
            self.next = Some(id).filter(|id| *id != self.now);
        }
        self.is_overview = false;
    }

    /// Where a tab may go: pinned ones stay before the others. (T8)
    fn range(&self, tab: &Tab) -> std::ops::Range<usize> {
        match tab.is_pinned {
            true => 0..self.pinned(),
            false => self.pinned()..self.all.len(),
        }
    }

    fn move_to(&mut self, from: usize, to: usize) {
        let range = self.range(&self.all[from]);
        let to = to.clamp(range.start, range.end - 1);
        let tab = self.all.remove(from);
        self.all.insert(to, tab);
    }

    fn close(&mut self, n: usize, is_sure: bool) {
        if self.all.len() < 2 {
            return;
        }
        if self.all[n].is_changed && !is_sure {
            // (an answer is for the first question, so that one has to be over before the next)
            let first = self.asks.and_then(|id| self.place(id));
            let n = first.unwrap_or(n);
            self.choose(self.all[n].id);
            self.asks = Some(self.all[n].id);
            return;
        }
        let tab = self.all.remove(n);
        self.seen.remove(&tab.id);
        if self.open() == tab.id {
            // (the one that is in its place now)
            self.now = self.all[n.min(self.all.len() - 1)].id;
            self.next = None;
        }
        self.closed.push((n, tab));
    }

    fn run(&mut self, n: usize, act: Act) {
        let Some(tab) = self.all.get(n) else {
            return;
        };
        let (id, count) = (tab.id, self.all.len());
        match act {
            Act::Next => self.choose(self.all[(n + 1) % count].id),
            Act::Previous => self.choose(self.all[(n + count - 1) % count].id),
            Act::Pin => {
                self.all[n].is_pinned ^= true;
                // (to the end of the pinned ones, or to the start of the others)
                let tab = self.all.remove(n);
                let to = self.pinned();
                self.all.insert(to, tab);
            }
            Act::Left => self.move_to(n, n.saturating_sub(1)),
            Act::Right => self.move_to(n, n + 1),
            // (only the app knows how)
            Act::Duplicate if !self.can_copy => {}
            Act::Duplicate => {
                self.last_id += 1;
                let copy = Tab {
                    id: self.last_id,
                    is_pinned: false,
                    ..tab.clone()
                };
                self.copied.push((copy.id, id));
                self.all.push(copy);
                self.choose(self.last_id);
            }
            Act::Close => self.close(n, false),
            Act::CloseOthers => {
                // (nothing that is pinned or not saved)
                for n in (0..count).rev() {
                    let tab = &self.all[n];
                    if tab.id != id && !tab.is_pinned && !tab.is_changed {
                        self.close(n, false);
                    }
                }
                self.choose(id);
            }
            Act::Reopen => {
                if let Some((n, tab)) = self.closed.pop() {
                    let id = tab.id;
                    let range = self.range(&tab);
                    // (`range` is without this one)
                    self.all.insert(n.clamp(range.start, range.end), tab);
                    self.choose(id);
                }
            }
            Act::Overview if self.has_ended => {}
            Act::Overview => {
                self.is_overview = !self.is_overview;
                (self.is_new, self.needs_picture) = (self.is_overview, self.is_overview);
                self.search.clear();
            }
        }
    }

    /// The commands for a tab. In its right-click menu, those that go to another one are left out.
    fn commands(&self, n: usize, is_all: bool) -> Vec<Item<Act>> {
        let tab = &self.all[n];
        let range = self.range(tab);
        let (ctrl, shift) = (Modifiers::COMMAND, Modifiers::SHIFT);
        let has_more = self.all.len() > 1;
        let only = "This is the only tab";
        let pin = if tab.is_pinned {
            "Unpin tab"
        } else {
            "Pin tab"
        };
        let keys = |command: Command<Act>, with, key| match is_all {
            true => command.keys(with, key),
            false => command,
        };
        let mut all: Vec<Item<Act>> = vec![
            Command::new(Act::Pin, pin).icon(icon::PIN).into(),
            Command::new(Act::Left, "Move tab left")
                .icon(icon::LEFT)
                .needs(n > range.start, "It is the first one already")
                .into(),
            Command::new(Act::Right, "Move tab right")
                .icon(icon::RIGHT)
                .needs(n + 1 < range.end, "It is the last one already")
                .into(),
        ];
        if self.can_copy {
            let copy = Command::new(Act::Duplicate, "Duplicate tab");
            all.push(copy.icon(icon::COPY).into());
        }
        all.push(Item::Line);
        let close = Command::new(Act::Close, "Close tab").icon(icon::CLOSE);
        all.push(keys(close, ctrl, Key::W).needs(has_more, only).into());
        let others = Command::new(Act::CloseOthers, "Close other tabs").icon(icon::CLOSE_OTHERS);
        all.push(others.needs(has_more, only).into());
        if !is_all {
            return all;
        }
        let reopen = Command::new(Act::Reopen, "Open closed tab again").icon(icon::UNDO);
        let reopen = reopen.keys(ctrl | shift, Key::T);
        let has_closed = !self.closed.is_empty();
        all.push(reopen.needs(has_closed, "No tab was closed").into());
        all.push(Item::Line);
        for (act, name, icon, with) in [
            (Act::Next, "Next tab", icon::FORWARD, ctrl),
            (Act::Previous, "Previous tab", icon::BACK, ctrl | shift),
        ] {
            let go = Command::new(act, name).icon(icon).keys(with, Key::Tab);
            all.push(go.needs(has_more, only).into());
        }
        let overview = Command::new(Act::Overview, "Overview of all tabs").icon(icon::TILES);
        all.push(overview.keys(ctrl | shift, Key::O).into());
        all
    }

    /// Which of them have room, with the place and the width of each. The open one always has. Pinned
    /// ones leave last. (H14)
    fn plan(&mut self, room: f32) -> Vec<(usize, f32, f32)> {
        let pin = if self.only_icons { PINNED_ICON } else { PINNED };
        let (count, at) = (self.all.len(), self.at());
        let mut pinned = self.pinned();
        let others = count - pinned;
        let is_pinned = at < pinned;
        let fits = |pinned: usize| {
            let room = room - pinned as f32 * (pin + APART) + APART;
            (room / (LEAST + APART)).max(0.0) as usize
        };
        // (one place for the open tab, and for another one if both have room)
        let needs = if is_pinned { 0 } else { 1 };
        while pinned > 0 && fits(pinned) < needs.min(others) {
            pinned -= 1;
        }
        while pinned > 1 && pinned as f32 * (pin + APART) - APART > room {
            pinned -= 1;
        }
        let shown = fits(pinned).max(needs).min(others);
        let of_pinned = match is_pinned && at >= pinned {
            true => at + 1 - pinned..at + 1,
            false => 0..pinned,
        };
        let start = self.pinned();
        // (the others only move if the open one has no room otherwise: N4)
        let last = (count - shown).max(start);
        self.first = self.first.clamp(start, last);
        if !is_pinned && shown > 0 {
            self.first = self
                .first
                .clamp((at + 1).saturating_sub(shown).max(start), at);
        }
        let left = room - of_pinned.len() as f32 * (pin + APART);
        let width = match shown {
            0 => 0.0,
            _ => (left + APART) / shown as f32 - APART,
        };
        let width = width.min(WIDE);
        let mut x = 0.0;
        let all = of_pinned.chain(self.first..self.first + shown);
        let all = all.map(|n| {
            let width = if n < start { pin } else { width };
            let from = x;
            x += width + APART;
            (n, from, width)
        });
        all.collect()
    }

    pub(crate) fn len(&self) -> usize {
        self.all.len()
    }

    pub(crate) fn toggle_overview(&mut self) {
        self.run(0, Act::Overview);
    }

    /// The menu of the only tab, which looks like a title. (H11)
    pub(crate) fn title_menu(&mut self, item: &Response) {
        if let Some(act) = menu::context(item, &self.commands(0, false)) {
            self.run(0, act);
        }
    }

    /// The row of tabs in the header bar.
    pub(crate) fn show(&mut self, ui: &mut Ui, place: Rect) {
        let id = Id::unique("kit-tabs");
        ui.ctx().accesskit_node_builder(id, |node| {
            node.set_role(Role::TabList);
            node.set_label("Tabs");
        });
        if !ui.input(|i| i.pointer.primary_down()) {
            self.pulled = None;
        }
        let plan = self.plan(place.width());
        let of = |tab: u64| id.with(tab);
        // One stop for the Tab key, and the left and right keys go to the tabs beside it. (K5)
        let focused = (self.all.iter()).find(|tab| ui.memory(|m| m.has_focus(of(tab.id))));
        if let Some(focused) = focused.map(|tab| tab.id) {
            let arrows = EventFilter {
                horizontal_arrows: true,
                ..Default::default()
            };
            ui.memory_mut(|m| m.set_focus_lock_filter(of(focused), arrows));
            let n = self.place(focused).unwrap_or(0);
            // (a right-click menu needs them for itself)
            let has_menu = Popup::is_any_open(ui.ctx());
            let pressed = |key| !has_menu && ui.input(|i| i.key_pressed(key) && !i.modifiers.any());
            let to = match (pressed(Key::ArrowLeft), pressed(Key::ArrowRight)) {
                (true, false) => n.checked_sub(1),
                (false, true) => Some(n + 1),
                _ => None,
            };
            if let Some(to) = to.and_then(|to| self.all.get(to)).map(|tab| tab.id) {
                self.choose(to);
                ui.memory_mut(|m| m.request_focus(of(to)));
            } else if focused != self.open() {
                ui.memory_mut(|m| m.request_focus(of(self.open())));
            }
        }
        let (mut act, mut swap) = (None, None);
        let mut plain = Vec::new();
        let open = self.open();
        let pointer = ui.input(|i| i.pointer.interact_pos());
        // (the one that is pulled is above the others)
        let pulled = self.pulled.map(|(id, ..)| id);
        let (above, rest): (Vec<_>, Vec<_>) =
            (plan.iter()).partition(|(n, ..)| Some(self.all[*n].id) == pulled);
        for (n, x, width) in rest.into_iter().chain(above).copied() {
            let tab = self.all[n].clone();
            let at = Rect::from_min_size(
                pos2(place.left() + x, place.top()),
                vec2(width, place.height()),
            );
            let sense = match tab.id == open {
                true => Sense::click_and_drag(),
                false => Sense::CLICK | Sense::DRAG,
            };
            let item = ui.interact(at, of(tab.id), sense);
            let mut shape = Rect::from_center_size(at.center(), vec2(width, BUTTON));
            if item.clicked() || item.drag_started_by(PointerButton::Primary) {
                self.choose(tab.id);
            }
            if let Some(now) = pointer.filter(|_| item.dragged_by(PointerButton::Primary)) {
                let pressed = ui.input(|i| i.pointer.press_origin()).unwrap_or(now);
                let (_, grabbed) = *self.pulled.get_or_insert((tab.id, pressed.x - at.left()));
                let to = place.left()..=(place.right() - width).max(place.left());
                let left = (now.x - grabbed).clamp(*to.start(), *to.end());
                shape = shape.translate(vec2(left - shape.left(), 0.0));
                // (it takes the place that its middle is on)
                let middle = shape.center().x - place.left();
                let over = plan
                    .iter()
                    .find(|(_, x, wide)| (*x..x + wide).contains(&middle));
                let range = self.range(&tab);
                swap = over
                    .filter(|(to, ..)| *to != n && range.contains(to))
                    .map(|(to, ..)| (n, *to));
                let _ = item
                    .clone()
                    .on_hover_and_drag_cursor(egui::CursorIcon::Grabbing);
            }
            // (the pointer is still on the tab when it is on its button)
            let is_lit = tab.id == open || item.contains_pointer() || style::has_ring(&item);
            if !is_lit {
                plain.push(n);
            }
            act = self
                .tab(ui, &item, shape, &tab, (tab.id == open, is_lit))
                .map(|act| (n, act))
                .or(act);
            if item.middle_clicked() && !tab.is_pinned {
                act = Some((n, Act::Close));
            }
            let commands = self.commands(n, false);
            act = menu::context(&item, &commands).map(|act| (n, act)).or(act);
            if self.pulled.is_none() {
                item.tip(&tab.name);
            }
        }
        // A tab without a shape needs something between it and the next one.
        for two in plan.windows(2) {
            if two.iter().all(|(n, ..)| plain.contains(n)) && self.pulled.is_none() {
                let x = place.left() + two[1].1 - APART / 2.0;
                let high = place.center().y - 8.0..=place.center().y + 8.0;
                let line = Stroke::new(1.0, veil(ui.visuals(), 0.16));
                ui.painter().vline(x, high, line);
            }
        }
        if let Some((from, to)) = swap {
            self.move_to(from, to);
            ui.ctx().request_repaint();
        }
        if let Some((n, act)) = act {
            self.run(n, act);
            ui.ctx().request_repaint();
        }
    }

    /// Only the open one and the one under the pointer have a shape and a button. The others are an
    /// icon and a name, or the bar gets restless. Returns what its button does. (T1)
    fn tab(
        &self,
        ui: &Ui,
        item: &Response,
        shape: Rect,
        tab: &Tab,
        (is_open, is_lit): (bool, bool),
    ) -> Option<Act> {
        let (painter, visuals) = (ui.painter(), ui.visuals());
        let round = style::round(ui.ctx(), 8.0);
        if is_open {
            // (the brightest one, which is the one with the least gray on paper)
            let part = if visuals.dark_mode { 0.3 } else { 0.02 };
            style::tab(painter, visuals, shape, round, part);
        } else if is_lit {
            painter.add(raised(painter, visuals, shape, round, 0.12));
            painter.rect_stroke(shape, round, style::rim(visuals), StrokeKind::Inside);
        }
        if style::has_ring(item) {
            painter.rect_stroke(shape, round, style::ring(visuals), StrokeKind::Inside);
        }
        let label = match (tab.is_pinned, tab.is_changed) {
            (false, false) => tab.name.clone(),
            (true, false) => format!("{}, pinned", tab.name),
            (false, true) => format!("{}, not saved", tab.name),
            (true, true) => format!("{}, pinned, not saved", tab.name),
        };
        item.widget_info(|| WidgetInfo::selected(Role::Tab, true, is_open, &label));
        tell_chosen(item, is_open);
        // (its name can always be read: C3)
        let color = visuals.text_color();
        let slot = |x: f32, width: f32| {
            Rect::from_min_size(pos2(x, shape.top()), vec2(width, shape.height()))
        };
        if tab.is_pinned && self.only_icons {
            let icon = tab.icon.unwrap_or(icon::PIN);
            icon.paint(painter, shape, 18.0, color);
            return None;
        }
        // If the window buttons are on the left, its button is there too, and its name is at the other
        // end. (H18)
        let is_mirrored = look(ui.ctx()).side == Side::Left;
        let (mut left, mut right) = (shape.left() + 10.0, shape.right() - 10.0);
        let mut act = None;
        if !tab.is_pinned {
            // (its room is there all the time, so the name never moves or gets shorter: N2)
            let hit = match is_mirrored {
                true => slot(shape.left() + 1.0, CLOSE),
                false => slot(shape.right() - CLOSE - 1.0, CLOSE),
            };
            if is_lit {
                act = close(ui, item.id, hit, &tab.name).then_some(Act::Close);
            }
            match is_mirrored {
                true => left = hit.right() + 2.0,
                false => right = hit.left() - 2.0,
            }
        }
        if tab.is_changed {
            let x = if is_mirrored { left + 5.0 } else { right - 5.0 };
            let at = pos2(x, shape.center().y);
            painter.circle_filled(at, 4.0, style::accent(visuals));
            match is_mirrored {
                true => left += 14.0,
                false => right -= 14.0,
            }
        }
        let icon = match tab.is_pinned {
            true => Some(icon::PIN),
            false => tab.icon,
        };
        let of_icon = icon.map_or(0.0, |_| 16.0 + 7.0);
        let name = short(ui, &tab.name, right - left - of_icon);
        if is_mirrored {
            left = (right - name.size().x - of_icon).max(left);
        }
        if let Some(icon) = icon {
            let color = if is_open { color } else { dim(visuals) };
            paint_icon(ui, slot(left, 16.0), 16.0, icon, color);
            left += of_icon;
        }
        let at = Align2::LEFT_CENTER.anchor_size(pos2(left, shape.center().y), name.size());
        painter.galley(at.min, name, color);
        act
    }

    /// The keys of the overview come before the shortcuts of the app, which are for the page that
    /// nobody can see then.
    pub(crate) fn take_keys(&mut self, ctx: &Context) {
        (self.closes, self.has_ended) = (None, false);
        self.pass_focus(ctx);
        if !self.is_overview || Popup::is_any_open(ctx) || ctx.text_edit_focused() {
            return;
        }
        // (also if something else has the keyboard, as nobody can see what it would delete)
        let mut is_pressed = false;
        ctx.input_mut(|i| {
            i.events.retain(|event| match event {
                Event::Key {
                    key: Key::Delete,
                    pressed: true,
                    modifiers,
                    ..
                } => {
                    is_pressed |= !modifiers.any();
                    false
                }
                _ => true,
            });
        });
        let focused = ctx.memory(|m| m.focused());
        let is_it = |tab: &&Tab| focused == Some(Id::unique(("kit-overview", tab.id)));
        self.closes = self.all.iter().find(is_it).map(|tab| tab.id);
        self.closes.take_if(|_| !is_pressed);
    }

    /// After the overview, the keyboard goes back to where it was. (K7)
    fn pass_focus(&mut self, ctx: &Context) {
        let (uses_keys, button) = (uses_keys(ctx), header::button_id("overview"));
        if self.is_overview {
            self.before.remember(ctx);
            return;
        }
        let before = &mut self.before;
        if before.is_empty() {
            before.check(ctx, button);
            return;
        }
        // (a question may have it already)
        let focused = ctx.memory(|m| m.focused());
        if focused.is_some() && focused != self.focused {
            before.forget();
        } else if uses_keys {
            before.give_back(ctx, button);
        } else {
            before.give_back_after_click(ctx);
        }
    }

    pub(crate) fn end_overview(&mut self) {
        self.has_ended |= std::mem::take(&mut self.is_overview);
    }

    /// When the picture with all letters is full, or the theme or the size changes, egui starts it
    /// again, and the letters get other places there.
    fn renew_letters(&mut self, ui: &Ui) {
        let full = ui.fonts(|fonts| fonts.font_atlas_fill_ratio());
        let how = Some((ui.visuals().text_options, ui.pixels_per_point()));
        let (was_full, was) = std::mem::replace(&mut self.letters, (full, how));
        if full >= was_full && how == was {
            return;
        }
        for it in self.seen.values_mut().flat_map(|seen| &mut seen.shapes) {
            renew(ui, &mut it.shape);
        }
        // (that is only there for a moment, and some of it is smaller than it was)
        self.grid.clear();
    }

    /// How far the page has become its picture or the other way round, from 0 to 1.
    fn moved(&mut self, ui: &Ui, is_grid: bool) -> f32 {
        let now = ui.input(|i| i.time);
        if std::mem::replace(&mut self.was_grid, is_grid) != is_grid {
            self.since = Some(now).filter(|_| !look(ui.ctx()).is_calm);
        }
        let Some(since) = self.since else {
            return 1.0;
        };
        let part = ((now - since) / MOVES) as f32;
        if part >= 1.0 {
            self.since = None;
            return 1.0;
        }
        ui.ctx().request_repaint();
        // (fast at first, and it comes to rest slowly)
        1.0 - (1.0 - part).powi(3)
    }

    /// The open page shrinks to its picture, and the others appear around that.
    fn shrink(&self, ui: &Ui, part: f32) {
        let (Some(seen), Some(to)) = (self.seen.get(&self.now), self.pictures.get(&self.now))
        else {
            return;
        };
        let whole = ui.max_rect();
        cover(ui, whole, 1.0 - part);
        let view = seen.place.lerp_towards(to, part);
        let round = style::round(ui.ctx(), 7.0);
        let back = crate::glass::page(ui, &seen.visuals, view, round);
        ui.painter().add(back);
        paint_seen(ui, seen, view);
        let edge = Stroke::new(1.0, veil(&seen.visuals, 0.2));
        ui.painter()
            .rect_stroke(view, round, edge, StrokeKind::Inside);
    }

    /// The other way round, with the page itself. It was drawn after `from`, and can be used already.
    fn grow(&self, ui: &Ui, from: usize, back: ShapeIdx, part: f32) {
        let whole = ui.max_rect();
        let small = Rect::from_center_size(whole.center(), whole.size() * 0.9);
        let small = self.pictures.get(&self.now).copied().unwrap_or(small);
        let view = small.lerp_towards(&whole, part);
        let to_view = fit(whole, view);
        let round = style::round(ui.ctx(), 7.0);
        let mut below = Vec::new();
        let visuals = ui.visuals();
        let painter = ui.painter();
        below.push(Shape::rect_filled(
            whole,
            0.0,
            visuals.window_fill.gamma_multiply(part),
        ));
        below.push(crate::glass::page(ui, visuals, view, round));
        let edge = Stroke::new(1.0, veil(visuals, 0.2 * (1.0 - part)));
        below.push(Shape::rect_stroke(view, round, edge, StrokeKind::Outside));
        painter.set(back, Shape::Vec(below));
        ui.ctx().graphics_mut(|all| {
            let all = all.entry(ui.layer_id());
            for n in from..all.next_idx().0 {
                all.mutate_shape(ShapeIdx(n), |it| {
                    it.clip_rect = (to_view * it.clip_rect).intersect(view);
                    it.shape.transform(to_view);
                });
            }
        });
    }

    /// Returns whether somebody wants a new tab.
    fn overview(&mut self, ui: &mut Ui, has_new: bool) -> bool {
        const MARGIN: f32 = 16.0;
        const GAP: f32 = 16.0;
        /// The outline of the last one needs it.
        const EDGE: f32 = 4.0;
        crate::glass::below_overview(ui);
        let mut wants_new = false;
        let whole = ui.max_rect().shrink2(vec2(MARGIN, 12.0));
        let mut inside = ui.new_child(UiBuilder::new().max_rect(whole).id_salt("overview"));
        let ui = &mut inside;
        let is_escape = !Popup::is_any_open(ui.ctx())
            && self.search.is_empty()
            && ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
        let mut ends = is_escape;
        ui.horizontal(|ui| {
            let field = Field::search("Search the tabs", &mut self.search);
            let field = field.id(Id::unique("kit-overview-search"));
            let item = field.width(280.0).show(ui);
            if std::mem::take(&mut self.is_new) {
                item.request_focus();
            }
            ends |= item.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
            ui.add_space(8.0);
            if has_new {
                wants_new = Button::new("New tab").icon(icon::ADD).show(ui);
            }
        });
        ui.add_space(10.0);
        let part = self.search.to_lowercase();
        let has_part = |n: &usize| self.all[*n].name.to_lowercase().contains(&part);
        let shown: Vec<usize> = (0..self.all.len()).filter(has_part).collect();
        if ends && !is_escape {
            // (Enter opens the first one that was found)
            match shown.first() {
                Some(n) if !part.is_empty() => self.choose(self.all[*n].id),
                _ => {}
            }
            return wants_new;
        }
        if is_escape {
            self.is_overview = false;
            return false;
        }
        if shown.is_empty() {
            crate::parts::empty(ui, icon::SEARCH, "No tab is called like that", "", None);
            return wants_new;
        }
        let mut act = None;
        let ids: Vec<u64> = self.all.iter().map(|tab| tab.id).collect();
        let of = |n: usize| Id::unique(("kit-overview", ids[n]));
        let focused = (shown.iter()).position(|n| ui.memory(|m| m.has_focus(of(*n))));
        // The pictures grow to fill the width. (T7)
        let sizes = |room: f32| {
            let across = (((room + GAP) / (PICTURE + GAP)) as usize).max(1);
            let width = ((room + GAP) / across as f32 - GAP).min(1.6 * PICTURE);
            (across, width, width * 0.62 + BELOW)
        };
        let view = ui.available_height();
        let lines = |across: usize| shown.len().div_ceil(across) as f32;
        // (known before the first frame, so that nothing moves in the second one)
        let (across, _, high) = sizes(ui.available_width() - 4.0);
        let is_long = lines(across) * (high + EDGE + GAP) - GAP > view;
        let mut area = ScrollArea::vertical().auto_shrink(false);
        area = area.scroll_bar_visibility(match is_long {
            true => ScrollBarVisibility::AlwaysVisible,
            false => ScrollBarVisibility::AlwaysHidden,
        });
        if is_long && self.pictures.is_empty() {
            // It opens where the open tab is, and doesn't scroll there first.
            let bar = ui.spacing().scroll.allocated_width();
            let (across, _, high) = sizes(ui.available_width() - 4.0 - bar);
            let open = shown.iter().position(|n| self.all[*n].id == self.now);
            let (line, high) = (open.unwrap_or(0) / across, high + EDGE + GAP);
            let most = (lines(across) * high - GAP - view).max(0.0);
            let middle = line as f32 * high + (high - GAP - view) / 2.0;
            area = area.vertical_scroll_offset(middle.clamp(0.0, most));
        }
        area.show(ui, |ui| {
            let room = ui.available_width() - 4.0;
            let (across, width, high) = sizes(room);
            ui.spacing_mut().item_spacing = Vec2::splat(GAP);
            // One stop for the Tab key, and the arrow keys go through them. (K5)
            let mut to = None;
            // (a right-click menu needs them for itself)
            if let Some(now) = focused.filter(|_| !Popup::is_any_open(ui.ctx())) {
                let arrows = EventFilter {
                    horizontal_arrows: true,
                    vertical_arrows: true,
                    ..Default::default()
                };
                ui.memory_mut(|m| m.set_focus_lock_filter(of(shown[now]), arrows));
                let pressed = |key| ui.input(|i| i.key_pressed(key) && !i.modifiers.any());
                let last = shown.len() - 1;
                to = match () {
                    _ if pressed(Key::ArrowLeft) => now.checked_sub(1),
                    _ if pressed(Key::ArrowRight) => Some(now + 1),
                    _ if pressed(Key::ArrowUp) => now.checked_sub(across),
                    _ if pressed(Key::ArrowDown) && now / across < last / across => {
                        Some((now + across).min(last))
                    }
                    _ if pressed(Key::Home) => Some(0),
                    _ if pressed(Key::End) => Some(last),
                    _ => None,
                };
                to = to.filter(|to| *to <= last);
            }
            if let Some(to) = to {
                ui.memory_mut(|m| m.request_focus(of(shown[to])));
            }
            let open = shown.iter().position(|n| self.all[*n].id == self.now);
            let stop = shown[to.or(focused).or(open).unwrap_or(0)];
            for line in shown.chunks(across) {
                // (with the edge of the last one)
                let size = vec2(room, high + EDGE);
                let (_, rect) = ui.allocate_space(size);
                for (n, tab) in line.iter().enumerate() {
                    let corner = rect.min + vec2(2.0 + n as f32 * (width + GAP), 2.0);
                    let at = Rect::from_min_size(corner, vec2(width, high));
                    let is_stop = *tab == stop;
                    if is_stop && to.is_some() {
                        ui.scroll_to_rect(at.expand(GAP), None);
                    }
                    let did = self.picture(ui, at, *tab, is_stop);
                    act = did.map(|act| (*tab, act)).or(act);
                }
            }
        });
        match act {
            Some((n, None)) => {
                self.clicked = ui.input(|i| {
                    let at = i.pointer.interact_pos();
                    let at = at.filter(|_| i.pointer.primary_clicked());
                    at.map(|at| (at, i.time))
                });
                self.choose(self.all[n].id);
            }
            Some((n, Some(act))) => {
                let count = self.all.len();
                self.run(n, act);
                // (the keyboard goes on with the one that is in its place now)
                if let Some(at) = focused.filter(|at| shown[*at] == n)
                    && self.all.len() < count
                {
                    let next = shown.get(at + 1).or(at.checked_sub(1).map(|at| &shown[at]));
                    let next = next.map_or(Id::unique("kit-overview-search"), |next| of(*next));
                    ui.memory_mut(|m| m.request_focus(next));
                }
            }
            None => {}
        }
        wants_new
    }

    /// A tab in the overview. Returns what to do with it, or nothing to open it.
    fn picture(&mut self, ui: &mut Ui, rect: Rect, n: usize, is_stop: bool) -> Option<Option<Act>> {
        let (tab, is_open) = (self.all[n].clone(), self.all[n].id == self.now);
        let id = Id::unique(("kit-overview", tab.id));
        let sense = if is_stop {
            Sense::click()
        } else {
            Sense::CLICK
        };
        let item = ui.interact(rect, id, sense);
        let label = if tab.is_pinned {
            format!("{}, pinned", tab.name)
        } else {
            tab.name.clone()
        };
        item.widget_info(|| WidgetInfo::selected(Role::ListItem, true, is_open, &label));
        tell_chosen(&item, is_open);
        let (painter, visuals) = (ui.painter(), ui.visuals());
        let round = style::round(ui.ctx(), 12.0);
        if is_open {
            style::chosen(painter, visuals, rect, round);
        } else {
            let part = if item.hovered() { 0.14 } else { 0.06 };
            painter.add(raised(painter, visuals, rect, round, part));
            painter.rect_stroke(rect, round, style::rim(visuals), StrokeKind::Inside);
        }
        let mut view = rect.shrink(6.0);
        view.max.y = rect.bottom() - BELOW;
        let inner = style::round(ui.ctx(), 7.0);
        self.pictures.insert(tab.id, view);
        match self.seen.get(&tab.id) {
            Some(seen) => {
                painter.add(crate::glass::page(ui, &seen.visuals, view, inner));
                paint_seen(ui, seen, view.shrink(1.0));
            }
            None => {
                painter.add(crate::glass::page(ui, visuals, view, inner));
                let icon = tab.icon.unwrap_or(icon::FILE);
                icon.paint(painter, view, 48.0, style::mark(visuals, 0.4));
            }
        }
        let edge = Stroke::new(1.0, veil(visuals, 0.2));
        painter.rect_stroke(view, inner, edge, StrokeKind::Inside);
        let row = Rect::from_min_max(
            pos2(rect.left() + 6.0, view.bottom()),
            rect.max - vec2(6.0, 0.0),
        );
        let mut act = None;
        let mut right = row.right();
        // (both are in the right-click menu too, for the keyboard)
        if !tab.is_pinned && self.all.len() > 1 {
            let hit = Rect::from_min_max(pos2(right - 32.0, row.top()), pos2(right, row.bottom()));
            act = close(ui, id, hit, &tab.name).then_some(Some(Act::Close));
            right = hit.left();
        }
        let hit = Rect::from_min_max(pos2(right - 32.0, row.top()), pos2(right, row.bottom()));
        let name = if tab.is_pinned { "Unpin" } else { "Pin" };
        let icon = if tab.is_pinned {
            icon::PINNED
        } else {
            icon::PIN
        };
        if small(
            ui,
            id.with("pin"),
            hit,
            icon,
            &format!("{name} {}", tab.name),
            name,
        ) {
            act = Some(Some(Act::Pin));
        }
        let mut left = row.left() + 6.0;
        if let Some(icon) = tab.icon {
            let slot = Rect::from_min_size(pos2(left, row.top()), vec2(18.0, row.height()));
            paint_icon(ui, slot, 17.0, icon, visuals.text_color());
            left += 25.0;
        }
        let words = short(ui, &tab.name, hit.left() - 4.0 - left);
        let at = Align2::LEFT_CENTER.anchor_size(pos2(left, row.center().y), words.size());
        painter.galley(at.min, words, visuals.text_color());
        if style::has_ring(&item) {
            let round = style::round(ui.ctx(), 14.0);
            let ring = style::ring(visuals);
            painter.rect_stroke(rect.expand(2.0), round, ring, StrokeKind::Inside);
        }
        if self.closes.take_if(|id| *id == tab.id).is_some() && !tab.is_pinned {
            act = Some(Some(Act::Close));
        }
        act = act.or(menu::context(&item, &self.commands(n, false)).map(Some));
        act.or(item.clicked().then_some(None))
    }
}

/// A folder looks the same in a tab as in a list.
fn paint_icon(ui: &Ui, rect: Rect, size: f32, icon: Icon, color: egui::Color32) {
    if icon == icon::FOLDER {
        let rect = Rect::from_center_size(rect.center(), Vec2::splat(size + 2.0));
        let folder = Picture::Folder(Folder::new(ui));
        folder.paint(ui, rect, Id::unique("kit-tab-folder"), None);
    } else {
        icon.paint(ui.painter(), rect, size, color);
    }
}

fn renew(ui: &Ui, shape: &mut Shape) {
    match shape {
        Shape::Text(text) => {
            let job = (*text.galley.job).clone();
            text.galley = ui.fonts_mut(|fonts| fonts.layout_job(job));
        }
        Shape::Vec(all) => all.iter_mut().for_each(|it| renew(ui, it)),
        _ => {}
    }
}

/// Makes `page` as large as `view`, which shows its upper left corner.
fn fit(page: Rect, view: Rect) -> TSTransform {
    let size = page.size().max(Vec2::splat(1.0));
    let scale = (view.width() / size.x).max(view.height() / size.y);
    TSTransform::new(view.min.to_vec2() - page.min.to_vec2() * scale, scale)
}

/// Hides what is below it by this much.
fn cover(ui: &Ui, rect: Rect, part: f32) {
    let color = ui.visuals().window_fill.gamma_multiply(part);
    ui.painter().rect_filled(rect, 0.0, color);
}

/// What was in a tab, but smaller, in the upper left corner of `view`.
fn paint_seen(ui: &Ui, seen: &Seen, view: Rect) {
    let to_view = fit(seen.place, view);
    let view = view.intersect(ui.clip_rect());
    for ClippedShape {
        clip_rect, shape, ..
    } in seen.shapes.iter()
    {
        let clip = (to_view * *clip_rect).intersect(view);
        if clip.is_positive() {
            let mut shape = shape.clone();
            shape.transform(to_view);
            ui.painter().with_clip_rect(clip).add(shape);
        }
    }
}

fn close(ui: &Ui, id: Id, hit: Rect, name: &str) -> bool {
    small(
        ui,
        id.with("close"),
        hit,
        icon::CLOSE,
        &format!("Close {name}"),
        "Close",
    )
}

/// A small button in something that can be clicked too. The keyboard has other ways for what it does.
fn small(ui: &Ui, id: Id, hit: Rect, icon: Icon, name: &str, tip: &str) -> bool {
    let item = ui.interact(hit, id, Sense::CLICK);
    item.widget_info(|| WidgetInfo::labeled(Role::Button, true, name));
    let (painter, visuals) = (ui.painter(), ui.visuals());
    let shape = Rect::from_center_size(hit.center(), Vec2::splat(22.0));
    if item.hovered() {
        let part = if item.is_pointer_button_down_on() {
            0.34
        } else {
            0.22
        };
        painter.add(raised(
            painter,
            visuals,
            shape,
            style::round(ui.ctx(), 11.0),
            part,
        ));
    }
    icon.paint(painter, shape, 13.0, visuals.text_color());
    let is_clicked = item.clicked();
    item.tip(tip);
    is_clicked
}

impl<T> Tabs<T> {
    /// A window has at least one tab.
    pub fn new(name: impl Into<String>, page: T) -> Self {
        let mut tabs = Self {
            strip: Strip::default(),
            pages: HashMap::new(),
            copy: None,
        };
        tabs.open(name, page);
        (tabs.strip.now, tabs.strip.next) = (tabs.strip.open(), None);
        tabs
    }

    /// Tabs can be duplicated, and `copy` does that with what is in one.
    pub fn copies(mut self, copy: fn(&T) -> T) -> Self {
        (self.copy, self.strip.can_copy) = (Some(copy), true);
        self
    }

    /// The icons of the tabs differ, such as those of websites, so a pinned tab only needs that. (T10)
    pub fn only_icons(mut self) -> Self {
        self.strip.only_icons = true;
        self
    }

    /// For an app whose tabs all have the same kind of thing in them, such as folders.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.strip.icon = Some(icon);
        for tab in &mut self.strip.all {
            tab.icon.get_or_insert(icon);
        }
        self
    }

    /// Open a new tab at the end and go there.
    pub fn open(&mut self, name: impl Into<String>, page: T) {
        self.fill_copies();
        let strip = &mut self.strip;
        strip.last_id += 1;
        let id = strip.last_id;
        strip.all.push(Tab {
            id,
            name: name.into(),
            icon: strip.icon,
            is_pinned: false,
            is_changed: false,
        });
        self.pages.insert(id, page);
        strip.choose(id);
    }

    /// The name of the open tab.
    pub fn name(&self) -> &str {
        &self.strip.all[self.strip.at()].name
    }

    pub fn set_name(&mut self, name: impl Into<String>) {
        let at = self.strip.at();
        self.strip.all[at].name = name.into();
    }

    /// The names of all tabs, also of those that can come back, for after something got a new name
    /// that several of them may show.
    pub fn set_names(&mut self, name: impl Fn(&T) -> String) {
        self.fill_copies();
        let closed = self.strip.closed.iter_mut().map(|(_, tab)| tab);
        for tab in self.strip.all.iter_mut().chain(closed) {
            if let Some(page) = self.pages.get(&tab.id) {
                tab.name = name(page);
            }
        }
    }

    pub fn set_icon(&mut self, icon: Icon) {
        let at = self.strip.at();
        self.strip.all[at].icon = Some(icon);
    }

    /// There is something in the open tab that isn't saved. The tab shows that, and it doesn't close
    /// before the app has asked, see [`Tabs::asks`].
    pub fn set_changed(&mut self, is_changed: bool) {
        let at = self.strip.at();
        self.strip.all[at].is_changed = is_changed;
    }

    /// Whether the open tab is pinned. Then an app opens another page in a new tab. (T9)
    pub fn is_pinned(&self) -> bool {
        self.strip.all[self.strip.at()].is_pinned
    }

    /// Only the tabs know how to copy what is in one, and not the row of them.
    fn fill_copies(&mut self) {
        for (new, from) in std::mem::take(&mut self.strip.copied) {
            if let (Some(copy), Some(page)) = (self.copy, self.pages.get(&from)) {
                let page = copy(page);
                self.pages.insert(new, page);
            }
        }
        // What can't be opened again is gone for good.
        let old = self.strip.closed.len().saturating_sub(CLOSED);
        for (_, tab) in self.strip.closed.drain(..old) {
            self.pages.remove(&tab.id);
        }
    }

    #[cfg(test)]
    pub(crate) fn count_pages(&self) -> usize {
        self.pages.len()
    }

    /// What is in this tab. A new copy isn't there yet, and it may be the copy of another one.
    fn page_of(&self, mut id: u64) -> &T {
        while let Some((_, from)) = self.strip.copied.iter().find(|(new, _)| *new == id) {
            id = *from;
        }
        self.pages.get(&id).expect("each tab has a page")
    }

    /// What is in the open tab.
    pub fn page(&self) -> &T {
        self.page_of(self.strip.open())
    }

    pub fn page_mut(&mut self) -> &mut T {
        self.fill_copies();
        self.pages
            .get_mut(&self.strip.open())
            .expect("each tab has a page")
    }

    /// Each tab in its order: its name, whether it is pinned, and what is in it. An app saves the
    /// pinned ones, so that they are there after a restart. (T8)
    pub fn iter(&self) -> impl Iterator<Item = (&str, bool, &T)> {
        let all = self.strip.all.iter();
        all.map(|tab| (tab.name.as_str(), tab.is_pinned, self.page_of(tab.id)))
    }

    pub fn len(&self) -> usize {
        self.strip.len()
    }

    /// There always is one.
    pub fn is_empty(&self) -> bool {
        false
    }

    /// The commands for the main menu, such as in a group "Tabs". (T2, T3) `to` makes one of the
    /// app's own commands from each.
    pub fn menu<C>(&self, to: impl Fn(Act) -> C) -> Vec<Item<C>> {
        let all = self.strip.commands(self.strip.at(), true).into_iter();
        all.map(|item| match item {
            Item::Command(command) => Item::Command(command.map(&to)),
            _ => Item::Line,
        })
        .collect()
    }

    /// Whether the overview is there in the place of the page.
    pub fn is_overview(&self) -> bool {
        self.strip.is_overview
    }

    /// Call it before a command does something with the page, so that people see what happens. The
    /// header bar does that for its own buttons, for the main menu and for the shortcuts.
    pub fn end_overview(&mut self) {
        self.strip.end_overview();
    }

    /// Do that with the open tab.
    pub fn run(&mut self, act: Act) {
        self.strip.run(self.strip.at(), act);
        self.fill_copies();
    }

    /// Whether somebody wants to close the open tab although it isn't saved. The app asks then, and
    /// calls [`Tabs::answer`].
    pub fn asks(&self) -> bool {
        self.strip.asks == Some(self.strip.open())
    }

    /// Close it, or keep it open.
    pub fn answer(&mut self, closes: bool) {
        if let Some(n) = self.strip.asks.take().and_then(|id| self.strip.place(id))
            && closes
        {
            self.strip.close(n, true);
            self.fill_copies();
        }
    }

    /// The open tab, or the overview of all of them. It fills what is left of the window. `new` is
    /// the command for a new tab. Returns that, or what `add` returns.
    pub fn show<C>(
        &mut self,
        ui: &mut Ui,
        new: Option<C>,
        add: impl FnOnce(&mut Ui, &mut T) -> Option<C>,
    ) -> Option<C> {
        self.fill_copies();
        self.strip.renew_letters(ui);
        let panel = CentralPanel::default().frame(Frame::NONE);
        let shown = panel.show(ui, |ui| {
            let (ctx, layer) = (ui.ctx().clone(), ui.layer_id());
            let count = || ctx.graphics_mut(|all| all.entry(layer).next_idx().0);
            let after = |from: usize| {
                ctx.graphics(|all| {
                    let all = all.get(layer).into_iter();
                    let all = all.flat_map(|all| all.all_entries().skip(from).cloned());
                    all.collect::<Vec<_>>()
                })
            };
            let is_grid = self.strip.is_overview && !self.strip.needs_picture;
            let part = self.strip.moved(ui, is_grid);
            if is_grid {
                let from = count();
                let whole = ui.max_rect();
                let mut inside = ui.new_child(UiBuilder::new().max_rect(whole));
                let wants_new = self.strip.overview(&mut inside, new.is_some());
                self.strip.focused = ui.memory(|m| m.focused());
                self.strip.grid = after(from);
                if part < 1.0 {
                    self.strip.shrink(ui, part);
                }
                return new.filter(|_| wants_new);
            }
            if part < 1.0 {
                let grid = std::mem::take(&mut self.strip.grid);
                ui.ctx().graphics_mut(|all| {
                    let all = all.entry(layer);
                    for it in &grid {
                        all.add(it.clip_rect, it.shape.clone());
                    }
                });
                self.strip.grid = grid;
            } else if !self.strip.pictures.is_empty() {
                (self.strip.grid, self.strip.pictures) = Default::default();
            }
            // (the next one opens after this frame, when there is a picture of this one)
            let id = self.strip.now;
            let back = ui.painter().add(Shape::Noop);
            let from = count();
            let place = ui.max_rect();
            let chosen = self.pages.get_mut(&id).and_then(|page| {
                let mut ui = ui.new_child(UiBuilder::new().max_rect(place).id_salt(("tab", id)));
                add(&mut ui, page)
            });
            // The second click of a double click isn't for what is under the picture now.
            let delay = ui.options(|it| it.input_options.max_double_click_delay);
            let now = ui.input(|i| i.time);
            self.strip.clicked.take_if(|(_, at)| now - *at > delay);
            if let Some((at, _)) = self.strip.clicked {
                let near = Rect::from_center_size(at, Vec2::splat(16.0));
                ui.interact(near, Id::unique("kit-overview-click"), Sense::CLICK);
            }
            if self.strip.next.is_some() || self.strip.needs_picture {
                let seen = Seen {
                    shapes: after(from),
                    place,
                    visuals: Arc::new(ui.visuals().clone()),
                };
                self.strip.seen.insert(id, seen);
                self.strip.now = self.strip.open();
                (self.strip.next, self.strip.needs_picture) = (None, false);
                ui.ctx().request_repaint();
            }
            if part < 1.0 {
                self.strip.grow(ui, from, back, part);
            }
            chosen
        });
        shown.inner
    }
}
