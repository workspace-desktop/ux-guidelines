use super::folder::Folder;
use super::thing::{Doing, How};
use crate::icon::{self, Icon};
use crate::look::look;
use egui::emath::Rot2;
use egui::epaint::{RectShape, TextShape, Vertex, WHITE_UV};
use egui::{Color32, Id, Mesh, Painter, Pos2, Rect, Shape, TextureId, Ui, Vec2, pos2, vec2};
use std::f32::consts::TAU;
use std::sync::Arc;
use std::time::Duration;

/// How often something that moves is drawn again. More would only use power.
const FRAME: Duration = Duration::from_millis(33);

/// What a thing looks like.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Picture {
    Icon(Icon, Color32),
    /// A picture such as a thumbnail, and how wide it is for its height.
    Image(TextureId, f32),
    /// A folder with a few of the pictures that are in it.
    Folder(Folder),
}

impl Picture {
    /// Paint it in the middle of `rect`, with what happens to it. An app that draws its own files
    /// can use this in every layout. `id` tells them apart: no two of them get crumpled the same way.
    pub fn paint(self, ui: &Ui, rect: Rect, id: Id, doing: Option<&Doing>) {
        let sheet = Sheet::new(ui, self, rect, id.value());
        let Some(doing) = doing else {
            return sheet.plain(ui.painter(), Color32::WHITE);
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
                sheet.plain(ui.painter(), faint(0.45));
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

/// All of an image.
pub(super) const WHOLE: Rect = Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0));

/// A picture that is cut into small squares, so that it can bend and come in pieces.
pub(super) struct Sheet {
    rect: Rect,
    count: usize,
    seed: u64,
    /// The last one is in front.
    layers: Vec<Layer>,
}

/// One of the pictures that a picture is made of.
#[derive(Clone)]
pub(super) struct Layer {
    pub from: From,
    pub rect: Rect,
    /// How far it is turned around its middle.
    pub angle: f32,
    pub color: Color32,
    /// How round its corners are, if it is only a color.
    pub round: f32,
    /// What is below that is behind something else.
    pub until: f32,
}

#[derive(Clone)]
pub(super) enum From {
    /// A character of the icon font: the text that it is, where that goes, and its part of the font.
    Font(Arc<egui::Galley>, Pos2, Rect),
    Image(TextureId, Rect),
    Color,
}

impl Layer {
    pub fn new(from: From, rect: Rect) -> Self {
        Self {
            from,
            rect,
            angle: 0.0,
            color: Color32::WHITE,
            round: 0.0,
            until: f32::INFINITY,
        }
    }

    /// In one piece, which costs much less.
    fn plain(&self, painter: &Painter, tint: Color32) {
        let painter = match self.until.is_finite() {
            true => &painter.with_clip_rect(painter.clip_rect().with_max_y(self.until)),
            false => painter,
        };
        match &self.from {
            From::Font(galley, at, _) => {
                let text = TextShape::new(*at, galley.clone(), self.color);
                painter.add(text.with_override_text_color(self.color * tint));
            }
            From::Color => {
                let shape = RectShape::filled(self.rect, self.round, self.color * tint);
                painter.add(shape.with_round_to_pixels(false).with_angle(self.angle));
            }
            From::Image(..) => self.paint(painter, 1, |_| tint, |at| at),
        }
    }

    /// Where the lines between its squares are, as parts of its side, and how much can be seen there.
    /// What is turned fades out over one pixel, as it had steps at its edges otherwise.
    fn lines(&self, count: usize, side: f32, pixel: f32) -> Vec<(f32, f32)> {
        let inner = (0..=count).map(|n| n as f32 / count as f32);
        if self.angle == 0.0 {
            return inner.map(|at| (at, 1.0)).collect();
        }
        let half = pixel / 2.0 / side.max(1.0);
        let inner = inner.map(|at| (half + at * (1.0 - 2.0 * half), 1.0));
        let (start, end) = ((-half, 0.0), (1.0 + half, 0.0));
        [start].into_iter().chain(inner).chain([end]).collect()
    }

