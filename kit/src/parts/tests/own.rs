use super::*;
use crate::bottom::{Bottom, focus_filter};
use crate::frame::Side;
use crate::header::Header;
use crate::icon;
use crate::look::{Look, look, set_look};
use crate::menu::{Command, Item};
use crate::own::{Own, Slot};
use crate::second::Second;

const BACK: u8 = 4;
const TOP: u8 = 5;
const BOTTOM: u8 = 6;

fn show(own: &mut Own<u8>, filter: &mut String, ui: &mut Ui) {
    let all = [
        "Copy",
        "Reload",
        "Trash",
        "Print",
        "Back",
        "To the top",
        "To the bottom",
    ];
    let all = (0..).zip(all);
    let all = all.map(|(n, name)| Command::new(n, name).icon(icon::FILE));
    let all: Vec<Command<u8>> = all.collect();
    let of = |id: u8| all[usize::from(id)].clone();
    let menu: Vec<Item<u8>> = all.iter().cloned().map(Item::Command).collect();
    Header::new("Home", &menu).own(own).show(ui);
    Second::new().nav([of(BACK)]).own(own, &menu).show(ui);
    Bottom::new("10 items")
        .filter(filter)
        .jumps([of(TOP), of(BOTTOM)])
        .own(own, &menu)
        .show(ui);
}

struct Bars {
    window: Window,
    own: Own<u8>,
    filter: String,
}

impl Bars {
    fn new(buttons: [Vec<u8>; 3]) -> Self {
        let mut bars = Self {
            window: Window::new(),
            own: Own::new(buttons),
            filter: String::new(),
        };
        bars.own.change();
        bars.wait();
        bars
    }

    fn wait(&mut self) {
        for _ in 0..4 {
            (self.window).frame(vec![], |ui| show(&mut self.own, &mut self.filter, ui));
        }
    }

    fn drag(&mut self, from: Pos2, to: Pos2) {
        let Self {
            window,
            own,
            filter,
        } = self;
        window.drag(from, to, |ui| show(own, filter, ui));
        self.wait();
    }

    fn click(&mut self, name: &str) {
        let at = self.window.rect(name).center();
        self.drag(at, at);
    }

    /// The dot that is next to something, on its left or its right.
    fn dot(&self, name: &str, is_left: bool) -> Pos2 {
        let rect = self.window.rect(name);
        let all = self.window.all("Add something here").into_iter();
        let all = all
            .filter_map(|node| node.bounds())
            .map(|at| pos2((at.x0 + at.x1) as f32 / 2.0, (at.y0 + at.y1) as f32 / 2.0));
        let is_beside = |at: &Pos2| {
            let is_side = (at.x < rect.center().x) == is_left;
            is_side && (at.y - rect.center().y).abs() < 8.0
        };
        let far = |at: &Pos2| (at.x - rect.center().x).abs();
        let all = all.filter(is_beside);
        all.min_by(|a, b| far(a).total_cmp(&far(b))).unwrap()
    }

    /// Add something next to what is there.
    fn add(&mut self, name: &str, beside: &str, is_left: bool) {
        let dot = self.dot(beside, is_left);
        self.drag(dot, dot);
        // (and not something of that name that is in a bar already)
        let all = self.window.all(name).into_iter();
        let mut all = all.filter_map(|node| node.bounds());
        let at = all.find(|at| (at.y1 - at.y0 - 32.0).abs() < 1.0).unwrap();
        let at = pos2((at.x0 + at.x1) as f32 / 2.0, (at.y0 + at.y1) as f32 / 2.0);
        self.drag(at, at);
    }

    fn count(&self, name: &str) -> usize {
        self.window.all(name).len()
    }

    /// People's own buttons in each bar.
    fn buttons(&self) -> [Vec<u8>; 3] {
        let own = |slot: &Slot<u8>| match slot {
            Slot::Own(id) => Some(*id),
            _ => None,
        };
        let of = |bar: &Vec<Slot<u8>>| bar.iter().filter_map(own).collect();
        self.own.now().bars.each_ref().map(of)
    }
}

