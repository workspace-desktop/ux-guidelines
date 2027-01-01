//! Every part of the kit in every state, to look at and to try: `cargo run --example parts`.
//! Nothing in it does anything outside of its window.

use egui::epaint::text::{FontInsert, FontPriority, InsertFontFamily};
use egui::{
    Align2, Color32, ColorImage, Context, FontData, FontFamily, FontId, Id, Key, Modifiers, Rect,
    ScrollArea, Stroke, StrokeKind, TextureHandle, TextureOptions, Ui, pos2, vec2,
};
use workspace_kit::header::Header;
use workspace_kit::icon::{self, Icon};
use workspace_kit::look::{self, Look, MenuPlace, look, set_look};
use workspace_kit::menu::{Command, Item};
use workspace_kit::parts::{
    About, Button, Calendar, Card, Check, Column, Day, Dialog, Did, Doing, Field, Folder, How,
    List, Notices, Number, OneOf, Order, PickColor, Picked, Picture, Progress, Slider, Thing,
    badge, banner, card, empty, fold, heading, line, person, shortcuts, spinner,
};
use workspace_kit::style::{self, Kind};
use workspace_kit::tip::Hint;
use workspace_kit::{App, Side, eframe, egui, egui_phosphor::regular};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Do {
    Undo,
    Retry,
    AskDelete,
    AskRename,
    Rename,
    Delete,
    Quit,
    /// (this page only shows it)
    Nothing,
}

#[derive(Clone, Copy, PartialEq)]
enum View {
    Icons,
    List,
    Table,
    Tree,
}

#[derive(Clone, Copy, PartialEq)]
enum Sort {
    Name,
    Size,
    Date,
}

#[derive(Default)]
struct Texts {
    name: String,
    search: String,
    password: String,
    folder: String,
    fixed: String,
}

struct Parts {
    texts: Texts,
    view: View,
    sort: Sort,
    font: usize,
    paper: usize,
    hidden: bool,
    starts: bool,
    night: bool,
    thumbnails: bool,
    off: bool,
    on: bool,
    volume: f64,
    size: f64,
    plays: bool,
    /// When somebody started to copy.
    copies: Option<f64>,
    asks_delete: bool,
    asks_rename: bool,
    notices: Notices<Do>,
    /// How the things at work are shown, whether they move, and which one is chosen.
    things: View,
    /// The list with columns.
    has_tree: bool,
    picked: Picked<&'static str>,
    order: Order,
    is_closed: bool,
    runs: bool,
    chosen: usize,
    merges: bool,
    day: Option<Day>,
    born: Option<Day>,
    wide: f64,
    line: f64,
    copies_to_print: f64,
    color: Color32,
    note: String,
    asks_about: bool,
    asks_keys: bool,
    trip: Option<Day>,
    photo: TextureHandle,
    film: TextureHandle,
    page: TextureHandle,
    /// The fonts for trying, with their files. The first one is that of the kit.
    system_fonts: Vec<(String, Option<String>)>,
    system_font: usize,
}

const ACCENTS: [(&str, Color32); 6] = [
    ("Green", Color32::from_rgb(0x3a, 0x94, 0x4a)),
    ("Blue", Color32::from_rgb(0x35, 0x84, 0xe4)),
    ("Purple", Color32::from_rgb(0x91, 0x41, 0xac)),
    ("Red", Color32::from_rgb(0xe6, 0x2d, 0x42)),
    ("Orange", Color32::from_rgb(0xed, 0x5b, 0x00)),
    ("Yellow", Color32::from_rgb(0xf5, 0xc2, 0x11)),
];

const FONTS: [&str; 12] = [
    "Ubuntu",
    "Cantarell",
    "Inter",
    "Noto Sans",
    "Roboto",
    "Source Sans",
    "Fira Sans",
    "IBM Plex Sans",
    "Lato",
    "Open Sans",
    "Atkinson Hyperlegible",
    "DejaVu Sans",
];

const TAKEN: &str = "Invoices exists. Choose another name.";

impl Parts {
    fn main_menu() -> Vec<Item<Do>> {
        vec![
            Item::Menu(
                icon::FILE,
                "File".into(),
                vec![
                    Self::rename().into(),
                    Self::delete().into(),
                    Item::Line,
                    Command::new(Do::Quit, "Close window")
                        .icon(icon::CLOSE)
                        .keys(Modifiers::COMMAND, Key::Q)
                        .into(),
                ],
            ),
            Item::Menu(
                icon::RENAME,
                "Edit".into(),
                vec![
                    Command::new(Do::Undo, "Undo")
                        .icon(icon::UNDO)
                        .keys(Modifiers::COMMAND, Key::Z)
                        .into(),
                ],
            ),
        ]
    }

    fn rename() -> Command<Do> {
        Command::new(Do::AskRename, "Rename")
            .icon(icon::RENAME)
            .keys(Modifiers::COMMAND | Modifiers::SHIFT, Key::R)
    }

