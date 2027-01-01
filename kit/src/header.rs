//! The header bar: the top row of a window, with what people use most and the window buttons.
//!
//! The order of its parts is always the same (H3), and so is the way in which it gives up space in
//! a narrow window (H14). An app only says what is in it.

use crate::frame::{self, CONTROL, Side};
use crate::icon::{self, Icon};
use crate::menu::{self, Command, Item};
use crate::style::{dim, mark, off, ring};
use crate::tip::Tip;
use egui::{
    Align2, Frame, Id, Panel, Popup, Rect, Response, Role, Sense, StrokeKind, TextStyle, Ui,
    WidgetInfo, pos2, vec2,
};

/// How high the bar and its buttons are. (H4)
pub const HEIGHT: f32 = 42.0;
pub const BUTTON: f32 = 34.0;
/// There is always a free area of this width to grab the window. (H9)
const GRAB: f32 = 48.0;
/// How narrow the title gets before anything leaves. It has all the room that is left.
const TITLE: f32 = 120.0;
const GAP: f32 = 4.0;
const MARGIN: f32 = 6.0;

pub struct Header<'a, C> {
    title: &'a str,
    nav: Vec<Command<C>>,
    actions: Vec<Command<C>>,
    menu: &'a [Item<C>],
    side: Side,
}

/// A part of the bar, with its place.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Part {
    /// Back, forward or up.
    Nav(usize),
    Title,
    Grab,
    Action(usize),
    Menu,
    Controls,
}

/// Where everything is in a bar of this width, and which parts went to the main menu.
struct Plan {
    parts: Vec<(Part, f32, f32)>,
    moved: Vec<Part>,
}

/// `nav` says which of those buttons is the one for forward, the only one that may leave.
fn plan(width: f32, nav: &[bool], actions: &[f32], side: Side) -> Plan {
    let sum = |widths: &[f32]| widths.iter().map(|width| width + GAP).sum::<f32>();
    let fixed = |nav: usize| {
        // (a margin at the one end, the window buttons at the other)
        MARGIN + nav as f32 * (BUTTON + GAP) + GRAB + GAP + BUTTON + GAP + 3.0 * CONTROL + GAP
    };
    let room = width - fixed(nav.len());
    // Actions leave before the title gets even narrower, the last one first.
    let fits = |count: &usize| sum(&actions[..*count]) + TITLE <= room;
    let shown = (0..=actions.len()).rev().find(fits);
    let mut moved: Vec<Part> = (shown.unwrap_or(0)..actions.len())
        .map(Part::Action)
        .collect();
    let mut start: Vec<Part> = (0..nav.len()).map(Part::Nav).collect();
    if shown.is_none() {
        let leaves = |part: &Part| matches!(part, Part::Nav(n) if nav[*n]);
        moved.extend(start.extract_if(.., |part| leaves(part)));
    }
    let shown = shown.unwrap_or(0);
    let room = width - fixed(start.len()) - sum(&actions[..shown]);
    let size = |part: &Part| match part {
        Part::Nav(_) | Part::Menu => BUTTON,
        Part::Title => room.max(0.0),
        Part::Grab => GRAB,
        Part::Action(n) => actions[*n],
        Part::Controls => 3.0 * CONTROL,
    };
    let middle = (0..shown).map(Part::Action);
    let (order, from): (Vec<Part>, f32) = match side {
        Side::Right => (
            (start.into_iter())
                .chain([Part::Title, Part::Grab])
                .chain(middle)
                .chain([Part::Menu, Part::Controls])
                .collect(),
            MARGIN,
        ),
        // Mirrored, but what reads from left to right and the arrows stay as they are. (H19)
        Side::Left => (
            [Part::Controls, Part::Menu]
                .into_iter()
                .chain(middle.rev())
                .chain([Part::Title, Part::Grab])
                .chain(start)
                .collect(),
            0.0,
        ),
    };
    let mut x = from;
    let parts = order.into_iter().map(|part| {
        let (at, width) = (x, size(&part));
        x += width + GAP;
        (part, at, width)
    });
    Plan {
        parts: parts.collect(),
        moved,
    }
}

