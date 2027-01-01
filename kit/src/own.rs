//! A try for H20: in the edit mode, people choose what is in the header bar, the second row and the
//! bottom bar. There is a dot in every gap, and it grows into a plus sign near the pointer.
//!
//! Some things have a place that never changes, such as back. People can only remove those, and get
//! them back at the same place. The main menu, the title and the window buttons always stay.

use crate::frame::Side;
use crate::header::{self, button_id};
use crate::icon::{self, Icon};
use crate::look::look;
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

/// How far things are apart, usually and in the edit mode. The dots need some room.
const GAP: f32 = 4.0;
const WIDE: f32 = 14.0;
const NARROW: f32 = 8.0;
/// How large a dot is, and the plus sign that it becomes.
const SMALL: f32 = 6.0;
const CIRCLE: f32 = 22.0;
/// From how far away a dot begins to grow.
const AWAY: f32 = 50.0;
/// How wide a space is at least while people can change it.
const SPACE: f32 = 36.0;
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
    /// The title or the tabs. They always stay, and so does the main menu.
    Main,
    /// The path in the second row.
    Path,
    Menu,
    /// What the bottom bar says, such as the number of items.
    Info,
    Filter,
    /// The search of the second row.
    Search,
    /// The button with the number of tabs.
    Tabs,
}

/// One thing in a bar.
#[derive(Clone, Debug, PartialEq)]
pub enum Slot<C> {
    Own(C),
    Fixed(Fixed<C>),
    /// It takes the room that is left. What is between two of them is in the middle of the window.
    Space,
}

/// What people can change, for the settings of the app.
#[derive(Clone, Debug, PartialEq)]
pub struct Setup<C> {
    /// What is in the header bar, the second row and the bottom bar, also what is gone.
    pub bars: [Vec<Slot<C>>; 3],
    /// What people removed of what has a fixed place.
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
    /// What the app has in each bar now, also what is gone. `None` if that isn't known yet.
    fixed: [Option<Vec<Fixed<C>>>; 3],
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
    Space,
    Back(Fixed<C>),
}

impl<C: Clone + PartialEq> Own<C> {
    /// With the buttons that are there at first, in the header bar, the second row and the bottom bar.
    pub fn new(buttons: [Vec<C>; 3]) -> Self {
        let first = Setup {
            bars: buttons.map(|bar| bar.into_iter().map(Slot::Own).collect()),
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

    /// For the command "Edit mode" of the main menu.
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

    /// What is in a bar. `all` is the main menu. `before` and `after` are what the app has in this
    /// bar, around the buttons that are there at first.
    pub(crate) fn row<'a>(
        &'a mut self,
        bar: Bar,
        all: &[Item<C>],
        before: Vec<Slot<C>>,
        after: Vec<Slot<C>>,
    ) -> Row<'a, C> {
        let n = bar as usize;
        let of = |slot: &Slot<C>| match slot {
            Slot::Fixed(it) => Some(it.clone()),
            _ => None,
        };
        let fixed: Vec<Fixed<C>> = before.iter().chain(&after).filter_map(of).collect();
        for setup in [&mut self.first, &mut self.now] {
            let list = &mut setup.bars[n];
            if self.fixed[n].is_none() {
                list.splice(0..0, before.iter().cloned());
                list.extend(after.iter().cloned());
            }
            // (something new comes after what is before it in the app)
            let mut at = 0;
            for it in &fixed {
                let is_it = |slot: &Slot<C>| matches!(slot, Slot::Fixed(now) if now == it);
                at = match list.iter().position(is_it) {
                    Some(now) => now + 1,
                    None => {
                        list.insert(at, Slot::Fixed(it.clone()));
                        at + 1
                    }
                };
            }
        }
        self.fixed[n] = Some(fixed);
        let shown = self.now.bars[n].iter().enumerate();
        let shown = shown.filter_map(|(n, slot)| Some((n, self.shown(bar, all, slot)?)));
        let shown = shown.collect();
        let free = match self.is_on {
            true => self.free(all),
            false => Vec::new(),
        };
        Row {
            own: self,
            bar,
            shown,
            free,
        }
    }