    fn delete() -> Command<Do> {
        Command::new(Do::AskDelete, "Delete 3 files")
            .icon(icon::TRASH)
            .keys(Modifiers::SHIFT, Key::Delete)
    }

    /// An app gets all of this from the settings of the desktop.
    fn looks(&mut self, ui: &mut Ui) {
        heading(ui, "Look");
        ui.label("Only for trying. Apps get this from the desktop.");
        ui.add_space(4.0);
        let before = look(ui.ctx());
        let mut now = before;
        ui.horizontal_wrapped(|ui| {
            OneOf::new(
                "Colors",
                &mut now.is_dark,
                [(true, "Dark"), (false, "Light")],
            )
            .tabs(ui);
            let corners = [
                (look::ROUND, "Round"),
                (look::SLIGHTLY_ROUND, "Slightly"),
                (look::SQUARE, "Square"),
            ];
            OneOf::new("Corners", &mut now.corners, corners).tabs(ui);
        });
        ui.horizontal_wrapped(|ui| {
            let accents = ACCENTS.map(|(name, color)| (color, name));
            OneOf::new("Accent color", &mut now.accent, accents).list(ui);
            let fonts = self.system_fonts.iter().map(|(name, _)| name.clone());
            let fonts = fonts.enumerate();
            if OneOf::new("Font", &mut self.system_font, fonts).list(ui) {
                let (name, file) = &self.system_fonts[self.system_font];
                use_font(ui.ctx(), name, file.as_deref());
            }
        });
        let (mut is_left, mut has_bar) = (now.side == Side::Left, now.menu == MenuPlace::Bar);
        Check::new("Window buttons on the left", &mut is_left).switch(ui);
        Check::new("Menu bar", &mut has_bar).switch(ui);
        Check::new("No animations", &mut now.is_calm).switch(ui);
        let mut has_blur = now.blur > 0.0;
        if Check::new("Blur behind questions", &mut has_blur).switch(ui) {
            now.blur = if has_blur { look::BLUR } else { 0.0 };
        }
        let now = Look {
            side: if is_left { Side::Left } else { Side::Right },
            menu: if has_bar {
                MenuPlace::Bar
            } else {
                MenuPlace::Button
            },
            ..now
        };
        if now != before {
            set_look(ui.ctx(), now);
        }
    }

    fn buttons(&mut self, ui: &mut Ui) -> Option<Do> {
        let mut what = None;
        heading(ui, "Buttons");
        ui.horizontal_wrapped(|ui| {
            if Button::new("Save").icon(icon::SAVE).important().show(ui) {
                self.notices.tell(Kind::Good, "Saved.");
            }
            let _ = Button::new("Open folder").icon(icon::OPEN).show(ui);
            let _ = Button::new("Details").show(ui);
            let _ = Button::new("Not now").quiet().show(ui);
            if Button::of(&Self::delete(), ui).danger().show(ui) {
                what = Some(Do::AskDelete);
            }
        });
        ui.label("Without what they need");
        ui.horizontal_wrapped(|ui| {
            let needs = "Choose a file first";
            let save = Button::new("Save").icon(icon::SAVE).important();
            let _ = save.needs(false, needs).show(ui);
            let _ = Button::new("Open folder").needs(false, needs).show(ui);
            let _ = Button::new("Not now").quiet().needs(false, needs).show(ui);
        });
        ui.label("With a menu, and with other ways to do the same");
        ui.horizontal_wrapped(|ui| {
            let sorts = [
                Command::new(Do::Nothing, "By name").one_of(true).into(),
                Command::new(Do::Nothing, "By size").one_of(false).into(),
            ];
            let _ = Button::new("Sort").menu(ui, &sorts);
            let others = [
                Command::new(Do::Nothing, "Save as")
                    .icon(icon::RENAME)
                    .into(),
                Command::new(Do::Nothing, "Save a copy")
                    .icon(icon::COPY)
                    .into(),
            ];
            let save = Button::new("Save").icon(icon::SAVE);
            let _ = save.important().split(ui, Do::Nothing, &others);
        });
        ui.label("At work, with two names, and only an icon");
        ui.horizontal_wrapped(|ui| {
            let sync = Button::new("Syncing").icon(Icon(regular::ARROWS_CLOCKWISE));
            let _ = sync.busy(true).show(ui);
            let (icon, name) = match self.plays {
                true => (Icon(regular::PAUSE), "Pause"),
                false => (Icon(regular::PLAY), "Play"),
            };
            let play = Button::new(name).icon(icon).room_for(&["Play", "Pause"]);
            self.plays ^= play.show(ui);
            let _ = Button::only_icon(icon::ADD, "Add").show(ui);
            let _ = Button::only_icon(icon::SETTINGS, "Settings")
                .quiet()
                .show(ui);
        });
        what
    }

