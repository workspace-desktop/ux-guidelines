use super::*;
use crate::icon;
use crate::menu::{Command, Item};

/// A list of names in a window, and what somebody did in it.
struct Names {
    window: Window,
    names: Vec<String>,
    picked: Picked<String>,
    order: Order,
    did: Vec<Did<String, &'static str>>,
    how: How,
}

#[derive(Clone, Copy, PartialEq)]
enum How {
    Rows,
    Table,
    Tree,
    Tiles,
    One,
}

const COLUMNS: [Column; 3] = [
    Column::new("Name", 0.0),
    Column::new("Size", 90.0).at_end(),
    Column::new("Kind", 110.0),
];

impl Names {
    fn new(names: &str, how: How) -> Self {
        let mut list = Self {
            window: Window::new(),
            names: names.split(' ').map(String::from).collect(),
            picked: Picked::default(),
            order: Order::default(),
            did: Vec::new(),
            how,
        };
        list.frame(vec![]);
        list
    }

    fn frame(&mut self, events: Vec<Event>) {
        let (names, picked, order) = (&self.names, &mut self.picked, &mut self.order);
        let (did, how) = (&mut self.did, self.how);
        self.window.frame(events, |ui| {
            let menu = |on: Option<&String>, _: &Picked<String>| -> Vec<Item<&'static str>> {
                let name = if on.is_some() {
                    "Of this"
                } else {
                    "Of the list"
                };
                vec![Command::new(name, name).icon(icon::FILE).into()]
            };
            let empty = |ui: &mut Ui| {
                crate::parts::empty(ui, icon::FILE, "No names", "", None);
            };
            let list = List::new("Names", picked).menu(menu).empty(empty);
            let list = match how {
                How::Rows => list,
                How::Table => list.columns(&COLUMNS, order),
                How::Tree => list.tree(),
                How::Tiles => list.tiles(),
                How::One => list.only_one(),
            };
            did.extend(list.show(
                ui,
                names.len(),
                |n| names[n].clone(),
                |n| {
                    let picture = Picture::Icon(icon::FILE, egui::Color32::GRAY);
                    let name = names[n].as_str();
                    // (in a tree, each dot is one level down, and capitals can be opened)
                    let thing = Thing::new(picture, name).level(name.matches('.').count());
                    let thing = thing.cells(["5 kB", "Text"]);
                    match name.ends_with('+') || name.ends_with('-') {
                        true => thing.folds(name.ends_with('-')),
                        false => thing,
                    }
                },
            ));
        });
    }

    fn at(&self, name: &str) -> Pos2 {
        let label = |it: &str| it.split(", ").next() == Some(name);
        let found = self.window.nodes.iter().find(|node| {
            node.label().is_some_and(label) && node.bounds().is_some_and(|at| at.width() > 50.0)
        });
        let at = found.and_then(|node| node.bounds());
        let at = at.unwrap_or_else(|| panic!("{name} isn't there"));
        pos2((at.x0 + at.x1) as f32 / 2.0, (at.y0 + at.y1) as f32 / 2.0)
    }

    fn pointer(&mut self, at: Pos2, button: PointerButton, pressed: bool, modifiers: Modifiers) {
        // (egui takes the modifiers from there)
        let press = Event::PointerButton {
            pos: at,
            button,
            pressed,
            modifiers,
        };
        self.window.modifiers = modifiers;
        self.frame(vec![Event::PointerMoved(at), press]);
        self.window.modifiers = Modifiers::NONE;
    }

    fn click_at(&mut self, at: Pos2, button: PointerButton, modifiers: Modifiers) {
        self.pointer(at, button, true, modifiers);
        self.pointer(at, button, false, modifiers);
        self.window.time += 1.0;
        self.frame(vec![]);
    }

    fn click(&mut self, name: &str, modifiers: Modifiers) {
        self.click_at(self.at(name), PointerButton::Primary, modifiers);
    }

    fn key(&mut self, key: Key, modifiers: Modifiers) {
        self.window.modifiers = modifiers;
        for pressed in [true, false] {
            self.frame(vec![Event::Key {
                key,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers,
            }]);
        }
        self.window.modifiers = Modifiers::NONE;
        self.frame(vec![]);
    }

    /// What is chosen, in the order of the list.
    fn chosen(&self) -> String {
        let all = self.names.iter().filter(|name| self.picked.has(name));
        all.map(String::as_str).collect::<Vec<_>>().join(" ")
    }
}

