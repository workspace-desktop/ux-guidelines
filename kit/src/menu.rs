//! Menus. An app describes them once, as a list of [`Item`]s (M10), and gets back what was chosen.
//! They always open in their full size, also past the edge of the window (M7), which
//! `outside.rs` does.

// The parts that measure a menu and place it are from Filespace
// (https://github.com/workspace-desktop/filespace, commit 62f173e), Apache-2.0. Changed for this
// crate.

use crate::desktop::{Place, Side};
use crate::icon::{self, Icon};
use crate::outside;
use crate::parts::{keep, kept};
use crate::style::{self, accent, dim, mark, off, raised, ring};
use crate::tip::Tip;
use egui::containers::menu::{MenuConfig, MenuState, SubMenu};
use egui::{
    Align2, Color32, Context, Event, EventFilter, FontId, Frame, Id, Key, KeyboardShortcut,
    LayerId, Margin, Modifiers, Order, Popup, PopupCloseBehavior, Pos2, Rect, RectAlign, Response,
    Role, ScrollArea, Sense, SetOpenCommand, StrokeKind, Style, TextStyle, Ui, Vec2, Widget,
    WidgetInfo, pos2, vec2,
};

const MARGIN: i8 = 6;
const PADDING: f32 = 10.0;
const ROW: f32 = 32.0;
/// What can be seen between two rows that are lit. What can be clicked has no gaps.
const APART: f32 = 2.0;
const ICON: f32 = 18.0;
/// Between a menu and the one that opens beside it.
const BESIDE: f32 = 4.0;
/// Between a name and its shortcut.
const BETWEEN: f32 = 28.0;
/// At both ends of the menu bar.
const BAR_MARGIN: f32 = 6.0;

/// Something that the app can do. `C` is what the app calls it.
#[derive(Clone, Debug)]
pub struct Command<C> {
    pub(crate) id: C,
    pub(crate) name: String,
    pub(crate) icon: Option<Icon>,
    shortcut: Option<KeyboardShortcut>,
    says: String,
    pub(crate) checked: Option<bool>,
    is_one_of: bool,
    pub(crate) missing: Option<String>,
    /// A button shows no word, only the icon.
    is_small: bool,
    /// A button opens this. With `true`, it looks like a field with the choice in it.
    pub(crate) opens: Option<(Vec<Item<C>>, bool)>,
}

impl<C> Command<C> {
    pub fn new(id: C, name: impl Into<String>) -> Self {
        Self {
            id,
            name: name.into(),
            icon: None,
            shortcut: None,
            says: String::new(),
            checked: None,
            is_one_of: false,
            missing: None,
            is_small: false,
            opens: None,
        }
    }

    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// The keys that do the same. The menu shows them (M6), and [`shortcuts`] listens to them.
    pub fn keys(mut self, modifiers: Modifiers, key: Key) -> Self {
        self.shortcut = Some(KeyboardShortcut::new(modifiers, key));
        self
    }

    /// Words at the end of the entry, in the place of the keys, such as how many new messages are in a
    /// place of the sidebar.
    pub fn says(mut self, text: impl Into<String>) -> Self {
        self.says = text.into();
        self
    }

    pub(crate) fn at_end(&self) -> &str {
        &self.says
    }

    /// Its button is only the icon, for a few that people know well. The tooltip has the word. (H5, H6)
    pub fn small(mut self) -> Self {
        self.is_small = true;
        self
    }

    /// Its button opens these, as the three dots do. Such a command is only for buttons: the main menu
    /// has the entries themselves somewhere, and doesn't show this one.
    pub fn opens(mut self, items: Vec<Item<C>>) -> Self {
        self.opens = Some((items, false));
        self
    }

    /// The same for one of several choices. Its button looks like a field, with the icon of what is
    /// chosen and a small arrow.
    pub fn chooses(mut self, items: Vec<Item<C>>) -> Self {
        self.opens = Some((items, true));
        self
    }

    /// The word on its button.
    pub(crate) fn label(&self) -> &str {
        if self.is_small { "" } else { &self.name }
    }

    pub(crate) fn is_choice(&self) -> bool {
        matches!(self.opens, Some((_, true)))
    }

    /// Something that is on or off.
    pub fn checked(mut self, on: bool) -> Self {
        self.checked = Some(on);
        self
    }

    /// One of several choices, of which only one is on.
    pub fn one_of(mut self, on: bool) -> Self {
        (self.checked, self.is_one_of) = (Some(on), true);
        self
    }

