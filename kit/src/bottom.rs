//! The bottom bar: a filter for the list above it, what there is to know about that, and the buttons
//! that jump to its top and its bottom. (B1, B2, L4, K4)

use crate::frame::{self, Side};
use crate::header::{BUTTON, button};
use crate::icon;
use crate::look::look;
use crate::menu::{Command, Item};
use crate::own::{self, Bar, Fixed, Own, Row};
use crate::parts::Field;
use crate::style::{self, dim, raised};
use crate::tip::Tip;
use egui::text::{LayoutJob, TextWrapping};
use egui::{
    Align2, Context, CornerRadius, Frame, Id, Panel, Rect, Role, Sense, Stroke, TextStyle, Ui,
    WidgetInfo, pos2, vec2,
};

/// (B1)
pub const HEIGHT: f32 = 44.0;
const FIELD: f32 = 28.0;
const MARGIN: f32 = 8.0;
const GAP: f32 = 4.0;
/// What the information keeps if there are many buttons.
const INFO: f32 = 110.0;

pub struct Bottom<'a, C> {
    info: &'a str,
    filter: Option<&'a mut String>,
    jumps: Vec<Command<C>>,
    own: Option<Row<'a, C>>,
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

impl<'a, C: Clone + PartialEq> Bottom<'a, C> {
    /// `info` is such as "17 items", or "3 of 17" while a filter is on.
    pub fn new(info: &'a str) -> Self {
        Self {
            info,
            filter: None,
            jumps: Vec::new(),
            own: None,
        }
    }

    /// What people type to shorten the list.
    pub fn filter(mut self, text: &'a mut String) -> Self {
        self.filter = Some(text);
        self
    }

    /// Buttons that people choose themselves, and whether the bar is there at all. Call it after
    /// `jumps`. `all` is the main menu. (H20)
    pub fn own(mut self, own: &'a mut Own<C>, all: &[Item<C>]) -> Self {
        let fixed = self.jumps.iter().map(|it| it.id.clone());
        let row = own.row(Bar::Bottom, all, fixed);
        self.jumps.retain(|it| row.has_command(it));
        self.own = Some(row);
        self
    }

    /// The commands that jump to the top and to the bottom, with [`icon::TO_TOP`] and
    /// [`icon::TO_BOTTOM`].
    pub fn jumps(mut self, to: [Command<C>; 2]) -> Self {
        self.jumps = to.into();
        self
    }

    /// Call it before the content of the window. Returns what was clicked.
    pub fn show(mut self, ui: &mut Ui) -> Option<C> {
        if let Some(own) = &mut self.own {
            // Ctrl+F works in any case. (L4)
            let has_text = self.filter.as_ref().is_some_and(|text| !text.is_empty());
            let is_filtering = has_text || ui.memory(|memory| memory.has_focus(field_id()));
            if !own.is_bottom_shown(ui, is_filtering) {
                return None;
            }
            if !is_filtering && !own.has(&Fixed::Filter) {
                self.filter = None;
            }
        }
        let panel = Panel::bottom("kit-bottom")
            .exact_size(HEIGHT)
            .show_separator_line(false)
            .frame(Frame::NONE);
        panel.show(ui, |ui| self.bar(ui)).inner
    }

