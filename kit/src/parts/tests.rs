use super::*;
use crate::style::Kind;
use egui::accesskit::{Node, Toggled};
use egui::{Context, Event, Key, Modifiers, PointerButton, Pos2, RawInput, pos2, vec2};

mod frame;
mod list;
mod own;

/// A window with something in it. The parts are found by the name that screen readers get.
struct Window {
    ctx: Context,
    time: f64,
    size: egui::Vec2,
    nodes: Vec<Node>,
    shapes: Vec<egui::epaint::ClippedShape>,
    modifiers: Modifiers,
    /// When it wants to draw again without anybody doing anything.
    wakes: std::time::Duration,
}

impl Window {
    fn new() -> Self {
        let ctx = Context::default();
        crate::style::install(&ctx);
        ctx.enable_accesskit();
        Self {
            ctx,
            time: 0.0,
            size: vec2(800.0, 600.0),
            nodes: Vec::new(),
            shapes: Vec::new(),
            modifiers: Modifiers::NONE,
            wakes: std::time::Duration::MAX,
        }
    }

    fn frame(&mut self, mut events: Vec<Event>, mut add: impl FnMut(&mut Ui)) {
        // (each event draws the window once more)
        if self.ctx.input(|i| i.modifiers) != self.modifiers {
            events.insert(0, Event::ModifiersChanged(self.modifiers));
        }
        self.time += 0.02;
        let raw = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, self.size)),
            time: Some(self.time),
            events,
            ..Default::default()
        };
        let mut output = self.ctx.run_ui(raw, |ui| add(ui));
        output.textures_delta.clear();
        self.shapes = std::mem::take(&mut output.shapes);
        self.wakes = output.viewport_output[&egui::ViewportId::ROOT].repaint_delay;
        let update = output.platform_output.accesskit_update;
        let nodes = update.map_or(Vec::new(), |update| update.nodes);
        self.nodes = nodes.into_iter().map(|(_, node)| node).collect();
    }

    fn all(&self, name: &str) -> Vec<&Node> {
        let has_name = |node: &&Node| node.label() == Some(name) && node.bounds().is_some();
        let mut all: Vec<_> = self.nodes.iter().filter(has_name).collect();
        // (from the top)
        let top = |node: &Node| node.bounds().map_or(0.0, |at| at.y0);
        all.sort_by(|a, b| top(a).total_cmp(&top(b)));
        all
    }

    #[track_caller]
    fn rect(&self, name: &str) -> Rect {
        let all = self.all(name);
        let bounds = all.last().and_then(|node| node.bounds());
        let at = bounds.unwrap_or_else(|| panic!("{name} isn't there"));
        let corner = |x, y| pos2(x as f32, y as f32);
        Rect::from_min_max(corner(at.x0, at.y0), corner(at.x1, at.y1))
    }

    /// `to` is where the pointer lets go again.
    fn drag(&mut self, from: Pos2, to: Pos2, mut add: impl FnMut(&mut Ui)) {
        let button = |pos, pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        self.frame(vec![Event::PointerMoved(from)], &mut add);
        self.frame(vec![button(from, true)], &mut add);
        if from != to {
            self.frame(vec![Event::PointerMoved(from.lerp(to, 0.5))], &mut add);
            self.frame(vec![Event::PointerMoved(to)], &mut add);
        }
        self.frame(vec![button(to, false)], &mut add);
    }

    #[track_caller]
    fn click(&mut self, name: &str, mut add: impl FnMut(&mut Ui)) {
        self.frame(vec![], &mut add);
        let at = self.rect(name).center();
        self.drag(at, at, &mut add);
        // (not a double click with the next one)
        self.time += 1.0;
    }

    fn press(&mut self, key: Key, mut add: impl FnMut(&mut Ui)) {
        self.frame(vec![event(key, true)], &mut add);
        self.frame(vec![event(key, false)], &mut add);
    }
}

fn event(key: Key, pressed: bool) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: Modifiers::NONE,
    }
}

#[test]
fn a_button_works_only_when_it_can() {
    let mut window = Window::new();
    let mut pressed = Vec::new();
    let mut add = |ui: &mut Ui| {
        let all = [
            ("Save", Button::new("Save")),
            (
                "Open",
                Button::new("Open").needs(false, "Choose a file first"),
            ),
            ("Sync", Button::new("Sync").busy(true)),
            ("Add", Button::only_icon(crate::icon::ADD, "Add")),
        ];
        for (name, button) in all {
            if button.show(ui) {
                pressed.push(name);
            }
        }
    };
    for name in ["Save", "Open", "Sync", "Add"] {
        window.click(name, &mut add);
    }
    let is_off = |name| window.all(name)[0].is_disabled();
    assert!(is_off("Open") && is_off("Sync") && !is_off("Save"));
    window.press(Key::Tab, &mut add);
    window.press(Key::Enter, &mut add);
    assert_eq!(pressed, ["Save", "Add", "Save"]);
}

#[test]
fn a_button_keeps_its_size() {
    let mut window = Window::new();
    let names = ["Play", "Pause the music"];
    window.frame(vec![], |ui| {
        let button = |name| Button::new(name).icon(crate::icon::SAVE);
        let widths = [
            button("Save").width(ui),
            button("Save").important().width(ui),
            button("Save").quiet().width(ui),
            button("Save").busy(true).width(ui),
            button("Save").needs(false, "Choose a file first").width(ui),
        ];
        assert!(widths.iter().all(|width| *width == widths[0]));
        let both = names.map(|name| button(name).room_for(&names).width(ui));
        assert_eq!(both[0], both[1]);
    });
}

#[test]
fn a_checkbox_changes_with_a_click_on_its_words() {
    let mut window = Window::new();
    let (mut on, mut dimmed, mut changes) = (false, true, 0);
    let mut add = |ui: &mut Ui| {
        changes += i32::from(Check::new("Thumbnails", &mut on).show(ui));
        let check = Check::new("For videos too", &mut dimmed);
        changes += i32::from(check.needs(false, "Turn on thumbnails first").show(ui));
    };
    window.click("Thumbnails", &mut add);
    window.click("For videos too", &mut add);
    let toggled = window.all("Thumbnails")[0].toggled();
    assert_eq!(toggled, Some(Toggled::True));
    assert_eq!((on, dimmed, changes), (true, true, 1));
}

#[test]
fn a_choice_is_one_stop_and_the_arrow_keys_go_through_it() {
    for has_tabs in [false, true] {
        let mut window = Window::new();
        let (mut now, mut pressed) = (1, 0);
        let mut add = |ui: &mut Ui| {
            let all = [(0, "Name"), (1, "Size"), (2, "Last change")];
            let choice = OneOf::new("Sort by", &mut now, all);
            match has_tabs {
                true => choice.tabs(ui),
                false => choice.radios(ui),
            };
            pressed += i32::from(Button::new("Next").show(ui));
        };
        window.frame(vec![], &mut add);
        window.press(Key::Tab, &mut add);
        window.press(Key::ArrowDown, &mut add);
        // (there is nothing after the last one)
        window.press(Key::ArrowRight, &mut add);
        window.press(Key::Tab, &mut add);
        window.press(Key::Enter, &mut add);
        window.click("Name", &mut add);
        assert_eq!((now, pressed), (0, 1), "tabs: {has_tabs}");
        let mut add = |ui: &mut Ui| {
            let all = [(0, "Name"), (1, "Size"), (2, "Last change")];
            OneOf::new("Sort by", &mut now, all).tabs(ui);
        };
        window.press(Key::ArrowDown, &mut add);
        assert_eq!(now, 0, "a click doesn't take the keyboard");
    }
}

#[test]
fn the_arrow_keys_choose_what_is_next() {
    let mut window = Window::new();
    let mut now = 1;
    let mut add = |ui: &mut Ui| {
        let all = [(0, "Name"), (1, "Size"), (2, "Last change")];
        OneOf::new("Sort by", &mut now, all).radios(ui);
    };
    window.frame(vec![], &mut add);
    window.press(Key::Tab, &mut add);
    window.press(Key::ArrowUp, &mut add);
    assert_eq!(now, 0);
}

#[test]
fn a_long_list_can_be_searched() {
    let mut window = Window::new();
    let mut now = 2;
    let mut add = |ui: &mut Ui| {
        let all = (0..12).map(|n| (n, format!("Font {n}")));
        OneOf::new("Font", &mut now, all).list(ui);
    };
    window.click("Font", &mut add);
    for _ in 0..3 {
        window.frame(vec![], &mut add);
    }
    window.frame(vec![Event::Text("t 11".into())], &mut add);
    window.frame(vec![], &mut add);
    assert!(window.all("Font 3").is_empty());
    window.press(Key::Enter, &mut add);
    window.frame(vec![], &mut add);
    assert!(window.all("Font 11").is_empty(), "it is closed");
    // the keyboard is on the button again, and Escape chooses nothing
    window.press(Key::Enter, &mut add);
    window.frame(vec![], &mut add);
    assert!(!window.all("Font 3").is_empty());
    window.press(Key::Escape, &mut add);
    window.press(Key::Escape, &mut add);
    window.frame(vec![], &mut add);
    assert!(window.all("Font 3").is_empty());
    assert_eq!(now, 11);
}

