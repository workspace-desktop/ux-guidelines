//! Puts a number where it looks as if it were in the middle. The middle of its outline often looks
//! wrong: a "1" has nearly all of its weight at the right. So the text is blurred until it is only a
//! spot, and that spot goes to the middle.

use egui::{Color32, FontId, Galley, Id, Painter, Pos2, Rect, Vec2, vec2};
use std::sync::Arc;

/// How far it is blurred, for the height of the text.
const BLUR: f32 = 0.25;

pub(crate) fn number(painter: &Painter, rect: Rect, words: &str, size: f32, color: Color32) {
    let ctx = painter.ctx();
    let scale = ctx.pixels_per_point();
    let layout = |space: f32| {
        let font = FontId::proportional(size);
        let mut job = egui::text::LayoutJob::simple_singleline(words.to_owned(), font, color);
        job.sections[0].leading_space = space;
        painter.layout_job(job)
    };
    let plain = layout(0.0);
    let bounds = plain.mesh_bounds;
    let key = [bounds.min.x, bounds.max.x, bounds.max.y, scale].map(f32::to_bits);
    let id = Id::unique(("kit-middle", words, key));
    let spot = ctx.data(|d| d.get_temp::<Pos2>(id)).unwrap_or_else(|| {
        let image = ctx.fonts(|fonts| fonts.image());
        let spot = spot(&Ink::new(&plain, &image, scale));
        // (without any ink, such as a font that is only loaded later)
        let mut spot = spot.map_or(bounds.center(), |at| (at / scale).to_pos2());
        // (all digits are equally high, and they would jump up and down)
        spot.y = bounds.center().y;
        ctx.data_mut(|d| d.insert_temp(id, spot));
        spot
    });
    let at = rect.center() - spot;
    // (a text starts at a whole pixel, but its letters can be drawn in between)
    let whole = vec2((at.x * scale).floor(), (at.y * scale).round()) / scale;
    painter.galley(whole.to_pos2(), layout(at.x - whole.x), color);
}

/// How much of each pixel is covered by a text.
struct Ink {
    /// In pixels, from the corner of the text.
    from: Vec2,
    width: usize,
    parts: Vec<f32>,
}

impl Ink {
    fn new(text: &Arc<Galley>, image: &egui::ColorImage, scale: f32) -> Self {
        let letters = text.rows.iter().flat_map(|row| {
            let at = row.pos.to_vec2();
            row.glyphs.iter().map(move |glyph| (glyph, at))
        });
        let letters: Vec<_> = letters
            .filter(|(glyph, _)| !glyph.uv_rect.is_nothing())
            .map(|(glyph, at)| {
                let corner = (glyph.pos + at + glyph.uv_rect.offset).to_vec2() * scale;
                (corner.round(), glyph.uv_rect)
            })
            .collect();
        let size = |min: [u16; 2], max: [u16; 2]| {
            let side = |n: usize| f32::from(max[n] - min[n]);
            vec2(side(0), side(1))
        };
        let all = (letters.iter()).fold(Rect::NOTHING, |all, (at, uv)| {
            all.union(Rect::from_min_size(at.to_pos2(), size(uv.min, uv.max)))
        });
        // (room for the blur)
        let all = match all.is_finite() {
            true => all.expand((all.height() * BLUR * 3.0).ceil()),
            false => Rect::ZERO,
        };
        let (width, height) = (all.width() as usize, all.height() as usize);
        let mut parts = vec![0.0_f32; width * height];
        for (at, uv) in letters {
            let to = at - all.min.to_vec2();
            for y in uv.min[1]..uv.max[1] {
                for x in uv.min[0]..uv.max[0] {
                    let (right, down) = (usize::from(x - uv.min[0]), usize::from(y - uv.min[1]));
                    let to = (to.y as usize + down) * width + to.x as usize + right;
                    let from = usize::from(y) * image.resolution()[0] + usize::from(x);
                    parts[to] = parts[to].max(f32::from(image.pixels()[from].a()) / 255.0);
                }
            }
        }
        Self {
            from: all.min.to_vec2(),
            width,
            parts,
        }
    }
}

