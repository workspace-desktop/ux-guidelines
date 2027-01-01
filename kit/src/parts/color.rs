use super::choice::name_above;
use super::{Field, keep, kept, own_id, ring_around, text};
use crate::desktop::Side;
use crate::icon;
use crate::menu;
use crate::style::{self, Kind, Lift};
use crate::tip::Tip;
use egui::ecolor::{hsv_from_rgb, rgb_from_hsv};
use egui::{
    Align2, Color32, CornerRadius, EventFilter, Id, Key, Mesh, Painter, Popup, Pos2, Rect,
    RectAlign, Response, Role, Sense, Shape, Stroke, StrokeKind, Ui, Vec2, WidgetInfo, pos2, vec2,
};

/// Hue, strength and light, from 0 to 1, in the way that people know from other color pickers.
#[derive(Clone, Copy)]
struct Hsv {
    h: f32,
    s: f32,
    v: f32,
}

impl Hsv {
    fn new(h: f32, s: f32, v: f32) -> Self {
        Self { h, s, v }
    }
}

impl From<Color32> for Hsv {
    fn from(color: Color32) -> Self {
        let part = |part: u8| f32::from(part) / 255.0;
        let (h, s, v) = hsv_from_rgb([part(color.r()), part(color.g()), part(color.b())]);
        Self { h, s, v }
    }
}

impl From<Hsv> for Color32 {
    fn from(Hsv { h, s, v }: Hsv) -> Self {
        let [r, g, b] = rgb_from_hsv((h, s, v)).map(|part| (part * 255.0).round() as u8);
        Self::from_rgb(r, g, b)
    }
}

/// One color of the palette, and how many are in a row.
const CELL: f32 = 28.0;
const COLUMNS: usize = 10;
const WIDTH: f32 = CELL * COLUMNS as f32;

/// A color. The button shows it and opens a palette, with a field for any other color below it. People
/// can also write its number, such as #3584E4.
#[must_use = "it is only there after `show`"]
pub struct PickColor<'a> {
    name: &'a str,
    color: &'a mut Color32,
}

/// What it remembers while it is open: gray has no hue, and the place in the field stays all the same.
#[derive(Clone)]
struct Open {
    shown: Color32,
    hsv: Hsv,
    typed: String,
}

impl<'a> PickColor<'a> {
    /// The color has no transparency.
    pub fn new(name: &'a str, color: &'a mut Color32) -> Self {
        Self { name, color }
    }

    /// Returns whether the person changed it. That also happens on the way while they pull.
    pub fn show(self, ui: &mut Ui) -> bool {
        const GAP: f32 = 4.0;
        name_above(ui, self.name);
        let id = own_id(ui, self.name);
        let words = text(ui, &number_of(*self.color));
        let widest = text(ui, "#DDDDDD").size().x.max(words.size().x);
        let size = vec2(
            12.0 + 22.0 + 10.0 + widest + 14.0,
            ui.spacing().interact_size.y,
        );
        let (_, rect) = ui.allocate_space(size);
        let item = ui.interact(rect, id, Sense::click());
        item.widget_info(|| WidgetInfo {
            current_text_value: Some(number_of(*self.color)),
            ..WidgetInfo::labeled(Role::ColorWell, true, self.name)
        });
        let (painter, visuals) = (ui.painter(), ui.visuals());
        let round = style::round(ui.ctx(), 9.0);
        let is_open = Popup::is_id_open(ui.ctx(), Popup::default_response_id(&item));
        let lift = if is_open { Lift::Down } else { Lift::of(&item) };
        let ink = style::block(painter, visuals, rect, round, Kind::Plain, lift);
        ring_around(ui, &item, rect, round);
        let middle = pos2(rect.left() + 12.0 + 11.0, rect.center().y);
        let swatch = Rect::from_center_size(middle, Vec2::splat(22.0));
        paint_swatch(ui, swatch, *self.color);
        let at = pos2(swatch.right() + 10.0, rect.center().y);
        let at = Align2::LEFT_CENTER.anchor_size(at, words.size());
        painter.galley(at.min, words, ink);
        let before = *self.color;
        let popup = Popup::menu(&item).align(RectAlign::BOTTOM_START).gap(GAP);
        menu::show(
            popup,
            Some(item.id),
            Side::Below,
            GAP,
            |_| {},
            |ui| {
                inside(ui, id.with("open"), self.color);
            },
        );
        *self.color != before
    }
}