    /// If the app doesn't have what it needs, it is dimmed and says what is missing, such as
    /// "Choose a file first". (M4, H6)
    pub fn needs(mut self, has: bool, missing: &str) -> Self {
        if !has {
            self.missing = Some(missing.into());
        }
        self
    }

    /// The same for what the app calls it.
    pub(crate) fn map<D>(self, to: impl Fn(C) -> D) -> Command<D> {
        Command {
            id: to(self.id),
            name: self.name,
            icon: self.icon,
            shortcut: self.shortcut,
            says: self.says,
            checked: self.checked,
            is_one_of: self.is_one_of,
            missing: self.missing,
            is_small: self.is_small,
            // (only its button needs them, and that has the one of the app)
            opens: None,
        }
    }

    pub(crate) fn can_run(&self) -> bool {
        self.missing.is_none()
    }

    pub(crate) fn keys_text(&self, ctx: &Context) -> String {
        let keys = self.shortcut.map(|keys| ctx.format_shortcut(&keys));
        keys.unwrap_or_else(|| self.says.clone())
    }

    pub(crate) fn has_keys(&self) -> bool {
        self.shortcut.is_some()
    }

    /// The name, the keys and what is missing.
    pub(crate) fn about(&self, ctx: &Context) -> String {
        let keys = self.keys_text(ctx);
        let mut about = match keys.is_empty() {
            true => self.name.clone(),
            false => format!("{} ({keys})", self.name),
        };
        if let Some(missing) = &self.missing {
            about = format!("{about}\n{missing}");
        }
        about
    }
}

/// An entry of a menu.
#[derive(Clone, Debug)]
pub enum Item<C> {
    Command(Command<C>),
    /// A menu in the menu, with its icon and its name. Only one level deep. (M2)
    Menu(Icon, String, Vec<Item<C>>),
    /// A line between two groups.
    Line,
}

impl<C> From<Command<C>> for Item<C> {
    fn from(command: Command<C>) -> Self {
        Self::Command(command)
    }
}

/// The command whose keys were pressed, if the app can do it now. `buttons` are those of the header
/// bar, which show their keys too.
pub(crate) fn shortcuts<'a, C: Clone + 'a>(
    ctx: &Context,
    items: &'a [Item<C>],
    buttons: impl IntoIterator<Item = &'a Command<C>>,
) -> Option<C> {
    // (a menu has the keyboard for itself)
    if Popup::is_any_open(ctx) {
        return None;
    }
    let (has_focus, types) = (
        ctx.memory(|m| m.focused().is_some()),
        ctx.text_edit_focused(),
    );
    fn all<'a, C>(items: &'a [Item<C>], found: &mut Vec<&'a Command<C>>) {
        for item in items {
            match item {
                Item::Command(command) => found.push(command),
                Item::Menu(_, _, items) => all(items, found),
                Item::Line => {}
            }
        }
    }
    let mut commands = Vec::new();
    all(items, &mut commands);
    commands.extend(buttons);
    // (egui also takes Ctrl+Shift+N for Ctrl+N, so the one with more keys comes first)
    let keys = |command: &&Command<C>| {
        let held = command.shortcut.map(|keys| keys.modifiers);
        held.map_or(0, |held| {
            u8::from(held.shift) + u8::from(held.alt) + u8::from(held.command)
        })
    };
    commands.sort_by_key(|command| std::cmp::Reverse(keys(command)));
    let pressed = commands.into_iter().find(|command| {
        let keys = command.shortcut.as_ref();
        keys.is_some_and(|keys| {
            if is_for_focus(keys, has_focus, types) {
                return false;
            }
            ctx.input_mut(|i| i.consume_shortcut(keys)) || is_clipboard(ctx, keys)
        })
    })?;
    pressed.can_run().then(|| pressed.id.clone())
}

/// Whether what has the keyboard focus needs these keys for itself: Enter and the space bar press it,
/// and a text field also has what people type and edit with.
fn is_for_focus(keys: &KeyboardShortcut, has_focus: bool, types: bool) -> bool {
    use Key::*;
    let (held, key) = (keys.modifiers, keys.logical_key);
    let is_plain = !held.command && !held.ctrl && !held.alt;
    let presses = matches!(key, Enter | Space);
    let moves = matches!(
        key,
        ArrowLeft | ArrowRight | ArrowUp | ArrowDown | Home | End | Backspace | Delete
    );
    let edits = held.command && !held.alt && matches!(key, A | C | V | X | Y | Z);
    let is_function = key >= F1 && key <= F35;
    has_focus && is_plain && presses || types && (is_plain && !is_function || moves || edits)
}

