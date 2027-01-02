use crate::style;
use egui::epaint::RectShape;
use egui::{
    Align2, Color32, CornerRadius, FontId, Pos2, Rect, Role, Sense, Stroke, StrokeKind, TextureId,
    Ui, Vec2, WidgetInfo, pos2,
};

/// A round picture of a person. Without one, it has the first letters of the name, in a color that each
/// name always gets. The image has to be square.
pub fn person(ui: &mut Ui, name: &str, image: Option<TextureId>, size: f32) {
    let (rect, item) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    item.widget_info(|| WidgetInfo::labeled(Role::Image, true, name));
    let (painter, visuals) = (ui.painter(), ui.visuals());
    let round = CornerRadius::from(size / 2.0);
    let edge = Stroke::new(1.0, style::mark(visuals, 0.3));
    if let Some(image) = image {
        let all = Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0));
        painter.add(RectShape::filled(rect, round, Color32::WHITE).with_texture(image, all));
        painter.rect_stroke(rect, round, edge, StrokeKind::Inside);
        return;
    }
    // (white can be read on all of them)
    const COLORS: [u32; 8] = [
        0x1c5fa8, 0x12707f, 0x2b7439, 0x8a5c00, 0xa84300, 0xb02035, 0xa03a6c, 0x7a3494,
    ];
    let sum = name
        .bytes()
        .fold(7u32, |sum, byte| sum.wrapping_mul(31) ^ u32::from(byte));
    let [_, r, g, b] = COLORS[(sum >> 3) as usize % COLORS.len()].to_be_bytes();
    let color = Color32::from_rgb(r, g, b);
    painter.rect_filled(rect, round, color);
    painter.rect_stroke(rect, round, edge, StrokeKind::Inside);
    let light = Color32::from_white_alpha(70);
    painter.add(style::lip(rect, round, light, true));
    let letters = letters(name);
    let font = FontId::proportional(
        size * if letters.chars().count() > 1 {
            0.4
        } else {
            0.48
        },
    );
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        letters,
        font,
        Color32::WHITE,
    );
}

/// The first letters of the first and of the last word.
fn letters(name: &str) -> String {
    let words: Vec<_> = name.split_whitespace().collect();
    let ends = match words[..] {
        [] => return "?".into(),
        [one] => vec![one],
        [first, .., last] => vec![first, last],
    };
    let firsts = ends.iter().filter_map(|word| word.chars().next());
    firsts.flat_map(char::to_uppercase).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_has_one_or_two_letters() {
        for (name, found) in [
            ("Ada Lovelace", "AL"),
            ("anna maria von berg", "AB"),
            ("Plato", "P"),
            ("", "?"),
            ("émile", "É"),
        ] {
            assert_eq!(letters(name), found);
        }
    }
}