const NONE: Modifiers = Modifiers::NONE;
const SHIFT: Modifiers = Modifiers::SHIFT;
const CTRL: Modifiers = Modifiers {
    ctrl: true,
    command: true,
    ..Modifiers::NONE
};

#[test]
fn ctrl_and_shift_choose_several() {
    let mut list = Names::new("a b c d e f", How::Rows);
    list.click("b", NONE);
    assert_eq!(list.chosen(), "b");
    list.click("d", SHIFT);
    assert_eq!(list.chosen(), "b c d");
    list.click("f", CTRL);
    assert_eq!(list.chosen(), "b c d f");
    list.click("c", CTRL);
    assert_eq!(list.chosen(), "b d f");
    // from the one that was clicked last
    list.click("a", SHIFT);
    assert_eq!(list.chosen(), "a b c");
    list.click("e", NONE);
    assert_eq!(list.chosen(), "e");

    let mut list = Names::new("a b c", How::One);
    list.click("a", NONE);
    list.click("c", SHIFT);
    assert_eq!(list.chosen(), "c");
    list.click("b", CTRL);
    assert_eq!(list.chosen(), "b");
}

#[test]
fn the_keyboard_can_do_the_same() {
    let mut list = Names::new("a b c d e f", How::Rows);
    list.click("b", NONE);
    list.key(Key::ArrowDown, NONE);
    assert_eq!(list.chosen(), "c");
    list.key(Key::ArrowDown, SHIFT);
    assert_eq!(list.chosen(), "c d");
    // Ctrl only moves, and Space chooses
    list.key(Key::ArrowDown, CTRL);
    list.key(Key::ArrowDown, CTRL);
    assert_eq!(list.chosen(), "c d");
    list.key(Key::Space, CTRL);
    assert_eq!(list.chosen(), "c d f");
    list.key(Key::A, CTRL);
    assert_eq!(list.chosen(), "a b c d e f");
    list.key(Key::Escape, NONE);
    assert_eq!(list.chosen(), "");
    list.key(Key::Home, NONE);
    list.key(Key::ArrowUp, NONE);
    assert_eq!(list.chosen(), "a");
    list.key(Key::End, NONE);
    list.key(Key::ArrowDown, NONE);
    assert_eq!(list.chosen(), "f");
    list.key(Key::Enter, NONE);
    assert_eq!(list.did, [Did::Open("f".into())]);
}

#[test]
fn arrow_keys_go_through_a_grid() {
    let mut list = Names::new("a b c d e f g h", How::Tiles);
    // (800 wide: five side by side)
    assert_eq!(list.at("a").y, list.at("e").y);
    assert!(list.at("f").y > list.at("a").y);
    list.click("b", NONE);
    for (key, to) in [
        (Key::ArrowRight, "c"),
        (Key::ArrowDown, "h"),
        (Key::ArrowDown, "h"),
        (Key::ArrowUp, "c"),
        (Key::ArrowUp, "c"),
        (Key::ArrowRight, "d"),
        // (nothing is below it, but there is another line)
        (Key::ArrowDown, "h"),
        (Key::ArrowLeft, "g"),
    ] {
        list.key(key, NONE);
        assert_eq!(list.chosen(), to, "{key:?}");
    }
}

#[test]
fn the_choice_stays_with_the_thing_and_not_with_its_place() {
    let mut list = Names::new("a b c d", How::Rows);
    list.click("b", NONE);
    list.names.reverse();
    list.frame(vec![]);
    assert_eq!(list.chosen(), "b");
    list.key(Key::ArrowDown, NONE);
    assert_eq!(list.chosen(), "a");
    // what is gone isn't chosen, and the keyboard is where it was
    list.click("c", NONE);
    list.names.retain(|name| name != "c");
    let names = list.names.clone();
    list.picked.retain(|name| names.contains(name));
    list.frame(vec![]);
    assert!(list.picked.is_empty());
    list.key(Key::ArrowDown, NONE);
    assert_eq!(list.chosen(), "a");
    // nothing at all
    list.names.clear();
    list.picked.clear();
    list.frame(vec![]);
    list.key(Key::ArrowDown, NONE);
}