/// Whether these are the keys to cut, copy or paste and were pressed. egui tells about those as
/// events of their own. (Nothing comes for Ctrl+V while the clipboard has no text and no picture.)
fn is_clipboard(ctx: &Context, keys: &KeyboardShortcut) -> bool {
    if keys.modifiers != Modifiers::COMMAND {
        return false;
    }
    let is_it = |event: &Event| match event {
        Event::Cut => keys.logical_key == Key::X,
        Event::Copy => keys.logical_key == Key::C,
        Event::Paste(_) | Event::PasteImage(_) => keys.logical_key == Key::V,
        _ => false,
    };
    ctx.input(|i| i.events.iter().any(is_it))
}

/// The menu for a right click on `item`, or for the menu key or Shift+F10 while it has the focus.
/// Returns what was chosen.
pub fn context<C: Clone>(item: &Response, items: &[Item<C>]) -> Option<C> {
    context_of(item, &[], items)
}

/// The same for `item` and some others that share one menu.
pub(crate) fn context_of<C: Clone>(
    item: &Response,
    others: &[Response],
    items: &[Item<C>],
) -> Option<C> {
    let (ctx, id) = (&item.ctx, Popup::default_response_id(item));
    let mut all = std::iter::once(item).chain(others);
    let is_clicked = all.clone().any(Response::secondary_clicked);
    let is_key = ctx
        .input(|i| i.key_pressed(Key::Menu) || i.modifiers.shift_only() && i.key_pressed(Key::F10));
    let focused = all.find(|item| is_key && item.has_focus());
    // What had the focus, if the keyboard opened it. The menu is beside that, and not where the
    // pointer is, and gives the focus back to it.
    let by = id.with("opened by");
    if is_clicked {
        ctx.data_mut(|d| d.remove::<(Rect, Id)>(by));
    } else if let Some(focused) = focused {
        ctx.data_mut(|d| d.insert_temp(by, (focused.rect, focused.id)));
    }
    let by = ctx.data(|d| d.get_temp::<(Rect, Id)>(by));
    // What had the focus may have kept the arrow keys for itself, and the menu needs them now.
    if let Some((_, opener)) = by
        && (focused.is_some() || Popup::is_id_open(ctx, id))
    {
        ctx.memory_mut(|m| m.set_focus_lock_filter(opener, EventFilter::default()));
    }
    let opens = is_clicked || focused.is_some();
    let mut popup =
        Popup::context_menu(item).open_memory(opens.then_some(SetOpenCommand::Bool(true)));
    if let Some((beside, _)) = by {
        popup = popup.anchor(beside);
    }
    let opener = by.map_or(item.id, |(_, focused)| focused);
    let mut chosen = None;
    show(
        popup,
        Some(opener),
        Side::Below,
        0.0,
        |_| {},
        |ui| {
            chosen = entries(ui, items);
        },
    );
    chosen
}

/// The menu of a button, which opens below it. With `to_left`, the two have the same right edge.
pub fn button<C: Clone>(button: &Response, to_left: bool, items: &[Item<C>]) -> Option<C> {
    const GAP: f32 = 6.0;
    let (align, side) = match to_left {
        true => (RectAlign::BOTTOM_END, Side::BelowEnd),
        false => (RectAlign::BOTTOM_START, Side::Below),
    };
    let popup = Popup::menu(button).align(align).gap(GAP);
    let mut chosen = None;
    show(
        popup,
        Some(button.id),
        side,
        GAP,
        |_| {},
        |ui| {
            chosen = entries(ui, items);
        },
    );
    chosen
}

/// A group of the menu bar: its name, how wide its button is, and what is in it.
pub(crate) struct Group<C> {
    name: String,
    width: f32,
    items: Vec<Item<C>>,
}