fn inside(ui: &mut Ui, id: Id, color: &mut Color32) {
    ui.spacing_mut().item_spacing.y = 10.0;
    let mut open = kept::<Open>(ui.ctx(), id).filter(|open| open.shown == *color);
    let open = open.get_or_insert_with(|| Open {
        shown: *color,
        hsv: Hsv::from(*color),
        typed: number_of(*color),
    });
    if let Some(chosen) = palette(ui, id.with("palette"), *color) {
        (*color, open.hsv) = (chosen, chosen.into());
        open.typed = number_of(chosen);
        keep_open(ui, id, open, chosen);
        ui.close();
        return;
    }
    let mut is_moved = field(ui, id.with("field"), &mut open.hsv);
    is_moved |= hues(ui, id.with("hue"), &mut open.hsv);
    if is_moved {
        *color = open.hsv.into();
        open.typed = number_of(*color);
    }
    let written = Field::new("Number of the color", &mut open.typed)
        .id(id.with("typed"))
        .width(WIDTH)
        .bare()
        .show(ui);
    if written.changed()
        && let Some(written) = read(&open.typed)
    {
        (*color, open.hsv) = (written, written.into());
    }
    if written.lost_focus() {
        open.typed = number_of(*color);
    }
    keep_open(ui, id, open, *color);
}

fn keep_open(ui: &Ui, id: Id, open: &Open, shown: Color32) {
    let open = Open {
        shown,
        ..open.clone()
    };
    keep(ui.ctx(), id, open);
}

/// The hues from left to right, from light to dark, and grays at the top.
fn palette_color(row: usize, column: usize) -> Color32 {
    if row == 0 {
        return Color32::from_gray((255.0 * (1.0 - column as f32 / 9.0)).round() as u8);
    }
    const HUES: [u32; COLUMNS] = [
        0xe62d42, 0xed5b00, 0xe5a50a, 0x7fb52b, 0x3a944a, 0x2190a4, 0x3584e4, 0x5b5bd6, 0x9141ac,
        0xd56199,
    ];
    let [_, r, g, b] = HUES[column].to_be_bytes();
    let hue = Color32::from_rgb(r, g, b);
    match row {
        1 => hue.lerp_to_gamma(Color32::WHITE, 0.55),
        2 => hue.lerp_to_gamma(Color32::WHITE, 0.25),
        3 => hue,
        _ => hue.lerp_to_gamma(Color32::BLACK, 0.4),
    }
}

/// One stop for the Tab key, with the arrow keys from color to color.
fn palette(ui: &mut Ui, id: Id, now: Color32) -> Option<Color32> {
    const ROWS: usize = 5;
    let (_, rect) = ui.allocate_space(vec2(WIDTH, CELL * ROWS as f32));
    let all: Vec<_> = (0..ROWS * COLUMNS)
        .map(|n| palette_color(n / COLUMNS, n % COLUMNS))
        .collect();
    let is = |n: usize| ui.memory(|m| m.has_focus(id.with(n)));
    let mut focused = (0..all.len()).find(|n| is(*n));
    if let Some(at) = focused {
        let (right, down) = arrows(ui, id.with(at));
        let (x, y) = ((at % COLUMNS) as i32 + right, (at / COLUMNS) as i32 + down);
        if (0..COLUMNS as i32).contains(&x) && (0..ROWS as i32).contains(&y) {
            let to = y as usize * COLUMNS + x as usize;
            ui.memory_mut(|m| m.request_focus(id.with(to)));
            // (egui takes the keyboard away from what is no stop)
            focused = Some(to);
        }
    }
    let start = focused
        .or(all.iter().position(|color| *color == now))
        .unwrap_or(0);
    let mut chosen = None;
    for (n, color) in all.into_iter().enumerate() {
        let corner = vec2((n % COLUMNS) as f32, (n / COLUMNS) as f32) * CELL;
        let at = Rect::from_min_size(rect.min + corner, Vec2::splat(CELL));
        let sense = if n == start {
            Sense::click()
        } else {
            Sense::CLICK
        };
        let item = ui.interact(at, id.with(n), sense);
        let name = number_of(color);
        item.widget_info(|| WidgetInfo::selected(Role::RadioButton, true, color == now, &name));
        let size = if item.hovered() { 0.0 } else { 2.0 };
        let shape = at.shrink(1.0 + size);
        paint_swatch(ui, shape, color);
        if color == now {
            // (white or black, whatever can be seen on it)
            let ink = ink_on(color);
            icon::CHECK.paint(ui.painter(), shape, 13.0, ink);
        }
        super::focus_ring(ui, &item, at, style::round(ui.ctx(), 8.0));
        if item.clicked() {
            chosen = Some(color);
        }
        item.tip(name);
    }
    chosen
}