#[test]
fn a_near_miss_costs_nothing() {
    let mut list = Names::new("a b c", How::Rows);
    list.click("a", NONE);
    list.click("b", CTRL);
    let gap = list.at("a").lerp(list.at("b"), 0.5);
    let below = pos2(100.0, 500.0);
    for free in [gap, pos2(790.0, list.at("b").y), below] {
        list.click_at(free, PointerButton::Primary, CTRL);
        list.click_at(free, PointerButton::Primary, SHIFT);
        assert_eq!(list.chosen(), "a b", "{free}");
    }
    // a right click there has the menu of the list, and keeps what is chosen
    list.click_at(gap, PointerButton::Secondary, NONE);
    assert_eq!(list.chosen(), "a b");
    let menu = list.window.rect("Of the list").center();
    list.click_at(menu, PointerButton::Primary, NONE);
    assert_eq!(list.did, [Did::Menu("Of the list")]);
    list.click_at(below, PointerButton::Primary, NONE);
    assert_eq!(list.chosen(), "");
}

#[test]
fn a_right_click_chooses_what_it_is_on() {
    let mut list = Names::new("a b c", How::Rows);
    for (on, chosen) in [("a", "a"), ("b", "b")] {
        list.click_at(list.at(on), PointerButton::Secondary, NONE);
        assert_eq!(list.chosen(), chosen);
        let menu = list.window.rect("Of this").center();
        list.click_at(menu, PointerButton::Primary, NONE);
        assert_eq!(list.did.pop(), Some(Did::Menu("Of this")));
    }
    // several stay chosen if it is on one of them
    list.click("c", SHIFT);
    list.click_at(list.at("b"), PointerButton::Secondary, NONE);
    assert_eq!(list.chosen(), "b c");
    list.key(Key::Escape, NONE);
    // the keyboard opens it too, beside the thing
    list.key(Key::F10, SHIFT);
    let (menu, row) = (list.window.rect("Of this"), list.at("b"));
    assert!((menu.top() - row.y).abs() < 40.0, "{menu} for {row}");
}

#[test]
fn a_frame_around_things_chooses_them() {
    for how in [How::Rows, How::Tiles] {
        let mut list = Names::new("a b c d", how);
        let from = pos2(780.0, 400.0);
        let to = match how {
            How::Rows => list.at("b") + vec2(0.0, 5.0),
            _ => list.at("c"),
        };
        list.pointer(from, PointerButton::Primary, true, NONE);
        list.frame(vec![Event::PointerMoved(from.lerp(to, 0.5))]);
        list.frame(vec![Event::PointerMoved(to)]);
        let all = if how == How::Rows { "b c d" } else { "c d" };
        assert_eq!(list.chosen(), all);
        // what is outside again isn't chosen any more
        list.frame(vec![Event::PointerMoved(from)]);
        assert_eq!(list.chosen(), "");
        list.frame(vec![Event::PointerMoved(to)]);
        list.pointer(to, PointerButton::Primary, false, NONE);
        list.frame(vec![]);
        assert_eq!(list.chosen(), all);
    }
}

#[test]
fn a_double_click_opens() {
    let mut list = Names::new("a b", How::Rows);
    let at = list.at("b");
    for pressed in [true, false, true, false] {
        list.pointer(at, PointerButton::Primary, pressed, NONE);
    }
    assert_eq!(list.did, [Did::Open("b".into())]);
}

