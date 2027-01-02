use super::picture::Picture;
use super::{focus_ring, known_part, own_id, room, short};
use crate::icon;
use crate::look::look;
use crate::style::{self, Kind, accent, dim, veil};
use crate::tip::Tip;
use egui::{
    Color32, CornerRadius, Id, Rect, Response, Role, Sense, Ui, Vec2, WidgetInfo, pos2, vec2,
};
use std::borrow::Cow;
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

/// A column of a table: which one, and where it is in a row.
pub(super) struct Cell {
    pub n: usize,
    pub from: f32,
    pub to: f32,
    pub at_end: bool,
}

impl Cell {
    pub const PADDING: f32 = 10.0;
}

/// Something that people have, such as a file: a picture with a name. While something happens to it,
/// its picture shows that, and words say it. They are where its details are otherwise, so nothing
/// moves. (Q9, N2)
#[must_use = "it is only there after `tile` or `row`, or in a `List`"]
pub struct Thing<'a> {
    picture: Picture,
    pub(super) name: Cow<'a, str>,
    details: Cow<'a, str>,
    cells: Vec<Cow<'a, str>>,
    doing: Option<&'a Doing>,
    is_chosen: bool,
    is_renamed: bool,
    /// The keyboard is on it, although the list has the focus.
    is_pointed: bool,
    pub(super) level: usize,
    pub(super) fold: Option<bool>,
}

const BAR: f32 = 4.0;
const HIGH: f32 = 30.0;
/// How far what is in something begins after it, in a tree. That is also the room for the arrow.
const LEVEL: f32 = 22.0;

impl<'a> Thing<'a> {
    pub(super) const TILE: Vec2 = vec2(136.0, 132.0);

    pub fn new(picture: Picture, name: impl Into<Cow<'a, str>>) -> Self {
        Self {
            picture,
            name: name.into(),
            details: "".into(),
            cells: Vec::new(),
            doing: None,
            is_chosen: false,
            is_renamed: false,
            is_pointed: false,
            level: 0,
            fold: None,
        }
    }

    /// A few words that say more about it, such as "2.4 MB".
    pub fn details(mut self, details: impl Into<Cow<'a, str>>) -> Self {
        self.details = details.into();
        self
    }