    fn fields(&mut self, ui: &mut Ui) {
        let texts = &mut self.texts;
        heading(ui, "Text fields");
        Field::search("Search", &mut texts.search).show(ui);
        ui.add_space(4.0);
        Field::new("Name", &mut texts.name)
            .hint("Tax 2027")
            .show(ui);
        let is_taken = texts.folder.trim().eq_ignore_ascii_case("invoices");
        Field::new("Name of the folder", &mut texts.folder)
            .icon(icon::FOLDER)
            .problem(is_taken.then_some(TAKEN))
            .show(ui);
        Field::new("Password", &mut texts.password)
            .secret()
            .show(ui);
        Field::new("Server", &mut texts.fixed)
            .needs(false, "Disconnect first to change this")
            .show(ui);
    }

    fn choices(&mut self, ui: &mut Ui) {
        heading(ui, "Choices");
        let views = [
            (View::Icons, "Icons"),
            (View::List, "List"),
            (View::Table, "Table"),
        ];
        Check::new("Show this at every start", &mut self.starts).switch(ui);
        Check::new("Night light", &mut self.night)
            .needs(false, "This screen can't do that")
            .switch(ui);
        ui.add_space(4.0);
        OneOf::new("View", &mut self.view, views).tabs(ui);
        ui.add_space(4.0);
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 32.0;
            ui.vertical(|ui| {
                let sorts = [
                    (Sort::Name, "Name"),
                    (Sort::Size, "Size"),
                    (Sort::Date, "Last change"),
                ];
                OneOf::new("Sort by", &mut self.sort, sorts).radios(ui);
            });
            ui.vertical(|ui| {
                let needs = "Turn on thumbnails first";
                Check::new("Hidden files", &mut self.hidden).show(ui);
                Check::new("Thumbnails", &mut self.thumbnails).show(ui);
                Check::new("For videos too", &mut self.off)
                    .needs(self.thumbnails, needs)
                    .show(ui);
                Check::new("Dimmed and on", &mut self.on)
                    .needs(false, "This one is always dimmed")
                    .show(ui);
            });
        });
        ui.add_space(4.0);
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 16.0;
            ui.vertical(|ui| {
                let fonts = FONTS.iter().copied().enumerate();
                OneOf::new("Font, with a search", &mut self.font, fonts).list(ui);
            });
            ui.vertical(|ui| {
                let papers = ["A3", "A4", "A5", "Letter"].into_iter().enumerate();
                OneOf::new("Paper", &mut self.paper, papers).list(ui);
            });
        });
        ui.add_space(4.0);
        Slider::new("Volume", &mut self.volume, 0.0..=100.0)
            .unit("%")
            .show(ui);
        Slider::new("Size of the text", &mut self.size, 0.5..=2.0)
            .step(0.25)
            .show(ui);
        let mut fixed = 30.0;
        Slider::new("Brightness", &mut fixed, 0.0..=100.0)
            .unit("%")
            .needs(false, "This screen can't change its brightness")
            .show(ui);
    }

    fn tips(&mut self, ui: &mut Ui) {
        heading(ui, "Tooltips");
        ui.label("Rest the pointer on them, or go there with the Tab key.");
        ui.horizontal_wrapped(|ui| {
            let _ = Button::of(&Self::rename(), ui).show(ui);
            let words = "Opens the folder in a new window, and leaves this one as it is";
            let _ = Button::new("In a new window").about(words).show(ui);
            let _ = Button::new("Empty the trash")
                .needs(false, "The trash is already empty")
                .show(ui);
        });
        ui.label("With a picture, for what is hard to explain");
        ui.horizontal_wrapped(|ui| {
            let _ = Button::new("Merge").hint(merging()).show(ui);
            let _ = Button::new("Compress").hint(packing()).show(ui);
        });
        ui.horizontal_wrapped(|ui| {
            Check::new("Merge folders with the same name", &mut self.merges).switch(ui);
            merging().mark(ui);
        });
    }

    /// What happens to a thing shows on the thing itself, in every layout.
    fn things(&mut self, ui: &mut Ui) {
        heading(ui, "Things at work");
        ui.horizontal_wrapped(|ui| {
            let views = [
                (View::Icons, "Icons"),
                (View::List, "List"),
                (View::Table, "Table"),
                (View::Tree, "Tree"),
            ];
            OneOf::new("Layout", &mut self.things, views).tabs(ui);
            Check::new("Let them run", &mut self.runs).switch(ui);
        });
        let time = ui.input(|i| i.time) as f32;
        // (each at its own pace, and at the end it stays for a moment)
        let part = |seconds: f32, start: f32| match self.runs {
            true => ((time / seconds + start).fract() * 1.15).min(1.0),
            false => 0.45,
        };
        let gray = style::dim(ui.visuals());
        let file = |icon| Picture::Icon(Icon(icon), gray);
        let photo = Picture::Image(self.photo.id(), 1.5);
        let film = Picture::Image(self.film.id(), 16.0 / 9.0);
        // (pictures of what is in a folder look out of it)
        let of_photo = |name| Card::new(self.photo.id(), 1.5, name);
        let of_film = Card::new(self.film.id(), 16.0 / 9.0, "Film.mkv");
        let page = Card::new(self.page.id(), 0.75, "Letter.odt");
        let holiday = [of_photo("Beach.jpg"), of_film, of_photo("Sunset.jpg")];
        let folder = Folder::new(ui);
        let doing = |how, words, part| Some(Doing::new(how, words, part));
        let all = [
            (
                "Holiday",
                "8 things",
                Picture::Folder(folder.cards(holiday)),
                None,
            ),
            (
                "Sunset.jpg",
                "3.1 MB",
                photo,
                doing(How::Arrives, "Copying", Some(part(9.0, 0.0))),
            ),
            (
                "Film.mkv",
                "4.2 GB",
                film,
                doing(How::Packs, "Compressing", Some(part(14.0, 0.3))),
            ),
            (
                "Old sunset.jpg",
                "2.9 MB",
                photo,
                doing(How::Leaves, "Deleting", Some(part(7.0, 0.5))),
            ),
            (
                "Budget.ods",
                "48 KB",
                file(regular::FILE_XLS),
                doing(How::Arrives, "Downloading", Some(part(11.0, 0.2))),
            ),
            (
                "Notes.txt",
                "2 KB",
                file(regular::FILE_TEXT),
                doing(How::Leaves, "Deleting", Some(part(8.0, 0.1))),
            ),
            (
                "Photos.zip",
                "310 MB",
                file(regular::FILE_ZIP),
                doing(How::Unpacks, "Unpacking", Some(part(10.0, 0.6))),
            ),
            (
                "Website",
                "",
                Picture::Folder(folder),
                doing(How::Arrives, "Copying", None),
            ),
            (
                "Letters",
                "24 things",
                Picture::Folder(folder.cards([page, of_photo("Stamp.jpg")])),
                doing(How::Arrives, "Copying", Some(part(10.0, 0.4))),
            ),
            (
                "Old films",
                "12 GB",
                Picture::Folder(folder.cards([of_film])),
                doing(How::Packs, "Compressing", Some(part(12.0, 0.7))),
            ),
            (
                "Drafts",
                "3 things",
                Picture::Folder(folder.cards([page, page, page])),
                doing(How::Leaves, "Deleting", Some(part(8.0, 0.25))),
            ),
            (
                "Song.flac",
                "31 MB",
                file(regular::FILE_AUDIO),
                doing(How::Waits, "Comes next", None),
            ),
            (
                "Backup.tar",
                "9 GB",
                file(regular::FILE_ARCHIVE),
                doing(How::Failed, "No room left", None),
            ),
        ];
        let thing = |n: usize| {
            let (name, details, picture, doing) = &all[n];
            let thing = Thing::new(*picture, *name).doing(doing.as_ref());
            match self.things {
                View::List => thing,
                _ => thing.details(*details),
            }
        };
        let mut chosen = self.chosen;
        let mut show = |ui: &mut Ui, n: usize, level: usize| {
            let thing = thing(n).chosen(self.chosen == n).level(level);
            let item = match self.things {
                View::Icons => thing.tile(ui),
                _ => thing.row(ui),
            };
            if item.clicked() {
                chosen = n;
            }
        };
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing = vec2(2.0, 2.0);
            match self.things {
                View::Icons => {
                    ui.horizontal_wrapped(|ui| (0..all.len()).for_each(|n| show(ui, n, 0)));
                }
                View::List => ui.columns(2, |sides| {
                    for n in 0..all.len() {
                        show(&mut sides[usize::from(n >= all.len().div_ceil(2))], n, 0);
                    }
                }),
                View::Table => (0..all.len()).for_each(|n| show(ui, n, 0)),
                View::Tree => (0..all.len()).for_each(|n| show(ui, n, (1..7).contains(&n).into())),
            }
        });
        self.chosen = chosen;
        if self.runs {
            ui.ctx().request_repaint_after_secs(0.03);
        }
    }

    fn dates(&mut self, ui: &mut Ui) {
        heading(ui, "Dates");
        let today = Day::today();
        // (such as the appointments of a calendar app)
        let events = move |day: Day| match day.day() {
            _ if day.month() != today.month() => 0,
            8 | 14 | 27 => 1,
            19 => 2,
            22 => 5,
            _ => 0,
        };
        let calendar = Calendar::new("Appointments", &mut self.day);
        calendar.events(events).show(ui);
        line(ui);
        ui.horizontal_wrapped(|ui| {
            ui.vertical(|ui| {
                let born = Calendar::new("Day of birth", &mut self.born);
                born.until(today).field(ui);
            });
            ui.add_space(8.0);
            ui.vertical(|ui| {
                let trip = Calendar::new("Start of the trip", &mut self.trip);
                trip.from(today).field(ui);
            });
        });
    }

    fn numbers(&mut self, ui: &mut Ui) {
        heading(ui, "Numbers, colors and longer text");
        ui.horizontal_wrapped(|ui| {
            ui.vertical(|ui| {
                Number::new("Width", &mut self.wide, 1.0..=9999.0)
                    .unit(" px")
                    .show(ui)
            });
            ui.vertical(|ui| {
                Number::new("Line", &mut self.line, 0.0..=20.0)
                    .step(0.5)
                    .show(ui)
            });
        });
        PickColor::new("Color", &mut self.color).show(ui);
        let width = ui.available_width();
        Field::new("Note", &mut self.note)
            .lines(4)
            .width(width)
            .show(ui);
        ui.add_space(4.0);
        fold(ui, "Printing", "A4, 2 copies", false, |ui| {
            Number::new("Copies", &mut self.copies_to_print, 1.0..=99.0).show(ui);
        });
        fold(ui, "People with access", "3", true, |ui| {
            ui.horizontal(|ui| {
                for name in ["Ada Lovelace", "Alan Turing", "Grace"] {
                    person(ui, name, None, 36.0);
                }
                person(ui, "Sun", Some(self.photo.id()), 36.0);
            });
        });
    }

    fn lists(&mut self, ui: &mut Ui) {
        heading(ui, "Tables and trees");
        OneOf::new(
            "Show as",
            &mut self.has_tree,
            [(false, "Table"), (true, "Tree")],
        )
        .tabs(ui);
        const COLUMNS: [Column; 3] = [
            Column::new("Name", 0.0),
            Column::new("Size", 80.0).at_end(),
            Column::new("Kind", 90.0),
        ];
        // (name, size, kind, and whether it is in the folder)
        let mut all = vec![
            ("Recipes", 0, "Folder", false),
            ("Bread.md", 4, "Text", true),
            ("Plum cake.md", 12, "Text", true),
            ("Soup.md", 7, "Text", true),
            ("Garden plan.pdf", 820, "PDF", false),
            ("Harbor.jpg", 2400, "Picture", false),
            ("Packing list.txt", 1, "Text", false),
            ("Song idea.flac", 31000, "Music", false),
        ];
        let Order { by, is_down, .. } = self.order;
        all.sort_by(|a, b| {
            let order = match by {
                0 => a.0.cmp(b.0),
                1 => a.1.cmp(&b.1),
                _ => a.2.cmp(b.2),
            };
            let order = if is_down { order.reverse() } else { order };
            // (the folder, what is in it, and then the rest)
            let place = |it: &(&str, u32, &str, bool)| match it {
                (_, 0, ..) => 0,
                (.., true) => 1,
                _ => 2,
            };
            place(a).cmp(&place(b)).then(order)
        });
        let has_tree = self.has_tree;
        all.retain(|it| !it.3 || has_tree && !self.is_closed);
        let (folder, file) = (Picture::Folder(Folder::new(ui)), style::dim(ui.visuals()));
        let thing = |n: usize| {
            let (name, size, kind, is_in) = all[n];
            let size = if size == 0 {
                String::new()
            } else {
                format!("{size} kB")
            };
            let picture = match size.is_empty() {
                true => folder,
                false => Picture::Icon(icon::FILE, file),
            };
            let is_folder = size.is_empty();
            let thing = Thing::new(picture, name).level(usize::from(is_in));
            let thing = thing.cells([size, kind.to_owned()]);
            if is_folder {
                thing.folds(!self.is_closed)
            } else {
                thing
            }
        };
        let list = List::new("Files to try", &mut self.picked).columns(&COLUMNS, &mut self.order);
        let list = if has_tree { list.tree() } else { list };
        // (a list fills its place, so here it needs one of its own)
        let size = vec2(ui.available_width(), 300.0);
        let did = ui.allocate_ui(size, |ui| list.show(ui, all.len(), |n| all[n].0, thing));
        if let Some(Did::Fold(_)) = did.inner {
            self.is_closed ^= true;
        }
    }

    fn pages(&mut self, ui: &mut Ui) {
        heading(ui, "Pages and windows");
        let again = Button::new("Try again");
        banner(
            ui,
            Kind::Warning,
            "No connection. You see what was saved last.",
            Some(again),
        );
        banner(ui, Kind::Plain, "This folder is only for reading.", None);
        let words = "Files that you delete are here for 30 days.";
        empty(
            ui,
            icon::TRASH,
            "The trash is empty",
            words,
            Some(Button::new("Open Home")),
        );
        ui.horizontal_wrapped(|ui| {
            self.asks_about |= Button::new("About this app").show(ui);
            self.asks_keys |= Button::new("Shortcuts").show(ui);
        });
    }

    fn work(&mut self, ui: &mut Ui) {
        heading(ui, "Work and states");
        ui.horizontal_wrapped(|ui| {
            badge(ui, Kind::Plain, "Draft");
            badge(ui, Kind::Accent, "New");
            badge(ui, Kind::Good, "Up to date");
            badge(ui, Kind::Warning, "Almost full");
            badge(ui, Kind::Bad, "3 errors");
        });
        spinner(ui, "Reading the folder");
        let now = ui.input(|i| i.time);
        let part = self.copies.map(|from| ((now - from) / 6.0) as f32);
        Progress::new("Copying 3 files", part.unwrap_or(0.4).min(1.0)).show(ui);
        if part.is_some_and(|part| part >= 1.0) {
            self.copies = None;
            self.notices
                .offer(Kind::Good, "3 files were copied.", Do::Undo, "Undo");
        } else if part.is_some() {
            ui.ctx().request_repaint_after_secs(0.03);
        }
        Progress::new("Looking for updates", None).show(ui);
        Progress::new("Copying failed, the disk is full", 0.7)
            .kind(Kind::Bad)
            .show(ui);
        if Button::new("Copy 3 files").busy(part.is_some()).show(ui) {
            self.copies = Some(now);
        }
    }

    fn messages(&mut self, ui: &mut Ui) -> Option<Do> {
        let mut what = None;
        heading(ui, "Notices and questions");
        ui.horizontal_wrapped(|ui| {
            if Button::new("Move to trash").icon(icon::TRASH).show(ui) {
                let words = "3 files are in the trash.";
                self.notices.offer(Kind::Plain, words, Do::Undo, "Undo");
            }
            if Button::new("Fail").show(ui) {
                let words = "The server doesn't answer. Check the network and try again.";
                self.notices.offer(Kind::Bad, words, Do::Retry, "Try again");
            }
            if Button::new("Warn").show(ui) {
                self.notices.tell(Kind::Warning, "The disk is almost full.");
            }
        });
        line(ui);
        ui.label("A question never locks the window. Move it by its heading.");
        ui.horizontal_wrapped(|ui| {
            if Button::of(&Self::rename(), ui).show(ui) {
                what = Some(Do::AskRename);
            }
            if Button::of(&Self::delete(), ui).danger().show(ui) {
                what = Some(Do::AskDelete);
            }
        });
        what
    }

    fn questions(&mut self, ui: &Ui) -> Option<Do> {
        let links = [
            (
                "Source",
                "https://github.com/workspace-desktop/ux-guidelines",
            ),
            (
                "Report a problem",
                "https://github.com/workspace-desktop/ux-guidelines/issues",
            ),
        ];
        About::new("Parts of the kit", env!("CARGO_PKG_VERSION"))
            .picture(Picture::Folder(Folder::new(ui)))
            .words("Shows every part that apps of Workspace share, in every state.")
            .license("Apache 2.0")
            .links(&links)
            .show(ui.ctx(), &mut self.asks_about);
        let keys = Dialog::<()>::new("keys", "Shortcuts");
        keys.show(ui.ctx(), &mut self.asks_keys, |ui| {
            let others = [("Move the window", "Super+drag")];
            shortcuts(ui, &Self::main_menu(), &others);
        });
        let delete = Dialog::new("delete", "Delete 3 files?")
            .action(Do::Delete, Button::new("Delete 3 files").danger());
        let delete = delete.show(ui.ctx(), &mut self.asks_delete, |ui| {
            ui.label("Budget 2027.ods, Garden plan.pdf and Song idea.flac");
            ui.label("They don't go to the trash, so you can't get them back.");
        });
        let name = &mut self.texts.folder;
        let is_taken = name.trim().eq_ignore_ascii_case("invoices");
        let button = Button::new("Rename").important();
        let button = button
            .needs(!name.trim().is_empty(), "Write a name first")
            .needs(!is_taken, TAKEN);
        let rename = Dialog::new("rename", "Rename the folder").action(Do::Rename, button);
        let rename = rename.show(ui.ctx(), &mut self.asks_rename, |ui| {
            Field::new("New name", name)
                .width(ui.available_width())
                .problem(is_taken.then_some(TAKEN))
                .show(ui);
        });
        delete.or(rename)
    }

    fn run(&mut self, ui: &Ui, what: Do) {
        match what {
            Do::Nothing => {}
            Do::Undo => self.notices.tell(Kind::Plain, "Everything is as before."),
            Do::Retry => self.notices.tell(Kind::Good, "The server answers again."),
            Do::AskDelete => self.asks_delete = true,
            Do::AskRename => self.asks_rename = true,
            Do::Delete => self.notices.tell(Kind::Plain, "3 files were deleted."),
            Do::Rename => {
                let words = format!("The folder is now called {}.", self.texts.folder.trim());
                self.notices.offer(Kind::Good, words, Do::Undo, "Undo");
            }
            Do::Quit => ui.send_viewport_cmd(egui::ViewportCommand::Close),
        }
    }

    /// As many columns as there is room for. (F8)
    fn page(&mut self, ui: &mut Ui) -> Option<Do> {
        const GAP: f32 = 14.0;
        let mut what = None;
        let width = ui.available_width() - 2.0 * GAP;
        let count = ((width + GAP) / (400.0 + GAP)).floor().clamp(1.0, 3.0);
        let column = (width - (count - 1.0) * GAP) / count;
        let mut cards = |ui: &mut Ui, all: &[usize]| {
            ui.vertical(|ui| {
                ui.set_width(column);
                ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
                for n in all {
                    card(ui, |ui| match n {
                        0 => self.looks(ui),
                        1 => what = what.or(self.buttons(ui)),
                        2 => self.fields(ui),
                        3 => self.choices(ui),
                        4 => self.work(ui),
                        5 => self.tips(ui),
                        6 => self.things(ui),
                        8 => self.dates(ui),
                        9 => self.numbers(ui),
                        10 => self.pages(ui),
                        11 => self.lists(ui),
                        _ => what = what.or(self.messages(ui)),
                    });
                    ui.add_space(GAP - 8.0);
                }
            });
        };
        ui.add_space(GAP);
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = GAP;
            ui.add_space(GAP);
            match count as usize {
                1 => cards(ui, &[0, 6, 11, 8, 1, 5, 2, 9, 3, 4, 10, 7]),
                2 => {
                    cards(ui, &[0, 8, 11, 1, 5, 2, 10]);
                    cards(ui, &[6, 9, 3, 4, 7]);
                }
                _ => {
                    cards(ui, &[0, 8, 1, 10]);
                    cards(ui, &[6, 9, 5, 7]);
                    cards(ui, &[3, 11, 2, 4]);
                }
            }
        });
        what
    }
}