    fn bar(mut self, ui: &mut Ui) -> Option<C> {
        crate::glass::is_at(ui, "kit-bottom");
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
        if let Some(own) = &mut self.own {
            own.of_bar(ui, bar);
        }
        let is_changing = self.own.as_ref().is_some_and(Row::is_on);
        // The Tab key goes from left to right, also in a mirrored window. (K5)
        let mut chosen = None;
        if is_mirrored {
            chosen = jumps(ui, end, &self.jumps, self.own.as_mut());
        }
        let mut from = MARGIN;
        if let Some(text) = self.filter {
            let width = filter_width(bar.width());
            let place = place(from, width);
            match self.own.as_mut().filter(|_| is_changing) {
                Some(own) => part(ui, place, Some(icon::FILTER), "Filter", own, Fixed::Filter),
                None => field(ui, place, text),
            }
            from += width + 12.0;
        }
        let mut left = (bar.width() - from - width - MARGIN).max(0.0);
        let mut has_info = true;
        if let Some(own) = &mut self.own {
            has_info = own.has(&Fixed::Info);
            let of_info = if has_info { INFO } else { 0.0 };
            let of_own = own.width(ui, (left - of_info).max(0.0));
            left -= of_own + GAP;
            chosen = chosen.or(own.show(ui, place(from + left, of_own)));
        }
        if has_info {
            let place = place(from, left.max(0.0));
            match self.own.as_mut().filter(|_| is_changing) {
                Some(own) => {
                    let width = text_width(ui, self.info).min(place.width());
                    let mut slot = Rect::from_min_size(place.min, vec2(width, place.height()));
                    if is_mirrored {
                        slot = slot.translate(vec2(place.width() - width, 0.0));
                    }
                    part(ui, slot, None, self.info, own, Fixed::Info);
                }
                None => info(ui, place, self.info, is_mirrored),
            }
        }
        if !is_mirrored {
            chosen = chosen.or(jumps(ui, end, &self.jumps, self.own.as_mut()));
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
fn jumps<C: Clone + PartialEq>(
    ui: &Ui,
    place: Rect,
    commands: &[Command<C>],
    mut own: Option<&mut Row<C>>,
) -> Option<C> {
    let mut chosen = None;
    for (n, command) in commands.iter().enumerate() {
        let corner = place.min + vec2(n as f32 * (BUTTON + GAP), 0.0);
        let place = Rect::from_min_size(corner, vec2(BUTTON, place.height()));
        let shape = Rect::from_center_size(place.center(), vec2(BUTTON, FIELD));
        let changes = own.as_mut().filter(|own| own.is_on());
        let (can_run, id) = (command.can_run() || changes.is_some(), ("bottom", n));
        let hit = hit(ui.ctx(), place);
        if changes.is_some() {
            own::mark(ui, shape, false);
        }
        let item = button(ui, hit, shape, id, command.icon, "", can_run);
        item.widget_info(|| WidgetInfo::labeled(Role::Button, can_run, &command.name));
        if let Some(own) = changes {
            own.fixed(item, &command.name, Fixed::Command(command.id.clone()));
            continue;
        }
        if item.clicked() && can_run {
            chosen = Some(command.id.clone());
        }
        item.tip(command.about(ui.ctx()));
    }
    chosen
}

fn text_width(ui: &Ui, text: &str) -> f32 {
    let font = TextStyle::Button.resolve(ui.style());
    let text = (ui.painter()).layout_no_wrap(text.into(), font, egui::Color32::WHITE);
    text.size().x + 18.0
}

/// The filter or the information while people change the bar.
fn part<C: Clone + PartialEq>(
    ui: &Ui,
    place: Rect,
    icon: Option<icon::Icon>,
    name: &str,
    own: &mut Row<C>,
    it: Fixed<C>,
) {
    let shape = Rect::from_center_size(place.center(), vec2(place.width(), FIELD));
    own::mark(ui, shape, false);
    let id = ("bottom part", icon.is_some());
    let painter = ui.painter().with_clip_rect(shape);
    let item = button(ui, hit(ui.ctx(), place), shape, id, icon, "", true);
    let (font, color) = (
        TextStyle::Button.resolve(ui.style()),
        ui.visuals().text_color(),
    );
    let from = shape.left() + if icon.is_some() { 32.0 } else { 9.0 };
    let at = pos2(from, shape.center().y);
    painter.text(at, Align2::LEFT_CENTER, name, font, color);
    let what = match it {
        Fixed::Info => "Item count",
        _ => name,
    };
    item.widget_info(|| WidgetInfo::labeled(Role::Button, true, what));
    own.fixed(item, what, it);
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
    let rect = Rect::from_center_size(place.center(), vec2(place.width(), FIELD));
    let around = hit(ui.ctx(), place);
    let field = Field::search("Filter", text).icon(icon::FILTER);
    field.id(field_id()).at(ui, rect, around);
}

#[cfg(test)]
mod tests {
    use super::{frame as window, *};
    use crate::look::{Look, set_look};
    use egui::{Event, Key, Modifiers, PointerButton, Pos2, RawInput};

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
        ctx.memory_mut(|memory| memory.request_focus(field_id().with("button")));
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