    fn shown(&self, bar: Bar, all: &[Item<C>], slot: &Slot<C>) -> Option<Shown<C>> {
        match slot {
            Slot::Own(id) => Some(Shown::Own(find(all, id)?.clone())),
            Slot::Space => Some(Shown::Space),
            Slot::Fixed(it) => {
                // (or it is one of people's own buttons now)
                let is_own = |id: &C| self.now.bars.iter().flatten().any(|it| is_own(it, id));
                let is_moved = matches!(it, Fixed::Command(id) if is_own(id));
                let is_there = self.fixed[bar as usize]
                    .iter()
                    .flatten()
                    .any(|now| now == it);
                let is_gone = is_moved || !is_there || self.now.gone.contains(it);
                (!is_gone).then(|| Shown::Fixed(it.clone()))
            }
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
                Fixed::Search => ("Search this page", Some(icon::SEARCH)),
                Fixed::Main | Fixed::Menu => return None,
                Fixed::Path => ("Path", Some(icon::PATH)),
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
            let it = Fixed::Command(command.id.clone());
            let has = |bar: Bar| {
                let fixed = self.fixed[bar as usize].iter().flatten();
                let mut own = self.now.bars[bar as usize].iter();
                own.any(|slot| is_own(slot, &command.id)) || fixed.into_iter().any(|now| *now == it)
            };
            !self.now.gone.contains(&it) && !shown().any(has)
        };
        let new = free(all, &is_free);
        if !free_now.is_empty() {
            free_now.push(Item::Line);
        }
        let space = Command::new(Pick::Space, "Space").icon(STRETCH);
        free_now.push(space.says("stretches").into());
        if !new.is_empty() {
            free_now.push(Item::Line);
        }
        free_now.extend(new);
        free_now
    }

    fn pick(&mut self, bar: Bar, n: usize, pick: Pick<C>) {
        match pick {
            Pick::New(id) => {
                // (it may still be in the bottom bar while that is hidden)
                for list in &mut self.now.bars {
                    list.retain(|slot| !is_own(slot, &id));
                }
                self.insert(bar, n, Slot::Own(id));
            }
            Pick::Space => self.insert(bar, n, Slot::Space),
            Pick::Back(it) => {
                let below = self.fixed[Bar::Bottom as usize].iter().flatten();
                let is_below = below.into_iter().any(|fixed| *fixed == it);
                self.now.has_bottom |= is_below;
                self.now.gone.retain(|gone| *gone != it);
            }
        }
    }

    fn insert(&mut self, bar: Bar, n: usize, slot: Slot<C>) {
        let list = &mut self.now.bars[bar as usize];
        list.insert(n.min(list.len()), slot);
    }
}

fn is_own<C: PartialEq>(slot: &Slot<C>, id: &C) -> bool {
    matches!(slot, Slot::Own(own) if own == id)
}

/// The room for the small arrow of a choice.
const ARROW: f32 = 18.0;
const DOT: Icon = Icon(regular::DOT_OUTLINE);
const STRETCH: Icon = Icon(regular::ARROWS_HORIZONTAL);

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

/// What every bar has beside the things of the app.
pub(crate) trait FromShown {
    fn own(n: usize) -> Self;
    fn space() -> Self;
}

/// Something that can be seen in a bar.
#[derive(Clone)]
pub(crate) enum Shown<C> {
    Own(Command<C>),
    Fixed(Fixed<C>),
    Space,
}

pub(crate) struct Row<'a, C> {
    own: &'a mut Own<C>,
    bar: Bar,
    /// With its place in the list of everything.
    pub(crate) shown: Vec<(usize, Shown<C>)>,
    free: Vec<Item<Pick<C>>>,
}

