//! The sidebar: the places that people switch between all day, such as folders. (T4, T5, T11)

use crate::frame::Side;
use crate::header::{self, Before};
use crate::look::look;
use crate::menu::{self, Command, Item};
use crate::parts::{LINE, Moved, handle, short, tell_chosen};
use crate::style::{self, dim, off, raised, veil};
use crate::tip::Tip;
use egui::{
    Area, EventFilter, Frame, Galley, Id, Key, Modifiers, Order, Panel, Popup, Rect, Role,
    ScrollArea, Sense, Stroke, StrokeKind, Ui, UiBuilder, WidgetInfo, pos2, vec2,
};

/// How wide it is at first, and how wide people can make it.
const WIDTH: f32 = 220.0;
const LEAST: f32 = 150.0;
const MOST: f32 = 400.0;
/// What the page beside it needs. With less, the sidebar opens over it. (T5)
const PAGE: f32 = 420.0;
const ROW: f32 = 32.0;
const APART: f32 = 3.0;
const MARGIN: f32 = 8.0;
/// How long it takes to slide in, in seconds. (C5)
const SLIDES: f32 = 0.15;

/// Whether the sidebar is open, and how wide it is. The app keeps it, also when it is closed.
#[derive(Clone, Debug)]
pub struct Sidebar {
    /// What the person chose for a wide window. It is open at first. (T4)
    pub is_open: bool,
    pub width: f32,
    /// In a narrow window, whether it is open over the page, and what opened it.
    is_over: bool,
    is_narrow: bool,
    /// It has just opened, and the keyboard goes there.
    is_new: bool,
    before: Before,
    /// The keyboard was in it when it was drawn last.
    has_focus: bool,
}

impl Default for Sidebar {
    fn default() -> Self {
        Self {
            is_open: true,
            width: WIDTH,
            is_over: false,
            is_narrow: false,
            is_new: false,
            before: Before::default(),
            has_focus: false,
        }
    }
}

fn button_id() -> Id {
    header::button_id(("start", 0usize))
}

impl Sidebar {
    /// For the command of its button, which also is in the main menu. (M1)
    pub fn toggle(&mut self) {
        if self.is_narrow {
            self.is_over = !self.is_over;
            self.is_new = self.is_over;
        } else {
            self.is_open = !self.is_open;
        }
    }

    /// Whether it can be seen now, for the mark in the main menu.
    pub fn is_shown(&self) -> bool {
        if self.is_narrow {
            self.is_over
        } else {
            self.is_open
        }
    }

    /// Call it after the bars and before the page. Each [`Command`] is a place, and the open one is
    /// [`Command::one_of`] with `true`. An [`Item::Menu`] is a group with its name above. `menu` is
    /// for a right click on a place. Returns what was chosen in the sidebar or in that menu.
    pub fn show<C: Clone>(
        &mut self,
        ui: &mut Ui,
        name: &str,
        places: &[Item<C>],
        menu: impl Fn(&C) -> Vec<Item<C>>,
    ) -> Option<C> {
        if !self.width.is_finite() {
            self.width = WIDTH;
        }
        self.width = self.width.clamp(LEAST, MOST);
        let room = ui.available_rect_before_wrap();
        self.is_narrow = room.width() - self.width < PAGE;
        self.before.check(ui.ctx(), button_id());
        // (also if its button or its keys have closed it)
        if std::mem::take(&mut self.has_focus) && !self.is_shown() {
            self.before.give_back(ui.ctx(), button_id());
        }
        // It is on the side across from the window buttons. (T11, H18)
        let is_left = look(ui.ctx()).side == Side::Right;
        if self.is_narrow {
            return self.over(ui, room, is_left, name, places, &menu);
        }
        self.is_over = false;
        self.before.forget();
        if !self.is_open {
            return None;
        }
        let panel = match is_left {
            true => Panel::left("kit-sidebar"),
            false => Panel::right("kit-sidebar"),
        };
        let panel = panel
            .exact_size(self.width)
            .resizable(false)
            .show_separator_line(false)
            .frame(Frame::NONE);
        let shown = panel.show(ui, |ui| {
            crate::glass::is_at(ui, "kit-sidebar");
            let whole = ui.max_rect();
            ui.painter()
                .rect_filled(whole, 0.0, veil(ui.visuals(), 0.05));
            let (mut rect, mut line) = (whole, whole);
            if is_left {
                rect.max.x -= LINE;
                line.min.x = rect.max.x;
            } else {
                rect.min.x += LINE;
                line.max.x = rect.min.x;
            }
            let (chosen, has_focus) = list(ui, rect, name, places, &menu, false);
            self.has_focus = has_focus;
            let id = Id::unique("kit-sidebar-line");
            (chosen, handle(ui, id, line, false, "Width of the sidebar"))
        });
        let (chosen, moved) = shown.inner;
        match moved {
            Some(Moved::By(by)) if is_left => self.width += by,
            Some(Moved::By(by)) => self.width -= by,
            Some(Moved::Back) => self.width = WIDTH,
            None => {}
        }
        // (the page keeps its room, or the line would suddenly be gone)
        let most = (room.width() - PAGE).min(MOST);
        self.width = self.width.clamp(LEAST, most.max(LEAST));
        chosen
    }