#[test]
fn a_tree_opens_and_closes_with_the_arrow_keys() {
    let mut list = Names::new("a+ b- .c .d- ..e f", How::Tree);
    list.click("a+", NONE);
    list.key(Key::ArrowLeft, NONE);
    assert_eq!(list.did, []);
    list.key(Key::ArrowRight, NONE);
    assert_eq!(list.did.pop(), Some(Did::Fold("a+".into())));
    list.click("..e", NONE);
    for to in [".d-", "b-"] {
        // (to what it is in, and only then closed)
        list.key(Key::ArrowLeft, NONE);
        assert_eq!(list.chosen(), to);
        list.key(Key::ArrowLeft, NONE);
        assert_eq!(list.did.pop(), Some(Did::Fold(to.into())));
        if to == ".d-" {
            list.click(".c", NONE);
        }
    }
    list.key(Key::ArrowRight, NONE);
    assert_eq!(list.chosen(), ".c");
    // the arrow can be clicked, and that chooses nothing
    let at = pos2(8.0 + 8.0, list.at("a+").y);
    list.click_at(at, PointerButton::Primary, NONE);
    assert_eq!(list.did.pop(), Some(Did::Fold("a+".into())));
    assert_eq!(list.chosen(), ".c");

    // one that is open and empty has nothing to go into, also as the last one
    let mut list = Names::new("a- b-", How::Tree);
    for name in ["a-", "b-"] {
        list.click(name, NONE);
        list.key(Key::ArrowRight, NONE);
        assert_eq!((list.chosen().as_str(), list.did.len()), (name, 0));
    }
}

#[test]
fn typing_goes_to_a_name() {
    let mut list = Names::new("ant bear bee cat", How::Rows);
    list.click("ant", NONE);
    let text = |text: &str| vec![Event::Text(text.into())];
    list.frame(text("b"));
    assert_eq!(list.chosen(), "bear");
    list.frame(text("e"));
    list.frame(text("e"));
    assert_eq!(list.chosen(), "bee");
    list.window.time += 2.0;
    // the same letter goes through all of them
    list.frame(text("b"));
    assert_eq!(list.chosen(), "bear");
    list.frame(text("b"));
    assert_eq!(list.chosen(), "bee");
}

#[test]
fn a_new_name_is_typed_in_place() {
    let mut list = Names::new("a.txt b.txt", How::Rows);
    list.picked.rename("b.txt".into(), "b.txt");
    for _ in 0..3 {
        list.frame(vec![]);
    }
    // only the name is marked, without its ending
    list.frame(vec![Event::Text("new".into())]);
    list.key(Key::Enter, NONE);
    let did = Did::Rename("b.txt".into(), "new.txt".into());
    assert_eq!(list.did, [did]);
    // the keyboard is in the list again, and Enter didn't open anything
    list.key(Key::ArrowUp, NONE);
    assert_eq!(list.chosen(), "a.txt");

    list.did.clear();
    list.picked.rename("a.txt".into(), "a.txt");
    list.frame(vec![]);
    list.frame(vec![Event::Text("x".into())]);
    list.key(Key::Escape, NONE);
    assert_eq!(list.did, []);
    assert!(list.window.all("New name").is_empty());
}

#[test]
fn a_table_sorts_and_its_columns_can_be_changed() {
    let mut list = Names::new("a b", How::Table);
    let head = list.window.rect("Size");
    list.click_at(head.center(), PointerButton::Primary, NONE);
    assert_eq!((list.order.by, list.order.is_down), (1, false));
    let head = list.window.rect("Size, sorted");
    list.click_at(head.center(), PointerButton::Primary, NONE);
    assert_eq!((list.order.by, list.order.is_down), (1, true));
    // the line stays under the pointer
    let (from, by) = (pos2(head.left() + 2.0, head.center().y), vec2(-50.0, 0.0));
    list.pointer(from, PointerButton::Primary, true, NONE);
    list.frame(vec![Event::PointerMoved(from + by)]);
    list.pointer(from + by, PointerButton::Primary, false, NONE);
    list.frame(vec![]);
    let now = list.window.rect("Size, sorted from the end");
    assert!(
        (now.left() - head.left() + 50.0).abs() < 3.0,
        "{now} was {head}"
    );
    assert_eq!(now.right(), head.right());

    // a saved width can be anything, and the last column leaves first
    list.order.widths = vec![f32::NAN, 1e9];
    list.window.size.x = 320.0;
    list.frame(vec![]);
    list.frame(vec![]);
    assert!(list.window.all("Kind").is_empty());
    let at = list.window.rect("Name");
    assert!(at.width() > 100.0);

    // each width is for its own column, also after one that can't be
    let mut list = Names::new("a b", How::Table);
    let usual = list.window.rect("Size").width();
    list.order.widths = vec![f32::NAN, 200.0];
    list.frame(vec![]);
    list.frame(vec![]);
    assert_eq!(list.window.rect("Size").width(), usual);
    assert!((list.window.rect("Kind").width() - 200.0).abs() < 20.0);
}

