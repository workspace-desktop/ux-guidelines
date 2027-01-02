use super::thing::Cell;
use super::{Field, Thing, focus_ring, own_id, short, uses_keys};
use crate::icon;
use crate::menu::{self, Item};
use crate::style::{self, accent, raised, veil};
use crate::tip::Tip;
use egui::text::{CCursor, CCursorRange};
use egui::{
    Align, CursorIcon, Event, EventFilter, Id, Key, Modifiers, PointerButton, Popup, Rect,
    Response, Role, ScrollArea, Sense, Stroke, StrokeKind, TextEdit, Ui, UiBuilder, Vec2,
    WidgetInfo, pos2, vec2,
};
use std::collections::HashSet;
use std::convert::Infallible;
use std::fmt::Debug;
use std::hash::Hash;

/// How high a row is, and how much is free between two of them, where the menu of the background
/// opens. (S7)
const ROW: f32 = 30.0;
const APART: f32 = 6.0;
/// Above the first ones, so that they don't touch the line there.
const ABOVE: f32 = 6.0;
/// The same for tiles.
const TILE: Vec2 = Thing::TILE;
const TILES_APART: f32 = 12.0;
/// What is always free beside and below the rows. (S7)
const BESIDE: f32 = 24.0;
const BELOW: f32 = 64.0;
/// The names of the columns.
const HEAD: f32 = 36.0;
/// How narrow a column can get, and the first one before others leave.
const LEAST: f32 = 56.0;
const LEAST_NAME: f32 = 170.0;
/// What is free between the name of a column and the line beside it.
const BETWEEN: f32 = 5.0;
/// How wide the line between two columns is for the pointer. (T6)
const LINE: f32 = 10.0;
/// The place of something that isn't in the list yet.
const LATER: usize = usize::MAX;
/// How long the whole list is searched for that in every frame, in seconds.
const SEARCHES: f64 = 5.0;
/// After that, it is only searched again so often.
const RESTS: f64 = 0.5;
/// So long, a new name waits for its thing if that isn't in the list any more.
const GONE: f64 = 1.0;
/// How soon the next letter has to come when people type a name, in seconds.
const TYPING: f64 = 1.0;

/// What is chosen in a [`List`], and where the keyboard is in it. The app keeps it. `K` is what each
/// thing is known by, such as a path, so that it stays chosen when the order changes.
#[derive(Clone, Debug)]
pub struct Picked<K> {
    all: HashSet<K>,
    /// What was chosen before somebody began to pull a frame around more.
    before: HashSet<K>,
    /// Where the keyboard is, and which place that was.
    at: Option<(usize, K)>,
    /// Where a choice of several begins.
    from: Option<(usize, K)>,
    /// What gets a new name, that name, and whether the field has just opened.
    renames: Option<(K, String, bool)>,
    /// Scroll there in the next frame.
    shows: bool,
    /// To the top or to the bottom.
    jump: Option<Align>,
    /// What was in the list when it was searched for something that comes later: how much, the first
    /// and the last. After a while, it is only searched again when that is different.
    searched: Option<(usize, K, K)>,
    /// Until then it is searched in every frame, and when that was the last time.
    searches: Option<(f64, f64)>,
    /// Since when the one that gets a new name isn't in the list.
    gone: Option<f64>,
}

impl<K> Default for Picked<K> {
    fn default() -> Self {
        Self {
            all: HashSet::new(),
            before: HashSet::new(),
            at: None,
            from: None,
            renames: None,
            shows: false,
            jump: None,
            searched: None,
            searches: None,
            gone: None,
        }
    }
}

impl<K: Clone + Eq + Hash> Picked<K> {
    pub fn has(&self, key: &K) -> bool {
        self.all.contains(key)
    }

    /// In no order.
    pub fn iter(&self) -> impl Iterator<Item = &K> {
        self.all.iter()
    }

    pub fn len(&self) -> usize {
        self.all.len()
    }

    pub fn is_empty(&self) -> bool {
        self.all.is_empty()
    }

    /// What is chosen, if that is one thing.
    pub fn one(&self) -> Option<&K> {
        self.all.iter().next().filter(|_| self.all.len() == 1)
    }

    /// Choose only this, and scroll there, such as for something new. It may also come into the list
    /// later, such as when the app is still reading a folder.
    pub fn only(&mut self, key: K) {
        self.all = HashSet::from([key.clone()]);
        // (the list finds its place)
        self.at = Some((LATER, key.clone()));
        self.from = Some((LATER, key));
        (self.shows, self.searched, self.searches) = (true, None, None);
        self.gone = None;
        self.give_up_rename();
    }

    /// Somebody wants something else before the field for the new name was there.
    fn give_up_rename(&mut self) {
        self.renames.take_if(|(.., is_new)| *is_new);
    }

    /// Choose exactly these, such as for "Select all". The keyboard stays where it is.
    pub fn set(&mut self, keys: impl IntoIterator<Item = K>) {
        self.clear();
        self.all.extend(keys);
    }

    /// Choose nothing. The keyboard stays where it is, so for another folder take a new [`Picked`].
    pub fn clear(&mut self) {
        self.all.clear();
        self.before.clear();
        // (nothing chooses it later)
        for place in [&mut self.at, &mut self.from] {
            place.take_if(|(n, _)| *n == LATER);
        }
        self.give_up_rename();
    }