/// The groups that have room in a menu bar of this width, and the others. The three dots in the
/// header bar have those. (M11)
pub(crate) fn groups<C: Clone>(
    ui: &Ui,
    items: &[Item<C>],
    width: f32,
) -> (Vec<Group<C>>, Vec<Item<C>>) {
    let font = TextStyle::Button.resolve(ui.style());
    let measure = |name: &str| {
        let text = (ui.painter()).layout_no_wrap(name.into(), font.clone(), Color32::WHITE);
        text.size().x + 2.0 * PADDING
    };
    // What isn't in a group is together in one of its own.
    let is_group = |item: &&Item<C>| matches!(item, Item::Menu(..));
    let loose: Vec<Item<C>> = items.iter().filter(|i| !is_group(i)).cloned().collect();
    let loose = (!loose.is_empty()).then(|| Item::Menu(icon::MENU, "Menu".into(), loose));
    let (mut shown, mut rest) = (Vec::new(), Vec::new());
    let mut room = width - 2.0 * BAR_MARGIN;
    for item in loose.iter().chain(items.iter().filter(is_group)) {
        let Item::Menu(_, name, items) = item else {
            continue;
        };
        let width = measure(name);
        room -= width;
        // (once one of them is gone, the smaller ones after it go too, so that the order stays)
        if room < 0.0 || !rest.is_empty() {
            rest.push(item.clone());
        } else {
            shown.push(Group {
                name: name.clone(),
                width,
                items: items.clone(),
            });
        }
    }
    (shown, rest)
}

/// The main menu as a row in the window, with a button for each group. (M9)
pub(crate) fn bar<C: Clone>(ui: &mut Ui, groups: &[Group<C>]) -> Option<C> {
    let row = ui.max_rect();
    let font = TextStyle::Button.resolve(ui.style());
    let mut x = row.left() + BAR_MARGIN;
    let mut buttons = Vec::new();
    for (at, group) in groups.iter().enumerate() {
        let place = Rect::from_min_size(pos2(x, row.top()), vec2(group.width, row.height()));
        x += group.width;
        let id = Id::unique(("kit-menu-bar", at, &group.name));
        let button = ui.interact(place, id, Sense::click());
        button.widget_info(|| WidgetInfo::labeled(Role::Button, true, &group.name));
        buttons.push((button, group));
    }
    let is_open = |button: &Response| {
        let id = Popup::default_response_id(button);
        Popup::is_id_open(&button.ctx, id)
    };
    // With one of them open, the pointer only has to go to another one. A pointer that only rests
    // there does nothing, or the keyboard couldn't open any other.
    let moves = ui.input(|i| {
        let moved = |event: &Event| matches!(event, Event::PointerMoved(_));
        i.events.iter().any(moved) && !i.pointer.any_down()
    });
    let pointed = buttons.iter().find(|(button, _)| button.hovered());
    if let Some((pointed, _)) = pointed
        && moves
        && !is_open(pointed)
        && !pointed.clicked()
        && buttons.iter().any(|(button, _)| is_open(button))
    {
        Popup::open_id(ui.ctx(), Popup::default_response_id(pointed));
    }
    let mut chosen = None;
    for (at, group) in buttons {
        let (painter, visuals) = (ui.painter(), ui.visuals());
        let (shape, radius) = (at.rect.shrink2(vec2(0.0, 2.0)), style::round(ui.ctx(), 6.0));
        if at.hovered() || is_open(&at) {
            let part = if is_open(&at) { 0.2 } else { 0.13 };
            painter.add(raised(painter, visuals, shape, radius, part));
        }
        if style::has_ring(&at) {
            painter.rect_stroke(shape, radius, ring(visuals), StrokeKind::Inside);
        }
        let (middle, color) = (shape.center(), visuals.text_color());
        painter.text(
            middle,
            Align2::CENTER_CENTER,
            &group.name,
            font.clone(),
            color,
        );
        chosen = chosen.or(button(&at, false, &group.items));
    }
    chosen
}

fn entries<C: Clone>(ui: &mut Ui, items: &[Item<C>]) -> Option<C> {
    let mut chosen = None;
    for item in items {
        match item {
            Item::Line => {
                ui.add(egui::Separator::default().horizontal().spacing(9.0));
            }
            Item::Menu(icon, name, items) => {
                let row = Row {
                    icon: Some(*icon),
                    ..Row::new(name)
                };
                row.submenu(ui, |ui| chosen = chosen.take().or(entries(ui, items)));
            }
            Item::Command(command) if command.opens.is_some() => {}
            Item::Command(command) => {
                let row = Row {
                    icon: command.icon,
                    trailing: command.keys_text(ui.ctx()),
                    checked: command.checked,
                    is_one_of: command.is_one_of,
                    can_run: command.can_run(),
                    ..Row::new(&command.name)
                };
                let row = ui.add(row);
                if row.clicked() && command.can_run() {
                    chosen = Some(command.id.clone());
                    ui.close();
                }
                if let Some(missing) = &command.missing {
                    row.tip(missing);
                }
            }
        }
    }
    chosen
}

