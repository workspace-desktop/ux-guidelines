//! Every part of the kit in every state, to look at and to try: `cargo run --example parts`.
//! Nothing in it does anything outside of its window.

use egui::{Color32, Key, Modifiers, ScrollArea, Ui, vec2};
use workspace_kit::header::Header;
use workspace_kit::icon::{self, Icon};
use workspace_kit::look::{self, Look, MenuPlace, look, set_look};
use workspace_kit::menu::{Command, Item};
use workspace_kit::parts::{
    Button, Check, Dialog, Field, Notices, OneOf, Progress, Slider, badge, card, heading, line,
    spinner,
};
use workspace_kit::style::Kind;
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
}

#[derive(Clone, Copy, PartialEq)]
enum View {
    Icons,
    List,
    Table,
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
    corner: usize,
    hidden: bool,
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
    fn looks(ui: &mut Ui) {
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
        });
        let (mut is_left, mut has_bar) = (now.side == Side::Left, now.menu == MenuPlace::Bar);
        Check::new("Window buttons on the left", &mut is_left).show(ui);
        Check::new("Menu bar", &mut has_bar).show(ui);
        Check::new("No animations", &mut now.is_calm).show(ui);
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
                let corners = ["Top left", "Top right", "Bottom left", "Bottom right"];
                let corners = corners.into_iter().enumerate();
                OneOf::new("Corner for notices", &mut self.corner, corners).list(ui);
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
                        0 => Self::looks(ui),
                        1 => what = what.or(self.buttons(ui)),
                        2 => self.fields(ui),
                        3 => self.choices(ui),
                        4 => self.work(ui),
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
                1 => cards(ui, &[0, 1, 2, 3, 4, 5]),
                2 => {
                    cards(ui, &[0, 1, 2]);
                    cards(ui, &[3, 4, 5]);
                }
                _ => {
                    cards(ui, &[0, 1]);
                    cards(ui, &[3, 5]);
                    cards(ui, &[2, 4]);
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

fn main() -> eframe::Result {
    let parts = Parts {
        texts: Texts {
            folder: "Invoices".into(),
            password: "correct horse".into(),
            fixed: "files.example.org".into(),
            ..Default::default()
        },
        view: View::List,
        sort: Sort::Name,
        font: 0,
        corner: 3,
        hidden: false,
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
    workspace_kit::run("workspace-kit-parts", "Parts of the kit", size, |_| parts)
}
