//! The search for the whole app: a button that becomes a text field, and the results, which fill the
//! window. (L1 to L7)

use crate::frame;
use crate::header::{self, BUTTON, Before};
use crate::icon;
use crate::menu::{Command, Item};
use crate::parts::{Field, Picture, empty, short, tell_chosen};
use crate::style::{self, dim, raised};
use crate::tip::Tip;
use egui::{
    Context, Frame, Galley, Id, Key, Modifiers, Popup, Rect, Role, ScrollArea, Sense, Ui,
    WidgetInfo, pos2, vec2,
};
use std::borrow::Cow;
use std::collections::HashMap;

const ROW: f32 = 34.0;
const APART: f32 = 4.0;
const GROUP: f32 = 40.0;
/// After this time, people have seen which result Enter opens, in seconds.
const SEEN: f64 = 0.3;
/// Wider lines are hard to read.
const WIDEST: f32 = 860.0;

/// What people look for. The app keeps it.
#[derive(Clone, Debug, Default)]
pub struct Search {
    text: String,
    is_open: bool,
    /// It has just opened, and the keyboard goes there.
    is_new: bool,
    before: Before,
    /// Which of the results Enter opens.
    at: usize,
    /// That one: its kind, its name and its place, and how many look the same. Results that come later don't change what it is,
    /// if the person went to it or has had the time to see it.
    known: Option<([String; 3], usize)>,
    has_moved: bool,
    /// When the first results for this text were there.
    since: Option<f64>,
    /// When the marked one was gone, and another one took its place.
    was_gone: Option<f64>,
    /// What the keys in the field do in the results.
    down: isize,
    runs: bool,
}

/// Something that fits what people typed. `C` is what the app does to open it.
#[derive(Clone, Debug)]
pub struct Found<'a, C> {
    kind: &'a str,
    picture: Picture,
    name: Cow<'a, str>,
    place: Cow<'a, str>,
    id: C,
}

impl<'a, C> Found<'a, C> {
    /// `kind` is the group that it is in, such as "Files". Those of one kind come after each other.
    pub fn new(kind: &'a str, picture: Picture, name: impl Into<Cow<'a, str>>, id: C) -> Self {
        Self {
            kind,
            picture,
            name: name.into(),
            place: "".into(),
            id,
        }
    }

    /// What people can tell it by.
    fn looks(&self) -> [&str; 3] {
        [self.kind, &self.name, &self.place]
    }

    /// Where it is, such as its folder. (L2)
    pub fn place(mut self, place: impl Into<Cow<'a, str>>) -> Self {
        self.place = place.into();
        self
    }
}

fn button_id() -> Id {
    header::button_id(("search", 0usize))
}

fn field_id() -> Id {
    Id::unique("kit-search")
}

impl Search {
    /// For the command "Search everything" with Ctrl+K, which also is in the main menu. (L1, L2)
    pub fn open(&mut self) {
        (self.is_open, self.is_new) = (true, true);
    }

    /// While it is, the app shows the results in place of its page.
    pub fn is_open(&self) -> bool {
        self.is_open
    }

    /// What people typed, without spaces around it.
    pub fn text(&self) -> &str {
        self.text.trim()
    }

    /// It starts afresh the next time. The keyboard goes back to where it was.
    pub fn close(&mut self, ctx: &Context) {
        let mut before = std::mem::take(self).before;
        before.give_back(ctx, button_id());
        self.before = before;
    }

    pub(crate) fn check(&mut self, ctx: &Context) {
        self.before.check(ctx, button_id());
    }