#[test]
fn buttons_can_be_added_moved_and_removed() {
    let mut bars = Bars::new([vec![], vec![0, 1], vec![]]);
    // to the other bars
    let below = bars.dot("Item count", false);
    bars.drag(bars.window.rect("Copy").center(), below);
    assert_eq!(bars.buttons(), [vec![], vec![1], vec![0]]);
    let above = bars.dot("Main menu", true);
    bars.drag(bars.window.rect("Copy").center(), above);
    assert_eq!(bars.buttons(), [vec![0], vec![1], vec![]]);
    // away from all of them
    bars.drag(bars.window.rect("Reload").center(), pos2(300.0, 300.0));
    assert_eq!(bars.buttons(), [vec![0], vec![], vec![]]);
    // a new one, which isn't one of those that are there
    let dot = bars.dot("Back", true);
    bars.drag(dot, dot);
    assert_eq!(bars.count("Copy"), 1, "only the button");
    assert_eq!(bars.count("Back"), 1, "only the button");
    bars.click("Trash");
    assert_eq!(bars.buttons(), [vec![0], vec![2], vec![]]);
    let rect = |bars: &Bars, name: &str| bars.window.rect(name);
    assert!(rect(&bars, "Trash").right() < rect(&bars, "Back").left());
    // with its menu, also past what has a fixed place
    bars.click("Trash");
    bars.click("Move right");
    assert!(rect(&bars, "Trash").left() > rect(&bars, "Back").right());
    bars.click("Copy");
    bars.click("Move to the bottom bar");
    assert_eq!(bars.buttons(), [vec![], vec![2], vec![0]]);
}

#[test]
fn what_is_between_two_spaces_is_in_the_middle_of_the_window() {
    let mut bars = Bars::new([vec![], vec![], vec![]]);
    // (in a narrower one, the filter and the information are in the way)
    bars.window.size.x = 1200.0;
    bars.wait();
    let middle = bars.window.ctx.content_rect().center().x;
    for (beside, is_left) in [("Main menu", true), ("Back", false), ("To the top", true)] {
        bars.add("Reload", beside, is_left);
        for side in [true, false] {
            // (the bottom bar has one already, which is before the button)
            if beside != "To the top" || !side {
                bars.add("Space", "Reload", side);
            }
        }
        for is_mirrored in [false, true] {
            let side = if is_mirrored { Side::Left } else { Side::Right };
            let now = look(&bars.window.ctx);
            set_look(&bars.window.ctx, Look { side, ..now });
            for is_on in [true, false] {
                assert_eq!(bars.own.is_on(), is_on);
                bars.wait();
                let at = bars.window.rect("Reload").center().x;
                assert!((at - middle).abs() < 1.0, "{at} next to {beside}, {side:?}");
                bars.own.change();
            }
        }
        set_look(&bars.window.ctx, Look::default());
        bars.wait();
        bars.click("Reload");
        bars.click("Remove");
    }
}

#[test]
fn in_a_mirrored_bar_everything_goes_where_its_dot_is() {
    let mut bars = Bars::new([vec![], vec![], vec![]]);
    let side = Side::Left;
    set_look(
        &bars.window.ctx,
        Look {
            side,
            ..Look::default()
        },
    );
    bars.wait();
    for beside in [
        "Back",
        "Main menu",
        "Item count",
        "Filter",
        "To the top",
        "To the bottom",
    ] {
        for is_left in [true, false] {
            bars.add("Reload", beside, is_left);
            let (new, old) = (bars.window.rect("Reload"), bars.window.rect(beside));
            let gap = if is_left {
                old.left() - new.right()
            } else {
                new.left() - old.right()
            };
            assert!((0.0..20.0).contains(&gap), "{gap} {beside} {is_left}");
            bars.click("Reload");
            bars.click("Remove");
        }
    }
}

