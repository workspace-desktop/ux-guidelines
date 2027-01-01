//! A try for H20: people choose which buttons are in the second row and in the bottom bar. While they
//! do, every gap has a plus sign, as in the edit mode of the bars of Workspace.

use crate::header::{self, button_id};
use crate::icon::{self, Icon};
use crate::menu::{self, Command, Item};
use crate::parts::Button;
use crate::style::{self, accent, dim, veil};
use crate::tip::Tip;
use egui::{
    Align, Align2, Color32, Frame, Id, Key, LayerId, Layout, Modifiers, Order, Panel, Popup, Pos2,
    Rect, Role, Sense, Stroke, StrokeKind, TextStyle, Ui, UiBuilder, WidgetInfo, pos2, vec2,
};
use egui_phosphor::regular;

const GAP: f32 = 4.0;
/// How much room a plus sign takes, and how large it is.
const PLUS: f32 = 26.0;
const CIRCLE: f32 = 22.0;
const SHAPE: f32 = 30.0;
/// How far from a bar a button that is pulled still goes into it.
const NEAR: f32 = 60.0;
const NOTE: f32 = 50.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bar {
    /// The second row.
    Top,
    Bottom,
}

/// The buttons that people chose, by what the app calls the commands.
pub struct Own<C> {
    now: [Vec<C>; 2],
    first: [Vec<C>; 2],
    is_on: bool,
    /// The plus signs that can be seen: in which bar, before which button, and where.
    gaps: Vec<(Bar, usize, Pos2)>,
    /// The button that is being pulled, by its bar and its place there.
    held: Option<(Bar, usize)>,
}

/// What can be done with a button that is there already.
#[derive(Clone, Copy)]
enum Act {
    Left,
    Right,
    Other,
    Remove,
    Change,
}

impl<C: Clone + PartialEq> Own<C> {
    /// With the buttons that are there at first.
    pub fn new(top: impl IntoIterator<Item = C>, bottom: impl IntoIterator<Item = C>) -> Self {
        let first = [top.into_iter().collect(), bottom.into_iter().collect()];
        Self {
            now: first.clone(),
            first,
            is_on: false,
            gaps: Vec::new(),
            held: None,
        }
    }

    /// For the command "Change the buttons" of the main menu.
    pub fn change(&mut self) {
        self.is_on = !self.is_on;
        self.held = None;
    }

    pub fn is_on(&self) -> bool {
        self.is_on
    }

    /// What is in the second row and in the bottom bar now, for the settings of the app.
    pub fn buttons(&self) -> [&[C]; 2] {
        [&self.now[0], &self.now[1]]
    }

    /// The buttons of a bar. `all` is the main menu, and `fixed` has a place in the window already.
    pub(crate) fn row<'a>(
        &'a mut self,
        bar: Bar,
        all: &[Item<C>],
        fixed: &[Command<C>],
    ) -> Row<'a, C> {
        let find = |id: &C| find(all, id).cloned();
        let buttons = (self.now[bar as usize].iter().enumerate())
            .filter_map(|(n, id)| Some((n, find(id)?)))
            .collect();
        let is_free = |command: &Command<C>| {
            let is_it = |id: &C| *id == command.id;
            !self.now.iter().flatten().any(is_it) && !fixed.iter().any(|it| is_it(&it.id))
        };
        let free = match self.is_on {
            true => free(all, &is_free),
            false => Vec::new(),
        };
        Row {
            own: self,
            bar,
            buttons,
            free,
        }
    }
}

fn find<'a, C: PartialEq>(all: &'a [Item<C>], id: &C) -> Option<&'a Command<C>> {
    all.iter().find_map(|item| match item {
        Item::Command(command) => (command.id == *id).then_some(command),
        Item::Menu(_, _, items) => find(items, id),
        Item::Line => None,
    })
}

/// Everything that isn't a button yet, in the groups of the main menu.
fn free<C: Clone>(all: &[Item<C>], is_free: &impl Fn(&Command<C>) -> bool) -> Vec<Item<C>> {
    let mut left: Vec<Item<C>> = Vec::new();
    for item in all {
        match item {
            Item::Command(command) if is_free(command) => {
                // (it can be chosen here even if there is nothing for it to do now)
                let mut command = command.clone();
                (command.missing, command.checked) = (None, None);
                command.icon = command.icon.or(Some(Icon(regular::DOT_OUTLINE)));
                left.push(command.into());
            }
            Item::Command(_) => {}
            Item::Menu(icon, name, items) => {
                let items = free(items, is_free);
                if !items.is_empty() {
                    left.push(Item::Menu(*icon, name.clone(), items));
                }
            }
            Item::Line if matches!(left.last(), None | Some(Item::Line)) => {}
            Item::Line => left.push(Item::Line),
        }
    }
    if matches!(left.last(), Some(Item::Line)) {
        left.pop();
    }
    left
}