#[test]
fn a_million_things_are_no_problem() {
    let mut window = Window::new();
    let mut picked = Picked::default();
    let asked = std::cell::Cell::new(0);
    let count = 1_000_000;
    let show = |window: &mut Window, picked: &mut Picked<usize>, events| {
        window.frame(events, |ui| {
            let thing = |n: usize| {
                asked.set(asked.get() + 1);
                let picture = Picture::Icon(icon::FILE, egui::Color32::GRAY);
                Thing::new(picture, format!("File {n}"))
            };
            List::new("Files", picked).show(ui, count, |n| n, thing);
        });
    };
    show(&mut window, &mut picked, vec![]);
    picked.only(count - 1);
    for _ in 0..30 {
        show(&mut window, &mut picked, vec![]);
    }
    // the last one and the one before it are where they should be
    let (last, before) = (window.rect("File 999999"), window.rect("File 999998"));
    assert!((last.top() - before.top() - 36.0).abs() < 0.01);
    assert!(last.bottom() < 600.0, "{last}");
    assert!(
        asked.get() < 31 * 25,
        "{} things were asked for",
        asked.get()
    );
}

#[test]
fn a_list_is_one_stop_for_the_tab_key() {
    let mut list = Names::new("a b c d e f", How::Table);
    let mut stops = Vec::new();
    for _ in 0..8 {
        list.key(Key::Tab, NONE);
        stops.push(list.window.ctx.memory(|memory| memory.focused()));
    }
    let all: std::collections::HashSet<_> = stops.into_iter().flatten().collect();
    assert_eq!(all.len(), 2, "the names of the columns, and the list");
}

fn many(from: usize, to: usize) -> Vec<String> {
    (from..to).map(|n| format!("n{n}")).collect()
}

#[test]
fn a_new_name_stays_if_somebody_scrolls_away() {
    let mut list = Names::new("a", How::Rows);
    list.names = many(0, 200);
    list.picked.rename("n0".into(), "n0");
    list.frame(vec![]);
    list.frame(vec![Event::Text("ne".into())]);
    list.picked.jump(egui::Align::Max);
    for _ in 0..30 {
        list.frame(vec![]);
    }
    list.frame(vec![Event::Text("w".into())]);
    assert_eq!(list.did, []);
    list.key(Key::Enter, NONE);
    assert_eq!(list.did, [Did::Rename("n0".into(), "new".into())]);
}

#[test]
fn a_new_name_goes_on_while_others_come_into_the_list() {
    let mut list = Names::new("z", How::Rows);
    list.picked.rename("z".into(), "z");
    list.frame(vec![]);
    list.frame(vec![Event::Text("hal".into())]);
    list.names = many(0, 200);
    list.names.push("z".into());
    for _ in 0..30 {
        list.frame(vec![]);
    }
    // (it is in view again)
    assert!(list.window.rect("New name").bottom() < 600.0);
    list.frame(vec![Event::Text("f".into())]);
    list.key(Key::Enter, NONE);
    assert_eq!(list.did, [Did::Rename("z".into(), "half".into())]);
}

#[test]
fn a_new_name_that_nobody_wants_any_more_does_not_take_the_keyboard() {
    let mut list = Names::new("a b", How::Rows);
    list.picked.rename("new".into(), "new");
    list.frame(vec![]);
    list.click("a", NONE);
    list.names.push("new".into());
    list.frame(vec![]);
    list.frame(vec![]);
    assert!(list.window.all("New name").is_empty());
    assert_eq!(list.chosen(), "a");
}

#[test]
fn something_can_take_the_place_of_another_thing() {
    let mut list = Names::new("a b c d", How::Rows);
    list.click("b", NONE);
    list.picked.only("bb".into());
    list.frame(vec![]);
    list.names[1] = "bb".into();
    list.frame(vec![]);
    assert_eq!(list.chosen(), "bb");
    list.key(Key::ArrowDown, NONE);
    assert_eq!(list.chosen(), "c");
}

