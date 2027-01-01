//! The bottom bar: a filter for the list above it, what there is to know about that, and the buttons
//! that jump to its top and its bottom. (B1, B2, L4, K4)

use crate::frame::{self, Side};
use crate::header::{BUTTON, button};
use crate::icon;
use crate::look::look;
use crate::menu::Command;
use crate::style::{self, accent, dim, mark, raised};
use crate::tip::Tip;
use egui::text::{LayoutJob, TextWrapping};
use egui::{
    Align2, Context, CornerRadius, CursorIcon, Frame, Id, Key, Panel, Rect, Role, Sense, Stroke,
    StrokeKind, TextEdit, TextStyle, Ui, WidgetInfo, pos2, vec2,
};

/// (B1)
pub const HEIGHT: f32 = 38.0;
const FIELD: f32 = 28.0;
const MARGIN: f32 = 8.0;
const GAP: f32 = 4.0;

pub struct Bottom<'a, C> {
    info: &'a str,
    filter: Option<&'a mut String>,
    jumps: Vec<Command<C>>,
}

fn field_id() -> Id {
    Id::unique("kit-filter")
}

/// Put the keyboard into the filter. The main menu needs a command for that, with Ctrl+F. (B3, L4)
pub fn focus_filter(ctx: &Context) {
    ctx.memory_mut(|memory| memory.request_focus(field_id()));
}

/// The filter gets narrower in a narrow window, and not because of what is beside it. (B4, N4)
fn filter_width(bar: f32) -> f32 {
    (bar - 360.0).clamp(120.0, 220.0)
}

impl<'a, C: Clone> Bottom<'a, C> {
    /// `info` is such as "17 items", or "3 of 17" while a filter is on.
    pub fn new(info: &'a str) -> Self {
        Self {
            info,
            filter: None,
            jumps: Vec::new(),
        }
    }

    /// What people type to shorten the list.
    pub fn filter(mut self, text: &'a mut String) -> Self {
        self.filter = Some(text);
        self
    }

    /// The commands that jump to the top and to the bottom, with [`icon::TO_TOP`] and
    /// [`icon::TO_BOTTOM`].
    pub fn jumps(mut self, to: [Command<C>; 2]) -> Self {
        self.jumps = to.into();
        self
    }

    /// Call it before the content of the window. Returns what was clicked.
    pub fn show(self, ui: &mut Ui) -> Option<C> {
        let panel = Panel::bottom("kit-bottom")
            .exact_size(HEIGHT)
            .show_separator_line(false)
            .frame(Frame::NONE);
        panel.show(ui, |ui| self.bar(ui)).inner
    }

    fn bar(self, ui: &mut Ui) -> Option<C> {
        let bar = ui.max_rect();
        let visuals = ui.visuals().clone();
        let corner = frame::corner(ui.ctx()).min(HEIGHT / 2.0) as u8;
        let round = CornerRadius {
            sw: corner,
            se: corner,
            ..Default::default()
        };
        let painter = ui.painter();
        painter.add(raised(painter, &visuals, bar, round, 0.05));
        let line = Stroke::new(1.0, style::veil(&visuals, 0.14));
        painter.hline(bar.x_range(), bar.top() + 0.5, line);

        // Everything is at the other end in a mirrored window. (H18)
        let is_mirrored = look(ui.ctx()).side == Side::Left;
        let place = |from: f32, width: f32| {
            let left = match is_mirrored {
                false => bar.left() + from,
                true => bar.right() - from - width,
            };
            Rect::from_min_size(pos2(left, bar.top()), vec2(width, bar.height()))
        };
        let width = self.jumps.len() as f32 * (BUTTON + GAP);
        let end = place(bar.width() - MARGIN - width + GAP, width - GAP);
        // The Tab key goes from left to right, also in a mirrored window. (K5)
        let mut chosen = None;
        if is_mirrored {
            chosen = jumps(ui, end, &self.jumps);
        }
        let mut from = MARGIN;
        if let Some(text) = self.filter {
            let width = filter_width(bar.width());
            field(ui, place(from, width), text);
            from += width + 12.0;
        }
        let room = place(from, (bar.width() - from - width - MARGIN).max(0.0));
        info(ui, room, self.info, is_mirrored);
        if !is_mirrored {
            chosen = jumps(ui, end, &self.jumps);
        }
        chosen
    }
}

/// Where something in the bar reacts: in its full height, so that it is easy to hit, but not where
/// the edge resizes the window. If the window fills the screen, down to its very edge. (H12)
fn hit(ctx: &Context, mut place: Rect) -> Rect {
    if !frame::fills_screen(ctx) {
        place.max.y -= frame::EDGE;
    }
    place
}