    /// In a narrow window, it lies over the page until something is chosen. (T5)
    fn over<C: Clone>(
        &mut self,
        ui: &mut Ui,
        room: Rect,
        is_left: bool,
        name: &str,
        places: &[Item<C>],
        menu: &impl Fn(&C) -> Vec<Item<C>>,
    ) -> Option<C> {
        let (ctx, id) = (ui.ctx().clone(), Id::unique("kit-sidebar-over"));
        let time = if look(&ctx).is_calm { 0.0 } else { SLIDES };
        let part = ctx.animate_bool_with_time(id, self.is_over, time);
        let is_new = self.is_new;
        match (is_new, self.is_over) {
            (true, _) => self.before.remember(&ctx),
            (_, false) => self.before.forget(),
            _ => {}
        }
        if part == 0.0 {
            return None;
        }
        let width = self.width.min(room.width() - 48.0);
        let left = match is_left {
            true => room.left() - (1.0 - part) * width,
            false => room.right() - part * width,
        };
        let rect = Rect::from_min_size(pos2(left, room.top()), vec2(width, room.height()));
        let area = Area::new(id)
            .order(Order::Middle)
            .fixed_pos(rect.min)
            .constrain(false)
            .movable(false);
        let shown = area.show(&ctx, |ui| {
            ui.set_clip_rect(room);
            let (painter, visuals) = (ui.painter(), ui.visuals());
            painter.add(style::float(painter, visuals, rect, 0.0));
            // (nothing below it gets the pointer)
            ui.allocate_rect(rect, Sense::CLICK | Sense::DRAG);
            list(ui, rect, name, places, menu, is_new)
        });
        let (chosen, has_focus) = shown.inner;
        // (egui doesn't show it in the very first frame, so the keyboard can't be there yet)
        self.is_new &= !has_focus;
        if !self.is_over {
            return None;
        }
        self.has_focus = has_focus;
        if Popup::is_any_open(&ctx) {
            return chosen;
        }
        let pressed = ctx.input(|i| i.pointer.any_pressed().then(|| i.pointer.interact_pos()));
        let is_outside = |at: &egui::Pos2| room.contains(*at) && !rect.contains(*at);
        let is_outside = pressed.flatten().as_ref().is_some_and(is_outside);
        let is_escape = ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
        if chosen.is_some() || is_outside || is_escape {
            (self.is_over, self.has_focus) = (false, false);
            if has_focus || is_escape {
                self.before.give_back(&ctx, button_id());
            }
        }
        chosen
    }
}

