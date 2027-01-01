//! A file manager that only pretends, to try the parts of the kit: `cargo run --example files`.
//! With `-- 480 360` after that, the window opens in the smallest size.

use egui::{Align, Color32, Key, Modifiers, ScrollArea, Sense, Ui, vec2};
use workspace_kit::bottom::{Bottom, focus_filter};
use workspace_kit::header::Header;
use workspace_kit::icon::{self, Icon};
use workspace_kit::look::{self, MenuPlace, look, set_look};
use workspace_kit::menu::{self, Command, Item};
use workspace_kit::{App, Side, eframe, egui, egui_phosphor::regular, style};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Do {
    Back,
    Forward,
    Up,
    NewFolder,
    Trash,
    /// Anything that only says that it would run.
    Say(&'static str),
    Hidden,
    Filter,
    Top,
    Bottom,
    Mirror,
    Light,
    MenuBar,
    Corners(f32),
    Accent(Color32),
    Quit,
}

struct Files {
    open: Vec<&'static str>,
    /// Which of them is shown.
    at: usize,
    entries: Vec<String>,
    chosen: Option<usize>,
    shows_hidden: bool,
    filter: String,
    /// To the top or to the bottom, in the next frame.
    jump: Option<Align>,
    said: String,
}

const NEEDS_FILE: &str = "Choose a file first";

const ACCENTS: [(&str, Color32); 5] = [
    ("Green accent", Color32::from_rgb(0x3a, 0x94, 0x4a)),
    ("Blue accent", Color32::from_rgb(0x35, 0x84, 0xe4)),
    ("Purple accent", Color32::from_rgb(0x91, 0x41, 0xac)),
    ("Red accent", Color32::from_rgb(0xe6, 0x2d, 0x42)),
    ("Orange accent", Color32::from_rgb(0xed, 0x5b, 0x00)),
];

fn is_folder(name: &str) -> bool {
    name.starts_with('.') || !name.contains('.')
}

fn icon_of(name: &str) -> Icon {
    match name.rsplit_once('.') {
        _ if is_folder(name) => icon::FOLDER,
        Some((_, "jpg")) => Icon(regular::IMAGE),
        Some((_, "flac")) => Icon(regular::MUSIC_NOTES),
        Some((_, "ods")) => Icon(regular::TABLE),
        Some((_, "pdf")) => Icon(regular::FILE_PDF),
        _ => Icon(regular::FILE_TEXT),
    }
}

impl Files {
    fn say(id: &'static str, icon: Icon) -> Command<Do> {
        Command::new(Do::Say(id), id).icon(icon)
    }

    fn for_file(&self, id: &'static str, icon: Icon) -> Command<Do> {
        Self::say(id, icon).needs(self.chosen.is_some(), NEEDS_FILE)
    }

    fn splits() -> Vec<Item<Do>> {
        let all = [
            ("Right", regular::ARROW_SQUARE_RIGHT),
            ("Left", regular::ARROW_SQUARE_LEFT),
            ("Top", regular::ARROW_SQUARE_UP),
            ("Bottom", regular::ARROW_SQUARE_DOWN),
        ];
        let say = |(name, icon)| Self::say(name, Icon(icon)).into();
        all.map(say).into()
    }

    fn jumps() -> [Command<Do>; 2] {
        [
            Command::new(Do::Top, "To the top")
                .icon(icon::TO_TOP)
                .keys(Modifiers::COMMAND, Key::ArrowUp),
            Command::new(Do::Bottom, "To the bottom")
                .icon(icon::TO_BOTTOM)
                .keys(Modifiers::COMMAND, Key::ArrowDown),
        ]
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
        all.extend(corners);
        all.push(Item::Line);
        all.extend(accents);
        all
    }

    fn new_folder() -> Command<Do> {
        Command::new(Do::NewFolder, "New folder")
            .icon(icon::NEW_FOLDER)
            .keys(Modifiers::COMMAND | Modifiers::SHIFT, Key::N)
    }

    fn trash(&self) -> Command<Do> {
        Command::new(Do::Trash, "Move to trash")
            .icon(icon::TRASH)
            .keys(Modifiers::NONE, Key::Delete)
            .needs(self.chosen.is_some(), NEEDS_FILE)
    }

    fn nav(&self) -> [Command<Do>; 3] {
        [
            Command::new(Do::Back, "Back")
                .icon(icon::BACK)
                .keys(Modifiers::ALT, Key::ArrowLeft)
                .needs(self.at > 0, "This is the first folder"),
            Command::new(Do::Forward, "Forward")
                .icon(icon::FORWARD)
                .keys(Modifiers::ALT, Key::ArrowRight)
                .needs(self.at + 1 < self.open.len(), "This is the last folder"),
            Command::new(Do::Up, "Up one folder")
                .icon(icon::UP)
                .keys(Modifiers::ALT, Key::ArrowUp)
                .needs(self.open[self.at] != "Home", "Home is the top folder here"),
        ]
    }

    /// Every command, once. The buttons and the right-click menu only repeat some of them.
    fn main_menu(&self, ui: &Ui) -> Vec<Item<Do>> {
        let ctrl = Modifiers::COMMAND;
        let group = |name: &str, icon, items: Vec<Item<Do>>| Item::Menu(icon, name.into(), items);
        let [top, bottom] = Self::jumps();
        vec![
            group(
                "File",
                icon::FILE,
                vec![
                    Self::new_folder().into(),
                    self.for_file("Open", icon::OPEN)
                        .keys(Modifiers::NONE, Key::Enter)
                        .into(),
                    self.for_file("Open in new window", icon::NEW_WINDOW).into(),
                    self.trash().into(),
                    self.for_file("Properties", icon::PROPERTIES)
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
                    self.for_file("Cut", icon::CUT).keys(ctrl, Key::X).into(),
                    self.for_file("Copy", icon::COPY).keys(ctrl, Key::C).into(),
                    Self::say("Paste", icon::PASTE).keys(ctrl, Key::V).into(),
                    self.for_file("Copy path", icon::PATH).into(),
                    self.for_file("Copy name", icon::NAME).into(),
                    self.for_file("Rename", icon::RENAME)
                        .keys(ctrl | Modifiers::SHIFT, Key::R)
                        .into(),
                ],
            ),
            group(
                "Go",
                icon::GO,
                (self.nav().into_iter().chain([top, bottom]))
                    .map(Item::Command)
                    .collect(),
            ),
            group(
                "View",
                icon::VIEW,
                vec![
                    Command::new(Do::Hidden, "Hidden files")
                        .keys(ctrl, Key::H)
                        .checked(self.shows_hidden)
                        .into(),
                    Command::new(Do::Filter, "Filter this list")
                        .icon(icon::FILTER)
                        .keys(ctrl, Key::F)
                        .into(),
                ],
            ),
            group("Split", icon::SPLIT, Self::splits()),
            group(
                "Tools",
                icon::TOOLS,
                vec![
                    Self::say("Open terminal here", icon::TERMINAL).into(),
                    Self::say("Change the right-click menu", icon::CHANGE).into(),
                ],
            ),
            group("Appearance", Icon(regular::PALETTE), Self::looks(ui)),
        ]
    }

    /// The groups and their order are those of M16.
    fn file_menu(&self) -> Vec<Item<Do>> {
        let ctrl = Modifiers::COMMAND;
        let tools = [
            ("Open terminal here", icon::TERMINAL),
            ("Copy name", icon::NAME),
            ("Change the right-click menu", icon::CHANGE),
        ];
        vec![
            self.for_file("Open", icon::OPEN)
                .keys(Modifiers::NONE, Key::Enter)
                .into(),
            Self::say("Open in new window", icon::NEW_WINDOW).into(),
            Item::Menu(icon::SPLIT, "Open in split".into(), Self::splits()),
            Item::Line,
            Self::say("Cut", icon::CUT).keys(ctrl, Key::X).into(),
            Self::say("Copy", icon::COPY).keys(ctrl, Key::C).into(),
            Self::say("Paste", icon::PASTE).keys(ctrl, Key::V).into(),
            Self::say("Copy path", icon::PATH).into(),
            Item::Line,
            Self::say("Rename", icon::RENAME)
                .keys(ctrl | Modifiers::SHIFT, Key::R)
                .into(),
            Item::Menu(
                icon::TOOLS,
                "Tools".into(),
                tools
                    .map(|(name, icon)| Self::say(name, icon).into())
                    .into(),
            ),
            Item::Line,
            self.trash().into(),
            Self::say("Properties", icon::PROPERTIES)
                .keys(Modifiers::ALT, Key::Enter)
                .into(),
        ]
    }

    fn run(&mut self, ui: &Ui, what: Do) {
        self.said.clear();
        let mut look = look(ui.ctx());
        match what {
            Do::Back => self.at -= 1,
            Do::Forward => self.at += 1,
            Do::Up => {
                self.open.truncate(self.at + 1);
                self.open.push("Home");
                self.at += 1;
            }
            Do::NewFolder => {
                self.entries.insert(0, "New folder".into());
                self.chosen = Some(0);
            }
            Do::Trash => {
                if let Some(chosen) = self.chosen.take() {
                    self.entries.remove(chosen);
                }
            }
            Do::Say(what) => self.said = format!("This would run: {what}"),
            Do::Hidden => self.shows_hidden = !self.shows_hidden,
            Do::Filter => focus_filter(ui.ctx()),
            Do::Top => self.jump = Some(Align::Min),
            Do::Bottom => self.jump = Some(Align::Max),
            Do::Mirror => {
                look.side = match look.side {
                    Side::Left => Side::Right,
                    Side::Right => Side::Left,
                }
            }
            Do::Light => look.is_dark = !look.is_dark,
            Do::MenuBar => {
                look.menu = match look.menu {
                    MenuPlace::Button => MenuPlace::Bar,
                    MenuPlace::Bar => MenuPlace::Button,
                }
            }
            Do::Corners(radius) => look.corners = radius,
            Do::Accent(color) => look.accent = color,
            Do::Quit => ui.send_viewport_cmd(egui::ViewportCommand::Close),
        }
        set_look(ui.ctx(), look);
    }

    /// For a right click on the free space beside the rows. (S7)
    fn folder_menu(&self) -> Vec<Item<Do>> {
        vec![
            Self::new_folder().into(),
            Self::say("Paste", icon::PASTE)
                .keys(Modifiers::COMMAND, Key::V)
                .into(),
            Item::Line,
            Self::say("Open terminal here", icon::TERMINAL).into(),
        ]
    }

    fn is_shown(&self, name: &str) -> bool {
        let is_found = name.to_lowercase().contains(&self.filter.to_lowercase());
        is_found && (self.shows_hidden || !name.starts_with('.'))
    }

    /// For the bottom bar. (B2, L4)
    fn info(&self) -> String {
        let is_there = |name: &&String| self.shows_hidden || !name.starts_with('.');
        let all = self.entries.iter().filter(is_there).count();
        let shown = self.entries.iter().filter(|name| self.is_shown(name));
        let count = match self.filter.is_empty() {
            true => format!("{all} items"),
            false => format!("{} of {all}", shown.count()),
        };
        match self.said.is_empty() {
            true => count,
            false => format!("{count}. {}", self.said),
        }
    }

    fn list(&mut self, ui: &mut Ui) -> Option<Do> {
        let free = ui.interact(ui.clip_rect(), ui.scope_id().with("free"), Sense::CLICK);
        let mut what = menu::context(&free, &self.folder_menu());
        let jump = self.jump.take();
        if jump == Some(Align::Min) {
            ui.scroll_to_cursor(jump);
        }
        ui.spacing_mut().item_spacing = vec2(0.0, 6.0);
        for n in 0..self.entries.len() {
            if !self.is_shown(&self.entries[n]) {
                continue;
            }
            let size = vec2(ui.available_width() - 32.0, 28.0);
            let (rect, row) = ui.allocate_exact_size(size, Sense::click());
            let is_chosen = self.chosen == Some(n);
            let (painter, visuals) = (ui.painter(), ui.visuals());
            let radius = style::round(ui.ctx(), 8.0);
            if is_chosen {
                style::chosen(painter, visuals, rect, radius);
            } else if row.hovered() {
                painter.add(style::raised(painter, visuals, rect, radius, 0.08));
            }
            if row.has_focus() {
                let ring = style::ring(visuals);
                painter.rect_stroke(rect, radius, ring, egui::StrokeKind::Inside);
            }
            let (name, color) = (&self.entries[n], visuals.text_color());
            let mut slot = rect;
            (slot.min.x, slot.max.x) = (rect.left() + 8.0, rect.left() + 32.0);
            // (on the color of a chosen row, only that of the text can be seen well)
            let of_icon = match is_folder(name) {
                _ if is_chosen => color,
                true => style::accent(visuals),
                false => style::dim(visuals),
            };
            icon_of(name).paint(painter, slot, 20.0, of_icon);
            let (font, at) = (
                egui::FontId::proportional(14.0),
                slot.right_center() + vec2(8.0, 0.0),
            );
            painter.text(at, egui::Align2::LEFT_CENTER, name, font, color);
            row.widget_info(|| {
                egui::WidgetInfo::selected(egui::Role::Row, true, is_chosen, &self.entries[n])
            });
            // (the keys that open the menu of what has the focus, as the kit knows them)
            let is_menu_key = ui.input(|i| {
                i.key_pressed(Key::Menu) || i.modifiers.shift_only() && i.key_pressed(Key::F10)
            });
            let has_menu = row.secondary_clicked() || row.has_focus() && is_menu_key;
            if row.clicked() || has_menu {
                self.chosen = Some(n);
            }
            // (Enter only presses what has the focus, so a row opens by itself)
            if row.has_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                what = Some(Do::Say("Open"));
            }
            what = what.or(menu::context(&row, &self.file_menu()));
        }
        // (free space below a full list, too)
        ui.add_space(64.0);
        if jump == Some(Align::Max) {
            ui.scroll_to_cursor(jump);
        }
        what
    }
}

