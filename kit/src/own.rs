//! A try for H20: people choose which buttons are in the header bar, the second row and the bottom
//! bar. While they do, every gap has a plus sign, as in the edit mode of the bars of Workspace.
//!
//! Some buttons have a place that never changes, such as back. People can only remove those, and get
//! them back at the same place. The main menu and the window buttons always stay.

use crate::header::{self, BUTTON, button_id};
use crate::icon::{self, Icon};
use crate::menu::{self, Command, Item};
use crate::parts::{Button, Check};
use crate::style::{self, accent, dim, veil};
use crate::tip::Tip;
use egui::{
    Align, Align2, Color32, Frame, Id, Key, LayerId, Layout, Modifiers, Order, Panel, Popup, Pos2,
    Rect, Response, Role, Sense, Stroke, StrokeKind, TextStyle, Ui, UiBuilder, WidgetInfo, pos2,
    vec2,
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
const WORDS: f32 = 150.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bar {
    Header,
    /// The second row.
    Top,
    Bottom,
}

const BARS: [Bar; 3] = [Bar::Header, Bar::Top, Bar::Bottom];

/// What has a place that never changes. It is there or not.
#[derive(Clone, Debug, PartialEq)]
pub enum Fixed<C> {
    Command(C),
    /// What the bottom bar says, such as the number of items.
    Info,
    Filter,
    /// The button with the number of tabs.
    Tabs,
}

/// What people can change, for the settings of the app.
#[derive(Clone, Debug, PartialEq)]
pub struct Setup<C> {
    /// The buttons of the header bar, the second row and the bottom bar.
    pub buttons: [Vec<C>; 3],
    /// What people removed of the rest.
    pub gone: Vec<Fixed<C>>,
    pub has_bottom: bool,
}

/// The buttons that people chose, by what the app calls the commands.
pub struct Own<C> {
    now: Setup<C>,
    first: Setup<C>,
    /// What was there before people went back to the first state, until they change something.
    before: Option<Setup<C>>,
    is_on: bool,
    /// The commands that have a fixed place in each bar, also those that are gone.
    fixed: [Vec<C>; 3],
    /// The plus signs that can be seen: in which bar, before which button, and where.
    gaps: Vec<(Bar, usize, Pos2)>,
    /// The button that is being pulled, by its bar and its place there.
    held: Option<(Bar, usize)>,
    /// The bottom bar is only there for the filter.
    is_peek: bool,
}

/// What can be done with a button that is there already.
#[derive(Clone, Copy)]
enum Act {
    Left,
    Right,
    To(Bar),
    Remove,
    Change,
    HideBottom,
}

/// What a plus sign offers.
#[derive(Clone)]
enum Pick<C> {
    New(C),
    Back(Fixed<C>),
}

impl<C: Clone + PartialEq> Own<C> {
    /// With the buttons that are there at first, in the header bar, the second row and the bottom bar.
    pub fn new(buttons: [Vec<C>; 3]) -> Self {
        let first = Setup {
            buttons,
            gone: Vec::new(),
            has_bottom: true,
        };
        Self {
            now: first.clone(),
            first,
            before: None,
            is_on: false,
            fixed: Default::default(),
            gaps: Vec::new(),
            held: None,
            is_peek: false,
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

    pub fn now(&self) -> &Setup<C> {
        &self.now
    }

    pub fn has_bottom(&self) -> bool {
        self.now.has_bottom
    }

    /// For the command "Bottom bar" of the main menu.
    pub fn toggle_bottom(&mut self) {
        self.now.has_bottom = !self.now.has_bottom;
    }

    /// Whether people changed nothing, or nothing any more.
    pub fn is_standard(&self) -> bool {
        self.now == self.first
    }

    /// For the command "Restore standard buttons" of the main menu. The edit mode starts, as people
    /// can see there what happened, and undo it.
    pub fn restore(&mut self) {
        if !self.is_standard() {
            self.before = Some(std::mem::replace(&mut self.now, self.first.clone()));
        }
        (self.is_on, self.held) = (true, None);
    }

    fn undo(&mut self) {
        if let Some(before) = self.before.take() {
            self.now = before;
        }
    }

    fn is_shown(&self, bar: Bar) -> bool {
        bar != Bar::Bottom || self.now.has_bottom
    }

    /// The buttons of a bar. `all` is the main menu, and `fixed` has a place in this bar.
    pub(crate) fn row<'a>(
        &'a mut self,
        bar: Bar,
        all: &[Item<C>],
        fixed: impl IntoIterator<Item = C>,
    ) -> Row<'a, C> {
        self.fixed[bar as usize] = fixed.into_iter().collect();
        let buttons = (self.now.buttons[bar as usize].iter().enumerate())
            .filter_map(|(n, id)| Some((n, find(all, id)?.clone())))
            .collect();
        let free = match self.is_on {
            true => self.free(all),
            false => Vec::new(),
        };
        Row {
            own: self,
            bar,
            buttons,
            free,
        }
    }

    /// What a plus sign offers: first what has a place to go back to.
    fn free(&self, all: &[Item<C>]) -> Vec<Item<Pick<C>>> {
        let back = self.now.gone.iter().filter_map(|it| {
            let (name, icon) = match it {
                Fixed::Command(id) => {
                    let command = find(all, id)?;
                    (command.name.as_str(), command.icon)
                }
                Fixed::Info => ("Item count", Some(icon::PROPERTIES)),
                Fixed::Filter => ("Filter", Some(icon::FILTER)),
                Fixed::Tabs => ("Number of tabs", Some(icon::TILES)),
            };
            let command = Command::new(Pick::Back(it.clone()), name);
            let command = command.icon(icon.unwrap_or(DOT));
            Some(command.says("at its old place").into())
        });
        let mut free_now: Vec<_> = back.collect();
        // (a bar that is hidden has nothing that people could use)
        let shown = || BARS.into_iter().filter(|bar| self.is_shown(*bar));
        let is_free = |command: &Command<C>| {
            let has = |list: &[Vec<C>; 3]| shown().any(|n| list[n as usize].contains(&command.id));
            let is_gone = self.now.gone.contains(&Fixed::Command(command.id.clone()));
            !is_gone && !has(&self.now.buttons) && !has(&self.fixed)
        };
        let new = free(all, &is_free);
        if !free_now.is_empty() && !new.is_empty() {
            free_now.push(Item::Line);
        }
        free_now.extend(new);
        free_now
    }

    fn pick(&mut self, bar: Bar, n: usize, pick: Pick<C>) {
        match pick {
            Pick::New(id) => {
                // (it may still be in the bottom bar while that is hidden)
                for list in &mut self.now.buttons {
                    list.retain(|it| *it != id);
                }
                let list = &mut self.now.buttons[bar as usize];
                list.insert(n.min(list.len()), id);
            }
            Pick::Back(it) => {
                let is_below = match &it {
                    Fixed::Command(id) => self.fixed[Bar::Bottom as usize].contains(id),
                    Fixed::Info | Fixed::Filter => true,
                    Fixed::Tabs => false,
                };
                self.now.has_bottom |= is_below;
                self.now.gone.retain(|gone| *gone != it);
            }
        }
    }
}

const DOT: Icon = Icon(regular::DOT_OUTLINE);

fn find<'a, C: PartialEq>(all: &'a [Item<C>], id: &C) -> Option<&'a Command<C>> {
    all.iter().find_map(|item| match item {
        Item::Command(command) => (command.id == *id).then_some(command),
        Item::Menu(_, _, items) => find(items, id),
        Item::Line => None,
    })
}

