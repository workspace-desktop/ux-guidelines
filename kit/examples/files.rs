//! A file manager that only pretends, to try how the parts of the kit work together: `cargo run
//! --example files`. With `-- 480 360` after that, the window opens in the smallest size.

use egui::{Align, Color32, Key, Modifiers, Ui, vec2};
use std::collections::HashSet;
use workspace_kit::bottom::{Bottom, focus_filter};
use workspace_kit::glass::{Glass, glass, set_glass};
use workspace_kit::header::Header;
use workspace_kit::icon::{self, Icon};
use workspace_kit::look::{self, MenuPlace, look, set_look};
use workspace_kit::menu::{Command, Item};
use workspace_kit::own::Own;
use workspace_kit::parts::{
    Button, Column, Did, Folder, List, Order, Picked, Picture, Split, Thing, empty, heading,
};
use workspace_kit::search::{Found, Search};
use workspace_kit::second::Second;
use workspace_kit::sidebar::Sidebar;
use workspace_kit::tabs::{Act, Tabs};
use workspace_kit::{App, Side, eframe, egui, egui_phosphor::regular, style};

/// The place of a file in [`Files::all`].
type Id = usize;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Do {
    Back,
    Forward,
    Up,
    Go(Id),
    GoInTab(Id),
    Show(Id),
    NewTab,
    Tab(Act),
    Open,
    NewFolder,
    Rename,
    Renamed,
    All,
    Trash,
    /// Anything that only says that it would run.
    Say(&'static str),
    Look(Layout),
    /// Only for the button that chooses one of them.
    Looks,
    Star,
    /// Only for the three dots.
    More,
    Preview,
    Hidden,
    Sidebar,
    Search,
    Filter,
    Top,
    Bottom,
    Mirror,
    Light,
    MenuBar,
    Glass(Glass),
    Buttons,
    Standard,
    BottomBar,
    Corners(f32),
    Accent(Color32),
    Quit,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Layout {
    Table,
    Tree,
    Tiles,
}

#[derive(Clone)]
struct File {
    name: String,
    /// What it is in. Home is in itself.
    parent: Id,
    is_folder: bool,
    size: u64,
    /// How many days ago it was changed.
    days: u32,
    is_gone: bool,
    is_starred: bool,
}

/// What is in a tab.
#[derive(Clone)]
struct Page {
    open: Vec<Id>,
    /// Which of them is shown.
    at: usize,
    picked: Picked<Id>,
    filter: String,
    unfolded: HashSet<Id>,
    /// What the list shows now. It is only made again when something in `of` changes.
    rows: Rows,
}

/// The rows of a list, each with how deep it is in the tree.
#[derive(Clone, Default)]
struct Rows {
    of: Option<Of>,
    all: Vec<(Id, usize)>,
    /// How many there are without the filter, and with it, without those in folders of a tree.
    count: [usize; 2],
}

/// What the rows of a list depend on. Filtering and sorting all files in every frame would be slow.
#[derive(Clone, PartialEq)]
struct Of {
    folder: Id,
    version: u64,
    order: (usize, bool),
    filter: String,
    is_tree: bool,
    shows_hidden: bool,
}

/// The app. What a page needs is apart from the tabs, so that it can be used while one is drawn.
struct Window {
    files: Files,
    tabs: Tabs<Page>,
    own: Own<Do>,
    sidebar: Sidebar,
    search: Search,
}

struct Files {
    all: Vec<File>,
    /// Those in the sidebar.
    places: [Id; 4],
    /// Goes up with each change of a file.
    version: u64,
    order: Order,
    layout: Layout,
    has_preview: bool,
    preview: f32,
    shows_hidden: bool,
    said: String,
}

const HOME: Id = 0;
const NEEDS_FILE: &str = "Choose a file first";
const COLUMNS: [Column; 4] = [
    Column::new("Name", 0.0),
    Column::new("Size", 90.0).at_end(),
    Column::new("Kind", 110.0),
    Column::new("Changed", 120.0),
];

const ACCENTS: [(&str, Color32); 5] = [
    ("Green accent", Color32::from_rgb(0x3a, 0x94, 0x4a)),
    ("Blue accent", Color32::from_rgb(0x35, 0x84, 0xe4)),
    ("Purple accent", Color32::from_rgb(0x91, 0x41, 0xac)),
    ("Red accent", Color32::from_rgb(0xe6, 0x2d, 0x42)),
    ("Orange accent", Color32::from_rgb(0xed, 0x5b, 0x00)),
];

impl File {
    /// What it is, in words and as an icon.
    fn kind(&self) -> (&'static str, Icon) {
        match self.name.rsplit_once('.') {
            _ if self.is_folder => ("Folder", icon::FOLDER),
            Some((_, "jpg")) => ("Picture", Icon(regular::IMAGE)),
            Some((_, "flac")) => ("Music", Icon(regular::MUSIC_NOTES)),
            Some((_, "ods")) => ("Table", Icon(regular::TABLE)),
            Some((_, "pdf")) => ("PDF", Icon(regular::FILE_PDF)),
            _ => ("Text", Icon(regular::FILE_TEXT)),
        }
    }

    fn picture(&self, ui: &Ui) -> Picture {
        match self.is_folder {
            true => Picture::Folder(Folder::new(ui)),
            false => Picture::Icon(self.kind().1, style::dim(ui.visuals())),
        }
    }

    fn size(&self) -> String {
        match self.size {
            _ if self.is_folder => String::new(),
            size @ 0..1000 => format!("{size} B"),
            size @ 1000..1_000_000 => format!("{:.1} kB", size as f32 / 1e3),
            size => format!("{:.1} MB", size as f32 / 1e6),
        }
    }

    fn changed(&self) -> String {
        match self.days {
            0 => "Today".into(),
            1 => "Yesterday".into(),
            days => format!("{days} days ago"),
        }
    }
}

impl Page {
    fn new(folder: Id) -> Self {
        Self {
            open: vec![folder],
            at: 0,
            picked: Picked::default(),
            filter: String::new(),
            unfolded: HashSet::new(),
            rows: Rows::default(),
        }
    }

    fn folder(&self) -> Id {
        self.open[self.at]
    }

    fn go(&mut self, to: Id) {
        self.open.truncate(self.at + 1);
        self.open.push(to);
        self.step(self.at + 1);
    }

    fn step(&mut self, at: usize) {
        self.at = at;
        self.picked = Picked::default();
        self.filter.clear();
    }
}

fn say(id: &'static str, icon: Icon) -> Command<Do> {
    Command::new(Do::Say(id), id).icon(icon)
}

/// (A list needs the arrow keys with Ctrl for itself.)
fn jumps() -> [Command<Do>; 2] {
    let with = Modifiers::ALT | Modifiers::SHIFT;
    [
        Command::new(Do::Top, "To the top")
            .icon(icon::TO_TOP)
            .keys(with, Key::ArrowUp),
        Command::new(Do::Bottom, "To the bottom")
            .icon(icon::TO_BOTTOM)
            .keys(with, Key::ArrowDown),
    ]
}

fn new_folder() -> Command<Do> {
    Command::new(Do::NewFolder, "New folder")
        .icon(icon::NEW_FOLDER)
        .keys(Modifiers::COMMAND | Modifiers::SHIFT, Key::N)
}

fn select_all() -> Command<Do> {
    Command::new(Do::All, "Select all")
        .icon(Icon(regular::SELECTION_ALL))
        .keys(Modifiers::COMMAND, Key::A)
}

fn new_tab() -> Command<Do> {
    Command::new(Do::NewTab, "New tab")
        .icon(icon::ADD)
        .keys(Modifiers::COMMAND, Key::T)
}

fn search() -> Command<Do> {
    Command::new(Do::Search, "Search everything")
        .icon(icon::SEARCH)
        .keys(Modifiers::COMMAND, Key::K)
}

/// Only for trying. An app gets all of this from the settings of the desktop.
fn looks(ui: &Ui) -> Vec<Item<Do>> {
    let now = look(ui.ctx());
    let corners = [
        ("Round corners", look::ROUND),
        ("Slightly round corners", look::SLIGHTLY_ROUND),
        ("Square corners", look::SQUARE),
    ];
    let corners = corners.map(|(name, radius)| {
        let corners = Command::new(Do::Corners(radius), name);
        corners.one_of(now.corners == radius).into()
    });
    let accents = ACCENTS.map(|(name, color)| {
        let accent = Command::new(Do::Accent(color), name);
        accent.one_of(now.accent == color).into()
    });
    let mut all: Vec<Item<Do>> = vec![
        Command::new(Do::Light, "Light colors")
            .checked(!now.is_dark)
            .into(),
        Command::new(Do::MenuBar, "Menu bar")
            .checked(now.menu == MenuPlace::Bar)
            .into(),
        Command::new(Do::Mirror, "Window buttons on the left")
            .checked(now.side == Side::Left)
            .into(),
        Item::Line,
    ];
    let now = glass(ui.ctx());
    for (name, kind) in [
        ("Solid", Glass::Solid),
        ("Only the sidebar is glass", Glass::Sidebar),
        ("Sidebar and page are glass", Glass::Capsule),
    ] {
        let kind = Command::new(Do::Glass(kind), name).one_of(now == kind);
        all.push(kind.into());
    }
    all.push(Item::Line);
    all.extend(corners);
    all.push(Item::Line);
    all.extend(accents);
    all
}

impl Files {
    /// Also if only a folder above it is in the trash.
    fn is_gone(&self, id: Id) -> bool {
        self.way(id).iter().any(|id| self.all[*id].is_gone)
    }

    /// The folders that lead to this one.
    fn way(&self, mut to: Id) -> Vec<Id> {
        let mut way = vec![to];
        while to != HOME {
            to = self.all[to].parent;
            way.insert(0, to);
        }
        way
    }

    /// What is in a folder, in its order, without what the filter leaves out.
    fn inside(&self, folder: Id, filter: &str) -> Vec<Id> {
        let filter = filter.to_lowercase();
        let is_in = |id: &Id| {
            let file = &self.all[*id];
            let is_shown = self.shows_hidden || !file.name.starts_with('.');
            let is_here = *id != HOME && file.parent == folder && !file.is_gone;
            is_here && is_shown && file.name.to_lowercase().contains(&filter)
        };
        let mut all: Vec<Id> = (0..self.all.len()).filter(is_in).collect();
        all.sort_by(|a, b| {
            let (a, b) = (&self.all[*a], &self.all[*b]);
            let by_name = a.name.to_lowercase().cmp(&b.name.to_lowercase());
            let order = match self.order.by {
                0 => by_name,
                1 => a.size.cmp(&b.size).then(by_name),
                2 => a.kind().0.cmp(b.kind().0).then(by_name),
                _ => a.days.cmp(&b.days).then(by_name),
            };
            let order = if self.order.is_down {
                order.reverse()
            } else {
                order
            };
            // (folders first)
            b.is_folder.cmp(&a.is_folder).then(order)
        });
        all
    }

    /// The same with what is in the open folders of a tree.
    fn tree(&self, folder: Id, page: &Page, level: usize, rows: &mut Vec<(Id, usize)>) {
        for id in self.inside(folder, &page.filter) {
            rows.push((id, level));
            if page.unfolded.contains(&id) {
                self.tree(id, page, level + 1, rows);
            }
        }
    }

    /// Make the rows of this page again if something has changed.
    fn fill(&self, page: &mut Page) {
        let of = Of {
            folder: page.folder(),
            version: self.version,
            order: (self.order.by, self.order.is_down),
            filter: page.filter.clone(),
            is_tree: self.layout == Layout::Tree,
            shows_hidden: self.shows_hidden,
        };
        if page.rows.of.as_ref() == Some(&of) {
            return;
        }
        let here = self.inside(of.folder, &of.filter);
        let count = [self.inside(of.folder, "").len(), here.len()];
        let mut all = Vec::new();
        match of.is_tree {
            true => self.tree(of.folder, page, 0, &mut all),
            false => all.extend(here.into_iter().map(|id| (id, 0))),
        }
        // Nothing happens to a file that nobody can see.
        let shown: HashSet<Id> = all.iter().map(|(id, _)| *id).collect();
        page.picked.retain(|id| shown.contains(id));
        let of = Some(of);
        page.rows = Rows { of, all, count };
    }

    fn preview(&self) -> Command<Do> {
        Command::new(Do::Preview, "Preview")
            .icon(icon::VIEW)
            .small()
            .checked(self.has_preview)
    }

    fn rename(&self) -> Command<Do> {
        Command::new(Do::Rename, "Rename")
            .icon(icon::RENAME)
            .keys(Modifiers::COMMAND | Modifiers::SHIFT, Key::R)
    }

    fn trash(&self) -> Command<Do> {
        Command::new(Do::Trash, "Move to trash")
            .icon(icon::TRASH)
            .keys(Modifiers::NONE, Key::Delete)
    }

    /// The right-click menus of M16. `None` is free space.
    fn menu(&self, on: Option<&Id>, picked: &Picked<Id>) -> Vec<Item<Do>> {
        let ctrl = Modifiers::COMMAND;
        let paste = say("Paste", icon::PASTE).keys(ctrl, Key::V);
        let Some(on) = on else {
            return vec![
                new_folder().into(),
                Item::Line,
                paste.into(),
                select_all().into(),
                Item::Line,
                say("Open terminal here", icon::TERMINAL).into(),
                say("Properties", icon::PROPERTIES).into(),
            ];
        };
        let is_one = picked.len() == 1;
        let mut all: Vec<Item<Do>> = Vec::new();
        if is_one {
            let open = Command::new(Do::Open, "Open").icon(icon::OPEN);
            all.push(open.into());
            if self.all[*on].is_folder {
                let open = Command::new(Do::GoInTab(*on), "Open in new tab");
                all.push(open.icon(icon::ADD).into());
            }
            all.push(Item::Line);
        }
        all.extend([
            say("Cut", icon::CUT).keys(ctrl, Key::X).into(),
            say("Copy", icon::COPY).keys(ctrl, Key::C).into(),
            paste.into(),
            Item::Line,
        ]);
        if is_one {
            all.push(self.rename().into());
            all.push(Item::Line);
        }
        all.push(self.trash().into());
        all.push(say("Properties", icon::PROPERTIES).into());
        all
    }

    /// The open folder. What happens in it changes the page, so that is taken out of its tab.
    fn list(&mut self, ui: &mut Ui, page: &mut Page) -> Option<Do> {
        self.fill(page);
        let folder = page.folder();
        let has_filter = !page.filter.is_empty();
        let nothing = |ui: &mut Ui| {
            let (title, words) = match has_filter {
                false => (
                    "This folder is empty",
                    "Copy something here, or make a new folder.",
                ),
                true => (
                    "Nothing fits the filter",
                    "The filter is in the bottom bar.",
                ),
            };
            empty(ui, icon::FOLDER, title, words, None);
        };
        let (rows, unfolded) = (&page.rows.all, &page.unfolded);
        let pictures: [Picture; 2] = {
            let of = |is_folder| self.all.iter().find(|file| file.is_folder == is_folder);
            [true, false].map(|is| {
                of(is).map_or(Picture::Icon(icon::FILE, Color32::GRAY), |file| {
                    file.picture(ui)
                })
            })
        };
        let weak = style::dim(ui.visuals());
        let thing = |n: usize| {
            let (id, level) = rows[n];
            let file = &self.all[id];
            let picture = match file.is_folder {
                true => pictures[0],
                false => Picture::Icon(file.kind().1, weak),
            };
            let thing = Thing::new(picture, &file.name).level(level);
            let thing = match self.layout {
                Layout::Tiles => thing.details(file.size()),
                _ => thing.cells([file.size(), file.kind().0.into(), file.changed()]),
            };
            match file.is_folder {
                true => thing.folds(unfolded.contains(&id)),
                false => thing,
            }
        };
        let name = format!("Files in {}", self.all[folder].name);
        let mut order = self.order.clone();
        let list = List::new(&name, &mut page.picked)
            .menu(|on, picked| self.menu(on, picked))
            .empty(nothing);
        let list = match self.layout {
            Layout::Tiles => list.tiles(),
            Layout::Table => list.columns(&COLUMNS, &mut order),
            Layout::Tree => list.columns(&COLUMNS, &mut order).tree(),
        };
        let did = list.show(ui, rows.len(), |n| rows[n].0, thing);
        self.order = order;
        match did? {
            Did::Open(id) => {
                page.picked.only(id);
                Some(Do::Open)
            }
            Did::Fold(id) => {
                if !page.unfolded.remove(&id) {
                    page.unfolded.insert(id);
                }
                page.rows.of = None;
                None
            }
            Did::Rename(id, name) => {
                self.all[id].name = name;
                self.version += 1;
                Some(Do::Renamed)
            }
            Did::Menu(what) => Some(what),
        }
    }

    fn page(&mut self, ui: &mut Ui, page: &mut Page) -> Option<Do> {
        let inner = ui.max_rect().shrink2(vec2(10.0, 6.0));
        let ui = &mut ui.new_child(egui::UiBuilder::new().max_rect(inner));
        // (beside each other, both need some room)
        if !self.has_preview || ui.available_width() < 420.0 {
            return self.list(ui, page);
        }
        let (mut part, chosen) = (self.preview, page.picked.len());
        let file = page.picked.one().map(|id| self.all[*id].clone());
        let split = Split::new("Size of the preview", &mut part);
        let what = split.show(
            ui,
            |ui| self.list(ui, page),
            |ui| match file {
                Some(file) => {
                    ui.add_space(12.0);
                    let (_, slot) = ui.allocate_space(vec2(ui.available_width(), 130.0));
                    let id = ui.unique_id();
                    file.picture(ui).paint(ui, slot.shrink(8.0), id, None);
                    ui.vertical_centered(|ui| {
                        heading(ui, &file.name);
                        ui.label(format!("{}, {}", file.kind().0, file.changed()));
                        ui.label(file.size());
                    });
                }
                None => {
                    let title = match chosen {
                        0 => "Nothing is chosen".to_owned(),
                        count => format!("{count} files are chosen"),
                    };
                    empty(ui, icon::VIEW, &title, "", None::<Button>);
                }
            },
        );
        self.preview = part;
        what.0
    }
}

impl Window {
    fn nav(&self) -> [Command<Do>; 3] {
        let page = self.tabs.page();
        let (at, count, folder) = (page.at, page.open.len(), page.folder());
        [
            Command::new(Do::Back, "Back")
                .icon(icon::BACK)
                .keys(Modifiers::ALT, Key::ArrowLeft)
                .needs(at > 0, "This is the first folder"),
            Command::new(Do::Forward, "Forward")
                .icon(icon::FORWARD)
                .keys(Modifiers::ALT, Key::ArrowRight)
                .needs(at + 1 < count, "This is the last folder"),
            Command::new(Do::Up, "Up one folder")
                .icon(icon::UP)
                .keys(Modifiers::ALT, Key::ArrowUp)
                .needs(folder != HOME, "Home is the top folder here"),
        ]
    }

    fn sidebar(&self) -> Command<Do> {
        Command::new(Do::Sidebar, "Sidebar")
            .icon(icon::SIDEBAR)
            .keys(Modifiers::COMMAND, Key::B)
            .checked(self.sidebar.is_shown())
    }

    /// Every command, once. The buttons and the right-click menus only repeat some of them. (M1)
    fn main_menu(&self, ui: &Ui) -> Vec<Item<Do>> {
        let ctrl = Modifiers::COMMAND;
        let group = |name: &str, icon, items: Vec<Item<Do>>| Item::Menu(icon, name.into(), items);
        let [top, bottom] = jumps();
        let chosen = self.tabs.page().picked.len();
        let layout = |layout, name, icon| {
            let command = Command::new(Do::Look(layout), name).icon(icon);
            command.one_of(self.files.layout == layout).into()
        };
        let layouts = || -> Vec<Item<Do>> {
            vec![
                layout(Layout::Table, "Table", Icon(regular::TABLE)),
                layout(Layout::Tree, "Tree", Icon(regular::TREE_VIEW)),
                layout(Layout::Tiles, "Tiles", icon::TILES),
            ]
        };
        let now = match self.files.layout {
            Layout::Table => Icon(regular::TABLE),
            Layout::Tree => Icon(regular::TREE_VIEW),
            Layout::Tiles => icon::TILES,
        };
        let here = &self.files.all[self.tabs.page().folder()];
        let star = Command::new(Do::Star, "Star this folder")
            .icon(icon::STAR)
            .small()
            .checked(here.is_starred);
        let hidden = Command::new(Do::Hidden, "Hidden files")
            .keys(ctrl, Key::H)
            .checked(self.files.shows_hidden);
        let more = vec![
            new_folder().into(),
            say("Paste", icon::PASTE).keys(ctrl, Key::V).into(),
            select_all().into(),
            Item::Line,
            hidden.clone().into(),
            say("Open terminal here", icon::TERMINAL).into(),
            Item::Line,
            say("Properties of this folder", icon::PROPERTIES).into(),
        ];
        let for_files = |command: Command<Do>| command.needs(chosen > 0, NEEDS_FILE);
        let for_one = |command: Command<Do>| command.needs(chosen == 1, "Choose one file first");
        vec![
            group(
                "File",
                icon::FILE,
                vec![
                    new_folder().into(),
                    for_one(Command::new(Do::Open, "Open").icon(icon::OPEN)).into(),
                    for_files(self.files.trash()).into(),
                    for_files(say("Properties", icon::PROPERTIES))
                        .keys(Modifiers::ALT, Key::Enter)
                        .into(),
                    Item::Line,
                    Command::new(Do::Quit, "Close window")
                        .icon(icon::CLOSE)
                        .keys(ctrl, Key::Q)
                        .into(),
                ],
            ),
            group(
                "Edit",
                icon::RENAME,
                vec![
                    for_files(say("Cut", icon::CUT)).keys(ctrl, Key::X).into(),
                    for_files(say("Copy", icon::COPY)).keys(ctrl, Key::C).into(),
                    say("Paste", icon::PASTE).keys(ctrl, Key::V).into(),
                    select_all().into(),
                    for_files(say("Copy path", icon::PATH)).into(),
                    for_one(self.files.rename()).into(),
                ],
            ),
            group("Tabs", icon::TILES, {
                let mut all = vec![new_tab().into()];
                all.extend(self.tabs.menu(Do::Tab));
                all
            }),
            group("Go", icon::GO, {
                let all = self.nav().into_iter().chain([top, bottom, search()]);
                all.map(Item::Command).collect()
            }),
            group(
                "View",
                icon::VIEW,
                layouts()
                    .into_iter()
                    .chain([
                        // (these two are only for buttons)
                        Command::new(Do::Looks, "View of the list")
                            .icon(now)
                            .small()
                            .chooses(layouts())
                            .into(),
                        Command::new(Do::More, "More for this folder")
                            .icon(icon::DOTS)
                            .small()
                            .opens(more)
                            .into(),
                        Item::Line,
                        star.into(),
                        say("Open terminal here", icon::TERMINAL).into(),
                        say("Properties of this folder", icon::PROPERTIES).into(),
                        say("Reload", Icon(regular::ARROW_CLOCKWISE)).into(),
                        self.sidebar().into(),
                        Command::new(Do::BottomBar, "Bottom bar")
                            .checked(self.own.has_bottom())
                            .into(),
                        self.files.preview().into(),
                        hidden.into(),
                        Command::new(Do::Filter, "Filter this list")
                            .icon(icon::FILTER)
                            .keys(ctrl, Key::F)
                            .into(),
                        Item::Line,
                        Command::new(Do::Buttons, "Edit mode")
                            .icon(icon::CHANGE)
                            .into(),
                        Command::new(Do::Standard, "Restore standard buttons")
                            .icon(icon::UNDO)
                            .needs(!self.own.is_standard(), "These are the standard buttons")
                            .into(),
                    ])
                    .collect(),
            ),
            group("Appearance", Icon(regular::PALETTE), looks(ui)),
        ]
    }

    fn places(&self) -> Vec<Item<Do>> {
        let now = self.tabs.page().folder();
        // (they stay the same ones with another name)
        let place = |id: Id, icon: &'static str| {
            let name = self.files.all[id].name.clone();
            let command = Command::new(Do::Go(id), name).icon(Icon(icon));
            let command = command.needs(!self.files.is_gone(id), "It is in the trash");
            command.one_of(id == now)
        };
        let [documents, music, pictures, drive] = self.files.places;
        let drive = place(drive, regular::HARD_DRIVE);
        vec![
            place(HOME, regular::HOUSE).into(),
            place(documents, regular::FILE_TEXT).into(),
            place(music, regular::MUSIC_NOTES).into(),
            place(pictures, regular::IMAGE).into(),
            Item::Menu(
                Icon(regular::HARD_DRIVES),
                "Drives".into(),
                vec![drive.says("80 GB free").into()],
            ),
        ]
    }

    fn run(&mut self, ui: &Ui, what: Do) {
        self.files.said.clear();
        let mut look = look(ui.ctx());
        // What happens to a page can be seen.
        if !matches!(what, Do::Tab(_) | Do::Sidebar | Do::Search) {
            self.tabs.end_overview();
        }
        let here = self.tabs.page().folder();
        let page = self.tabs.page_mut();
        match what {
            Do::Back => self.step(-1),
            Do::Forward => self.step(1),
            Do::Up => self.go(self.files.all[here].parent),
            Do::Go(to) if to != here => self.go(to),
            Do::Go(_) => {}
            Do::GoInTab(to) => self
                .tabs
                .open(self.files.all[to].name.clone(), Page::new(to)),
            Do::Show(id) if self.files.all[id].is_folder => self.go(id),
            Do::Show(id) => {
                self.go(self.files.all[id].parent);
                self.tabs.page_mut().picked.only(id);
            }
            Do::NewTab => self.tabs.open("Home", Page::new(HOME)),
            Do::Tab(act) => self.tabs.run(act),
            Do::Open => {
                if let Some(id) = page.picked.one().copied() {
                    self.open(id);
                }
            }
            Do::NewFolder => {
                let id = self.files.all.len();
                page.filter.clear();
                page.picked.rename(id, "New folder");
                self.files.version += 1;
                self.files.all.push(File {
                    name: "New folder".into(),
                    parent: here,
                    is_folder: true,
                    size: 0,
                    days: 0,
                    is_gone: false,
                    is_starred: false,
                });
            }
            Do::Rename => {
                if let Some(id) = page.picked.one().copied() {
                    page.picked.rename(id, &self.files.all[id].name);
                }
            }
            Do::All => {
                let all = page.rows.all.iter().map(|(id, _)| *id);
                page.picked.set(all);
            }
            Do::Trash => {
                for id in page.picked.iter() {
                    self.files.all[*id].is_gone = true;
                }
                self.files.version += 1;
            }
            Do::Say(what) => self.files.said = format!("This would run: {what}"),
            Do::Look(layout) => self.files.layout = layout,
            Do::Looks | Do::More => {}
            Do::Star => self.files.all[here].is_starred ^= true,
            Do::Preview => self.files.has_preview ^= true,
            Do::Hidden => self.files.shows_hidden ^= true,
            Do::Sidebar => self.sidebar.toggle(),
            Do::Search => self.search.open(),
            Do::Filter => focus_filter(ui.ctx()),
            Do::Top => page.picked.jump(Align::Min),
            Do::Bottom => page.picked.jump(Align::Max),
            Do::Mirror => {
                look.side = match look.side {
                    Side::Left => Side::Right,
                    Side::Right => Side::Left,
                }
            }
            // (the names of the tabs follow below)
            Do::Renamed => {}
            Do::Light => look.is_dark = !look.is_dark,
            Do::MenuBar => {
                look.menu = match look.menu {
                    MenuPlace::Button => MenuPlace::Bar,
                    MenuPlace::Bar => MenuPlace::Button,
                }
            }
            Do::Buttons => self.own.change(),
            Do::Standard => self.own.restore(),
            Do::BottomBar => self.own.toggle_bottom(),
            Do::Glass(kind) => set_glass(ui.ctx(), kind),
            Do::Corners(radius) => look.corners = radius,
            Do::Accent(color) => look.accent = color,
            Do::Quit => ui.send_viewport_cmd(egui::ViewportCommand::Close),
        }
        set_look(ui.ctx(), look);
        // (a folder can be open in several tabs)
        let all = &self.files.all;
        self.tabs.set_names(|page| all[page.folder()].name.clone());
    }

    /// Back or forward. A pinned tab keeps its page here too, and the other one opens beside it.
    fn step(&mut self, by: isize) {
        let is_pinned = self.tabs.is_pinned();
        let page = self.tabs.page_mut();
        // (another tab may have opened in this frame, and that has no such page)
        let Some(at) = page.at.checked_add_signed(by) else {
            return;
        };
        match page.open.get(at).copied() {
            Some(to) if is_pinned => self.go(to),
            Some(_) => page.step(at),
            None => {}
        }
    }

    /// A pinned tab keeps its page. (T9)
    fn go(&mut self, to: Id) {
        match self.tabs.is_pinned() {
            true => self
                .tabs
                .open(self.files.all[to].name.clone(), Page::new(to)),
            false => self.tabs.page_mut().go(to),
        }
    }

    fn open(&mut self, id: Id) {
        match self.files.all[id].is_folder {
            true => self.go(id),
            false => self.files.said = format!("This would open {}", self.files.all[id].name),
        }
    }

    /// For the bottom bar. (B2, L4)
    fn info(&mut self) -> String {
        let page = self.tabs.page_mut();
        self.files.fill(page);
        let (chosen, [all, here]) = (page.picked.len(), page.rows.count);
        let mut info = match page.filter.is_empty() {
            true => format!("{all} items"),
            false => format!("{here} of {all}"),
        };
        if chosen > 0 {
            info = format!("{info}, {chosen} chosen");
        }
        match self.files.said.is_empty() {
            true => info,
            false => format!("{info}. {}", self.files.said),
        }
    }

    /// (With more files, an app searches on a thread of its own.)
    fn found(&self, ui: &Ui) -> Vec<Found<'static, Do>> {
        let text = self.search.text().to_lowercase();
        if text.is_empty() {
            return Vec::new();
        }
        let fits = |id: &Id| {
            let file = &self.files.all[*id];
            let is_shown = self.files.shows_hidden || !file.name.starts_with('.');
            let is_there = *id != HOME && !self.files.is_gone(*id) && is_shown;
            is_there && file.name.to_lowercase().contains(&text)
        };
        let mut all: Vec<Id> = (0..self.files.all.len()).filter(fits).collect();
        all.sort_by_key(|id| !self.files.all[*id].is_folder);
        let found = all.into_iter().map(|id| {
            let file = &self.files.all[id];
            let way = self.files.way(file.parent).into_iter();
            let way: Vec<&str> = way.map(|id| self.files.all[id].name.as_str()).collect();
            let kind = if file.is_folder { "Folders" } else { "Files" };
            let found = Found::new(kind, file.picture(ui), file.name.clone(), Do::Show(id));
            found.place(way.join(" / "))
        });
        found.collect()
    }
}

