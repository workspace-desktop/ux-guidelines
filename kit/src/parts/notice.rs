use super::Button;
use super::card::icon_of;
use crate::bottom;
use crate::icon;
use crate::style::{self, Kind};
use egui::accesskit::Live;
use egui::{
    Align, Align2, Area, Frame, Id, LayerId, Layout, Margin, Order, Role, Shape, Ui, UiBuilder,
    vec2,
};
use std::time::Duration;

/// How long a notice stays at least. (Q2)
const STAYS: f64 = 10.0;
/// More than that would cover too much.
const MOST: usize = 3;
const WIDTH: f32 = 380.0;

/// Short notices at the bottom of the window, above the bottom bar. They cover a little of the
/// content, and never push it aside. (N3)
///
/// Use them for what has just happened, such as "3 files are in the trash" with the button "Undo".
/// (Q1) An error stays until somebody closes it, and the others stay for ten seconds, and as long as
/// the pointer or the keyboard is on them. (Q2) There are at most three. Others wait until there is
/// room, but what has no button and is no error goes first.
pub struct Notices<C> {
    all: Vec<Notice<C>>,
    next: u64,
}

struct Notice<C> {
    id: u64,
    kind: Kind,
    words: String,
    action: Option<(C, String)>,
    /// Nothing until it was seen for the first time.
    until: Option<f64>,
}

impl<C> Default for Notices<C> {
    fn default() -> Self {
        Self {
            all: Vec::new(),
            next: 0,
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
        });
        self.next += 1;
        let can_go = |notice: &Notice<C>| notice.kind != Kind::Bad && notice.action.is_none();
        let old = self.all.iter().position(can_go);
        if let Some(old) = old.filter(|at| self.all.len() > MOST && at + 1 < self.all.len()) {
            self.all.remove(old);
        }
    }

    /// Call it last. Returns what was pressed.
    pub fn show(&mut self, ui: &Ui) -> Option<C> {
        if self.all.is_empty() {
            return None;
        }
        let ctx = ui.ctx();
        let now = ctx.input(|i| i.time);
        let window = ctx.content_rect();
        let width = WIDTH.min(window.width() - 32.0);
        let mut chosen = None;
        let mut closed = None;
        // (a question is above them, and so is a menu)
        let area = Area::new(layer().id)
            .order(layer().order)
            .anchor(Align2::CENTER_BOTTOM, vec2(0.0, -bottom::HEIGHT - 12.0))
            .fade_in(false);
        area.show(ctx, |ui| {
            ui.spacing_mut().item_spacing.y = 8.0;
            for notice in self.all.iter_mut().take(MOST) {
                let (is_used, pressed, closes) = one(ui, width, notice);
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
        });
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

pub(super) fn layer() -> LayerId {
    LayerId::new(Order::Middle, Id::unique("kit-notices"))
}

/// Returns whether the pointer or the keyboard is on it, and whether its button or the one to close
/// it was pressed.
fn one<C>(ui: &mut Ui, width: f32, notice: &Notice<C>) -> (bool, bool, bool) {
    const SIDE: f32 = 30.0;
    let back = ui.painter().add(Shape::Noop);
    let (mut pressed, mut closes, mut has_focus) = (false, false, false);
    let frame = Frame::NONE.inner_margin(Margin::symmetric(12, 9));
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
                let action = notice.action.as_ref().map(|(_, name)| Button::new(name));
                let buttons = action.as_ref().map_or(0.0, |it| it.width(ui) + 8.0) + SIDE + 8.0;
                let rest = vec2(ui.available_width() - buttons, SIDE);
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
                if let Some(action) = action {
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
