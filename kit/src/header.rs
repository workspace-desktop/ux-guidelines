//! The header bar: the top row of a window, with what people use most and the window buttons.
//!
//! The order of its parts is always the same (H3), and so is the way in which it gives up space in
//! a narrow window (H14). An app only says what is in it.

use crate::frame::{self, CONTROL, Side};
use crate::icon::{self, Icon};
use crate::look::{MenuPlace, look};
use crate::menu::{self, Command, Item};
use crate::middle;
use crate::own::{self, Bar, Fixed, FromShown, Own, Row, Size, Slot};
use crate::parts::tell_chosen;
use crate::search::Search;
use crate::style::{self, dim, off, raised, ring};
use crate::tabs::{self, Strip, Tabs};
use crate::tip::Tip;
use egui::{
    Align2, Context, Frame, Id, Panel, Popup, Rect, Response, Role, Sense, StrokeKind, TextStyle,
    Ui, WidgetInfo, pos2, vec2,
};

/// How high the bar and its buttons are. (H4)
pub const HEIGHT: f32 = 46.0;
pub const BUTTON: f32 = 34.0;
/// There is always a free area of this width to grab the window. (H9)
const GRAB: f32 = 48.0;
/// How narrow the title gets before anything leaves. It has all the room that is left.
const TITLE: f32 = 120.0;
const GAP: f32 = 4.0;
const MARGIN: f32 = 8.0;
/// Beside the window buttons, so that they aren't under the edge that resizes the window.
const EDGE: f32 = 5.0;
/// How high the main menu is as a row of its own.
pub(crate) const MENU_BAR: f32 = 32.0;

pub struct Header<'a, C> {
    title: &'a str,
    sidebar: Option<Command<C>>,
    search: Option<(Command<C>, &'a str, &'a mut Search)>,
    nav: Vec<Command<C>>,
    tabs: Option<&'a mut Strip>,
    new_tab: Option<Command<C>>,
    pages: Vec<Command<C>>,
    actions: Vec<Command<C>>,
    menu: &'a [Item<C>],
    own: Option<Row<'a, C>>,
}

/// What had the keyboard before something else took it, and gets it back. (K7)
#[derive(Clone, Debug, Default)]
pub(crate) struct Before {
    had: Option<Option<Id>>,
    /// For so many frames, it can turn out that this isn't there any more.
    checks: u8,
}

impl Before {
    /// Only the first call counts until it is given back.
    pub fn remember(&mut self, ctx: &Context) {
        if self.had.is_none() {
            self.had = Some(ctx.memory(|memory| memory.focused()));
        }
    }

    pub fn is_empty(&self) -> bool {
        self.had.is_none()
    }

    pub fn forget(&mut self) {
        self.had = None;
    }

    /// `button` gets it if nothing had it.
    pub fn give_back(&mut self, ctx: &Context, button: Id) {
        let to = self.had.take().flatten().unwrap_or(button);
        ctx.memory_mut(|memory| memory.request_focus(to));
        self.checks = 4;
    }

    /// After a click, a button that has the keyboard now would only be in the way.
    pub fn give_back_after_click(&mut self, ctx: &Context) {
        if let Some(to) = self.had.take().flatten() {
            ctx.memory_mut(|memory| memory.request_focus(to));
        }
    }

    /// Call it in each frame. The button also gets it if the page has changed since.
    pub fn check(&mut self, ctx: &Context, button: Id) {
        if self.checks == 0 {
            return;
        }
        self.checks -= 1;
        if ctx.memory(|memory| memory.focused()).is_none() {
            ctx.memory_mut(|memory| memory.request_focus(button));
            self.checks = 0;
        }
        ctx.request_repaint();
    }
}

/// A part of the bar, with its place.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Part {
    Sidebar,
    Search,
    /// Back, forward or up.
    Nav(usize),
    Title,
    Grab,
    Action(usize),
    /// What people put between other things.
    Space,
    NewTab,
    /// The button with the number of tabs.
    Overview,
    Menu,
    Controls,
}

impl FromShown for Part {
    fn own(n: usize) -> Self {
        Part::Action(n)
    }

    fn space() -> Self {
        Part::Space
    }
}

/// What an app has in its bar.
#[derive(Clone, Copy, Default)]
struct Has<'a> {
    sidebar: bool,
    search: bool,
    /// Which of those buttons is the one for forward.
    nav: &'a [bool],
    tabs: bool,
    new_tab: bool,
    actions: &'a [f32],
    menu: bool,
    /// What is in the bar, with its place in the list of everything and the end of that. Without it,
    /// the order is that of H3, with everything else of this.
    slots: Option<(&'a [(usize, Part)], usize)>,
    is_changing: bool,
}

/// Where everything is in a bar of this width, and which parts went to the main menu.
struct Plan {
    parts: Vec<(Part, f32, f32)>,
    moved: Vec<Part>,
    /// The middle of each gap, and where in the list something new goes there.
    gaps: Vec<(f32, usize)>,
    gap: f32,
}

/// `edge` is beside the window buttons.
fn plan(width: f32, has: Has, side: Side, edge: f32) -> Plan {
    let Has { nav, actions, .. } = has;
    let gap = own::gap(has.is_changing, width);
    let mut slots: Vec<(usize, Part)> = match has.slots {
        Some((slots, _)) => slots.to_vec(),
        None => {
            let of = |part: Part, is_there: bool| is_there.then_some(part);
            let first = [of(Part::Sidebar, has.sidebar), of(Part::Search, has.search)];
            let last = [
                of(Part::NewTab, has.new_tab),
                of(Part::Overview, has.tabs),
                Some(Part::Menu),
            ];
            (first.into_iter().flatten())
                .chain((0..nav.len()).map(Part::Nav))
                .chain([Part::Title])
                .chain((0..actions.len()).map(Part::Action))
                .chain(last.into_iter().flatten())
                .enumerate()
                .collect()
        }
    };
    slots.retain(|it| it.1 != Part::Menu || has.menu);
    let size = |part: &Part| match part {
        Part::Title => Size::Fill(0.0),
        Part::Action(n) => Size::Is(actions[*n]),
        Part::Space => own::space(has.is_changing),
        _ => Size::Is(BUTTON),
    };
    // (the edit mode has a dot at both ends, too)
    let lead = if has.is_changing { gap } else { 0.0 };
    // (a margin at the one end, the window buttons at the other)
    let inner = width - MARGIN - lead - gap - 3.0 * CONTROL - edge;
    let room = |slots: &[(usize, Part)]| {
        let all = slots.iter().map(|(_, part)| size(part).least() + gap);
        inner - all.sum::<f32>() - GRAB
    };
    // Actions leave before the title gets even narrower, or before there is only room for one tab.
    // The last one goes first. (H14)
    let least = if has.tabs {
        2.0 * tabs::LEAST + tabs::APART
    } else {
        TITLE
    };
    let mut moved = Vec::new();
    let is_action = |it: &(usize, Part)| matches!(it.1, Part::Action(_));
    while room(&slots) < least
        && let Some(last) = slots.iter().rposition(is_action)
    {
        moved.insert(0, slots.remove(last).1);
    }
    if !slots.iter().any(is_action) && room(&slots) < TITLE {
        let is_forward = |part: Part| matches!(part, Part::Nav(n) if nav[n]);
        let leaves = |part: Part| part == Part::NewTab || is_forward(part);
        let left = slots.extract_if(.., |it| leaves(it.1)).map(|it| it.1);
        let mut left: Vec<Part> = left.collect();
        left.sort_by_key(|part| *part != Part::NewTab);
        moved.extend(left);
    }
    // (the open tab needs its room even if it is pinned, and only the way back is worth more)
    let is_nav = |it: &(usize, Part)| matches!(it.1, Part::Nav(_));
    while has.tabs
        && slots.iter().filter(|it| is_nav(it)).count() > 1
        && room(&slots) < tabs::PINNED
        && let Some(last) = slots.iter().rposition(is_nav)
    {
        moved.push(slots.remove(last).1);
    }

    // Mirrored, but what reads from left to right and the arrows stay as they are. (H19)
    let is_mirrored = side == Side::Left;
    let of_controls = 3.0 * CONTROL;
    let (from, controls) = match is_mirrored {
        false => (MARGIN + lead, width - edge - of_controls),
        true => (edge + of_controls + gap, edge),
    };
    let end = has.slots.map_or(slots.len(), |(_, end)| end);
    let all: Vec<(usize, bool)> = slots.iter().map(|it| (it.0, is_nav(it))).collect();
    let (order, places) = own::arrange(&all, end, is_mirrored);
    let of_title = room(&slots).clamp(0.0, least) + gap + GRAB;
    let sizes: Vec<Size> = (order.iter())
        .map(|n| match size(&slots[*n].1) {
            Size::Fill(_) => Size::Fill(of_title),
            size => size,
        })
        .collect();
    let shares = own::share(&sizes, gap, inner, width / 2.0 - from);
    let (mut x, mut parts) = (from, Vec::new());
    let mut gaps = vec![(x - gap / 2.0, places[0])];
    for ((n, width), place) in order.iter().zip(shares).zip(&places[1..]) {
        match slots[*n].1 {
            Part::Title => {
                let title = width - gap - GRAB;
                parts.push((Part::Title, x, title));
                parts.push((Part::Grab, x + title + gap, GRAB));
            }
            part => parts.push((part, x, width)),
        }
        x += width + gap;
        gaps.push((x - gap / 2.0, *place));
    }
    let at = if is_mirrored { 0 } else { parts.len() };
    parts.insert(at, (Part::Controls, controls, of_controls));
    Plan {
        parts,
        moved,
        gaps,
        gap,
    }
}