impl App for Window {
    fn ui(&mut self, ui: &mut Ui) {
        let main_menu = self.main_menu(ui);
        let title = self.tabs.name().to_owned();
        let nav = self.nav();
        let mut what = Header::new(&title, &main_menu)
            .sidebar(self.sidebar())
            .search(search(), "Search this computer", &mut self.search)
            .tabs(&mut self.tabs, Some(new_tab()))
            .own(&mut self.own)
            .show(ui);
        if self.search.is_open() {
            let found = self.found(ui);
            let note = "Only looked in the folders of this example";
            let note = if found.is_empty() { "" } else { note };
            what = what.or(self.search.show(ui, &found, &main_menu, note));
        } else {
            let way = self
                .files
                .way(self.tabs.page().folder())
                .into_iter()
                .map(|id| {
                    let part = Command::new(Do::Go(id), self.files.all[id].name.clone());
                    if id == HOME {
                        part.icon(Icon(regular::HOUSE))
                    } else {
                        part
                    }
                });
            let way: Vec<_> = way.collect();
            let second = Second::new().nav(nav).path(way);
            let second = second.own(&mut self.own, &main_menu);
            what = what.or(second.show(ui));
            let info = self.info();
            let bottom = Bottom::new(&info)
                .filter(&mut self.tabs.page_mut().filter)
                .jumps(jumps())
                .own(&mut self.own, &main_menu);
            what = what.or(bottom.show(ui));
            let places = self.places();
            let of_place = |what: &Do| match what {
                Do::Go(id) => vec![
                    Command::new(Do::GoInTab(*id), "Open in new tab")
                        .icon(icon::ADD)
                        .into(),
                    say("Properties", icon::PROPERTIES).into(),
                ],
                _ => Vec::new(),
            };
            what = what.or(self.sidebar.show(ui, "Places", &places, of_place));
            let files = &mut self.files;
            let page = |ui: &mut Ui, page: &mut Page| files.page(ui, page);
            what = what.or(self.tabs.show(ui, Some(Do::NewTab), page));
        }
        if let Some(what) = what {
            self.run(ui, what);
        }
    }
}