/// Everything that isn't a button yet, in the groups of the main menu.
fn free<C: Clone>(all: &[Item<C>], is_free: &impl Fn(&Command<C>) -> bool) -> Vec<Item<Pick<C>>> {
    let mut left: Vec<Item<Pick<C>>> = Vec::new();
    for item in all {
        match item {
            Item::Command(command) if is_free(command) => {
                // (it can be chosen here even if there is nothing for it to do now)
                let mut command = command.clone().map(Pick::New);
                (command.missing, command.checked) = (None, None);
                command.icon = command.icon.or(Some(DOT));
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
    free: Vec<Item<Pick<C>>>,
}

fn width<C>(ui: &Ui, command: &Command<C>) -> f32 {
    let font = TextStyle::Button.resolve(ui.style());
    let name = (ui.painter()).layout_no_wrap(command.name.clone(), font, Color32::WHITE);
    let icon = command.icon.map_or(0.0, |_| 24.0);
    (name.size().x + icon + 18.0).ceil()
}

/// How something looks that people can change now. Call it before the button itself.
pub(crate) fn mark(ui: &Ui, shape: Rect, is_held: bool) {
    let (painter, visuals) = (ui.painter(), ui.visuals());
    let round = style::round(ui.ctx(), 8.0);
    let edge = Stroke::new(1.0, veil(visuals, if is_held { 0.15 } else { 0.3 }));
    painter.rect_filled(shape, round, veil(visuals, 0.06));
    painter.rect_stroke(shape, round, edge, StrokeKind::Inside);
}

impl<C: Clone + PartialEq> Row<'_, C> {
    pub(crate) fn is_on(&self) -> bool {
        self.own.is_on
    }

    /// Whether this is where it always is. It isn't if people removed it, or if it is one of their
    /// own buttons now.
    pub(crate) fn has(&self, it: &Fixed<C>) -> bool {
        let is_own = |id: &C| self.own.now.buttons.iter().flatten().any(|own| own == id);
        let is_moved = matches!(it, Fixed::Command(id) if is_own(id));
        !is_moved && !self.own.now.gone.contains(it)
    }

    pub(crate) fn has_command(&self, command: &Command<C>) -> bool {
        self.has(&Fixed::Command(command.id.clone()))
    }

    pub(crate) fn commands(&self) -> Vec<Command<C>> {
        self.buttons.iter().map(|(_, it)| it.clone()).collect()
    }

    /// The menu of something with a fixed place while people change the bars.
    pub(crate) fn fixed(&mut self, item: Response, name: &str, it: Fixed<C>) {
        let remove = Command::new((), "Remove").icon(icon::CLOSE);
        if menu::button(&item, false, &[remove.into()]).is_some() {
            self.own.now.gone.push(it);
            item.ctx.request_repaint();
        }
        if !Popup::is_any_open(&item.ctx) {
            item.tip(name);
        }
    }

    /// Whether the bottom bar is there. If people hide it, it still comes for its filter.
    pub(crate) fn is_bottom_shown(&mut self, ui: &Ui, is_filtering: bool) -> bool {
        if self.own.now.has_bottom {
            self.own.is_peek = false;
            return true;
        }
        self.own.gaps.retain(|gap| gap.0 != Bar::Bottom);
        // (a click on one of its buttons takes the keyboard from the filter first)
        let is_clicking = ui.input(|i| i.pointer.any_down() || i.pointer.any_released());
        self.own.is_peek = is_filtering || self.own.is_peek && is_clicking;
        self.own.is_peek
    }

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
        let high = if bar == Bar::Header { BUTTON } else { SHAPE };
        let mut did = None;
        if is_on {
            self.plus(ui, at(&mut x, PLUS), 0, target);
        }
        let shown = self.buttons[..count].to_vec();
        for (n, command) in shown {
            let rect = at(&mut x, width(ui, &command));
            let shape = Rect::from_center_size(rect.center(), vec2(rect.width(), high));
            let can_run = command.can_run() || is_on;
            let is_held = self.own.held == Some((bar, n));
            if is_on {
                mark(ui, shape, is_held);
            } else {
                header::on(ui, shape, &command);
            }
            let id = ("own button", bar as usize, n);
            let item = header::button(ui, rect, shape, id, command.icon, &command.name, can_run);
            item.widget_info(|| WidgetInfo::labeled(Role::Button, can_run, &command.name));
            if is_on {
                let acts = self.acts(n);
                did = did.or(menu::button(&item, false, &acts).map(|act| (n, act)));
                // (a quick pull can begin and end in the same frame)
                let (mut is_held, mut target) = (is_held, target);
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
        if self.own.is_on {
            return;
        }
        let change = Command::new(Act::Change, "Change the buttons").icon(icon::CHANGE);
        let mut acts = vec![change.into()];
        if self.bar == Bar::Bottom && self.own.now.has_bottom {
            let hide = Command::new(Act::HideBottom, "Hide the bottom bar");
            acts.push(hide.icon(icon::CLOSE).into());
        }
        if let Some(act) = menu::context(&item, &acts) {
            self.act(0, act);
        }
    }

    fn act(&mut self, n: usize, act: Act) {
        let (bar, now) = (self.bar as usize, &mut self.own.now.buttons);
        match act {
            Act::Left => now[bar].swap(n, n - 1),
            Act::Right => now[bar].swap(n, n + 1),
            Act::To(other) => {
                let it = now[bar].remove(n);
                now[other as usize].push(it);
            }
            Act::Remove => drop(now[bar].remove(n)),
            Act::Change => self.own.is_on = true,
            Act::HideBottom => self.own.now.has_bottom = false,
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

    /// Away from all bars, it is removed.
    fn drop(&mut self, n: usize, target: Option<(Bar, usize)>) {
        let from = self.bar;
        let it = self.own.now.buttons[from as usize].remove(n);
        if let Some((bar, at)) = target {
            let at = if bar == from && at > n { at - 1 } else { at };
            let list = &mut self.own.now.buttons[bar as usize];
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
        if let Some(pick) = menu::button(&item, to_left, &self.free) {
            self.own.pick(bar, n, pick);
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
            // (only as long as it would bring back exactly that)
            if !self.own.is_standard() {
                self.own.before = None;
            }
            if self.own.before.is_some() {
                if Button::new("Undo").icon(icon::UNDO).show(&mut end) {
                    self.own.undo();
                }
            } else {
                let restore = Button::new("Restore standard").icon(icon::UNDO);
                let is_changed = !self.own.is_standard();
                if (restore.needs(is_changed, "This is the standard")).show(&mut end) {
                    self.own.restore();
                }
            }
            let mut has_bottom = self.own.now.has_bottom;
            if Check::new("Bottom bar", &mut has_bottom).switch(&mut end) {
                self.own.now.has_bottom = has_bottom;
            }
            let words = "Click a plus to add a button. Click a button to remove or move it.";
            let room = end.min_rect().left() - inner.left() - 16.0;
            // (a few letters would say nothing)
            if room < WORDS {
                return;
            }
            let words = crate::parts::short(ui, words, room);
            let at = Align2::LEFT_CENTER.anchor_size(inner.left_center(), words.size());
            ui.painter().galley(at.min, words, dim(&visuals));
        });
        let is_free = !Popup::is_any_open(ui.ctx()) && self.own.held.is_none();
        if is_free && ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            self.own.is_on = false;
        }
    }

    fn acts(&self, n: usize) -> Vec<Item<Act>> {
        let (bar, count) = (self.bar, self.own.now.buttons[self.bar as usize].len());
        let mut all: Vec<Item<Act>> = vec![
            Command::new(Act::Left, "Move left")
                .icon(Icon(regular::ARROW_LEFT))
                .needs(n > 0, "It is the first one")
                .into(),
            Command::new(Act::Right, "Move right")
                .icon(Icon(regular::ARROW_RIGHT))
                .needs(n + 1 < count, "It is the last one")
                .into(),
        ];
        for (other, name, icon) in [
            (Bar::Header, "Move to the header bar", icon::TO_TOP),
            (Bar::Top, "Move to the second row", Icon(regular::ROWS)),
            (Bar::Bottom, "Move to the bottom bar", icon::TO_BOTTOM),
        ] {
            // (not every app has all of them)
            let is_there = self.own.gaps.iter().any(|gap| gap.0 == other);
            if other != bar && is_there {
                all.push(Command::new(Act::To(other), name).icon(icon).into());
            }
        }
        all.push(Item::Line);
        let remove = Command::new(Act::Remove, "Remove").icon(icon::CLOSE);
        all.push(remove.into());
        all
    }
}
