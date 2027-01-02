use super::card::icon_of;
use super::{Button, keep, kept};
use crate::look::{MenuPlace, look};
use crate::style::{self, Kind};
use crate::{bottom, header, icon};
use egui::accesskit::Live;
use egui::{
    Align, Align2, Area, Context, Event, Frame, Id, LayerId, Layout, Margin, Order, Pos2, Rect,
    Role, Shape, TextStyle, Ui, UiBuilder, Vec2, pos2, vec2,
};
use std::time::Duration;

/// How long a notice stays at least. (Q2)
const STAYS: f64 = 10.0;
/// More than that would cover too much.
const MOST: usize = 3;
const WIDTH: f32 = 380.0;
/// From the bars and from each other.
const GAP: f32 = 8.0;
/// How long one slides in, or closes a gap. (C5)
const SLIDES: f64 = 0.18;
/// How long a click on one that has just moved does nothing. It was meant for what was there before.
const SETTLES: f64 = 0.4;
/// How long the pointer has to rest before a notice may come where it is.
const RESTS: f64 = 1.0;
/// How high the line with the buttons is, and what is above and below it.
const SIDE: f32 = 30.0;
const MARGIN: f32 = 9.0;

/// Short notices near where people look. The first one slides in from the upper or from the lower edge
/// of the window, whichever is closer to the pointer, or to what has the keyboard. It is never below
/// the pointer, so nobody clicks it by accident. The next ones join it, so that all of them are in one
/// place. (Q8) They cover a little of the content, and never push it aside. (N3)
///
/// Use them for what has just happened, such as "3 files are in the trash" with the button "Undo".
/// (Q1) An error stays until somebody closes it, and the others stay for ten seconds, and as long as
/// the pointer or the keyboard is on them. (Q2) There are at most three. Others wait until there is
/// room, but what has no button and is no error goes first.
pub struct Notices<C> {
    /// The ones without a place wait.
    all: Vec<Notice<C>>,
    next: u64,
    /// Where all of them are, as long as there are some.
    column: Option<Column>,
    /// Where people looked last, if that is known.
    near: Option<Pos2>,
    /// Whether they use the keyboard.
    has_keys: bool,
    /// When the pointer moved or pressed something.
    moved: f64,
}

struct Notice<C> {
    id: u64,
    kind: Kind,
    words: String,
    action: Option<(C, String)>,
    /// Nothing until it was seen for the first time.
    until: Option<f64>,
    place: Option<Place>,
}

/// One below the other, from this edge on.
#[derive(Clone, Copy)]
struct Column {
    is_top: bool,
    x: f32,
}

impl Column {
    /// Where one is that is so far from the edge.
    fn rect(&self, room: Rect, far: f32, size: Vec2) -> Rect {
        let y = match self.is_top {
            true => room.top() + far,
            false => room.bottom() - far - size.y,
        };
        // (the window can be smaller now)
        let x = self.x.min(room.right() - size.x).max(room.left());
        Rect::from_min_size(pos2(x, y), size)
    }
}

/// How far a notice is from the edge, and from where it came at which time.
#[derive(Clone, Copy)]
struct Place {
    far: f32,
    from: f32,
    since: f64,
    height: f32,
}

impl Place {
    /// It comes from behind the edge.
    fn new(far: f32, height: f32, now: f64) -> Self {
        Self {
            far,
            from: -height - 2.0 * GAP,
            since: now,
            height,
        }
    }

    fn go(&mut self, far: f32, now: f64) {
        if (self.far - far).abs() > 0.5 {
            (self.from, self.far, self.since) = (self.at(now), far, now);
        }
    }

    fn moves(&self, now: f64) -> bool {
        now < self.since + SLIDES
    }

    fn at(&self, now: f64) -> f32 {
        let part = ((now - self.since) / SLIDES).clamp(0.0, 1.0) as f32;
        self.far + (self.from - self.far) * (1.0 - part).powi(3)
    }
}

impl<C> Default for Notices<C> {
    fn default() -> Self {
        Self {
            all: Vec::new(),
            next: 0,
            column: None,
            near: None,
            has_keys: false,
            moved: f64::NEG_INFINITY,
        }
    }
}

