use super::{focus_ring, own_id, room, short};
use crate::icon::{self, Icon};
use crate::look::look;
use crate::style::{self, Kind, accent, dim, veil};
use egui::epaint::{TextShape, Vertex};
use egui::{
    Color32, CornerRadius, Id, Mesh, Painter, Pos2, Rect, Response, Role, Sense, Shape, TextureId,
    Ui, Vec2, WidgetInfo, pos2, vec2,
};
use std::f32::consts::{PI, TAU};
use std::sync::Arc;
use std::time::Duration;

/// How often something that moves is drawn again. More would only use power.
const FRAME: Duration = Duration::from_millis(33);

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
    how: How,
    words: String,
    part: Option<f32>,
}

impl Doing {
    /// `words` is such as "Compressing" or "No room left", and `part` goes from 0 to 1. Nothing
    /// means that nobody knows how far it is.
    pub fn new(how: How, words: impl Into<String>, part: impl Into<Option<f32>>) -> Self {
        let part = part.into().map(|part| part.clamp(0.0, 1.0));
        Self {
            how,
            words: words.into(),
            part,
        }
    }

    /// Such as "Compressing, 40%".
    fn text(&self) -> String {
        match self.part {
            Some(part) if self.runs() => format!("{}, {:.0}%", self.words, part * 100.0),
            _ => self.words.clone(),
        }
    }

    fn runs(&self) -> bool {
        !matches!(self.how, How::Waits | How::Failed)
    }

    fn color(&self, ui: &Ui) -> Color32 {
        let kind = match self.how {
            How::Failed => Kind::Bad,
            _ => Kind::Accent,
        };
        style::color(ui.visuals(), kind)
    }
}

/// What a thing looks like.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Picture {
    Icon(Icon, Color32),
    /// A picture such as a thumbnail, and how wide it is for its height.
    Image(TextureId, f32),
}

impl Picture {
    /// Paint it in the middle of `rect`, with what happens to it. An app that draws its own files
    /// can use this in every layout. `id` tells them apart: no two of them get crumpled the same way.
    pub fn paint(self, ui: &Ui, rect: Rect, id: Id, doing: Option<&Doing>) {
        let sheet = Sheet::new(ui, self, rect, id.value());
        let Some(doing) = doing else {
            return sheet.paint(ui.painter(), |_, _| Color32::WHITE, |at| at);
        };
        let is_calm = look(ui.ctx()).is_calm;
        let time = match is_calm || !doing.runs() {
            true => 0.0,
            false => {
                ui.ctx().request_repaint_after(FRAME);
                ui.input(|i| i.time) as f32
            }
        };
        let color = doing.color(ui);
        match doing.how {
            How::Arrives => sheet.build(ui.painter(), doing.part, time, color),
            How::Leaves => {
                // (without a number it breathes, so that people see that it goes on)
                let part = doing.part.unwrap_or(0.5 + 0.12 * (time * 3.0).sin());
                sheet.crumple(ui.painter(), part);
            }
            How::Packs | How::Unpacks => {
                let part = doing.part.unwrap_or(0.5);
                let part = match doing.how {
                    How::Packs => part,
                    _ => 1.0 - part,
                };
                // (the press pushes again and again)
                let push = if is_calm { 0.0 } else { (time * 5.0).sin() };
                sheet.squeeze(ui.painter(), part, push, color);
            }
            How::Waits | How::Failed => {
                sheet.paint(ui.painter(), |_, _| faint(0.45), |at| at);
                let size = (rect.height() * 0.42).clamp(12.0, 24.0);
                let at = Rect::from_center_size(
                    sheet.rect.right_bottom() - Vec2::splat(size * 0.3),
                    Vec2::splat(size),
                );
                let back = ui.visuals().window_fill;
                ui.painter().circle_filled(at.center(), size * 0.6, back);
                let (icon, color) = match doing.how {
                    How::Failed => (icon::BAD, color),
                    _ => (icon::WAIT, ui.visuals().text_color()),
                };
                icon.paint(ui.painter(), at, size, color);
            }
        }
    }
}

fn faint(part: f32) -> Color32 {
    Color32::WHITE.gamma_multiply(part)
}

