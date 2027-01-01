//! The bottom bar: a filter for the list above it, what there is to know about that, and the buttons
//! that jump to its top and its bottom. (B1, B2, L4, K4)

use crate::frame::{self, Side};
use crate::header::{self, BUTTON, button};
use crate::icon;
use crate::look::look;
use crate::menu::{Command, Item};
use crate::own::{self, Bar, Fixed, FromShown, Own, Row, Size, Slot};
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
/// What the information has, so that nothing beside it moves when people choose a file. (H8)
const INFO: f32 = 130.0;
const PADDING: f32 = 8.0;

pub struct Bottom<'a, C> {
    info: &'a str,
    filter: Option<&'a mut String>,
    jumps: Vec<Command<C>>,
    own: Option<Row<'a, C>>,
    is_filtering: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum Part {
    Filter,
    Info,
    Jump(usize),
    Action(usize),
    Space,
}

impl FromShown for Part {
    fn own(n: usize) -> Self {
        Part::Action(n)
    }

    fn space() -> Self {
        Part::Space
    }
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
            is_filtering: false,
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
        let before = [Fixed::Filter, Fixed::Info].map(Slot::Fixed);
        let before = before.into_iter().chain([Slot::Space]).collect();
        let fixed = |it: &Command<C>| Slot::Fixed(Fixed::Command(it.id.clone()));
        let after = self.jumps.iter().map(fixed).collect();
        self.own = Some(own.row(Bar::Bottom, all, before, after));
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
            self.is_filtering = is_filtering;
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

        if let Some(own) = &mut self.own {
            own.of_bar(ui, bar);
        }
        let is_on = self.own.as_ref().is_some_and(Row::is_on);
        let gap = own::gap(is_on, bar.width());
        let jump = |id: &C| self.jumps.iter().position(|it| it.id == *id);
        let mut slots: Vec<(usize, Part)> = match &self.own {
            Some(own) => own.parts(|it| match it {
                Fixed::Filter => Some(Part::Filter),
                Fixed::Info => Some(Part::Info),
                Fixed::Command(id) => jump(id).map(Part::Jump),
                _ => None,
            }),
            None => {
                let jumps = (0..self.jumps.len()).map(Part::Jump);
                let all = [Part::Filter, Part::Info, Part::Space].into_iter();
                all.chain(jumps).enumerate().collect()
            }
        };
        // (Ctrl+F also works if people removed the filter)
        if self.is_filtering && !slots.iter().any(|it| it.1 == Part::Filter) {
            slots.insert(0, (0, Part::Filter));
        }
        slots.retain(|it| it.1 != Part::Filter || self.filter.is_some());
        let end = (self.own.as_ref()).map_or(0, |own| own.place_in_list(usize::MAX));
        let own = self.own.as_ref().map_or(Vec::new(), Row::commands);
        let widths: Vec<f32> = own.iter().map(|it| own::width(ui, it)).collect();
        let size = |part: &Part| match part {
            Part::Filter => Size::Is(filter_width(bar.width())),
            Part::Info => Size::Is(INFO),
            Part::Jump(_) => Size::Is(BUTTON),
            Part::Action(n) => Size::Is(widths[*n]),
            Part::Space => own::space(is_on),
        };
        // (the edit mode has a dot at both ends, too)
        let start = MARGIN + if is_on { gap } else { 0.0 };
        let room = bar.width() - 2.0 * start;
        let left = |slots: &[(usize, Part)]| {
            let all = slots.iter().map(|(_, part)| size(part).least() + gap);
            room + gap - all.sum::<f32>()
        };
        // The own buttons leave, the last one first, and then the information gets shorter. (B4)
        while left(&slots) < 0.0
            && let Some(last) = slots.iter().rposition(|it| matches!(it.1, Part::Action(_)))
        {
            slots.remove(last);
        }
        let size = |part: &Part| match part {
            Part::Info => Size::Is((INFO + left(&slots)).clamp(0.0, INFO)),
            part => size(part),
        };

