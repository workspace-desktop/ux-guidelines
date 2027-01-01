use super::card::icon_of;
use super::{Button, keep, kept};
use crate::look::{MenuPlace, look};
use crate::style::{self, Kind};
use crate::{bottom, header, icon};
use egui::accesskit::Live;
use egui::{
    Align, Align2, Area, Context, Event, Frame, Id, LayerId, Layout, Margin, Order, Pos2, Rect,
    Role, Shape, TextStyle, Ui, UiBuilder, pos2, vec2,
};
use std::time::Duration;

/// How long a notice stays at least. (Q2)
const STAYS: f64 = 10.0;
/// More than that would cover too much.
const MOST: usize = 3;
const WIDTH: f32 = 380.0;
/// From the bars and from each other.
const GAP: f32 = 8.0;
/// How long it slides in. (C5)
const SLIDES: f64 = 0.18;
/// How high the line with the buttons is, and what is above and below it.
const SIDE: f32 = 30.0;
const MARGIN: f32 = 9.0;

/// Short notices near where people look. They slide in from the upper or from the lower edge of the
/// window, whichever is closer to the pointer, or to what has the keyboard. Then they stay where they
/// are, never below the pointer, so nobody clicks one by accident. (Q8) They cover a little of the
/// content, and never push it aside. (N3)
///
/// Use them for what has just happened, such as "3 files are in the trash" with the button "Undo".
/// (Q1) An error stays until somebody closes it, and the others stay for ten seconds, and as long as
/// the pointer or the keyboard is on them. (Q2) There are at most three. Others wait until there is
/// room, but what has no button and is no error goes first.
pub struct Notices<C> {
    /// The ones without a place wait.
    all: Vec<Notice<C>>,
    next: u64,
    /// Where people looked last, if that is known.
    near: Option<Pos2>,
    /// Whether they use the keyboard.
    has_keys: bool,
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

/// It keeps this when other notices go, so that no button moves. (N4)
#[derive(Clone, Copy)]
struct Place {
    is_top: bool,
    x: f32,
    /// How far it is from its edge, and how high.
    far: f32,
    height: f32,
    since: f64,
}

impl Place {
    fn rect(&self, room: Rect, width: f32) -> Rect {
        let y = match self.is_top {
            true => room.top() + self.far,
            false => room.bottom() - self.far - self.height,
        };
        // (the window can be smaller now)
        let x = self.x.min(room.right() - width).max(room.left());
        Rect::from_min_size(pos2(x, y), vec2(width, self.height))
    }
}

impl<C> Default for Notices<C> {
    fn default() -> Self {
        Self {
            all: Vec::new(),
            next: 0,
            near: None,
            has_keys: false,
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
        let focused = ctx.memory(|memory| memory.focused());
        let focused = focused.filter(|_| self.has_keys);
        let focused = focused.and_then(|id| ctx.read_response(id));
        let now = focused.map(|item| item.rect.center()).or(pointer);
        self.near = now.or(self.near);
    }

    /// Give each that waits a place, as long as there is room.
    fn place(&mut self, ui: &Ui, room: Rect, width: f32, now: f64) {
        let pointer = ui.input(|i| i.pointer.latest_pos());
        for n in 0..self.all.len() {
            let taken: Vec<_> = self.all.iter().filter_map(|notice| notice.place).collect();
            if self.all[n].place.is_some() {
                continue;
            }
            if taken.len() >= MOST {
                break;
            }
            let height = height(ui, width, &self.all[n]);
            let near = self.near.unwrap_or(room.center_bottom());
            let is_top = near.y < room.center().y;
            let in_middle = near.x - width / 2.0;
            let beside = [near.x + 24.0, near.x - 24.0 - width];
            let mut free = Vec::new();
            for is_top in [is_top, !is_top] {
                // (they stay in one column at each edge)
                let column = taken.iter().find(|place| place.is_top == is_top);
                let columns = match column {
                    Some(place) => vec![place.x],
                    None => [&[in_middle][..], &beside].concat(),
                };
                let ends = taken.iter().filter(|place| place.is_top == is_top);
                let mut ends: Vec<_> = ends.map(|place| place.far + place.height + GAP).collect();
                ends.push(0.0);
                ends.sort_by(f32::total_cmp);
                for far in ends {
                    free.extend(columns.iter().map(|x| Place {
                        is_top,
                        x: *x,
                        far,
                        height,
                        since: now,
                    }));
                }
            }
            let is_free = |place: &&Place| {
                let rect = place.rect(room, width);
                let taken = taken.iter().map(|place| place.rect(room, width));
                let mut taken = taken.map(|taken| taken.expand(GAP - 1.0));
                let is_below = |at: Pos2| rect.expand(12.0).contains(at);
                room.contains_rect(rect)
                    && !taken.any(|taken| taken.intersects(rect))
                    && !pointer.is_some_and(is_below)
            };
            // (in a tiny window, the first one is there in any case)
            let place = free.iter().find(is_free).copied();
            let place = place.or(free.first().copied().filter(|_| taken.is_empty()));
            match place {
                Some(place) => self.all[n].place = Some(place),
                None => break,
            }
        }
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
        self.place(ui, inner, width, now);
        let is_calm = look(ctx).is_calm;
        let mut chosen = None;
        let mut closed = None;
        for notice in &mut self.all {
            let Some(place) = notice.place else {
                continue;
            };
            let rect = place.rect(inner, width);
            let part = ((now - place.since) / SLIDES).clamp(0.0, 1.0) as f32;
            let part = if is_calm { 1.0 } else { part };
            if part < 1.0 {
                ctx.request_repaint();
            }
            let hidden = (1.0 - part).powi(3) * (place.far + place.height + 2.0 * GAP);
            let (at, pivot) = match place.is_top {
                true => (rect.left_top() - vec2(0.0, hidden), Align2::LEFT_TOP),
                false => (rect.left_bottom() + vec2(0.0, hidden), Align2::LEFT_BOTTOM),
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
                if part < 1.0 {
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
            if is_used {
                *until = until.max(now + STAYS / 2.0);
            }
            if pressed || closes {
                closed = Some(notice.id);
            }
            if pressed {
                chosen = notice.action.as_ref().map(|(id, _)| id.clone());
            }
        }
        // (only now is it known which of them are used)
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

fn action_of<C>(notice: &Notice<C>) -> Option<Button> {
    notice.action.as_ref().map(|(_, name)| Button::new(name))
}

/// How much of the width isn't for the words.
fn beside_words<C>(ui: &Ui, notice: &Notice<C>) -> f32 {
    let action = action_of(notice).map_or(0.0, |it| it.width(ui) + 8.0);
    24.0 + 28.0 + action + SIDE + 8.0
}

/// How high it is going to be.
fn height<C>(ui: &Ui, width: f32, notice: &Notice<C>) -> f32 {
    let font = TextStyle::Body.resolve(ui.style());
    let (words, room) = (notice.words.clone(), width - beside_words(ui, notice));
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
                let rest = vec2(width - beside_words(ui, notice), SIDE);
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
                if let Some(action) = action_of(notice) {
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