#[test]
fn something_can_come_into_the_list_later() {
    let mut list = Names::new("a b", How::Rows);
    list.picked.rename("n150".into(), "n150");
    for _ in 0..3 {
        // (the app leaves out what isn't there)
        list.picked.retain(|_| false);
        list.frame(vec![]);
    }
    // the keys work in the meantime, and Shift has no place to begin at
    list.names = many(0, 200);
    for _ in 0..30 {
        list.frame(vec![]);
    }
    assert_eq!(list.chosen(), "n150");
    assert_eq!(list.window.all("New name").len(), 1);

    let mut list = Names::new("a b c", How::Rows);
    list.click("b", NONE);
    list.picked.only("z".into());
    list.key(Key::ArrowDown, SHIFT);
    assert_eq!(list.chosen(), "a");
    // who chooses nothing doesn't want it any more
    list.picked.only("z".into());
    list.picked.clear();
    list.names.push("z".into());
    list.frame(vec![]);
    assert_eq!(list.chosen(), "");
    // and who chooses others doesn't either
    list.picked.only("y".into());
    list.picked.set(["a".into(), "b".into()]);
    list.names.push("y".into());
    list.frame(vec![]);
    assert_eq!(list.chosen(), "a b");
}

#[test]
fn something_late_is_found_without_anybody_doing_anything() {
    let mut list = Names::new("a b c", How::Rows);
    list.picked.only("bb".into());
    for _ in 0..320 {
        list.frame(vec![]);
    }
    let long = std::time::Duration::from_secs(1);
    // (the middle one is another one now, and nothing else tells that)
    list.names[1] = "bb".into();
    for _ in 0..50 {
        if list.picked.place().is_some() {
            break;
        }
        assert!(list.window.wakes < long, "it wakes up for it");
        list.window.time += list.window.wakes.as_secs_f64();
        list.frame(vec![]);
    }
    assert_eq!(list.chosen(), "bb");
    assert!(list.picked.place().is_some());
}

#[test]
fn what_is_gone_does_not_come_back_with_the_frame() {
    let mut list = Names::new("a b c d", How::Rows);
    list.click("a", NONE);
    let from = pos2(780.0, 400.0);
    let to = list.at("c");
    list.window.modifiers = CTRL;
    list.pointer(from, PointerButton::Primary, true, CTRL);
    list.window.modifiers = CTRL;
    list.frame(vec![Event::PointerMoved(from.lerp(to, 0.5))]);
    list.frame(vec![Event::PointerMoved(to)]);
    assert_eq!(list.chosen(), "a c d");
    list.picked.retain(|name| name != "a");
    list.frame(vec![Event::PointerMoved(to + vec2(0.0, 1.0))]);
    list.pointer(to, PointerButton::Primary, false, CTRL);
    list.frame(vec![]);
    assert_eq!(list.chosen(), "c d");
}

#[test]
fn a_name_that_is_cut_off_is_told_to_the_keyboard_too() {
    let long = "a_very_long_name_that_has_no_room_in_so_short_a_row.txt";
    let mut list = Names::new(&format!("a {long}"), How::Rows);
    list.window.size = vec2(200.0, 300.0);
    list.click("a", NONE);
    list.frame(vec![Event::PointerMoved(pos2(190.0, 290.0))]);
    let told = |list: &Names| {
        let is_it = |node: &&Node| node.value().is_some_and(|value| value.contains(long));
        list.window.nodes.iter().filter(is_it).count()
    };
    list.key(Key::ArrowDown, NONE);
    assert_eq!(told(&list), 0, "not on the way");
    for _ in 0..40 {
        list.frame(vec![]);
    }
    assert_eq!(told(&list), 1);
    list.key(Key::ArrowUp, NONE);
    list.frame(vec![]);
    assert_eq!(told(&list), 0);
}