    /// The place of the keyboard, if there is one already.
    pub(super) fn place(&self) -> Option<usize> {
        self.at.as_ref().map(|(n, _)| *n).filter(|n| *n != LATER)
    }

    /// Call it after something is gone or hidden. Nothing should happen to what nobody can see.
    pub fn retain(&mut self, stays: impl Fn(&K) -> bool) {
        self.all.retain(|key| stays(key));
        self.before.retain(|key| stays(key));
    }

    /// Scroll to the top or to the bottom, for the buttons in the bottom bar. (K4) What is chosen
    /// stays.
    pub fn jump(&mut self, to: Align) {
        self.jump = Some(to);
    }

    /// Put a text field in place of its name. What people typed comes back as [`Did::Rename`], also
    /// if they only leave the field.
    pub fn rename(&mut self, key: K, name: impl Into<String>) {
        self.only(key.clone());
        self.renames = Some((key, name.into(), true));
    }
}

/// What a [`List`] is sorted by, and how wide its columns are.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Order {
    /// Which of the columns.
    pub by: usize,
    /// From the largest or latest.
    pub is_down: bool,
    /// What the person set, for each column after the first. An app should remember it.
    pub widths: Vec<f32>,
}

/// A column of a [`List`]. The first has the names and takes the room that is left.
#[derive(Clone, Copy, Debug)]
pub struct Column<'a> {
    name: &'a str,
    width: f32,
    at_end: bool,
}

impl<'a> Column<'a> {
    pub const fn new(name: &'a str, width: f32) -> Self {
        Self {
            name,
            width,
            at_end: false,
        }
    }

    /// For numbers, so that they can be compared.
    pub const fn at_end(mut self) -> Self {
        self.at_end = true;
        self
    }
}

/// What the person did in a [`List`].
#[derive(Clone, Debug, PartialEq)]
pub enum Did<K, C = Infallible> {
    /// With a double click or Enter.
    Open(K),
    /// Open or close a part of a tree.
    Fold(K),
    /// Give it this name.
    Rename(K, String),
    /// Something from the right-click menu.
    Menu(C),
}

type Menu<'a, K, C> = Box<dyn Fn(Option<&K>, &Picked<K>) -> Vec<Item<C>> + 'a>;
type Empty<'a> = Box<dyn FnOnce(&mut Ui) + 'a>;

/// Things below each other, which people can choose: a list, a table with [columns](List::columns),
/// a tree or a grid of [tiles](List::tiles). It fills its place and scrolls, also with a million
/// things in it, because it only asks for those that can be seen.
///
/// It works as people know it: Ctrl and Shift choose several, and so does pulling a frame around
/// them. It is one stop for the Tab key. (K5) The arrow keys move in it, and typing goes to a name.
///
/// While it has the keyboard, it needs these keys, so an app can't have them for shortcuts: the
/// arrow keys, Home, End, Page up and Page down, all of them also with Ctrl and Shift, Enter, Escape,
/// Ctrl+A and Ctrl+Space. With Alt, they are free.
#[must_use = "it is only there after `show`"]
pub struct List<'a, K, C = Infallible> {
    name: &'a str,
    picked: &'a mut Picked<K>,
    columns: &'a [Column<'a>],
    order: Option<&'a mut Order>,
    menu: Option<Menu<'a, K, C>>,
    empty: Option<Empty<'a>>,
    is_tree: bool,
    has_tiles: bool,
    is_one: bool,
}

impl<'a, K> List<'a, K> {
    /// `name` is for screen readers, such as "Files in Home".
    pub fn new(name: &'a str, picked: &'a mut Picked<K>) -> Self {
        Self {
            name,
            picked,
            columns: &[],
            order: None,
            menu: None,
            empty: None,
            is_tree: false,
            has_tiles: false,
            is_one: false,
        }
    }

    /// The right-click menu of one of the things, or of the free space between them. What was
    /// clicked is chosen by then. (M5, M16, S7) The menu key opens the same: for what has the
    /// keyboard, or for the free space if nothing is chosen.
    pub fn menu<C>(
        self,
        menu: impl Fn(Option<&K>, &Picked<K>) -> Vec<Item<C>> + 'a,
    ) -> List<'a, K, C> {
        List {
            name: self.name,
            picked: self.picked,
            columns: self.columns,
            order: self.order,
            menu: Some(Box::new(menu)),
            empty: self.empty,
            is_tree: self.is_tree,
            has_tiles: self.has_tiles,
            is_one: self.is_one,
        }
    }
}

/// Where everything is, on the screen.
struct Places {
    /// How many are side by side.
    across: usize,
    size: Vec2,
    apart: f32,
    /// What can be seen, and how far down the list that is. (`f32` isn't exact enough for that in a
    /// list with a million things.)
    view: Rect,
    down: f64,
}

impl Places {
    fn new(view: Rect, has_tiles: bool) -> Self {
        let room = view.width() - BESIDE;
        let (across, size, apart) = match has_tiles {
            true => {
                let across = (room + TILES_APART) / (TILE.x + TILES_APART);
                (across.max(1.0) as usize, TILE, TILES_APART)
            }
            false => (1, vec2(room.max(LEAST), ROW), APART),
        };
        Self {
            across,
            size,
            apart,
            view,
            down: 0.0,
        }
    }