    /// What is in the columns of a [`super::List`] after the one with the name.
    pub fn cells<S: Into<Cow<'a, str>>>(mut self, cells: impl IntoIterator<Item = S>) -> Self {
        self.cells = cells.into_iter().map(Into::into).collect();
        self
    }

    /// What happens to it now.
    pub fn doing(mut self, doing: Option<&'a Doing>) -> Self {
        self.doing = doing;
        self
    }

    /// A [`super::List`] does this by itself.
    pub fn chosen(mut self, is_chosen: bool) -> Self {
        self.is_chosen = is_chosen;
        self
    }

    /// A field is in the place of its name.
    pub(super) fn renamed(mut self, is_renamed: bool) -> Self {
        self.is_renamed = is_renamed;
        self
    }

    pub(super) fn pointed(mut self, is_pointed: bool) -> Self {
        self.is_pointed = is_pointed;
        self
    }

    /// How deep it is in a tree.
    pub fn level(mut self, level: usize) -> Self {
        self.level = level;
        self
    }

    /// Other things are in it, and they can be seen if it is open.
    pub fn folds(mut self, is_open: bool) -> Self {
        self.fold = Some(is_open);
        self
    }

    fn add(&self, ui: &mut Ui, size: Vec2) -> (Rect, Response, Id) {
        let id = own_id(ui, &self.name);
        let (_, rect) = ui.allocate_space(size);
        let item = ui.interact(rect, id, Sense::click());
        item.widget_info(|| self.info(Role::ListItem));
        super::tell_chosen(&item, self.is_chosen);
        (rect, item, id)
    }

    /// For screen readers: all that can be seen.
    fn info(&self, role: Role) -> WidgetInfo {
        let mut label = self.name.to_string();
        let doing = self.doing.map(Doing::text);
        let more = doing.as_deref().unwrap_or(&self.details);
        let more = std::iter::once(more).chain(self.cells.iter().map(|cell| cell.as_ref()));
        for more in more.filter(|more| !more.is_empty()) {
            label = format!("{label}, {more}");
        }
        WidgetInfo::selected(role, true, self.is_chosen, label)
    }

    /// The same in a list with `count` things.
    pub(super) fn tell(&self, item: &Response, role: Role, n: usize, count: usize) {
        item.widget_info(|| self.info(role));
        super::tell_chosen(item, self.is_chosen);
        item.ctx.accesskit_node_builder(item.id, |node| {
            node.set_position_in_set(n + 1);
            node.set_size_of_set(count);
            if let Some(is_open) = self.fold {
                node.set_expanded(is_open);
            }
            if role == Role::TreeItem {
                node.set_level(self.level + 1);
            }
        });
    }

    fn back(&self, ui: &Ui, item: &Response, rect: Rect, round: CornerRadius) {
        let (painter, visuals) = (ui.painter(), ui.visuals());
        if self.is_chosen {
            style::chosen(painter, visuals, rect, round);
        } else if item.hovered() {
            painter.add(style::raised(painter, visuals, rect, round, 0.08));
        }
    }

    pub(super) fn round(&self, ui: &Ui, is_tile: bool) -> CornerRadius {
        style::round(ui.ctx(), if is_tile { 10.0 } else { 7.0 })
    }

    /// What happens to it, or else its details. With little room, how far it is matters most, and the
    /// picture says what it is. Also returns whether something is left out.
    fn more(&self, ui: &Ui, room: f32) -> (Arc<egui::Galley>, bool) {
        let words = match self.doing {
            Some(doing) => short(ui, &doing.text(), room),
            None => short(ui, &self.details, room),
        };
        let is_short = words.elided;
        match self
            .doing
            .and_then(|doing| doing.part.filter(|_| doing.runs()))
        {
            Some(part) if is_short => (short(ui, &format!("{:.0}%", part * 100.0), room), true),
            _ => (words, is_short),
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
        let (rect, item, id) = self.add(ui, Self::TILE);
        if ui.is_rect_visible(rect) {
            self.paint_tile(ui, rect, &item, id);
            focus_ring(ui, &item, rect, self.round(ui, true));
        }
        item
    }

    /// Returns where a field for a new name goes.
    pub(super) fn paint_tile(&self, ui: &Ui, rect: Rect, item: &Response, id: Id) -> Rect {
        self.back(ui, item, rect, self.round(ui, true));
        let (painter, visuals) = (ui.painter(), ui.visuals());
        let wide = Self::TILE.x;
        let slot = Rect::from_min_size(rect.min + vec2(16.0, 10.0), vec2(wide - 32.0, 64.0));
        self.picture.paint(ui, slot, id, self.doing);
        // (always the same place, also without a bar)
        let bar = Rect::from_min_size(
            pos2(rect.left() + 16.0, slot.bottom() + 6.0),
            vec2(wide - 32.0, BAR),
        );
        if let Some(doing) = self.doing.filter(|doing| doing.runs()) {
            fill(ui, bar, doing);
        }
        let top = bar.bottom() + 3.0;
        let field = Rect::from_min_max(pos2(rect.left() + 4.0, top), rect.max - vec2(4.0, 10.0));
        if self.is_renamed {
            return field;
        }
        let room = wide - 12.0;
        let name = short(ui, &self.name, room);
        let (more, is_short) = self.more(ui, room);
        let is_short = name.elided || is_short;
        for (words, color, y) in [
            (name, visuals.text_color(), top + 2.0),
            (more, self.color(ui), top + 20.0),
        ] {
            let at = pos2(rect.center().x - words.size().x / 2.0, y);
            painter.galley(at, words, color);
        }
        self.tell_all(item, is_short);
        field
    }

    /// In a list of a few things: one line, as wide as there is room. For more of them, or for a
    /// table or a tree, use a [`super::List`].
    pub fn row(self, ui: &mut Ui) -> Response {
        let (rect, item, id) = self.add(ui, vec2(room(ui), HIGH));
        if ui.is_rect_visible(rect) {
            self.paint_row(ui, rect, &item, id, &[], false);
            focus_ring(ui, &item, rect, self.round(ui, false));
        }
        item
    }

    /// Returns where a field for a new name goes, and where the arrow is that opens it.
    pub(super) fn paint_row(
        &self,
        ui: &Ui,
        rect: Rect,
        item: &Response,
        id: Id,
        cells: &[Cell],
        is_tree: bool,
    ) -> (Rect, Option<Rect>) {
        self.back(ui, item, rect, self.round(ui, false));
        let (painter, visuals) = (ui.painter(), ui.visuals());
        let mut left = rect.left() + 8.0 + self.level as f32 * LEVEL;
        let mut fold = None;
        if is_tree {
            let hit = Rect::from_min_size(pos2(left - 6.0, rect.top()), vec2(LEVEL + 6.0, HIGH));
            if let Some(is_open) = self.fold {
                let icon = if is_open { icon::DOWN } else { icon::MORE };
                icon.paint(painter, hit, 14.0, visuals.text_color());
                fold = Some(hit);
            }
            left += LEVEL;
        }
        let slot = Rect::from_min_size(pos2(left, rect.top() + 4.0), vec2(28.0, HIGH - 8.0));
        self.picture.paint(ui, slot, id, self.doing);
        let start = slot.right() + 8.0;
        // (the column with the names, or the whole row)
        let end = cells
            .first()
            .map_or(rect.right(), |cell| rect.left() + cell.to)
            - 10.0;
        let room = (end - start).max(0.0);
        let (more, mut is_short) = self.more(ui, room * 0.6);
        let name = short(ui, &self.name, room - more.size().x - 12.0);
        is_short |= name.elided;
        let y = |words: &egui::Galley| rect.center().y - words.size().y / 2.0;
        if !self.is_renamed {
            let (name_at, more_at) = (y(&name), y(&more));
            painter.galley(pos2(start, name_at), name, visuals.text_color());
            painter.galley(pos2(end - more.size().x, more_at), more, self.color(ui));
        }
        for cell in cells.iter().skip(1) {
            let Some(words) = self.cells.get(cell.n - 1) else {
                continue;
            };
            let words = short(ui, words, cell.to - cell.from - 2.0 * Cell::PADDING);
            is_short |= words.elided;
            let x = match cell.at_end {
                true => cell.to - Cell::PADDING - words.size().x,
                false => cell.from + Cell::PADDING,
            };
            painter.galley(pos2(rect.left() + x, y(&words)), words, dim(visuals));
        }
        if let Some(doing) = self.doing.filter(|doing| doing.runs()) {
            let bar = Rect::from_min_max(
                pos2(start, rect.bottom() - 3.0),
                pos2(end, rect.bottom() - 0.5),
            );
            fill(ui, bar, doing);
        }
        self.tell_all(item, is_short);
        let field = Rect::from_min_max(
            pos2(start - 11.0, rect.top() + 1.0),
            pos2(end.max(start + 100.0), rect.bottom() - 1.0),
        );
        (field, fold)
    }

    /// The tooltip has what didn't fit.
    fn tell_all(&self, item: &Response, is_short: bool) {
        if !is_short || !item.hovered() && !item.has_focus() && !self.is_pointed {
            return;
        }
        let doing = self.doing.map(Doing::text);
        let more = std::iter::once(doing.as_deref().unwrap_or(&self.details));
        let more = more.chain(self.cells.iter().map(|cell| cell.as_ref()));
        let all = std::iter::once(self.name.as_ref()).chain(more.filter(|it| !it.is_empty()));
        let all: Vec<_> = all.collect();
        let (item, all) = (item.clone(), all.join("\n"));
        match self.is_pointed {
            true => crate::tip::tip_now(item, all),
            false => item.tip(all),
        };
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