#[test]
fn a_slider_stays_on_its_steps() {
    let mut window = Window::new();
    let mut value = 0.5;
    let mut add = |ui: &mut Ui| {
        Slider::new("Volume", &mut value, 0.0..=1.0)
            .step(0.1)
            .show(ui);
    };
    window.frame(vec![], &mut add);
    window.press(Key::Tab, &mut add);
    window.press(Key::ArrowRight, &mut add);
    assert!((value - 0.6).abs() < 1e-9, "{value}");
    let mut add = |ui: &mut Ui| {
        Slider::new("Volume", &mut value, 0.0..=1.0)
            .step(0.1)
            .show(ui);
    };
    let rect = window.rect("Volume");
    let at = |part: f32| pos2(rect.left() + part * rect.width(), rect.center().y);
    window.drag(at(0.6), at(0.23), &mut add);
    assert!((value - 0.2).abs() < 1e-9, "{value}");
    let mut add = |ui: &mut Ui| {
        Slider::new("Volume", &mut value, 0.0..=1.0)
            .step(0.1)
            .show(ui);
    };
    // (also outside of it)
    window.drag(at(0.2), at(1.5), &mut add);
    assert_eq!(value, 1.0);
}

#[test]
fn a_field_has_room_for_its_problem() {
    let mut window = Window::new();
    let mut text = "Invoices".to_owned();
    let mut tops = Vec::new();
    for problem in [None, Some("Invoices exists. Choose another name.")] {
        window.frame(vec![], |ui| {
            Field::new("Name", &mut text).problem(problem).show(ui);
            let _ = Button::new("Save").show(ui);
        });
        tops.push(window.rect("Save").top());
        let count = problem.map_or(0, |problem| window.all(problem).len());
        assert_eq!(count, usize::from(problem.is_some()));
    }
    assert_eq!(tops[0], tops[1]);
}

/// A window with a button that opens a question.
#[derive(Default)]
struct Asks {
    can_harm: bool,
    is_open: bool,
    chosen: Vec<&'static str>,
    behind: i32,
}

impl Asks {
    fn add(&mut self, ui: &mut Ui) {
        self.is_open |= Button::new("Ask").show(ui);
        self.behind += i32::from(Button::new("Behind").show(ui));
        let dialog = Dialog::new("asks", "A question");
        let dialog = match self.can_harm {
            true => dialog.action("delete", Button::new("Delete 3 files").danger()),
            false => dialog.action("rename", Button::new("Rename").important()),
        };
        let chosen = dialog.show(ui.ctx(), &mut self.is_open, |ui| {
            ui.label("What is it about?");
        });
        self.chosen.extend(chosen);
    }

    fn opened(can_harm: bool) -> (Window, Self) {
        let (mut window, mut asks) = (Window::new(), Self::default());
        asks.can_harm = can_harm;
        window.frame(vec![], |ui| asks.add(ui));
        window.press(Key::Tab, |ui| asks.add(ui));
        window.press(Key::Enter, |ui| asks.add(ui));
        window.frame(vec![], |ui| asks.add(ui));
        assert!(asks.is_open);
        (window, asks)
    }
}

#[test]
fn enter_answers_a_question_only_if_it_can_be_undone() {
    let (mut window, mut asks) = Asks::opened(false);
    window.press(Key::Enter, |ui| asks.add(ui));
    assert_eq!((&asks.chosen[..], asks.is_open), (&["rename"][..], false));

    let (mut window, mut asks) = Asks::opened(true);
    window.press(Key::Enter, |ui| asks.add(ui));
    window.press(Key::Space, |ui| asks.add(ui));
    assert!(asks.chosen.is_empty() && asks.is_open);
    window.click("Delete 3 files", |ui| asks.add(ui));
    assert_eq!((&asks.chosen[..], asks.is_open), (&["delete"][..], false));
}

#[test]
fn escape_closes_a_question_and_the_keyboard_goes_back() {
    for can_harm in [false, true] {
        let (mut window, mut asks) = Asks::opened(can_harm);
        window.press(Key::Escape, |ui| asks.add(ui));
        assert!(!asks.is_open && asks.chosen.is_empty());
        window.press(Key::Enter, |ui| asks.add(ui));
        assert!(asks.is_open, "the button that opened it has the keyboard");
    }
}

#[test]
fn the_keyboard_stays_behind_a_dialog_if_somebody_put_it_there() {
    let (mut window, mut asks) = (Window::new(), Asks::default());
    let focused = |window: &Window| window.ctx.memory(|memory| memory.focused());
    window.frame(vec![], |ui| asks.add(ui));
    window.press(Key::Tab, |ui| asks.add(ui));
    let opener = focused(&window).unwrap();
    window.press(Key::Tab, |ui| asks.add(ui));
    let behind = focused(&window).unwrap();
    assert_ne!(opener, behind);
    for (to, after) in [(None, opener), (Some(behind), behind)] {
        window.ctx.memory_mut(|memory| memory.request_focus(opener));
        window.frame(vec![], |ui| asks.add(ui));
        asks.is_open = true;
        window.frame(vec![], |ui| asks.add(ui));
        window.frame(vec![], |ui| asks.add(ui));
        assert!(![Some(opener), Some(behind)].contains(&focused(&window)));
        if let Some(to) = to {
            window.ctx.memory_mut(|memory| memory.request_focus(to));
            window.frame(vec![], |ui| asks.add(ui));
        }
        asks.is_open = false;
        window.frame(vec![], |ui| asks.add(ui));
        window.frame(vec![], |ui| asks.add(ui));
        assert_eq!(focused(&window), Some(after));
    }
}

#[test]
fn a_question_moves_by_its_heading_and_locks_nothing() {
    let (mut window, mut asks) = Asks::opened(true);
    let before = window.rect("A question");
    let from = before.center();
    window.drag(from, from + vec2(-90.0, 120.0), |ui| asks.add(ui));
    window.frame(vec![], |ui| asks.add(ui));
    let moved = window.rect("A question").center() - from;
    assert!((moved - vec2(-90.0, 120.0)).length() < 1.0, "{moved:?}");
    window.click("Behind", |ui| asks.add(ui));
    assert_eq!((asks.behind, asks.is_open), (1, true));
    // it can't leave the window
    let from = window.rect("A question").center();
    window.drag(from, pos2(from.x, 599.0), |ui| asks.add(ui));
    window.frame(vec![], |ui| asks.add(ui));
    assert!(window.rect("Delete 3 files").bottom() <= 600.0);
}

#[test]
fn a_notice_goes_after_a_while_but_an_error_stays() {
    let mut window = Window::new();
    let mut notices = Notices::default();
    notices.offer(Kind::Plain, "3 files are in the trash", "undo", "Undo");
    notices.tell(Kind::Bad, "The server doesn't answer");
    let mut chosen = None;
    let mut add = |ui: &mut Ui| chosen = chosen.or(notices.show(ui));
    window.frame(vec![], &mut add);
    window.time += 9.0;
    window.frame(vec![], &mut add);
    assert_eq!(window.all("Undo").len(), 1);
    // the pointer keeps it
    let at = window.rect("Undo").center();
    window.frame(vec![Event::PointerMoved(at)], &mut add);
    window.time += 3.0;
    window.frame(vec![], &mut add);
    assert_eq!(window.all("Undo").len(), 1);
    window.frame(vec![Event::PointerMoved(Pos2::ZERO)], &mut add);
    window.time += 100.0;
    window.frame(vec![], &mut add);
    window.frame(vec![], &mut add);
    assert!(window.all("Undo").is_empty());
    assert_eq!(window.all("Close").len(), 1);
    // (it has just moved to where the other one was)
    window.time += 1.0;
    window.click("Close", &mut add);
    window.frame(vec![], &mut add);
    assert!(window.all("Close").is_empty());
    assert_eq!(chosen, None);
}

#[test]
fn a_fourth_notice_waits_if_the_others_still_matter() {
    let mut window = Window::new();
    let mut notices = Notices::default();
    for n in 0..4 {
        let kind = if n == 0 { Kind::Bad } else { Kind::Plain };
        notices.offer(kind, "Something happened", n, &format!("Undo {n}"));
    }
    let mut chosen = None;
    let mut add = |ui: &mut Ui| chosen = chosen.or(notices.show(ui));
    window.frame(vec![], &mut add);
    window.frame(vec![], &mut add);
    assert_eq!(window.all("Undo 1").len(), 1);
    assert!(window.all("Undo 3").is_empty());
    // (they have slid in)
    window.time += 1.0;
    window.click("Undo 2", &mut add);
    window.frame(vec![], &mut add);
    window.frame(vec![], &mut add);
    assert!(window.all("Undo 2").is_empty());
    assert_eq!(window.all("Undo 3").len(), 1);
    assert_eq!(chosen, Some(2));
}

#[test]
fn a_notice_without_room_keeps_its_time() {
    let mut window = Window::new();
    let mut notices = Notices::<()>::default();
    for n in 0..3 {
        notices.offer(Kind::Plain, format!("{n} files are gone"), (), "Undo");
    }
    let mut add = |ui: &mut Ui| {
        notices.show(ui);
    };
    let count = |window: &Window| window.all("Undo").len();
    window.frame(vec![], &mut add);
    window.frame(vec![], &mut add);
    assert_eq!(count(&window), 3);
    let size = std::mem::replace(&mut window.size, vec2(800.0, 80.0));
    window.frame(vec![], &mut add);
    window.frame(vec![], &mut add);
    let small = count(&window);
    assert!(small < 3, "{small}");
    window.time += 15.0;
    window.frame(vec![], &mut add);
    window.size = size;
    for _ in 0..3 {
        window.frame(vec![], &mut add);
    }
    assert_eq!(count(&window), 3 - small);
}

