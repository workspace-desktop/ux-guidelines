use super::{Button, Kept, keep, kept};
use crate::frame::{self, Side};
use crate::icon;
use crate::look::look;
use crate::style;
use crate::tip::Tip;
use egui::{
    Align, Align2, Area, AsIdSalt, Context, CursorIcon, FontId, Frame, Id, Key, LayerId, Layout,
    Margin, Modifiers, Order, Popup, Pos2, Rect, Role, Sense, Shape, Ui, Vec2, WidgetInfo, pos2,
    vec2,
};

/// A question or a small form in front of the window. It never locks what is behind it: people can
/// move it away by its heading, and go on scrolling, reading and copying there. (Q7)
///
/// In a form, the keyboard is in the first [`super::Field`] at first, and Enter there answers it.
/// Cancel, Escape and the button in its heading close it, and the keyboard goes back to where it
/// was. (K7)
///
/// Call `show` in each frame, also while it is closed.
#[must_use = "it is only there after `show`"]
pub struct Dialog<'a, C> {
    id: Id,
    title: &'a str,
    actions: Vec<(C, Button)>,
}

/// The first field takes the keyboard. Each field asks for that while it is shown.
pub(super) fn takes_keyboard(ui: &Ui) -> bool {
    ui.data_mut(|d| d.remove_temp::<()>(Id::unique("kit-first-field")))
        .is_some()
}

/// Between two buttons.
const GAP: f32 = 8.0;

/// What a dialog remembers while it is open.
#[derive(Clone, Copy)]
struct Open {
    middle: Pos2,
    /// What had the keyboard before.
    before: Option<Id>,
    /// What has it now.
    focused: Option<Id>,
    /// The same, but only if that is in here.
    own: Option<Id>,
    /// Where it was taken, seen from its middle.
    grab: Option<Vec2>,
    /// Enter or the space bar is still down from before. That is no answer.
    is_held: bool,
}

/// The dialog that people used last, which Escape closes.
fn front() -> Id {
    Id::unique("kit-front-dialog")
}

/// Where the dialog in front is, if there is one.
pub(super) fn place_of_front(ctx: &Context) -> Option<Rect> {
    kept(ctx, front().with("place"))
}

impl<'a, C> Dialog<'a, C> {
    /// `id` tells it apart from other dialogs, such as "delete". `title` says what it is about, such
    /// as "Delete 3 files?", and can change while it is open.
    pub fn new(id: impl AsIdSalt, title: &'a str) -> Self {
        Self {
            id: Id::unique("kit-dialog").with(id),
            title,
            actions: Vec::new(),
        }
    }

    /// A button that says what it does. (Q3) Cancel is always before it. Enter presses the last one,
    /// but only if none of them [can't be undone](Button::danger). Nothing is chosen in advance
    /// then. (Q4)
    pub fn action(mut self, id: C, button: Button) -> Self {
        self.actions.push((id, button));
        self
    }