impl App for Files {
    fn ui(&mut self, ui: &mut Ui) {
        // Nothing happens to a file that nobody can see.
        let is_gone = |n: &usize| !self.is_shown(&self.entries[*n]);
        if self.chosen.as_ref().is_some_and(is_gone) {
            self.chosen = None;
        }
        let main_menu = self.main_menu(ui);
        let mut what = Header::new(self.open[self.at], &main_menu)
            .nav(self.nav())
            .actions([Self::new_folder(), self.trash()])
            .show(ui);
        let info = self.info();
        let bottom = Bottom::new(&info)
            .filter(&mut self.filter)
            .jumps(Self::jumps());
        what = what.or(bottom.show(ui));
        egui::CentralPanel::default().show(ui, |ui| {
            let area = ScrollArea::vertical().auto_shrink(false);
            what = what.or(area.show(ui, |ui| self.list(ui)).inner);
        });
        if let Some(what) = what {
            self.run(ui, what);
        }
    }
}

fn main() -> eframe::Result {
    let names = "Documents,Invoices,Music,Projects,Recipes,Screenshots,Budget 2027.ods,Garden plan.pdf,\
                 Meeting notes.md,Packing list.txt,Song idea.flac,Tax return.pdf,Trip to Hamburg.jpg,.config";
    let files = Files {
        open: vec!["Home", "Pictures from the trip to the sea in the summer"],
        at: 1,
        entries: names.split(',').map(String::from).collect(),
        chosen: None,
        shows_hidden: false,
        filter: String::new(),
        jump: None,
        said: String::new(),
    };
    let size: Vec<f32> = (std::env::args().skip(1))
        .filter_map(|size| size.parse().ok())
        .collect();
    let size = match size[..] {
        [width, height] => vec2(width, height),
        _ => vec2(800.0, 480.0),
    };
    workspace_kit::run("workspace-kit-files", "Files", size, |_| files)
}