pub(crate) struct Row<'a, C> {
    own: &'a mut Own<C>,
    bar: Bar,
    buttons: Vec<(usize, Command<C>)>,
    free: Vec<Item<C>>,
}

fn width<C>(ui: &Ui, command: &Command<C>) -> f32 {
    let font = TextStyle::Button.resolve(ui.style());
    let name = (ui.painter()).layout_no_wrap(command.name.clone(), font, Color32::WHITE);
    let icon = command.icon.map_or(0.0, |_| 24.0);
    (name.size().x + icon + 18.0).ceil()
}

impl<C: Clone> Row<'_, C> {
    /// How much room it takes, if it gets at most `most`.
    pub(crate) fn width(&self, ui: &Ui, most: f32) -> f32 {
        let plus = if self.own.is_on { PLUS + GAP } else { 0.0 };
        let count = self.fits(ui, most);
        let widths = self.buttons[..count]
            .iter()
            .map(|(_, it)| width(ui, it) + GAP + plus);
        widths.sum::<f32>() + plus
    }

    /// The last ones leave first. They are in the main menu, too. (H14)
    fn fits(&self, ui: &Ui, most: f32) -> usize {
        let plus = if self.own.is_on { PLUS + GAP } else { 0.0 };
        let mut left = most - plus;
        let fits = |(_, it): &&(usize, Command<C>)| {
            left -= width(ui, it) + GAP + plus;
            left >= 0.0
        };
        self.buttons.iter().take_while(fits).count()
    }

    /// Draw them from the left edge of `place`. Returns what was clicked.
    pub(crate) fn show(&mut self, ui: &mut Ui, place: Rect) -> Option<C> {
        let (bar, is_on) = (self.bar, self.own.is_on);
        self.own.gaps.retain(|gap| gap.0 != bar);
        // (a place ends without the last gap)
        let count = self.fits(ui, place.width() + GAP + 1.0);
        let (mut x, mut chosen) = (place.left(), None);
        let at = |x: &mut f32, width: f32| {
            let rect = Rect::from_min_size(pos2(*x, place.top()), vec2(width, place.height()));
            *x += width + GAP;
            rect
        };
        let target = self.target(ui);
        let mut did = None;
        if is_on {
            self.plus(ui, at(&mut x, PLUS), 0, target);
        }
        let shown = self.buttons[..count].to_vec();
        for (n, command) in shown {
            let rect = at(&mut x, width(ui, &command));
            let shape = Rect::from_center_size(rect.center(), vec2(rect.width(), SHAPE));
            let can_run = command.can_run() || is_on;
            let is_held = self.own.held == Some((bar, n));
            let round = style::round(ui.ctx(), 8.0);
            if is_on {
                let edge = Stroke::new(1.0, veil(ui.visuals(), if is_held { 0.15 } else { 0.3 }));
                let painter = ui.painter();
                painter.rect_filled(shape, round, veil(ui.visuals(), 0.06));
                painter.rect_stroke(shape, round, edge, StrokeKind::Inside);
            } else {
                header::on(ui, shape, &command);
            }
            let id = ("own button", bar as usize, n);
            let item = header::button(ui, rect, shape, id, command.icon, &command.name, can_run);
            item.widget_info(|| WidgetInfo::labeled(Role::Button, can_run, &command.name));
            if is_on {
                let (first, last) = (n == 0, n + 1 == self.own.now[bar as usize].len());
                let acts = acts(bar, first, last);
                did = did.or(menu::button(&item, false, &acts).map(|act| (n, act)));
                // (a quick pull can begin and end in the same frame)
                let (mut is_held, mut target) = (is_held, target);
                if item.is_pointer_button_down_on() || item.drag_started() || item.drag_stopped() {
                    eprintln!(
                        "DRAG {n} {} {} {} {:?} {:?} {}",
                        item.drag_started(),
                        item.dragged(),
                        item.drag_stopped(),
                        self.own.held,
                        target,
                        ui.ctx().cumulative_pass_nr()
                    );
                }
                if item.drag_started() {
                    self.own.held = Some((bar, n));
                    (is_held, target) = (true, self.target(ui));
                }
                if is_held {
                    self.carry(ui, &command, target);
                }
                if is_held && item.drag_stopped() {
                    self.drop(n, target);
                    self.own.held = None;
                }
                self.plus(ui, at(&mut x, PLUS), n + 1, target);
                continue;
            }
            let more = [
                Command::new(Act::Remove, "Remove this button")
                    .icon(icon::CLOSE)
                    .into(),
                Command::new(Act::Change, "Change the buttons")
                    .icon(icon::CHANGE)
                    .into(),
            ];
            did = did.or(menu::context(&item, &more).map(|act| (n, act)));
            if item.clicked() && can_run {
                chosen = Some(command.id.clone());
            }
            item.tip(command.about(ui.ctx()));
        }
        if let Some((n, act)) = did {
            self.act(n, act);
            ui.ctx().request_repaint();
        }
        chosen
    }

    /// A right click on the free part of a bar. Call it before anything else in there.
    pub(crate) fn of_bar(&mut self, ui: &Ui, place: Rect) {
        let id = Id::unique(("kit-own-bar", self.bar as usize));
        let item = ui.interact(place, id, Sense::CLICK);
        let change = Command::new((), "Change the buttons").icon(icon::CHANGE);
        if !self.own.is_on && menu::context(&item, &[change.into()]).is_some() {
            self.own.is_on = true;
        }
    }

    fn act(&mut self, n: usize, act: Act) {
        let (bar, now) = (self.bar as usize, &mut self.own.now);
        match act {
            Act::Left => now[bar].swap(n, n - 1),
            Act::Right => now[bar].swap(n, n + 1),
            Act::Other => {
                let it = now[bar].remove(n);
                now[1 - bar].push(it);
            }
            Act::Remove => drop(now[bar].remove(n)),
            Act::Change => self.own.is_on = true,
        }
    }

    /// The plus sign that a button that is pulled would go to.
    fn target(&self, ui: &Ui) -> Option<(Bar, usize)> {
        self.own.held?;
        let at = ui.input(|i| i.pointer.latest_pos())?;
        let far = |gap: &&(Bar, usize, Pos2)| gap.2.distance(at);
        let is_near = |gap: &&(Bar, usize, Pos2)| (gap.2.y - at.y).abs() < NEAR;
        let gaps = self.own.gaps.iter().filter(is_near);
        gaps.min_by(|a, b| far(a).total_cmp(&far(b)))
            .map(|gap| (gap.0, gap.1))
    }

    /// Away from both bars, it is removed.
    fn drop(&mut self, n: usize, target: Option<(Bar, usize)>) {
        let from = self.bar;
        let it = self.own.now[from as usize].remove(n);
        if let Some((bar, at)) = target {
            let at = if bar == from && at > n { at - 1 } else { at };
            let list = &mut self.own.now[bar as usize];
            list.insert(at.min(list.len()), it);
        }
    }

    /// The button that is being pulled, at the pointer.
    fn carry(&self, ui: &Ui, command: &Command<C>, target: Option<(Bar, usize)>) {
        let Some(at) = ui.input(|i| i.pointer.latest_pos()) else {
            return;
        };
        let visuals = ui.visuals();
        let layer = LayerId::new(Order::Tooltip, Id::unique("kit-own-held"));
        let painter = ui.ctx().layer_painter(layer);
        let (icon, name) = match target {
            Some(_) => (command.icon, command.name.as_str()),
            None => (Some(icon::CLOSE), "Remove"),
        };
        let font = TextStyle::Button.resolve(ui.style());
        let words = painter.layout_no_wrap(name.to_owned(), font, visuals.text_color());
        let size = vec2(words.size().x + 44.0, SHAPE);
        let rect = Rect::from_center_size(at, size);
        let round = style::round(ui.ctx(), 8.0);
        painter.add(style::sheet(&painter, visuals, rect, round));
        if let Some(icon) = icon {
            let slot = Rect::from_min_size(rect.min + vec2(8.0, 0.0), vec2(18.0, SHAPE));
            icon.paint(&painter, slot, 18.0, visuals.text_color());
        }
        let corner = pos2(rect.left() + 32.0, at.y - words.size().y / 2.0);
        painter.galley(corner, words, visuals.text_color());
        ui.ctx().request_repaint();
    }

    fn plus(&mut self, ui: &mut Ui, place: Rect, n: usize, target: Option<(Bar, usize)>) {
        let (bar, visuals) = (self.bar, ui.visuals().clone());
        self.own.gaps.push((bar, n, place.center()));
        let item = ui.interact(
            place,
            button_id(("own plus", bar as usize, n)),
            Sense::click(),
        );
        item.widget_info(|| WidgetInfo::labeled(Role::Button, true, "Add a button here"));
        let is_open = Popup::is_id_open(ui.ctx(), Popup::default_response_id(&item));
        let is_active = is_open || target == Some((bar, n));
        let color = accent(&visuals);
        let part = if item.hovered() { 0.75 } else { 0.45 };
        let (back, sign) = match is_active {
            true => (color, visuals.window_fill),
            false => (color.gamma_multiply(part), visuals.text_color()),
        };
        let size = if is_active { CIRCLE + 4.0 } else { CIRCLE };
        let painter = ui.painter();
        painter.circle_filled(place.center(), size / 2.0, back);
        icon::ADD.paint(painter, place, 13.0, sign);
        if style::has_ring(&item) {
            let ring = Stroke::new(2.0, visuals.text_color());
            painter.circle_stroke(place.center(), CIRCLE / 2.0 + 2.0, ring);
        }
        let to_left = place.center().x > ui.ctx().content_rect().center().x;
        if let Some(new) = menu::button(&item, to_left, &self.free) {
            self.own.now[bar as usize].insert(n, new);
            ui.ctx().request_repaint();
        }
        if !is_open {
            item.tip("Add a button here");
        }
    }

    /// What people can do now, and the way out. It is a row below the bars of the top.
    pub(crate) fn note(&mut self, ui: &mut Ui) {
        if !self.own.is_on {
            return;
        }
        let panel = Panel::top("kit-own")
            .exact_size(NOTE)
            .show_separator_line(false)
            .frame(Frame::NONE);
        panel.show(ui, |ui| {
            crate::glass::is_at(ui, "kit-own");
            let (row, visuals) = (ui.max_rect(), ui.visuals().clone());
            let color = accent(&visuals);
            ui.painter()
                .rect_filled(row, 0.0, color.gamma_multiply(0.14));
            let line = Stroke::new(1.0, veil(&visuals, 0.14));
            ui.painter().hline(row.x_range(), row.bottom() - 0.5, line);
            let inner = row.shrink2(vec2(12.0, 8.0));
            let layout = Layout::right_to_left(Align::Center);
            let mut end = ui.new_child(UiBuilder::new().max_rect(inner).layout(layout));
            if Button::new("Done").important().show(&mut end) {
                self.own.is_on = false;
            }
            if Button::new("Start over").icon(icon::UNDO).show(&mut end) {
                self.own.now.clone_from(&self.own.first);
            }
            let words = "Click a plus to add a button. Drag a button to move it, or click it.";
            let room = (end.min_rect().left() - inner.left() - 16.0).max(40.0);
            let words = crate::parts::short(ui, words, room);
            let at = Align2::LEFT_CENTER.anchor_size(inner.left_center(), words.size());
            ui.painter().galley(at.min, words, dim(&visuals));
        });
        let is_free = !Popup::is_any_open(ui.ctx()) && self.own.held.is_none();
        if is_free && ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            self.own.is_on = false;
        }
    }
}

fn acts(bar: Bar, is_first: bool, is_last: bool) -> Vec<Item<Act>> {
    let other = match bar {
        Bar::Top => ("Move to the bottom bar", icon::TO_BOTTOM),
        Bar::Bottom => ("Move to the top", icon::TO_TOP),
    };
    vec![
        Command::new(Act::Left, "Move left")
            .icon(Icon(regular::ARROW_LEFT))
            .needs(!is_first, "It is the first one")
            .into(),
        Command::new(Act::Right, "Move right")
            .icon(Icon(regular::ARROW_RIGHT))
            .needs(!is_last, "It is the last one")
            .into(),
        Command::new(Act::Other, other.0).icon(other.1).into(),
        Item::Line,
        Command::new(Act::Remove, "Remove").icon(icon::CLOSE).into(),
    ]
}