/// How much room something needs, at least.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Size {
    Is(f32),
    /// The title, the tabs or the path, which take what is left.
    Fill(f32),
    Space(f32),
}

impl Size {
    pub(crate) fn least(self) -> f32 {
        match self {
            Size::Is(width) | Size::Fill(width) | Size::Space(width) => width,
        }
    }
}

/// How wide everything in a bar is, from left to right. `middle` is that of the window, seen from
/// the first one. What is between two spaces is there, no matter what is beside them.
pub(crate) fn share(sizes: &[Size], gap: f32, width: f32, middle: f32) -> Vec<f32> {
    let mut widths: Vec<f32> = sizes.iter().map(|size| size.least()).collect();
    let gaps = gap * sizes.len().saturating_sub(1) as f32;
    let free = (width - gaps - widths.iter().sum::<f32>()).max(0.0);
    let of = |is: fn(&Size) -> bool| (0..sizes.len()).filter(|n| is(&sizes[*n])).collect();
    let fills: Vec<usize> = of(|size| matches!(size, Size::Fill(_)));
    let spaces: Vec<usize> = of(|size| matches!(size, Size::Space(_)));
    let part = free / (fills.len() + spaces.len()).max(1) as f32;
    for n in fills.iter().chain(&spaces) {
        widths[*n] += part;
    }
    if let [a, b] = spaces[..] {
        let of_fill = fills.first().copied();
        let least = [a, b].map(|n| sizes[n].least());
        let both = widths[a] + widths[b];
        let before = |widths: &[f32]| widths[..a].iter().sum::<f32>() + gap * a as f32;
        let between = widths[a + 1..b].iter().sum::<f32>() + gap * (b - a) as f32;
        let wanted = |widths: &[f32]| middle - between / 2.0 - before(widths);
        // The title or the path gives some of its room if the middle can't be reached without it.
        let mut left = wanted(&widths);
        let mut both = both;
        if let Some(fill) = of_fill.filter(|fill| *fill < a || *fill > b) {
            let missing = match fill < a {
                true => least[0] - left,
                false => left - (both - least[1]),
            };
            let given = missing.clamp(0.0, part);
            widths[fill] -= given;
            both += given;
            left = wanted(&widths);
        }
        widths[a] = left.clamp(least[0], (both - least[1]).max(least[0]));
        widths[b] = both - widths[a];
    }
    widths
}

/// The order on the screen, and where in the list something new goes in each gap, from the left.
/// `all` has the place in the list, and whether it is an arrow. A mirrored bar begins at the right,
/// but the arrows stay from left to right. (H18, H19)
pub(crate) fn arrange(
    all: &[(usize, bool)],
    end: usize,
    is_mirrored: bool,
) -> (Vec<usize>, Vec<usize>) {
    if !is_mirrored {
        let gaps = all.iter().map(|it| it.0).chain([end]);
        return ((0..all.len()).collect(), gaps.collect());
    }
    let first = all.iter().position(|it| it.1);
    let last = all.iter().rposition(|it| it.1);
    let (mut order, mut gaps, mut left) = (Vec::new(), vec![end], all.len());
    while let Some(high) = left.checked_sub(1) {
        let low = match last == Some(high) {
            true => first.unwrap_or(high),
            false => high,
        };
        order.extend(low..=high);
        gaps.extend(all[low + 1..=high].iter().map(|it| it.0));
        gaps.push(all[low].0);
        left = low;
    }
    (order, gaps)
}

/// How far things are apart in a bar.
pub(crate) fn gap(is_on: bool, width: f32) -> f32 {
    match is_on {
        true if width < 640.0 => NARROW,
        true => WIDE,
        false => GAP,
    }
}

pub(crate) fn space(is_on: bool) -> Size {
    Size::Space(if is_on { SPACE } else { 0.0 })
}