    fn step(&self) -> f64 {
        f64::from(self.size.y + self.apart)
    }

    fn rect(&self, n: usize) -> Rect {
        let (x, y) = (n % self.across, n / self.across);
        let x = self.view.left() + x as f32 * (self.size.x + self.apart);
        let y = f64::from(ABOVE) + y as f64 * self.step() - self.down;
        Rect::from_min_size(pos2(x, self.view.top() + y as f32), self.size)
    }

    fn height(&self, count: usize) -> f32 {
        (count.div_ceil(self.across) as f64 * self.step()) as f32 + ABOVE + BELOW
    }

    /// Those that touch what is between these two heights, which count from the top of the list.
    fn lines(&self, from: f64, to: f64, count: usize) -> std::ops::Range<usize> {
        let line = |y: f64| ((y - f64::from(ABOVE)).max(0.0) / self.step()) as usize * self.across;
        line(from).min(count)..(line(to) + self.across).min(count)
    }

    /// Those that can be seen.
    fn shown(&self, count: usize) -> std::ops::Range<usize> {
        self.lines(self.down, self.down + f64::from(self.view.height()), count)
    }
}

/// Whether the keyboard is on this thing for a moment. A tooltip for each one on the way would only
/// flicker.
fn rests(ui: &Ui, list: Id, n: usize) -> bool {
    const SOON: f64 = 0.5;
    let (id, now) = (list.with("rests"), ui.input(|i| i.time));
    let known = ui.data(|d| d.get_temp::<(usize, f64)>(id));
    let (_, since) = known.filter(|(at, _)| *at == n).unwrap_or((n, now));
    ui.data_mut(|d| d.insert_temp(id, (n, since)));
    let left = since + SOON - now;
    if left > 0.0 {
        ui.ctx().request_repaint_after_secs(left as f32 + 0.01);
    }
    left <= 0.0
}

/// Pulling a frame around things: where it began, as far down the list as that was.
#[derive(Clone, Copy)]
struct Band(f32, f64);

