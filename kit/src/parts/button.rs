use super::{own_id, ring_around, room, short, text, work};
use crate::icon::{self, Icon};
use crate::menu::{self, Command, Item};
use crate::style::{self, Kind, Lift, off, raised};
use crate::tip::{Hint, Tip};
use egui::{Align2, Rect, Response, Role, Sense, StrokeKind, Ui, WidgetInfo, pos2, vec2};

const PADDING: f32 = 14.0;
const ICON: f32 = 18.0;
const GAP: f32 = 6.0;
const CARET: f32 = 14.0;

#[derive(Clone, Copy, PartialEq)]
enum Weight {
    Quiet,
    Solid(Kind),
}

/// Something that people press. It says what it does, such as "Delete 3 files". (Q3)
#[must_use = "it is only there after `show`"]
pub struct Button {
    name: String,
    icon: Option<Icon>,
    has_name: bool,
    weight: Weight,
    missing: Option<String>,
    about: String,
    is_busy: bool,
    room_for: Vec<String>,
    hint: Option<Hint>,
    most: Option<f32>,
    /// It opens something below it.
    has_caret: bool,
    half: Option<Half>,
}

/// Two buttons that look like one.
#[derive(Clone, Copy, PartialEq)]
enum Half {
    Left,
    Right,
}