#[test]
fn a_notice_without_a_button_makes_room_and_is_there_once() {
    let mut notices = Notices::<()>::default();
    notices.tell(Kind::Good, "Saved");
    notices.tell(Kind::Good, "Saved");
    for n in 0..3 {
        notices.offer(Kind::Plain, format!("{n} files are gone"), (), "Undo");
    }
    let mut window = Window::new();
    let mut add = |ui: &mut Ui| {
        notices.show(ui);
    };
    window.frame(vec![], &mut add);
    window.frame(vec![], &mut add);
    assert!(window.all("Saved").is_empty());
    assert_eq!(window.all("Undo").len(), 3);
}

#[test]
fn a_notice_stays_while_the_pointer_rests_on_it() {
    let mut window = Window::new();
    let mut notices = Notices::default();
    notices.offer(Kind::Plain, "3 files are in the trash", (), "Undo");
    let mut add = |ui: &mut Ui| {
        notices.show(ui);
    };
    window.frame(vec![], &mut add);
    window.time += 1.0;
    window.frame(vec![], &mut add);
    let at = window.rect("Undo").center();
    window.frame(vec![Event::PointerMoved(at)], &mut add);
    // (nothing is drawn until its time is up)
    window.time += 30.0;
    window.frame(vec![], &mut add);
    window.frame(vec![], &mut add);
    assert_eq!(window.all("Undo").len(), 1);
}

#[test]
fn screen_readers_hear_of_an_error() {
    use egui::accesskit::{Live, Role};
    let mut window = Window::new();
    let mut notices = Notices::<()>::default();
    notices.tell(Kind::Bad, "The server doesn't answer");
    window.frame(vec![], |ui| {
        notices.show(ui);
    });
    window.frame(vec![], |ui| {
        notices.show(ui);
    });
    let all = window.all("Error: The server doesn't answer");
    assert_eq!(all.len(), 1);
    assert_eq!(
        (all[0].role(), all[0].live()),
        (Role::Alert, Some(Live::Assertive))
    );
}

#[test]
fn a_form_starts_in_its_first_field_and_enter_there_answers_it() {
    let mut window = Window::new();
    let (mut name, mut other, mut is_open) = (String::new(), String::new(), true);
    let mut chosen = None;
    let mut add = |ui: &mut Ui| {
        let can_run = name.len() > 2;
        let button = Button::new("Rename").needs(can_run, "Write a longer name");
        let dialog = Dialog::new("rename", "Rename the folder").action("rename", button);
        let answer = dialog.show(ui.ctx(), &mut is_open, |ui| {
            Field::new("New name", &mut name).show(ui);
            Field::search("Comment", &mut other).show(ui);
        });
        chosen = chosen.or(answer);
    };
    window.frame(vec![], &mut add);
    window.frame(vec![], &mut add);
    window.frame(vec![Event::Text("ab".into())], &mut add);
    // this does nothing yet, and the keyboard stays there
    window.press(Key::Enter, &mut add);
    window.frame(vec![Event::Text("c".into())], &mut add);
    window.press(Key::Enter, &mut add);
    assert_eq!((&name[..], &other[..]), ("abc", ""));
    assert_eq!((chosen, is_open), (Some("rename"), false));
}

#[test]
fn enter_on_a_button_in_a_form_answers_nothing() {
    let mut window = Window::new();
    let (mut text, mut is_open) = ("tax".to_owned(), true);
    let mut add = |ui: &mut Ui| {
        let dialog = Dialog::new("find", "Find").action((), Button::new("Find all"));
        let answer = dialog.show(ui.ctx(), &mut is_open, |ui| {
            Field::search("Text", &mut text).show(ui);
        });
        assert_eq!(answer, None);
    };
    window.frame(vec![], &mut add);
    window.frame(vec![], &mut add);
    // the button that empties the field, which then has the keyboard again
    window.press(Key::Tab, &mut add);
    window.press(Key::Enter, &mut add);
    assert_eq!((&text[..], is_open), ("", true));
}

#[test]
fn a_choice_that_is_there_twice_is_two() {
    for has_tabs in [false, true] {
        let mut window = Window::new();
        let (mut first, mut second) = (0, 0);
        let mut add = |ui: &mut Ui| {
            for now in [&mut first, &mut second] {
                card(ui, |ui| {
                    let all = [(0, "Low"), (1, "High"), (2, "Best")];
                    let choice = OneOf::new("Resolution", now, all);
                    match has_tabs {
                        true => choice.tabs(ui),
                        false => choice.radios(ui),
                    }
                });
            }
        };
        window.frame(vec![], &mut add);
        window.press(Key::Tab, &mut add);
        window.press(Key::ArrowDown, &mut add);
        // (that is the second one)
        window.click("Best", &mut add);
        assert_eq!((first, second), (1, 2));
    }
}

#[test]
fn a_click_takes_the_keyboard_along_if_the_choice_has_it() {
    let mut window = Window::new();
    let mut now = 0;
    let mut add = |ui: &mut Ui| {
        let all = [(0, "Name"), (1, "Size"), (2, "Date"), (3, "Kind")];
        OneOf::new("Sort by", &mut now, all).tabs(ui);
    };
    window.frame(vec![], &mut add);
    window.press(Key::Tab, &mut add);
    window.click("Date", &mut add);
    window.press(Key::ArrowLeft, &mut add);
    assert_eq!(now, 1);
}

#[test]
fn enter_in_a_list_changes_nothing_before_somebody_writes() {
    let mut window = Window::new();
    let mut now = 5;
    let mut add = |ui: &mut Ui| {
        let all = (0..12).map(|n| (n, format!("Font {n}")));
        assert!(!OneOf::new("Font", &mut now, all).list(ui));
    };
    window.frame(vec![], &mut add);
    window.press(Key::Tab, &mut add);
    // (the arrow keys open it as well)
    window.press(Key::ArrowDown, &mut add);
    window.frame(vec![], &mut add);
    assert!(!window.all("Font 3").is_empty());
    // nothing has this name, so the list stays and people can go on writing
    window.frame(vec![Event::Text("x".into())], &mut add);
    window.press(Key::Enter, &mut add);
    window.frame(vec![], &mut add);
    assert!(!window.all("Search").is_empty());
    window.press(Key::Backspace, &mut add);
    window.press(Key::Enter, &mut add);
    window.frame(vec![], &mut add);
    assert!(window.all("Font 3").is_empty());
}

#[test]
fn a_list_is_as_high_as_what_is_in_it() {
    let mut window = Window::new();
    window.size = vec2(600.0, 2000.0);
    let mut now = 0;
    let mut add = |ui: &mut Ui| {
        let all = (0..30).map(|n| (n, format!("Font {n}")));
        OneOf::new("Font", &mut now, all).list(ui);
    };
    window.click("Font", &mut add);
    for _ in 0..3 {
        window.frame(vec![], &mut add);
    }
    let rows = window.rect("Font 29").bottom() - window.rect("Font 0").top();
    assert_eq!(rows, 30.0 * 32.0);
}

#[test]
fn what_is_too_wide_stays_in_the_window() {
    let mut window = Window::new();
    window.size = vec2(480.0, 360.0);
    let (mut tab, mut device, mut on, mut text) = (0, 0, false, String::new());
    let long = "The headphones on the desk in the room at the end of the hall on the third floor";
    let wrong = "A folder with this name exists. Choose another one, or delete that folder first.";
    let mut add = |ui: &mut Ui| {
        let tabs = [
            "General settings",
            "About this computer",
            "Appearance",
            "Notifications",
            "Permissions",
            "Advanced",
        ];
        OneOf::new("Page", &mut tab, tabs.into_iter().enumerate()).tabs(ui);
        OneOf::new("Output", &mut device, [(0, long)]).list(ui);
        Check::new(long, &mut on).show(ui);
        Field::new("Name", &mut text)
            .width(900.0)
            .problem(Some(wrong))
            .show(ui);
        let _ = Button::new(format!("Delete {long}")).show(ui);
    };
    window.frame(vec![], &mut add);
    window.frame(vec![], &mut add);
    for name in [
        "Page",
        "Output",
        long,
        "Name",
        wrong,
        &format!("Delete {long}"),
    ] {
        let rect = window.rect(name);
        assert!(rect.right() <= 480.0, "{name}: {rect:?}");
    }
    window.click("Page", &mut add);
    window.frame(vec![], &mut add);
    window.click("Advanced", &mut add);
    assert_eq!(tab, 5);
}

#[test]
fn what_is_missing_stays_missing() {
    let mut window = Window::new();
    let (mut on, mut text, mut value, mut now) = (false, String::new(), 1.0, 0);
    window.frame(vec![], |ui| {
        let (first, then) = ("Choose a file first", "Write a name first");
        let button = Button::new("Save").needs(false, first).needs(true, then);
        let _ = button.show(ui);
        let check = Check::new("Hidden", &mut on).needs(false, first);
        check.needs(true, then).show(ui);
        let field = Field::new("Name", &mut text).needs(false, first);
        field.needs(true, then).show(ui);
        let slider = Slider::new("Volume", &mut value, 0.0..=9.0).needs(false, first);
        slider.needs(true, then).show(ui);
        let list = OneOf::new("Sort by", &mut now, [(0, "Size")]).needs(false, first);
        list.needs(true, then).list(ui);
    });
    for name in ["Save", "Hidden", "Name", "Volume", "Sort by"] {
        assert!(window.all(name)[0].is_disabled(), "{name}");
    }
}