#[test]
fn the_menu_key_is_for_what_is_chosen() {
    let mut list = Names::new("a b c", How::Rows);
    list.click("a", NONE);
    list.key(Key::ArrowDown, CTRL);
    assert_eq!(list.chosen(), "a");
    list.key(Key::Menu, NONE);
    assert_eq!(list.chosen(), "b");
    assert!(!list.window.all("Of this").is_empty());
    list.key(Key::Escape, NONE);
    list.key(Key::Escape, NONE);
    assert_eq!(list.chosen(), "");
    list.key(Key::Menu, NONE);
    assert!(!list.window.all("Of the list").is_empty());
    list.key(Key::Escape, NONE);

    // the arrow keys are for the menu, and not for the list
    list.click("b", NONE);
    list.key(Key::Menu, NONE);
    list.key(Key::ArrowDown, NONE);
    list.key(Key::Enter, NONE);
    assert_eq!(list.did, [Did::Menu("Of this")]);
    assert_eq!(list.chosen(), "b");

    // the app has chosen some, and the keyboard was nowhere
    let mut list = Names::new("a b c", How::Rows);
    list.picked.set(["b".to_owned(), "c".to_owned()]);
    list.key(Key::Tab, NONE);
    list.key(Key::Menu, NONE);
    assert_eq!(list.chosen(), "b c");
    assert!(!list.window.all("Of this").is_empty());
}

#[test]
fn an_empty_list_has_its_menu_and_keeps_the_keyboard() {
    let mut list = Names::new("a", How::Table);
    list.names.clear();
    list.frame(vec![]);
    assert!(!list.window.all("No names.").is_empty());
    list.click_at(pos2(400.0, 300.0), PointerButton::Secondary, NONE);
    assert!(!list.window.all("Of the list").is_empty());
    list.key(Key::Escape, NONE);
    for how in [NONE, SHIFT, CTRL] {
        for key in [Key::ArrowDown, Key::End, Key::A, Key::Enter] {
            list.key(key, how);
        }
    }
    assert_eq!(list.did, []);
}

#[test]
fn the_keyboard_stays_in_the_list_of_another_folder() {
    let mut window = Window::new();
    let mut picked = Picked::default();
    let mut show = |window: &mut Window, name: &str, events| {
        window.frame(events, |ui| {
            let picture = Picture::Icon(icon::FILE, egui::Color32::GRAY);
            List::new(name, &mut picked).show(ui, 3, |n| n, |_| Thing::new(picture, "x"));
        });
        window.ctx.memory(|memory| memory.focused())
    };
    show(&mut window, "Files in Home", vec![]);
    let before = show(&mut window, "Files in Home", vec![event(Key::Tab, true)]);
    let before = before.or_else(|| show(&mut window, "Files in Home", vec![]));
    assert!(before.is_some());
    for _ in 0..3 {
        show(&mut window, "Files in Music", vec![]);
    }
    let now = show(&mut window, "Files in Music", vec![]);
    assert!(now.is_some() && now != before);
}

#[test]
fn screen_readers_hear_what_is_chosen() {
    let mut list = Names::new("a b", How::Rows);
    list.click("b", NONE);
    let is_chosen = |name: &str| {
        let label = format!("{name}, 5 kB, Text");
        let node = list.window.all(&label)[0];
        // (it isn't a checkbox)
        assert_eq!(node.toggled(), None);
        node.is_selected()
    };
    assert_eq!((is_chosen("a"), is_chosen("b")), (Some(false), Some(true)));
    assert!(list.window.all("Names")[0].is_multiselectable());
}

#[test]
fn the_arrow_keys_go_through_the_names_of_the_columns() {
    let mut list = Names::new("a b", How::Table);
    list.key(Key::Tab, NONE);
    for _ in 0..3 {
        list.key(Key::ArrowRight, NONE);
    }
    list.key(Key::ArrowLeft, NONE);
    list.key(Key::Enter, NONE);
    assert_eq!(list.order.by, 1);
}

#[test]
fn a_column_does_not_push_the_names_away() {
    let mut list = Names::new("a b", How::Table);
    let (size, kind) = (list.window.rect("Size"), list.window.rect("Kind"));
    for column in [size, kind] {
        list.click_at(column.center(), PointerButton::Primary, NONE);
        // (a click doesn't bring the keyboard)
        list.key(Key::Tab, NONE);
        for _ in 0..80 {
            list.key(Key::ArrowRight, SHIFT);
        }
        for name in ["Name", "Size", "Kind"] {
            let is_it = |node: &&Node| node.label().is_some_and(|it| it.starts_with(name));
            let node = list.window.nodes.iter().find(is_it);
            let at = node.and_then(|node| node.bounds());
            assert!(at.is_some_and(|at| at.width() > 50.0), "{name}: {at:?}");
        }
    }
}

