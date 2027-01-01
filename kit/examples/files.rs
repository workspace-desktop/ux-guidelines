//! A file manager that only pretends, to try the parts of the kit: `cargo run --example files`.
//! With `-- 480 360` after that, the window opens in the smallest size.

use egui::{Key, Modifiers, ScrollArea, Sense, Ui, vec2};
use workspace_kit::header::Header;
use workspace_kit::menu::{self, Command, Item};
use workspace_kit::{App, Side, eframe, egui, icon, style};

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
    Mirror,
    Light,
    Quit,
}

struct Files {
    open: Vec<&'static str>,
    /// Which of them is shown.
    at: usize,
    entries: Vec<String>,
    chosen: Option<usize>,
    shows_hidden: bool,
    side: Side,
    is_light: bool,
    said: String,
}

const NEEDS_FILE: &str = "Choose a file first";

impl Files {
    fn say(id: &'static str) -> Command<Do> {
        Command::new(Do::Say(id), id)
    }

    fn for_file(&self, id: &'static str) -> Command<Do> {
        Self::say(id).needs(self.chosen.is_some(), NEEDS_FILE)
    }

    fn new_folder() -> Command<Do> {
        Command::new(Do::NewFolder, "New folder")
            .icon(icon::FOLDER)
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
    fn main_menu(&self) -> Vec<Item<Do>> {
        let ctrl = Modifiers::COMMAND;
        let split = ["Right", "Left", "Top", "Bottom"];
        let group = |name: &str, items: Vec<Item<Do>>| Item::Menu(name.into(), items);
        vec![
            group(
                "File",
                vec![
                    Self::new_folder().into(),
                    self.for_file("Open")
                        .keys(Modifiers::NONE, Key::Enter)
                        .into(),
                    self.for_file("Open in new window").into(),
                    self.trash().into(),
                    self.for_file("Properties")
                        .keys(Modifiers::ALT, Key::Enter)
                        .into(),
                    Item::Line,
                    Command::new(Do::Quit, "Close window")
                        .keys(ctrl, Key::Q)
                        .into(),
                ],
            ),
            group(
                "Edit",
                vec![
                    self.for_file("Cut").keys(ctrl, Key::X).into(),
                    self.for_file("Copy").keys(ctrl, Key::C).into(),
                    Self::say("Paste").keys(ctrl, Key::V).into(),
                    self.for_file("Copy path").into(),
                    self.for_file("Copy name").into(),
                    self.for_file("Rename")
                        .keys(ctrl | Modifiers::SHIFT, Key::R)
                        .into(),
                ],
            ),
            group("Go", self.nav().map(Item::Command).into()),
            group(
                "View",
                vec![
                    Command::new(Do::Hidden, "Hidden files")
                        .keys(ctrl, Key::H)
                        .checked(self.shows_hidden)
                        .into(),
                    Command::new(Do::Mirror, "Window buttons on the left")
                        .checked(self.side == Side::Left)
                        .into(),
                    Command::new(Do::Light, "Light colors")
                        .checked(self.is_light)
                        .into(),
                ],
            ),
            group("Split", split.map(|side| Self::say(side).into()).into()),
            group(
                "Tools",
                vec![
                    Self::say("Open terminal here").into(),
                    Self::say("Change the right-click menu").into(),
                ],
            ),
        ]
    }

    /// The groups and their order are those of M16.
    fn file_menu(&self) -> Vec<Item<Do>> {
        let ctrl = Modifiers::COMMAND;
        let split = ["Right", "Left", "Top", "Bottom"].map(|side| Self::say(side).into());
        let tools = [
            "Open terminal here",
            "Copy name",
            "Change the right-click menu",
        ];
        vec![
            self.for_file("Open")
                .icon(icon::FILE)
                .keys(Modifiers::NONE, Key::Enter)
                .into(),
            Self::say("Open in new window").into(),
            Item::Menu("Open in split".into(), split.into()),
            Item::Line,
            Self::say("Cut").keys(ctrl, Key::X).into(),
            Self::say("Copy").keys(ctrl, Key::C).into(),
            Self::say("Paste").keys(ctrl, Key::V).into(),
            Self::say("Copy path").into(),
            Item::Line,
            Self::say("Rename")
                .keys(ctrl | Modifiers::SHIFT, Key::R)
                .into(),
            Item::Menu(
                "Tools".into(),
                tools.map(|tool| Self::say(tool).into()).into(),
            ),
            Item::Line,
            self.trash().into(),
            Self::say("Properties")
                .keys(Modifiers::ALT, Key::Enter)
                .into(),
        ]
    }

    fn run(&mut self, ui: &Ui, what: Do) {
        self.said = format!("{what:?}");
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
            Do::Mirror => {
                self.side = match self.side {
                    Side::Left => Side::Right,
                    Side::Right => Side::Left,
                }
            }
            Do::Light => {
                self.is_light = !self.is_light;
                ui.set_theme(match self.is_light {
                    true => egui::Theme::Light,
                    false => egui::Theme::Dark,
                });
            }
            Do::Quit => ui.send_viewport_cmd(egui::ViewportCommand::Close),
        }
    }

