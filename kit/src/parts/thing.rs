use super::picture::Picture;
use super::{focus_ring, known_part, own_id, room, short};
use crate::look::look;
use crate::style::{self, Kind, accent, dim, veil};
use crate::tip::Tip;
use egui::{
    Color32, CornerRadius, Id, Rect, Response, Role, Sense, Ui, Vec2, WidgetInfo, pos2, vec2,
};
use std::f32::consts::{PI, TAU};
use std::sync::Arc;

/// What happens to a thing. Its picture shows it. (Q9)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum How {
    /// It is being written, such as a copy or a download: it builds up piece by piece.
    Arrives,
    /// It is being deleted: it gets crumpled like paper.
    Leaves,
    /// It is being compressed: it gets squeezed.
    Packs,
    /// It is being taken out of an archive: the same the other way round.
    Unpacks,
    /// Its turn comes later.
    Waits,
    Failed,
}

/// Something that happens to a thing, and how far it is.
#[derive(Clone, Debug, PartialEq)]
pub struct Doing {
    pub(super) how: How,
    words: String,
    pub(super) part: Option<f32>,
}

impl Doing {
    /// `words` is such as "Compressing" or "No room left", and `part` goes from 0 to 1. Nothing
    /// means that nobody knows how far it is.
    pub fn new(how: How, words: impl Into<String>, part: impl Into<Option<f32>>) -> Self {
        Self {
            how,
            words: words.into(),
            part: known_part(part.into()),
        }
    }

    /// Such as "Compressing, 40%".
    fn text(&self) -> String {
        match self.part {
            Some(part) if self.runs() => format!("{}, {:.0}%", self.words, part * 100.0),
            _ => self.words.clone(),
        }
    }

    pub(super) fn runs(&self) -> bool {
        !matches!(self.how, How::Waits | How::Failed)
    }

    pub(super) fn color(&self, ui: &Ui) -> Color32 {
        let kind = match self.how {
            How::Failed => Kind::Bad,
            _ => Kind::Accent,
        };
        style::color(ui.visuals(), kind)
    }
}

/// Something that people have, such as a file: a picture with a name. While something happens to it,
/// its picture shows that, and words say it. They are where its details are otherwise, so nothing
/// moves. (Q9, N2)
#[must_use = "it is only there after `tile` or `row`"]
pub struct Thing<'a> {
    picture: Picture,
    name: &'a str,
    details: &'a str,
    doing: Option<&'a Doing>,
    is_chosen: bool,
    level: usize,
}

const BAR: f32 = 4.0;

impl<'a> Thing<'a> {
    pub fn new(picture: Picture, name: &'a str) -> Self {
        Self {
            picture,
            name,
            details: "",
            doing: None,
            is_chosen: false,
            level: 0,
        }
    }

    /// A few words that say more about it, such as "2.4 MB".
    pub fn details(mut self, details: &'a str) -> Self {
        self.details = details;
        self
    }

    /// What happens to it now.
    pub fn doing(mut self, doing: Option<&'a Doing>) -> Self {
        self.doing = doing;
        self
    }

    pub fn chosen(mut self, is_chosen: bool) -> Self {
        self.is_chosen = is_chosen;
        self
    }

    /// How deep it is in a tree.
    pub fn level(mut self, level: usize) -> Self {
        self.level = level;
        self
    }

    fn add(&self, ui: &mut Ui, size: Vec2) -> (Rect, Response, Id) {
        let id = own_id(ui, self.name);
        let (_, rect) = ui.allocate_space(size);
        let item = ui.interact(rect, id, Sense::click());
        let more = self.doing.map(Doing::text);
        let more = more.unwrap_or_else(|| self.details.into());
        let label = match more.is_empty() {
            true => self.name.into(),
            false => format!("{}, {more}", self.name),
        };
        item.widget_info(|| WidgetInfo::selected(Role::ListItem, true, self.is_chosen, &label));
        (rect, item, id)
    }

    fn back(&self, ui: &Ui, item: &Response, rect: Rect, round: CornerRadius) {
        let (painter, visuals) = (ui.painter(), ui.visuals());
        if self.is_chosen {
            style::chosen(painter, visuals, rect, round);
        } else if item.hovered() {
            painter.add(style::raised(painter, visuals, rect, round, 0.08));
        }
    }

    /// What happens to it, or else its details. With little room, how far it is matters most, and the
    /// picture says what it is.
    fn more(&self, ui: &Ui, room: f32) -> Arc<egui::Galley> {
        let Some(doing) = self.doing else {
            return short(ui, self.details, room);
        };
        let more = short(ui, &doing.text(), room);
        match doing.part {
            Some(part) if more.elided && doing.runs() => {
                short(ui, &format!("{:.0}%", part * 100.0), room)
            }
            _ => more,
        }
    }