impl App for Parts {
    fn ui(&mut self, ui: &mut Ui) {
        let menu = Self::main_menu();
        let mut what = Header::new("Parts of the kit", &menu).show(ui);
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ui, |ui| {
                let area = ScrollArea::vertical().auto_shrink(false);
                what = what.or(area.show(ui, |ui| self.page(ui)).inner);
            });
        what = what.or(self.questions(ui));
        what = what.or(self.notices.show(ui));
        if let Some(what) = what {
            self.run(ui, what);
        }
    }
}

/// What "Merge" does with two folders: both have a file B, and there is only one in the end.
fn merging() -> Hint {
    let words = "What is in both folders goes into one. If a file is in both, you choose which \
                 one stays.";
    Hint::new("Merge", words).picture(vec2(280.0, 130.0), 3.0, |ui, rect, time| {
        let (painter, visuals) = (ui.painter(), ui.visuals());
        // (they wait, go together, and stay there for a while)
        let way = ((time % 4.5 - 0.9) / 1.1).clamp(0.0, 1.0);
        let way = way * way * (3.0 - 2.0 * way);
        let middle = rect.center() + vec2(0.0, -14.0);
        let side = 76.0 * (1.0 - way);
        let low = rect.bottom() - 22.0;
        for x in [-side, side] {
            let slot = Rect::from_center_size(middle + vec2(x, 0.0), vec2(84.0, 84.0));
            let folder = Picture::Folder(Folder::new(ui));
            folder.paint(ui, slot, Id::unique("merging"), None);
        }
        let apart = [
            ("A", -93.0, -30.0),
            ("B", -59.0, 0.0),
            ("B", 59.0, 0.0),
            ("C", 93.0, 30.0),
        ];
        for (name, from, to) in apart {
            let at = pos2(middle.x + from + (to - from) * way, low);
            let page = Rect::from_center_size(at, vec2(24.0, 28.0));
            let color = match name {
                "B" => style::accent(visuals),
                _ => style::mark(visuals, 0.3),
            };
            painter.rect_filled(page, 4.0, visuals.window_fill);
            let line = Stroke::new(1.5, color);
            painter.rect_stroke(page, 4.0, line, StrokeKind::Inside);
            let font = FontId::proportional(13.0);
            let middle = Align2::CENTER_CENTER;
            painter.text(at, middle, name, font, visuals.text_color());
        }
    })
}