/// Always the same number from 0 to 1 for the same place.
fn chance(seed: u64, x: usize, y: usize) -> f32 {
    let mut n = seed ^ ((x as u64) << 32 | y as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    n = (n ^ (n >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    n = (n ^ (n >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    ((n ^ (n >> 31)) >> 40) as f32 / (1u64 << 24) as f32
}

/// A picture that is cut into small squares, so that it can bend and come in pieces.
struct Sheet {
    rect: Rect,
    uv: Rect,
    color: Color32,
    count: usize,
    seed: u64,
    from: From,
}

enum From {
    /// A character of the icon font: the text that it is, and where that goes.
    Font(Arc<egui::Galley>, Pos2),
    Image(TextureId),
}

impl Sheet {
    fn new(ui: &Ui, picture: Picture, slot: Rect, seed: u64) -> Self {
        let side = slot.width().min(slot.height());
        let count = (side / 5.0).clamp(5.0, 14.0) as usize;
        match picture {
            Picture::Image(image, wide) => {
                let size = match wide > slot.width() / slot.height() {
                    true => vec2(slot.width(), slot.width() / wide),
                    false => vec2(slot.height() * wide, slot.height()),
                };
                Self {
                    rect: Rect::from_center_size(slot.center(), size),
                    uv: Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)),
                    color: Color32::WHITE,
                    count,
                    seed,
                    from: From::Image(image),
                }
            }
            Picture::Icon(icon, color) => {
                let galley = icon.galley(ui.painter(), side);
                let at = slot.center() - galley.size() / 2.0;
                let mut glyph = (Rect::NOTHING, Rect::NOTHING);
                if let Some(row) = galley.rows.first() {
                    for vertex in &row.row.visuals.mesh.vertices {
                        glyph.0.extend_with(vertex.pos + row.pos.to_vec2());
                        glyph.1.extend_with(vertex.uv);
                    }
                }
                Self {
                    rect: glyph.0.translate(at.to_vec2()),
                    uv: glyph.1,
                    color,
                    count,
                    seed,
                    from: From::Font(galley, at),
                }
            }
        }
    }

    fn corner(&self, x: usize, y: usize) -> Vec2 {
        vec2(x as f32, y as f32) / self.count as f32
    }

    /// `tint` is the color of each square, which the colors of the picture are multiplied by, and
    /// `bend` says where each point of the picture goes.
    fn paint(
        &self,
        painter: &Painter,
        tint: impl Fn(usize, usize) -> Color32,
        bend: impl Fn(Pos2) -> Pos2,
    ) {
        if !self.rect.is_positive() {
            return;
        }
        let mut mesh = Mesh::default();
        for y in 0..self.count {
            for x in 0..self.count {
                let tint = tint(x, y);
                if tint.a() == 0 {
                    continue;
                }
                let start = mesh.vertices.len() as u32;
                let color = self.color * tint;
                for (right, down) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    let part = self.corner(x + right, y + down);
                    mesh.vertices.push(Vertex {
                        pos: bend(self.rect.lerp_inside(part)),
                        uv: self.uv.lerp_inside(part),
                        color,
                    });
                }
                mesh.add_triangle(start, start + 1, start + 2);
                mesh.add_triangle(start + 2, start + 1, start + 3);
            }
        }
        match &self.from {
            From::Image(image) => {
                mesh.texture_id = *image;
                painter.add(Shape::mesh(mesh));
            }
            // (egui knows where the character is in its picture of the font only when it paints)
            From::Font(galley, at) => {
                let mut galley = galley.as_ref().clone();
                let Some(row) = galley.rows.first_mut() else {
                    return;
                };
                let by = at.to_vec2() + row.pos.to_vec2();
                for vertex in &mut mesh.vertices {
                    vertex.pos -= by;
                }
                let visuals = &mut Arc::make_mut(&mut row.row).visuals;
                visuals.mesh_bounds = mesh.calc_bounds();
                visuals.glyph_vertex_range = 0..mesh.vertices.len();
                visuals.mesh = mesh;
                painter.add(TextShape::new(*at, galley.into(), self.color));
            }
        }
    }

    /// The squares come from the bottom to the top, a little mixed up. What isn't there yet is faint.
    fn build(&self, painter: &Painter, part: Option<f32>, time: f32, new: Color32) {
        let count = self.count as f32;
        // (when each square comes, from 0 to 1)
        let turn = |x: usize, y: usize| {
            (count - 1.0 - y as f32 + 3.0 * chance(self.seed, x, y)) / (count + 2.0)
        };
        let is_image = matches!(self.from, From::Image(_));
        let ghost = faint(if is_image { 0.16 } else { 0.28 });
        match part {
            Some(part) => {
                let fresh = 1.5 / count;
                let tint = |x, y| match part - turn(x, y) {
                    ahead if ahead < 0.0 => ghost,
                    _ => Color32::WHITE,
                };
                self.paint(painter, tint, |at| at);
                if part < 1.0 {
                    self.cover(painter, new, |x, y| {
                        let age = (part - turn(x, y)) / fresh;
                        // (they flicker, as long as something is written)
                        let flicker = 0.75 + 0.25 * (time * 9.0 + TAU * chance(7, x, y)).sin();
                        if (0.0..1.0).contains(&age) {
                            (1.0 - age * 0.7) * flicker
                        } else {
                            0.0
                        }
                    });
                }
            }
            None => {
                // (nobody knows how far it is, so a wave goes through it)
                let wave = (time * 0.6).fract() * 1.5 - 0.25;
                let near = |x, y| (1.0 - (turn(x, y) - wave).abs() / 0.25).clamp(0.0, 1.0);
                self.paint(painter, |x, y| faint(0.35 + 0.65 * near(x, y)), |at| at);
                self.cover(painter, new, |x, y| 0.45 * near(x, y));
            }
        }
    }

    /// Color over the squares, or over the lines of an icon.
    fn cover(&self, painter: &Painter, color: Color32, part: impl Fn(usize, usize) -> f32) {
        if let From::Font(galley, at) = &self.from {
            let (galley, at) = (galley.clone(), *at);
            let same = Sheet {
                color,
                from: From::Font(galley, at),
                ..*self
            };
            return same.paint(painter, |x, y| faint(part(x, y)), |at| at);
        }
        let mut mesh = Mesh::default();
        for y in 0..self.count {
            for x in 0..self.count {
                let part = part(x, y);
                if part > 0.0 {
                    let from = self.rect.lerp_inside(self.corner(x, y));
                    let to = self.rect.lerp_inside(self.corner(x + 1, y + 1));
                    let square = Rect::from_min_max(from, to);
                    mesh.add_colored_rect(square, color.gamma_multiply(part));
                }
            }
        }
        painter.add(Shape::mesh(mesh));
    }

    /// Paper that somebody crumples into a ball. At the end, it is gone.
    fn crumple(&self, painter: &Painter, part: f32) {
        let size = self.rect.size();
        let center = self.rect.center();
        let count = self.count as f32;
        let ends = ((1.0 - part) / 0.12).clamp(0.0, 1.0);
        // (the folds come fast, and then it gets smaller)
        let folded = (part * 1.8).min(1.0);
        let bend = |at: Pos2| {
            let way = (at - self.rect.min) / size * count;
            let (x, y) = (way.x.round() as usize, way.y.round() as usize);
            let away = at - center;
            let fold = vec2(
                chance(self.seed, x, y) - 0.5,
                chance(self.seed ^ 0x55, x, y) - 0.5,
            );
            // (what is far out comes in more, so that corners get round)
            let far = (away / size * 2.0).length().min(1.5);
            let small = 1.0 - part * (0.35 + 0.22 * far);
            center + away * small + fold * size * 0.2 * folded
        };
        let tint = |x, y| {
            let dark = 1.0 - 0.6 * folded * chance(self.seed ^ 0xaa, x, y);
            let gray = (255.0 * dark) as u8;
            Color32::from_gray(gray).gamma_multiply(ends)
        };
        self.paint(painter, tint, bend);
    }

    /// Between two bars that come closer.
    fn squeeze(&self, painter: &Painter, part: f32, push: f32, bar: Color32) {
        let thick = (self.rect.height() / 14.0).clamp(1.5, 4.0);
        let center = self.rect.center();
        let high = 1.0 - 0.58 * part - 0.03 * (1.0 + push);
        let bend = |at: Pos2| {
            let away = at - center;
            let y = away.y / self.rect.height() * 2.0;
            // (it bulges at the sides)
            let wide = 1.0 + 0.1 * part * (1.0 - y * y);
            center + vec2(away.x * wide * 0.92, away.y * high)
        };
        // (folds, as in an accordion)
        let tint = |_, y: usize| {
            let dark = if y % 2 == 1 { 0.45 * part } else { 0.0 };
            Color32::from_gray((255.0 * (1.0 - dark)) as u8)
        };
        self.paint(painter, tint, bend);
        let half = self.rect.height() / 2.0 * high + thick / 2.0 + 1.0;
        for y in [center.y - half, center.y + half] {
            let size = vec2(self.rect.width() * 1.04, thick);
            let rect = Rect::from_center_size(pos2(center.x, y), size);
            painter.rect_filled(rect, thick / 2.0, bar);
        }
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
        const SIZE: Vec2 = vec2(128.0, 132.0);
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
        for (words, color, y) in [
            (
                short(ui, self.name, room),
                visuals.text_color(),
                bar.bottom() + 5.0,
            ),
            (self.more(ui, room), self.color(ui), bar.bottom() + 23.0),
        ] {
            let at = pos2(rect.center().x - words.size().x / 2.0, y);
            painter.galley(at, words, color);
        }
        focus_ring(ui, &item, rect, round);
        self.tell_all(ui, item)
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
        self.tell_all(ui, item)
    }

    /// The tooltip has what didn't fit.
    fn tell_all(&self, ui: &Ui, item: Response) -> Response {
        use crate::tip::Tip;
        let more = self.doing.map(Doing::text);
        let more = more.unwrap_or_else(|| self.details.into());
        if !item.hovered() && !item.has_focus() {
            return item;
        }
        let is_short = [self.name, &more].iter().any(|text| {
            let width = super::text(ui, text).size().x;
            width > item.rect.width() - 12.0
        });
        match is_short {
            true => item.tip(format!("{}\n{more}", self.name)),
            false => item,
        }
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
