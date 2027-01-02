// The drawing, its colors and the places of the cards are from Filespace
// (https://github.com/workspace-desktop/filespace, commit 62f173e), Apache-2.0. Changed for this kit.

use super::picture::{From, Layer, WHOLE};
use crate::look::look;
use egui::{
    Color32, ColorImage, Id, Rect, TextureHandle, TextureId, TextureOptions, Ui, Vec2, pos2, vec2,
};

/// Below this size, nobody could see what is on the cards.
const LEAST: f32 = 48.0;
/// The widest card for its height. Wider pictures are cropped.
const WIDEST: f32 = 1.34;
/// What can be seen of the drawing of a folder, without cards.
const DRAWN: Rect = Rect::from_min_max(pos2(0.0625, 0.17), pos2(0.9375, 0.845));
/// How many pixels the drawing has. It is made smaller for what is needed.
const PIXELS: usize = 256;

/// A folder, and up to three pictures of what is in it. They look out of it. The drawing and the way
/// the cards lie in it come from Filespace.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Folder {
    image: TextureId,
    /// Where its front starts, which the cards are behind, and where the middle of the cards is, both
    /// as parts of its height.
    front: f32,
    middle: f32,
    /// The first one is in front.
    cards: [Option<Card>; 3],
}

/// A picture of something in a folder.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Card {
    image: TextureId,
    wide: f32,
    tilt: f32,
}

impl Card {
    /// `wide` is how wide the picture is for its height. `name` is what it is a picture of: each name
    /// has its own angle, so that a picture always lies the same way.
    pub fn new(image: TextureId, wide: f32, name: &str) -> Self {
        let part = (Id::unique(name).value() % 1024) as f32 / 1023.0;
        let turn = 2.0 * part - 1.0;
        Self {
            image,
            wide,
            // (never quite straight)
            tilt: turn.signum() * (0.25 + 0.75 * turn.abs()),
        }
    }
}

impl Folder {
    /// The folder of Filespace in the accent color.
    pub fn new(ui: &Ui) -> Self {
        Self::colored(ui, look(ui.ctx()).accent)
    }

    pub fn colored(ui: &Ui, color: Color32) -> Self {
        let id = Id::unique("kit-folder").with(color);
        let image = ui.data(|d| d.get_temp::<TextureHandle>(id));
        let image = image.unwrap_or_else(|| {
            let options = TextureOptions {
                mipmap_mode: Some(egui::TextureFilter::Linear),
                ..TextureOptions::LINEAR
            };
            let image = ui.ctx().load_texture("kit-folder", draw(color), options);
            ui.data_mut(|d| d.insert_temp(id, image.clone()));
            image
        });
        // (the space between its back and its front goes from 48 to 56 of 128)
        Self::of(image.id(), 52.0 / 128.0, 0.30)
    }

    /// Another picture of a folder, such as that of the icon theme. It has to be square. `front` says
    /// where its front starts, which the cards are behind, and `middle` where the middle of the cards
    /// is, both as parts of its height. 0.6 and 0.46 are good if its shape isn't known.
    pub fn of(image: TextureId, front: f32, middle: f32) -> Self {
        Self {
            image,
            front,
            middle,
            cards: [None; 3],
        }
    }

    /// The most important one comes first. More than three are left out.
    pub fn cards(mut self, cards: impl IntoIterator<Item = Card>) -> Self {
        let mut cards = cards.into_iter();
        self.cards = std::array::from_fn(|_| cards.next());
        self
    }