    fn color(&self, ui: &Ui) -> Color32 {
        match self.doing {
            // (red would be too weak for text, and the icon is red)
            Some(_) => ui.visuals().text_color(),
            None => dim(ui.visuals()),
        }
    }

    /// In a grid: the picture with the words below.
    pub fn tile(self, ui: &mut Ui) -> Response {
        const SIZE: Vec2 = vec2(136.0, 132.0);
        let (rect, item, id) = self.add(ui, SIZE);
        if !ui.is_rect_visible(rect) {
            return item;
        }
        let round = style::round(ui.ctx(), 10.0);
        self.back(ui, &item, rect, round);
        let (painter, visuals) = (ui.painter(), ui.visuals());
        let slot = Rect::from_min_size(rect.min + vec2(16.0, 10.0), vec2(SIZE.x - 32.0, 64.0));
        self.picture.paint(ui, slot, id, self.doing);
        // (always the same place, also without a bar)
        let bar = Rect::from_min_size(
            pos2(rect.left() + 16.0, slot.bottom() + 6.0),
            vec2(SIZE.x - 32.0, BAR),
        );
        if let Some(doing) = self.doing.filter(|doing| doing.runs()) {
            fill(ui, bar, doing);
        }
        let room = SIZE.x - 12.0;
        let mut is_short = false;
        for (words, color, y) in [
            (
                short(ui, self.name, room),
                visuals.text_color(),
                bar.bottom() + 5.0,
            ),
            (self.more(ui, room), self.color(ui), bar.bottom() + 23.0),
        ] {
            is_short |= words.elided;
            let at = pos2(rect.center().x - words.size().x / 2.0, y);
            painter.galley(at, words, color);
        }
        focus_ring(ui, &item, rect, round);
        self.tell_all(item, is_short)
    }

    /// In a list, a table or a tree: one line, as wide as there is room.
    pub fn row(self, ui: &mut Ui) -> Response {
        const HIGH: f32 = 30.0;
        let (rect, item, id) = self.add(ui, vec2(room(ui), HIGH));
        if !ui.is_rect_visible(rect) {
            return item;
        }
        let round = style::round(ui.ctx(), 7.0);
        self.back(ui, &item, rect, round);
        let (painter, visuals) = (ui.painter(), ui.visuals());
        let left = rect.left() + 8.0 + self.level as f32 * 20.0;
        let slot = Rect::from_min_size(pos2(left, rect.top() + 4.0), vec2(28.0, HIGH - 8.0));
        self.picture.paint(ui, slot, id, self.doing);
        let start = slot.right() + 8.0;
        let room = rect.right() - 10.0 - start;
        let more = self.more(ui, room * 0.6);
        let name = short(ui, self.name, room - more.size().x - 12.0);
        let is_short = name.elided || more.elided;
        let y = |high: f32| rect.center().y - high / 2.0;
        let at = pos2(rect.right() - 10.0 - more.size().x, y(more.size().y));
        painter.galley(pos2(start, y(name.size().y)), name, visuals.text_color());
        painter.galley(at, more, self.color(ui));
        if let Some(doing) = self.doing.filter(|doing| doing.runs()) {
            let bar = Rect::from_min_max(
                pos2(start, rect.bottom() - 3.0),
                pos2(rect.right() - 10.0, rect.bottom() - 0.5),
            );
            fill(ui, bar, doing);
        }
        focus_ring(ui, &item, rect, round);
        self.tell_all(item, is_short)
    }

    /// The tooltip has what didn't fit.
    fn tell_all(&self, item: Response, is_short: bool) -> Response {
        if !is_short || !item.hovered() && !item.has_focus() {
            return item;
        }
        let more = self.doing.map(Doing::text);
        let more = more.unwrap_or_else(|| self.details.into());
        item.tip(format!("{}\n{more}", self.name).trim_end())
    }
}

/// A thin bar that says how far it is. People see it from far away.
fn fill(ui: &Ui, bar: Rect, doing: &Doing) {
    let (painter, visuals) = (ui.painter(), ui.visuals());
    let round = style::round(ui.ctx(), bar.height() / 2.0);
    painter.rect_filled(bar, round, veil(visuals, 0.18));
    let full = match doing.part {
        Some(part) => bar.with_max_x(bar.left() + part * bar.width()),
        None if look(ui.ctx()).is_calm => return,
        None => {
            let wave = (1.0 - (ui.input(|i| i.time) as f32 * 2.2 % TAU - PI).abs() / PI) * 0.7;
            let left = bar.left() + wave * bar.width();
            Rect::from_min_size(pos2(left, bar.top()), vec2(bar.width() * 0.3, bar.height()))
        }
    };
    painter.rect_filled(full, round, accent(visuals));
}
