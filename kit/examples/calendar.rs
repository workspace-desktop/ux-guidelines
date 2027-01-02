//! Three ways to get to another month or year. Only for trying.

use workspace_kit::parts::{Calendar, Day, Title, card, heading};
use workspace_kit::{App, eframe, egui, header::Header, menu::Item};

struct Three([Option<Day>; 3]);

impl App for Three {
    fn ui(&mut self, ui: &mut egui::Ui) {
        Header::new("Calendar", &[] as &[Item<()>]).show(ui);
        let all = [
            ("A", Title::Lists),
            ("B", Title::Arrows),
            ("C", Title::Months),
        ];
        egui::Frame::new().inner_margin(16).show(ui, |ui| {
            ui.spacing_mut().item_spacing.x = 16.0;
            ui.columns(3, |sides| {
                for (n, (name, title)) in all.into_iter().enumerate() {
                    card(&mut sides[n], |ui| {
                        heading(ui, name);
                        Calendar::new(name, &mut self.0[n]).title(title).show(ui);
                    });
                }
            });
        });
    }
}

fn main() -> eframe::Result {
    let day = Day::today().plus_days(11);
    workspace_kit::run(
        "workspace-kit-calendar",
        "Calendar",
        egui::vec2(1160.0, 530.0),
        move |_| Three([Some(day); 3]),
    )
}