    /// `tint` is the color of the square around a point, which the colors of the picture are
    /// multiplied by, and `bend` says where each point of the picture goes.
    fn paint(
        &self,
        painter: &Painter,
        count: usize,
        tint: impl Fn(Pos2) -> Color32,
        bend: impl Fn(Pos2) -> Pos2,
    ) {
        if !self.rect.is_positive() {
            return;
        }
        let (size, pixel) = (self.rect.size(), 1.0 / painter.pixels_per_point());
        let across = self.lines(count, size.x, pixel);
        let down = self.lines(count, size.y, pixel);
        let (turn, center) = (Rot2::from_angle(self.angle), self.rect.center());
        let turned = |part: Vec2| center + turn * (self.rect.lerp_inside(part) - center);
        let (image, uv) = match &self.from {
            From::Font(_, _, uv) => (TextureId::default(), *uv),
            From::Image(image, uv) => (*image, *uv),
            From::Color => (TextureId::default(), Rect::from_pos(WHITE_UV)),
        };
        let mut mesh = Mesh::with_texture(image);
        for y in down.windows(2) {
            for x in across.windows(2) {
                let middle = turned(vec2(x[0].0 + x[1].0, y[0].0 + y[1].0) / 2.0);
                let tint = tint(middle);
                if tint == Color32::TRANSPARENT || middle.y > self.until {
                    continue;
                }
                let start = mesh.vertices.len() as u32;
                let color = self.color * tint;
                for (x, y) in [(x[0], y[0]), (x[1], y[0]), (x[0], y[1]), (x[1], y[1])] {
                    let part = vec2(x.0, y.0);
                    mesh.vertices.push(Vertex {
                        pos: bend(turned(part)),
                        uv: uv.lerp_inside(part.clamp(Vec2::ZERO, Vec2::splat(1.0))),
                        color: match x.1 * y.1 {
                            1.0 => color,
                            part => color.gamma_multiply(part),
                        },
                    });
                }
                mesh.add_triangle(start, start + 1, start + 2);
                mesh.add_triangle(start + 2, start + 1, start + 3);
            }
        }
        let From::Font(galley, at, _) = &self.from else {
            painter.add(Shape::mesh(mesh));
            return;
        };
        // (egui knows where the character is in its picture of the font only when it paints)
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

impl Sheet {
    fn new(ui: &Ui, picture: Picture, slot: Rect, seed: u64) -> Self {
        let side = slot.width().min(slot.height());
        let (rect, layers) = match picture {
            Picture::Folder(folder) => folder.layers(ui, slot),
            Picture::Image(image, wide) => {
                let size = match wide > slot.width() / slot.height() {
                    true => vec2(slot.width(), slot.width() / wide),
                    false => vec2(slot.height() * wide, slot.height()),
                };
                let rect = Rect::from_center_size(slot.center(), size);
                (rect, vec![Layer::new(From::Image(image, WHOLE), rect)])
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
                let rect = glyph.0.translate(at.to_vec2());
                let layer = Layer {
                    color,
                    ..Layer::new(From::Font(galley, at, glyph.1), rect)
                };
                (rect, vec![layer])
            }
        };
        Self {
            rect,
            count: (side / 5.0).clamp(5.0, 14.0) as usize,
            seed,
            layers,
        }
    }

    fn plain(&self, painter: &Painter, tint: Color32) {
        self.layers.iter().for_each(|it| it.plain(painter, tint));
    }

    fn corner(&self, x: usize, y: usize) -> Vec2 {
        vec2(x as f32, y as f32) / self.count as f32
    }

    /// `tint` is for the squares of the whole picture.
    fn paint(
        &self,
        painter: &Painter,
        tint: impl Fn(usize, usize) -> Color32,
        bend: impl Fn(Pos2) -> Pos2,
    ) {
        let (size, count) = (self.rect.size(), self.count as f32);
        let square = |at: f32| (at * count).clamp(0.0, count - 1.0) as usize;
        let tint = |at: Pos2| {
            let part = (at - self.rect.min) / size;
            tint(square(part.x), square(part.y))
        };
        for layer in &self.layers {
            // (small ones have fewer squares, and all of them are about as large)
            let part = (layer.rect.size() / size).max_elem().min(1.0);
            let count = (count * part).ceil().max(1.0) as usize;
            layer.paint(painter, count, tint, &bend);
        }
    }

    /// The squares come from the bottom to the top, a little mixed up. What isn't there yet is faint.
    fn build(&self, painter: &Painter, part: Option<f32>, time: f32, new: Color32) {
        let count = self.count as f32;
        // (when each square comes, from 0 to 1)
        let turn = |x: usize, y: usize| {
            (count - 1.0 - y as f32 + 3.0 * chance(self.seed, x, y)) / (count + 2.0)
        };
        let is_image = !matches!(
            self.layers[..],
            [Layer {
                from: From::Font(..),
                ..
            }]
        );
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

    /// Color over the squares. What doesn't fill them, such as an icon, is covered itself.
    fn cover(&self, painter: &Painter, color: Color32, part: impl Fn(usize, usize) -> f32) {
        let colored = |from: &From, color| Self {
            layers: vec![Layer {
                color,
                ..Layer::new(from.clone(), self.layers[0].rect)
            }],
            ..*self
        };
        match &self.layers[..] {
            [
                Layer {
                    from: from @ From::Font(..),
                    ..
                },
            ] => {
                let same = colored(from, color);
                return same.paint(painter, |x, y| faint(part(x, y)), |at| at);
            }
            [_] => {}
            // (light is added to the colors of the folder)
            _ => {
                let light = |x, y| match part(x, y) {
                    0.0 => Color32::TRANSPARENT,
                    part => faint(part * 0.5).additive(),
                };
                return self.paint(painter, light, |at| at);
            }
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