#[test]
fn a_slider_goes_to_the_next_step_and_changes_only_if_somebody_does_it() {
    let slide = |from: f64, to: f64, step: f64, value: f64, key: Option<Key>| {
        let mut window = Window::new();
        let (mut value, mut changes) = (value, 0);
        let mut add = |ui: &mut Ui| {
            let slider = Slider::new("Volume", &mut value, from..=to).step(step);
            changes += i32::from(slider.show(ui));
        };
        window.frame(vec![], &mut add);
        window.press(Key::Tab, &mut add);
        if let Some(key) = key {
            window.press(key, &mut add);
        }
        let node = window.all("Volume")[0];
        (value, changes, node.value().unwrap().to_owned())
    };
    let (left, right) = (Some(Key::ArrowLeft), Some(Key::ArrowRight));
    assert_eq!(slide(0.0, 10.0, 3.0, 10.0, left), (9.0, 1, "9".into()));
    assert_eq!(slide(0.0, 10.0, 3.0, 9.0, right), (10.0, 1, "10".into()));
    assert_eq!(slide(0.0, 10.0, 3.0, 4.0, right), (6.0, 1, "6".into()));
    // a value from elsewhere stays as it is
    assert_eq!(
        slide(0.0, 100.0, 1.0, 150.0, None),
        (150.0, 0, "100".into())
    );
    assert_eq!(slide(0.5, 9.5, 1.0, 0.5, None), (0.5, 0, "0.5".into()));
    // somebody who goes to the end gets there, also from outside
    assert_eq!(
        slide(0.0, 100.0, 1.0, 150.0, right),
        (100.0, 1, "100".into())
    );
    assert_eq!(slide(0.0, 1.5, 1.0, 1.0, right), (1.5, 1, "1.5".into()));
    // there is nothing to choose
    assert_eq!(slide(0.0, 0.0, 1.0, 0.0, right).1, 0);
    assert_eq!(slide(0.0, -1.0, 1.0, 0.0, right).1, 0);
}

#[test]
fn screen_readers_can_move_a_slider() {
    use egui::accesskit::{Action, ActionData, ActionRequest, TreeId};
    let mut window = Window::new();
    let (mut value, mut id) = (20.0, Id::NULL);
    let mut add = |ui: &mut Ui| {
        id = ui.make_persistent_id("Volume");
        Slider::new("Volume", &mut value, 0.0..=100.0)
            .unit("%")
            .show(ui);
    };
    window.frame(vec![], &mut add);
    let node = window.all("Volume")[0];
    assert_eq!(node.max_numeric_value(), Some(100.0));
    assert_eq!(node.value(), Some("20%"));
    assert!(node.supports_action(Action::Increment));
    let request = ActionRequest {
        action: Action::SetValue,
        target_tree: TreeId::ROOT,
        target_node: id.accesskit_id(),
        data: Some(ActionData::NumericValue(70.2)),
    };
    let mut add = |ui: &mut Ui| {
        Slider::new("Volume", &mut value, 0.0..=100.0)
            .unit("%")
            .show(ui);
    };
    window.frame(vec![Event::AccessKitActionRequest(request)], &mut add);
    assert_eq!(value, 70.0);
}

#[test]
fn screen_readers_know_what_a_choice_is_about() {
    use egui::accesskit::Role;
    let mut window = Window::new();
    let (mut now, mut password) = (0, "secret".to_owned());
    window.frame(vec![], |ui| {
        heading(ui, "Files");
        OneOf::new("Sort by", &mut now, [(0, "Name"), (1, "Size")]).radios(ui);
        OneOf::new("View", &mut now, [(0, "Icons"), (1, "Table")]).tabs(ui);
        Field::new("Password", &mut password).secret().show(ui);
    });
    for (name, role) in [
        ("Files", Role::Heading),
        ("Sort by", Role::RadioGroup),
        ("View", Role::TabList),
        ("Password", Role::PasswordInput),
    ] {
        let named = |node: &&Node| node.label() == Some(name);
        let node = window.nodes.iter().find(named);
        assert_eq!(node.map(Node::role), Some(role), "{name}");
    }
}

#[test]
fn a_question_that_enter_opened_waits_until_it_is_let_go() {
    let (mut window, mut asks) = (Window::new(), Asks::default());
    window.frame(vec![], |ui| asks.add(ui));
    window.press(Key::Tab, |ui| asks.add(ui));
    for _ in 0..5 {
        // (the keyboard repeats it)
        window.frame(vec![event(Key::Enter, true)], |ui| asks.add(ui));
    }
    assert!(asks.is_open && asks.chosen.is_empty());
    window.frame(vec![event(Key::Enter, false)], |ui| asks.add(ui));
    window.press(Key::Enter, |ui| asks.add(ui));
    assert_eq!(asks.chosen, ["rename"]);
}

#[test]
fn escape_does_one_thing_at_a_time() {
    let mut window = Window::new();
    let (mut first, mut second, mut text) = (true, true, "tax".to_owned());
    let mut count = |window: &mut Window, key: Option<Key>| {
        let mut add = |ui: &mut Ui| {
            let close = || Button::new("Done");
            let dialog = Dialog::new("first", "First").action((), close());
            dialog.show(ui.ctx(), &mut first, |_| {});
            let dialog = Dialog::new("second", "Second").action((), close());
            dialog.show(ui.ctx(), &mut second, |ui| {
                Field::search("Text", &mut text).show(ui);
            });
        };
        match key {
            Some(key) => window.press(key, &mut add),
            None => window.frame(vec![], &mut add),
        }
        (text.clone(), first, second)
    };
    count(&mut window, None);
    count(&mut window, None);
    let escape = Some(Key::Escape);
    // it empties the field, closes the dialog with the keyboard, and then the other one
    assert_eq!(count(&mut window, escape), ("".into(), true, true));
    assert_eq!(count(&mut window, escape), ("".into(), true, false));
    assert_eq!(count(&mut window, escape), ("".into(), false, false));
}

#[test]
fn escape_without_a_focus_closes_only_the_dialog_in_front() {
    let mut window = Window::new();
    let (mut first, mut second) = (true, true);
    let mut add = |ui: &mut Ui| {
        let dialog = Dialog::<()>::new("first", "First");
        dialog.show(ui.ctx(), &mut first, |_| {});
        let dialog = Dialog::<()>::new("second", "Second");
        dialog.show(ui.ctx(), &mut second, |_| {});
        ui.memory_mut(|m| m.stop_text_input());
    };
    window.frame(vec![], &mut add);
    window.frame(vec![], &mut add);
    window.press(Key::Escape, &mut add);
    assert_eq!((first, second), (true, false));
}