        // Everything is at the other end in a mirrored window, but the arrows stay. The Tab key goes
        // from left to right in any case. (H18, H19, K5)
        let is_mirrored = look(ui.ctx()).side == Side::Left;
        let all = slots.iter().map(|it| (it.0, matches!(it.1, Part::Jump(_))));
        let (order, gaps) = own::arrange(&all.collect::<Vec<_>>(), end, is_mirrored);
        let sizes: Vec<Size> = order.iter().map(|n| size(&slots[*n].1)).collect();
        let shares = own::share(&sizes, gap, room, bar.width() / 2.0 - start);
        let used = shares.iter().map(|width| width + gap).sum::<f32>() - gap;
        // (without any space, nothing fills the bar)
        let rest = if is_mirrored {
            (room - used).max(0.0)
        } else {
            0.0
        };
        let (mut x, mut chosen) = (bar.left() + start + rest, None);
        let mut dots = vec![(x - gap / 2.0, gaps[0])];
        for (i, n) in order.iter().enumerate() {
            let (at, part) = slots[*n];
            let width = shares[i];
            let place = Rect::from_min_size(pos2(x, bar.top()), vec2(width, bar.height()));
            let shape = Rect::from_center_size(place.center(), vec2(width, FIELD));
            x += width + gap;
            dots.push((x - gap / 2.0, gaps[i + 1]));
            let (command, name, id) = match part {
                Part::Filter | Part::Info if is_on => {
                    let (icon, name, words) = match part {
                        Part::Filter => (Some(icon::FILTER), "Filter", "Filter"),
                        _ => (None, "Item count", self.info),
                    };
                    own::mark(ui, shape, false);
                    let id = ("bottom part", icon.is_some());
                    let item = button(ui, hit(ui.ctx(), place), shape, id, icon, "", true);
                    item.widget_info(|| WidgetInfo::labeled(Role::Button, true, name));
                    let from = if icon.is_some() { 32.0 } else { 9.0 };
                    let words = crate::parts::short(ui, words, (width - from - 6.0).max(0.0));
                    let y = shape.center().y - words.size().y / 2.0;
                    let corner = pos2(shape.left() + from, y);
                    ui.painter()
                        .galley(corner, words, ui.visuals().text_color());
                    if let Some(own) = &mut self.own {
                        own.change(ui, item, at, name);
                    }
                    continue;
                }
                Part::Filter => {
                    if let Some(text) = self.filter.take() {
                        field(ui, place, text);
                    }
                    continue;
                }
                Part::Info => {
                    // (it may go on into a space behind it)
                    let behind = if is_mirrored {
                        i.checked_sub(1)
                    } else {
                        Some(i + 1)
                    };
                    let behind = behind.filter(|n| {
                        let it = order.get(*n).map(|n| slots[*n].1);
                        it == Some(Part::Space)
                    });
                    let more = behind.map_or(0.0, |n| shares[n]);
                    let mut place = place.shrink2(vec2(PADDING, 0.0));
                    match is_mirrored {
                        true => place.min.x -= more,
                        false => place.max.x += more,
                    }
                    info(ui, place, self.info, is_mirrored);
                    continue;
                }
                Part::Space => {
                    if let Some(own) = &mut self.own {
                        own.space(ui, hit(ui.ctx(), place), shape, at);
                    }
                    continue;
                }
                Part::Jump(n) => (&self.jumps[n], "", ("bottom", n)),
                Part::Action(n) => (&own[n], own[n].label(), ("bottom own", n)),
            };
            let can_run = command.can_run() || is_on;
            match &self.own {
                Some(own) if is_on => own::mark(ui, shape, own.is_held(at)),
                _ => header::on(ui, shape, command),
            }
            let hit = hit(ui.ctx(), place);
            let item = button(ui, hit, shape, id, command.icon, name, can_run);
            item.widget_info(|| WidgetInfo::labeled(Role::Button, can_run, &command.name));
            if let Some(own) = &mut self.own {
                if is_on {
                    header::arrow(ui, shape, command);
                    own.change(ui, item, at, &command.name);
                    continue;
                }
                own.context(ui, &item, at);
            }
            chosen = chosen.or(header::press(ui, &item, shape, command));
            item.tip(header::about(ui, command));
        }
        if let Some(own) = &mut self.own {
            own.dots(ui, bar, gap, &dots);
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
        let second = last + BUTTON + 4.0;
        assert_eq!(click(&ctx, &mut text, pos2(second, y)), Some("bottom"));
    }
}