fn style(style: &mut Style) {
    egui::containers::menu::menu_style(style);
    style.spacing.menu_margin = Margin::same(MARGIN);
    style.spacing.item_spacing.y = 0.0;
    let line = mark(&style.visuals, 0.25);
    style.visuals.widgets.noninteractive.bg_stroke.color = line;
}

/// What `head` adds stays there when the rest scrolls. Returns the size of the menu if nothing is in
/// its way.
fn contents(ui: &mut Ui, head: impl FnOnce(&mut Ui), add: impl FnOnce(&mut Ui)) -> Vec2 {
    let around = Frame::menu(ui.style()).total_margin().sum();
    let height = (ui.ctx().content_rect().height() - around.y).max(0.0);
    ui.set_max_height(height);
    // (its size is only known after what is in it)
    let light = ui.painter().add(egui::Shape::Noop);
    let top = ui.cursor().top();
    head(ui);
    let above = ui.cursor().top() - top;
    let height = (height - above).max(0.0);
    let scrolled = ScrollArea::vertical().max_height(height).show(ui, add);
    let (visuals, shape) = (ui.visuals(), ui.min_rect().expand(MARGIN.into()));
    let radius = visuals.menu_corner_radius;
    ui.painter()
        .set(light, raised(ui.painter(), visuals, shape, radius, 0.06));
    let rows = scrolled.content_size;
    if ui.is_sizing_pass() {
        // (one pixel more, as the menu and what scrolls in it are rounded on their own)
        let mut width = rows.x.ceil() + 1.0 / ui.pixels_per_point();
        if rows.y > height {
            width += ui.spacing().scroll.allocated_width();
        }
        ui.set_min_width(width);
    }
    around + vec2(ui.min_rect().width(), above + rows.y)
}

/// A menu with these rows in it.
#[cfg(test)]
pub(crate) fn popup(popup: Popup<'_>, add: impl FnOnce(&mut Ui)) {
    show(popup, None, Side::Below, 0.0, |_| {}, add);
}

pub(crate) fn show(
    popup: Popup<'_>,
    opener: Option<Id>,
    side: Side,
    gap: f32,
    head: impl FnOnce(&mut Ui),
    add: impl FnOnce(&mut Ui),
) {
    let (ctx, id, anchor) = (popup.ctx().clone(), popup.get_id(), popup.get_anchor());
    let layer = LayerId::new(Order::Foreground, id);
    let show = || {
        let shown = popup
            .style(style)
            // (a click on a dimmed entry or a line does nothing)
            .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
            .show(|ui| contents(ui, head, add));
        // The focus goes back to where it was. (K7) egui forgets it with Escape, so what counts is
        // what had it in the frame before.
        let had_focus = id.with("had focus");
        let focused = ctx.memory(|memory| memory.focused());
        let stays = shown
            .as_ref()
            .is_some_and(|shown| !shown.response.should_close());
        if stays {
            ctx.data_mut(|d| d.insert_temp(had_focus, focused));
            return Some(shown?.inner);
        }
        if shown.is_some() {
            // (so that the same Escape doesn't also close a dialog)
            ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
        }
        // (an arrow key only moves it after the menu was drawn)
        let is_in_menu = |now: Id| {
            ctx.read_response(now)
                .is_some_and(|it| it.layer_id == layer)
        };
        if let Some(Some(had)) = ctx.data_mut(|d| d.remove_temp::<Option<Id>>(had_focus))
            && let Some(opener) = opener
            // (the desktop can close a menu too, and then something else may have it already)
            && (shown.is_some() || focused.is_none_or(|now| now == had || is_in_menu(now)) && !Popup::is_any_open(&ctx))
        {
            ctx.memory_mut(|memory| memory.request_focus(opener));
        }
        Some(shown?.inner)
    };
    // (where the pointer was is only known now)
    let place = |size| {
        Some(Place {
            beside: anchor.rect(id, &ctx)?,
            side,
            gap,
            size,
        })
    };
    outside::show(&ctx, layer, None, show, place);
}

