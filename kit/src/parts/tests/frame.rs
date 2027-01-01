//! What is around the page: tabs, the sidebar, the search and the second row.

use super::*;
use crate::frame::Side;
use crate::header::Header;
use crate::icon;
use crate::look::{Look, look, set_look};
use crate::menu::{Command, Item};
use crate::search::{Found, Search};
use crate::second::Second;
use crate::sidebar::Sidebar;
use crate::tabs::{Act, Tabs};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Do {
    Sidebar,
    Search,
    New,
    Tab(Act),
    Go(&'static str),
    Save,
    Trash,
}

/// An app with everything that can be around a page.
struct All {
    window: Window,
    tabs: Tabs<&'static str>,
    sidebar: Sidebar,
    search: Search,
    filter: String,
    did: Vec<Do>,
    /// What the search finds first after a while.
    more: Vec<&'static str>,
    /// What is open in the list of the page, and what is chosen there.
    folder: &'static str,
    picked: Picked<usize>,
    opens: usize,
    /// What the page that was drawn last is called.
    shown: &'static str,
}

impl All {
    fn new(width: f32, tabs: &[&'static str]) -> Self {
        let mut all = Tabs::new(tabs[0], tabs[0]).copies(|page| *page);
        for tab in &tabs[1..] {
            all.open(*tab, *tab);
        }
        let mut window = Window::new();
        window.size = vec2(width, 500.0);
        let mut all = Self {
            window,
            tabs: all,
            sidebar: Sidebar::default(),
            search: Search::default(),
            filter: String::new(),
            did: Vec::new(),
            more: Vec::new(),
            folder: "a",
            picked: Picked::default(),
            opens: 0,
            shown: "",
        };
        for _ in 0..3 {
            all.frame(vec![]);
        }
        all
    }

    fn frame(&mut self, events: Vec<Event>) {
        let Self {
            window,
            tabs,
            sidebar,
            search,
            filter,
            did,
            more,
            folder,
            picked,
            opens,
            shown,
        } = self;
        let mut what = None;
        window.frame(events, |ui| {
            let save = Command::new(Do::Save, "Save").icon(icon::SAVE);
            let trash = Command::new(Do::Trash, "Trash").keys(Modifiers::NONE, Key::Delete);
            let mut menu: Vec<Item<Do>> = vec![Item::Menu(
                icon::FILE,
                "File".into(),
                vec![save.clone().into()],
            )];
            menu.push(Item::Menu(icon::TILES, "Tabs".into(), tabs.menu(Do::Tab)));
            menu.push(
                Command::new(Do::Sidebar, "Places")
                    .icon(icon::SIDEBAR)
                    .into(),
            );
            let name = tabs.name().to_owned();
            what = Header::new(&name, &menu)
                .sidebar(
                    Command::new(Do::Sidebar, "Sidebar")
                        .icon(icon::SIDEBAR)
                        .keys(Modifiers::COMMAND, Key::B),
                )
                .search(
                    Command::new(Do::Search, "Search everything")
                        .icon(icon::SEARCH)
                        .keys(Modifiers::COMMAND, Key::K),
                    "Search all of it",
                    search,
                )
                .tabs(tabs, Some(Command::new(Do::New, "New tab").icon(icon::ADD)))
                .actions([save.clone(), trash])
                .show(ui);
            if search.is_open() {
                let all = more.iter().copied().chain(["Saturn", "Mars"]);
                let all = all.filter(|name| name.contains(search.text()));
                let picture = Picture::Icon(icon::FILE, egui::Color32::GRAY);
                let all = all.map(|name| Found::new("Planets", picture, name, Do::Go(name)));
                let all: Vec<_> = all.collect();
                what = what.or(search.show(ui, &all, &menu, ""));
                return;
            }
            let part = |name: &'static str| Command::new(Do::Go(name), name);
            let second = Second::new()
                .nav([Command::new(Do::Go("Back"), "Back").icon(icon::BACK)])
                .path(["Root", "A long name of a folder", "Another folder", "End"].map(part))
                .actions([part("First"), part("Second")])
                .search("Search this folder", filter);
            what = what.or(second.show(ui));
            let places = [
                part("Sun").one_of(true).into(),
                part("Moon").says("3").into(),
                Item::Menu(icon::FOLDER, "Far away".into(), vec![part("Star").into()]),
            ];
            what = what.or(sidebar.show(ui, "Places", &places, |_| Vec::new()));
            what = what.or(tabs.show(ui, Some(Do::New), |ui, page| {
                *shown = page;
                Button::new("In the page").show(ui);
                let picture = Picture::Icon(icon::FILE, egui::Color32::GRAY);
                let thing = |_| Thing::new(picture, "Thing");
                let name = format!("List in {folder}");
                let did = List::new(&name, picked).show(ui, 3, |n| n, thing);
                *opens += usize::from(matches!(did, Some(Did::Open(_))));
                None
            }));
        });
        if let Some(what) = what {
            did.push(what);
            match what {
                Do::Sidebar => sidebar.toggle(),
                Do::Search => search.open(),
                Do::New => tabs.open("New", "New"),
                Do::Tab(act) => tabs.run(act),
                Do::Go(to) => *folder = to,
                _ => {}
            }
        }
    }

    fn settle(&mut self) {
        // (long enough for all that moves)
        for _ in 0..15 {
            self.frame(vec![]);
        }
    }

    fn click_at(&mut self, at: Pos2, button: PointerButton) {
        for pressed in [true, false] {
            let press = Event::PointerButton {
                pos: at,
                button,
                pressed,
                modifiers: Modifiers::NONE,
            };
            self.frame(vec![Event::PointerMoved(at), press]);
        }
        self.window.time += 1.0;
        self.settle();
    }

    #[track_caller]
    fn click(&mut self, name: &str) {
        let at = self.window.rect(name).center();
        self.click_at(at, PointerButton::Primary);
    }

    fn hover(&mut self, name: &str) {
        let at = self.window.rect(name).center();
        self.frame(vec![Event::PointerMoved(at)]);
        self.settle();
    }

    fn key(&mut self, key: Key) {
        self.frame(vec![event(key, true)]);
        self.frame(vec![event(key, false)]);
        self.settle();
    }

    fn ctrl(&mut self, key: Key) {
        self.window.modifiers = Modifiers::COMMAND;
        let mut press = event(key, true);
        if let Event::Key { modifiers, .. } = &mut press {
            *modifiers = Modifiers::COMMAND;
        }
        self.frame(vec![press]);
        self.window.modifiers = Modifiers::NONE;
        self.settle();
    }

    fn ctrl_shift(&mut self, key: Key) {
        let held = Modifiers::COMMAND | Modifiers::SHIFT;
        self.window.modifiers = held;
        let mut press = event(key, true);
        if let Event::Key { modifiers, .. } = &mut press {
            *modifiers = held;
        }
        self.frame(vec![press]);
        self.window.modifiers = Modifiers::NONE;
        self.settle();
    }

    fn focused(&self) -> Option<egui::Id> {
        self.window.ctx.memory(|memory| memory.focused())
    }

    /// Goes there with the Tab key.
    #[track_caller]
    fn tab_to(&mut self, name: &str) {
        for _ in 0..60 {
            self.key(Key::Tab);
            let Some(focused) = self.focused() else {
                continue;
            };
            let at = self.window.ctx.read_response(focused).map(|it| it.rect);
            let all = self.window.all(name);
            let mut all = all.iter().filter_map(|node| node.bounds());
            if all.any(|it| {
                at.is_some_and(|at| at.contains(pos2(it.x0 as f32 + 1.0, it.y0 as f32 + 1.0)))
            }) {
                return;
            }
        }
        panic!("the Tab key doesn't go to {name}");
    }

    fn names(&self) -> String {
        let all = self.tabs.iter().map(|(name, is_pinned, page)| {
            assert_eq!(name, *page, "the tab has the page of another one");
            if is_pinned {
                format!("({name})")
            } else {
                name.to_owned()
            }
        });
        all.collect::<Vec<_>>().join(" ")
    }

    fn has(&self, name: &str) -> bool {
        !self.window.all(name).is_empty()
    }
}

#[test]
fn a_tab_opens_closes_and_comes_back() {
    let mut app = All::new(1200.0, &["a", "b", "c"]);
    assert_eq!((app.names(), app.shown), ("a b c".into(), "c"));
    app.click("b");
    assert_eq!((app.tabs.name(), app.shown), ("b", "b"));
    // only the open one and the one under the pointer have their button (T1)
    let has = |app: &All| ["Close a", "Close b", "Close c"].map(|name| app.has(name));
    app.frame(vec![Event::PointerGone]);
    app.settle();
    assert_eq!(has(&app), [false, true, false]);
    app.hover("a");
    assert_eq!(has(&app), [true, true, false]);
    // (the button is a part of the tab)
    app.hover("Close a");
    assert_eq!(has(&app), [true, true, false]);
    app.click("Close b");
    assert_eq!((app.names(), app.shown), ("a c".into(), "c"));
    app.tabs.run(Act::Reopen);
    app.settle();
    assert_eq!((app.names(), app.shown), ("a b c".into(), "b"));
    // one that isn't open closes without a change of the page
    app.hover("a");
    app.click("Close a");
    assert_eq!((app.names(), app.shown), ("b c".into(), "b"));
    app.click("New tab");
    assert_eq!((app.names(), app.shown), ("b c New".into(), "New"));
    app.tabs.run(Act::CloseOthers);
    app.settle();
    // the only tab is a title, and stays
    assert!(!app.has("Close New"));
    app.tabs.run(Act::Close);
    app.settle();
    assert_eq!((app.names(), app.shown), ("New".into(), "New"));
    for _ in 0..3 {
        app.tabs.run(Act::Reopen);
        app.settle();
    }
    assert_eq!(app.names().split(' ').count(), 4);
    app.tabs.run(Act::Reopen);
    app.settle();
}

#[test]
fn the_button_of_a_tab_is_on_the_side_of_the_window_buttons() {
    let mut app = All::new(1200.0, &["a", "b"]);
    for side in [Side::Right, Side::Left] {
        let now = look(&app.window.ctx);
        set_look(&app.window.ctx, Look { side, ..now });
        app.settle();
        let (tab, close) = (app.window.rect("b"), app.window.rect("Close b"));
        let is_left = close.center().x < tab.center().x;
        assert_eq!(is_left, side == Side::Left);
        assert!(tab.contains_rect(close));
    }
}

#[test]
fn pinned_tabs_come_first_and_have_no_close_button() {
    let mut app = All::new(1200.0, &["a", "b", "c", "d"]);
    app.tabs.run(Act::Pin);
    app.settle();
    assert_eq!((app.names(), app.shown), ("(d) a b c".into(), "d"));
    assert!(!app.has("Close d"));
    assert!(app.window.rect("d, pinned").width() < app.window.rect("a").width());
    app.click("b");
    app.tabs.run(Act::Pin);
    app.settle();
    assert_eq!(app.names(), "(d) (b) a c");
    // the two kinds don't mix
    app.tabs.run(Act::Right);
    assert_eq!(app.names(), "(d) (b) a c");
    app.tabs.run(Act::Left);
    assert_eq!(app.names(), "(b) (d) a c");
    app.tabs.run(Act::Pin);
    app.settle();
    assert_eq!((app.names(), app.shown), ("(d) b a c".into(), "b"));
    app.tabs.run(Act::Duplicate);
    assert_eq!(*app.tabs.page(), "b");
    app.settle();
    assert_eq!((app.names(), app.shown), ("(d) b a c b".into(), "b"));
}

#[test]
fn a_tab_can_be_pulled_to_another_place() {
    let mut app = All::new(1200.0, &["a", "b", "c"]);
    let (from, to) = (app.window.rect("a"), app.window.rect("c"));
    let at = |rect: Rect| pos2(rect.left() + 30.0, rect.center().y);
    let button = |pos, pressed| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    app.frame(vec![Event::PointerMoved(at(from))]);
    app.frame(vec![button(at(from), true)]);
    for n in 1..=10 {
        let now = at(from).lerp(at(to), n as f32 / 10.0);
        app.frame(vec![Event::PointerMoved(now)]);
        app.frame(vec![]);
    }
    app.frame(vec![button(at(to), false)]);
    app.settle();
    assert_eq!((app.names(), app.shown), ("b c a".into(), "a"));
}

#[test]
fn what_is_not_saved_does_not_just_close() {
    let mut app = All::new(1200.0, &["a", "b"]);
    app.tabs.set_changed(true);
    app.click("a");
    assert!(app.has("b, not saved"));
    app.hover("b, not saved");
    app.click("Close b");
    assert!(app.tabs.asks());
    assert_eq!((app.names(), app.shown), ("a b".into(), "b"));
    app.tabs.answer(false);
    assert!(!app.tabs.asks());
    assert_eq!(app.names(), "a b");
    app.tabs.run(Act::Close);
    app.tabs.answer(true);
    app.settle();
    assert_eq!((app.names(), app.shown), ("a".into(), "a"));
}

#[test]
fn the_open_tab_is_there_at_every_width() {
    let names = ["a", "b", "c", "d", "e", "f", "g", "h"];
    for pinned in 0..=names.len() {
        let mut app = All::new(1500.0, &names);
        for _ in 0..pinned {
            app.tabs.run(Act::Pin);
            app.tabs.run(Act::Next);
            app.settle();
            // (the next one that isn't pinned)
            app.tabs.run(Act::Previous);
            let free = names.len() - app.tabs.iter().filter(|(_, is, _)| *is).count();
            for _ in 0..free {
                if !app.tabs.is_pinned() {
                    break;
                }
                app.tabs.run(Act::Previous);
            }
            app.settle();
        }
        for width in (480..1500).step_by(60) {
            app.window.size.x = width as f32;
            app.tabs.run(Act::Next);
            app.settle();
            let open = app.tabs.name().to_owned();
            let open = match app.tabs.is_pinned() {
                true => format!("{open}, pinned"),
                false => open,
            };
            let at = app.window.rect(&open);
            assert!(at.width() >= 90.0, "{open} has {at} at {width}");
            let mut all: Vec<Rect> = names
                .iter()
                .flat_map(|name| [name.to_string(), format!("{name}, pinned")])
                .filter(|name| app.has(name))
                .map(|name| app.window.rect(&name))
                .collect();
            all.sort_by(|a, b| a.left().total_cmp(&b.left()));
            for two in all.windows(2) {
                assert!(two[0].right() < two[1].left(), "{two:?} at {width}");
            }
            let end = app.window.rect("All tabs (8)").left();
            assert!(all.last().is_some_and(|last| last.right() < end));
        }
    }
}

#[test]
fn the_overview_opens_and_searches() {
    let mut app = All::new(1200.0, &["apple", "bread", "cheese"]);
    app.click("All tabs (3)");
    assert!(app.has("Search the tabs") && !app.has("In the page"));
    // (one in the row, and one in the overview)
    assert_eq!(app.window.all("bread").len(), 2);
    app.frame(vec![Event::Text("bre".into())]);
    app.settle();
    assert_eq!(app.window.all("apple").len(), 1);
    app.key(Key::Enter);
    assert_eq!(app.shown, "bread");
    assert!(app.has("In the page"));

    app.click("All tabs (3)");
    app.click("Pin apple");
    assert_eq!(app.names(), "(apple) bread cheese");
    let close = app.window.rect("Close cheese").center();
    app.click_at(close, PointerButton::Primary);
    assert_eq!(app.names(), "(apple) bread");
    app.key(Key::Escape);
    assert_eq!(app.shown, "bread");
    assert!(app.has("In the page"));
}

#[test]
fn a_narrow_window_has_the_sidebar_over_the_page() {
    let mut app = All::new(1000.0, &["a"]);
    let wide = app.window.rect("In the page").left();
    assert!(app.has("Moon, 3") && app.has("Far away"));
    app.click("Star");
    assert_eq!(app.did.pop(), Some(Do::Go("Star")));
    app.click("Sidebar");
    assert!(!app.has("Star"));
    assert!(app.window.rect("In the page").left() < wide);
    app.click("Sidebar");
    assert!(app.has("Star"));

    app.window.size.x = 500.0;
    app.settle();
    let page = app.window.rect("In the page");
    assert!(!app.has("Star"));
    for ends in ["a place", "outside", "Escape"] {
        app.click("Sidebar");
        assert!(app.has("Star"), "before {ends}");
        // (it is above the page, which stays where it was: N3)
        assert_eq!(app.window.rect("In the page"), page);
        match ends {
            "a place" => app.click("Star"),
            "outside" => app.click_at(pos2(450.0, 300.0), PointerButton::Primary),
            _ => app.key(Key::Escape),
        }
        assert!(!app.has("Star"), "after {ends}");
    }
    // the person's choice for a wide window is still there
    app.window.size.x = 1000.0;
    app.settle();
    assert!(app.has("Star"));
}

#[test]
fn the_sidebar_is_one_stop_and_gives_the_keyboard_back() {
    let mut app = All::new(500.0, &["a"]);
    app.click("Sidebar");
    app.key(Key::ArrowDown);
    app.key(Key::ArrowDown);
    app.key(Key::Enter);
    assert_eq!(app.did.pop(), Some(Do::Go("Star")));
    assert!(!app.has("Star"));
    // the button has the keyboard again (K7)
    app.key(Key::Enter);
    assert_eq!(app.did.pop(), Some(Do::Sidebar));
}

#[test]
fn the_width_of_the_sidebar_has_limits() {
    let mut app = All::new(900.0, &["a"]);
    for width in [f32::NAN, 0.0, 1e9, 200.0] {
        app.sidebar.width = width;
        app.settle();
        assert!((150.0..=480.0).contains(&app.sidebar.width), "{width}");
        assert!(app.has("Star"), "{width}");
    }
    let line = app.window.rect("Width of the sidebar").center();
    let mut moves = |from: f32, to: f32| {
        let button = |x, pressed| Event::PointerButton {
            pos: pos2(x, line.y),
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        app.frame(vec![Event::PointerMoved(pos2(from, line.y))]);
        app.frame(vec![button(from, true)]);
        app.frame(vec![Event::PointerMoved(pos2(to, line.y))]);
        app.frame(vec![button(to, false)]);
        app.settle();
        app.window.rect("Width of the sidebar").center().x
    };
    assert!((moves(line.x, line.x + 60.0) - line.x - 60.0).abs() < 1.0);
    // (it doesn't get so wide that it would be gone)
    moves(line.x + 60.0, 890.0);
    assert!(app.has("Star"));
}

#[test]
fn the_search_finds_things_and_commands() {
    let mut app = All::new(900.0, &["a", "b"]);
    app.click("Search everything");
    // (the text field and the results have the window)
    assert!(!app.has("In the page") && !app.has("Star") && !app.has("New tab"));
    app.frame(vec![Event::Text("Sa".into())]);
    app.settle();
    assert!(app.has("Saturn") && !app.has("Mars"));
    assert!(app.has("Save, File"), "the command of that name");
    app.key(Key::ArrowDown);
    app.key(Key::ArrowDown);
    app.key(Key::Enter);
    assert_eq!(app.did.pop(), Some(Do::Save));
    assert!(app.has("In the page"));

    for ends in ["Escape", "its button", "free space", "the sidebar"] {
        app.click("Search everything");
        app.frame(vec![Event::Text("Sat".into())]);
        app.settle();
        assert!(app.has("Saturn"), "before {ends}");
        match ends {
            "Escape" => app.key(Key::Escape),
            "its button" => app.click("End the search"),
            "free space" => app.click_at(pos2(450.0, 450.0), PointerButton::Primary),
            _ => app.click("Sidebar"),
        }
        assert!(app.has("In the page"), "after {ends}");
        assert!(app.search.text().is_empty());
    }
    app.click("Search everything");
    app.frame(vec![Event::Text("nothing".into())]);
    app.settle();
    app.key(Key::Enter);
    assert!(app.search.is_open());
}

#[test]
fn the_second_row_gives_up_space_in_order() {
    let mut app = All::new(1000.0, &["a"]);
    let is_there = |app: &All| {
        let all = ["Root", "First", "Second", "Search this folder", "End"];
        all.map(|name| app.has(name))
    };
    assert_eq!(is_there(&app), [true; 5]);
    let mut before = [true; 5];
    for width in (480..1000).rev().step_by(20) {
        app.window.size.x = width as f32;
        app.settle();
        let now = is_there(&app);
        // (what is gone doesn't come back, and the end of the path and the search stay)
        assert!(now.iter().zip(before).all(|(now, before)| before || !now));
        assert!(now[3] && now[4], "at {width}");
        // the start of the path leaves before the actions, and the last of those first
        assert!(!now[0] || now[1] && now[2], "{now:?} at {width}");
        assert!(now[1] || !now[2], "{now:?} at {width}");
        before = now;
    }
    assert!(!before[0]);
    app.click("Folders before this");
    app.click("Root");
    assert_eq!(app.did.pop(), Some(Do::Go("Root")));
    app.click("Back");
    assert_eq!(app.did.pop(), Some(Do::Go("Back")));
}

#[test]
fn pages_are_side_by_side_or_in_a_menu() {
    for (width, is_wide) in [(900.0, true), (480.0, false)] {
        let mut window = Window::new();
        window.size.x = width;
        let now = std::cell::Cell::new("Songs");
        let add = |ui: &mut Ui| {
            let pages = ["Songs", "Albums", "Artists", "Playlists"].map(|name| {
                let page = Command::new(name, name).icon(icon::FILE);
                page.one_of(now.get() == name)
            });
            let menu = [Item::Command(Command::new("x", "X"))];
            let chosen = Header::new("Music", &menu).pages(pages).show(ui);
            now.set(chosen.unwrap_or(now.get()));
        };
        window.frame(vec![], add);
        assert_eq!(!window.all("Artists").is_empty(), is_wide);
        if !is_wide {
            window.click("Page", add);
            window.frame(vec![], add);
        }
        window.click("Artists", add);
        assert_eq!(now.get(), "Artists");
        if is_wide {
            // the arrow keys go through them (K5)
            window.press(Key::Tab, add);
            window.press(Key::ArrowRight, add);
            assert_eq!(now.get(), "Playlists");
            window.press(Key::ArrowRight, add);
            assert_eq!(now.get(), "Playlists");
        }
    }
}

#[test]
fn a_line_between_two_panes_can_be_moved() {
    let mut window = Window::new();
    let part = std::cell::Cell::new(0.5);
    let add = |ui: &mut Ui| {
        let mut now = part.get();
        Split::new("Size of the list", &mut now).show(
            ui,
            |ui| Button::new("One").show(ui),
            |ui| Button::new("Two").show(ui),
        );
        part.set(now);
    };
    window.frame(vec![], add);
    let line = window.rect("Size of the list");
    assert!(line.width() >= 8.0, "T6");
    let from = line.center() + vec2(3.0, 0.0);
    window.drag(from, from + vec2(100.0, 0.0), add);
    window.frame(vec![], add);
    let now = window.rect("Size of the list");
    assert!((now.left() - line.left() - 100.0).abs() < 1.0);
    assert!(window.rect("Two").left() >= now.right());
    // each of them stays large enough
    window.drag(now.center(), pos2(2.0, 300.0), add);
    window.frame(vec![], add);
    assert!(window.rect("Size of the list").left() >= 119.0);
    window.press(Key::Tab, add);
    while !(window.ctx.memory(|m| m.focused())).is_some_and(|id| {
        let item = window.ctx.read_response(id);
        item.is_some_and(|item| item.rect.width() < 15.0)
    }) {
        window.press(Key::Tab, add);
    }
    let before = window.rect("Size of the list").left();
    window.press(Key::ArrowRight, add);
    window.frame(vec![], add);
    assert!(window.rect("Size of the list").left() > before);
    for odd in [f32::NAN, -1.0, 7.0] {
        part.set(odd);
        window.frame(vec![], add);
        let at = window.rect("Size of the list");
        assert!(at.left() >= 119.0 && at.right() <= 681.0, "{odd}");
    }
}

#[test]
fn a_copy_of_a_copy_has_its_page_at_once() {
    let mut app = All::new(1200.0, &["a", "b"]);
    app.tabs.run(Act::Duplicate);
    app.tabs.run(Act::Duplicate);
    // (nothing was drawn in between)
    assert_eq!((app.names(), *app.tabs.page()), ("a b b b".into(), "b"));
    app.tabs.open("c", "c");
    app.settle();
    assert_eq!(app.names(), "a b b b c");

    // new names are for all of them, also for one that comes back
    let mut tabs = Tabs::new("old", 1).copies(|page| *page);
    tabs.open("old", 2);
    tabs.run(Act::Close);
    tabs.run(Act::Duplicate);
    tabs.set_names(|page| format!("new {page}"));
    tabs.run(Act::Reopen);
    let names: Vec<_> = tabs.iter().map(|(name, ..)| name.to_owned()).collect();
    assert_eq!(names, ["new 1", "new 2", "new 1"]);

    // without a way to copy a page, nothing happens
    let mut tabs = Tabs::new("a", 1);
    tabs.run(Act::Duplicate);
    assert_eq!((tabs.len(), *tabs.page()), (1, 1));
}

#[test]
fn the_overview_is_one_stop_and_scrolls_along() {
    let names = [
        "a0", "a1", "a2", "a3", "a4", "a5", "a6", "a7", "a8", "a9", "b0", "b1", "b2", "b3", "b4",
        "b5",
    ];
    let mut app = All::new(900.0, &names);
    app.tabs.run(Act::Overview);
    app.settle();
    // the open one is last, and the keys go up by a whole row
    app.tab_to("b5");
    let last = app.focused();
    app.key(Key::ArrowUp);
    app.key(Key::ArrowDown);
    assert_eq!(app.focused(), last);
    app.key(Key::Home);
    app.settle();
    let first = app.window.rect("Pin a0");
    assert!(first.bottom() < 500.0 && first.top() > 50.0, "{first}");
    app.key(Key::ArrowRight);
    // the next one has the keyboard when this one closes
    app.key(Key::Delete);
    assert!(!app.names().contains("a1"));
    app.key(Key::Enter);
    assert_eq!(app.shown, "a2");
}

#[test]
fn the_overview_opens_where_the_open_tab_is() {
    let names = ["a0", "a1", "a2", "a3", "a4", "a5", "a6", "a7", "a8", "a9"];
    let mut app = All::new(1000.0, &names);
    app.tabs.run(Act::Overview);
    let mut places = Vec::new();
    for _ in 0..60 {
        app.frame(vec![]);
        if app.has("Pin a9") {
            places.push(app.window.rect("Pin a9"));
        }
    }
    let (first, last) = (places[0], places[places.len() - 1]);
    assert_eq!(first, last, "it doesn't scroll there first");
    assert!(last.bottom() < app.window.size.y, "{last}");
    // (three in a row next to the sidebar)
    let [a6, a7, a9] = ["Pin a6", "Pin a7", "Pin a9"].map(|name| app.window.rect(name));
    assert_eq!(a6.left(), a9.left());
    assert_eq!(a6.top(), a7.top());
}

#[test]
fn the_keyboard_goes_back_when_the_sidebar_closes() {
    let mut app = All::new(500.0, &["a"]);
    app.tab_to("In the page");
    let before = app.focused();
    for closes in ["its keys", "Escape", "a place"] {
        app.ctrl(Key::B);
        assert!(app.has("Star") && app.focused() != before, "{closes}");
        match closes {
            "its keys" => app.ctrl(Key::B),
            "Escape" => app.key(Key::Escape),
            _ => app.key(Key::Enter),
        }
        assert!(!app.has("Star"), "{closes}");
        assert_eq!(app.focused(), before, "{closes}");
    }
    // in a wide window, the button has it then
    app.window.size.x = 1000.0;
    app.settle();
    app.tab_to("Sun");
    app.ctrl(Key::B);
    assert!(!app.has("Star"));
    app.did.clear();
    app.key(Key::Enter);
    assert_eq!(app.did, [Do::Sidebar]);
}

#[test]
fn the_tab_key_only_stops_at_what_can_be_seen() {
    let mut app = All::new(500.0, &["a"]);
    app.ctrl(Key::B);
    let mut stops = std::collections::HashSet::new();
    for _ in 0..40 {
        app.key(Key::Tab);
        let focused = app.focused();
        let rect = focused.and_then(|id| app.window.ctx.read_response(id));
        if let Some(rect) = rect.map(|it| it.rect) {
            // (the list in the page is as high as that)
            let is_list = rect == app.window.rect("List in a");
            assert!(
                is_list || rect.height() < 100.0,
                "{rect} is the whole sidebar"
            );
            stops.insert(focused);
        }
    }
    assert!(stops.len() > 4);
}

#[test]
fn the_keyboard_goes_back_when_the_search_ends() {
    let mut app = All::new(900.0, &["a"]);
    app.tab_to("In the page");
    let before = app.focused();
    app.ctrl(Key::K);
    app.ctrl(Key::K);
    assert!(app.search.is_open() && app.focused() != before);
    app.key(Key::Escape);
    assert_eq!(app.focused(), before);
}

#[test]
fn shortcuts_end_the_search() {
    let mut app = All::new(900.0, &["a", "b"]);
    app.ctrl(Key::K);
    app.frame(vec![Event::Text("Sat".into())]);
    app.settle();
    // its own keys change nothing
    app.ctrl(Key::K);
    assert_eq!(app.search.text(), "Sat");
    app.ctrl(Key::W);
    assert!(!app.search.is_open());
    assert_eq!((app.names(), app.shown), ("a".into(), "a"));
}

#[test]
fn late_results_do_not_change_what_enter_opens() {
    let mut app = All::new(900.0, &["a"]);
    app.ctrl(Key::K);
    app.frame(vec![Event::Text("r".into())]);
    app.settle();
    app.key(Key::ArrowDown);
    app.more = vec!["Mercury", "Uranus"];
    app.settle();
    app.key(Key::Enter);
    assert_eq!(app.did.pop(), Some(Do::Go("Mars")));
}

#[test]
fn a_page_that_cannot_open_is_left_out() {
    let mut window = Window::new();
    let now = std::cell::Cell::new("Songs");
    let add = |ui: &mut Ui| {
        let pages = ["Songs", "Albums", "Artists"].map(|name| {
            let page = Command::new(name, name).one_of(now.get() == name);
            page.needs(name != "Albums", "There are no albums")
        });
        let chosen = Header::new("Music", &[]).pages(pages).show(ui);
        now.set(chosen.unwrap_or(now.get()));
    };
    window.frame(vec![], add);
    window.click("Albums", add);
    assert_eq!(now.get(), "Songs");
    assert!(window.all("Albums")[0].is_disabled());
    window.press(Key::Tab, add);
    window.press(Key::ArrowRight, add);
    assert_eq!(now.get(), "Artists");
    window.press(Key::ArrowLeft, add);
    assert_eq!(now.get(), "Songs");
}

#[test]
fn keys_in_the_overview_are_not_for_the_page_behind_it() {
    let mut app = All::new(900.0, &["x1", "b", "x2"]);
    app.tabs.run(Act::Overview);
    app.settle();
    app.frame(vec![Event::Text("x".into())]);
    app.settle();
    app.tab_to("x2");
    app.key(Key::Home);
    app.did.clear();
    app.key(Key::Delete);
    assert_eq!((app.names(), app.did.len()), ("b x2".into(), 0));
    // the next one that can be seen has the keyboard
    app.key(Key::Enter);
    assert_eq!(app.shown, "x2");

    // other keys of the app end it first
    app.tabs.run(Act::Overview);
    app.settle();
    app.key(Key::Delete);
    assert_eq!(app.did.pop(), None);
    app.click("Trash");
    assert_eq!(app.did.pop(), Some(Do::Trash));
    assert!(app.has("In the page"));
    // and its own keys don't open it again
    for is_open in [true, false, true] {
        app.ctrl_shift(Key::O);
        assert_eq!(app.tabs.is_overview(), is_open);
    }
}

#[test]
fn the_keyboard_goes_to_the_list_of_what_was_found() {
    let mut app = All::new(900.0, &["a"]);
    app.tab_to("List in a");
    let list = app.focused();
    app.ctrl(Key::K);
    app.frame(vec![Event::Text("Sat".into())]);
    app.settle();
    app.key(Key::Enter);
    assert_eq!(app.folder, "Saturn");
    let now = app.focused();
    assert!(now.is_some() && now != list, "{now:?}");
    app.key(Key::ArrowDown);
    assert_eq!(app.picked.one(), Some(&1));
}

#[test]
fn the_button_gets_the_keyboard_if_nothing_had_it() {
    let mut app = All::new(500.0, &["a"]);
    app.ctrl(Key::B);
    app.key(Key::Escape);
    app.did.clear();
    app.key(Key::Enter);
    assert_eq!(app.did, [Do::Sidebar]);
    app.key(Key::Escape);

    // an old place doesn't count the next time
    app.tab_to("In the page");
    app.ctrl(Key::B);
    for _ in 0..4 {
        app.key(Key::Tab);
    }
    app.ctrl(Key::B);
    app.tab_to("Back");
    let before = app.focused();
    app.ctrl(Key::B);
    app.key(Key::Escape);
    assert_eq!(app.focused(), before);

    // (the same without animations)
    let mut look = crate::look::look(&app.window.ctx);
    look.is_calm = true;
    crate::look::set_look(&app.window.ctx, look);
    app.tab_to("In the page");
    app.ctrl(Key::B);
    for _ in 0..4 {
        app.key(Key::Tab);
    }
    app.ctrl(Key::B);
    app.tab_to("Back");
    app.ctrl(Key::B);
    app.key(Key::Escape);
    assert_eq!(app.focused(), before);
}

#[test]
fn what_people_have_seen_is_what_enter_opens() {
    let mut app = All::new(900.0, &["a"]);
    app.ctrl(Key::K);
    app.frame(vec![Event::Text("r".into())]);
    // (at once, the best one is still the first)
    app.more = vec!["Mercury"];
    app.frame(vec![]);
    app.window.time += 1.0;
    app.frame(vec![]);
    app.more = vec!["Uranus", "Mercury"];
    app.settle();
    app.key(Key::Enter);
    assert_eq!(app.did.pop(), Some(Do::Go("Mercury")));
}

#[test]
fn enter_never_opens_what_took_the_place_of_the_marked_one() {
    let mut app = All::new(900.0, &["a"]);
    app.more = vec!["Uranus", "Mercury"];
    app.ctrl(Key::K);
    app.frame(vec![Event::Text("r".into())]);
    app.key(Key::ArrowDown);
    app.did.clear();
    app.more = vec!["Uranus", "Neptune r"];
    app.frame(vec![event(Key::Enter, true)]);
    app.frame(vec![event(Key::Enter, false)]);
    assert_eq!(app.did, []);
    // once people have seen what is marked now, it works again
    app.window.time += 1.0;
    app.key(Key::Enter);
    assert_eq!(app.did, [Do::Go("Uranus")]);
}

#[test]
fn closed_copies_do_not_stay_forever() {
    let mut app = All::new(900.0, &["a"]);
    for _ in 0..50 {
        app.tabs.run(Act::Duplicate);
        app.frame(vec![]);
        app.tabs.run(Act::Close);
        app.frame(vec![]);
    }
    // (the open one, and 20 that can come back)
    assert_eq!(app.tabs.count_pages(), 21);
    // also without a frame in between
    for _ in 0..50 {
        app.tabs.run(Act::Duplicate);
        app.tabs.run(Act::Close);
        assert_eq!(app.tabs.count_pages(), 21);
    }
}

#[test]
fn a_page_becomes_its_picture_and_grows_again() {
    let mut app = All::new(900.0, &["a", "b"]);
    let widest = |app: &All| {
        let text = |it: &egui::epaint::ClippedShape| match &it.shape {
            egui::Shape::Text(text) if text.galley.text() == "In the page" => {
                Some(text.visual_bounding_rect().width())
            }
            _ => None,
        };
        app.window
            .shapes
            .iter()
            .filter_map(text)
            .fold(0.0, f32::max)
    };
    let full = widest(&app);
    for (is_grid, goal) in [(true, 0.0), (false, full)] {
        app.tabs.run(Act::Overview);
        let mut all = Vec::new();
        for _ in 0..15 {
            app.frame(vec![]);
            all.push(widest(&app));
        }
        let steps = all
            .windows(2)
            .filter(|it| (it[0] - it[1]).abs() > 0.1)
            .count();
        assert!(steps > 4, "{is_grid}: {all:?}");
        let end = all[14];
        assert!(if is_grid {
            end < 0.7 * full
        } else {
            end == goal
        });
    }
}

#[test]
fn pictures_of_tabs_stay_when_the_desktop_changes() {
    let mut app = All::new(900.0, &["a", "b"]);
    app.tabs.run(Act::Overview);
    app.settle();
    for change in 0..3 {
        let mut look = crate::look::look(&app.window.ctx);
        match change {
            // (Workspace has no blur while the computer is busy)
            0 => look.blur = 0.0,
            1 => look.is_dark = false,
            _ => app.window.ctx.set_pixels_per_point(2.0),
        }
        crate::look::set_look(&app.window.ctx, look);
        app.settle();
        let of = |it: &egui::epaint::ClippedShape| match &it.shape {
            egui::Shape::Text(text) if text.galley.text() == "In the page" => {
                // (where its letters are in the picture with all of them)
                let all = text
                    .galley
                    .rows
                    .iter()
                    .flat_map(|row| &row.visuals.mesh.vertices);
                Some(all.map(|it| it.uv).collect::<Vec<_>>())
            }
            _ => None,
        };
        let all: Vec<_> = app.window.shapes.iter().filter_map(of).collect();
        let font = egui::TextStyle::Button.resolve(&app.window.ctx.global_style());
        let now = app.window.ctx.fonts_mut(|fonts| {
            fonts.layout_no_wrap("In the page".into(), font, egui::Color32::WHITE)
        });
        let now = now.rows.iter().flat_map(|row| &row.visuals.mesh.vertices);
        let now: Vec<_> = now.map(|it| it.uv).collect();
        assert_eq!(all, [now.clone(), now], "{change}");
    }
}

#[test]
fn delete_never_goes_to_a_page_that_nobody_can_see() {
    let mut app = All::new(900.0, &["a", "b", "c"]);
    app.tabs.run(Act::Overview);
    app.settle();
    let close = app.window.all("Close b");
    let close = close.last().and_then(|node| node.bounds()).unwrap();
    let at = pos2(close.x0 as f32 + 8.0, close.y0 as f32 + 8.0);
    app.click_at(at, PointerButton::Primary);
    assert_eq!(app.names(), "a c");
    app.did.clear();
    for held in [Modifiers::NONE, Modifiers::SHIFT] {
        let mut press = event(Key::Delete, true);
        if let Event::Key { modifiers, .. } = &mut press {
            *modifiers = held;
        }
        app.frame(vec![press]);
        app.settle();
        assert_eq!((app.did.len(), app.names()), (0, "a c".into()));
    }
    assert!(app.tabs.is_overview());
}

#[test]
fn the_keyboard_goes_back_when_the_overview_ends() {
    let mut app = All::new(900.0, &["a", "b"]);
    app.tab_to("List in a");
    let before = app.focused();
    for end in ["its keys", "Escape", "a tab"] {
        app.ctrl_shift(Key::O);
        assert!(app.tabs.is_overview() && app.focused() != before, "{end}");
        match end {
            "its keys" => app.ctrl_shift(Key::O),
            "Escape" => app.key(Key::Escape),
            _ => {
                // (what another one has isn't there)
                app.tab_to("b");
                app.key(Key::Enter);
            }
        }
        assert!(!app.tabs.is_overview(), "{end}");
        assert_eq!(app.focused(), before, "{end}");
    }
    // after a click, no button has a ring
    app.click_at(pos2(450.0, 500.0), PointerButton::Primary);
    app.window.ctx.memory_mut(|m| {
        let focused = m.focused().unwrap();
        m.surrender_focus(focused);
    });
    app.ctrl_shift(Key::O);
    let at = app
        .window
        .all("a")
        .last()
        .and_then(|it| it.bounds())
        .unwrap();
    app.click_at(
        pos2(at.x0 as f32 + 60.0, at.y0 as f32 + 60.0),
        PointerButton::Primary,
    );
    assert!(!app.tabs.is_overview());
    assert_eq!((app.shown, app.focused()), ("a", None));
}

#[test]
fn the_menu_of_a_picture_has_the_arrow_keys() {
    let mut app = All::new(900.0, &["a", "b"]);
    app.ctrl_shift(Key::O);
    app.tab_to("b");
    app.key(Key::Menu);
    assert!(app.has("Pin tab"));
    app.key(Key::ArrowDown);
    app.key(Key::Enter);
    assert!(app.has("b, pinned"), "{}", app.names());
    assert!(app.tabs.is_overview());
}

#[test]
fn a_double_click_on_a_picture_only_opens_the_tab() {
    let mut app = All::new(900.0, &["a", "b"]);
    app.ctrl_shift(Key::O);
    // (a thing of the page is there too)
    let to = app
        .window
        .all("a")
        .last()
        .and_then(|it| it.bounds())
        .unwrap();
    let mut at = pos2(to.x0 as f32 + 60.0, to.y0 as f32 + 30.0);
    at.y = at.y.max(to.y0 as f32 + 10.0);
    for _ in 0..2 {
        for pressed in [true, false] {
            let press = Event::PointerButton {
                pos: at,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            };
            app.frame(vec![Event::PointerMoved(at), press]);
        }
    }
    app.settle();
    assert_eq!((app.shown, app.opens), ("a", 0));
    assert!(app.picked.is_empty());
    // and the next click is for the page again
    app.window.time += 1.0;
    app.click_at(at, PointerButton::Primary);
    assert!(!app.picked.is_empty(), "nothing is at {at}");
}

#[test]
fn the_sidebar_and_the_search_leave_the_overview_alone() {
    for by_keys in [true, false] {
        let mut app = All::new(900.0, &["a", "b"]);
        app.ctrl_shift(Key::O);
        match by_keys {
            true => app.ctrl(Key::B),
            false => app.click("Sidebar"),
        }
        assert!(app.tabs.is_overview(), "{by_keys}");
        match by_keys {
            true => app.ctrl(Key::K),
            false => app.click("Search everything"),
        }
        assert!(app.search.is_open());
        app.key(Key::Escape);
        assert!(app.tabs.is_overview() && !app.search.is_open(), "{by_keys}");
    }
    // the same command in the menu does the same
    let mut app = All::new(900.0, &["a", "b"]);
    app.ctrl_shift(Key::O);
    app.click("Main menu");
    app.settle();
    app.did.clear();
    app.click("Places");
    assert_eq!(app.did, [Do::Sidebar]);
    assert!(app.tabs.is_overview());
}

#[test]
fn a_click_opens_what_was_pressed_and_not_what_came_there() {
    let mut app = All::new(900.0, &["a"]);
    app.click("Search everything");
    app.frame(vec![Event::Text("r".into())]);
    app.settle();
    app.did.clear();
    let at = app.window.rect("Saturn").center();
    let button = |pressed| Event::PointerButton {
        pos: at,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    app.frame(vec![Event::PointerMoved(at)]);
    app.frame(vec![button(true)]);
    app.more = vec!["Mercury"];
    app.frame(vec![]);
    app.frame(vec![button(false)]);
    app.frame(vec![]);
    assert_eq!(app.did, [Do::Go("Saturn")]);
}

#[test]
fn nothing_opens_if_one_that_looks_the_same_comes_or_goes() {
    let pressed = |more: [&[usize]; 2], by_keys: bool| {
        let (mut window, mut search, mut did) = (Window::new(), Search::default(), Vec::new());
        search.open();
        let mut frame = |window: &mut Window, events: Vec<Event>, all: &[usize]| {
            window.frame(events, |ui| {
                let menu = [Item::Command(Command::new(0, "X"))];
                let find = Command::new(0, "Search").icon(icon::SEARCH);
                let header = Header::new("Music", &menu).search(find, "Search", &mut search);
                header.show(ui);
                let picture = Picture::Icon(icon::FILE, egui::Color32::GRAY);
                let all = all
                    .iter()
                    .map(|id| Found::new("Songs", picture, "Same", *id));
                if search.is_open() {
                    did.extend(search.show(ui, &all.collect::<Vec<_>>(), &menu, ""));
                }
            });
        };
        frame(&mut window, vec![], more[0]);
        frame(&mut window, vec![Event::Text("Sam".into())], more[0]);
        window.time += 1.0;
        frame(&mut window, vec![], more[0]);
        frame(&mut window, vec![], more[0]);
        let pos = window.rect("Same").center();
        let button = |pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        if by_keys {
            frame(&mut window, vec![event(Key::Enter, true)], more[1]);
        } else {
            frame(&mut window, vec![Event::PointerMoved(pos)], more[0]);
            frame(&mut window, vec![button(true)], more[0]);
            frame(&mut window, vec![], more[1]);
            frame(&mut window, vec![button(false)], more[1]);
        }
        frame(&mut window, vec![], more[1]);
        did
    };
    for by_keys in [true, false] {
        assert_eq!(pressed([&[1], &[1]], by_keys), [1]);
        assert_eq!(pressed([&[1], &[2, 1]], by_keys), [0; 0]);
        assert_eq!(pressed([&[2, 1], &[1]], by_keys), [0; 0]);
    }
}

#[test]
fn what_cannot_run_does_nothing_in_the_path_and_next_to_the_search() {
    let (mut window, mut did) = (Window::new(), Vec::new());
    let mut add = |ui: &mut Ui| {
        let root = Command::new("Root", "Root").needs(false, "You can't open it");
        let path = [root, Command::new("Mid", "Mid"), Command::new("End", "End")];
        did.extend(Second::new().path(path).show(ui));
    };
    window.click("Root", &mut add);
    window.click("Mid", &mut add);
    assert_eq!(did, ["Mid"]);

    let (mut window, mut did, mut search) = (Window::new(), Vec::new(), Search::default());
    search.open();
    let menu = [Item::Command(Command::new("x", "X"))];
    let mut add = |ui: &mut Ui| {
        let sidebar = Command::new("Sidebar", "Sidebar").icon(icon::SIDEBAR);
        let find = Command::new("Search", "Search").icon(icon::SEARCH);
        let header = Header::new("Music", &menu)
            .sidebar(sidebar.needs(false, "There are no places"))
            .search(find, "Search all of it", &mut search);
        did.extend(header.show(ui));
    };
    window.frame(vec![], &mut add);
    window.click("Sidebar", &mut add);
    assert_eq!(did, [""; 0]);
}

#[test]
fn an_answer_is_for_the_tab_that_was_asked_about() {
    let mut app = All::new(1200.0, &["a", "b"]);
    app.tabs.set_changed(true);
    app.click("a");
    app.tabs.set_changed(true);
    app.tabs.run(Act::Close);
    assert!(app.tabs.asks());
    app.click("b, not saved");
    app.tabs.run(Act::Close);
    assert_eq!(
        *app.tabs.page(),
        "a",
        "people see what the question is about"
    );
    app.tabs.answer(true);
    app.settle();
    assert_eq!(app.names(), "b");
}
