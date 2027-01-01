use super::*;
use crate::bottom::Bottom;
use crate::icon;
use crate::menu::{Command, Item};
use crate::own::Own;
use crate::second::Second;

fn show(own: &mut Own<u8>, ui: &mut Ui) {
    let all = ["Copy", "Reload", "Trash", "Print"];
    let all: Vec<Item<u8>> = (0..)
        .zip(all)
        .map(|(n, name)| Command::new(n, name).icon(icon::FILE).into())
        .collect();
    Second::new().own(own, &all).show(ui);
    Bottom::new("10 items").own(own, &all).show(ui);
}

#[test]
fn buttons_can_be_added_moved_and_removed() {
    let mut window = Window::new();
    let mut own = Own::new([0, 1], []);
    own.change();
    for _ in 0..3 {
        window.frame(vec![], |ui| show(&mut own, ui));
    }
    // to the other bar
    let plus = |window: &Window, n: usize| {
        let all = window.all("Add a button here");
        let at = all[n].bounds().unwrap();
        pos2((at.x0 + at.x1) as f32 / 2.0, (at.y0 + at.y1) as f32 / 2.0)
    };
    let below = plus(&window, 3);
    window.drag(window.rect("Copy").center(), below, |ui| show(&mut own, ui));
    assert_eq!(own.buttons(), [&[1][..], &[0][..]]);
    // away from both
    window.frame(vec![], |ui| show(&mut own, ui));
    window.drag(window.rect("Reload").center(), pos2(300.0, 300.0), |ui| {
        show(&mut own, ui);
    });
    assert_eq!(own.buttons(), [&[][..], &[0][..]]);
    // a new one, which isn't one of those that are there
    window.frame(vec![], |ui| show(&mut own, ui));
    let at = plus(&window, 0);
    window.drag(at, at, |ui| show(&mut own, ui));
    for _ in 0..3 {
        window.frame(vec![], |ui| show(&mut own, ui));
    }
    assert_eq!(window.all("Copy").len(), 1, "only the button");
    let at = window.rect("Trash").center();
    window.drag(at, at, |ui| show(&mut own, ui));
    assert_eq!(own.buttons(), [&[2][..], &[0][..]]);
}