impl<'a, C: Clone + PartialEq> Header<'a, C> {
    /// `title` is the name of the open page or file, not that of the app (H7). `menu` is the main
    /// menu, with every command of the app. (M1) The keys of all commands in it, and of the buttons, work by themselves.
    pub fn new(title: &'a str, menu: &'a [Item<C>]) -> Self {
        Self {
            title,
            sidebar: None,
            search: None,
            nav: Vec::new(),
            tabs: None,
            new_tab: None,
            pages: Vec::new(),
            actions: Vec::new(),
            menu,
            own: None,
        }
    }

    /// The button that opens and closes the [`crate::sidebar::Sidebar`], with [`icon::SIDEBAR`].
    pub fn sidebar(mut self, button: Command<C>) -> Self {
        self.sidebar = Some(button);
        self
    }

    /// The button for the search of the whole app, which becomes a text field. (L1, L5) `button` is
    /// the command "Search everything" with Ctrl+K, which calls [`Search::open`]. `hint` says what
    /// it finds, such as "Search all settings".
    pub fn search(mut self, button: Command<C>, hint: &'a str, search: &'a mut Search) -> Self {
        self.search = Some((button, hint, search));
        self
    }

    /// Tabs in the place of the title, and the button with their number. (T7) `new` is the command
    /// for a new tab, usually with Ctrl+T. With only one tab, its name is the title.
    pub fn tabs<T>(mut self, tabs: &'a mut Tabs<T>, new: Option<Command<C>>) -> Self {
        (self.tabs, self.new_tab) = (Some(&mut tabs.strip), new);
        self
    }

    /// The pages of an app that has only a few, in the place of the title. Each is a
    /// [`Command::one_of`]. In a narrow window, they are a button with the name of the open page. (H14)
    pub fn pages(mut self, pages: impl IntoIterator<Item = Command<C>>) -> Self {
        self.pages = pages.into_iter().collect();
        self
    }

    /// Back, forward and up, each with its icon. In a very narrow window, the one with
    /// [`icon::FORWARD`] moves to the main menu.
    pub fn nav(mut self, buttons: impl IntoIterator<Item = Command<C>>) -> Self {
        self.nav = buttons.into_iter().collect();
        self
    }

    /// Buttons with a word (H5), the most used one first. What doesn't fit moves to the main menu.
    pub fn actions(mut self, buttons: impl IntoIterator<Item = Command<C>>) -> Self {
        self.actions = buttons.into_iter().collect();
        self
    }

    /// Buttons that people choose themselves, instead of `actions`. Call it after everything else.
    /// (H20)
    pub fn own(mut self, own: &'a mut Own<C>) -> Self {
        let fixed = |it: &Command<C>| Slot::Fixed(Fixed::Command(it.id.clone()));
        let search = self.search.as_ref().map(|(button, ..)| button);
        let before = (self.sidebar.iter().chain(search)).chain(&self.nav);
        let before = before.map(fixed).chain([Slot::Fixed(Fixed::Main)]);
        let tabs = self.tabs.iter().map(|_| Slot::Fixed(Fixed::Tabs));
        let after = self.new_tab.iter().map(fixed).chain(tabs);
        let after = after.chain([Slot::Fixed(Fixed::Menu)]).collect();
        let row = own.row(Bar::Header, self.menu, before.collect(), after);
        self.actions = row.commands();
        self.own = Some(row);
        self
    }

    /// Returns what was clicked, or chosen in the main menu, or whose keys were pressed.
    pub fn show(mut self, ui: &mut Ui) -> Option<C> {
        let panel = Panel::top("kit-header")
            .exact_size(HEIGHT)
            .show_separator_line(false)
            .frame(Frame::NONE);
        let is_button = look(ui.ctx()).menu == MenuPlace::Button;
        let (groups, rest) = match is_button {
            true => (Vec::new(), self.menu.to_vec()),
            false => menu::groups(ui, self.menu, ui.available_width()),
        };
        let is_searching = |it: &Self| (it.search.as_ref()).is_some_and(|(.., it)| it.is_open());
        let was_searching = is_searching(&self);
        if let Some((.., search)) = &mut self.search {
            search.check(ui.ctx());
        }
        if let Some(tabs) = &mut self.tabs {
            tabs.take_keys(ui.ctx());
        }
        let bar = panel.show(ui, |ui| {
            crate::glass::is_at(ui, "kit-header");
            self.bar(ui, is_button, &rest)
        });
        let mut chosen = bar.inner;
        if !is_button {
            let panel = Panel::top("kit-menu-bar")
                .exact_size(MENU_BAR)
                .show_separator_line(false)
                .frame(Frame::NONE);
            let row = panel.show(ui, |ui| {
                crate::glass::is_at(ui, "kit-menu-bar");
                let (row, painter, visuals) = (ui.max_rect(), ui.painter(), ui.visuals());
                painter.rect_filled(row, 0.0, style::veil(visuals, 0.05));
                let line = egui::Stroke::new(1.0, style::veil(visuals, 0.12));
                painter.hline(row.x_range(), row.bottom() - 0.5, line);
                menu::bar(ui, &groups)
            });
            chosen = chosen.or(row.inner);
        }
        let (nav, search) = (
            self.nav.iter(),
            self.search.as_ref().map(|(button, ..)| button),
        );
        let more = (self.sidebar.iter()).chain(search).chain(&self.new_tab);
        let buttons = nav.chain(more).chain(&self.pages).chain(&self.actions);
        // (the keys of the search go to its field again)
        if was_searching && chosen.is_none() {
            let again = menu::shortcuts(ui.ctx(), &[], self.search.iter().map(|(it, ..)| it));
            if again.is_some() {
                return again;
            }
        }
        let chosen = chosen.or_else(|| menu::shortcuts(ui.ctx(), self.menu, buttons));
        // Nothing should happen to a page that nobody can see, so the page is there again.
        if chosen.is_some()
            && is_searching(&self)
            && was_searching
            && let Some((.., search)) = &mut self.search
        {
            search.close(ui.ctx());
        }
        // The sidebar and the search have nothing to do with the page, so the overview stays.
        let search = self.search.as_ref().map(|(button, ..)| button);
        let stays = |id: &C| self.sidebar.iter().chain(search).any(|it| it.id == *id);
        if chosen.as_ref().is_some_and(|id| !stays(id))
            && let Some(tabs) = &mut self.tabs
        {
            tabs.end_overview();
        }
        chosen
    }