impl<'a, C: Clone> Header<'a, C> {
    /// `title` is the name of the open page or file, not that of the app (H7). `menu` is the main
    /// menu, with every command of the app. (M1) The keys of all commands in it work by themselves.
    pub fn new(title: &'a str, menu: &'a [Item<C>]) -> Self {
        Self {
            title,
            nav: Vec::new(),
            actions: Vec::new(),
            menu,
            side: Side::default(),
        }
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

    pub fn side(mut self, side: Side) -> Self {
        self.side = side;
        self
    }

    /// Returns what was clicked, or chosen in the main menu, or whose keys were pressed.
    pub fn show(self, ui: &mut Ui) -> Option<C> {
        let panel = Panel::top("kit-header")
            .exact_size(HEIGHT)
            .show_separator_line(false)
            .frame(Frame::NONE);
        panel.show(ui, |ui| self.bar(ui)).inner
    }

    fn bar(self, ui: &mut Ui) -> Option<C> {
        let bar = ui.max_rect();
        let visuals = ui.visuals().clone();
        ui.painter().rect_filled(bar, 0.0, mark(&visuals, 0.11));
        let line = egui::Stroke::new(1.0, mark(&visuals, 0.25));
        ui.painter().hline(bar.x_range(), bar.bottom() - 0.5, line);
        // Everything that isn't something else moves the window, also the gaps. (H10)
        // (not with the Tab key: there is nothing in it)
        let sense = Sense::CLICK | Sense::DRAG;
        let free = ui.interact(bar, Id::unique("kit-bar"), sense);
        frame::grab_area(&free);

        let font = TextStyle::Button.resolve(ui.style());
        let measure = |action: &Command<C>| {
            let name = action.name.clone();
            let text = ui
                .painter()
                .layout_no_wrap(name, font.clone(), visuals.text_color());
            let icon = if action.icon.is_some() {
                18.0 + 6.0
            } else {
                0.0
            };
            (text.size().x + icon + 18.0).ceil()
        };
        let widths: Vec<f32> = self.actions.iter().map(measure).collect();
        let is_forward = |command: &Command<C>| command.icon == Some(icon::FORWARD);
        let nav: Vec<bool> = self.nav.iter().map(is_forward).collect();
        let plan = plan(bar.width(), &nav, &widths, self.side);

        let (mut chosen, mut items) = (None, Vec::new());
        // The order on the screen is also that of the Tab key. (K5)
        for (part, x, width) in &plan.parts {
            let corner = bar.min + vec2(*x, 0.0);
            let place = Rect::from_min_size(corner, vec2(*width, bar.height()));
            let item = match part {
                Part::Grab => continue,
                Part::Title => {
                    self.title(ui, place);
                    continue;
                }
                Part::Controls => {
                    items.extend(frame::controls(ui, place, self.side));
                    continue;
                }
                Part::Menu => {
                    let item = button(ui, place, "menu", Some(icon::MENU), "", true);
                    item.widget_info(|| WidgetInfo::labeled(Role::Button, true, "Main menu"));
                    chosen = chosen.or(self.main_menu(&item, &plan.moved));
                    // (the menu is where the tooltip would be)
                    let tip = if Popup::is_any_open(ui.ctx()) {
                        ""
                    } else {
                        "Main menu"
                    };
                    item.tip(tip)
                }
                Part::Nav(n) | Part::Action(n) => {
                    let (command, name) = match part {
                        Part::Nav(_) => (&self.nav[*n], ""),
                        _ => (&self.actions[*n], self.actions[*n].name.as_str()),
                    };
                    let (can_run, id) = (command.can_run(), (name.is_empty(), *n));
                    let item = button(ui, place, id, command.icon, name, can_run);
                    item.widget_info(|| WidgetInfo::labeled(Role::Button, can_run, &command.name));
                    if item.clicked() && can_run {
                        chosen = Some(command.id.clone());
                    }
                    item.tip(command.about(ui.ctx()))
                }
            };
            frame::moves_window(&item);
            items.push(item);
        }
        frame::window_menu(&free, &items);
        chosen.or_else(|| menu::shortcuts(ui.ctx(), self.menu))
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
    fn main_menu(&self, button: &Response, moved: &[Part]) -> Option<C> {
        let moved = moved.iter().filter_map(|part| match part {
            Part::Nav(n) => Some(self.nav[*n].clone()),
            Part::Action(n) => Some(self.actions[*n].clone()),
            _ => None,
        });
        let mut items: Vec<Item<C>> = moved.map(Item::Command).collect();
        if !items.is_empty() {
            items.push(Item::Line);
        }
        items.extend(self.menu.iter().cloned());
        menu::button(button, self.side == Side::Right, &items)
    }
}

/// A button of the bar. One that can't be used stays in its place and can still be reached with the
/// Tab key. (H8, H6)
fn button(
    ui: &Ui,
    place: Rect,
    id: impl std::hash::Hash + std::fmt::Debug,
    icon: Option<Icon>,
    name: &str,
    can_run: bool,
) -> Response {
    let id = Id::unique(("kit-header-button", id));
    // It reacts up to the edge of a window that fills the screen. (H12)
    let item = ui.interact(place, id, Sense::click_and_drag());
    let rect = Rect::from_center_size(place.center(), vec2(place.width(), BUTTON));
    let (painter, visuals) = (ui.painter(), ui.visuals());
    let is_open = Popup::is_id_open(ui.ctx(), Popup::default_response_id(&item));
    if can_run && (item.hovered() || is_open) {
        let is_down = item.is_pointer_button_down_on();
        let part = if is_down || is_open { 0.28 } else { 0.2 };
        painter.rect_filled(rect, 7.0, mark(visuals, part));
    }
    if item.has_focus() {
        painter.rect_stroke(rect, 7.0, ring(visuals), StrokeKind::Inside);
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
    use egui::{Context, Event, Key, Modifiers, PointerButton, Pos2, RawInput, ViewportCommand};

    #[test]
    fn nothing_is_lost_or_covered_at_any_width() {
        let actions = [110.0, 130.0, 90.0];
        let nav = [false, true, false];
        for side in [Side::Left, Side::Right] {
            let mut shown = 0;
            for width in 360..1600 {
                let width = width as f32;
                let plan = plan(width, &nav, &actions, side);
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
    fn a_mirrored_bar_keeps_its_arrows_and_its_title_in_order() {
        let order = |side| {
            let plan = plan(1000.0, &[false, true], &[100.0, 100.0], side);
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
            };
            test.frame(vec![]);
            test.told.clear();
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
                let menu = [
                    Command::new("open", "Open")
                        .keys(Modifiers::NONE, Key::Enter)
                        .into(),
                    Item::Menu("More".into(), vec![Command::new("inner", "Inner").into()]),
                ];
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
                self.size.x - 3.0 * CONTROL - GAP - BUTTON / 2.0,
                HEIGHT / 2.0,
            )
        }
    }

    const BACK: Pos2 = pos2(MARGIN + 17.0, 21.0);
    const FORWARD: Pos2 = pos2(MARGIN + 17.0 + BUTTON + GAP, 21.0);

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
}