impl Button {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            icon: None,
            has_name: true,
            weight: Weight::Solid(Kind::Plain),
            missing: None,
            about: String::new(),
            is_busy: false,
            room_for: Vec::new(),
            hint: None,
            most: None,
            has_caret: false,
            half: None,
        }
    }

    /// Only an icon. Its tooltip has the name. Few icons are known well enough for that, see H5.
    pub fn only_icon(icon: Icon, name: impl Into<String>) -> Self {
        Self {
            icon: Some(icon),
            has_name: false,
            ..Self::new(name)
        }
    }

    /// A button for something that is also in the main menu, with the same name, icon and keys.
    pub fn of<C>(command: &Command<C>, ui: &Ui) -> Self {
        Self {
            icon: command.icon,
            about: command.about(ui.ctx()),
            missing: (!command.can_run()).then(String::new),
            ..Self::new(&command.name)
        }
    }

    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// The one thing that most people want here. There is at most one of them in a view.
    pub fn important(mut self) -> Self {
        self.weight = Weight::Solid(Kind::Accent);
        self
    }

    /// It deletes something or can't be undone. Its name says what. (Q4)
    pub fn danger(mut self) -> Self {
        self.weight = Weight::Solid(Kind::Bad);
        self
    }

    /// It has no surface until the pointer is on it, for rows with many buttons.
    pub fn quiet(mut self) -> Self {
        self.weight = Weight::Quiet;
        self
    }

    /// A tooltip with more words than are on the button. (H6)
    pub fn about(mut self, about: impl Into<String>) -> Self {
        self.about = about.into();
        self
    }

    /// A tooltip with a picture, for something that is hard to explain. While the button can't be
    /// used, its tooltip says what is missing instead. With the button of a command, the hint also has
    /// its name and its keys.
    pub fn hint(mut self, hint: Hint) -> Self {
        self.hint = Some(hint);
        self
    }

    /// If the app doesn't have what it needs, the button is dimmed and its tooltip says what is
    /// missing, such as "Choose a file first". (H6) Call it once for each thing that it needs.
    pub fn needs(mut self, has: bool, missing: &str) -> Self {
        if !has {
            // (the first thing that is missing)
            self.missing.get_or_insert(missing.into());
        }
        self
    }

    /// It is doing its work now, and can't be pressed again. (Q6)
    pub fn busy(mut self, is_busy: bool) -> Self {
        self.is_busy = is_busy;
        self
    }

    /// The button also has one of these names at other times. It is as wide as the longest. (N2)
    pub fn room_for(mut self, names: &[&str]) -> Self {
        self.room_for = names.iter().map(|name| name.to_string()).collect();
        self
    }

    /// A button that opens a menu. A mark says so. Returns what was chosen.
    pub fn menu<C: Clone>(mut self, ui: &mut Ui, items: &[Item<C>]) -> Option<C> {
        self.has_caret = true;
        let can_run = self.can_run();
        let item = self.add(ui);
        if !can_run {
            return None;
        }
        menu::button(&item, false, items)
    }

    /// A button for what most people want, which is `usual`, and beside it one with a menu for other
    /// ways to do the same, such as "Save" and "Save as". Returns what was chosen.
    pub fn split<C: Clone>(mut self, ui: &mut Ui, usual: C, items: &[Item<C>]) -> Option<C> {
        let can_run = self.can_run();
        let mut other = Self {
            icon: Some(icon::DOWN),
            has_name: false,
            weight: self.weight,
            missing: self.missing.clone(),
            half: Some(Half::Right),
            ..Self::new(format!("More ways to {}", self.name.to_lowercase()))
        };
        // (only one of them says that it is at work)
        if self.is_busy {
            other.missing = Some(String::new());
        }
        self.half = Some(Half::Left);
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.horizontal(|ui| {
                let is_pressed = self.add(ui).clicked() && can_run;
                let other = other.add(ui);
                let chosen = can_run
                    .then(|| menu::button(&other, false, items))
                    .flatten();
                chosen.or(is_pressed.then_some(usual))
            })
            .inner
        })
        .inner
    }

    /// Returns whether it was pressed.
    pub fn show(self, ui: &mut Ui) -> bool {
        let can_run = self.can_run();
        self.add(ui).clicked() && can_run
    }

    pub(super) fn can_run(&self) -> bool {
        self.missing.is_none() && !self.is_busy
    }

    /// Whether what it does can't be undone.
    pub(super) fn is_danger(&self) -> bool {
        self.weight == Weight::Solid(Kind::Bad)
    }

    /// How wide it is going to be.
    pub(super) fn width(&self, ui: &Ui) -> f32 {
        let names = self.room_for.iter().chain([&self.name]);
        let widest = names.map(|name| text(ui, name).size().x);
        let widest = widest.fold(0.0, f32::max);
        match self.has_name {
            true => (self.around() + widest)
                .ceil()
                .min(self.most.unwrap_or_else(|| room(ui))),
            false if self.half.is_some() => 30.0,
            false => ui.spacing().interact_size.y,
        }
    }

    /// It is still the same button if it has another of its names, or another number in it. Then it
    /// keeps the keyboard.
    fn lasting_name(&self) -> String {
        let name = self.room_for.first().unwrap_or(&self.name);
        name.chars().filter(|sign| !sign.is_numeric()).collect()
    }

    /// Not wider than that, whatever room there is.
    pub(super) fn at_most(mut self, width: f32) -> Self {
        self.most = Some(width);
        self
    }

    /// How much of its width isn't for the name.
    fn around(&self) -> f32 {
        let icon = match self.icon.is_some() {
            true => ICON + GAP - 2.0,
            false => 0.0,
        };
        2.0 * PADDING + icon + if self.has_caret { CARET + GAP } else { 0.0 }
    }

    pub(super) fn add(self, ui: &mut Ui) -> Response {
        let size = vec2(self.width(ui), ui.spacing().interact_size.y);
        let name = match self.has_name {
            true => short(ui, &self.name, size.x - self.around() + 0.5),
            false => text(ui, ""),
        };
        let (icon, is_short) = (if self.icon.is_some() { ICON } else { 0.0 }, name.elided);
        let id = own_id(ui, &self.lasting_name());
        let (_, rect) = ui.allocate_space(size);
        let item = ui.interact(rect, id, Sense::click());
        let can_run = self.can_run();
        item.widget_info(|| WidgetInfo::labeled(Role::Button, can_run, &self.name));
        if ui.is_rect_visible(rect) {
            self.paint(ui, rect, &item, name, icon);
        }
        if let Some(hint) = self.hint.as_ref().filter(|_| self.missing.is_none()) {
            return item.hint(&hint.clone().titled(self.about));
        }
        let mut about = match (self.has_name, self.about.is_empty()) {
            (_, false) => self.about,
            (has_name, _) if !has_name || is_short => self.name,
            _ => String::new(),
        };
        if let Some(missing) = self.missing.filter(|missing| !missing.is_empty()) {
            about = format!("{about}\n{missing}").trim_start().into();
        }
        item.tip(about)
    }

    fn paint(
        &self,
        ui: &Ui,
        rect: Rect,
        item: &Response,
        name: std::sync::Arc<egui::Galley>,
        icon: f32,
    ) {
        let (painter, visuals) = (ui.painter(), ui.visuals());
        let mut round = style::round(ui.ctx(), 9.0);
        match self.half {
            Some(Half::Left) => (round.ne, round.se) = (0, 0),
            Some(Half::Right) => (round.nw, round.sw) = (0, 0),
            None => {}
        }
        let lift = Lift::of(item);
        let color = match self.weight {
            _ if self.missing.is_some() => {
                if self.weight != Weight::Quiet {
                    super::flat(painter, visuals, rect, round);
                }
                off(visuals)
            }
            Weight::Solid(kind) => {
                let lift = if self.is_busy { Lift::Rest } else { lift };
                style::block(painter, visuals, rect, round, kind, lift)
            }
            Weight::Quiet => {
                let part = match lift {
                    Lift::Rest => 0.0,
                    Lift::Over => 0.13,
                    Lift::Down => 0.22,
                };
                if part > 0.0 && !self.is_busy {
                    painter.add(raised(painter, visuals, rect, round, part));
                    painter.rect_stroke(rect, round, style::rim(visuals), StrokeKind::Inside);
                }
                visuals.text_color()
            }
        };
        ring_around(ui, item, rect, round);
        let is_down = lift == Lift::Down && self.missing.is_none() && !self.is_busy;
        let rect = rect.translate(vec2(0.0, if is_down { 1.0 } else { 0.0 }));
        let gap = if self.has_name && icon > 0.0 {
            GAP
        } else {
            0.0
        };
        let caret = if self.has_caret { CARET + GAP } else { 0.0 };
        let all = icon + gap + name.size().x + caret;
        let mut x = rect.center().x - all / 2.0;
        if let Some(of_command) = self.icon {
            let slot = Rect::from_min_size(pos2(x, rect.top()), vec2(ICON, rect.height()));
            let size = if self.half == Some(Half::Right) {
                CARET
            } else {
                ICON
            };
            match self.is_busy {
                true => work::turn(ui, slot.center(), 7.0, color),
                false => of_command.paint(painter, slot, size, color),
            }
            x += icon + gap;
        } else if self.is_busy {
            // (without an icon, there is only room for it in place of the name)
            work::turn(ui, rect.center(), 7.0, color);
            return;
        }
        let at = Align2::LEFT_CENTER.anchor_size(pos2(x, rect.center().y), name.size());
        painter.galley(at.min, name, color);
        if self.has_caret {
            let slot = Rect::from_center_size(
                pos2(at.right() + GAP + CARET / 2.0, rect.center().y),
                vec2(CARET, CARET),
            );
            icon::DOWN.paint(painter, slot, CARET, color);
        }
    }
}