/// One line of a menu.
pub(crate) struct Row {
    icon: Option<Icon>,
    name: String,
    trailing: String,
    checked: Option<bool>,
    is_one_of: bool,
    can_run: bool,
}

impl Row {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            icon: None,
            name: name.into(),
            trailing: String::new(),
            checked: None,
            is_one_of: false,
            can_run: true,
        }
    }

    /// One of several choices.
    pub fn one_of(mut self, on: bool) -> Self {
        (self.checked, self.is_one_of) = (Some(on), true);
        self
    }

    /// An entry that opens a menu beside it. (M8, M13)
    pub fn submenu(self, ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
        let response = self.paint(ui, true);
        let id = SubMenu::id_from_widget_id(response.id);
        // (as `SubMenu` does it)
        let around = Frame::menu(ui.style()).total_margin().sum();
        let place = |size| {
            Some(Place {
                beside: response.interact_rect.expand2(vec2(0.0, around.y / 2.0)),
                side: Side::Right,
                gap: around.x / 2.0 + BESIDE,
                size,
            })
        };
        // Escape only closes this one, and not the menu that it is in. (M13) It doesn't open again
        // because the pointer still rests on its entry.
        let rests = id.with("rests");
        let is_open = MenuState::from_ui(ui, |state, _| state.open_item == Some(id));
        if is_open && ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            MenuState::from_ui(ui, |state, _| state.open_item = None);
            response.request_focus();
            ui.data_mut(|d| d.insert_temp(rests, true));
        } else if ui.input(|i| {
            // (Escape is let go of in a later frame)
            let is_new = |event: &Event| !matches!(event, Event::Key { pressed: false, .. });
            i.events.iter().any(is_new)
        }) {
            ui.data_mut(|d| d.remove::<bool>(rests));
        }
        if ui.data(|d| d.get_temp::<bool>(rests)).is_some() {
            return;
        }
        let show = || {
            let config = MenuConfig::find(ui).submenu_gap(BESIDE);
            let shown = SubMenu::new()
                .config(config)
                .show(ui, &response, |ui| contents(ui, |_| {}, add));
            shown.map(|menu| menu.inner)
        };
        let layer = LayerId::new(Order::Foreground, id);
        outside::show(ui.ctx(), layer, Some(ui.layer_id()), show, place);
    }

    fn paint(self, ui: &mut Ui, has_menu: bool) -> Response {
        let visuals = ui.visuals().clone();
        let font = TextStyle::Button.resolve(ui.style());
        let painter = ui.painter().clone();
        let text = |text: &str, font: &FontId, color| {
            painter.layout_no_wrap(text.to_owned(), font.clone(), color)
        };
        // (the color is only known after the pointer is)
        let name = text(&self.name, &font, Color32::PLACEHOLDER);
        let trailing = text(&self.trailing, &font, Color32::PLACEHOLDER);
        let has_trailing = has_menu || !self.trailing.is_empty();
        let end = if has_menu { ICON } else { trailing.size().x };
        let least =
            3.0 * PADDING + ICON + name.size().x + if has_trailing { BETWEEN + end } else { 0.0 };
        let width = match ui.is_sizing_pass() {
            true => least,
            false => least.max(ui.available_width()),
        };
        let (rect, item) = ui.allocate_exact_size(vec2(width, ROW), Sense::click());
        let role = match self.checked {
            Some(_) if self.is_one_of => Role::MenuItemRadio,
            Some(_) => Role::MenuItemCheckBox,
            None => Role::MenuItem,
        };
        item.widget_info(|| WidgetInfo {
            enabled: self.can_run,
            selected: self.checked,
            label: Some(self.name.clone()),
            ..WidgetInfo::new(role)
        });
        let id = SubMenu::id_from_widget_id(item.id);
        let is_open = has_menu && MenuState::from_ui(ui, |state, _| state.open_item == Some(id));
        let radius = style::round(ui.ctx(), 7.0);
        let is_lit = is_lit(ui, &item, is_open) && (self.can_run || is_open);
        let shape = rect.shrink2(vec2(0.0, APART / 2.0));
        // On the brighter back of a lit row, only the color of the text can be read well. (C3)
        let (color, weak, on_color) = match (self.can_run, is_lit) {
            (true, true) => [visuals.text_color(); 3].into(),
            (true, false) => (visuals.text_color(), dim(&visuals), accent(&visuals)),
            (false, _) => [off(&visuals); 3].into(),
        };
        if is_lit {
            let part = if item.is_pointer_button_down_on() {
                0.24
            } else {
                0.16
            };
            painter.add(raised(&painter, &visuals, shape, radius, part));
        }
        if style::has_ring(&item) {
            painter.rect_stroke(shape, radius, ring(&visuals), StrokeKind::Inside);
            if item.gained_focus() {
                item.scroll_to_me(None);
            }
        }
        let middle = rect.center().y;
        let slot = |x| Rect::from_center_size(pos2(x + ICON / 2.0, middle), Vec2::splat(ICON));
        let (on, off) = match self.is_one_of {
            true => (icon::CHOSEN, icon::NOT_CHOSEN),
            false => (icon::ON, icon::OFF),
        };
        let (icon, paint) = match self.checked {
            Some(true) => (Some(on), on_color),
            Some(false) => (Some(off), weak),
            None => (self.icon, color),
        };
        if let Some(icon) = icon {
            icon.paint(&painter, slot(rect.left() + PADDING), ICON, paint);
        }
        let at = pos2(rect.left() + 2.0 * PADDING + ICON, middle);
        let at = Align2::LEFT_CENTER.anchor_size(at, name.size());
        painter.galley(at.min, name, color);
        if has_menu {
            let slot = slot(rect.right() - PADDING - ICON);
            icon::MORE.paint(&painter, slot, ICON, weak);
        } else {
            let at = pos2(rect.right() - PADDING, middle);
            let at = Align2::RIGHT_CENTER.anchor_size(at, trailing.size());
            painter.galley(at.min, trailing, weak);
        }
        item
    }
}