    /// What it is made of, and where all of that is in `slot`.
    pub(super) fn layers(self, ui: &Ui, slot: Rect) -> (Rect, Vec<Layer>) {
        let side = slot.width().min(slot.height());
        let rect = Rect::from_center_size(slot.center(), Vec2::splat(side));
        let part = |from: f32, to: f32| {
            let uv = WHOLE.with_min_y(from).with_max_y(to);
            let at = Rect::from_min_max(
                rect.lerp_inside(uv.min.to_vec2()),
                rect.lerp_inside(uv.max.to_vec2()),
            );
            Layer::new(From::Image(self.image, uv), at)
        };
        let drawn = Rect::from_min_max(
            rect.lerp_inside(DRAWN.min.to_vec2()),
            rect.lerp_inside(DRAWN.max.to_vec2()),
        );
        let cards: Vec<Card> = self.cards.into_iter().flatten().collect();
        if cards.is_empty() || side < LEAST {
            return (drawn, vec![part(0.0, 1.0)]);
        }
        let front = part(self.front, 1.0);
        let middle = rect.lerp_inside(vec2(0.5, self.middle));
        let mut layers = vec![part(0.0, self.front)];
        // Where each of them lies, at which angle, and how far its tilt turns it, in degrees. The one
        // in front is the last.
        let places: &[_] = match cards.len() {
            1 => &[(0.0, 0.0, 0.0, 8.0)],
            2 => &[(0.09, 0.01, 8.0, 4.0), (-0.09, 0.0, 0.0, 7.0)],
            _ => &[
                (0.16, 0.03, 10.0, 4.0),
                (-0.16, 0.03, -10.0, 4.0),
                (0.0, 0.0, 0.0, 6.0),
            ],
        };
        let longest = side * if cards.len() == 1 { 0.50 } else { 0.44 };
        let is_dark = ui.visuals().dark_mode;
        for ((x, y, angle, turn), card) in places.iter().zip(cards.iter().rev()) {
            let center = middle + vec2(*x, *y) * side;
            let wide = card.wide.clamp(0.75, WIDEST);
            let size = match wide >= 1.0 {
                true => vec2(longest, longest / wide),
                false => vec2(longest * wide, longest),
            };
            // (the middle of the picture, if it is cropped)
            let seen = vec2((wide / card.wide).min(1.0), (card.wide / wide).min(1.0));
            let uv = Rect::from_center_size(pos2(0.5, 0.5), seen);
            let picture = Rect::from_center_size(center, size);
            let paper = picture.expand((side * 0.022).clamp(1.5, 5.0));
            let drop = vec2(0.0, (side * 0.012).max(1.0));
            let (shade, white) = if is_dark { (110, 236) } else { (70, 255) };
            for (from, at, color) in [
                (
                    From::Color,
                    paper.expand(0.5).translate(drop),
                    Color32::from_black_alpha(shade),
                ),
                (From::Color, paper, Color32::from_gray(white)),
                (From::Image(card.image, uv), picture, Color32::WHITE),
            ] {
                layers.push(Layer {
                    angle: (angle + turn * card.tilt).to_radians(),
                    color,
                    round: (side * 0.03).clamp(1.5, 6.0),
                    // (a little of them is behind the upper edge of the front)
                    until: front.rect.top() + side * 0.05,
                    ..Layer::new(from, at)
                });
            }
        }
        layers.push(front);
        let top = rect.top() + side * 0.05;
        (drawn.with_min_y(top), layers)
    }
}

