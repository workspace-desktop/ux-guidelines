use super::Button;
use crate::frame::Side;
use crate::icon;
use crate::look::look;
use crate::style;
use egui::{
    Align, Align2, Area, Context, CursorIcon, FontId, Frame, Id, Key, Layout, Margin, Order, Popup,
    Pos2, Rect, Role, Sense, Shape, Ui, UiBuilder, WidgetInfo, pos2, vec2,
};

/// A question or a small form in front of the window. It never locks what is behind it: people can
/// move it away by its heading, and go on scrolling, reading and copying there. (Q7)
///
/// In a form, the keyboard is in the first [`super::Field`] at first, and Enter there answers it.
/// Cancel, Escape and the button in its heading close it, and the keyboard goes back to where it
/// was. (K7)
#[must_use = "it is only there after `show`"]
pub struct Dialog<'a, C> {
    title: &'a str,
    actions: Vec<(C, Button)>,
    can_harm: bool,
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
}

impl<'a, C> Dialog<'a, C> {
    /// `title` says what it is about, such as "Delete 3 files?".
    pub fn new(title: &'a str) -> Self {
        Self {
            title,
            actions: Vec::new(),
            can_harm: false,
        }
    }

    /// A button that says what it does. (Q3) Cancel is always before it. Enter presses the last one,
    /// but only if no action [can't be undone](Dialog::harm). (Q4)
    pub fn action(mut self, id: C, button: Button) -> Self {
        self.actions.push((id, button));
        self
    }

    /// The same for something that can't be undone. Nothing is chosen in advance then. (Q4)
    pub fn harm(mut self, id: C, name: &str) -> Self {
        self.can_harm = true;
        self.action(id, Button::new(name).danger())
    }

    /// `add` is what is between the title and the buttons. Returns what was pressed, which also
    /// closes it.
    pub fn show(self, ctx: &Context, is_open: &mut bool, add: impl FnOnce(&mut Ui)) -> Option<C> {
        let id = Id::unique(("kit-dialog", self.title));
        if !*is_open {
            ctx.data_mut(|d| d.remove::<Open>(id));
            return None;
        }
        let focused = ctx.memory(|memory| memory.focused());
        let known = ctx.data(|d| d.get_temp::<Open>(id));
        let is_new = known.is_none();
        let window = ctx.content_rect();
        let mut now = known.unwrap_or(Open {
            middle: window.center() - vec2(0.0, window.height() * 0.08),
            before: focused,
            focused: None,
        });
        // Escape is for the dialog, unless a list is open or the keyboard is behind it. (egui takes
        // the focus away with Escape, so what counts is what had it before.)
        let layer = egui::LayerId::new(Order::Middle, id);
        let is_behind = |id: Id| ctx.read_response(id).is_some_and(|it| it.layer_id != layer);
        let mut closes = ctx.input(|i| i.key_pressed(Key::Escape))
            && !Popup::is_any_open(ctx)
            && !now.focused.is_some_and(is_behind);
        let mut chosen = None;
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
        let mut moved = egui::Vec2::ZERO;
        let shown = area.show(ctx, |ui| {
            let back = ui.painter().add(Shape::Noop);
            let frame = Frame::NONE.inner_margin(Margin::same(18));
            let inside = frame.show(ui, |ui| {
                ui.set_width(width - 36.0);
                let (closed, by) = title(ui, self.title, is_new && self.can_harm);
                closes |= closed;
                moved = by;
                ui.add_space(10.0);
                let most = (window.height() - 190.0).max(60.0);
                let area = egui::ScrollArea::vertical().max_height(most);
                area.show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    if is_new && !self.can_harm {
                        ui.data_mut(|d| d.insert_temp(Id::unique("kit-first-field"), ()));
                    }
                    add(ui);
                });
                // (nobody took it)
                let has_field = is_new && !self.can_harm && !takes_keyboard(ui);
                // With Enter, a field gives the keyboard to nobody. That answers the form.
                let left = now.focused.filter(|had| {
                    let is_enter = ui.input(|i| i.key_pressed(Key::Enter));
                    is_enter && !is_behind(*had) && ui.memory(|m| m.focused()).is_none()
                });
                ui.add_space(18.0);
                let count = self.actions.len();
                let row = vec2(ui.available_width(), ui.spacing().interact_size.y);
                // (from the left, so that the Tab key goes that way too)
                let cancel = Button::new("Cancel");
                let widths = self
                    .actions
                    .iter()
                    .map(|(_, button)| button.width(ui) + GAP);
                let all = cancel.width(ui) + widths.sum::<f32>();
                ui.allocate_ui_with_layout(row, Layout::left_to_right(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    ui.add_space((row.x - all).max(0.0));
                    closes |= cancel.show(ui);
                    for (n, (action, button)) in self.actions.into_iter().enumerate() {
                        ui.add_space(GAP);
                        let can_run = button.can_run();
                        let item = button.add(ui);
                        let is_last = !self.can_harm && n + 1 == count;
                        if is_new && is_last && !has_field {
                            item.request_focus();
                        }
                        let is_answer = is_last && left.is_some();
                        if (item.clicked() || is_answer) && can_run {
                            chosen = Some(action);
                        }
                    }
                });
                // (people go on writing until it can be answered)
                if let (Some(had), None) = (left, &chosen) {
                    ui.memory_mut(|m| m.request_focus(had));
                }
            });
            let round = style::round(ui.ctx(), 14.0);
            let shapes = style::float(ui.painter(), ui.visuals(), inside.response.rect, round);
            ui.painter().set(back, shapes);
        });
        if closes || chosen.is_some() {
            *is_open = false;
            // (it is still in this frame)
            ctx.request_repaint();
            ctx.data_mut(|d| d.remove::<Open>(id));
            if let Some(before) = now.before {
                ctx.memory_mut(|memory| memory.request_focus(before));
            }
            return chosen;
        }
        // (where it really is: it can't leave the window)
        now.middle = shown.response.rect.center() + moved;
        now.focused = ctx.memory(|memory| memory.focused());
        ctx.data_mut(|d| d.insert_temp(id, now));
        None
    }
}

/// The heading. Returns whether its button was pressed, and how far somebody pulled it.
fn title(ui: &mut Ui, title: &str, takes_focus: bool) -> (bool, egui::Vec2) {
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
    // In a question about something that can't be undone, the keyboard is here at first, where Enter
    // does nothing. (Q4) Later, the Tab key doesn't stop here.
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
    let closes = ui.scope_builder(UiBuilder::new().max_rect(close), |ui| {
        ui.spacing_mut().interact_size.y = BUTTON;
        Button::only_icon(icon::CLOSE, "Close").quiet().show(ui)
    });
    (closes.inner, item.drag_delta())
}