/// A page with a heading and lines of text.
fn page(ctx: &Context) -> TextureHandle {
    let (wide, high) = (90, 120);
    let pixels = (0..wide * high).map(|n| {
        let (x, y) = (n % wide, n / wide);
        let end = [70, 78, 52, 78, 74, 78, 40][y / 14 % 7];
        let is_line = (12..108).contains(&y) && y % 14 < 5 && (12..end).contains(&x);
        match (is_line, y < 20) {
            (true, true) => Color32::from_rgb(0x35, 0x84, 0xe4),
            (true, false) => Color32::from_gray(150),
            _ => Color32::from_gray(252),
        }
    });
    let image = egui::ColorImage::new([wide, high], pixels.collect());
    ctx.load_texture("page", image, Default::default())
}

/// A file gets squeezed again and again.
fn packing() -> Hint {
    let words = "Puts the files into one archive that needs less room. Pictures and films hardly \
                 get smaller.";
    Hint::new("Compress", words).picture(vec2(280.0, 110.0), 2.4, |ui, rect, time| {
        let part = ((time % 4.0) / 3.0).min(1.0);
        let text = style::dim(ui.visuals());
        let file = Picture::Icon(Icon(regular::FILE_TEXT), text);
        let doing = Doing::new(How::Packs, "", part);
        file.paint(ui, rect.shrink(16.0), Id::unique("packing"), Some(&doing));
    })
}