#[test]
fn the_keyboard_has_a_place_that_can_be_seen() {
    let mut list = Names::new("a b", How::Rows);
    let rings = |list: &Names| -> Vec<f32> {
        let ring = style::ring(&list.window.ctx.global_style().visuals);
        let all = list.window.shapes.iter().filter_map(|it| match &it.shape {
            egui::Shape::Rect(it) if it.stroke == ring => Some(it.rect.height()),
            _ => None,
        });
        all.collect()
    };
    assert!(rings(&list).is_empty());
    // the first thing has the ring, and nothing is chosen yet
    list.key(Key::Tab, NONE);
    assert_eq!((rings(&list), list.chosen().as_str()), (vec![30.0], ""));
    list.key(Key::ArrowDown, NONE);
    assert_eq!((rings(&list), list.chosen().as_str()), (vec![30.0], "b"));
    // another folder after a click has none, and nothing is ever around the whole list
    list.click("b", NONE);
    list.picked = Picked::default();
    list.frame(vec![]);
    assert!(rings(&list).is_empty());
    list.key(Key::A, CTRL);
    assert_eq!((rings(&list), list.chosen().as_str()), (vec![30.0], "a b"));
    // also if the things in a folder come later than the folder
    let names = std::mem::take(&mut list.names);
    list.picked = Picked::default();
    list.frame(vec![]);
    list.names = names;
    list.frame(vec![]);
    list.frame(vec![]);
    assert_eq!(rings(&list), [30.0]);
}

#[test]
fn all_can_be_chosen_without_scrolling_away() {
    let mut list = Names::new("n0", How::Rows);
    list.click("n0", NONE);
    list.names = many(0, 200);
    list.picked = Picked::default();
    list.picked.jump(egui::Align::Max);
    for _ in 0..30 {
        list.frame(vec![]);
    }
    list.key(Key::A, CTRL);
    for _ in 0..30 {
        list.frame(vec![]);
    }
    assert_eq!(list.chosen().split(' ').count(), 200);
    assert!(list.at("n199").y < 600.0);
}

#[test]
fn a_new_name_stays_while_the_folder_is_read_again() {
    let mut list = Names::new("a z b", How::Rows);
    list.picked.rename("z".into(), "z");
    list.frame(vec![]);
    list.frame(vec![Event::Text("hal".into())]);
    let names = std::mem::take(&mut list.names);
    for _ in 0..10 {
        list.frame(vec![]);
    }
    list.names = names.iter().rev().cloned().collect();
    list.frame(vec![]);
    list.frame(vec![]);
    list.frame(vec![Event::Text("f".into())]);
    assert_eq!(list.did, []);
    list.key(Key::Enter, NONE);
    assert_eq!(list.did, [Did::Rename("z".into(), "half".into())]);

    // if it doesn't come back, nobody can type there any more
    list.picked.rename("z".into(), "z");
    list.frame(vec![]);
    list.frame(vec![Event::Text("gone".into())]);
    list.names.retain(|name| name != "z");
    list.did.clear();
    for _ in 0..60 {
        list.frame(vec![]);
    }
    assert_eq!(list.did, [Did::Rename("z".into(), "gone".into())]);
    list.key(Key::ArrowDown, NONE);
    assert_eq!(list.did.len(), 1);
}

#[test]
fn nothing_takes_the_keyboard_from_somebody_who_has_gone_on() {
    for (key, how) in [(Key::A, CTRL), (Key::Tab, NONE)] {
        let mut list = Names::new("a b", How::Rows);
        list.click("a", NONE);
        list.picked.rename("new".into(), "new");
        list.frame(vec![]);
        list.key(key, how);
        list.names.push("new".into());
        list.frame(vec![]);
        list.frame(vec![]);
        assert!(list.window.all("New name").is_empty(), "{key:?}");
    }
}

#[test]
fn something_slow_still_gets_the_keyboard() {
    let mut list = Names::new("a b c d", How::Rows);
    list.click("b", NONE);
    list.picked.only("bb".into());
    for _ in 0..500 {
        list.frame(vec![]);
    }
    list.names[1] = "bb".into();
    for _ in 0..30 {
        list.frame(vec![]);
    }
    list.key(Key::ArrowDown, NONE);
    assert_eq!(list.chosen(), "c");
}