fn ink_on(color: Color32) -> Color32 {
    let [r, g, b, _] = egui::Rgba::from(color).to_array();
    match 0.2126 * r + 0.7152 * g + 0.0722 * b > 0.3 {
        true => Color32::BLACK,
        false => Color32::WHITE,
    }
}

fn paint_swatch(ui: &Ui, rect: Rect, color: Color32) {
    let round = style::round(ui.ctx(), rect.width() * 0.27);
    ui.painter().rect_filled(rect, round, color);
    let edge = Stroke::new(1.0, style::mark(ui.visuals(), 0.4));
    ui.painter()
        .rect_stroke(rect, round, edge, StrokeKind::Inside);
}

/// How far the arrow keys go: to the right, and down.
fn arrows(ui: &Ui, focused: Id) -> (i32, i32) {
    let filter = EventFilter {
        horizontal_arrows: true,
        vertical_arrows: true,
        ..Default::default()
    };
    ui.memory_mut(|m| m.set_focus_lock_filter(focused, filter));
    let count = |key| ui.input(|i| i.num_presses(key)) as i32;
    (
        count(Key::ArrowRight) - count(Key::ArrowLeft),
        count(Key::ArrowDown) - count(Key::ArrowUp),
    )
}

/// Where the pointer pulls, as parts of `rect`.
fn pulled(item: &Response, rect: Rect) -> Option<Vec2> {
    let is_held = item.is_pointer_button_down_on() || item.clicked();
    let at = item.interact_pointer_pos().filter(|_| is_held)?;
    Some(((at - rect.min) / rect.size()).clamp(Vec2::ZERO, Vec2::splat(1.0)))
}

/// From gray to the full color, and from dark to light.
fn field(ui: &mut Ui, id: Id, hsv: &mut Hsv) -> bool {
    const FINE: usize = 12;
    let (_, rect) = ui.allocate_space(vec2(WIDTH, 130.0));
    let item = ui.interact(rect, id, Sense::click_and_drag());
    let value = format!("{:.0}% color, {:.0}% light", hsv.s * 100.0, hsv.v * 100.0);
    item.widget_info(|| WidgetInfo {
        current_text_value: Some(value.clone()),
        ..WidgetInfo::labeled(Role::Slider, true, "How strong and how light")
    });
    let before = (hsv.s, hsv.v);
    if let Some(part) = pulled(&item, rect) {
        (hsv.s, hsv.v) = (part.x, 1.0 - part.y);
    }
    if item.has_focus() {
        let (right, down) = arrows(ui, id);
        hsv.s = (hsv.s + right as f32 * 0.02).clamp(0.0, 1.0);
        hsv.v = (hsv.v - down as f32 * 0.02).clamp(0.0, 1.0);
    }
    let color = |part: Vec2| Hsv::new(hsv.h, part.x, 1.0 - part.y).into();
    surface(ui, rect, [FINE, FINE], color);
    let at = rect.lerp_inside(vec2(hsv.s, 1.0 - hsv.v));
    handle(ui.painter(), at, (*hsv).into());
    ring_around(ui, &item, rect, style::round(ui.ctx(), 6.0));
    before != (hsv.s, hsv.v)
}