/// Well-known fonts that this computer has, to try how apps look with them.
fn system_fonts() -> Vec<(String, Option<String>)> {
    const TRY: [&str; 11] = [
        "Inter",
        "Cantarell",
        "Noto Sans",
        "Roboto",
        "Source Sans 3",
        "Open Sans",
        "Fira Sans",
        "IBM Plex Sans",
        "Atkinson Hyperlegible Next",
        "Liberation Sans",
        "DejaVu Sans",
    ];
    let mut all = vec![("Adwaita Sans".into(), None)];
    for name in TRY {
        let found = std::process::Command::new("fc-match")
            .args([&format!("{name}:style=Regular"), "-f", "%{family}|%{file}"])
            .output();
        let found = found.map(|found| String::from_utf8_lossy(&found.stdout).into_owned());
        // (it names another font if it doesn't have that one)
        if let Some((family, file)) = found.unwrap_or_default().split_once('|')
            && family.split(',').any(|family| family == name)
        {
            all.push((name.into(), Some(file.into())));
        }
    }
    all
}

fn use_font(ctx: &Context, name: &str, file: Option<&str>) {
    // (the font of the icons stays)
    let mut fonts = ctx.fonts(|fonts| fonts.definitions().clone());
    let own = "trying";
    fonts.font_data.remove(own);
    for family in fonts.families.values_mut() {
        family.retain(|font| font != own);
    }
    ctx.set_fonts(fonts);
    let Some(file) = file else { return };
    match std::fs::read(file) {
        Ok(data) => ctx.add_font(FontInsert {
            name: own.into(),
            data: FontData::from_owned(data),
            families: vec![InsertFontFamily {
                family: FontFamily::Proportional,
                priority: FontPriority::Highest,
            }],
        }),
        Err(error) => eprintln!("{name} can't be read: {error}"),
    }
}