    /// `add` is what is between the title and the buttons. Returns what was pressed, which also
    /// closes it.
    pub fn show(self, ctx: &Context, is_open: &mut bool, add: impl FnOnce(&mut Ui)) -> Option<C> {
        let (id, layer) = (self.id, LayerId::new(Order::Middle, self.id));
        let focused = ctx.memory(|memory| memory.focused());
        let known = kept::<Open>(ctx, id);
        let is_here = |id: Id| ctx.read_response(id).is_some_and(|it| it.layer_id == layer);
        let close = |was: &Open| {
            ctx.data_mut(|d| {
                d.remove::<Kept<Open>>(id);
                d.remove::<Kept<Id>>(front());
                d.remove::<Kept<Rect>>(front().with("place"));
            });
            // (unless the keyboard is already somewhere else)
            let focused = ctx.memory(|memory| memory.focused());
            if let Some(before) = was.before
                && focused.is_none_or(|now| was.own == Some(now) || is_here(now))
            {
                ctx.memory_mut(|memory| memory.request_focus(before));
            }
            // (it is still in this frame)
            ctx.request_repaint();
        };
        if !*is_open {
            // (the app can close it too)
            if let Some(was) = known {
                close(&was);
            }
            return None;
        }
        let can_harm = self.actions.iter().any(|(_, button)| button.is_danger());
        let is_new = known.is_none();
        let window = ctx.content_rect();
        let mut now = known.unwrap_or(Open {
            middle: window.center() - vec2(0.0, window.height() * 0.08),
            before: focused,
            own: None,
            focused: None,
            grab: None,
            is_held: true,
        });
        let was_held = now.is_held;
        now.is_held &= ctx.input(|i| i.key_down(Key::Enter) || i.key_down(Key::Space));
        // The keyboard is in the heading until nothing is held, where Enter does nothing.
        let starts = !can_harm && was_held && !now.is_held && (is_new || focused == now.focused);
        let waits = is_new && !starts;

        let is_used = focused.is_some_and(is_here)
            || ctx.input(|i| i.pointer.any_pressed() && i.pointer.latest_pos().is_some())
                && ctx
                    .input(|i| i.pointer.latest_pos())
                    .and_then(|at| ctx.layer_id_at(at))
                    == Some(layer);
        let is_front = is_new || is_used || kept(ctx, front()).is_none_or(|front: Id| front == id);
        if is_front {
            keep(ctx, front(), id);
            // (a notice that came later doesn't cover it)
            let top = ctx.memory(|memory| memory.areas().top_layer_id(Order::Middle));
            if top.is_some_and(|top| super::notice::is_notice(ctx, top)) {
                ctx.move_to_top(layer);
            }
        }

        let (mut chosen, mut closes) = (None, false);
        let width = (window.width() - 32.0).min(400.0);
        let area = Area::new(id)
            .order(Order::Middle)
            .movable(false)
            .pivot(Align2::CENTER_CENTER)
            .current_pos(now.middle)
            .constrain_to(window)
            .role(Role::Dialog)
            .accessible_name(self.title)
            .fade_in(false);
        let mut is_pulled = false;
        let shown = area.show(ctx, |ui| {
            let back = ui.painter().add(Shape::Noop);
            let frame = Frame::NONE.inner_margin(Margin::same(18));
            let inside = frame.show(ui, |ui| {
                ui.set_width(width - 36.0);
                let high = ui.spacing().interact_size.y;
                // (without a question, there is nothing to cancel)
                let name = if self.actions.is_empty() {
                    "Close"
                } else {
                    "Cancel"
                };
                let mut buttons = vec![(None, Button::new(name))];
                let actions = self.actions.into_iter();
                buttons.extend(actions.map(|(action, button)| (Some(action), button)));
                let last = buttons.len() - 1;
                let all = buttons.iter().map(|(_, button)| button.width(ui) + GAP);
                let all = all.sum::<f32>() - GAP;
                // (in one row, or below each other if they are too wide)
                let count = match all <= ui.available_width() {
                    true => 1,
                    false => buttons.len(),
                };
                let (closed, pulled) = title(ui, self.title, waits);
                closes |= closed;
                is_pulled = pulled;
                ui.add_space(10.0);
                let below = count as f32 * (high + GAP) + 110.0;
                let most = (window.height() - below).max(60.0);
                let area = egui::ScrollArea::vertical().max_height(most);
                area.show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    if starts {
                        ui.data_mut(|d| d.insert_temp(Id::unique("kit-first-field"), ()));
                    }
                    add(ui);
                });
                // (nobody took it)
                let has_field = starts && !takes_keyboard(ui);
                // With Enter, a field gives the keyboard to nobody. That answers the form.
                let left = now.focused.filter(|had| {
                    let is_enter = ui.input(|i| i.key_pressed(Key::Enter));
                    is_enter && is_here(*had) && ui.memory(|m| m.focused()).is_none()
                });
                ui.add_space(18.0);
                let row = vec2(ui.available_width(), high);
                let mut buttons = buttons.into_iter().enumerate().peekable();
                for n in 0..count {
                    if n > 0 {
                        ui.add_space(GAP);
                    }
                    // (from the left, so that the Tab key goes that way too)
                    ui.allocate_ui_with_layout(row, Layout::left_to_right(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 0.0;
                        let wide = match (count, buttons.peek()) {
                            (2.., Some((_, (_, button)))) => button.width(ui),
                            _ => all,
                        };
                        ui.add_space((row.x - wide).max(0.0));
                        let in_row = if count == 1 { last + 1 } else { 1 };
                        for (n, (action, button)) in buttons.by_ref().take(in_row) {
                            if count == 1 && n > 0 {
                                ui.add_space(GAP);
                            }
                            let can_run = button.can_run();
                            let item = button.add(ui);
                            let is_answer = !can_harm && n == last && n > 0;
                            if starts && is_answer && !has_field {
                                item.request_focus();
                            }
                            if (item.clicked() || is_answer && left.is_some()) && can_run {
                                closes |= action.is_none();
                                chosen = action;
                            }
                        }
                    });
                }
                // (people go on writing until it can be answered)
                if let (Some(had), None) = (left, &chosen) {
                    ui.memory_mut(|m| m.request_focus(had));
                }
            });
            let round = style::round(ui.ctx(), 14.0);
            let shapes = style::float(ui.painter(), ui.visuals(), inside.response.rect, round);
            ui.painter().set(back, shapes);
        });
        // Escape is for the dialog with the keyboard, or else for the one in front. What is in it
        // can have used it already, as an open list does. (egui takes the focus away with Escape, so
        // what counts is what had it before.)
        let is_ours = match now.focused.and_then(|had| ctx.read_response(had)) {
            Some(had) => had.layer_id == layer,
            None => is_front,
        };
        if is_ours && !Popup::is_any_open(ctx) {
            closes |= ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
        }
        if closes || chosen.is_some() {
            *is_open = false;
            close(&now);
            return chosen;
        }
        // (where it really is: it can't leave the window)
        let middle = shown.response.rect.center();
        if is_front {
            keep(ctx, front().with("place"), shown.response.rect);
        }
        // It stays under the pointer where it was taken. At the edge of the window it waits until
        // the pointer is back there.
        let (from, to) = ctx.input(|i| (i.pointer.press_origin(), i.pointer.latest_pos()));
        now.grab = (now.grab.or(from.map(|from| from - middle))).filter(|_| is_pulled);
        now.middle = match (now.grab, to) {
            (Some(grab), Some(to)) => to - grab,
            _ => middle,
        };
        if now.middle != middle {
            ctx.request_repaint();
        }
        now.focused = ctx.memory(|memory| memory.focused());
        now.own = now.focused.filter(|focused| is_here(*focused));
        keep(ctx, id, now);
        None
    }
}