/// Returns what was chosen, and whether the keyboard is in it.
fn list<C: Clone>(
    ui: &mut Ui,
    rect: Rect,
    name: &str,
    places: &[Item<C>],
    menu: &impl Fn(&C) -> Vec<Item<C>>,
    is_new: bool,
) -> (Option<C>, bool) {
    let id = Id::unique("kit-sidebar-list");
    let mut inside = ui.new_child(UiBuilder::new().max_rect(rect).id_salt(id));
    inside.set_clip_rect(ui.clip_rect().intersect(rect));
    let mut all: Vec<&Command<C>> = Vec::new();
    for item in places {
        match item {
            Item::Command(command) => all.push(command),
            Item::Menu(_, _, items) => all.extend(items.iter().filter_map(|item| match item {
                Item::Command(command) => Some(command),
                _ => None,
            })),
            Item::Line => {}
        }
    }
    // One stop for the Tab key. (K5)
    let open = all.iter().position(|it| it.checked == Some(true));
    let of = |n: usize| id.with(n);
    let mut at = (0..all.len()).find(|n| ui.memory(|m| m.has_focus(of(*n))));
    let mut shows = false;
    let has_focus = at.is_some();
    if let Some(now) = at {
        let arrows = EventFilter {
            vertical_arrows: true,
            ..Default::default()
        };
        ui.memory_mut(|m| m.set_focus_lock_filter(of(now), arrows));
        // (a right-click menu needs them for itself)
        let has_menu = Popup::is_any_open(ui.ctx());
        let pressed = |key| !has_menu && ui.input(|i| i.key_pressed(key));
        let to = match () {
            _ if pressed(Key::ArrowDown) => now + 1,
            _ if pressed(Key::ArrowUp) => now.saturating_sub(1),
            _ if pressed(Key::Home) => 0,
            _ if pressed(Key::End) => usize::MAX,
            _ => now,
        };
        at = Some(to.min(all.len() - 1));
    } else if is_new && !all.is_empty() {
        at = Some(open.unwrap_or(0));
        shows = true;
    }
    if let Some(at) = at
        && !ui.memory(|m| m.has_focus(of(at)))
    {
        ui.memory_mut(|m| m.request_focus(of(at)));
        shows = true;
    }
    let stop = at.or(open).unwrap_or(0);
    ui.ctx().accesskit_node_builder(inside.unique_id(), |node| {
        node.set_role(Role::List);
        node.set_label(name);
    });
    let (mut chosen, mut n) = (None, 0);
    let area = ScrollArea::vertical().auto_shrink(false).id_salt(id);
    area.show(&mut inside, |ui| {
        ui.spacing_mut().item_spacing.y = APART;
        ui.add_space(MARGIN);
        let mut place = |ui: &mut Ui, command: &Command<C>| {
            let show = shows && n == stop;
            let sense = if n == stop {
                Sense::click()
            } else {
                Sense::CLICK
            };
            let it = row(ui, of(n), command, sense, show, menu);
            chosen = chosen.take().or(it);
            n += 1;
        };
        for item in places {
            match item {
                Item::Command(command) => place(ui, command),
                Item::Line => {
                    let (_, rect) = ui.allocate_space(vec2(ui.available_width(), 9.0));
                    let line = Stroke::new(1.0, veil(ui.visuals(), 0.16));
                    let x = rect.x_range().shrink(MARGIN + 4.0);
                    ui.painter().hline(x, rect.center().y, line);
                }
                Item::Menu(_, name, items) => {
                    ui.add_space(8.0);
                    let (_, rect) = ui.allocate_space(vec2(ui.available_width(), 22.0));
                    let text = short(ui, name, rect.width() - 2.0 * (MARGIN + 8.0));
                    let at = pos2(rect.left() + MARGIN + 8.0, rect.top() + 1.0);
                    let label = Rect::from_min_size(at, text.size());
                    ui.painter().galley(at, text, dim(ui.visuals()));
                    let label = ui.interact(label, id.with(("group", name)), Sense::hover());
                    label.widget_info(|| WidgetInfo::labeled(Role::Heading, true, name));
                    for item in items {
                        if let Item::Command(command) = item {
                            place(ui, command);
                        }
                    }
                }
            }
        }
        ui.add_space(MARGIN);
    });
    (chosen, has_focus)
}

fn row<C: Clone>(
    ui: &mut Ui,
    id: Id,
    command: &Command<C>,
    sense: Sense,
    shows: bool,
    menu: &impl Fn(&C) -> Vec<Item<C>>,
) -> Option<C> {
    const ICON: f32 = 18.0;
    let (_, rect) = ui.allocate_space(vec2(ui.available_width(), ROW));
    let item = ui.interact(rect, id, sense);
    let (is_open, can_run) = (command.checked == Some(true), command.can_run());
    let shape = rect.shrink2(vec2(MARGIN, 0.0));
    let round = style::round(ui.ctx(), 8.0);
    let (painter, visuals) = (ui.painter(), ui.visuals());
    if is_open {
        style::chosen(painter, visuals, shape, round);
    } else if can_run && item.hovered() {
        let part = if item.is_pointer_button_down_on() {
            0.2
        } else {
            0.1
        };
        painter.add(raised(painter, visuals, shape, round, part));
    }
    if style::has_ring(&item) {
        painter.rect_stroke(shape, round, style::ring(visuals), StrokeKind::Inside);
    }
    let color = if can_run {
        visuals.text_color()
    } else {
        off(visuals)
    };
    let mut x = shape.left() + 9.0;
    if let Some(icon) = command.icon {
        let slot = Rect::from_min_size(pos2(x, shape.top()), vec2(ICON, shape.height()));
        icon.paint(painter, slot, ICON, color);
        x += ICON + 9.0;
    }
    let y = |text: &Galley| shape.center().y - text.size().y / 2.0;
    let end = shape.right() - 10.0;
    let more = short(ui, command.at_end(), (end - x) * 0.5);
    let name = short(ui, &command.name, end - x - more.size().x - 8.0);
    let is_cut = name.elided;
    painter.galley(pos2(x, y(&name)), name, color);
    let color = if is_open { color } else { dim(visuals) };
    painter.galley(pos2(end - more.size().x, y(&more)), more, color);
    item.widget_info(|| {
        let label = match command.at_end() {
            "" => command.name.clone(),
            more => format!("{}, {more}", command.name),
        };
        WidgetInfo::selected(Role::ListItem, can_run, is_open, label)
    });
    tell_chosen(&item, is_open);
    if shows {
        ui.scroll_to_rect(rect, None);
    }
    let mut chosen = (item.clicked() && can_run).then(|| command.id.clone());
    let items = menu(&command.id);
    if !items.is_empty() {
        chosen = chosen.or(menu::context(&item, &items));
    }
    match &command.missing {
        Some(missing) => drop(item.tip(missing)),
        None if is_cut => drop(item.tip(&command.name)),
        None => {}
    }
    chosen
}