/// From left to right in every window, as arrows are never mirrored. (H19)
fn jumps<C: Clone>(ui: &Ui, place: Rect, commands: &[Command<C>]) -> Option<C> {
    let mut chosen = None;
    for (n, command) in commands.iter().enumerate() {
        let corner = place.min + vec2(n as f32 * (BUTTON + GAP), 0.0);
        let place = Rect::from_min_size(corner, vec2(BUTTON, place.height()));
        let shape = Rect::from_center_size(place.center(), vec2(BUTTON, FIELD));
        let (can_run, id) = (command.can_run(), ("bottom", n));
        let hit = hit(ui.ctx(), place);
        let item = button(ui, hit, shape, id, command.icon, "", can_run);
        item.widget_info(|| WidgetInfo::labeled(Role::Button, can_run, &command.name));
        if item.clicked() && can_run {
            chosen = Some(command.id.clone());
        }
        item.tip(command.about(ui.ctx()));
    }
    chosen
}

fn info(ui: &Ui, place: Rect, text: &str, is_mirrored: bool) {
    let (font, color) = (TextStyle::Button.resolve(ui.style()), dim(ui.visuals()));
    let mut job = LayoutJob::simple_singleline(text.into(), font, color);
    job.wrap = TextWrapping::truncate_at_width(place.width());
    let shown = ui.painter().layout_job(job);
    let (align, at) = match is_mirrored {
        false => (Align2::LEFT_CENTER, place.left_center()),
        true => (Align2::RIGHT_CENTER, place.right_center()),
    };
    let (at, is_cut) = (align.anchor_size(at, shown.size()), shown.elided);
    ui.painter().galley(at.min, shown, color);
    let label = ui.interact(at, Id::unique("kit-info"), Sense::hover());
    label.widget_info(|| WidgetInfo::labeled(Role::Label, true, text));
    if is_cut {
        label.tip(text);
    }
}

fn field(ui: &mut Ui, place: Rect, text: &mut String) {
    let visuals = ui.visuals().clone();
    let rect = Rect::from_center_size(place.center(), vec2(place.width(), FIELD));
    let (has_focus, is_on) = (
        ui.memory(|memory| memory.has_focus(field_id())),
        !text.is_empty(),
    );
    let radius = style::round(ui.ctx(), 8.0);
    // (all around the text, which is smaller than what people aim at)
    let around = hit(ui.ctx(), place);
    let around = ui.interact(around, Id::unique("kit-filter-around"), Sense::CLICK);
    let around = around.on_hover_cursor(CursorIcon::Text);
    let painter = ui.painter();
    let back = visuals.extreme_bg_color.gamma_multiply(0.5);
    painter.rect_filled(rect, radius, back);
    let line = match has_focus {
        true => style::ring(&visuals),
        // (an edge that can be seen: C3)
        false => Stroke::new(1.0, mark(&visuals, 0.48)),
    };
    painter.rect_stroke(rect, radius, line, StrokeKind::Inside);
    let slot = |x: f32| Rect::from_min_size(pos2(x, rect.top()), vec2(FIELD, FIELD));
    let color = match is_on {
        true => accent(&visuals),
        false => dim(&visuals),
    };
    icon::FILTER.paint(painter, slot(rect.left()), 16.0, color);
    let mut inner = rect;
    inner.min.x += FIELD;
    inner.max.x -= if is_on { FIELD } else { 6.0 };
    let edit = TextEdit::singleline(text)
        .id(field_id())
        .frame(Frame::NONE)
        .align(Align2::LEFT_CENTER)
        .margin(egui::Margin::ZERO)
        .min_size(inner.size())
        .hint_text(egui::RichText::new("Filter").color(dim(&visuals)));
    // (otherwise it gets higher than the bar has room for)
    ui.spacing_mut().interact_size.y = FIELD;
    let edit = ui.put(inner, edit);
    edit.widget_info(|| WidgetInfo::labeled(Role::TextInput, true, "Filter"));
    let is_escape = ui.input(|i| i.key_pressed(Key::Escape));
    let mut clears = edit.lost_focus() && is_escape;
    let mut types = around.clicked();
    if is_on {
        let button = slot(rect.right() - FIELD);
        let mut area = hit(ui.ctx(), place);
        area.min.x = button.left();
        let clear = ui.interact(area, Id::unique("kit-filter-clear"), Sense::click());
        clear.widget_info(|| WidgetInfo::labeled(Role::Button, true, "Clear the filter"));
        let (painter, shape) = (ui.painter(), button.shrink(4.0));
        let radius = style::round(ui.ctx(), 5.0);
        if clear.hovered() {
            painter.add(raised(painter, &visuals, shape, radius, 0.16));
        }
        if clear.has_focus() {
            painter.rect_stroke(shape, radius, style::ring(&visuals), StrokeKind::Inside);
        }
        icon::CLOSE.paint(painter, button, 13.0, visuals.text_color());
        // (the button is gone after that, so the keyboard goes back to the text)
        types |= clear.clicked();
        clears |= clear.clicked() || clear.lost_focus() && is_escape;
        clear.tip("Clear the filter (Escape)");
    }
    if clears {
        text.clear();
    }
    if types {
        focus_filter(ui.ctx());
    }
}