    /// `rest` is what isn't in the menu bar: all of the menu if that is a button.
    fn bar(&mut self, ui: &mut Ui, is_button: bool, rest: &[Item<C>]) -> Option<C> {
        let bar = ui.max_rect();
        let visuals = ui.visuals().clone();
        let corner = frame::corner(ui.ctx()).min(HEIGHT / 2.0) as u8;
        let round = egui::CornerRadius {
            nw: corner,
            ne: corner,
            ..Default::default()
        };
        let painter = ui.painter();
        painter.add(raised(painter, &visuals, bar, round, 0.09));
        let line = egui::Stroke::new(1.0, style::veil(&visuals, 0.14));
        painter.hline(bar.x_range(), bar.bottom() - 0.5, line);
        // Everything that isn't something else moves the window, also the gaps. (H10)
        // (not with the Tab key: there is nothing in it)
        let sense = Sense::CLICK | Sense::DRAG;
        let free = ui.interact(bar, Id::unique("kit-bar"), sense);
        frame::grab_area(&free);

        let widths: Vec<f32> = self.actions.iter().map(|it| own::width(ui, it)).collect();
        let is_forward = |command: &Command<C>| command.icon == Some(icon::FORWARD);
        let nav: Vec<bool> = self.nav.iter().map(is_forward).collect();
        let look = look(ui.ctx());
        let edge = if frame::fills_screen(ui.ctx()) {
            0.0
        } else {
            EDGE
        };
        if (self.search.as_ref()).is_some_and(|(.., search)| search.is_open()) {
            return self.searching(ui, &free, look.side, edge);
        }
        // (the rest of the bar is drawn from `self` in the meantime)
        let mut own = self.own.take();
        let is_on = own.as_ref().is_some_and(Row::is_on);
        let slots = own.as_ref().map(|own| {
            let slots = own.parts(|it| match it {
                Fixed::Command(id) => self.part(id),
                Fixed::Main => Some(Part::Title),
                Fixed::Tabs => Some(Part::Overview),
                Fixed::Menu => Some(Part::Menu),
                _ => None,
            });
            (slots, own.place_in_list(usize::MAX))
        });
        let plan = |menu| {
            let has = Has {
                sidebar: self.sidebar.is_some(),
                search: self.search.is_some(),
                nav: &nav,
                tabs: self.tabs.is_some(),
                new_tab: self.new_tab.is_some(),
                actions: &widths,
                menu,
                slots: slots.as_ref().map(|(slots, end)| (&slots[..], *end)),
                is_changing: is_on,
            };
            plan(bar.width(), has, look.side, edge)
        };
        let mut plan_now = plan(is_button || !rest.is_empty());
        if !plan_now.moved.is_empty() {
            plan_now = plan(true);
        }
        let plan = plan_now;
        let place_of = |part: &Part| {
            let all = slots.iter().flat_map(|(slots, _)| slots);
            all.into_iter()
                .find(|it| it.1 == *part)
                .map_or(0, |it| it.0)
        };

        let (mut chosen, mut items) = (None, Vec::new());
        // The order on the screen is also that of the Tab key. (K5)
        for (part, x, width) in &plan.parts {
            let corner = bar.min + vec2(*x, 0.0);
            // It reacts up to the edge of a window that fills the screen. (H12)
            let place = Rect::from_min_size(corner, vec2(*width, bar.height()));
            let shape = Rect::from_center_size(place.center(), vec2(*width, BUTTON));
            let item = match part {
                Part::Grab => continue,
                Part::Title => {
                    if let Some(tabs) = self.tabs.as_mut().filter(|tabs| tabs.len() > 1) {
                        tabs.show(ui, place);
                    } else if let Some(tabs) = &mut self.tabs {
                        // A single tab looks and works like a title. (H10, H11)
                        let id = Id::unique("kit-title-tab");
                        let item = ui.interact(place, id, Sense::CLICK | Sense::DRAG);
                        frame::grab_area(&item);
                        tabs.title_menu(&item);
                        self.title(ui, place);
                    } else if !self.pages.is_empty() {
                        chosen = chosen.or(self.switcher(ui, place));
                    } else {
                        self.title(ui, place);
                    }
                    continue;
                }
                Part::Space => {
                    if let Some(own) = &mut own {
                        own.space(ui, place, shape, place_of(part));
                    }
                    continue;
                }
                Part::Overview => {
                    let Some(tabs) = &mut self.tabs else { continue };
                    if is_on {
                        own::mark(ui, shape, false);
                    }
                    let item = button(ui, place, shape, "overview", None, "", true);
                    count(ui, shape, tabs.len());
                    let name = format!("All tabs ({})", tabs.len());
                    item.widget_info(|| WidgetInfo::labeled(Role::Button, true, &name));
                    if let Some(own) = own.as_mut().filter(|_| is_on) {
                        own.change(ui, item, place_of(part), "Number of tabs");
                        continue;
                    }
                    if item.clicked() {
                        tabs.toggle_overview();
                    }
                    item.tip(name)
                }
                Part::Controls => {
                    items.extend(frame::controls(ui, place, look.side));
                    continue;
                }
                Part::Menu => {
                    let (icon, name) = match is_button {
                        true => (icon::MENU, "Main menu"),
                        false => (icon::REST, "More"),
                    };
                    let item = button(ui, place, shape, "menu", Some(icon), "", true);
                    item.widget_info(|| WidgetInfo::labeled(Role::Button, true, name));
                    chosen = chosen.or(self.main_menu(&item, &plan.moved, rest));
                    // (the menu is where the tooltip would be)
                    let tip = if Popup::is_any_open(ui.ctx()) {
                        ""
                    } else {
                        name
                    };
                    item.tip(tip)
                }
                _ => {
                    let Some(command) = self.command(part) else {
                        continue;
                    };
                    let (name, kind, n) = match part {
                        Part::Action(n) => (command.label(), "action", *n),
                        Part::Nav(n) => ("", "nav", *n),
                        Part::Sidebar => ("", "start", 0),
                        Part::Search => ("", "search", 0),
                        _ => ("", "new tab", 0),
                    };
                    let (can_run, id) = (command.can_run() || is_on, (kind, n));
                    if let Some(own) = own.as_ref().filter(|_| is_on) {
                        own::mark(ui, shape, own.is_held(place_of(part)));
                    } else if kind == "action" {
                        on(ui, shape, command);
                    }
                    let item = button(ui, place, shape, id, command.icon, name, can_run);
                    item.widget_info(|| WidgetInfo::labeled(Role::Button, can_run, &command.name));
                    if let Some(own) = own.as_mut().filter(|_| is_on) {
                        arrow(ui, shape, command);
                        own.change(ui, item, place_of(part), &command.name);
                        continue;
                    }
                    chosen = chosen.or(press(ui, &item, shape, command));
                    item.tip(about(ui, command))
                }
            };
            frame::moves_window(&item);
            items.push(item);
        }
        if let Some(own) = &mut own {
            let dots = plan.gaps.iter().map(|(x, at)| (bar.left() + x, *at));
            own.dots(ui, bar, plan.gap, &dots.collect::<Vec<_>>());
        }
        frame::window_menu(&free, &items);
        chosen
    }

