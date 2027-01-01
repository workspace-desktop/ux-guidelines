use super::{Dialog, Picture, link};
use crate::style;
use egui::{Context, FontId, Id, RichText, Vec2, vec2};

/// What an app is, which version, and who made it. The entry "About" in the main menu opens it.
#[must_use = "it is only there after `show`"]
pub struct About<'a> {
    name: &'a str,
    version: &'a str,
    picture: Option<Picture>,
    words: &'a str,
    license: &'a str,
    links: &'a [(&'a str, &'a str)],
}

impl<'a> About<'a> {
    pub fn new(name: &'a str, version: &'a str) -> Self {
        Self {
            name,
            version,
            picture: None,
            words: "",
            license: "",
            links: &[],
        }
    }

    pub fn picture(mut self, picture: Picture) -> Self {
        self.picture = Some(picture);
        self
    }

    /// What it is for, in one or two sentences.
    pub fn words(mut self, words: &'a str) -> Self {
        self.words = words;
        self
    }

    /// Such as "Apache 2.0".
    pub fn license(mut self, license: &'a str) -> Self {
        self.license = license;
        self
    }

    /// Names and addresses, such as for the source and for reporting a problem.
    pub fn links(mut self, links: &'a [(&'a str, &'a str)]) -> Self {
        self.links = links;
        self
    }

    pub fn show(self, ctx: &Context, is_open: &mut bool) {
        let title = format!("About {}", self.name);
        Dialog::<()>::new("kit-about", &title).show(ctx, is_open, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 16.0;
                if let Some(picture) = self.picture {
                    let (_, rect) = ui.allocate_space(Vec2::splat(72.0));
                    picture.paint(ui, rect, Id::unique("kit-about-picture"), None);
                }
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing = vec2(8.0, 4.0);
                    ui.label(RichText::new(self.name).font(FontId::proportional(20.0)));
                    // (people copy it into a report)
                    let version = RichText::new(format!("Version {}", self.version));
                    ui.add(egui::Label::new(version).selectable(true));
                    if !self.license.is_empty() {
                        let color = style::dim(ui.visuals());
                        ui.label(RichText::new(format!("License: {}", self.license)).color(color));
                    }
                });
            });
            if !self.words.is_empty() {
                ui.add_space(8.0);
                ui.label(self.words);
            }
            if !self.links.is_empty() {
                ui.add_space(8.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 18.0;
                    self.links
                        .iter()
                        .for_each(|(name, url)| link(ui, name, url));
                });
            }
        });
    }
}
