//! Menus. An app describes them once, as a list of [`Item`]s (M10), and gets back what was chosen.
//! They always open in their full size, also past the edge of the window (M7), which
//! `outside.rs` does.

// The parts that measure a menu and place it are from Filespace
// (https://github.com/workspace-desktop/filespace, commit 62f173e), Apache-2.0. Changed for this
// crate.

use crate::desktop::{Place, Side};
use crate::icon::{self, Icon};
use crate::outside;
use crate::style::{self, accent, dim, mark, off, raised, ring};
use crate::tip::Tip;
use egui::containers::menu::{MenuState, SubMenu};
use egui::{
    Align2, Context, Event, FontId, Frame, Id, Key, KeyboardShortcut, LayerId, Margin, Modifiers,
    Order, Popup, PopupCloseBehavior, Rect, RectAlign, Response, Role, ScrollArea, Sense,
    SetOpenCommand, StrokeKind, Style, TextStyle, Ui, Vec2, Widget, WidgetInfo, pos2, vec2,
};

const MARGIN: i8 = 6;
const PADDING: f32 = 10.0;
const ROW: f32 = 32.0;
const ICON: f32 = 18.0;
/// Between a name and its shortcut.
const BETWEEN: f32 = 28.0;

/// Something that the app can do. `C` is what the app calls it.
#[derive(Clone, Debug)]
pub struct Command<C> {
    pub(crate) id: C,
    pub(crate) name: String,
    pub(crate) icon: Option<Icon>,
    shortcut: Option<KeyboardShortcut>,
    says: String,
    checked: Option<bool>,
    is_one_of: bool,
    missing: Option<String>,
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