    /// Which part has this command.
    fn part(&self, id: &C) -> Option<Part> {
        let nav = (0..self.nav.len()).map(Part::Nav);
        let mut all = [Part::Sidebar, Part::Search, Part::NewTab]
            .into_iter()
            .chain(nav);
        all.find(|part| self.command(part).is_some_and(|it| it.id == *id))
    }

    fn command(&self, part: &Part) -> Option<&Command<C>> {
        match part {
            Part::Sidebar => self.sidebar.as_ref(),
            Part::Search => self.search.as_ref().map(|(button, ..)| button),
            Part::Nav(n) => self.nav.get(*n),
            Part::Action(n) => self.actions.get(*n),
            Part::NewTab => self.new_tab.as_ref(),
            _ => None,
        }
    }

    /// While people search, the field takes the room of everything but the grab area and the window
    /// buttons. The magnifying glass stays where it was. (L5)
    fn searching(&mut self, ui: &mut Ui, free: &Response, side: Side, edge: f32) -> Option<C> {
        let bar = ui.max_rect();
        let place = |from: f32, width: f32| {
            let left = match side {
                Side::Right => bar.left() + from,
                Side::Left => bar.right() - from - width,
            };
            Rect::from_min_size(pos2(left, bar.top()), vec2(width, bar.height()))
        };
        let end = bar.width() - edge - 3.0 * CONTROL;
        let mut from = MARGIN;
        let (mut chosen, mut items) = (None, Vec::new());
        let (_, hint, search) = self.search.as_mut()?;
        if side == Side::Left {
            items = frame::controls(ui, place(end, 3.0 * CONTROL), side);
        }
        let own = self.own.as_ref();
        let is_there = |it: &Command<C>| own.is_none_or(|own| own.has_command(it));
        // The button before it stays. The results cover the sidebar, so it ends the search.
        if let Some(sidebar) = self.sidebar.as_ref().filter(|it| is_there(it)) {
            let place = place(from, BUTTON);
            from += BUTTON + GAP;
            let shape = Rect::from_center_size(place.center(), vec2(BUTTON, BUTTON));
            let id = ("start", 0usize);
            let can_run = sidebar.can_run();
            let item = button(ui, place, shape, id, sidebar.icon, "", can_run);
            item.widget_info(|| WidgetInfo::labeled(Role::Button, can_run, &sidebar.name));
            if item.clicked() && can_run {
                chosen = Some(sidebar.id.clone());
            }
            frame::moves_window(&item);
            items.push(item.tip(sidebar.about(ui.ctx())));
        }
        let glass = place(from, BUTTON);
        icon::SEARCH.paint(ui.painter(), glass, 18.0, ui.visuals().text_color());
        let start = from + BUTTON + GAP;
        let field = place(start, (end - GRAB - GAP - start).max(0.0));
        search.field(ui, field, hint);
        if side == Side::Right {
            items.extend(frame::controls(ui, place(end, 3.0 * CONTROL), side));
        }
        frame::window_menu(free, &items);
        chosen
    }

    /// The pages side by side, or one button for all of them if they have no room.
    fn switcher(&self, ui: &mut Ui, place: Rect) -> Option<C> {
        const PADDING: f32 = 12.0;
        const ICON: f32 = 17.0 + 7.0;
        let font = TextStyle::Button.resolve(ui.style());
        let visuals = ui.visuals().clone();
        let color = visuals.text_color();
        let name = |page: &Command<C>| {
            ui.painter()
                .layout_no_wrap(page.name.clone(), font.clone(), color)
        };
        let width = |page: &Command<C>| {
            let icon = page.icon.map_or(0.0, |_| ICON);
            (name(page).size().x + icon + 2.0 * PADDING).ceil()
        };
        let widths: Vec<f32> = self.pages.iter().map(width).collect();
        let all = widths.iter().map(|width| width + GAP).sum::<f32>() - GAP;
        let paint = |rect: Rect, page: &Command<C>, room: f32| {
            let color = match page.can_run() {
                true => color,
                false => off(&visuals),
            };
            let mut x = rect.left() + PADDING;
            if let Some(icon) = page.icon {
                let slot = Rect::from_min_size(pos2(x, rect.top()), vec2(17.0, rect.height()));
                icon.paint(ui.painter(), slot, 17.0, color);
                x += ICON;
            }
            let mut job =
                egui::text::LayoutJob::simple_singleline(page.name.clone(), font.clone(), color);
            job.wrap = egui::text::TextWrapping::truncate_at_width(room - (x - rect.left()));
            let name = ui.painter().layout_job(job);
            let at = Align2::LEFT_CENTER.anchor_size(pos2(x, rect.center().y), name.size());
            ui.painter().galley(at.min, name, color);
        };
        let at = (self.pages.iter()).position(|page| page.checked == Some(true));
        let shape = |from: f32, width: f32| {
            let middle = pos2(place.left() + from + width / 2.0, place.center().y);
            Rect::from_center_size(middle, vec2(width, BUTTON))
        };
        let round = style::round(ui.ctx(), 8.0);
        if all > place.width() {
            let page = self.pages.get(at.unwrap_or(0))?;
            let widest = widths.iter().copied().fold(0.0, f32::max) + 20.0;
            let shape = shape(0.0, widest.min(place.width()));
            let item = button(
                ui,
                shape.with_min_y(place.top()),
                shape,
                "pages",
                None,
                "",
                true,
            );
            item.widget_info(|| WidgetInfo {
                current_text_value: Some(page.name.clone()),
                ..WidgetInfo::labeled(Role::ComboBox, true, "Page")
            });
            paint(shape, page, shape.width() - 24.0);
            let slot =
                Rect::from_center_size(shape.right_center() - vec2(14.0, 0.0), vec2(14.0, 14.0));
            icon::DOWN.paint(ui.painter(), slot, 13.0, color);
            let items: Vec<Item<C>> = self.pages.iter().cloned().map(Item::Command).collect();
            return menu::button(&item, false, &items);
        }
        // One stop for the Tab key, and the arrow keys go through them. (K5)
        let id = Id::unique("kit-pages");
        let now = (0..self.pages.len()).find(|n| ui.memory(|m| m.has_focus(id.with(*n))));
        let mut to = None;
        if let Some(now) = now {
            let arrows = egui::EventFilter {
                horizontal_arrows: true,
                ..Default::default()
            };
            ui.memory_mut(|m| m.set_focus_lock_filter(id.with(now), arrows));
            let pressed = |key| ui.input(|i| i.key_pressed(key) && !i.modifiers.any());
            let can_run = |n: &usize| self.pages[*n].can_run();
            to = match (
                pressed(egui::Key::ArrowLeft),
                pressed(egui::Key::ArrowRight),
            ) {
                (true, false) => (0..now).rev().find(can_run),
                (false, true) => (now + 1..self.pages.len()).find(can_run),
                _ => None,
            };
            if let Some(to) = to {
                ui.memory_mut(|m| m.request_focus(id.with(to)));
            }
        }
        let mut from = 0.0;
        for (n, page) in self.pages.iter().enumerate() {
            let shape = shape(from, widths[n]);
            from += widths[n] + GAP;
            let hit = Rect::from_x_y_ranges(shape.x_range(), place.y_range());
            // (egui takes the keyboard away from what is no stop)
            let sense = match n == to.or(now).or(at).unwrap_or(0) {
                true => Sense::click_and_drag(),
                false => Sense::CLICK | Sense::DRAG,
            };
            let item = ui.interact(hit, id.with(n), sense);
            let (is_open, can_run) = (at == Some(n), page.can_run());
            item.widget_info(|| WidgetInfo::selected(Role::Tab, can_run, is_open, &page.name));
            tell_chosen(&item, is_open);
            let painter = ui.painter();
            if is_open {
                style::chip(painter, &visuals, shape, round);
            } else if can_run && item.hovered() {
                painter.add(raised(painter, &visuals, shape, round, 0.12));
            }
            if style::has_ring(&item) {
                painter.rect_stroke(shape, round, ring(&visuals), StrokeKind::Inside);
            }
            paint(shape, page, shape.width());
            if item.clicked() && can_run {
                to = Some(n);
            }
            frame::moves_window(&item);
            item.tip(page.about(ui.ctx()));
        }
        to.map(|to| self.pages[to].id.clone())
    }