/// A picture with the sun over the sea, and one of a film at night.
fn picture(ctx: &Context, name: &str, size: [usize; 2], is_night: bool) -> TextureHandle {
    let rgb = Color32::from_rgb;
    let [high, low, water, sun] = match is_night {
        true => [
            rgb(12, 16, 44),
            rgb(60, 50, 110),
            rgb(20, 24, 60),
            rgb(240, 240, 220),
        ],
        false => [
            rgb(60, 70, 150),
            rgb(255, 150, 80),
            rgb(40, 60, 120),
            rgb(255, 235, 150),
        ],
    };
    let [width, height] = size.map(|side| side as f32);
    let pixel = |n: usize| {
        let (x, y) = ((n % size[0]) as f32 / width, (n / size[0]) as f32 / height);
        let far = vec2((x - 0.62) * width / height, y - 0.42).length();
        let hill = 0.66 - 0.16 * (x * 5.0).sin().max(0.0);
        match y {
            _ if far < 0.13 && y < 0.66 => sun,
            y if y > 0.66 => {
                let light = 0.5 * (1.0 - ((x - 0.62) * 7.0).abs()).max(0.0);
                let wave = ((y * 90.0).sin() * 0.5 + 0.5) * light;
                water.lerp_to_gamma(sun, wave)
            }
            y if y > hill => water.lerp_to_gamma(Color32::BLACK, 0.45),
            y => high.lerp_to_gamma(low, y / 0.66),
        }
    };
    let pixels = (0..size[0] * size[1]).map(pixel).collect();
    ctx.load_texture(name, ColorImage::new(size, pixels), TextureOptions::LINEAR)
}