    /// For a right click on the free space beside the rows. (S7)
    fn folder_menu(&self) -> Vec<Item<Do>> {
        vec![
            Self::new_folder().into(),
            Self::say("Paste").keys(Modifiers::COMMAND, Key::V).into(),
            Item::Line,
            Self::say("Open terminal here").into(),
        ]
    }

    fn list(&mut self, ui: &mut Ui) -> Option<Do> {
        let free = ui.interact(ui.clip_rect(), ui.scope_id().with("free"), Sense::CLICK);
        let mut what = menu::context(&free, &self.folder_menu());
        ui.spacing_mut().item_spacing = vec2(0.0, 6.0);
        for n in 0..self.entries.len() {
            if self.entries[n].starts_with('.') && !self.shows_hidden {
                continue;
            }
            let size = vec2(ui.available_width() - 32.0, 28.0);
            let (rect, row) = ui.allocate_exact_size(size, Sense::click());
            let is_chosen = self.chosen == Some(n);
            let visuals = ui.visuals();
            let fill = match (is_chosen, row.hovered()) {
                (true, _) => style::mark(visuals, 0.16),
                (_, true) => style::mark(visuals, 0.08),
                _ => egui::Color32::TRANSPARENT,
            };
            let painter = ui.painter();
            painter.rect_filled(rect, 6.0, fill);
            if is_chosen || row.has_focus() {
                let line = match row.has_focus() {
                    true => style::ring(visuals),
                    false => egui::Stroke::new(1.5, visuals.text_color()),
                };
                painter.rect_stroke(rect, 6.0, line, egui::StrokeKind::Inside);
            }
            let (font, color) = (egui::FontId::proportional(14.0), visuals.text_color());
            let at = rect.left_center() + vec2(12.0, 0.0);
            painter.text(at, egui::Align2::LEFT_CENTER, &self.entries[n], font, color);
            row.widget_info(|| {
                egui::WidgetInfo::selected(egui::Role::Row, true, is_chosen, &self.entries[n])
            });
            if row.clicked() || row.secondary_clicked() {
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
        what
    }
}

impl App for Files {
    fn ui(&mut self, ui: &mut Ui) {
        let main_menu = self.main_menu();
        let mut what = Header::new(self.open[self.at], &main_menu)
            .nav(self.nav())
            .actions([Self::new_folder(), self.trash()])
            .side(self.side)
            .show(ui);
        egui::Panel::bottom("said").exact_size(38.0).show(ui, |ui| {
            ui.centered_and_justified(|ui| ui.label(&self.said));
        });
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
        side: Side::default(),
        is_light: false,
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