/// The heading. Returns whether its button was pressed, and whether somebody pulls it.
fn title(ui: &mut Ui, title: &str, takes_focus: bool) -> (bool, bool) {
    const BUTTON: f32 = 30.0;
    let (_, rect) = ui.allocate_space(vec2(ui.available_width(), BUTTON));
    let is_mirrored = look(ui.ctx()).side == Side::Left;
    let (x, start) = match is_mirrored {
        true => (rect.left() - 6.0, rect.left() + BUTTON + 4.0),
        false => (rect.right() - BUTTON + 6.0, rect.left()),
    };
    // (up to the edge of the dialog)
    let grab = rect.expand2(vec2(18.0, 0.0)).with_min_y(rect.top() - 18.0);
    let id = ui.scope_id().with("heading");
    // The keyboard can be here at first, where Enter does nothing. (Q4) Later, the Tab key doesn't
    // stop here.
    let mut sense = Sense::DRAG;
    if takes_focus || ui.memory(|memory| memory.has_focus(id)) {
        sense |= Sense::FOCUSABLE;
    }
    let item = ui.interact(grab, id, sense);
    item.widget_info(|| WidgetInfo::labeled(Role::Heading, true, title));
    if takes_focus {
        item.request_focus();
    }
    let item = item.on_hover_and_drag_cursor(CursorIcon::Grab);
    let font = FontId::proportional(17.0);
    let color = ui.visuals().text_color();
    let mut job = egui::text::LayoutJob::simple_singleline(title.into(), font, color);
    job.wrap = egui::text::TextWrapping::truncate_at_width(rect.width() - BUTTON - 4.0);
    let words = ui.painter().layout_job(job);
    let at = Align2::LEFT_CENTER.anchor_size(pos2(start, rect.center().y), words.size());
    ui.painter().galley(at.min, words, color);
    let close = Rect::from_min_size(pos2(x, rect.top()), vec2(BUTTON, BUTTON));
    let close_id = ui.scope_id().with("close");
    let closes = ui.interact(close, close_id, Sense::click());
    closes.widget_info(|| WidgetInfo::labeled(Role::Button, true, "Close"));
    frame::knob(ui, &closes, close, icon::CLOSE, 13.0);
    (closes.tip("Close").clicked(), item.dragged())
}