fn hues(ui: &mut Ui, id: Id, hsv: &mut Hsv) -> bool {
    let (_, hit) = ui.allocate_space(vec2(WIDTH, 28.0));
    let rect = hit.shrink2(vec2(0.0, 6.0));
    let item = ui.interact(hit, id, Sense::click_and_drag());
    let hue = f64::from(hsv.h * 360.0);
    item.widget_info(|| WidgetInfo::slider(true, hue, "Hue"));
    let before = hsv.h;
    if let Some(part) = pulled(&item, rect) {
        // (the end is the same as the start, and would jump back there)
        hsv.h = part.x.min(0.999);
    }
    if item.has_focus() {
        let (right, down) = arrows(ui, id);
        hsv.h = (hsv.h + (right - down) as f32 * 0.01).clamp(0.0, 0.999);
    }
    surface(ui, rect, [36, 1], |part| Hsv::new(part.x, 1.0, 1.0).into());
    let at = pos2(rect.left() + hsv.h * rect.width(), rect.center().y);
    handle(ui.painter(), at, Hsv::new(hsv.h, 1.0, 1.0).into());
    ring_around(ui, &item, rect, style::round(ui.ctx(), 6.0));
    before != hsv.h
}

/// Colors that go over into each other.
fn surface(ui: &Ui, rect: Rect, [across, down]: [usize; 2], color: impl Fn(Vec2) -> Color32) {
    let mut mesh = Mesh::default();
    for y in 0..=down {
        for x in 0..=across {
            let part = vec2(x as f32 / across as f32, y as f32 / down as f32);
            mesh.colored_vertex(rect.lerp_inside(part), color(part));
            if x < across && y < down {
                let n = (y * (across + 1) + x) as u32;
                let below = n + across as u32 + 1;
                mesh.add_triangle(n, n + 1, below);
                mesh.add_triangle(below, n + 1, below + 1);
            }
        }
    }
    let painter = ui.painter();
    painter.add(Shape::mesh(mesh));
    let edge = Stroke::new(1.0, style::mark(ui.visuals(), 0.4));
    painter.rect_stroke(rect, CornerRadius::ZERO, edge, StrokeKind::Outside);
}

/// It can be seen on every color: white with a dark line around it.
fn handle(painter: &Painter, at: Pos2, color: Color32) {
    painter.circle_filled(at, 9.0, Color32::from_black_alpha(130));
    painter.circle_filled(at, 8.0, Color32::WHITE);
    painter.circle_filled(at, 5.5, color);
}

fn number_of(color: Color32) -> String {
    format!("#{:02X}{:02X}{:02X}", color.r(), color.g(), color.b())
}

/// With or without the sign at the start, and with three or six digits.
fn read(text: &str) -> Option<Color32> {
    let text = text.trim().trim_start_matches('#');
    if !text.chars().all(|sign| sign.is_ascii_hexdigit()) {
        return None;
    }
    let number = u32::from_str_radix(text, 16).ok()?;
    let [_, r, g, b] = number.to_be_bytes();
    match text.len() {
        6 => Some(Color32::from_rgb(r, g, b)),
        3 => {
            let digit = |at: u32| ((number >> at & 0xf) * 17) as u8;
            Some(Color32::from_rgb(digit(8), digit(4), digit(0)))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_color_can_be_written() {
        let blue = Color32::from_rgb(0x35, 0x84, 0xe4);
        for text in ["#3584E4", "3584e4", " #3584e4 "] {
            assert_eq!(read(text), Some(blue));
        }
        assert_eq!(read("#fa0"), Some(Color32::from_rgb(0xff, 0xaa, 0x00)));
        for text in ["", "#35", "blue", "#3584e", "+35844"] {
            assert_eq!(read(text), None, "{text}");
        }
        assert_eq!(read(&number_of(blue)), Some(blue));
    }
}
