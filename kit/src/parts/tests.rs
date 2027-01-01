use super::*;
use crate::style::Kind;
use egui::accesskit::{Node, Toggled};
use egui::{Context, Event, Key, Modifiers, PointerButton, Pos2, RawInput, pos2, vec2};

/// A window with something in it. The parts are found by the name that screen readers get.
struct Window {
    ctx: Context,
    time: f64,
    nodes: Vec<Node>,
}

impl Window {
    fn new() -> Self {
        let ctx = Context::default();
        crate::style::install(&ctx);
        ctx.enable_accesskit();
        Self {
            ctx,
            time: 0.0,
            nodes: Vec::new(),
        }
    }

    fn frame(&mut self, events: Vec<Event>, mut add: impl FnMut(&mut Ui)) {
        self.time += 0.02;
        let raw = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(800.0, 600.0))),
            time: Some(self.time),
            events,
            ..Default::default()
        };
        let mut output = self.ctx.run_ui(raw, |ui| add(ui));
        output.textures_delta.clear();
        let update = output.platform_output.accesskit_update;
        let nodes = update.map_or(Vec::new(), |update| update.nodes);
        self.nodes = nodes.into_iter().map(|(_, node)| node).collect();
    }

    fn all(&self, name: &str) -> Vec<&Node> {
        let has_name = |node: &&Node| node.label() == Some(name) && node.bounds().is_some();
        self.nodes.iter().filter(has_name).collect()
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
        let event = |pressed| Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        self.frame(vec![event(true)], &mut add);
        self.frame(vec![event(false)], &mut add);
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
        let dialog = Dialog::new("A question");
        let dialog = match self.can_harm {
            true => dialog.harm("delete", "Delete 3 files"),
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
    window.click("Close", &mut add);
    window.frame(vec![], &mut add);
    assert!(window.all("Close").is_empty());
    assert_eq!(chosen, None);
}

#[test]
fn the_button_of_a_notice_says_which_one() {
    let mut window = Window::new();
    let mut notices = Notices::default();
    for (n, kind) in [Kind::Bad, Kind::Good, Kind::Plain, Kind::Plain]
        .into_iter()
        .enumerate()
    {
        notices.offer(kind, "Something happened", n, &format!("Undo {n}"));
    }
    let mut chosen = None;
    let mut add = |ui: &mut Ui| chosen = chosen.or(notices.show(ui));
    window.frame(vec![], &mut add);
    window.frame(vec![], &mut add);
    // there is room for three, and the error isn't what goes
    assert!(window.all("Undo 1").is_empty());
    assert_eq!(window.all("Undo 0").len(), 1);
    window.click("Undo 2", &mut add);
    window.frame(vec![], &mut add);
    assert!(window.all("Undo 2").is_empty());
    assert_eq!(chosen, Some(2));
}

#[test]
fn a_form_starts_in_its_first_field_and_enter_there_answers_it() {
    let mut window = Window::new();
    let (mut name, mut other, mut is_open) = (String::new(), String::new(), true);
    let mut chosen = None;
    let mut add = |ui: &mut Ui| {
        let can_run = name.len() > 2;
        let button = Button::new("Rename").needs(can_run, "Write a longer name");
        let dialog = Dialog::new("Rename the folder").action("rename", button);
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
        let dialog = Dialog::new("Find").action((), Button::new("Find all"));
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