#[test]
fn what_has_a_fixed_place_can_leave_and_comes_back_there() {
    let mut bars = Bars::new([vec![], vec![], vec![]]);
    let place = bars.window.rect("Back");
    for name in ["Back", "Item count", "Filter", "To the top"] {
        bars.click(name);
        bars.click("Remove");
        assert_eq!(bars.count(name), 0, "{name}");
    }
    assert_eq!(bars.own.now().gone.len(), 4);
    // at any dot
    bars.add("Back", "Main menu", true);
    assert_eq!(bars.window.rect("Back"), place);
    assert!(bars.buttons().iter().all(Vec::is_empty));
    // all of it, and not by accident
    bars.click("Restore standard");
    assert!(bars.own.is_standard());
    assert_eq!(bars.count("Item count"), 1);
    bars.click("Undo");
    assert_eq!(bars.own.now().gone.len(), 3);
    assert_eq!(bars.count("Item count"), 0);
}

#[test]
fn the_bottom_bar_can_be_hidden_and_comes_for_its_filter() {
    let mut bars = Bars::new([vec![], vec![], vec![1]]);
    bars.click("Bottom bar");
    assert!(!bars.own.has_bottom());
    assert_eq!(bars.count("Filter"), 0);
    // what was in there can be a button somewhere else
    bars.add("To the top", "Back", false);
    bars.add("Reload", "Back", false);
    assert_eq!(bars.buttons(), [vec![], vec![1, TOP], vec![]]);
    bars.own.change();
    bars.wait();
    assert_eq!(bars.count("To the bottom"), 0);
    focus_filter(&bars.window.ctx);
    bars.wait();
    assert_eq!(bars.count("To the bottom"), 1);
    assert_eq!(bars.count("To the top"), 1, "never twice");
    let mut add = |ui: &mut Ui| show(&mut bars.own, &mut bars.filter, ui);
    bars.window.frame(vec![Event::Text("tax".into())], &mut add);
    bars.wait();
    assert_eq!(bars.filter, "tax");
    bars.filter.clear();
    bars.window
        .ctx
        .memory_mut(|memory| memory.stop_text_input());
    bars.wait();
    assert_eq!(bars.count("To the bottom"), 0);
}

#[test]
fn the_path_can_be_removed_and_comes_back_to_its_place() {
    let mut bars = Bars::new([vec![], vec![0], vec![]]);
    let is_between = |bars: &Bars| {
        let [back, path, copy] = ["Back", "Path", "Copy"].map(|name| bars.window.rect(name));
        back.right() < path.left() && path.right() < copy.left()
    };
    assert!(is_between(&bars));
    bars.click("Path");
    bars.click("Remove");
    assert_eq!(bars.count("Path"), 0);
    bars.add("Path", "Item count", true);
    assert!(is_between(&bars));
}

#[test]
fn a_button_with_a_menu_opens_it_in_every_bar() {
    let choice = |all: Vec<Item<u8>>| {
        Command::new(0, "View")
            .icon(icon::VIEW)
            .small()
            .chooses(all)
    };
    let all = || {
        vec![
            Command::new(1, "As a table").into(),
            Command::new(2, "As a tree").into(),
        ]
    };
    for bar in 0..3 {
        let mut buttons = [vec![], vec![], vec![]];
        buttons[bar] = vec![0];
        let (mut window, mut own) = (Window::new(), Own::new(buttons));
        let menu: Vec<Item<u8>> = vec![
            choice(all()).into(),
            Command::new(3, "Quit").icon(icon::CLOSE).into(),
        ];
        let mut did = Vec::new();
        let mut click = |name: &str, window: &mut Window| {
            let mut show = |ui: &mut Ui| {
                did.extend(Header::new("Home", &menu).own(&mut own).show(ui));
                did.extend(Second::new().own(&mut own, &menu).show(ui));
                did.extend(Bottom::new("10 items").own(&mut own, &menu).show(ui));
            };
            for _ in 0..3 {
                window.frame(vec![], &mut show);
            }
            let at = window.rect(name).center();
            window.drag(at, at, &mut show);
            for _ in 0..3 {
                window.frame(vec![], &mut show);
            }
        };
        click("View", &mut window);
        click("As a tree", &mut window);
        // (the main menu has the entries somewhere else, so it doesn't show the button)
        click("Main menu", &mut window);
        assert_eq!(window.all("View").len(), 1, "only the button");
        assert_eq!(window.all("Quit").len(), 1);
        assert_eq!(did, [2], "{bar}");
    }
}
