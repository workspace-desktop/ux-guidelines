use super::*;
use crate::bottom::{Bottom, focus_filter};
use crate::header::Header;
use crate::icon;
use crate::menu::{Command, Item};
use crate::own::Own;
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

    /// The plus signs, from the top.
    fn plus(&self, n: usize) -> Pos2 {
        let all = self.window.all("Add a button here");
        let at = all[n].bounds().unwrap();
        pos2((at.x0 + at.x1) as f32 / 2.0, (at.y0 + at.y1) as f32 / 2.0)
    }

    fn count(&self, name: &str) -> usize {
        self.window.all(name).len()
    }

    fn buttons(&self) -> [&[u8]; 3] {
        self.own.now().buttons.each_ref().map(Vec::as_slice)
    }
}

#[test]
fn buttons_can_be_added_moved_and_removed() {
    let mut bars = Bars::new([vec![], vec![0, 1], vec![]]);
    // to the other bars
    let below = bars.plus(4);
    bars.drag(bars.window.rect("Copy").center(), below);
    assert_eq!(bars.buttons(), [&[][..], &[1], &[0]]);
    let above = bars.plus(0);
    bars.drag(bars.window.rect("Copy").center(), above);
    assert_eq!(bars.buttons(), [&[0][..], &[1], &[]]);
    // away from all of them
    bars.drag(bars.window.rect("Reload").center(), pos2(300.0, 300.0));
    assert_eq!(bars.buttons(), [&[0][..], &[], &[]]);
    // a new one, which isn't one of those that are there
    let plus = bars.plus(2);
    bars.drag(plus, plus);
    assert_eq!(bars.count("Copy"), 1, "only the button");
    assert_eq!(bars.count("Back"), 1, "only the button");
    bars.click("Trash");
    assert_eq!(bars.buttons(), [&[0][..], &[2], &[]]);
    // with its menu
    bars.click("Copy");
    bars.click("Move to the bottom bar");
    assert_eq!(bars.buttons(), [&[][..], &[2], &[0]]);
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
    // at any plus
    let plus = bars.plus(0);
    bars.drag(plus, plus);
    bars.click("Back");
    assert_eq!(bars.window.rect("Back"), place);
    assert!(bars.buttons().iter().all(|bar| bar.is_empty()));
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
    let plus = bars.plus(1);
    bars.drag(plus, plus);
    bars.click("To the top");
    let plus = bars.plus(1);
    bars.drag(plus, plus);
    bars.click("Reload");
    assert_eq!(bars.buttons(), [&[][..], &[1, TOP], &[]]);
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