/// The middle of the spot that is left after the blur, in pixels from the corner of the text. The spot
/// is what has at least half of its strongest color.
fn spot(ink: &Ink) -> Option<Vec2> {
    let width = ink.width;
    let height = ink.parts.len().checked_div(width)?;
    // (what was added around it is three times the blur at each side)
    let wide = (height as f32 * BLUR / (1.0 + 6.0 * BLUR)).max(0.5);
    let reach = (wide * 3.0).ceil() as isize;
    let along = |parts: &[f32], step: isize, count: usize, place: &dyn Fn(usize) -> usize| {
        let mut blurred = vec![0.0; parts.len()];
        for (n, to) in blurred.iter_mut().enumerate() {
            let at = place(n) as isize;
            for far in -reach..=reach {
                if (0..count as isize).contains(&(at + far)) {
                    let part = (-((far * far) as f32) / (2.0 * wide * wide)).exp();
                    *to += part * parts[(n as isize + far * step) as usize];
                }
            }
        }
        blurred
    };
    let parts = along(&ink.parts, 1, width, &|n| n % width);
    let parts = along(&parts, width as isize, height, &|n| n / width);
    let most = parts.iter().copied().fold(0.0, f32::max);
    if most <= 0.0 {
        return None;
    }
    let middle = |count: usize, strongest: &dyn Fn(usize) -> f32| {
        let side: Vec<f32> = (0..count).map(|n| strongest(n) / most - 0.5).collect();
        let first = side.iter().position(|part| *part >= 0.0)?;
        let last = side.iter().rposition(|part| *part >= 0.0)?;
        // (where it crosses the half, between two pixels)
        let before = match first.checked_sub(1) {
            Some(n) => first as f32 - side[first] / (side[first] - side[n]),
            None => first as f32,
        };
        let after = match side.get(last + 1) {
            Some(next) => last as f32 + side[last] / (side[last] - next),
            None => last as f32,
        };
        Some((before + after) / 2.0 + 0.5)
    };
    let x = middle(width, &|x| {
        (0..height)
            .map(|y| parts[y * width + x])
            .fold(0.0, f32::max)
    })?;
    let y = middle(height, &|y| {
        (0..width).map(|x| parts[y * width + x]).fold(0.0, f32::max)
    })?;
    Some(ink.from + vec2(x, y))
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::pos2;

    fn ink(rows: &[&str]) -> Ink {
        let parts = rows.iter().flat_map(|row| row.chars());
        Ink {
            from: Vec2::ZERO,
            width: rows[0].len(),
            parts: parts.map(|it| f32::from(u8::from(it == '#'))).collect(),
        }
    }

    #[test]
    fn the_heavier_side_counts_more() {
        let even = ink(&[
            "         ",
            "   ###   ",
            "   ###   ",
            "   ###   ",
            "         ",
        ]);
        let middle = spot(&even).unwrap();
        assert!((middle - vec2(4.5, 2.5)).length() < 0.01, "{middle:?}");
        // a "1": its outline goes from 3 to 6, and its stem from 5 to 6
        let one = ink(&[
            "         ",
            "         ",
            "     #   ",
            "   ###   ",
            "     #   ",
            "     #   ",
            "     #   ",
            "     #   ",
            "         ",
            "         ",
        ]);
        let middle = spot(&one).unwrap().x;
        assert!((4.6..5.5).contains(&middle), "{middle}");
        assert_eq!(spot(&ink(&["   ", "   "])), None);
    }

    #[test]
    fn no_number_is_fine_too() {
        let ctx = egui::Context::default();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let rect = Rect::from_center_size(pos2(50.0, 50.0), vec2(20.0, 20.0));
            for words in ["", " ", "1", "9+"] {
                number(ui.painter(), rect, words, 12.0, Color32::WHITE);
            }
        });
        output.textures_delta.clear();
    }
}