/// How wide its button is.
pub(crate) fn width<C>(ui: &Ui, command: &Command<C>) -> f32 {
    let arrow = if command.is_choice() { ARROW } else { 0.0 };
    if command.label().is_empty() {
        return header::BUTTON + arrow;
    }
    let font = TextStyle::Button.resolve(ui.style());
    let name = (ui.painter()).layout_no_wrap(command.name.clone(), font, Color32::WHITE);
    let icon = command.icon.map_or(0.0, |_| 24.0);
    (name.size().x + icon + 18.0 + arrow).ceil()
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

    /// What is in the bar, with its place in the list, as the parts that the bar knows.
    pub(crate) fn parts<P: FromShown>(
        &self,
        fixed: impl Fn(&Fixed<C>) -> Option<P>,
    ) -> Vec<(usize, P)> {
        let mut count = 0..;
        let parts = self.shown.iter().filter_map(|(at, it)| {
            let part = match it {
                Shown::Own(_) => P::own(count.next()?),
                Shown::Fixed(it) => fixed(it)?,
                Shown::Space => P::space(),
            };
            Some((*at, part))
        });
        parts.collect()
    }

    pub(crate) fn has_command(&self, command: &Command<C>) -> bool {
        let is_it =
            |it: &Shown<C>| matches!(it, Shown::Fixed(Fixed::Command(id)) if *id == command.id);
        self.shown.iter().any(|(_, it)| is_it(it))
    }

    /// The buttons of people's own, in the order of [`FromShown::own`].
    pub(crate) fn commands(&self) -> Vec<Command<C>> {
        let own = self.shown.iter().filter_map(|(_, it)| match it {
            Shown::Own(command) => Some(command.clone()),
            _ => None,
        });
        own.collect()
    }

    /// Where something goes in the list that comes before what is at this place of `shown`.
    pub(crate) fn place_in_list(&self, n: usize) -> usize {
        let end = self.own.now.bars[self.bar as usize].len();
        self.shown.get(n).map_or(end, |it| it.0)
    }

    /// The menu of something in the edit mode, and pulling it. `n` is its place in the list.
    pub(crate) fn change(&mut self, ui: &Ui, item: Response, n: usize, name: &str) {
        let bar = self.bar;
        let Some(slot) = self.own.now.bars[bar as usize].get(n).cloned() else {
            return;
        };
        let acts = match slot {
            Slot::Fixed(_) => vec![Command::new(Act::Remove, "Remove").icon(icon::CLOSE).into()],
            _ => self.acts(ui, n),
        };
        if let Some(act) = menu::button(&item, false, &acts) {
            self.act(ui, n, act);
            ui.ctx().request_repaint();
            return;
        }
        if !matches!(slot, Slot::Fixed(_)) {
            // (a quick pull can begin and end in the same frame)
            if item.drag_started() {
                self.own.held = Some((bar, n));
            }
            if self.is_held(n) {
                let target = self.target(ui);
                let icon = self.shown.iter().find(|it| it.0 == n);
                let icon = icon.and_then(|(_, it)| match it {
                    Shown::Own(command) => command.icon,
                    _ => Some(STRETCH),
                });
                self.carry(ui, icon, name, target);
                if item.drag_stopped() {
                    self.drop(n, target);
                    self.own.held = None;
                }
                return;
            }
        }
        if !Popup::is_any_open(ui.ctx()) {
            item.tip(name);
        }
    }

    pub(crate) fn is_held(&self, n: usize) -> bool {
        self.own.held == Some((self.bar, n))
    }

    /// A right click on a button of people's own.
    pub(crate) fn context(&mut self, ui: &Ui, item: &Response, n: usize) {
        let is_own = matches!(
            self.own.now.bars[self.bar as usize].get(n),
            Some(Slot::Own(_))
        );
        let more = [
            Command::new(Act::Remove, "Remove this button")
                .icon(icon::CLOSE)
                .into(),
            Command::new(Act::Change, "Edit mode")
                .icon(icon::CHANGE)
                .into(),
        ];
        if is_own && let Some(act) = menu::context(item, &more) {
            self.act(ui, n, act);
            ui.ctx().request_repaint();
        }
    }

    /// A space can only be seen in the edit mode.
    pub(crate) fn space(&mut self, ui: &Ui, place: Rect, shape: Rect, n: usize) {
        if !self.own.is_on {
            return;
        }
        mark(ui, shape, self.is_held(n));
        let id = ("own space", self.bar as usize, n);
        let item = header::button(ui, place, shape, id, None, "", true);
        item.widget_info(|| WidgetInfo::labeled(Role::Button, true, "Space"));
        STRETCH.paint(ui.painter(), shape, 16.0, dim(ui.visuals()));
        self.change(ui, item, n, "Space");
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

    /// The dots in the gaps, each with its middle and its place in the list. Call it after everything
    /// else in the bar, as a dot near the pointer covers a bit of what is beside it.
    pub(crate) fn dots(&mut self, ui: &Ui, bar: Rect, gap: f32, all: &[(f32, usize)]) {
        self.own.gaps.retain(|it| it.0 != self.bar);
        if !self.own.is_on {
            return;
        }
        let target = self.target(ui);
        for (n, (x, at)) in all.iter().enumerate() {
            let size = vec2(gap + 8.0, bar.height());
            let place = Rect::from_center_size(pos2(*x, bar.center().y), size);
            self.own.gaps.push((self.bar, *at, place.center()));
            self.dot(ui, place, n, *at, target);
        }
    }

    /// A right click on the free part of a bar. Call it before anything else in there.
    pub(crate) fn of_bar(&mut self, ui: &Ui, place: Rect) {
        let id = Id::unique(("kit-own-bar", self.bar as usize));
        let item = ui.interact(place, id, Sense::CLICK);
        if self.own.is_on {
            return;
        }
        let change = Command::new(Act::Change, "Edit mode").icon(icon::CHANGE);
        let mut acts = vec![change.into()];
        if self.bar == Bar::Bottom && self.own.now.has_bottom {
            let hide = Command::new(Act::HideBottom, "Hide the bottom bar");
            acts.push(hide.icon(icon::CLOSE).into());
        }
        if let Some(act) = menu::context(&item, &acts) {
            self.act(ui, 0, act);
        }
    }

    fn act(&mut self, ui: &Ui, n: usize, act: Act) {
        let bar = self.bar as usize;
        let list = &mut self.own.now.bars[bar];
        match act {
            Act::Left | Act::Right => {
                if let Some(to) = self.beside(ui, n, matches!(act, Act::Left)) {
                    let it = self.own.now.bars[bar].remove(n);
                    self.own.insert(self.bar, to, it);
                }
            }
            Act::To(other) => {
                let it = list.remove(n);
                // (where the buttons of the app are at first)
                let has_room = |it: &Slot<C>| {
                    matches!(it, Slot::Space | Slot::Fixed(Fixed::Main | Fixed::Path))
                };
                let to = self.own.now.bars[other as usize].iter().position(has_room);
                self.own
                    .insert(other, to.map_or(usize::MAX, |to| to + 1), it);
            }
            Act::Remove => match &list[n] {
                Slot::Fixed(it) => self.own.now.gone.push(it.clone()),
                _ => drop(list.remove(n)),
            },
            Act::Change => self.own.is_on = true,
            Act::HideBottom => self.own.now.has_bottom = false,
        }
    }

    /// The place in the list of what is on the left or the right of this one.
    fn beside(&self, ui: &Ui, n: usize, is_left: bool) -> Option<usize> {
        let at = self.shown.iter().position(|it| it.0 == n)?;
        let is_before = is_left != (look(ui.ctx()).side == Side::Left);
        let to = match is_before {
            true => at.checked_sub(1)?,
            false => at + 1,
        };
        self.shown.get(to).map(|it| it.0)
    }

    /// The dot that a button that is pulled would go to.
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
        let it = self.own.now.bars[from as usize].remove(n);
        if let Some((bar, at)) = target {
            let at = if bar == from && at > n { at - 1 } else { at };
            self.own.insert(bar, at, it);
        }
    }

    /// The button that is being pulled, at the pointer.
    fn carry(&self, ui: &Ui, icon: Option<Icon>, name: &str, target: Option<(Bar, usize)>) {
        let Some(at) = ui.input(|i| i.pointer.latest_pos()) else {
            return;
        };
        let visuals = ui.visuals();
        let layer = LayerId::new(Order::Tooltip, Id::unique("kit-own-held"));
        let painter = ui.ctx().layer_painter(layer);
        let (icon, name) = match target {
            Some(_) => (icon, name),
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

    fn dot(&mut self, ui: &Ui, place: Rect, n: usize, at: usize, target: Option<(Bar, usize)>) {
        let (bar, visuals) = (self.bar, ui.visuals().clone());
        let id = button_id(("own dot", bar as usize, n));
        let item = ui.interact(place, id, Sense::click());
        item.widget_info(|| WidgetInfo::labeled(Role::Button, true, "Add something here"));
        let is_open = Popup::is_id_open(ui.ctx(), Popup::default_response_id(&item));
        let is_busy = Popup::is_any_open(ui.ctx()) || self.own.held.is_some();
        let is_active = is_open || target == Some((bar, at));
        let is_large = is_active || item.hovered() && !is_busy || item.has_focus();
        // It grows a bit when the pointer comes closer, so that people see what it is.
        let pointer = ui.input(|i| i.pointer.hover_pos()).filter(|_| !is_busy);
        let pointer = pointer.filter(|at| (at.y - place.center().y).abs() < place.height() / 2.0);
        let near = pointer.map_or(0.0, |at| {
            (1.0 - (at.x - place.center().x).abs() / AWAY).clamp(0.0, 1.0)
        });
        let way = ui.ctx().animate_bool(item.id.with("large"), is_large);
        let size = egui::lerp(SMALL + near * 5.0..=CIRCLE, way);
        let color = accent(&visuals);
        let (back, sign) = match is_active {
            true => (color, visuals.window_fill),
            false => (
                color.lerp_to_gamma(visuals.panel_fill, 0.25),
                visuals.text_color(),
            ),
        };
        let painter = ui.painter();
        painter.circle_filled(place.center(), size / 2.0, back);
        if way > 0.5 {
            icon::ADD.paint(painter, place, 13.0 * way, sign);
        }
        if style::has_ring(&item) {
            let ring = Stroke::new(2.0, visuals.text_color());
            painter.circle_stroke(place.center(), CIRCLE / 2.0 + 2.0, ring);
        }
        let to_left = place.center().x > ui.ctx().content_rect().center().x;
        if let Some(pick) = menu::button(&item, to_left, &self.free) {
            self.own.pick(bar, at, pick);
            ui.ctx().request_repaint();
        }
        if !is_busy {
            item.tip("Add something here");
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
            let words = "Point between two things to add something there. Click a button to move or remove it.";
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

    fn acts(&self, ui: &Ui, n: usize) -> Vec<Item<Act>> {
        let bar = self.bar;
        let has = |is_left| self.beside(ui, n, is_left).is_some();
        let mut all: Vec<Item<Act>> = vec![
            Command::new(Act::Left, "Move left")
                .icon(Icon(regular::ARROW_LEFT))
                .needs(has(true), "It is the first one")
                .into(),
            Command::new(Act::Right, "Move right")
                .icon(Icon(regular::ARROW_RIGHT))
                .needs(has(false), "It is the last one")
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