    /// Another text in the place of the keys.
    pub(crate) fn says(mut self, text: &str) -> Self {
        self.says = text.into();
        self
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

    pub(crate) fn can_run(&self) -> bool {
        self.missing.is_none()
    }

    fn keys_text(&self, ctx: &Context) -> String {
        let keys = self.shortcut.map(|keys| ctx.format_shortcut(&keys));
        keys.unwrap_or_else(|| self.says.clone())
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

/// The command whose keys were pressed, if the app can do it now.
pub(crate) fn shortcuts<C: Clone>(ctx: &Context, items: &[Item<C>]) -> Option<C> {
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
    let opens = is_clicked || focused.is_some();
    let mut popup =
        Popup::context_menu(item).open_memory(opens.then_some(SetOpenCommand::Bool(true)));
    if let Some((beside, _)) = by {
        popup = popup.anchor(beside);
    }
    let opener = by.map_or(item.id, |(_, focused)| focused);
    let mut chosen = None;
    show(popup, Some(opener), Side::Below, 0.0, |ui| {
        chosen = entries(ui, items);
    });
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
    show(popup, Some(button.id), side, GAP, |ui| {
        chosen = entries(ui, items);
    });
    chosen
}

/// The main menu as a row in the window, with a button for each group. (M9)
pub(crate) fn bar<C: Clone>(ui: &mut Ui, items: &[Item<C>]) -> Option<C> {
    // What isn't in a group is together in one of its own.
    let is_group = |item: &&Item<C>| matches!(item, Item::Menu(..));
    let loose: Vec<Item<C>> = items.iter().filter(|i| !is_group(i)).cloned().collect();
    let groups = items.iter().filter_map(|item| match item {
        Item::Menu(_, name, items) => Some((name.as_str(), items.as_slice())),
        _ => None,
    });
    let loose = (!loose.is_empty()).then_some(("Menu", loose.as_slice()));
    let row = ui.max_rect();
    let font = TextStyle::Button.resolve(ui.style());
    let mut x = row.left() + 6.0;
    let mut buttons = Vec::new();
    for (name, items) in loose.into_iter().chain(groups) {
        let color = ui.visuals().text_color();
        let text = ui
            .painter()
            .layout_no_wrap(name.into(), font.clone(), color);
        let size = vec2(text.size().x + 2.0 * PADDING, row.height());
        let place = Rect::from_min_size(pos2(x, row.top()), size);
        x += size.x;
        let button = ui.interact(place, Id::unique(("kit-menu-bar", name)), Sense::click());
        button.widget_info(|| WidgetInfo::labeled(Role::Button, true, name));
        buttons.push((button, text, items));
    }
    let is_open = |button: &Response| {
        let id = Popup::default_response_id(button);
        Popup::is_id_open(&button.ctx, id)
    };
    // With one of them open, the pointer only has to go to another one.
    let pointed = buttons.iter().find(|(button, ..)| button.hovered());
    if let Some((pointed, ..)) = pointed
        && !is_open(pointed)
        && !pointed.clicked()
        && buttons.iter().any(|(button, ..)| is_open(button))
    {
        Popup::open_id(ui.ctx(), Popup::default_response_id(pointed));
    }
    let mut chosen = None;
    for (at, text, items) in buttons {
        let (painter, visuals) = (ui.painter(), ui.visuals());
        let (shape, radius) = (at.rect.shrink2(vec2(0.0, 2.0)), style::round(ui.ctx(), 6.0));
        if at.hovered() || is_open(&at) {
            let part = if is_open(&at) { 0.2 } else { 0.13 };
            painter.add(raised(painter, visuals, shape, radius, part));
        }
        if at.has_focus() {
            painter.rect_stroke(shape, radius, ring(visuals), StrokeKind::Inside);
        }
        let place = Align2::CENTER_CENTER.anchor_size(shape.center(), text.size());
        painter.galley(place.min, text, visuals.text_color());
        chosen = chosen.or(button(&at, false, items));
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

/// Returns the size of the menu if nothing is in its way.
fn contents(ui: &mut Ui, add: impl FnOnce(&mut Ui)) -> Vec2 {
    let around = Frame::menu(ui.style()).total_margin().sum();
    let height = (ui.ctx().content_rect().height() - around.y).max(0.0);
    ui.set_max_height(height);
    // (its size is only known after what is in it)
    let light = ui.painter().add(egui::Shape::Noop);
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
    around + vec2(ui.min_rect().width(), rows.y)
}

/// A menu with these rows in it.
#[cfg(test)]
pub(crate) fn popup(popup: Popup<'_>, add: impl FnOnce(&mut Ui)) {
    show(popup, None, Side::Below, 0.0, add);
}

fn show(popup: Popup<'_>, opener: Option<Id>, side: Side, gap: f32, add: impl FnOnce(&mut Ui)) {
    let (ctx, id, anchor) = (popup.ctx().clone(), popup.get_id(), popup.get_anchor());
    let layer = LayerId::new(Order::Foreground, id);
    let show = || {
        let shown = popup
            .style(style)
            // (a click on a dimmed entry or a line does nothing)
            .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
            .show(|ui| contents(ui, add))?;
        // The focus goes back to where it was. (K7) egui forgets it with Escape, so what counts is
        // whether anything had it in the frame before.
        let had_focus = id.with("had focus");
        if !shown.response.should_close() {
            let has_focus = ctx.memory(|memory| memory.focused().is_some());
            ctx.data_mut(|d| d.insert_temp(had_focus, has_focus));
        } else if ctx.data_mut(|d| d.remove_temp(had_focus)) == Some(true)
            && let Some(opener) = opener
        {
            ctx.memory_mut(|memory| memory.request_focus(opener));
        }
        Some(shown.inner)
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
                // They touch: on a window between them, the pointer could give that the keyboard.
                // (The room is up to two points wider than what is in it.)
                gap: around.x / 2.0 - 2.0,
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
        } else if ui.input(|i| !i.events.is_empty()) {
            ui.data_mut(|d| d.remove::<bool>(rests));
        }
        if ui.data(|d| d.get_temp::<bool>(rests)).is_some() {
            return;
        }
        let show = || {
            let shown = SubMenu::new().show(ui, &response, |ui| contents(ui, add));
            shown.map(|menu| menu.inner)
        };
        let layer = LayerId::new(Order::Foreground, id);
        outside::show(ui.ctx(), layer, Some(ui.layer_id()), show, place);
    }

    fn paint(self, ui: &mut Ui, has_menu: bool) -> Response {
        let visuals = ui.visuals().clone();
        let (color, weak) = match self.can_run {
            true => (visuals.text_color(), dim(&visuals)),
            false => (off(&visuals), off(&visuals)),
        };
        let font = TextStyle::Button.resolve(ui.style());
        let painter = ui.painter().clone();
        let text = |text: &str, font: &FontId, color| {
            painter.layout_no_wrap(text.to_owned(), font.clone(), color)
        };
        let name = text(&self.name, &font, color);
        let trailing = text(&self.trailing, &font, weak);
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
        if (item.hovered() || item.has_focus()) && self.can_run || is_open {
            let part = if item.is_pointer_button_down_on() {
                0.24
            } else {
                0.16
            };
            painter.add(raised(&painter, &visuals, rect, radius, part));
        }
        if item.has_focus() {
            painter.rect_stroke(rect, radius, ring(&visuals), StrokeKind::Inside);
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
            Some(true) if self.can_run => (Some(on), accent(&visuals)),
            Some(true) => (Some(on), color),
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
                found = shortcuts(ui.ctx(), &items);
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
            let mut output = ctx.run_ui(input, |ui| found = shortcuts(ui.ctx(), &items));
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
