use super::own_id;
use crate::style::{self, veil};
use crate::tip::Tip;
use egui::{
    CursorIcon, EventFilter, Id, Key, Popup, Rect, Role, Sense, Stroke, StrokeKind, Ui, UiBuilder,
    Vec2, WidgetInfo, vec2,
};

/// How wide the line between two panes is, and where it can be grabbed. (T6)
pub(crate) const LINE: f32 = 10.0;
/// How small a pane can get.
const LEAST: f32 = 120.0;

/// Two views of something, with a line between them that people can move. The arrow keys move it
/// too, and a double click brings it back to the middle. (T6)
#[must_use = "it is only there after `show`"]
pub struct Split<'a> {
    name: &'a str,
    part: &'a mut f32,
    is_below: bool,
}

impl<'a> Split<'a> {
    /// `part` is how much of the room the first one has, from 0 to 1. The app keeps it. `name` is
    /// for screen readers, such as "Size of the preview".
    pub fn new(name: &'a str, part: &'a mut f32) -> Self {
        Self {
            name,
            part,
            is_below: false,
        }
    }

    /// The second one is below the first, and not beside it.
    pub fn below(mut self) -> Self {
        self.is_below = true;
        self
    }

    /// It fills its place.
    pub fn show<A, B>(
        self,
        ui: &mut Ui,
        first: impl FnOnce(&mut Ui) -> A,
        second: impl FnOnce(&mut Ui) -> B,
    ) -> (A, B) {
        let id = own_id(ui, self.name);
        let whole = ui.available_rect_before_wrap();
        ui.allocate_rect(whole, Sense::hover());
        let size = if self.is_below {
            whole.height()
        } else {
            whole.width()
        };
        let room = (size - LINE).max(1.0);
        // (each has half of it if there isn't enough for both)
        let least = LEAST.min(room / 2.0);
        let start = if self.is_below {
            whole.top()
        } else {
            whole.left()
        };
        let limit = |first: f32| first.clamp(least, room - least);
        let part = if self.part.is_finite() {
            *self.part
        } else {
            0.5
        };
        let now = limit(part * room);
        let line = |first: f32| {
            let (from, to) = (start + first, start + first + LINE);
            match self.is_below {
                true => Rect::from_x_y_ranges(whole.x_range(), from..=to),
                false => Rect::from_x_y_ranges(from..=to, whole.y_range()),
            }
        };
        let moved = handle(ui, id, line(now), self.is_below, self.name);
        let now = match moved {
            Some(Moved::By(by)) => limit(now + by),
            Some(Moved::Back) => limit(room / 2.0),
            None => now,
        };
        if moved.is_some() {
            *self.part = now / room;
        }
        let between = line(now);
        let (mut one, mut two) = (whole, whole);
        if self.is_below {
            (one.max.y, two.min.y) = (between.top(), between.bottom());
        } else {
            (one.max.x, two.min.x) = (between.left(), between.right());
        }
        let mut inside = |rect: Rect, n: usize| {
            let mut ui = ui.new_child(UiBuilder::new().max_rect(rect).id_salt((id, n)));
            ui.set_clip_rect(ui.clip_rect().intersect(rect));
            ui
        };
        let first = first(&mut inside(one, 0));
        (first, second(&mut inside(two, 1)))
    }
}

/// How somebody moved the line between two panes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Moved {
    /// To the right or down.
    By(f32),
    /// To where it was at first.
    Back,
}

/// The line between two panes. `is_below` is for one that lies, between something and what is below
/// it.
pub(crate) fn handle(ui: &Ui, id: Id, rect: Rect, is_below: bool, name: &str) -> Option<Moved> {
    let item = ui.interact(rect, id, Sense::click_and_drag());
    item.widget_info(|| WidgetInfo::labeled(Role::Splitter, true, name));
    let along = |by: Vec2| if is_below { by.y } else { by.x };
    let mut moved = None;
    if item.has_focus() {
        let arrows = EventFilter {
            horizontal_arrows: !is_below,
            vertical_arrows: is_below,
            ..Default::default()
        };
        ui.memory_mut(|m| m.set_focus_lock_filter(id, arrows));
        let keys = match is_below {
            true => [Key::ArrowUp, Key::ArrowDown],
            false => [Key::ArrowLeft, Key::ArrowRight],
        };
        let [less, more] = keys.map(|key| ui.input(|i| i.num_presses(key)) as f32);
        if less != more {
            moved = Some(Moved::By((more - less) * 16.0));
        }
    }
    // (where in the line it was grabbed, so that it stays under the pointer)
    let grabbed = id.with("grabbed");
    if let Some(now) = item.interact_pointer_pos().filter(|_| item.dragged()) {
        // (it was pressed a little before egui knew that it is pulled)
        let pressed = ui.input(|i| i.pointer.press_origin()).unwrap_or(now);
        let (now, from) = (now - rect.min, pressed - rect.min);
        let at = ui.data_mut(|d| *d.get_temp_mut_or_insert_with(grabbed, || from));
        moved = Some(Moved::By(along(now - at)));
    } else {
        ui.data_mut(|d| d.remove::<Vec2>(grabbed));
    }
    if item.double_clicked() {
        moved = Some(Moved::Back);
    }
    let (painter, visuals) = (ui.painter(), ui.visuals());
    let is_used = item.hovered() || item.dragged();
    let middle = rect.center();
    let line = Stroke::new(1.0, veil(visuals, if is_used { 0.4 } else { 0.16 }));
    let grip = if is_below {
        painter.hline(rect.x_range(), middle.y, line);
        vec2(36.0, 4.0)
    } else {
        painter.vline(middle.x, rect.y_range(), line);
        vec2(4.0, 36.0)
    };
    // (what can be grabbed can be seen: S5)
    let grip = Rect::from_center_size(middle, grip);
    let round = style::round(ui.ctx(), 2.0);
    let color = style::mark(visuals, if is_used { 0.75 } else { 0.5 });
    painter.rect_filled(grip, round, color);
    if style::has_ring(&item) {
        let ring = style::ring(visuals);
        let round = style::round(ui.ctx(), 5.0);
        painter.rect_stroke(grip.expand(4.0), round, ring, StrokeKind::Inside);
    }
    let cursor = match is_below {
        true => CursorIcon::ResizeRow,
        false => CursorIcon::ResizeColumn,
    };
    let item = item.on_hover_and_drag_cursor(cursor);
    if !item.dragged() && !Popup::is_any_open(ui.ctx()) && item.has_focus() {
        item.tip(format!("{name}. The arrow keys change it"));
    }
    moved
}