impl<C: Clone> Notices<C> {
    pub fn tell(&mut self, kind: Kind, words: impl Into<String>) {
        self.add(kind, words.into(), None);
    }

    /// The same with a button, such as "Undo" or "Try again".
    pub fn offer(&mut self, kind: Kind, words: impl Into<String>, id: C, button: &str) {
        self.add(kind, words.into(), Some((id, button.into())));
    }

    fn add(&mut self, kind: Kind, words: String, action: Option<(C, String)>) {
        // (nobody has to read or close the same thing twice)
        let same = |old: &&mut Notice<C>| {
            old.kind == kind && old.words == words && old.action.is_none() && action.is_none()
        };
        if let Some(old) = self.all.iter_mut().find(same) {
            old.until = None;
            return;
        }
        self.all.push(Notice {
            id: self.next,
            kind,
            words,
            action,
            until: None,
            place: None,
        });
        self.next += 1;
        let can_go = |notice: &Notice<C>| notice.kind != Kind::Bad && notice.action.is_none();
        let old = self.all.iter().position(can_go);
        if let Some(old) = old.filter(|at| self.all.len() > MOST && at + 1 < self.all.len()) {
            self.all.remove(old);
        }
    }

    /// Where people look: at what has the keyboard if they used that last, or else at the pointer.
    fn look_around(&mut self, ctx: &Context) {
        let (pointer, keys, moved) = ctx.input(|i| {
            let is_key = |event: &Event| matches!(event, Event::Key { pressed: true, .. });
            let is_pointer = |event: &Event| {
                matches!(event, Event::PointerMoved(_) | Event::PointerButton { .. })
            };
            (
                i.pointer.latest_pos(),
                i.events.iter().any(is_key),
                i.events.iter().any(is_pointer),
            )
        });
        self.has_keys = (self.has_keys || keys) && !moved;
        if moved {
            self.moved = ctx.input(|i| i.time);
        }
        let focused = ctx.memory(|memory| memory.focused());
        let focused = focused.filter(|_| self.has_keys);
        let focused = focused.and_then(|id| ctx.read_response(id));
        let now = focused.map(|item| item.rect.center()).or(pointer);
        self.near = now.or(self.near);
    }

    /// Close the gaps, and give each that waits a place, as long as there is room.
    fn place(&mut self, ui: &Ui, room: Rect, width: f32, now: f64) {
        if !self.all.iter().any(|notice| notice.place.is_some()) {
            self.column = None;
        }
        let question = super::dialog::place_of_front(ui.ctx());
        let is_covered = |rect: Rect| question.is_some_and(|at| at.intersects(rect));
        let (mut far, mut is_full) = (0.0, false);
        for n in 0..self.all.len() {
            let size = vec2(width, height(ui, width, &self.all[n]));
            // (in a tiny window, the first one is there in any case)
            is_full |= n >= MOST || n > 0 && far + size.y > room.height();
            let place = self.all[n].place.filter(|_| !is_full);
            self.all[n].place = place.or_else(|| {
                let column = match self.column {
                    Some(column) => column,
                    None => self.choose(ui, room, size, is_covered),
                };
                // (those after it wait too, so that they stay in order)
                let rect = column.rect(room, far, size);
                let pointer = ui.input(|i| i.pointer.latest_pos());
                let is_busy = now < self.moved + RESTS;
                if n > 0 && is_busy && pointer.is_some_and(|at| rect.expand(12.0).contains(at)) {
                    let rest = Duration::from_secs_f64(self.moved + RESTS - now + 0.02);
                    ui.ctx().request_repaint_after(rest);
                    is_full = true;
                }
                is_full |= n > 0 && is_covered(rect);
                self.column = Some(column);
                (!is_full).then(|| Place::new(far, size.y, now))
            });
            if let Some(place) = &mut self.all[n].place {
                place.go(far, now);
                place.height = size.y;
            }
            far += size.y + GAP;
        }
    }