#[test]
fn escape_closes_a_menu_before_the_question() {
    use crate::menu::{self, Command, Item};
    let mut window = Window::new();
    let mut is_open = true;
    let mut add = |ui: &mut Ui| {
        let row = ui.button("A file");
        let items: [Item<()>; 1] = [Command::new((), "Open").into()];
        menu::context(&row, &items);
        let dialog = Dialog::<()>::new("asks", "A question");
        dialog.show(ui.ctx(), &mut is_open, |_| {});
    };
    window.frame(vec![], &mut add);
    let at = window.rect("A file").center();
    for pressed in [true, false] {
        let press = Event::PointerButton {
            pos: at,
            button: PointerButton::Secondary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        window.frame(vec![Event::PointerMoved(at), press], &mut add);
    }
    window.frame(vec![], &mut add);
    assert_eq!(window.all("Open").len(), 1);
    window.press(Key::Escape, &mut add);
    window.frame(vec![], &mut add);
    assert!(window.all("Open").is_empty());
    assert!(is_open);
}

#[test]
fn a_question_stays_where_it_is_when_its_title_changes() {
    let mut window = Window::new();
    let mut is_open = true;
    let mut place = |window: &mut Window, title: &str, by: egui::Vec2| {
        let mut add = |ui: &mut Ui| {
            Dialog::<()>::new("rename", title).show(ui.ctx(), &mut is_open, |_| {});
        };
        window.frame(vec![], &mut add);
        window.frame(vec![], &mut add);
        let at = window.rect(title).center();
        if by != egui::Vec2::ZERO {
            window.drag(at, at + by, &mut add);
            window.frame(vec![], &mut add);
        }
        window.rect(title).center()
    };
    let moved = place(&mut window, "Rename a", vec2(50.0, 80.0));
    let after = place(&mut window, "Rename ab", egui::Vec2::ZERO);
    assert!((moved - after).length() < 1.0, "{moved:?} {after:?}");
}

#[test]
fn a_dialog_starts_afresh_when_it_opens_again() {
    let mut window = Window::new();
    let mut password = "secret".to_owned();
    let mut add = |ui: &mut Ui| {
        let dialog = Dialog::new("log in", "Log in").action((), Button::new("Log in now"));
        dialog.show(ui.ctx(), &mut true, |ui| {
            Field::new("Password", &mut password).secret().show(ui);
        });
    };
    window.frame(vec![], &mut add);
    window.click("Show the password", &mut add);
    window.frame(vec![], &mut add);
    assert_eq!(window.all("Hide the password").len(), 1);
    // (an app can also stop calling it)
    for _ in 0..3 {
        window.frame(vec![], |_| {});
    }
    window.frame(vec![], &mut add);
    window.frame(vec![], &mut add);
    assert_eq!(window.all("Show the password").len(), 1);
    window.frame(vec![Event::Text("x".into())], &mut add);
    assert_eq!(password, "secretx", "the field has the keyboard again");
}

#[test]
fn many_buttons_of_a_question_are_below_each_other() {
    let mut window = Window::new();
    window.size = vec2(480.0, 360.0);
    let names = [
        "Keep both of the files",
        "Replace the older file",
        "Skip this file for now",
    ];
    let mut add = |ui: &mut Ui| {
        let dialog = Dialog::new("conflict", "Both are called Invoices");
        let dialog = (names.iter()).fold(dialog, |it, name| it.action(name, Button::new(*name)));
        dialog.show(ui.ctx(), &mut true, |_| {});
    };
    window.frame(vec![], &mut add);
    window.frame(vec![], &mut add);
    let mut bottom = window.rect("Cancel").bottom();
    for name in names {
        let rect = window.rect(name);
        assert!(rect.top() > bottom && rect.left() > 0.0 && rect.right() < 480.0);
        bottom = rect.bottom();
    }
    assert!(bottom <= 360.0);
}

#[test]
fn a_notice_never_covers_a_question() {
    let mut window = Window::new();
    window.size = vec2(480.0, 360.0);
    let mut notices = Notices::default();
    let (mut asks, mut is_told) = (Asks::default(), false);
    (asks.can_harm, asks.is_open) = (true, true);
    let mut add = |ui: &mut Ui| {
        asks.add(ui);
        if std::mem::take(&mut is_told) {
            for n in 0..3 {
                notices.offer(Kind::Bad, format!("Error {n}"), (), "Try again");
            }
        }
        assert_eq!(notices.show(ui), None);
    };
    window.frame(vec![], &mut add);
    window.frame(vec![], &mut add);
    is_told = true;
    let mut add = |ui: &mut Ui| {
        asks.add(ui);
        if std::mem::take(&mut is_told) {
            for n in 0..3 {
                notices.offer(Kind::Bad, format!("Error {n}"), (), "Try again");
            }
        }
        assert_eq!(notices.show(ui), None);
    };
    for _ in 0..4 {
        window.frame(vec![], &mut add);
    }
    window.click("Delete 3 files", &mut add);
    assert_eq!(asks.chosen, ["delete"]);
}

/// Where a notice goes if the pointer is here.
fn notice_for(window: &mut Window, notices: &mut Notices<()>, pointer: Pos2) -> Rect {
    let mut add = |ui: &mut Ui| {
        notices.show(ui);
    };
    window.frame(vec![Event::PointerMoved(pointer)], &mut add);
    notices.tell(Kind::Bad, format!("At {pointer:?}"));
    let mut add = |ui: &mut Ui| {
        notices.show(ui);
    };
    window.frame(vec![], &mut add);
    window.time += 1.0;
    window.frame(vec![], &mut add);
    window.rect(&format!("Error: At {pointer:?}"))
}

#[test]
fn a_notice_comes_from_the_edge_near_the_pointer() {
    let (top, bottom) = (crate::header::HEIGHT, 600.0 - crate::bottom::HEIGHT);
    for x in [5.0, 300.0, 795.0] {
        for y in [1.0, 70.0, 290.0, 310.0, 540.0, 599.0] {
            let (mut window, mut notices) = (Window::new(), Notices::default());
            let pointer = pos2(x, y);
            let at = notice_for(&mut window, &mut notices, pointer);
            assert!(at.top() > top && at.bottom() < bottom, "{pointer}: {at}");
            assert_eq!(at.center().y < 300.0, y < 300.0, "{pointer}: {at}");
            assert!(!at.expand(8.0).contains(pointer), "{pointer}: {at}");
            assert!((at.center().x - x).abs() < 400.0, "{pointer}: {at}");
        }
    }
}

#[test]
fn notices_are_in_one_place_and_close_their_gaps() {
    for y in [250.0, 350.0] {
        let (mut window, mut notices) = (Window::new(), Notices::default());
        let first = notice_for(&mut window, &mut notices, pos2(400.0, y));
        let second = notice_for(&mut window, &mut notices, pos2(401.0, y));
        // (the pointer is near the other edge now)
        let third = notice_for(&mut window, &mut notices, pos2(400.0, 600.0 - y));
        let names = [(400.0, y), (401.0, y), (400.0, 600.0 - y)];
        let name = |n: usize| format!("Error: At {:?}", pos2(names[n].0, names[n].1));
        let step = second.top() - first.top();
        assert!((third.top() - second.top() - step).abs() < 1.0);
        assert_eq!(step > 0.0, y < 300.0);
        let close_first = |window: &mut Window, notices: &mut Notices<()>| {
            let closes = window.all("Close");
            let at = if y < 300.0 {
                closes.first()
            } else {
                closes.last()
            };
            let at = at.unwrap().bounds().unwrap();
            let at = pos2(at.x0 as f32 + 5.0, at.y0 as f32 + 5.0);
            window.drag(at, at, |ui| {
                notices.show(ui);
            });
        };
        close_first(&mut window, &mut notices);
        // the next one comes to where it was, and a click that is too early does nothing to it
        close_first(&mut window, &mut notices);
        let on_way = window.rect(&name(1)).top();
        assert!((on_way - first.top()).abs() < (on_way - second.top()).abs() + step.abs());
        window.time += 1.0;
        window.frame(vec![], |ui| {
            notices.show(ui);
        });
        assert_eq!(window.all("Close").len(), 2);
        // (the words aren't all as wide)
        assert_eq!(window.rect(&name(1)).min, first.min);
        assert_eq!(window.rect(&name(2)).min, second.min);
        // in a small window, they are all still in it
        window.size = vec2(400.0, 300.0);
        for _ in 0..2 {
            window.time += 1.0;
            window.frame(vec![], |ui| {
                notices.show(ui);
            });
        }
        let small = Rect::from_min_size(Pos2::ZERO, window.size);
        assert!(small.contains_rect(window.rect(&name(1))));
        assert!(small.contains_rect(window.rect(&name(2))));
    }
}

#[test]
fn a_notice_comes_below_the_pointer_only_when_it_rests() {
    let (mut window, mut notices) = (Window::new(), Notices::default());
    let first = notice_for(&mut window, &mut notices, pos2(400.0, 250.0));
    let below = Event::PointerMoved(pos2(400.0, first.bottom() + 40.0));
    window.frame(vec![below], |ui| {
        notices.show(ui);
    });
    notices.tell(Kind::Bad, "Another one");
    for (wait, count) in [(0.5, 1), (0.6, 2)] {
        window.time += wait;
        for _ in 0..2 {
            window.frame(vec![], |ui| {
                notices.show(ui);
            });
        }
        assert_eq!(window.all("Close").len(), count);
    }
}

#[test]
fn a_notice_behind_a_question_waits_for_people() {
    let (mut window, mut asks) = Asks::opened(true);
    window.size = vec2(400.0, 230.0);
    let mut notices = Notices::<()>::default();
    notices.tell(Kind::Good, "Saved");
    for _ in 0..5 {
        window.time += 8.0;
        window.frame(vec![], |ui| {
            asks.add(ui);
            notices.show(ui);
        });
    }
    asks.is_open = false;
    for _ in 0..3 {
        window.time += 1.0;
        window.frame(vec![], |ui| {
            asks.add(ui);
            notices.show(ui);
        });
    }
    assert_eq!(window.all("Saved").len(), 1);
}

#[test]
fn a_part_of_nothing_is_no_number() {
    let mut window = Window::new();
    let doing = Doing::new(How::Arrives, "Copying", f32::NAN);
    let icon = Picture::Icon(crate::icon::FILE, egui::Color32::WHITE);
    window.frame(vec![], |ui| {
        Thing::new(icon, "Empty").doing(Some(&doing)).tile(ui);
    });
    assert_eq!(window.all("Empty, Copying").len(), 1);
}

#[test]
fn a_switch_keeps_the_keyboard_when_something_appears_above() {
    let (mut window, mut on, mut more) = (Window::new(), false, false);
    let mut add = |ui: &mut Ui, more: bool| {
        if more {
            ui.label("Something new");
            let _ = Button::new("Another one").show(ui);
        }
        Check::new("Dark", &mut on).switch(ui);
    };
    window.press(Key::Tab, |ui| add(ui, more));
    more = true;
    window.frame(vec![], |ui| add(ui, more));
    window.press(Key::Space, |ui| add(ui, more));
    assert!(on);
}

#[test]
fn a_row_that_is_too_short_tells_the_whole_name() {
    let mut window = Window::new();
    window.size = vec2(200.0, 200.0);
    let name = "A very long name that has no room in so short a row.txt";
    let icon = Picture::Icon(crate::icon::FILE, egui::Color32::WHITE);
    let mut add = |ui: &mut Ui| {
        Thing::new(icon, name).row(ui);
    };
    window.frame(vec![], &mut add);
    let at = window.rect(name).center();
    window.frame(vec![Event::PointerMoved(at)], &mut add);
    for _ in 0..4 {
        window.time += 1.0;
        window.frame(vec![], &mut add);
    }
    let is_it = |node: &&Node| node.value().is_some_and(|value| value.contains(name));
    assert_eq!(window.nodes.iter().filter(is_it).count(), 1);
}

#[test]
fn with_the_keyboard_a_notice_is_near_the_focus() {
    let (mut window, mut notices) = (Window::new(), Notices::<()>::default());
    let mut is_saved = false;
    let mut add = |ui: &mut Ui| {
        ui.add_space(450.0);
        if Button::new("Save").show(ui) {
            is_saved = true;
            notices.tell(Kind::Good, "Saved");
        }
        notices.show(ui);
    };
    window.frame(vec![Event::PointerMoved(pos2(400.0, 60.0))], &mut add);
    window.press(Key::Tab, &mut add);
    window.press(Key::Enter, &mut add);
    window.time += 1.0;
    window.frame(vec![], &mut add);
    assert!(window.rect("Saved").top() > 300.0);
    assert!(is_saved);
}

#[test]
fn a_question_waits_at_the_edge_until_the_pointer_is_back() {
    let (mut window, mut asks) = Asks::opened(true);
    let button = |pos, pressed| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    let middle = window.rect("A question").center();
    let taken = middle - vec2(60.0, 0.0);
    let mut go = |window: &mut Window, event| {
        window.frame(vec![event], |ui| asks.add(ui));
        window.frame(vec![], |ui| asks.add(ui));
    };
    go(&mut window, Event::PointerMoved(taken));
    go(&mut window, button(taken, true));
    // far past the edge, and back
    for x in [300.0, 10.0, -400.0] {
        go(&mut window, Event::PointerMoved(pos2(x, taken.y)));
    }
    let at_edge = window.rect("A question");
    assert!(at_edge.left() >= -1.0, "{at_edge}");
    go(&mut window, Event::PointerMoved(pos2(5.0, taken.y)));
    assert_eq!(window.rect("A question"), at_edge);
    let back = taken + vec2(20.0, 10.0);
    go(&mut window, Event::PointerMoved(back));
    let moved = window.rect("A question").center() - middle;
    assert!((moved - vec2(20.0, 10.0)).length() < 1.0, "{moved:?}");
    go(&mut window, button(back, false));
}

#[test]
fn a_switch_is_one_for_screen_readers_too() {
    let mut window = Window::new();
    let mut is_on = false;
    window.click("Blur", |ui| {
        Check::new("Blur", &mut is_on).switch(ui);
    });
    let node = window.all("Blur")[0];
    assert_eq!(node.role(), egui::accesskit::Role::Switch);
    assert_eq!(node.toggled(), Some(Toggled::True));
    assert!(is_on);
}

#[test]
fn a_thing_with_only_a_percentage_tells_the_rest() {
    let doing = Doing::new(
        How::Arrives,
        "Copying from a drive with a very long name",
        Some(0.5),
    );
    let icon = Picture::Icon(crate::icon::FILE, egui::Color32::WHITE);
    for is_tile in [true, false] {
        let mut window = Window::new();
        window.size = vec2(200.0, 200.0);
        let at = std::cell::Cell::new(Pos2::ZERO);
        let mut add = |ui: &mut Ui| {
            let thing = Thing::new(icon, "x").doing(Some(&doing));
            let item = if is_tile {
                thing.tile(ui)
            } else {
                thing.row(ui)
            };
            at.set(item.rect.center());
        };
        window.frame(vec![], &mut add);
        window.frame(vec![Event::PointerMoved(at.get())], &mut add);
        for _ in 0..4 {
            window.time += 1.0;
            window.frame(vec![], &mut add);
        }
        let is_it = |node: &&Node| {
            node.value()
                .is_some_and(|it| it.contains("a very long name"))
        };
        assert_eq!(window.nodes.iter().filter(is_it).count(), 1, "{is_tile}");
    }
}

#[test]
fn a_thing_says_what_happens_to_it_and_nothing_moves() {
    use How::*;
    let mut window = Window::new();
    let icon = Picture::Icon(crate::icon::FILE, egui::Color32::WHITE);
    let image = Picture::Image(egui::TextureId::Managed(0), 1.5);
    let mut sizes = Vec::new();
    for is_calm in [false, true] {
        let look = crate::look::look(&window.ctx);
        crate::look::set_look(&window.ctx, crate::look::Look { is_calm, ..look });
        for how in [Arrives, Leaves, Packs, Unpacks, Waits, Failed] {
            for part in [None, Some(0.0), Some(0.5), Some(1.0), Some(7.0)] {
                let doing = Doing::new(how, "Working", part);
                let mut add = |ui: &mut Ui| {
                    for (name, picture) in [("Icon", icon), ("Image", image)] {
                        let thing = || Thing::new(picture, name).details("2 MB");
                        let normal = [thing().tile(ui), thing().row(ui)];
                        let at_work = [
                            thing().doing(Some(&doing)).tile(ui),
                            thing().doing(Some(&doing)).row(ui),
                        ];
                        sizes.push((normal.map(|it| it.rect), at_work.map(|it| it.rect)));
                    }
                };
                window.frame(vec![], &mut add);
                let says = match (how, part) {
                    (Waits | Failed, _) | (_, None) => "Icon, Working".to_owned(),
                    (_, Some(part)) => {
                        format!("Icon, Working, {:.0}%", part.min(1.0) * 100.0)
                    }
                };
                assert_eq!(window.all(&says).len(), 2, "{says}");
            }
        }
    }
    for (normal, at_work) in sizes {
        assert_eq!(normal.map(|it| it.size()), at_work.map(|it| it.size()));
    }
}

#[test]
fn a_question_mark_shows_its_hint_after_a_click() {
    use crate::tip::Hint;
    use std::sync::atomic::{AtomicU32, Ordering};
    let drawn = std::sync::Arc::new(AtomicU32::new(0));
    let count = drawn.clone();
    let hint = Hint::new("Merge", "Two folders get one").picture(vec2(200.0, 80.0), 1.0, {
        move |_, rect, time| {
            assert!(rect.is_positive() && time >= 0.0);
            count.fetch_add(1, Ordering::Relaxed);
        }
    });
    let mut window = Window::new();
    let mut add = |ui: &mut Ui| hint.mark(ui);
    window.frame(vec![], &mut add);
    assert_eq!(drawn.load(Ordering::Relaxed), 0);
    window.click("Merge: Two folders get one", &mut add);
    window.frame(vec![Event::PointerMoved(pos2(700.0, 500.0))], &mut add);
    window.frame(vec![], &mut add);
    let before = drawn.load(Ordering::Relaxed);
    window.frame(vec![], &mut add);
    assert!(before > 0 && drawn.load(Ordering::Relaxed) > before);
}

#[test]
fn what_is_in_front_is_solid_without_blur() {
    let ctx = Context::default();
    crate::style::install(&ctx);
    for (blur, count) in [(0.0, 0), (5.0, 2)] {
        let look = crate::look::look(&ctx);
        crate::look::set_look(&ctx, crate::look::Look { blur, ..look });
        ctx.run_ui(RawInput::default(), |ui| {
            let rect = Rect::from_min_size(pos2(10.0, 10.0), vec2(100.0, 100.0));
            let shape = crate::style::float(ui.painter(), ui.visuals(), rect, 8.0);
            let egui::Shape::Vec(all) = shape else {
                panic!("it has several layers")
            };
            let mut flat = Vec::new();
            for shape in all {
                match shape {
                    egui::Shape::Vec(inner) => flat.extend(inner),
                    shape => flat.push(shape),
                }
            }
            let is_blur = |shape: &egui::Shape| matches!(shape, egui::Shape::Callback(_));
            assert_eq!(flat.iter().filter(|it| is_blur(it)).count(), count);
            // (something solid is below the blur, for a graphics card that can't do it after all)
            let is_solid = |shape: &egui::Shape| {
                matches!(shape, egui::Shape::Rect(it) if it.rect == rect && it.fill.a() == 255)
            };
            let solid = flat.iter().position(is_solid).unwrap();
            assert!(flat.iter().rposition(is_blur).is_none_or(|blur| solid < blur));
        })
        .textures_delta
        .clear();
    }
}

/// A Friday.
fn today() -> Day {
    Day::new(2027, 1, 1).unwrap()
}

#[test]
fn a_day_can_be_chosen_with_the_pointer() {
    let (mut window, mut day, mut count) = (Window::new(), None, 0);
    let mut add = |ui: &mut Ui| {
        let calendar = Calendar::new("Trip", &mut day).now(today());
        count += i32::from(calendar.show(ui));
    };
    window.click("Tuesday, 2027-01-19", &mut add);
    window.click("Next month", &mut add);
    // (the page has a few days of the next month too, and stays where it is)
    window.click("Thursday, 2027-03-04", &mut add);
    window.frame(vec![], &mut add);
    assert_eq!(window.all("February 2027, Show all months").len(), 0);
    assert_eq!((day, count), (Day::new(2027, 3, 4), 2));
}

#[test]
fn a_day_long_ago_is_a_few_clicks_away() {
    let (mut window, mut day) = (Window::new(), Some(today()));
    let mut add = |ui: &mut Ui| {
        let calendar = Calendar::new("Day of birth", &mut day).until(today());
        calendar.now(today()).show(ui);
    };
    for name in [
        "January 2027, Show all months",
        "2027, Show years",
        "Previous 12 years",
        "Previous 12 years",
        "Previous 12 years",
        "1987",
        "April 1987",
        "Thursday, 1987-04-23",
    ] {
        window.click(name, &mut add);
    }
    assert_eq!(day, Day::new(1987, 4, 23));
}

#[test]
fn a_calendar_works_with_the_keyboard() {
    let (mut window, mut day) = (Window::new(), Some(today()));
    let mut add = |ui: &mut Ui| {
        let _ = Button::new("Before").show(ui);
        Calendar::new("Trip", &mut day).now(today()).show(ui);
        let _ = Button::new("After").show(ui);
    };
    window.click("Friday, 2027-01-01, today", &mut add);
    // (a click doesn't take the keyboard. Before the days are the other button, the three at the right
    // and the name of the month.)
    for _ in 0..6 {
        window.press(Key::Tab, &mut add);
    }
    let keys = [
        Key::ArrowDown,
        Key::ArrowRight,
        Key::PageDown,
        Key::Home,
        Key::ArrowUp,
        Key::Enter,
    ];
    for key in keys {
        window.press(key, &mut add);
        window.frame(vec![], &mut add);
    }
    // the 8th, the 9th, February 9, its Monday, and a week before that
    assert_eq!(day, Day::new(2027, 2, 1));
}

#[test]
fn a_calendar_keeps_its_size_and_its_limits() {
    let (mut window, mut day) = (Window::new(), Some(today()));
    let mut sizes = Vec::new();
    let mut add = |ui: &mut Ui, set: Option<Day>| {
        day = set.or(day);
        let before = ui.cursor().top();
        let calendar = Calendar::new("Trip", &mut day).now(today());
        calendar
            .from(Day::new(2026, 12, 20).unwrap())
            .until(Day::new(2027, 11, 5).unwrap())
            .show(ui);
        sizes.push(ui.cursor().top() - before);
    };
    window.click("Saturday, 2027-01-02", |ui| add(ui, None));
    let names = [
        "Previous month",
        "Saturday, 2026-12-19",
        "December 2026, Show all months",
        "Next year",
        "December 2027",
        "2027, Show years",
    ];
    for name in names {
        window.click(name, |ui| add(ui, None));
    }
    // the app chooses another one, and its month comes
    let other = Day::new(2027, 7, 14);
    window.frame(vec![], |ui| add(ui, other));
    window.frame(vec![], |ui| add(ui, None));
    assert_eq!(window.all("July 2027, Show all months").len(), 1);
    assert!(sizes[0] > 280.0 && sizes.iter().all(|size| *size == sizes[0]));
    assert_eq!(day, other);
    // at the ends of time
    for (day, name) in [
        (Day::new(1, 1, 1), "Previous month"),
        (Day::new(9999, 12, 31), "Next month"),
    ] {
        let (mut window, mut day) = (Window::new(), day);
        window.click(name, |ui| {
            Calendar::new("Trip", &mut day).now(today()).show(ui);
        });
    }
}

#[test]
fn the_last_month_of_all_can_be_chosen() {
    let (mut window, mut day) = (Window::new(), Day::new(9999, 12, 20));
    let mut add = |ui: &mut Ui| {
        let calendar = Calendar::new("Trip", &mut day).now(today());
        calendar.from(Day::new(9999, 12, 15).unwrap()).show(ui);
    };
    for name in [
        "December 9999, Show all months",
        "9999, Show years",
        "9999",
        "December 9999",
        "Friday, 9999-12-31",
    ] {
        window.click(name, &mut add);
    }
    assert_eq!(day, Day::new(9999, 12, 31));
    // its weeks are as high as all others, so that their numbers are beside them
    window.frame(vec![], |ui| {
        Calendar::new("Trip", &mut day).now(today()).show(ui);
    });
    let last = window.rect("Friday, 9999-12-31").height();
    let mut day = Some(today());
    window.frame(vec![], |ui| {
        Calendar::new("Other", &mut day).now(today()).show(ui);
    });
    assert_eq!(window.rect("Friday, 2027-01-01, today").height(), last);
}

#[test]
fn a_field_for_a_day_opens_the_calendar() {
    let (mut window, mut day, mut is_changed) = (Window::new(), Some(today()), false);
    let mut add = |ui: &mut Ui| {
        let calendar = Calendar::new("Start", &mut day).now(today());
        is_changed |= calendar.field(ui);
    };
    window.click("Start", &mut add);
    for _ in 0..3 {
        window.frame(vec![], &mut add);
    }
    window.press(Key::ArrowDown, &mut add);
    window.frame(vec![], &mut add);
    window.press(Key::Enter, &mut add);
    window.frame(vec![], &mut add);
    window.frame(vec![], &mut add);
    assert!(window.all("Friday, 2027-01-08").is_empty());
    assert!(is_changed);
    assert_eq!(day, Day::new(2027, 1, 8));
}

#[test]
fn a_number_can_be_written_and_pressed() {
    let (mut window, mut wide) = (Window::new(), 100.0);
    let mut add = |ui: &mut Ui| {
        let _ = Button::new("Other").show(ui);
        Number::new("Width", &mut wide, 1.0..=200.0)
            .unit(" px")
            .show(ui);
    };
    window.click("More", &mut add);
    window.click("More", &mut add);
    window.click("Less", &mut add);
    window.press(Key::Tab, &mut add);
    window.press(Key::Tab, &mut add);
    window.press(Key::ArrowUp, &mut add);
    let value = |window: &Window| window.all("Width")[0].numeric_value();
    window.frame(vec![], &mut add);
    assert_eq!(value(&window), Some(102.0));
    // what is written takes the place of all of it, and the range counts
    for (typed, number) in [("37,5", 37.5), ("many", 37.5), ("900", 200.0)] {
        window.press(Key::Tab, &mut add);
        window.frame(vec![], &mut add);
        window.press(Key::Tab, &mut add);
        window.frame(vec![Event::Text(typed.into())], &mut add);
        window.press(Key::Enter, &mut add);
        window.frame(vec![], &mut add);
        assert_eq!(value(&window), Some(number), "{typed}");
    }
    assert_eq!(wide, 200.0);
}

#[test]
fn a_button_that_is_held_goes_on() {
    let (mut window, mut count) = (Window::new(), 0.0);
    let mut add = |ui: &mut Ui| {
        Number::new("Copies", &mut count, 0.0..=99.0).show(ui);
    };
    window.frame(vec![], &mut add);
    let at = window.rect("More").center();
    let button = |pressed| Event::PointerButton {
        pos: at,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    window.frame(vec![Event::PointerMoved(at)], &mut add);
    window.frame(vec![button(true)], &mut add);
    for _ in 0..50 {
        window.frame(vec![], &mut add);
    }
    window.frame(vec![button(false)], &mut add);
    window.frame(vec![], &mut add);
    // (a second, of which the first 0.4 s are for people who only press it)
    assert!((7.0..=11.0).contains(&count), "{count}");
}

#[test]
fn a_split_button_has_a_usual_and_other_ways() {
    use crate::menu::Command;
    let mut window = Window::new();
    let mut chosen = Vec::new();
    let mut add = |ui: &mut Ui| {
        let others = [Command::new("as", "Save as").into()];
        chosen.extend(Button::new("Save").split(ui, "save", &others));
        chosen.extend(Button::new("Sort").menu(ui, &others));
    };
    window.click("Save", &mut add);
    for name in ["More ways to save", "Sort"] {
        window.click(name, &mut add);
        window.frame(vec![], &mut add);
        window.click("Save as", &mut add);
        window.frame(vec![], &mut add);
    }
    assert_eq!(chosen, ["save", "as", "as"]);
}

#[test]
fn what_is_folded_can_be_opened() {
    let mut window = Window::new();
    let mut add = |ui: &mut Ui| {
        fold(ui, "Printing", "A4", false, |ui| ui.label("Paper"));
        fold(ui, "People", "", true, |ui| person(ui, "Ada", None, 36.0));
    };
    window.frame(vec![], &mut add);
    assert!(window.all("Ada").len() == 1);
    assert_eq!(window.all("Printing")[0].is_expanded(), Some(false));
    window.click("Printing", &mut add);
    window.time += 1.0;
    window.frame(vec![], &mut add);
    assert_eq!(window.all("Printing")[0].is_expanded(), Some(true));
}

#[test]
fn messages_have_room_for_what_is_around_them() {
    let mut window = Window::new();
    window.size = vec2(240.0, 700.0);
    window.frame(vec![], |ui| {
        let long = "Try to reach the server of the library again";
        banner(ui, Kind::Warning, "No connection", Some(Button::new(long)));
        empty(
            ui,
            crate::icon::TRASH,
            "Nothing here",
            "",
            Some(Button::new("Open Home")),
        );
        Button::new("Below").show(ui);
    });
    assert!(
        window
            .rect("Try to reach the server of the library again")
            .right()
            <= 240.0
    );
    assert!(window.rect("Below").top() >= window.rect("Open Home").bottom());
}

#[test]
fn messages_fit_into_every_width() {
    for width in [200.0, 400.0, 800.0] {
        let (mut window, mut count) = (Window::new(), 0);
        window.size = vec2(width, 600.0);
        let mut add = |ui: &mut Ui| {
            let words = "No connection. You see what was saved last.";
            let again = Some(Button::new("Try again"));
            count += i32::from(banner(ui, Kind::Warning, words, again));
            banner(ui, Kind::Bad, "It can't be saved", None);
            let words = "Files that you delete are here for 30 days.";
            let home = Some(Button::new("Open Home"));
            count += i32::from(empty(ui, crate::icon::TRASH, "Nothing here", words, home));
            link(ui, "Source", "https://example.org");
        };
        window.click("Try again", &mut add);
        window.click("Open Home", &mut add);
        let whole = Rect::from_min_size(Pos2::ZERO, window.size);
        for name in ["Try again", "Open Home", "Source", "It can't be saved"] {
            assert!(whole.contains_rect(window.rect(name)), "{name} at {width}");
        }
        assert_eq!(count, 2);
    }
}

#[test]
fn a_color_can_be_chosen_pulled_and_written() {
    use egui::Color32;
    let mut window = Window::new();
    let mut color = Color32::from_rgb(0x35, 0x84, 0xe4);
    let mut add = |ui: &mut Ui| PickColor::new("Color", &mut color).show(ui);
    let mut go = |window: &mut Window, name: &str| {
        window.click(name, |ui| {
            add(ui);
        });
        window.frame(vec![], |ui| {
            add(ui);
        });
    };
    go(&mut window, "Color");
    go(&mut window, "#E62D42");
    go(&mut window, "Color");
    // (the middle of the field)
    go(&mut window, "How strong and how light");
    let mut add = |ui: &mut Ui| {
        PickColor::new("Color", &mut color).show(ui);
    };
    window.frame(vec![], &mut add);
    assert!(window.all("#E62D42").len() == 1);
    window.press(Key::Escape, &mut add);
    assert!(
        color.r() > 110 && color.r() < 140 && color.g() < 110,
        "{color:?}"
    );
}

#[test]
fn text_with_several_lines_takes_enter() {
    let (mut window, mut note) = (Window::new(), String::new());
    let mut add = |ui: &mut Ui| {
        Field::new("Note", &mut note).lines(3).show(ui);
    };
    window.press(Key::Tab, &mut add);
    window.frame(vec![Event::Text("One".into())], &mut add);
    window.press(Key::Enter, &mut add);
    window.frame(vec![Event::Text("Two".into())], &mut add);
    assert!(window.rect("Note").height() > 50.0);
    assert_eq!(note, "One\nTwo");
}

#[test]
fn a_secret_stays_one_even_with_several_lines() {
    let (mut window, mut secret) = (Window::new(), "hunter2".to_owned());
    window.frame(vec![], |ui| {
        Field::new("Password", &mut secret)
            .lines(3)
            .secret()
            .show(ui);
    });
    assert!(window.rect("Password").height() < 50.0);
    let shows = |shape: &egui::epaint::ClippedShape| match &shape.shape {
        egui::Shape::Text(text) => text.galley.text().contains("hunter2"),
        _ => false,
    };
    assert!(!window.shapes.iter().any(shows));
}

#[test]
fn all_shortcuts_can_be_searched() {
    use crate::menu::{Command, Item};
    let menu = [Item::Menu(
        crate::icon::FILE,
        "File".into(),
        vec![
            Command::new(1, "New window")
                .keys(Modifiers::COMMAND, Key::N)
                .into(),
            Command::new(2, "Without keys").into(),
        ],
    )];
    let (mut window, mut is_open) = (Window::new(), true);
    let mut add = |ui: &mut Ui| {
        let dialog = Dialog::<()>::new("keys", "Shortcuts");
        dialog.show(ui.ctx(), &mut is_open, |ui| {
            shortcuts(ui, &menu, &[("Move the window", "Super+drag")]);
        });
    };
    for _ in 0..3 {
        window.frame(vec![], &mut add);
    }
    assert_eq!(window.all("New window, Ctrl+N").len(), 1);
    assert_eq!(window.all("Move the window, Super+drag").len(), 1);
    // the search has the keyboard at once
    window.frame(vec![Event::Text("move".into())], &mut add);
    window.frame(vec![], &mut add);
    assert!(window.all("New window, Ctrl+N").is_empty());
    assert_eq!(window.all("Move the window, Super+drag").len(), 1);
}

#[test]
fn the_list_of_shortcuts_scrolls_with_the_keyboard() {
    use crate::menu::{Command, Item};
    let command = |n: u32| {
        let keys = Command::new(n, format!("Command {n}")).keys(Modifiers::COMMAND, Key::N);
        Item::Command(keys)
    };
    let mut menu: Vec<Item<u32>> = (0..60).map(command).collect();
    // (this isn't a key)
    menu.push(Command::new(99, "Inbox").says("3 new").into());
    let mut window = Window::new();
    let mut add = |ui: &mut Ui| shortcuts(ui, &menu, &[]);
    window.frame(vec![], &mut add);
    assert!(window.all("Inbox, 3 new").is_empty());
    let before = window.rect("Command 0, Ctrl+N").top();
    window.press(Key::Tab, &mut add);
    window.press(Key::Tab, &mut add);
    window.press(Key::ArrowDown, &mut add);
    window.frame(vec![], &mut add);
    let now = window.rect("Command 0, Ctrl+N").top();
    assert!((before - now - 34.0).abs() < 1.0, "{before} {now}");
    window.press(Key::End, &mut add);
    window.frame(vec![], &mut add);
    assert!(window.rect("Command 59, Ctrl+N").bottom() < 600.0);
}

#[test]
fn a_saved_number_can_be_anything() {
    let mut window = Window::new();
    let (mut value, mut changes) = (f64::NAN, 0);
    let mut add = |ui: &mut Ui| {
        changes += usize::from(Number::new("Size", &mut value, 2.0..=9.0).show(ui));
    };
    for _ in 0..3 {
        window.frame(vec![], &mut add);
    }
    window.click("More", &mut add);
    assert_eq!((value, changes), (3.0, 1));

    // Enter takes the number that is shown, and looking at it changes nothing
    for (key, result) in [(Key::Enter, (2.0, 1)), (Key::Tab, (0.0, 0))] {
        let mut window = Window::new();
        let (mut value, mut changes) = (f64::NAN, 0);
        let mut add = |ui: &mut Ui| {
            changes += usize::from(Number::new("Size", &mut value, 2.0..=9.0).show(ui));
        };
        window.frame(vec![], &mut add);
        window.press(Key::Tab, &mut add);
        window.press(key, &mut add);
        window.frame(vec![], &mut add);
        let value = if value.is_nan() { 0.0 } else { value };
        assert_eq!((value, changes), result, "{key:?}");
    }
}

#[test]
fn the_arrow_keys_go_through_the_colors() {
    let mut window = Window::new();
    let mut color = egui::Color32::from_rgb(0xe6, 0x2d, 0x42);
    let mut add = |ui: &mut Ui| {
        PickColor::new("Color", &mut color).show(ui);
    };
    window.click("Color", &mut add);
    window.frame(vec![], &mut add);
    let (red, yellow) = (window.rect("#E62D42"), window.rect("#E5A50A"));
    let at = |window: &Window| {
        let focused = window.ctx.memory(|memory| memory.focused());
        let item = focused.and_then(|id| window.ctx.read_response(id));
        item.map(|item| item.rect.center())
    };
    for _ in 0..20 {
        if at(&window).is_some_and(|at| red.contains(at)) {
            break;
        }
        window.press(Key::Tab, &mut add);
    }
    window.press(Key::ArrowRight, &mut add);
    window.press(Key::ArrowRight, &mut add);
    assert!(at(&window).is_some_and(|at| yellow.contains(at)));
}

#[test]
fn what_is_beside_a_field_never_covers_it() {
    for text in ["", "11"] {
        let (mut window, mut text) = (Window::new(), text.to_owned());
        let mut field = Rect::NOTHING;
        window.frame(vec![], |ui| {
            ui.horizontal(|ui| {
                field = ui.available_rect_before_wrap();
                Field::search("Find", &mut text).width(200.0).show(ui);
                Button::new("New").show(ui);
            });
        });
        let end = field.left() + 200.0;
        assert!(window.rect("New").left() >= end + 10.0, "{text:?}");
    }
}

#[test]
fn the_ring_is_only_there_for_people_who_use_the_keyboard() {
    let mut window = Window::new();
    let mut add = |ui: &mut Ui| {
        Button::new("Copy").show(ui);
        Button::new("Paste").show(ui);
    };
    window.frame(vec![], &mut add);
    let has_ring = |window: &Window| {
        let ring = style::ring(&window.ctx.global_style().visuals);
        let is_ring = |shape: &egui::epaint::ClippedShape| match &shape.shape {
            egui::Shape::Rect(rect) => rect.stroke == ring,
            _ => false,
        };
        window.shapes.iter().any(is_ring)
    };
    let at = window.rect("Copy").center();
    window.drag(at, at, &mut add);
    assert!(!has_ring(&window));
    window.press(Key::Tab, &mut add);
    window.frame(vec![], &mut add);
    assert!(has_ring(&window));
    let at = window.rect("Paste").center();
    window.drag(at, at, &mut add);
    window.frame(vec![], &mut add);
    assert!(!has_ring(&window));
}

#[test]
fn what_moves_is_as_smooth_as_the_screen() {
    type Add = fn(&mut Ui);
    let all: [(&str, Add); 4] = [
        ("spinner", |ui| spinner(ui, "Reading")),
        ("progress", |ui| Progress::new("Looking", None).show(ui)),
        ("button", |ui| {
            Button::new("Sync").busy(true).show(ui);
        }),
        ("thing", |ui| {
            let doing = Doing::new(How::Arrives, "Copying", None);
            let picture = Picture::Icon(crate::icon::FILE, egui::Color32::WHITE);
            Thing::new(picture, "File").doing(Some(&doing)).tile(ui);
        }),
    ];
    for (name, add) in all {
        let wakes = |above: f32, is_calm: bool, saves_power: bool| {
            let mut window = Window::new();
            let look = crate::look::look(&window.ctx);
            crate::look::set_look(
                &window.ctx,
                crate::look::Look {
                    is_calm,
                    saves_power,
                    ..look
                },
            );
            for _ in 0..20 {
                window.frame(vec![], |ui| {
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        ui.add_space(above);
                        add(ui);
                    });
                });
            }
            window.wakes
        };
        assert_eq!(
            wakes(0.0, false, false),
            std::time::Duration::ZERO,
            "{name}"
        );
        // (what nobody sees doesn't draw the window again)
        assert!(
            !wakes(2000.0, false, false).is_zero(),
            "{name} is scrolled away"
        );
        assert!(!wakes(0.0, true, false).is_zero(), "{name} stands still");
        let saving = wakes(0.0, false, true).as_secs_f32();
        assert!((0.02..0.05).contains(&saving), "{name} saves power");
    }
}