    /// The text field in the header bar. `hint` says what it finds, such as "Search all settings".
    pub(crate) fn field(&mut self, ui: &mut Ui, place: Rect, hint: &str) {
        let ctx = ui.ctx().clone();
        let close = Rect::from_min_max(pos2(place.right() - BUTTON, place.top()), place.max);
        let shape = Rect::from_center_size(place.center(), vec2(place.width(), BUTTON));
        let shape = shape.with_max_x(close.left() - 4.0);
        let has_focus = ctx.memory(|memory| memory.has_focus(field_id()));
        if has_focus && !Popup::is_any_open(&ctx) {
            // (before the field gets them)
            let count = |key| ctx.input_mut(|i| i.count_and_consume_key(Modifiers::NONE, key));
            self.down += count(Key::ArrowDown) as isize - count(Key::ArrowUp) as isize;
            self.runs = ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter));
        }
        if !Popup::is_any_open(&ctx)
            && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape))
        {
            self.close(&ctx);
            return;
        }
        if std::mem::take(&mut self.is_new) {
            self.before.remember(&ctx);
            ctx.memory_mut(|memory| memory.request_focus(field_id()));
        }
        let field = Field::new("Search everything", &mut self.text)
            .hint(hint)
            .id(field_id());
        if field.at(ui, shape, shape.with_min_y(place.top())).changed() {
            (self.at, self.known) = (0, None);
            (self.has_moved, self.since, self.was_gone) = (false, None, None);
        }
        let id = header::button_id("close search");
        let item = ui.interact(close, id, Sense::click());
        frame::knob(ui, &item, close, icon::CLOSE, 13.0);
        item.widget_info(|| WidgetInfo::labeled(Role::Button, true, "End the search"));
        if item.clicked() {
            self.close(&ctx);
        }
        item.tip("End the search (Escape)");
    }

    /// The results, in the place of the page. (L6) The commands of `menu` are among them. `note`
    /// says what people should know, such as "Still searching" or where it didn't look. (L7)
    /// Returns what was chosen, and ends the search.
    pub fn show<C: Clone>(
        &mut self,
        ui: &mut Ui,
        found: &[Found<'_, C>],
        menu: &[Item<C>],
        note: &str,
    ) -> Option<C> {
        let panel = egui::CentralPanel::default().frame(Frame::NONE);
        let chosen = panel
            .show(ui, |ui| self.results(ui, found, menu, note))
            .inner;
        if chosen.is_some() {
            self.close(ui.ctx());
        }
        chosen
    }

    fn results<C: Clone>(
        &mut self,
        ui: &mut Ui,
        found: &[Found<'_, C>],
        menu: &[Item<C>],
        note: &str,
    ) -> Option<C> {
        let free = ui.interact(ui.max_rect(), Id::unique("kit-search-free"), Sense::CLICK);
        if free.clicked() {
            self.close(ui.ctx());
            return None;
        }
        let commands = self.commands(ui, menu);
        let all: Vec<&Found<'_, C>> = found.iter().chain(&commands).collect();
        let (by, runs) = (
            std::mem::take(&mut self.down),
            std::mem::take(&mut self.runs),
        );
        if self.text().is_empty() && all.is_empty() {
            return None;
        }
        if all.is_empty() {
            let words = match note.is_empty() {
                true => "Try another word, or only a part of it.",
                false => note,
            };
            let title = format!("Nothing is called \"{}\"", self.text());
            empty(ui, icon::SEARCH, &title, words, None);
            return None;
        }
        let mut alike = HashMap::new();
        for it in &all {
            *alike.entry(it.looks()).or_insert(0) += 1;
        }
        let now = ui.input(|i| i.time);
        let since = *self.since.get_or_insert(now);
        self.has_moved |= by != 0;
        if !self.has_moved && now - since < SEEN {
            self.at = 0;
        } else if let Some((known, count)) = &self.known {
            let is_it = |n: &usize| all[*n].looks() == known.each_ref().map(String::as_str);
            let nearest = (0..all.len()).filter(is_it);
            let nearest = nearest.min_by_key(|n| n.abs_diff(self.at));
            // (if another one looks the same, this may be that one)
            if nearest.is_none_or(|n| alike[&all[n].looks()] != *count) {
                self.was_gone = Some(now);
            } else if by != 0 {
                self.was_gone = None;
            }
            self.at = nearest.unwrap_or(0);
        }
        self.at = (self.at as isize + by).clamp(0, all.len() as isize - 1) as usize;
        let looks = all[self.at].looks();
        self.known = Some((looks.map(str::to_owned), alike[&looks]));
        // (nobody can have meant one that has only just got the mark)
        let is_seen = self.was_gone.is_none_or(|gone| now - gone >= SEEN);
        if runs && is_seen {
            return Some(all[self.at].id.clone());
        }
        let mut chosen = None;
        let area = ScrollArea::vertical().auto_shrink(false).id_salt("results");
        area.show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let room = ui.available_rect_before_wrap();
            let width = (room.width() - 24.0).clamp(0.0, WIDEST);
            let left = room.center().x - width / 2.0;
            let mut kind = "";
            // (A click is for the one that was pressed, also if others come before it. If one that
            // looks the same comes or goes in between, nobody knows which one that is.)
            let mut same = HashMap::new();
            for (n, it) in all.iter().enumerate() {
                let looks = it.looks();
                let before = same.entry(looks).or_insert(0);
                let id = Id::unique(("kit-search-result", looks, *before, alike[&looks]));
                *before += 1;
                if it.kind != kind || n == 0 {
                    kind = it.kind;
                    let (_, rect) = ui.allocate_space(vec2(room.width(), GROUP));
                    let text = short(ui, kind, width);
                    let at = pos2(left + 10.0, rect.bottom() - text.size().y - 6.0);
                    let label = Rect::from_min_size(at, text.size());
                    ui.painter().galley(at, text, dim(ui.visuals()));
                    let id = free.id.with(("group", n));
                    let label = ui.interact(label, id, Sense::hover());
                    label.widget_info(|| WidgetInfo::labeled(Role::Heading, true, kind));
                }
                let (_, rect) = ui.allocate_space(vec2(room.width(), ROW + APART));
                let rect = Rect::from_min_size(pos2(left, rect.top()), vec2(width, ROW));
                if n == self.at && by != 0 {
                    ui.scroll_to_rect(rect.expand(GROUP), None);
                }
                if ui.is_rect_visible(rect) && self.result(ui, rect, id, n, it) {
                    chosen = Some(it.id.clone());
                }
            }
            if !note.is_empty() {
                let (_, rect) = ui.allocate_space(vec2(room.width(), GROUP));
                let text = short(ui, note, width);
                let at = pos2(left + 10.0, rect.center().y - text.size().y / 2.0);
                let label = Rect::from_min_size(at, text.size());
                ui.painter().galley(at, text, dim(ui.visuals()));
                let label = ui.interact(label, free.id.with("note"), Sense::hover());
                label.widget_info(|| WidgetInfo::labeled(Role::Status, true, note));
            }
            ui.add_space(24.0);
        });
        chosen
    }

    /// Returns whether it was clicked.
    fn result<C>(&self, ui: &mut Ui, rect: Rect, id: Id, n: usize, it: &Found<'_, C>) -> bool {
        // (the keyboard stays in the text field)
        let item = ui.interact(rect, id, Sense::CLICK);
        let is_at = n == self.at;
        let label = match it.place.is_empty() {
            true => it.name.to_string(),
            false => format!("{}, {}", it.name, it.place),
        };
        item.widget_info(|| WidgetInfo::selected(Role::ListItem, true, is_at, &label));
        tell_chosen(&item, is_at);
        if is_at {
            ui.ctx().accesskit_node_builder(field_id(), |node| {
                node.set_active_descendant(id.accesskit_id());
            });
        }
        let (painter, visuals) = (ui.painter(), ui.visuals());
        let round = style::round(ui.ctx(), 8.0);
        if is_at {
            style::chosen(painter, visuals, rect, round);
        } else if item.hovered() {
            painter.add(raised(painter, visuals, rect, round, 0.1));
        }
        let slot = Rect::from_min_size(rect.min + vec2(8.0, 6.0), vec2(28.0, ROW - 12.0));
        it.picture.paint(ui, slot, id, None);
        let start = slot.right() + 10.0;
        let room = rect.right() - 12.0 - start;
        let name = short(ui, &it.name, room * 0.65);
        let place = short(ui, &it.place, room - name.size().x - 14.0);
        let is_cut = name.elided || place.elided;
        let y = |text: &Galley| rect.center().y - text.size().y / 2.0;
        let after = pos2(start + name.size().x + 14.0, y(&place));
        let color = visuals.text_color();
        painter.galley(pos2(start, y(&name)), name, color);
        painter.galley(after, place, if is_at { color } else { dim(visuals) });
        let is_clicked = item.clicked();
        if is_cut {
            item.tip(format!("{}\n{}", it.name, it.place));
        }
        is_clicked
    }

    /// A command runs right from the list, so that people can find it without knowing its menu. (L2)
    fn commands<C: Clone>(&self, ui: &Ui, menu: &[Item<C>]) -> Vec<Found<'static, C>> {
        let part = self.text().to_lowercase();
        if part.is_empty() {
            return Vec::new();
        }
        let (mut all, color) = (Vec::new(), ui.visuals().text_color());
        let mut add = |command: &Command<C>, group: &str| {
            if !command.can_run() || !command.name.to_lowercase().contains(&part) {
                return;
            }
            let keys = command.keys_text(ui.ctx());
            let place = match (group.is_empty(), keys.is_empty()) {
                (true, _) => keys,
                (_, true) => group.to_owned(),
                _ => format!("{group}, {keys}"),
            };
            let icon = command.icon.unwrap_or(icon::GO);
            let found = Found::new(
                "Commands",
                Picture::Icon(icon, color),
                command.name.clone(),
                command.id.clone(),
            );
            all.push(found.place(place));
        };
        for item in menu {
            match item {
                Item::Command(command) if command.opens.is_some() => {}
                Item::Command(command) => add(command, ""),
                Item::Menu(_, group, items) => items.iter().for_each(|item| {
                    if let Item::Command(command) = item
                        && command.opens.is_none()
                    {
                        add(command, group);
                    }
                }),
                Item::Line => {}
            }
        }
        all
    }
}