    /// Where the first one goes: near where people look, but not below the pointer, and not behind a
    /// question.
    fn choose(&self, ui: &Ui, room: Rect, size: Vec2, covered: impl Fn(Rect) -> bool) -> Column {
        let near = self.near.unwrap_or(room.center_bottom());
        let is_top = near.y < room.center().y;
        let mut beside = [near.x - 24.0 - size.x, near.x + 24.0];
        // (first the side with more room)
        if near.x < room.center().x {
            beside.reverse();
        }
        let columns = [near.x - size.x / 2.0, beside[0], beside[1]];
        let edge = |is_top| columns.map(|x| Column { is_top, x });
        let all = [edge(is_top), edge(!is_top)].concat();
        let pointer = ui.input(|i| i.pointer.latest_pos());
        // (others may join it, and none of them should get below the pointer)
        let most = vec2(size.x, MOST as f32 * (size.y + GAP));
        let is_free = |column: &Column, size: Vec2| {
            let rect = column.rect(room, 0.0, size).expand(12.0);
            !pointer.is_some_and(|at| rect.contains(at))
        };
        let is_seen = |column: &Column| !covered(column.rect(room, 0.0, size));
        let best = all.iter().find(|it| is_free(it, most) && is_seen(it));
        let best = best.or(all.iter().find(|it| is_free(it, size) && is_seen(it)));
        let best = best.or(all.iter().find(|it| is_free(it, size)));
        *best.unwrap_or(&all[0])
    }

    /// Call it last in each frame, also while there are none. Returns what was pressed.
    pub fn show(&mut self, ui: &Ui) -> Option<C> {
        let ctx = ui.ctx();
        self.look_around(ctx);
        if self.all.is_empty() {
            return None;
        }
        let now = ctx.input(|i| i.time);
        let window = ctx.content_rect();
        let bar = match look(ctx).menu {
            MenuPlace::Bar => header::MENU_BAR,
            MenuPlace::Button => 0.0,
        };
        // (between the bars, whether or not this window has all of them)
        let room = window
            .with_min_y(window.top() + header::HEIGHT + bar)
            .with_max_y(window.bottom() - bottom::HEIGHT);
        let inner = room.shrink2(vec2(16.0, GAP));
        let width = WIDTH.min(inner.width());
        let is_calm = look(ctx).is_calm;
        self.place(ui, inner, width, now);
        let column = self.column?;
        let question = super::dialog::place_of_front(ctx);
        let (mut chosen, mut closed, mut is_any_used) = (None, None, false);
        for notice in &mut self.all {
            let Some(place) = notice.place else {
                // (its time begins again when people can see it)
                notice.until = None;
                continue;
            };
            let moves = place.moves(now) && !is_calm;
            if moves {
                ctx.request_repaint();
            }
            let far = if moves { place.at(now) } else { place.far };
            let rect = column.rect(inner, far, vec2(width, place.height));
            let (at, pivot) = match column.is_top {
                true => (rect.left_top(), Align2::LEFT_TOP),
                false => (rect.left_bottom(), Align2::LEFT_BOTTOM),
            };
            // (a question is above them, and so is a menu)
            let layer = layer(notice.id);
            keep(ctx, layer.id.with("notice"), ());
            let area = Area::new(layer.id)
                .order(layer.order)
                .pivot(pivot)
                .fixed_pos(at)
                .constrain(false)
                .fade_in(false);
            let shown = area.show(ctx, |ui| {
                // (it comes out from below the bar)
                if moves {
                    ui.set_clip_rect(room);
                }
                one(ui, width, notice)
            });
            let (is_used, pressed, closes) = shown.inner;
            let end = match notice.kind {
                Kind::Bad => f64::INFINITY,
                _ => now + STAYS,
            };
            let until = notice.until.get_or_insert(end);
            // (nobody can read it behind a question)
            let is_hidden = question.is_some_and(|at| at.intersects(rect));
            if is_hidden {
                *until = until.max(now + STAYS);
            }
            is_any_used |= is_used;
            if now < place.since + SETTLES {
                continue;
            }
            if pressed || closes {
                closed = Some(notice.id);
            }
            if pressed {
                chosen = notice.action.as_ref().map(|(id, _)| id.clone());
            }
        }
        // (none of them goes now, as then the others would move)
        if is_any_used {
            for until in self.all.iter_mut().filter_map(|it| it.until.as_mut()) {
                *until = until.max(now + STAYS / 2.0);
            }
        }
        let count = self.all.len();
        self.all.retain(|notice| {
            closed != Some(notice.id) && notice.until.is_none_or(|until| until > now)
        });
        if self.all.len() < count {
            // (it is still in this frame)
            ctx.request_repaint();
        }
        let next = self.all.iter().filter_map(|notice| notice.until);
        let next = next.fold(f64::INFINITY, f64::min) - now;
        if next.is_finite() {
            ctx.request_repaint_after(Duration::from_secs_f64(next.max(0.0) + 0.02));
        }
        chosen
    }
}