/// Folders and files, with what is in a folder after its colon.
const NAMES: &str = "Home:Documents,Music,Pictures,Projects,Recipes,Backup,Budget 2027.ods,Garden \
    plan.pdf,Meeting notes.md,Packing list.txt,.config.txt
Documents:Invoices,Letters,Insurance.pdf,Lease.pdf,Passport.jpg,Tax return.pdf
Invoices:January.pdf,February.pdf,March.pdf,Dentist.pdf,Electricity.pdf
Letters:To the bank.md,To grandma.md
Music:Song idea.flac,Rain on the roof.flac,Third take with the new microphone.flac
Pictures:Trip to Hamburg,Cat.jpg,Sunset.jpg,Kitchen.jpg
Trip to Hamburg:Harbor.jpg,Lighthouse.jpg,Fish market.jpg
Projects:Bird house,Website
Bird house:Plan.pdf,Wood.ods
Website:Index.md,Colors.txt
Recipes:Bread.md,Soup.md,Plum cake.md
Backup:Old letters.md";

fn files() -> Vec<File> {
    let mut all: Vec<File> = Vec::new();
    let mut add = |name: &str, parent: Id| {
        let n = all.len() as u64;
        all.push(File {
            name: name.trim().into(),
            parent,
            is_folder: !name.contains('.'),
            size: if name.contains('.') {
                (n * n * 7919) % 9_000_000 + 200
            } else {
                0
            },
            days: (n * 13 % 40) as u32,
            is_gone: false,
            is_starred: false,
        });
        (all.len() - 1, all.clone())
    };
    let (_, mut known) = add("Home", HOME);
    for line in NAMES.lines() {
        let Some((folder, names)) = line.split_once(':') else {
            continue;
        };
        let parent = known.iter().position(|file| file.name == folder);
        for name in names.split(',') {
            known = add(name, parent.unwrap_or(HOME)).1;
        }
    }
    all
}