fn main() -> eframe::Result {
    let parts = |ctx: &Context| Parts {
        things: View::Icons,
        has_tree: false,
        picked: Picked::default(),
        order: Order::default(),
        is_closed: false,
        runs: true,
        chosen: 0,
        merges: true,
        day: Some(Day::today().plus_days(12)),
        wide: 1920.0,
        line: 1.5,
        copies_to_print: 2.0,
        color: Color32::from_rgb(0x35, 0x84, 0xe4),
        note: "Bring the red folder.\nAsk about the key for the cellar.".into(),
        asks_about: false,
        asks_keys: false,
        born: Day::new(1987, 4, 23),
        trip: None,
        photo: picture(ctx, "photo", [144, 96], false),
        film: picture(ctx, "film", [160, 90], true),
        page: page(ctx),
        system_fonts: system_fonts(),
        system_font: 0,
        texts: Texts {
            folder: "Invoices".into(),
            password: "correct horse".into(),
            fixed: "files.example.org".into(),
            ..Default::default()
        },
        view: View::List,
        sort: Sort::Name,
        font: 0,
        paper: 1,
        hidden: false,
        starts: true,
        night: false,
        thumbnails: true,
        off: false,
        on: true,
        volume: 60.0,
        size: 1.0,
        plays: false,
        copies: None,
        asks_delete: false,
        asks_rename: false,
        notices: Notices::default(),
    };
    let size: Vec<f32> = (std::env::args().skip(1))
        .filter_map(|size| size.parse().ok())
        .collect();
    let size = match size[..] {
        [width, height] => vec2(width, height),
        _ => vec2(1280.0, 860.0),
    };
    workspace_kit::run("workspace-kit-parts", "Parts of the kit", size, parts)
}