#[cfg(test)]
mod tests {
    use super::{frame as window, *};
    use crate::look::{Look, set_look};
    use egui::{Event, Modifiers, PointerButton, Pos2, RawInput};

    fn frame(ctx: &Context, text: &mut String, events: Vec<Event>) -> Option<&'static str> {
        let raw = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(800.0, 400.0))),
            events,
            ..Default::default()
        };
        let mut chosen = None;
        let mut output = ctx.run_ui(raw, |ui| {
            let jumps = [
                Command::new("top", "To the top").icon(icon::TO_TOP),
                Command::new("bottom", "To the bottom").icon(icon::TO_BOTTOM),
            ];
            let bar = Bottom::new("3 items").filter(text).jumps(jumps);
            chosen = chosen.take().or(bar.show(ui));
            window::edges(ui);
        });
        output.textures_delta.clear();
        chosen
    }

    fn click(ctx: &Context, text: &mut String, at: Pos2) -> Option<&'static str> {
        let press = |pressed| Event::PointerButton {
            pos: at,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        frame(ctx, text, vec![Event::PointerMoved(at)]);
        frame(ctx, text, vec![press(true)]);
        frame(ctx, text, vec![press(false)])
    }

    #[test]
    fn the_filter_takes_text_and_gives_it_back() {
        let ctx = Context::default();
        crate::style::install(&ctx);
        let mut text = String::new();
        frame(&ctx, &mut text, vec![]);
        focus_filter(&ctx);
        frame(&ctx, &mut text, vec![]);
        frame(&ctx, &mut text, vec![Event::Text("tax".into())]);
        assert_eq!(text, "tax");
        // the button at its end
        let end = MARGIN + filter_width(800.0) - FIELD / 2.0;
        click(&ctx, &mut text, pos2(end, 400.0 - HEIGHT / 2.0));
        assert_eq!(text, "");
        // the keyboard is in the text again
        frame(&ctx, &mut text, vec![]);
        frame(&ctx, &mut text, vec![Event::Text("a".into())]);
        let escape = Event::Key {
            key: Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        frame(&ctx, &mut text, vec![escape.clone()]);
        assert_eq!(text, "");
        // also from the button, which says so
        text = "b".into();
        frame(&ctx, &mut text, vec![]);
        ctx.memory_mut(|memory| memory.request_focus(Id::unique("kit-filter-clear")));
        frame(&ctx, &mut text, vec![]);
        frame(&ctx, &mut text, vec![escape]);
        assert_eq!(text, "");
    }

    #[test]
    fn everything_reacts_in_the_height_of_the_bar() {
        let ctx = Context::default();
        crate::style::install(&ctx);
        let mut text = String::new();
        frame(&ctx, &mut text, vec![]);
        let top = 400.0 - HEIGHT + 1.0;
        let x = 800.0 - MARGIN - BUTTON / 2.0;
        assert_eq!(click(&ctx, &mut text, pos2(x, top)), Some("bottom"));
        click(&ctx, &mut text, pos2(MARGIN + 60.0, top));
        frame(&ctx, &mut text, vec![Event::Text("tax".into())]);
        assert_eq!(text, "tax");
        // the edge of the window is free
        let edge = 400.0 - window::EDGE / 2.0;
        assert_eq!(click(&ctx, &mut text, pos2(x, edge)), None);
    }

    #[test]
    fn the_jumps_are_at_the_end_also_in_a_mirrored_window() {
        let ctx = Context::default();
        crate::style::install(&ctx);
        let mut text = String::new();
        let y = 400.0 - HEIGHT / 2.0;
        let last = MARGIN + BUTTON / 2.0;
        frame(&ctx, &mut text, vec![]);
        let chosen = click(&ctx, &mut text, pos2(800.0 - last, y));
        assert_eq!(chosen, Some("bottom"));
        set_look(
            &ctx,
            Look {
                side: Side::Left,
                ..Look::default()
            },
        );
        frame(&ctx, &mut text, vec![]);
        // (what reads from left to right is never mirrored)
        assert_eq!(click(&ctx, &mut text, pos2(last, y)), Some("top"));
        let second = last + BUTTON + GAP;
        assert_eq!(click(&ctx, &mut text, pos2(second, y)), Some("bottom"));
    }
}