fn layer(id: u64) -> LayerId {
    LayerId::new(Order::Middle, Id::unique("kit-notice").with(id))
}

/// Whether this layer is a notice that is there now.
pub(super) fn is_notice(ctx: &Context, layer: LayerId) -> bool {
    kept::<()>(ctx, layer.id.with("notice")).is_some()
}

fn action_of<C>(width: f32, notice: &Notice<C>) -> Option<Button> {
    let action = notice.action.as_ref();
    action.map(|(_, name)| Button::new(name).at_most(width / 2.0))
}

/// How much of the width isn't for the words.
fn beside_words<C>(ui: &Ui, width: f32, notice: &Notice<C>) -> f32 {
    let action = action_of(width, notice).map_or(0.0, |it| it.width(ui) + 8.0);
    24.0 + 28.0 + action + SIDE + 8.0
}

/// How high it is going to be.
fn height<C>(ui: &Ui, width: f32, notice: &Notice<C>) -> f32 {
    let font = TextStyle::Body.resolve(ui.style());
    let (words, room) = (
        notice.words.clone(),
        width - beside_words(ui, width, notice),
    );
    let words = ui
        .painter()
        .layout(words, font, style::dim(ui.visuals()), room);
    words.size().y.max(SIDE) + 2.0 * MARGIN
}

/// Returns whether the pointer or the keyboard is on it, and whether its button or the one to close
/// it was pressed.
fn one<C>(ui: &mut Ui, width: f32, notice: &Notice<C>) -> (bool, bool, bool) {
    let back = ui.painter().add(Shape::Noop);
    let (mut pressed, mut closes, mut has_focus) = (false, false, false);
    let frame = Frame::NONE.inner_margin(Margin::symmetric(12, MARGIN as i8));
    let inner = UiBuilder::new().id_salt(notice.id);
    let shown = ui.scope_builder(inner, |ui| {
        frame.show(ui, |ui| {
            ui.set_width(width - 24.0);
            ui.spacing_mut().interact_size.y = SIDE;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                let color = style::color(ui.visuals(), notice.kind);
                let (_, slot) = ui.allocate_space(vec2(20.0, SIDE));
                let icon = icon_of(notice.kind).unwrap_or(icon::PROPERTIES);
                icon.paint(ui.painter(), slot, 20.0, color);
                let close = Button::only_icon(icon::CLOSE, "Close").quiet();
                let rest = vec2(width - beside_words(ui, width, notice), SIDE);
                ui.allocate_ui_with_layout(rest, Layout::left_to_right(Align::Center), |ui| {
                    ui.set_min_width(rest.x);
                    let words = ui.add(egui::Label::new(&notice.words).wrap());
                    // Screen readers say it at once, and what the color and the icon mean.
                    ui.ctx().accesskit_node_builder(words.id, |node| {
                        let (role, live) = match notice.kind {
                            Kind::Bad => (Role::Alert, Live::Assertive),
                            _ => (Role::Status, Live::Polite),
                        };
                        let kind = match notice.kind {
                            Kind::Bad => "Error: ",
                            Kind::Warning => "Warning: ",
                            _ => "",
                        };
                        node.set_role(role);
                        node.set_live(live);
                        node.clear_value();
                        node.set_label(format!("{kind}{}", notice.words));
                    });
                });
                if let Some(action) = action_of(width, notice) {
                    let item = action.add(ui);
                    (pressed, has_focus) = (item.clicked(), item.has_focus());
                }
                let close = close.add(ui);
                closes = close.clicked();
                has_focus |= close.has_focus();
            });
        })
    });
    let rect = shown.inner.response.rect;
    let round = style::round(ui.ctx(), 12.0);
    let shapes = style::float(ui.painter(), ui.visuals(), rect, round);
    ui.painter().set(back, shapes);
    (has_focus || ui.rect_contains_pointer(rect), pressed, closes)
}