/// The colors of its front from left to right, and then those of its back. Each fades to a darker
/// shade. The accent colors of the desktop have their own in Filespace, and these are the same.
fn colors(accent: Color32) -> [Color32; 4] {
    const KNOWN: [(u32, [u32; 4]); 9] = [
        (0x3584e4, [0x48b7f6, 0x005db9, 0x1769c6, 0x004288]),
        (0x2190a4, [0x54c2c8, 0x026979, 0x1b7585, 0x034b57]),
        (0x3a944a, [0x86c06a, 0x006e25, 0x197a31, 0x004e18]),
        (0xc88800, [0xf7c948, 0xb26c02, 0xbf781d, 0x8b5301]),
        (0xed5b00, [0xff9e52, 0xc44002, 0xd24d1a, 0x962f01]),
        (0xe62d42, [0xfe7886, 0xaf0025, 0xbd1d31, 0x7f0018]),
        (0xd56199, [0xfd93ab, 0xb42a75, 0xc23981, 0x8f0158]),
        (0x9141ac, [0xc878e0, 0x6f0196, 0x7b1aa3, 0x4a0066]),
        (0x6f8396, [0x97abb9, 0x465c71, 0x51677d, 0x2c4154]),
    ];
    let rgb = |color: u32| {
        let [_, r, g, b] = color.to_be_bytes();
        Color32::from_rgb(r, g, b)
    };
    let known = KNOWN.iter().find(|(known, _)| rgb(*known) == accent);
    match known {
        Some((_, colors)) => colors.map(rgb),
        None => [
            accent.lerp_to_gamma(Color32::WHITE, 0.3),
            accent.lerp_to_gamma(Color32::BLACK, 0.28),
            accent.lerp_to_gamma(Color32::BLACK, 0.2),
            accent.lerp_to_gamma(Color32::BLACK, 0.5),
        ],
    }
}

/// Whether the front (true) or the back is at this point of the drawing, which has 128 by 128.
fn part_at(x: f32, y: f32) -> Option<bool> {
    // (how far the corner with this radius cuts off the upper or the lower edge)
    let corner = |from_side: f32, radius: f32| {
        let in_corner = (radius - from_side).max(0.0);
        radius - (radius * radius - in_corner * in_corner).max(0.0).sqrt()
    };
    if !(8.0..=120.0).contains(&x) {
        return None;
    }
    let (left, right) = (x - 8.0, 120.0 - x);
    if y >= 52.0 {
        let edge = left.min(right);
        let is_in = y >= 56.0 + corner(edge, 3.0) && y <= 108.0 - corner(edge, 7.0);
        return is_in.then_some(true);
    }
    // The tab at the left goes down to the upper edge in a soft curve.
    let bow = |middle: f32| (25.0 - (x - middle) * (x - middle)).max(0.0).sqrt();
    let top = match x {
        ..14.0 => 22.0 + corner(left, 6.0),
        ..44.68 => 22.0,
        ..48.5 => 27.0 - bow(44.68),
        ..56.5 => 23.77 + (x - 48.5) * (33.23 - 23.77) / 8.0,
        ..60.32 => 30.0 + bow(60.32),
        _ => 35.0 + corner(right, 6.0),
    };
    (y >= top && y <= 48.0 - corner(left.min(right), 3.0)).then_some(false)
}

fn draw(accent: Color32) -> ColorImage {
    /// How many points of each pixel are looked at, in each direction.
    const FINE: usize = 4;
    let [light, deep, back_light, back_deep] = colors(accent);
    let mut pixels = Vec::with_capacity(PIXELS * PIXELS);
    let scale = 128.0 / PIXELS as f32;
    // (the colors go across it a little slanted)
    let way = vec2(112.0, 40.0);
    for y in 0..PIXELS {
        for x in 0..PIXELS {
            let at = vec2(x as f32 + 0.5, y as f32 + 0.5) * scale;
            let part = ((at - vec2(8.0, 40.0)).dot(way) / way.length_sq()).clamp(0.0, 1.0);
            let points = (0..FINE * FINE).map(|n| {
                let inner = vec2((n % FINE) as f32 + 0.5, (n / FINE) as f32 + 0.5) / FINE as f32;
                let at = (vec2(x as f32, y as f32) + inner) * scale;
                part_at(at.x, at.y)
            });
            let count = points.flatten().count() as f32 / (FINE * FINE) as f32;
            let color = match at.y > 52.0 {
                true => light.lerp_to_gamma(deep, part),
                false => back_light.lerp_to_gamma(back_deep, part),
            };
            pixels.push(color.gamma_multiply(count));
        }
    }
    ColorImage::new([PIXELS, PIXELS], pixels)
}