    fn title(&self, ui: &Ui, place: Rect) {
        let visuals = ui.visuals();
        let has_focus = ui.input(|i| i.viewport().focused.unwrap_or(true));
        let color = match has_focus {
            true => visuals.text_color(),
            false => dim(visuals),
        };
        let font = TextStyle::Button.resolve(ui.style());
        let mut text = egui::text::LayoutJob::simple_singleline(self.title.into(), font, color);
        text.wrap = egui::text::TextWrapping::truncate_at_width(place.width() - 8.0);
        let text = ui.painter().layout_job(text);
        let at = pos2(place.left() + 6.0, place.center().y);
        let at = Align2::LEFT_CENTER.anchor_size(at, text.size());
        let is_cut = text.elided;
        ui.painter().galley(at.min, text, color);
        // (a label for screen readers, which doesn't take the pointer from the bar)
        let label = ui.interact(at, Id::unique("kit-title"), Sense::hover());
        label.widget_info(|| WidgetInfo::labeled(Role::Label, true, self.title));
        if is_cut {
            label.tip(self.title);
        }
    }

    /// What had no room in the bar is at the top. (H14)
    fn main_menu(&self, button: &Response, moved: &[Part], rest: &[Item<C>]) -> Option<C> {
        let moved = moved.iter().filter_map(|part| self.command(part).cloned());
        let mut items: Vec<Item<C>> = moved.map(Item::Command).collect();
        if !items.is_empty() && !rest.is_empty() {
            items.push(Item::Line);
        }
        items.extend(rest.iter().cloned());
        let is_right = look(&button.ctx).side == Side::Right;
        menu::button(button, is_right, &items)
    }
}

/// The number of tabs, in the shape of one. Nobody needs the exact number of many, so it ends with
/// "9+" and always looks the same size. (T7)
fn count(ui: &Ui, rect: Rect, count: usize) {
    let (painter, visuals) = (ui.painter(), ui.visuals());
    // (as many pixels above the number as below it)
    let corner = (rect.center() - vec2(13.0, 10.5)).round();
    let shape = Rect::from_min_size(corner, vec2(26.0, 21.0));
    let edge = egui::Stroke::new(1.5, visuals.text_color());
    painter.rect_stroke(shape, style::round(ui.ctx(), 5.0), edge, StrokeKind::Inside);
    let words = match count {
        0..=9 => count.to_string(),
        _ => "9+".to_owned(),
    };
    middle::number(painter, shape, &words, 12.5, visuals.text_color());
}

/// A button for something that is on now has a surface. (C1)
pub(crate) fn on<C>(ui: &Ui, rect: Rect, command: &Command<C>) {
    if command.is_choice() {
        let round = style::round(ui.ctx(), 8.0);
        style::hollow(ui.painter(), ui.visuals(), rect, round, None);
    }
    if command.checked == Some(true) {
        let round = style::round(ui.ctx(), 8.0);
        style::chip(ui.painter(), ui.visuals(), rect, round);
    }
}

/// What a click on the button of a command does: it is chosen, or it opens its menu. `rect` is what
/// people see of it.
pub(crate) fn press<C: Clone>(
    ui: &Ui,
    item: &Response,
    rect: Rect,
    command: &Command<C>,
) -> Option<C> {
    let Some((items, _)) = &command.opens else {
        return (item.clicked() && command.can_run()).then(|| command.id.clone());
    };
    arrow(ui, rect, command);
    // (it opens towards the middle of the window)
    let to_left = rect.center().x > ui.ctx().content_rect().center().x;
    menu::button(item, to_left, items)
}

/// The mark of a choice, also in the edit mode.
pub(crate) fn arrow<C>(ui: &Ui, rect: Rect, command: &Command<C>) {
    if command.is_choice() {
        let slot = rect.with_min_x(rect.right() - 24.0);
        icon::DOWN.paint(ui.painter(), slot, 12.0, ui.visuals().text_color());
    }
}

/// What the tooltip says. A menu is where it would be.
pub(crate) fn about<C>(ui: &Ui, command: &Command<C>) -> String {
    match command.opens.is_some() && Popup::is_any_open(ui.ctx()) {
        true => String::new(),
        false => command.about(ui.ctx()),
    }
}

/// How a button of the bar is known.
pub(crate) fn button_id(id: impl std::hash::Hash + std::fmt::Debug) -> Id {
    Id::unique(("kit-header-button", id))
}