/// Only one row of a menu is lit. That is the one with the keyboard, and the pointer takes that along.
/// Without the keyboard, it is the one below the pointer, or else the one whose menu is open.
fn is_lit(ui: &Ui, item: &Response, is_open: bool) -> bool {
    let (ctx, mark) = (ui.ctx(), |id: Id| id.with("is a row"));
    keep(ctx, mark(item.id), ());
    let focused = ctx.memory(|memory| memory.focused());
    if focused.is_some_and(|id| kept::<()>(ctx, mark(id)).is_some()) {
        let moves = |event: &Event| matches!(event, Event::PointerMoved(_));
        if item.hovered() && !item.has_focus() && ui.input(|i| i.events.iter().any(moves)) {
            item.request_focus();
            // (the row that had it may be drawn already)
            ctx.request_repaint();
            return false;
        }
        return focused == Some(item.id) || is_open;
    }
    let is_on_another = |at: Pos2| {
        !item.rect.y_range().contains(at.y) && ctx.layer_id_at(at) == Some(item.layer_id)
    };
    let pointer = ui.input(|i| i.pointer.hover_pos());
    item.hovered() || is_open && !pointer.is_some_and(is_on_another)
}

impl Widget for Row {
    fn ui(self, ui: &mut Ui) -> Response {
        self.paint(ui, false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::RawInput;

    #[test]
    fn keys_run_what_they_belong_to_and_only_if_it_can_run() {
        let ctrl = Modifiers::COMMAND;
        let items = [
            Command::new("window", "New window")
                .keys(ctrl, Key::N)
                .into(),
            Item::Menu(
                icon::TOOLS,
                "More".into(),
                vec![
                    Item::Line,
                    Command::new("folder", "New folder")
                        .keys(ctrl | Modifiers::SHIFT, Key::N)
                        .into(),
                    Command::new("trash", "Move to trash")
                        .keys(Modifiers::NONE, Key::Delete)
                        .needs(false, "Choose a file first")
                        .into(),
                ],
            ),
        ];
        let ctx = Context::default();
        let mut text = String::new();
        let mut press = |modifiers, key, types: bool| {
            let input = RawInput {
                events: vec![Event::Key {
                    key,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers,
                }],
                ..Default::default()
            };
            let mut found = None;
            let mut output = ctx.run_ui(input, |ui| {
                let field = ui.text_edit_singleline(&mut text);
                match types {
                    true => field.request_focus(),
                    false => field.surrender_focus(),
                }
                found = shortcuts(ui.ctx(), &items, []);
            });
            output.textures_delta.clear();
            found
        };
        assert_eq!(press(ctrl, Key::N, false), Some("window"));
        let both = ctrl | Modifiers::SHIFT;
        assert_eq!(press(both, Key::N, false), Some("folder"));
        assert_eq!(press(Modifiers::NONE, Key::Delete, false), None);
        assert_eq!(press(Modifiers::NONE, Key::N, false), None);
        press(Modifiers::NONE, Key::A, true);
        assert_eq!(press(ctrl, Key::N, true), Some("window"));
    }

    #[test]
    fn only_one_row_is_lit() {
        let ctx = Context::default();
        let row = |n: usize| Rect::from_min_size(pos2(0.0, n as f32 * ROW), vec2(200.0, ROW));
        // The menu of the first row is open. The second one gets the keyboard at the end.
        let lit = |event: Option<Event>, focus: bool| {
            let mut lit = Vec::new();
            for event in [event, None] {
                let input = RawInput {
                    events: event.into_iter().collect(),
                    ..Default::default()
                };
                lit.clear();
                let mut output = ctx.run_ui(input, |ui| {
                    lit.clear();
                    for n in 0..4 {
                        let item = ui.interact(row(n), Id::unique(n), Sense::click());
                        if focus && n == 1 {
                            item.request_focus();
                        }
                        if is_lit(ui, &item, n == 0) {
                            lit.push(n);
                        }
                    }
                });
                output.textures_delta.clear();
            }
            lit
        };
        assert_eq!(lit(None, false), [0]);
        // on each side of a border, and right on it
        for (y, now) in [(-0.1, 1), (0.1, 2)] {
            let at = Event::PointerMoved(pos2(50.0, 2.0 * ROW + y));
            assert_eq!(lit(Some(at), false), [now], "{y}");
        }
        let at = Event::PointerMoved(pos2(50.0, 2.0 * ROW));
        assert_eq!(lit(Some(at), false).len(), 1);
        // beside its menu, the one that is open stays lit
        let beside = Event::PointerMoved(pos2(300.0, 10.0));
        assert_eq!(lit(Some(beside), false), [0]);
        // the pointer takes the keyboard along, and a pointer that rests doesn't
        let at = Event::PointerMoved(pos2(50.0, 3.5 * ROW));
        assert_eq!(lit(Some(at), false), [3]);
        assert!(lit(None, true).contains(&1));
        assert!(!lit(None, false).contains(&3));
        let at = Event::PointerMoved(pos2(51.0, 3.5 * ROW));
        assert!(lit(Some(at), false).contains(&3));
    }

    #[test]
    fn the_clipboard_keys_run_their_commands() {
        let ctrl = Modifiers::COMMAND;
        let items = [
            Command::new("cut", "Cut").keys(ctrl, Key::X).into(),
            Command::new("copy", "Copy").keys(ctrl, Key::C).into(),
            Command::new("paste", "Paste").keys(ctrl, Key::V).into(),
        ];
        let ctx = Context::default();
        let run = |event| {
            let input = RawInput {
                events: vec![event],
                ..Default::default()
            };
            let mut found = None;
            let mut output = ctx.run_ui(input, |ui| found = shortcuts(ui.ctx(), &items, []));
            output.textures_delta.clear();
            found
        };
        assert_eq!(run(Event::Cut), Some("cut"));
        assert_eq!(run(Event::Copy), Some("copy"));
        assert_eq!(run(Event::Paste("a".into())), Some("paste"));
        assert_eq!(run(Event::PointerGone), None);
    }

    #[test]
    fn what_has_the_focus_keeps_the_keys_that_it_needs() {
        let keys = |modifiers, key, types| {
            is_for_focus(&KeyboardShortcut::new(modifiers, key), true, types)
        };
        let (none, ctrl) = (Modifiers::NONE, Modifiers::COMMAND);
        for types in [true, false] {
            assert!(keys(none, Key::Enter, types) && keys(none, Key::Space, types));
            assert!(!keys(none, Key::F5, types) && !keys(ctrl, Key::S, types));
            assert!(!keys(Modifiers::ALT, Key::Enter, types));
            for (held, key) in [
                (none, Key::Delete),
                (Modifiers::SHIFT, Key::A),
                (ctrl, Key::C),
                (ctrl | Modifiers::SHIFT, Key::Z),
                (Modifiers::ALT, Key::ArrowLeft),
            ] {
                assert_eq!(keys(held, key, types), types, "{held:?} {key:?}");
            }
        }
        let enter = KeyboardShortcut::new(none, Key::Enter);
        assert!(!is_for_focus(&enter, false, false));
    }
}