impl<'a, K, C> List<'a, K, C>
where
    K: Clone + Eq + Hash + Debug + Send + Sync + 'static,
    C: Clone,
{
    /// A table. A click on the name of a column changes `order`, and the app sorts by it. What the
    /// other columns say comes from [`Thing::cells`]. In a narrow window, the last columns leave
    /// first.
    pub fn columns(mut self, columns: &'a [Column<'a>], order: &'a mut Order) -> Self {
        (self.columns, self.order) = (columns, Some(order));
        self
    }

    /// Things can have others in them, see [`Thing::folds`] and [`Thing::level`]. The app leaves
    /// out what is in a closed one.
    pub fn tree(mut self) -> Self {
        self.is_tree = true;
        self
    }

    /// Pictures side by side.
    pub fn tiles(mut self) -> Self {
        self.has_tiles = true;
        self
    }

    /// Only one thing can be chosen.
    pub fn only_one(mut self) -> Self {
        self.is_one = true;
        self
    }

    /// What is there if nothing is in it, such as [`super::empty`]. The right-click menu and the keys
    /// still work, so always show the list, and not something else in its place. (Q5)
    pub fn empty(mut self, add: impl FnOnce(&mut Ui) + 'a) -> Self {
        self.empty = Some(Box::new(add));
        self
    }

    /// `key` says what the thing in this place is known by, and `thing` how it looks.
    pub fn show<'t>(
        mut self,
        ui: &mut Ui,
        count: usize,
        key: impl Fn(usize) -> K,
        thing: impl Fn(usize) -> Thing<'t>,
    ) -> Option<Did<K, C>> {
        let id = own_id(ui, self.name);
        // With another name it is another list, which scrolls by itself. The keyboard stays in it,
        // such as when people go to another folder.
        let here = own_id(ui, "kit-list");
        let before = ui.data_mut(|d| std::mem::replace(d.get_temp_mut_or(here, id), id));
        let before = Some(before).filter(|before| *before != id);
        let goes_on = before.is_some_and(|before| ui.memory(|m| m.has_focus(before)));
        if goes_on {
            ui.memory_mut(|m| m.request_focus(id));
        }
        let whole = ui.available_rect_before_wrap();
        ui.allocate_rect(whole, Sense::hover());
        let has_head = !self.columns.is_empty() && !self.has_tiles;
        let mut view = whole;
        view.min.y += if has_head { HEAD } else { 0.0 };
        let mut places = Places::new(view, self.has_tiles);
        if places.height(count) > view.height() {
            let bar = ui.spacing().scroll.allocated_width();
            places = Places::new(view.with_max_x(view.right() - bar), self.has_tiles);
        }
        let cells = match has_head {
            true => self.head(ui, id, whole.with_max_y(view.top()), places.size.x),
            false => Vec::new(),
        };

        let list = ui.interact(view, id, Sense::click_and_drag());
        let (role, role_of_one) = match (self.is_tree, has_head, self.has_tiles) {
            (true, ..) => (Role::Tree, Role::TreeItem),
            (_, true, _) => (Role::Table, Role::Row),
            _ => (Role::List, Role::ListItem),
        };
        list.widget_info(|| WidgetInfo::labeled(role, true, self.name));
        if !self.is_one {
            ui.ctx()
                .accesskit_node_builder(id, |node| node.set_multiselectable());
        }
        // (the field for a new name would take the keyboard away from where somebody has gone)
        let is_waiting = self.picked.at.as_ref().is_some_and(|(n, _)| *n == LATER);
        let goes_away = || ui.input(|i| i.pointer.any_pressed() || i.key_pressed(Key::Tab));
        if is_waiting && self.picked.searches.is_some() && goes_away() {
            self.picked.give_up_rename();
        }
        let now = ui.input(|i| i.time);
        if let Some(next) = self.find(count, now, &key) {
            // (only once, so a window that nothing happens in sleeps on)
            ui.ctx()
                .request_repaint_after_secs((next - now) as f32 + 0.01);
        }
        let uses_keys = uses_keys(ui.ctx());
        let mut did = None;
        if list.has_focus() && !Popup::is_any_open(ui.ctx()) {
            let page = (f64::from(view.height()) / places.step()) as usize;
            did = self.keys(ui, id, count, [places.across, page.max(1)], &key, &thing);
        }

        let mut inside = ui.new_child(UiBuilder::new().max_rect(view).id_salt(id));
        // (this is what the keyboard is on, for the menu)
        let mut focused = list.clone();
        let (mut rows, mut has_field) = (Vec::new(), false);
        let area = ScrollArea::vertical().auto_shrink(false).id_salt(id);
        area.show_viewport(&mut inside, |ui, part| {
            ui.set_height(places.height(count));
            places.down = part.top().into();
            let shown = places.shown(count);
            // The keyboard needs a place that can be seen. (K6)
            if uses_keys && list.has_focus() && self.picked.at.is_none() && count > 0 {
                let is_chosen = |n: &usize| self.picked.has(&key(*n));
                let mut first = shown.clone().find(is_chosen);
                if first.is_none() && !self.picked.is_empty() {
                    first = (0..count).find(is_chosen);
                }
                let first = first.unwrap_or(shown.start.min(count - 1));
                self.picked.at = Some((first, key(first)));
                (self.picked.from, self.picked.shows) = (self.picked.at.clone(), true);
            }
            let at = self.picked.place();
            if let Some(at) = at
                && std::mem::take(&mut self.picked.shows)
            {
                ui.scroll_to_rect(places.rect(at).expand(places.apart), None);
            }
            if let Some(to) = self.picked.jump.take() {
                ui.scroll_to_rect(ui.min_rect(), Some(to));
            }
            let band = self.band(ui, &list, &places, count, &key);
            // (the field for a new name stays there, or the keyboard would be lost)
            let renamed = at.filter(|at| {
                let is_it = |(it, ..): &(K, String, bool)| *it == key(*at);
                !shown.contains(at) && self.picked.renames.as_ref().is_some_and(is_it)
            });
            for n in shown.chain(renamed) {
                let (rect, known) = (places.rect(n), key(n));
                let own = id.with(&known);
                // (the keyboard is in the list, and not in each of them)
                let item = ui.interact(rect, own, Sense::CLICK);
                if item.clicked() || item.secondary_clicked() {
                    list.request_focus();
                    did = self.click(ui, n, &item, &key).or(did.take());
                }
                let is_at = at == Some(n) && list.has_focus();
                if is_at {
                    focused.rect = rect;
                    ui.ctx().accesskit_node_builder(id, |node| {
                        node.set_active_descendant(own.accesskit_id());
                    });
                }
                let is_renamed =
                    (self.picked.renames.as_ref()).is_some_and(|(it, ..)| *it == known);
                let thing = thing(n).chosen(self.picked.has(&known)).renamed(is_renamed);
                let thing = thing.pointed(is_at && uses_keys && rests(ui, id, n));
                thing.tell(&item, role_of_one, n, count);
                let name = match self.has_tiles {
                    true => thing.paint_tile(ui, rect, &item, own),
                    false => {
                        let fold = thing.paint_row(ui, rect, &item, own, &cells, self.is_tree);
                        if let Some(fold) = fold.1
                            && ui.interact(fold, own.with("fold"), Sense::CLICK).clicked()
                        {
                            did = Some(Did::Fold(known));
                        }
                        fold.0
                    }
                };
                if is_renamed {
                    has_field = true;
                    did = self.field(ui, &list, own, name).or(did.take());
                } else if is_at {
                    focus_ring(ui, &list, rect, thing.round(ui, self.has_tiles));
                }
                rows.push(item);
            }
            if let Some(band) = band {
                let (painter, color) = (ui.painter(), accent(ui.visuals()));
                let round = style::round(ui.ctx(), 4.0);
                painter.rect_filled(band, round, color.gamma_multiply(0.15));
                let line = Stroke::new(1.0, color);
                painter.rect_stroke(band, round, line, StrokeKind::Inside);
            }
        });
        // (an app may read the folder again, so it can be back soon)
        if !has_field && self.picked.renames.as_ref().is_some_and(|(.., new)| !new) {
            let left = *self.picked.gone.get_or_insert(now) + GONE - now;
            if left <= 0.0 {
                did = did.or(self.end_rename());
            }
            ui.ctx()
                .request_repaint_after_secs(left.max(0.0) as f32 + 0.01);
        }
        if count == 0
            && let Some(add) = self.empty.take()
        {
            add(&mut ui.new_child(UiBuilder::new().max_rect(view).id_salt((id, "empty"))));
        }
        // Only a plain click on free space ends the choice. (S8)
        if list.clicked_by(PointerButton::Primary) && !ui.input(|i| i.modifiers.any()) {
            self.picked.clear();
        }
        let Some(menu) = &self.menu else {
            return did;
        };
        // (a right click on free space keeps what is chosen)
        let (is_free, by_keys) = (id.with("is free"), self.picked.is_empty());
        let is_open = Popup::is_id_open(ui.ctx(), Popup::default_response_id(&list));
        if rows.iter().any(Response::secondary_clicked) {
            ui.data_mut(|d| d.insert_temp(is_free, false));
        } else if list.secondary_clicked() {
            ui.data_mut(|d| d.insert_temp(is_free, true));
        } else if !is_open {
            ui.data_mut(|d| d.insert_temp(is_free, by_keys));
        }
        let is_free = ui.data(|d| d.get_temp::<bool>(is_free)).unwrap_or(true);
        let at = self.picked.at.as_ref().filter(|(n, _)| *n != LATER);
        let at = at.map(|(_, key)| key);
        let items = menu(at.filter(|_| !is_free), self.picked);
        did.or(menu::context_of(&focused, &rows, &items).map(Did::Menu))
    }

    /// Where the keyboard is now, if the order has changed or something is gone. Returns when to look
    /// again for what isn't there yet, if this was too soon.
    fn find(&mut self, count: usize, time: f64, key: &impl Fn(usize) -> K) -> Option<f64> {
        let picked = &mut *self.picked;
        let last = count.checked_sub(1);
        let now = last.map(|last| (count, key(0), key(last)));
        let (until, before) = *picked.searches.get_or_insert((time + SEARCHES, time));
        let is_same = picked.searched == now && time > until && time < before + RESTS;
        if !is_same {
            picked.searches = Some((until, time));
        }
        picked.searched = now;
        let mut next = None;
        for place in [&mut picked.from, &mut picked.at] {
            let Some((n, known)) = place else {
                continue;
            };
            let is_later = *n == LATER;
            if *n < count && key(*n) == *known {
                continue;
            }
            if is_later && is_same {
                next = Some(before + RESTS);
                continue;
            }
            let found = (0..count).find(|n| key(*n) == *known);
            if is_later {
                if let Some(found) = found {
                    *n = found;
                    picked.shows = true;
                    // (the app may have left it out until now)
                    if picked.all.is_empty() {
                        picked.all.insert(known.clone());
                    }
                }
                continue;
            }
            let mut renames = picked.renames.iter();
            if found.is_none() && renames.any(|(it, ..)| it == known) {
                *n = LATER;
                continue;
            }
            // (what comes after it has its place now)
            let now = found.or(last.map(|last| last.min(*n)));
            *place = now.map(|n| (n, key(n)));
            // (what gets a new name stays in view when others come before it)
            picked.shows |= picked.renames.is_some();
        }
        next
    }

    /// Go to this place. Shift chooses all up to there, and Ctrl chooses nothing.
    fn go(&mut self, to: usize, how: Modifiers, key: &impl Fn(usize) -> K) {
        let (is_one, picked) = (self.is_one, &mut *self.picked);
        picked.give_up_rename();
        picked.at = Some((to, key(to)));
        picked.shows = true;
        if how.shift && !is_one {
            let from = picked.from.as_ref().map_or(to, |(from, _)| *from);
            let from = if from == LATER { to } else { from };
            if !how.command {
                picked.all.clear();
            }
            picked.all.extend((from.min(to)..=from.max(to)).map(key));
        } else if !how.command || is_one {
            picked.all = HashSet::from([key(to)]);
            picked.from = picked.at.clone();
        }
    }

    fn toggle(&mut self, n: usize, key: &impl Fn(usize) -> K) {
        let (known, picked) = (key(n), &mut *self.picked);
        picked.give_up_rename();
        if !picked.all.remove(&known) {
            picked.all.insert(known.clone());
        }
        picked.at = Some((n, known));
        picked.from = picked.at.clone();
    }

    fn click(
        &mut self,
        ui: &Ui,
        n: usize,
        item: &Response,
        key: &impl Fn(usize) -> K,
    ) -> Option<Did<K, C>> {
        let (how, known) = (ui.input(|i| i.modifiers), key(n));
        if item.secondary_clicked() {
            // (several stay chosen if it is one of them)
            match self.picked.has(&known) {
                true => self.picked.at = Some((n, known)),
                false => self.go(n, Modifiers::NONE, key),
            }
        } else if item.double_clicked() && !how.any() {
            return Some(Did::Open(known));
        } else if how.command && !how.shift && !self.is_one {
            self.toggle(n, key);
        } else {
            self.go(n, how, key);
        }
        None
    }

    fn keys<'t>(
        &mut self,
        ui: &Ui,
        id: Id,
        count: usize,
        [across, page]: [usize; 2],
        key: &impl Fn(usize) -> K,
        thing: &impl Fn(usize) -> Thing<'t>,
    ) -> Option<Did<K, C>> {
        let filter = EventFilter {
            horizontal_arrows: true,
            vertical_arrows: true,
            escape: !self.picked.is_empty(),
            ..Default::default()
        };
        ui.memory_mut(|m| m.set_focus_lock_filter(id, filter));
        let last = count.checked_sub(1)?;
        let mut did = None;
        for event in ui.input(|i| i.events.clone()) {
            let at = self.picked.place();
            let now = at.unwrap_or(0);
            let (key_now, how) = match event {
                Event::Text(text) => {
                    self.type_name(ui, id, count, &text, key, thing);
                    continue;
                }
                Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    ..
                } => (key, modifiers),
                _ => continue,
            };
            if how.alt {
                continue;
            }
            // (the first key goes to the first thing)
            let down = |by: usize| at.map_or(0, |at| (at + by).min(last));
            let up = |by: usize| at.map_or(0, |at| at.saturating_sub(by));
            // (in a column of tiles, and not from the last line to its end)
            let line_down = match now + across <= last {
                true => down(across),
                false if now / across < last / across => last,
                false => now,
            };
            let line_up = if now >= across { up(across) } else { now };
            let to = match key_now {
                Key::ArrowDown => line_down,
                Key::ArrowUp => line_up,
                Key::ArrowRight if self.has_tiles => down(1),
                Key::ArrowLeft if self.has_tiles => up(1),
                Key::PageDown => down(page * across),
                Key::PageUp => up(page * across),
                Key::Home => 0,
                Key::End => last,
                Key::ArrowRight | Key::ArrowLeft if self.is_tree && at.is_some() && !how.any() => {
                    let (is_right, this) = (key_now == Key::ArrowRight, thing(now));
                    match this.fold {
                        // (closed and to the right, or open and to the left)
                        Some(is_open) if is_open != is_right => {
                            did = Some(Did::Fold(key(now)));
                            continue;
                        }
                        // (an open folder can be empty, and then the next one isn't in it)
                        Some(_) if is_right && now < last && thing(now + 1).level > this.level => {
                            now + 1
                        }
                        _ if is_right => continue,
                        // to what it is in
                        _ => match (0..now).rev().find(|n| thing(*n).level < this.level) {
                            Some(to) => to,
                            None => continue,
                        },
                    }
                }
                Key::A if how.command && !self.is_one => {
                    self.picked.give_up_rename();
                    self.picked.all = (0..count).map(key).collect();
                    continue;
                }
                Key::Space if how.command && at.is_some() && !self.is_one => {
                    self.toggle(now, key);
                    continue;
                }
                Key::Enter if at.is_some() && !how.any() => {
                    did = Some(Did::Open(key(now)));
                    continue;
                }
                // The menu is for what is chosen, and not for something else. (M5)
                Key::Menu | Key::F10
                    if (key_now == Key::Menu || how.shift_only()) && !self.picked.is_empty() =>
                {
                    let is_chosen = |n: &usize| self.picked.has(&key(*n));
                    match at {
                        Some(at) if is_chosen(&at) => {}
                        Some(at) => self.go(at, Modifiers::NONE, key),
                        None => {
                            let first = (0..count).find(is_chosen);
                            self.picked.at = first.map(|n| (n, key(n)));
                        }
                    }
                    continue;
                }
                Key::Escape if !self.picked.is_empty() => {
                    self.picked.clear();
                    continue;
                }
                _ => continue,
            };
            self.go(to, how, key);
        }
        did
    }

    /// Typing goes to the next thing whose name begins like that.
    fn type_name<'t>(
        &mut self,
        ui: &Ui,
        id: Id,
        count: usize,
        text: &str,
        key: &impl Fn(usize) -> K,
        thing: &impl Fn(usize) -> Thing<'t>,
    ) {
        let (id, now) = (id.with("typed"), ui.input(|i| i.time));
        let before = ui.data(|d| d.get_temp::<(f64, String)>(id));
        let before = before.filter(|(at, _)| now - at < TYPING);
        let typed = before.map_or(String::new(), |(_, typed)| typed) + &text.to_lowercase();
        if typed.trim().is_empty() {
            return;
        }
        let at = self.picked.place().unwrap_or(0);
        // (the same letter again goes on to the next one)
        let first = typed.chars().next().unwrap_or_default();
        let is_same = typed.chars().all(|it| it == first);
        let (part, skip) = match is_same {
            true => (first.to_string(), 1),
            false => (typed.clone(), 0),
        };
        let fits = |n: &usize| thing(*n).name.to_lowercase().starts_with(&part);
        let found = (0..count).map(|n| (at + skip + n) % count).find(fits);
        if let Some(to) = found {
            self.go(to, Modifiers::NONE, key);
        }
        ui.data_mut(|d| d.insert_temp(id, (now, typed)));
    }

    /// Pulling a frame around things chooses them. Returns the frame.
    fn band(
        &mut self,
        ui: &Ui,
        list: &Response,
        places: &Places,
        count: usize,
        key: &impl Fn(usize) -> K,
    ) -> Option<Rect> {
        let id = list.id.with("band");
        if self.is_one || !list.dragged_by(PointerButton::Primary) {
            if !list.dragged() {
                ui.data_mut(|d| d.remove::<Band>(id));
            }
            return None;
        }
        let (now, how) = ui.input(|i| (i.pointer.interact_pos(), i.modifiers));
        let (now, view) = (now?, places.view);
        let depth = |y: f32| places.down + f64::from(y - view.top());
        let begin = || {
            let from = ui.input(|i| i.pointer.press_origin()).unwrap_or(now);
            self.picked.before = match how.command || how.shift {
                true => self.picked.all.clone(),
                false => HashSet::new(),
            };
            Band(from.x, depth(from.y))
        };
        let known = ui.data(|d| d.get_temp::<Band>(id));
        let band = known.unwrap_or_else(begin);
        ui.data_mut(|d| d.insert_temp(id, band));
        list.request_focus();
        let Band(x, y) = band;
        let from = pos2(x, view.top() + (y - places.down) as f32);
        let frame = Rect::from_two_pos(from, now);
        let to = depth(now.y);
        let lines = places.lines(y.min(to), y.max(to), count);
        let touched = lines.filter(|n| places.rect(*n).intersects(frame));
        self.picked.all = self.picked.before.clone();
        self.picked.all.extend(touched.map(key));
        // (at the edge, the list goes on)
        let over = (now.y - view.bottom()).max(0.0) - (view.top() - now.y).max(0.0);
        if over != 0.0 {
            let speed = over.clamp(-60.0, 60.0) * 10.0;
            let by = speed * ui.input(|i| i.stable_dt).min(0.1);
            ui.scroll_with_delta_animation(vec2(0.0, -by), egui::style::ScrollAnimation::none());
            ui.ctx().request_repaint();
        }
        Some(frame)
    }

    /// The field for a new name, in place of the old one.
    fn field(&mut self, ui: &mut Ui, list: &Response, id: Id, place: Rect) -> Option<Did<K, C>> {
        let (_, text, is_new) = self.picked.renames.as_mut()?;
        let id = id.with("rename");
        if std::mem::take(is_new) {
            // Only the name is marked, without its ending.
            let all = text.chars().count();
            let end = text.rfind('.').filter(|end| *end > 0);
            let end = end.map_or(all, |end| text[..end].chars().count());
            let mut state = TextEdit::load_state(ui.ctx(), id).unwrap_or_default();
            let marked = CCursorRange::two(CCursor::new(0), CCursor::new(end));
            state.cursor.set_char_range(Some(marked));
            state.store(ui.ctx(), id);
            ui.memory_mut(|memory| memory.request_focus(id));
        }
        // (it was gone for a moment, and nobody has gone somewhere else)
        if self.picked.gone.take().is_some() && ui.memory(|m| m.focused().is_none()) {
            ui.memory_mut(|m| m.request_focus(id));
        }
        let edit = Field::new("New name", text).id(id).at(ui, place, place);
        // (also if the whole list wasn't there for a while)
        if edit.has_focus() && !edit.lost_focus() {
            return None;
        }
        let (is_escape, is_enter) =
            ui.input(|i| (i.key_pressed(Key::Escape), i.key_pressed(Key::Enter)));
        if is_escape || is_enter {
            list.request_focus();
        }
        self.end_rename().filter(|_| !is_escape)
    }

    fn end_rename(&mut self) -> Option<Did<K, C>> {
        let (key, text, _) = self.picked.renames.take()?;
        self.picked.gone = None;
        for place in [&mut self.picked.at, &mut self.picked.from] {
            place.take_if(|(n, _)| *n == LATER);
        }
        let text = text.trim();
        (!text.is_empty()).then(|| Did::Rename(key, text.to_owned()))
    }

    /// The names of the columns. Returns where each of them is in a row.
    fn head(&mut self, ui: &mut Ui, id: Id, place: Rect, width: f32) -> Vec<Cell> {
        let Some(order) = self.order.as_mut() else {
            return Vec::new();
        };
        let columns = self.columns;
        // (a width that an app has saved can be anything)
        let widths = columns.iter().skip(1).map(|column| column.width);
        let widths: Vec<f32> = widths
            .enumerate()
            .map(|(n, usual)| {
                let saved = order.widths.get(n).copied().filter(|it| it.is_finite());
                saved.unwrap_or(usual).clamp(LEAST, 600.0)
            })
            .collect();
        let fits = |count: &usize| width - widths[..*count].iter().sum::<f32>() >= LEAST_NAME;
        let shown = (0..=widths.len()).rev().find(fits).unwrap_or(0);
        let mut to = width;
        let mut cells: Vec<Cell> = (1..=shown)
            .rev()
            .map(|n| {
                let from = to - widths[n - 1];
                Cell {
                    n,
                    from,
                    to: std::mem::replace(&mut to, from),
                    at_end: columns[n].at_end,
                }
            })
            .collect();
        cells.push(Cell {
            n: 0,
            from: 0.0,
            to,
            at_end: false,
        });
        cells.reverse();

        // How wide a column can get, so that the names keep their room.
        let most = |n: usize| {
            let most = cells[n].to - cells[n - 1].from - LEAST;
            let most = most.min(cells[0].to + widths[n - 1] - LEAST_NAME);
            most.max(LEAST)
        };
        // One stop for the Tab key, and the left and right keys go through them. (K5)
        let head = |n: usize| id.with(("head", n));
        let at = (0..cells.len()).find(|n| ui.memory(|m| m.has_focus(head(*n))));
        let mut stop = at.unwrap_or(order.by.min(shown));
        if let Some(at) = at {
            let arrows = EventFilter {
                horizontal_arrows: true,
                ..Default::default()
            };
            ui.memory_mut(|m| m.set_focus_lock_filter(head(at), arrows));
            let pressed = |key| ui.input(|i| i.key_pressed(key));
            let (left, right) = (pressed(Key::ArrowLeft), pressed(Key::ArrowRight));
            let is_shift = ui.input(|i| i.modifiers.shift);
            if is_shift && at > 0 && left != right {
                let by = if left { -12.0 } else { 12.0 };
                let wide = (widths[at - 1] + by).min(most(at));
                set_width(order, &widths, at, wide);
            } else if !is_shift && left != right {
                let to = if left { at.saturating_sub(1) } else { at + 1 };
                // (egui takes the keyboard away from what is no stop)
                stop = to.min(shown);
                ui.memory_mut(|m| m.request_focus(head(stop)));
            }
        }
        for (n, cell) in cells.iter().enumerate() {
            let rect = Rect::from_min_max(
                pos2(place.left() + cell.from, place.top()),
                pos2(place.left() + cell.to, place.bottom() - 2.0),
            );
            let sense = match n == stop {
                true => Sense::click(),
                false => Sense::CLICK,
            };
            let item = ui.interact(rect, head(n), sense);
            let (name, is_by) = (columns[n].name, order.by == n);
            if item.clicked() {
                order.is_down = is_by && !order.is_down;
                order.by = n;
            }
            let is_by = order.by == n;
            item.widget_info(|| {
                let sorted = match (is_by, order.is_down) {
                    (false, _) => "",
                    (_, false) => ", sorted",
                    (_, true) => ", sorted from the end",
                };
                WidgetInfo::labeled(Role::ColumnHeader, true, format!("{name}{sorted}"))
            });
            let (painter, visuals) = (ui.painter(), ui.visuals());
            // (it touches neither the lines beside it nor the one below: C1)
            let shape = Rect::from_min_max(
                rect.min + vec2(if n == 0 { 0.0 } else { BETWEEN }, 3.0),
                rect.max - vec2(BETWEEN, 5.0),
            );
            let round = style::round(ui.ctx(), 7.0);
            if item.hovered() {
                painter.add(raised(painter, visuals, shape, round, 0.1));
            }
            focus_ring(ui, &item, shape, round);
            // (room for the arrow is always there, so that nothing moves: N2)
            const ARROW: f32 = 16.0;
            let words = short(ui, name, rect.width() - 2.0 * Cell::PADDING - ARROW);
            let (left, right) = (rect.left() + Cell::PADDING, rect.right() - Cell::PADDING);
            let (at, arrow) = match cell.at_end {
                true => (right - words.size().x, right - words.size().x - ARROW),
                false => (left, left + words.size().x + 2.0),
            };
            let color = match is_by {
                true => visuals.text_color(),
                false => style::dim(visuals),
            };
            let y = shape.center().y;
            painter.galley(pos2(at, y - words.size().y / 2.0), words, color);
            if is_by {
                let slot = Rect::from_center_size(pos2(arrow + 7.0, y), Vec2::splat(12.0));
                let icon = if order.is_down {
                    icon::DOWN
                } else {
                    icon::ABOVE
                };
                icon.paint(painter, slot, 12.0, color);
            }
            let keys = match n {
                0 => "",
                _ => "\nShift with the left and right keys changes the width",
            };
            item.tip(format!("Sort by {}{keys}", name.to_lowercase()));
        }
        for (n, cell) in cells.iter().enumerate().skip(1) {
            let x = place.left() + cell.from;
            let hit = Rect::from_center_size(pos2(x, place.center().y), vec2(LINE, place.height()));
            let line = ui.interact(hit, id.with(("line", n)), Sense::DRAG);
            let (painter, visuals) = (ui.painter(), ui.visuals());
            let is_used = line.hovered() || line.dragged();
            let stroke = Stroke::new(1.0, veil(visuals, if is_used { 0.6 } else { 0.2 }));
            painter.vline(x, hit.y_range().shrink(10.0), stroke);
            let line = line.on_hover_and_drag_cursor(CursorIcon::ResizeColumn);
            if let Some(now) = line.interact_pointer_pos().filter(|_| line.dragged()) {
                // (the line stays under the pointer, as far as the names have room)
                let wide = (place.left() + cell.to - now.x).min(most(n));
                set_width(order, &widths, n, wide);
            }
        }
        let line = Stroke::new(1.0, veil(ui.visuals(), 0.14));
        let y = place.bottom() - 1.0;
        ui.painter().hline(place.x_range(), y, line);
        cells
    }
}

fn set_width(order: &mut Order, widths: &[f32], column: usize, width: f32) {
    let mut widths = widths.to_vec();
    widths[column - 1] = width.clamp(LEAST, 600.0);
    order.widths = widths;
}