fn main() -> eframe::Result {
    let size: Vec<f32> = (std::env::args().skip(1))
        .filter_map(|size| size.parse().ok())
        .collect();
    let size = match size[..] {
        [width, height] => vec2(width, height),
        _ => vec2(1000.0, 640.0),
    };
    let all = files();
    let place = |name| all.iter().position(|file| file.name == name);
    let files = Files {
        places: ["Documents", "Music", "Pictures", "Backup"]
            .map(|name| place(name).unwrap_or(HOME)),
        all,
        version: 0,
        order: Order::default(),
        layout: Layout::Table,
        has_preview: false,
        preview: 0.65,
        shows_hidden: false,
        said: String::new(),
    };
    let window = Window {
        files,
        tabs: Tabs::new("Home", Page::new(HOME))
            .icon(icon::FOLDER)
            .copies(Page::clone),
        own: Own::new([
            vec![],
            vec![Do::Looks, Do::Star, Do::Preview, Do::More],
            vec![],
        ]),
        sidebar: Sidebar::default(),
        search: Search::default(),
    };
    let has = |word: &str| std::env::args().any(|it| it == word);
    let (is_light, is_left) = (has("--light"), has("--left"));
    let kind = match (has("--solid"), has("--sidebar")) {
        (true, _) => Glass::Solid,
        (_, true) => Glass::Sidebar,
        _ => Glass::Capsule,
    };
    workspace_kit::run("workspace-kit-files", "Files", size, move |ctx| {
        set_glass(ctx, kind);
        if is_light {
            let now = look(ctx);
            let is_dark = false;
            set_look(ctx, look::Look { is_dark, ..now });
        }
        if is_left {
            let (now, side) = (look(ctx), Side::Left);
            set_look(ctx, look::Look { side, ..now });
        }
        window
    })
}