/// A button of the bar. One that can't be used stays in its place and can still be reached with the
/// Tab key. (H8, H6) It reacts in all of `place`, and `rect` is what people see of it.
pub(crate) fn button(
    ui: &Ui,
    place: Rect,
    rect: Rect,
    id: impl std::hash::Hash + std::fmt::Debug,
    icon: Option<Icon>,
    name: &str,
    can_run: bool,
) -> Response {
    let item = ui.interact(place, button_id(id), Sense::click_and_drag());
    let (painter, visuals) = (ui.painter(), ui.visuals());
    let is_open = Popup::is_id_open(ui.ctx(), Popup::default_response_id(&item));
    let radius = style::round(ui.ctx(), 8.0);
    if can_run && (item.hovered() || is_open) {
        let is_down = item.is_pointer_button_down_on();
        let part = if is_down || is_open { 0.22 } else { 0.13 };
        painter.add(raised(painter, visuals, rect, radius, part));
        painter.rect_stroke(rect, radius, style::rim(visuals), StrokeKind::Inside);
    }
    if style::has_ring(&item) {
        painter.rect_stroke(rect, radius, ring(visuals), StrokeKind::Inside);
    }
    let color = match can_run {
        true => visuals.text_color(),
        false => off(visuals),
    };
    let mut x = rect.left() + 8.0;
    if let Some(icon) = icon {
        let slot = Rect::from_min_size(pos2(x, rect.top()), vec2(18.0, rect.height()));
        icon.paint(painter, slot, 18.0, color);
        x += 18.0 + 6.0;
    }
    if !name.is_empty() {
        let font = TextStyle::Button.resolve(ui.style());
        let at = pos2(x, rect.center().y);
        painter.text(at, Align2::LEFT_CENTER, name, font, color);
    }
    item
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, Key, Modifiers, PointerButton, Pos2, RawInput, ViewportCommand};

    #[test]
    fn nothing_is_lost_or_covered_at_any_width() {
        let actions = [110.0, 130.0, 90.0];
        let nav = [false, true, false];
        for side in [Side::Left, Side::Right] {
            let mut shown = 0;
            for width in 360..1600 {
                let width = width as f32;
                let has = Has {
                    nav: &nav,
                    actions: &actions,
                    menu: true,
                    ..Default::default()
                };
                let plan = plan(width, has, side, 0.0);
                let mut end = 0.0;
                for (part, x, size) in &plan.parts {
                    assert!(*x >= end, "{part:?} is covered at {width}");
                    end = x + size;
                    let least = match part {
                        Part::Grab => GRAB,
                        Part::Title if width >= 480.0 => TITLE,
                        Part::Title => 40.0,
                        _ => BUTTON,
                    };
                    assert!(*size >= least, "{part:?} has {size} at {width}");
                }
                assert!(end <= width, "{end} at {width}");
                // the window buttons are in the corner (H12)
                let corner = match side {
                    Side::Left => plan.parts[0].1,
                    Side::Right => width - end,
                };
                assert!(corner.abs() < 0.01, "{corner} beside the corner at {width}");
                // (the grab area and the title, the menu and the window buttons)
                let all = plan.parts.len() + plan.moved.len();
                assert_eq!(all, 4 + nav.len() + actions.len());
                // the last action leaves first, and comes back last
                let is_action = |(part, ..): &&(Part, f32, f32)| matches!(part, Part::Action(_));
                let now = plan.parts.iter().filter(is_action).count();
                assert!(now >= shown);
                shown = now;
                let left: Vec<_> = (now..actions.len()).map(Part::Action).collect();
                assert!(plan.moved.starts_with(&left));
                assert_eq!(plan.moved.contains(&Part::Nav(1)), plan.moved.len() > 3);
            }
            assert_eq!(shown, actions.len());
        }
    }

    #[test]
    fn the_open_tab_always_has_room() {
        for side in [Side::Left, Side::Right] {
            for (width, edge) in (480..1000).flat_map(|width| [(width, 0.0), (width, 5.0)]) {
                let has = Has {
                    sidebar: true,
                    search: true,
                    nav: &[false, true, false],
                    tabs: true,
                    new_tab: true,
                    menu: true,
                    ..Default::default()
                };
                let plan = plan(width as f32, has, side, edge);
                let size = |it: Part| plan.parts.iter().find(|part| part.0 == it).map(|it| it.2);
                let tabs = size(Part::Title).unwrap();
                assert!(tabs >= tabs::PINNED, "{tabs} at {width}");
                assert!(size(Part::Nav(0)).is_some(), "the way back at {width}");
                assert_eq!(size(Part::Grab), Some(GRAB));
                assert_eq!(plan.parts.len() + plan.moved.len(), 11);
            }
        }
    }

    #[test]
    fn a_mirrored_bar_keeps_its_arrows_and_its_title_in_order() {
        let order = |side| {
            let has = Has {
                nav: &[false, true],
                actions: &[100.0, 100.0],
                menu: true,
                ..Default::default()
            };
            let plan = plan(1000.0, has, side, 0.0);
            plan.parts.iter().map(|part| part.0).collect::<Vec<_>>()
        };
        use Part::*;
        let right = [
            Nav(0),
            Nav(1),
            Title,
            Grab,
            Action(0),
            Action(1),
            Menu,
            Controls,
        ];
        let left = [
            Controls,
            Menu,
            Action(1),
            Action(0),
            Title,
            Grab,
            Nav(0),
            Nav(1),
        ];
        assert_eq!(order(Side::Right), right);
        assert_eq!(order(Side::Left), left);
    }

    /// A window with a header bar, and what has happened in it.
    struct Test {
        ctx: Context,
        time: f64,
        size: egui::Vec2,
        chosen: Vec<&'static str>,
        told: Vec<ViewportCommand>,
        texts: Vec<(String, Rect)>,
        /// More groups in the main menu, each with one command of the same name in capitals.
        groups: &'static [&'static str],
    }

    impl Test {
        fn new(width: f32) -> Self {
            let ctx = Context::default();
            crate::style::install(&ctx);
            let mut test = Self {
                ctx,
                time: 0.0,
                size: vec2(width, 600.0),
                chosen: vec![],
                told: vec![],
                texts: vec![],
                groups: &[],
            };
            test.frame(vec![]);
            test.told.clear();
            test
        }

        /// The same with a menu bar.
        fn with_menu_bar(width: f32, groups: &'static [&'static str]) -> Self {
            let mut test = Self::new(width);
            let look = crate::look::Look {
                menu: MenuPlace::Bar,
                ..Default::default()
            };
            crate::look::set_look(&test.ctx, look);
            test.groups = groups;
            test.frame(vec![]);
            test
        }

        fn frame(&mut self, events: Vec<Event>) {
            self.time += 0.1;
            let mut raw = RawInput {
                time: Some(self.time),
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, self.size)),
                events,
                ..Default::default()
            };
            frame::release_after_grab(&self.ctx, &mut raw);
            let ctx = self.ctx.clone();
            let mut output = ctx.run_ui(raw, |ui| {
                let mut menu = vec![
                    Command::new("open", "Open")
                        .keys(Modifiers::NONE, Key::Enter)
                        .into(),
                    Item::Menu(
                        icon::TOOLS,
                        "More".into(),
                        vec![Command::new("inner", "Inner").into()],
                    ),
                ];
                menu.extend(self.groups.iter().map(|name| {
                    let inner = Command::new(*name, name.to_uppercase());
                    Item::Menu(icon::FILE, name.to_string(), vec![inner.into()])
                }));
                let chosen = Header::new("A title", &menu)
                    .nav([
                        Command::new("back", "Back").icon(icon::BACK),
                        Command::new("forward", "Forward")
                            .icon(icon::FORWARD)
                            .needs(false, "There is nothing after this"),
                    ])
                    .actions([
                        Command::new("new", "New folder").keys(Modifiers::COMMAND, Key::N),
                        Command::new("trash", "Move to trash"),
                    ])
                    .show(ui);
                self.chosen.extend(chosen);
                frame::edges(ui);
            });
            output.textures_delta.clear();
            let window = &output.viewport_output[&egui::ViewportId::ROOT];
            self.told.extend(window.commands.iter().cloned());
            let texts = output.shapes.iter().filter_map(|shape| match &shape.shape {
                egui::Shape::Text(text) => {
                    Some((text.galley.text().to_owned(), text.visual_bounding_rect()))
                }
                _ => None,
            });
            self.texts = texts.collect();
        }

        fn at(&self, text: &str) -> Option<Pos2> {
            let found = self.texts.iter().find(|(shown, _)| shown == text);
            found.map(|(_, at)| at.center())
        }

        fn button(&mut self, at: Pos2, button: PointerButton, pressed: bool) {
            self.frame(vec![
                Event::PointerMoved(at),
                Event::PointerButton {
                    pos: at,
                    button,
                    pressed,
                    modifiers: Modifiers::NONE,
                },
            ]);
        }

        fn click(&mut self, at: Pos2) {
            self.button(at, PointerButton::Primary, true);
            self.button(at, PointerButton::Primary, false);
            self.frame(vec![]);
        }

        fn key(&mut self, key: Key) {
            for pressed in [true, false] {
                self.frame(vec![Event::Key {
                    key,
                    physical_key: None,
                    pressed,
                    repeat: false,
                    modifiers: Modifiers::NONE,
                }]);
            }
            self.frame(vec![]);
        }

        /// The middle of the button for the main menu.
        fn menu(&self) -> Pos2 {
            pos2(
                self.size.x - EDGE - 3.0 * CONTROL - GAP - BUTTON / 2.0,
                HEIGHT / 2.0,
            )
        }
    }

    const BACK: Pos2 = pos2(MARGIN + 17.0, HEIGHT / 2.0);
    const FORWARD: Pos2 = pos2(MARGIN + 17.0 + BUTTON + GAP, HEIGHT / 2.0);

    #[test]
    fn pulling_on_a_button_moves_the_window_and_does_nothing_else() {
        let mut test = Test::new(1000.0);
        let new = test.at("New folder").unwrap();
        for from in [BACK, FORWARD, new, pos2(400.0, 20.0), pos2(985.0, 20.0)] {
            test.button(from, PointerButton::Primary, true);
            test.frame(vec![]);
            assert_eq!(test.told, [], "it only was pressed");
            test.frame(vec![Event::PointerMoved(from + vec2(-12.0, 3.0))]);
            assert_eq!(test.told, [ViewportCommand::StartDrag], "{from}");
            // the desktop keeps the release, so the next pull has to work without it
            test.frame(vec![]);
            test.frame(vec![]);
            assert!(test.chosen.is_empty() && !test.ctx.input(|i| i.pointer.any_down()));
            test.told.clear();
        }
    }

    #[test]
    fn a_click_counts_when_it_ends_on_the_same_button() {
        let mut test = Test::new(1000.0);
        test.click(BACK);
        assert_eq!(test.chosen, ["back"]);
        // also after a long time (S6)
        test.button(BACK, PointerButton::Primary, true);
        for _ in 0..20 {
            test.frame(vec![]);
        }
        test.button(BACK, PointerButton::Primary, false);
        assert_eq!(test.chosen, ["back", "back"]);
        // what is dimmed does nothing (H8)
        test.click(FORWARD);
        assert_eq!(test.chosen.len(), 2);
        assert!(test.told.is_empty());
    }

    #[test]
    fn the_free_area_maximizes_and_has_the_menu_of_the_window() {
        let mut test = Test::new(1000.0);
        let free = pos2(400.0, 20.0);
        for pressed in [true, false, true, false] {
            test.button(free, PointerButton::Primary, pressed);
        }
        assert_eq!(test.told, [ViewportCommand::Maximized(true)]);
        // also on a button, and with the keyboard
        for from in [Some(free), Some(BACK), None] {
            test.told.clear();
            match from {
                Some(from) => {
                    test.button(from, PointerButton::Secondary, true);
                    test.button(from, PointerButton::Secondary, false);
                }
                None => {
                    test.key(Key::Tab);
                    test.key(Key::Menu);
                }
            }
            test.frame(vec![]);
            test.frame(vec![]);
            assert!(test.at("Super+drag").is_some(), "{from:?}");
            let minimize = test.at("Minimize").unwrap();
            test.click(minimize);
            assert_eq!(test.told, [ViewportCommand::Minimized(true)]);
            assert!(test.at("Super+drag").is_none());
        }
        assert!(test.chosen.is_empty());
    }

    #[test]
    fn what_has_no_room_is_at_the_top_of_the_main_menu() {
        let mut test = Test::new(480.0);
        assert!(test.at("Move to trash").is_none());
        test.click(test.menu());
        test.frame(vec![]);
        let trash = test.at("Move to trash").unwrap();
        assert!(trash.y < test.at("Open").unwrap().y);
        test.click(trash);
        assert_eq!(test.chosen, ["trash"]);
        // in a wide window, it isn't there twice
        let mut test = Test::new(1000.0);
        test.click(test.menu());
        test.frame(vec![]);
        let count = |test: &Test, name| test.texts.iter().filter(|text| text.0 == name).count();
        assert_eq!(
            (count(&test, "Move to trash"), count(&test, "Open")),
            (1, 1)
        );
    }

    #[test]
    fn a_menu_bar_follows_the_pointer_only_while_that_moves() {
        let mut test = Test::with_menu_bar(1000.0, &["File", "Edit"]);
        let (file, edit) = (test.at("File").unwrap(), test.at("Edit").unwrap());
        test.click(file);
        assert!(test.at("FILE").is_some());
        test.frame(vec![Event::PointerMoved(edit)]);
        test.frame(vec![]);
        test.frame(vec![]);
        assert!(test.at("EDIT").is_some() && test.at("FILE").is_none());
        // the keyboard opens another one while the pointer rests on this one
        test.key(Key::Escape);
        assert!(test.at("EDIT").is_none());
        // (after "Menu" and "More")
        let id = Id::unique(("kit-menu-bar", 2, "File"));
        test.ctx.memory_mut(|memory| memory.request_focus(id));
        test.frame(vec![]);
        test.key(Key::Enter);
        test.frame(vec![]);
        assert!(test.at("FILE").is_some() && test.at("EDIT").is_none());
        // and nothing opens while a button is down
        test.frame(vec![Event::PointerMoved(edit + vec2(300.0, 200.0))]);
        test.button(edit + vec2(300.0, 200.0), PointerButton::Secondary, true);
        test.frame(vec![Event::PointerMoved(edit)]);
        test.frame(vec![]);
        assert!(test.at("EDIT").is_none());
    }

    #[test]
    fn a_group_can_have_the_name_of_the_one_for_loose_commands() {
        let mut test = Test::with_menu_bar(1000.0, &["Menu"]);
        let named = test.texts.iter().filter(|(shown, _)| shown == "Menu");
        let both: Vec<Pos2> = named.map(|(_, at)| at.center()).collect();
        assert_eq!(both.len(), 2);
        test.click(both[1]);
        assert!(test.at("MENU").is_some() && test.at("Open").is_none());
    }

    #[test]
    fn groups_without_room_are_behind_the_three_dots() {
        const MANY: [&str; 9] = [
            "First", "Second", "Third", "Fourth", "Fifth", "Sixth", "Seventh", "Eighth", "Ninth",
        ];
        let mut test = Test::with_menu_bar(480.0, &MANY);
        // (they end inside of the window)
        let ends = |test: &Test, name: &str| {
            let found = test.texts.iter().find(|(shown, _)| shown == name);
            found.map(|(_, at)| at.right())
        };
        assert!(ends(&test, "First").is_some() && ends(&test, "Ninth").is_none());
        let shown = MANY.iter().filter_map(|name| ends(&test, name));
        assert!(shown.clone().all(|end| end < 480.0));
        let shown = shown.count();
        test.click(test.menu());
        test.frame(vec![]);
        for (n, name) in MANY.iter().enumerate() {
            let count = test.texts.iter().filter(|text| text.0 == *name).count();
            assert_eq!(
                count, 1,
                "{name}, which is number {n} of {shown} in the bar"
            );
        }
        // in a wide window, there are no dots and nothing is missing
        let mut test = Test::with_menu_bar(1400.0, &MANY);
        assert!(MANY.iter().all(|name| test.at(name).is_some()));
        test.click(test.menu());
        test.frame(vec![]);
        assert_eq!(
            test.texts.iter().filter(|text| text.0 == "Ninth").count(),
            1
        );
    }

    #[test]
    fn escape_closes_one_menu_after_the_other_and_gives_the_focus_back() {
        let mut test = Test::new(1000.0);
        // back, forward, two actions, the menu
        for _ in 0..5 {
            test.key(Key::Tab);
        }
        let on_button = test.ctx.memory(|memory| memory.focused());
        test.key(Key::Enter);
        test.key(Key::ArrowDown);
        test.key(Key::ArrowDown);
        test.key(Key::ArrowRight);
        assert!(test.at("Inner").is_some());
        test.key(Key::Escape);
        assert!(test.at("Inner").is_none() && test.at("More").is_some());
        test.key(Key::Escape);
        assert!(test.at("More").is_none());
        assert_eq!(test.ctx.memory(|memory| memory.focused()), on_button);
        // and it can be chosen
        test.key(Key::Enter);
        test.key(Key::ArrowDown);
        test.key(Key::ArrowDown);
        test.key(Key::ArrowRight);
        test.key(Key::Enter);
        assert_eq!(test.chosen, ["inner"]);
        assert!(test.at("More").is_none());
    }

    #[test]
    fn tab_goes_through_the_buttons_and_nothing_else() {
        let mut test = Test::new(1000.0);
        let mut seen = Vec::new();
        // back, forward, two actions, the menu and the window buttons
        for _ in 0..8 {
            test.key(Key::Tab);
            let now = test.ctx.memory(|memory| memory.focused()).unwrap();
            assert!(!seen.contains(&now));
            seen.push(now);
        }
        test.key(Key::Tab);
        let now = test.ctx.memory(|memory| memory.focused());
        assert!(now.is_none() || now == Some(seen[0]), "{now:?}");
    }

    #[test]
    fn keys_work_by_themselves_but_not_instead_of_what_has_the_focus() {
        let mut test = Test::new(1000.0);
        test.key(Key::Enter);
        assert_eq!(test.chosen, ["open"]);
        test.key(Key::Tab);
        test.key(Key::Enter);
        assert_eq!(test.chosen, ["open", "back"]);
        // also those of a button that isn't in the menu, whether it has room or not
        for width in [1000.0, 480.0] {
            let mut test = Test::new(width);
            test.frame(vec![Event::Key {
                key: Key::N,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::COMMAND,
            }]);
            assert_eq!(test.chosen, ["new"], "{width}");
        }
    }

    #[test]
    fn the_focus_goes_back_when_the_desktop_closes_a_menu() {
        let mut test = Test::new(1000.0);
        for _ in 0..5 {
            test.key(Key::Tab);
        }
        let on_button = test.ctx.memory(|memory| memory.focused());
        test.key(Key::Enter);
        test.key(Key::ArrowDown);
        assert_ne!(test.ctx.memory(|memory| memory.focused()), on_button);
        Popup::close_all(&test.ctx);
        test.frame(vec![]);
        test.frame(vec![]);
        assert!(test.at("Open").is_none());
        assert_eq!(test.ctx.memory(|memory| memory.focused()), on_button);
        // also in the frame after an arrow key
        test.key(Key::Enter);
        test.frame(vec![Event::Key {
            key: Key::ArrowDown,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }]);
        Popup::close_all(&test.ctx);
        test.frame(vec![]);
        test.frame(vec![]);
        assert!(test.at("Open").is_none());
        assert_eq!(test.ctx.memory(|memory| memory.focused()), on_button);
    }

    #[test]
    fn a_submenu_stays_closed_after_escape_while_the_pointer_rests() {
        let mut test = Test::new(1000.0);
        test.click(test.menu());
        let more = test.at("More").unwrap();
        test.frame(vec![Event::PointerMoved(more)]);
        for _ in 0..8 {
            test.frame(vec![]);
        }
        assert!(test.at("Inner").is_some());
        // (with its release, which comes later)
        test.key(Key::Escape);
        for _ in 0..8 {
            test.frame(vec![]);
        }
        assert!(test.at("Inner").is_none() && test.at("More").is_some());
    }

    #[test]
    fn the_menu_of_the_window_gives_the_focus_back() {
        let mut test = Test::new(1000.0);
        test.key(Key::Tab);
        let on_button = test.ctx.memory(|memory| memory.focused());
        test.key(Key::Menu);
        assert!(on_button.is_some() && test.at("Super+drag").is_some());
        test.key(Key::ArrowDown);
        let why = "Drag the header bar, or hold Super and drag anywhere in the window";
        assert!(test.at(why).is_some(), "{:?}", test.texts);
        test.key(Key::Escape);
        assert!(test.at("Super+drag").is_none());
        assert_eq!(test.ctx.memory(|memory| memory.focused()), on_button);
    }

    #[test]
    fn the_keyboard_gets_tooltips_too() {
        let mut test = Test::new(1000.0);
        let has = |test: &Test, text: &str| test.texts.iter().any(|(shown, _)| shown == text);
        test.key(Key::Tab);
        assert!(has(&test, "Back"));
        // it also says why it is dimmed
        test.key(Key::Tab);
        assert!(has(&test, "Forward\nThere is nothing after this"));
        test.key(Key::Tab);
        assert!(has(&test, "New folder (Ctrl+N)"), "{:?}", test.texts);
    }
    #[test]
    fn the_edges_resize_the_window_and_leave_the_buttons_alone() {
        use egui::ResizeDirection as D;
        let mut test = Test::new(1000.0);
        for (from, direction) in [
            (pos2(7.0, 300.0), D::West),
            (pos2(993.0, 300.0), D::East),
            (pos2(500.0, 593.0), D::South),
            (pos2(400.0, 4.0), D::North),
            // far along the edge, it is still the corner
            (pos2(980.0, 595.0), D::SouthEast),
            (pos2(995.0, 580.0), D::SouthEast),
            (pos2(20.0, 595.0), D::SouthWest),
            (pos2(5.0, 20.0), D::NorthWest),
        ] {
            test.button(from, PointerButton::Primary, true);
            test.frame(vec![Event::PointerMoved(from + vec2(9.0, 9.0))]);
            let told = std::mem::take(&mut test.told);
            assert_eq!(told, [ViewportCommand::BeginResize(direction)], "{from}");
            test.frame(vec![]);
            test.frame(vec![]);
        }
        // the whole shape of the button to close is free
        for x in [984.0, 990.0, 966.5] {
            test.click(pos2(x, HEIGHT / 2.0));
            let told = std::mem::take(&mut test.told);
            assert_eq!(told, [ViewportCommand::Close], "{x}");
        }
    }

    #[test]
    fn the_menu_bar_has_the_same_menu_and_follows_the_pointer() {
        let in_bar = crate::look::Look {
            menu: MenuPlace::Bar,
            ..Default::default()
        };
        let mut test = Test::new(1000.0);
        crate::look::set_look(&test.ctx, in_bar);
        test.frame(vec![]);
        // (what is in no group has its own)
        let (menu, more) = (test.at("Menu").unwrap(), test.at("More").unwrap());
        // the pointer alone opens nothing (M9)
        test.frame(vec![Event::PointerMoved(more)]);
        test.frame(vec![]);
        assert!(test.at("Inner").is_none());
        test.click(menu);
        test.frame(vec![]);
        assert!(test.at("Open").is_some() && test.at("Inner").is_none());
        test.frame(vec![Event::PointerMoved(more)]);
        test.frame(vec![]);
        test.frame(vec![]);
        assert!(test.at("Open").is_none());
        let inner = test.at("Inner").unwrap();
        test.click(inner);
        assert_eq!(test.chosen, ["inner"]);
        test.key(Key::Enter);
        assert_eq!(test.chosen.last(), Some(&"open"), "the keys still work");

        // what has no room is behind three dots, without the menu (M11)
        let has_dots = |test: &Test| test.at(icon::REST.0).is_some();
        assert!(!has_dots(&test));
        let mut test = Test::new(480.0);
        crate::look::set_look(&test.ctx, in_bar);
        test.frame(vec![]);
        assert!(has_dots(&test) && test.at("Move to trash").is_none());
        test.click(test.menu());
        test.frame(vec![]);
        assert!(test.at("Move to trash").is_some() && test.at("Open").is_none());
    }
}
