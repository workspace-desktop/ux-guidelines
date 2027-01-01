//! Colors, sizes and the light on surfaces, for light and dark. They are those of the theme
//! "Workspace", the default of the desktop. The kit can't read other themes yet. What the person
//! chose for all apps is in [`crate::look`].

use crate::look::{Look, ROUND, look};
use egui::epaint::{PathShape, PathStroke, RectShape};
use egui::style::ScrollAnimation;
use egui::{
    Color32, ColorImage, Context, CornerRadius, Id, Painter, Rangef, Rect, Response, Shadow, Shape,
    Stroke, StrokeKind, TextureHandle, TextureOptions, Theme, Visuals, pos2, vec2,
};

/// How strong a mark is: a part of the text color over the background.
pub fn mark(visuals: &Visuals, part: f32) -> Color32 {
    visuals
        .window_fill
        .lerp_to_gamma(visuals.text_color(), part)
}

/// For text that says something less important. It can still be read well, with 7:1. (C3)
pub fn dim(visuals: &Visuals) -> Color32 {
    mark(visuals, 0.86)
}

/// For what can't be used now. It can still be read. (C3)
pub fn off(visuals: &Visuals) -> Color32 {
    mark(visuals, 0.68)
}

/// The ring around what has the keyboard focus. (K6) It is a stronger accent color, as it is also on
/// what the pointer makes brighter.
pub fn ring(visuals: &Visuals) -> Stroke {
    let all = [&backs(visuals)[..], &lit_backs(visuals)].concat();
    Stroke::new(2.0, readable(accent(visuals), visuals, &all))
}

/// The same for a text field. Nothing makes that brighter, so the ring has the accent color itself
/// wherever that can be seen.
pub fn field_ring(visuals: &Visuals) -> Stroke {
    Stroke::new(2.0, readable(accent(visuals), visuals, &backs(visuals)))
}

/// The accent color of the desktop, a little stronger if it could hardly be seen here. It is for
/// what is chosen, what is on and what has the keyboard.
pub fn accent(visuals: &Visuals) -> Color32 {
    visuals.hyperlink_color
}

/// How round something in the window is that has this radius with round corners.
pub fn round(ctx: &Context, radius: f32) -> CornerRadius {
    CornerRadius::from(radius * (look(ctx).corners / ROUND).min(1.0))
}

fn contrast(a: Color32, b: Color32) -> f32 {
    let light = |color: Color32| {
        let [r, g, b, _] = egui::Rgba::from(color).to_array();
        0.2126 * r + 0.7152 * g + 0.0722 * b + 0.05
    };
    (light(a) / light(b)).max(light(b) / light(a))
}

/// The backgrounds that the window has somewhere. The header bar is the brightest or the darkest
/// place with text on it.
fn backs(visuals: &Visuals) -> [Color32; 4] {
    let [top, bottom] = window_colors(visuals.dark_mode);
    let bar = top.lerp_to_gamma(visuals.text_color(), 0.1);
    [visuals.window_fill, top, bottom, bar]
}

/// How much stronger the light of [`raised`] is at its bright end than on the whole.
const BRIGHT: f32 = 1.5;

/// What has a focus ring while it is pressed: a button of the header bar or of the bottom bar, and a
/// row of a menu. Each is where all the light on it is strongest. Anything else that is there lies
/// between that and [`backs`].
fn lit_backs(visuals: &Visuals) -> [Color32; 4] {
    let [top, bottom] = window_colors(visuals.dark_mode);
    // (the header bar ends here in the lowest window)
    let below = top.lerp_to_gamma(bottom, 0.12);
    [
        (top, 0.09, 0.24),
        (below, 0.09, 0.24),
        (bottom, 0.05, 0.22),
        (visuals.window_fill, 0.06, 0.24),
    ]
    .map(|(back, bar, button)| {
        let text = visuals.text_color();
        let bar = back.lerp_to_gamma(text, bar * BRIGHT);
        bar.lerp_to_gamma(text, button * BRIGHT)
    })
}

/// The accent color with a contrast of 3:1 to all of `backs`. (C3)
fn readable(color: Color32, visuals: &Visuals, backs: &[Color32]) -> Color32 {
    let steps = (0..=20).map(|n| color.lerp_to_gamma(visuals.text_color(), n as f32 / 20.0));
    let mut good = steps.filter(|color| backs.iter().all(|back| contrast(*color, *back) >= 3.0));
    good.next().unwrap_or(visuals.text_color())
}

/// As much of the accent color as the text on it can take, which needs a contrast of 4.5:1. (C3)
fn behind_text(accent: Color32, visuals: &Visuals) -> Color32 {
    weak_enough(accent, visuals, &backs(visuals))
}

fn weak_enough(accent: Color32, visuals: &Visuals, backs: &[Color32]) -> Color32 {
    let text = visuals.text_color();
    let steps = (1..=8)
        .rev()
        .map(|n| accent.gamma_multiply(n as f32 / 20.0));
    let is_good = |color: &Color32| {
        let mut all = backs.iter().map(|back| contrast(text, back.blend(*color)));
        all.all(|contrast| contrast >= 4.5)
    };
    steps.into_iter().find(is_good).unwrap_or_default()
}

/// Something that is chosen is a piece of glass with an outline in the accent color, in a list as well
/// as in the sidebar and in the row of tabs. (C2) Light falls on it from above, and its color gathers
/// at the bottom.
pub fn chosen(painter: &Painter, visuals: &Visuals, rect: Rect, radius: impl Into<CornerRadius>) {
    let (round, color) = (radius.into(), accent(visuals));
    let tint = behind_text(color, visuals);
    // (dark glass is a little darker than what is behind it, so that its text can be read over a
    // bright window: C3)
    let (base, light, top, bottom) = match visuals.dark_mode {
        true => (Color32::from_black_alpha(90), 36, 80, 80),
        false => (tint.gamma_multiply(0.3), 220, 255, 26),
    };
    painter.rect_filled(rect, round, base);
    painter.add(fading(painter, rect, round, tint, true));
    let light = Color32::from_white_alpha(light);
    painter.add(fading(painter, rect, round, light, false));
    let line = Stroke::new(1.5, color);
    painter.rect_stroke(rect, round, line, StrokeKind::Inside);
    // (inside of the outline)
    let inner = rect.shrink(0.5);
    painter.add(lip(inner, round, Color32::from_white_alpha(top), true));
    painter.add(lip(inner, round, Color32::from_black_alpha(bottom), false));
}

/// The window has the first color at the top. Towards the bottom, it gets closer to the second.
fn window_colors(is_dark: bool) -> [Color32; 2] {
    let rgb = Color32::from_rgb;
    match is_dark {
        true => [rgb(0x25, 0x28, 0x30), rgb(0x10, 0x12, 0x16)],
        false => [rgb(0xfc, 0xfc, 0xfd), rgb(0xde, 0xe0, 0xe5)],
    }
}

fn light_id() -> Id {
    Id::unique("kit-light")
}

/// A rectangle whose color gets weaker from its top to its bottom, or the other way round.
fn fading(painter: &Painter, rect: Rect, round: CornerRadius, color: Color32, up: bool) -> Shape {
    let shape = RectShape::filled(rect, round, color);
    let light = painter
        .ctx()
        .data(|d| d.get_temp::<TextureHandle>(light_id()));
    let (from, to) = if up { (1.0, 0.0) } else { (0.0, 1.0) };
    let uv = Rect::from_min_max(pos2(0.0, from), pos2(1.0, to));
    match light {
        Some(light) => shape.with_texture(light.id(), uv).into(),
        None => shape.into(),
    }
}

/// The shape of something that stands out from what is behind it, as if light came from above.
/// `part` is how strong, as in [`mark`].
pub fn raised(
    painter: &Painter,
    visuals: &Visuals,
    rect: Rect,
    round: impl Into<CornerRadius>,
    part: f32,
) -> Shape {
    // (as strong as the same part of a flat color, on the whole)
    let color = visuals
        .text_color()
        .gamma_multiply((part * BRIGHT).min(1.0));
    fading(painter, rect, round.into(), color, !visuals.dark_mode)
}

/// What something says with its color. It never says it with the color alone. (C1)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Plain,
    /// The accent color.
    Accent,
    Good,
    Warning,
    Bad,
}

/// A color that can be seen on every background of the window. (C3)
pub fn color(visuals: &Visuals, kind: Kind) -> Color32 {
    let rgb = Color32::from_rgb;
    let color = match kind {
        Kind::Plain => return dim(visuals),
        Kind::Accent => return accent(visuals),
        Kind::Good => rgb(0x3f, 0xb9, 0x50),
        Kind::Warning => rgb(0xe0, 0xa0, 0x20),
        Kind::Bad => rgb(0xe5, 0x48, 0x4d),
    };
    readable(color, visuals, &backs(visuals))
}

/// How far something stands out that people can press.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lift {
    Rest,
    /// The pointer is on it.
    Over,
    Down,
}

impl Lift {
    pub fn of(item: &Response) -> Self {
        match (item.is_pointer_button_down_on(), item.hovered()) {
            (true, _) => Self::Down,
            (_, true) => Self::Over,
            _ => Self::Rest,
        }
    }
}

/// The upper and the lower color of a block, and that of the text on it, which has a contrast of
/// 4.5:1 to both. (C3)
fn block_colors(visuals: &Visuals, kind: Kind, lift: Lift) -> [Color32; 3] {
    let text = visuals.text_color();
    if kind == Kind::Plain {
        let [top, bottom] = match (visuals.dark_mode, lift) {
            (true, Lift::Rest) => [0.2, 0.1],
            (true, Lift::Over) => [0.27, 0.16],
            (true, Lift::Down) => [0.08, 0.14],
            // (paper is brighter than what it lies on)
            (false, Lift::Rest) => [-1.0, 0.04],
            (false, Lift::Over) => [0.0, 0.09],
            (false, Lift::Down) => [0.14, 0.09],
        }
        .map(|part| match part < 0.0 {
            true => Color32::WHITE,
            false => mark(visuals, part),
        });
        return [top, bottom, text];
    }
    let color = color(visuals, kind);
    // White looks best, if the color doesn't have to get much darker for it.
    let (ink, to) = match contrast(Color32::WHITE, color) >= 2.4 {
        true => (Color32::WHITE, Color32::BLACK),
        false => (Color32::from_rgb(0x14, 0x14, 0x14), Color32::WHITE),
    };
    let (up, down) = match lift {
        Lift::Rest => (0.1, 0.12),
        Lift::Over => (0.18, 0.04),
        Lift::Down => (0.0, 0.0),
    };
    let steps = (0..=20).map(|n| {
        let color = color.lerp_to_gamma(to, n as f32 / 20.0);
        let top = color.lerp_to_gamma(Color32::WHITE, up);
        [top, color.lerp_to_gamma(Color32::BLACK, down), ink]
    });
    let is_good = |[top, bottom, ink]: &[Color32; 3]| {
        contrast(*ink, *top) >= 4.5 && contrast(*ink, *bottom) >= 4.5
    };
    let mut good = steps.filter(is_good);
    good.next().unwrap_or([to, to, ink])
}

/// Something solid that people can press: light from above, a fine edge and a soft shadow. (C10)
/// Returns the color for what is on it.
pub fn block(
    painter: &Painter,
    visuals: &Visuals,
    rect: Rect,
    round: impl Into<CornerRadius>,
    kind: Kind,
    lift: Lift,
) -> Color32 {
    let round = round.into();
    let [top, bottom, ink] = block_colors(visuals, kind, lift);
    if lift != Lift::Down {
        let dark = if visuals.dark_mode { 110 } else { 45 };
        painter.add(shadow(2, 6, Color32::from_black_alpha(dark)).as_shape(rect, round));
        if kind != Kind::Plain {
            let strength = if lift == Lift::Over { 0.45 } else { 0.25 };
            let glow = color(visuals, kind).gamma_multiply(strength);
            painter.add(shadow(0, 10, glow).as_shape(rect, round));
        }
    }
    painter.rect_filled(rect, round, bottom);
    painter.add(fading(painter, rect, round, top, false));
    let edge = match kind {
        Kind::Plain => mark(visuals, if visuals.dark_mode { 0.3 } else { 0.24 }),
        _ => bottom.lerp_to_gamma(Color32::BLACK, 0.25),
    };
    painter.rect_stroke(rect, round, Stroke::new(1.0, edge), StrokeKind::Inside);
    if lift != Lift::Down {
        // where the light hits the upper edge
        let strength = match (kind, visuals.dark_mode) {
            (Kind::Plain, true) => 40,
            (Kind::Plain, false) => 255,
            _ => 90,
        };
        painter.add(lip(rect, round, Color32::from_white_alpha(strength), true));
        // and where it doesn't
        let dark = if visuals.dark_mode { 70 } else { 14 };
        painter.add(lip(rect, round, Color32::from_black_alpha(dark), false));
    }
    ink
}

fn shadow(down: i8, blur: u8, color: Color32) -> Shadow {
    Shadow {
        offset: [0, down],
        blur,
        spread: 0,
        color,
    }
}

/// A fine line just inside of the upper or the lower edge, where light hits it or doesn't. It goes
/// along round corners, and gets weaker as they turn away from the light.
pub(crate) fn lip(rect: Rect, round: CornerRadius, color: Color32, is_top: bool) -> Shape {
    const STEPS: usize = 8;
    let inner = rect.shrink(1.5);
    let (left, right) = match is_top {
        true => (round.nw, round.ne),
        false => (round.sw, round.se),
    };
    let radius = |corner: u8| (f32::from(corner) - 1.5).clamp(0.0, inner.height() / 2.0);
    let (left, right) = (radius(left), radius(right));
    let radius = left.max(right);
    let edge = if is_top { inner.top() } else { inner.bottom() };
    if radius < 1.0 {
        return Shape::hline(inner.x_range(), edge, Stroke::new(1.0, color));
    }
    // (from the side to the edge)
    let arc = (0..=STEPS).map(|n| {
        let angle = n as f32 / STEPS as f32 * std::f32::consts::FRAC_PI_2;
        vec2(1.0 - angle.cos(), 1.0 - angle.sin())
    });
    let arc: Vec<_> = arc.collect();
    let y = |down: f32| if is_top { edge + down } else { edge - down };
    // (the same point twice has no direction, which egui can't draw)
    let corner = |radius: f32| {
        let from = if radius > 0.0 { 0 } else { STEPS };
        arc[from..].iter().map(move |by| *by * radius)
    };
    let left = corner(left).map(|by| pos2(inner.left() + by.x, y(by.y)));
    let right = corner(right).rev();
    let right = right.map(|by| pos2(inner.right() - by.x, y(by.y)));
    let line = left.chain(right).collect();
    let stroke = PathStroke::new_uv(1.0, move |_, at| {
        color.gamma_multiply((1.0 - (at.y - edge).abs() / radius).clamp(0.0, 1.0))
    });
    PathShape::line(line, stroke).into()
}

/// The chosen one of several tabs: a piece of glass with a little of the accent color in it, and an
/// outline all around. (C2)
pub(crate) fn chip(painter: &Painter, visuals: &Visuals, rect: Rect, round: CornerRadius) {
    let color = accent(visuals);
    let glow = color.gamma_multiply(if visuals.dark_mode { 0.55 } else { 0.35 });
    painter.add(shadow(0, 9, glow).as_shape(rect, round));
    block(painter, visuals, rect, round, Kind::Plain, Lift::Rest);
    let tint = chip_tint(visuals);
    painter.add(fading(painter, rect, round, tint, true));
    painter.rect_stroke(rect, round, Stroke::new(1.5, color), StrokeKind::Inside);
    let light = if visuals.dark_mode { 110 } else { 255 };
    let inner = rect.shrink(1.0);
    painter.add(lip(inner, round, Color32::from_white_alpha(light), true));
}

/// What is on, in a track that lies deeper: it glows in the accent color. `part` is how much.
pub(crate) fn lit_track(
    painter: &Painter,
    visuals: &Visuals,
    rect: Rect,
    round: CornerRadius,
    part: f32,
) {
    let color = accent(visuals);
    let glow = color.gamma_multiply(part * if visuals.dark_mode { 0.5 } else { 0.3 });
    painter.add(shadow(0, 8, glow).as_shape(rect, round));
    painter.rect_filled(rect, round, color.gamma_multiply(part));
    let dark = Color32::from_black_alpha((60.0 * part) as u8);
    painter.add(fading(painter, rect, round, dark, false));
    let light = Color32::from_white_alpha((70.0 * part) as u8);
    painter.add(lip(rect, round, light, false));
}

/// As much of the accent color as the text on a chosen tab can take.
fn chip_tint(visuals: &Visuals) -> Color32 {
    let [top, bottom, _] = block_colors(visuals, Kind::Plain, Lift::Rest);
    weak_enough(accent(visuals), visuals, &[top, bottom])
}

/// A round button of glass that lies on a bar, as the window buttons do.
pub(crate) fn knob(
    painter: &Painter,
    visuals: &Visuals,
    rect: Rect,
    round: CornerRadius,
    part: f32,
) {
    let dark = if visuals.dark_mode { 90 } else { 35 };
    painter.add(shadow(1, 4, Color32::from_black_alpha(dark)).as_shape(rect, round));
    // (or the shadow would be seen through it)
    painter.rect_filled(rect, round, window_colors(visuals.dark_mode)[0]);
    painter.add(raised(painter, visuals, rect, round, part));
    painter.rect_stroke(rect, round, rim(visuals), StrokeKind::Inside);
    let light = if visuals.dark_mode { 60 } else { 255 };
    painter.add(lip(rect, round, Color32::from_white_alpha(light), true));
    let dark = if visuals.dark_mode { 70 } else { 14 };
    painter.add(lip(rect, round, Color32::from_black_alpha(dark), false));
}

/// How strong the edge of a field is.
const EDGE: f32 = 0.55;

/// Something people fill in lies a little deeper than what is around it. Its edge can be seen. (C3)
pub fn hollow(
    painter: &Painter,
    visuals: &Visuals,
    rect: Rect,
    round: impl Into<CornerRadius>,
    edge: Option<Color32>,
) {
    let round = round.into();
    let back = match visuals.dark_mode {
        true => Color32::from_black_alpha(90),
        false => Color32::WHITE,
    };
    painter.rect_filled(rect, round, back);
    let dark = Color32::from_black_alpha(if visuals.dark_mode { 60 } else { 9 });
    painter.add(fading(painter, rect, round, dark, false));
    let edge = edge.unwrap_or(mark(visuals, EDGE));
    painter.rect_stroke(rect, round, Stroke::new(1.0, edge), StrokeKind::Inside);
    // (the upper edge throws a shadow into it)
    let dark = if visuals.dark_mode { 150 } else { 30 };
    painter.add(lip(rect, round, Color32::from_black_alpha(dark), true));
}

/// A surface for things that belong together.
pub(crate) fn sheet(
    painter: &Painter,
    visuals: &Visuals,
    rect: Rect,
    round: impl Into<CornerRadius>,
) -> Shape {
    let round = round.into();
    let (dark, light, edge, top) = match visuals.dark_mode {
        true => (70, Color32::from_white_alpha(17), 0.15, 26),
        false => (28, Color32::from_white_alpha(210), 0.14, 255),
    };
    Shape::Vec(vec![
        shadow(3, 12, Color32::from_black_alpha(dark))
            .as_shape(rect, round)
            .into(),
        // (or the shadow would be seen through it)
        RectShape::filled(rect, round, visuals.window_fill).into(),
        fading(painter, rect, round, light, false),
        lip(rect, round, Color32::from_white_alpha(top), true),
        RectShape::stroke(
            rect,
            round,
            Stroke::new(1.0, veil(visuals, edge)),
            StrokeKind::Inside,
        )
        .into(),
    ])
}

/// How much of a surface is its own color if what is behind it is blurred.
const OWN: f32 = 0.6;

/// How strong the light on such a surface is.
const FLOAT_LIGHT: f32 = 0.05;

fn float_fill(visuals: &Visuals) -> Color32 {
    match visuals.dark_mode {
        true => visuals.window_fill,
        false => Color32::WHITE,
    }
}

/// A surface in front of the window, such as a question. It blurs what is behind it, unless the
/// person doesn't want that.
pub(crate) fn float(
    painter: &Painter,
    visuals: &Visuals,
    rect: Rect,
    round: impl Into<CornerRadius>,
) -> Shape {
    let round = round.into();
    let dark = if visuals.dark_mode { 150 } else { 70 };
    let light = if visuals.dark_mode { 45 } else { 255 };
    let edge = Stroke::new(1.0, mark(visuals, 0.35));
    let fill = float_fill(visuals);
    // (the solid one is below the blurred one, for the frame in which the graphics card fails)
    let solid = RectShape::filled(rect, round, fill).into();
    let (before, back) = match crate::blur::behind(painter, rect, round, fill, OWN) {
        Some([taken, blurred]) => (taken, Shape::Vec(vec![solid, blurred])),
        None => (Shape::Noop, solid),
    };
    Shape::Vec(vec![
        before,
        shadow(8, 28, Color32::from_black_alpha(dark))
            .as_shape(rect, round)
            .into(),
        back,
        raised(painter, visuals, rect, round, FLOAT_LIGHT),
        RectShape::stroke(rect, round, edge, StrokeKind::Inside).into(),
        lip(rect, round, Color32::from_white_alpha(light), true),
    ])
}

/// Whether people see that the keyboard is at `item`. Someone who clicks knows where they are, so the
/// ring only comes with the keys that move it or use what has it. (K6)
pub fn has_ring(item: &egui::Response) -> bool {
    item.has_focus() && item.ctx.data(|d| d.get_temp(keys_id())).unwrap_or(true)
}

fn keys_id() -> Id {
    Id::unique("kit-uses-keys")
}

/// Finds out whether the keyboard or the pointer was used last.
struct Keys;

impl egui::Plugin for Keys {
    fn debug_name(&self) -> &'static str {
        "keys"
    }

    fn on_begin_pass(&mut self, ui: &mut egui::Ui) {
        use egui::{Event, Key};
        let moves = |key: &Key| {
            use Key::*;
            matches!(
                key,
                Tab | ArrowUp
                    | ArrowDown
                    | ArrowLeft
                    | ArrowRight
                    | Home
                    | End
                    | PageUp
                    | PageDown
                    | Enter
                    | Space
                    | Escape
                    | F2
                    | F6
                    | F10
            )
        };
        let uses_keys = |event: &Event| match event {
            Event::Key {
                key, pressed: true, ..
            } if moves(key) => Some(true),
            // (a screen reader moves it, too)
            Event::AccessKitActionRequest(_) => Some(true),
            Event::PointerButton { pressed: true, .. } | Event::Touch { .. } => Some(false),
            _ => None,
        };
        let last = ui.input(|i| i.events.iter().rev().find_map(uses_keys));
        ui.ctx().data_mut(|d| {
            let now = d.get_temp_mut_or(keys_id(), false);
            *now = last.unwrap_or(*now);
        });
    }
}

/// A little of the text color, for lines and surfaces on any background.
pub(crate) fn veil(visuals: &Visuals, part: f32) -> Color32 {
    visuals.text_color().gamma_multiply(part)
}

/// The fine line of light around something raised.
pub fn rim(visuals: &Visuals) -> Stroke {
    Stroke::new(1.0, veil(visuals, 0.16))
}

/// What is behind everything in a window.
pub(crate) fn window(
    painter: &Painter,
    visuals: &Visuals,
    rect: Rect,
    round: impl Into<CornerRadius>,
) {
    painter.add(window_shape(painter, visuals, rect, round));
}

pub(crate) fn window_shape(
    painter: &Painter,
    visuals: &Visuals,
    rect: Rect,
    round: impl Into<CornerRadius>,
) -> Shape {
    let round = round.into();
    let [top, bottom] = window_colors(visuals.dark_mode);
    Shape::Vec(vec![
        RectShape::filled(rect, round, bottom).into(),
        fading(painter, rect, round, top, false),
    ])
}

pub(crate) fn install(ctx: &Context) {
    crate::icon::install(ctx);
    ctx.add_plugin(Keys);
    const STEPS: usize = 64;
    let step = |n: usize| Color32::from_white_alpha((255.0 - 170.0 * n as f32 / 63.0) as u8);
    let light = ColorImage::new([1, STEPS], (0..STEPS).map(step).collect());
    let light = ctx.load_texture("kit-light", light, TextureOptions::LINEAR);
    ctx.data_mut(|d| d.insert_temp(light_id(), light));
    for theme in [Theme::Light, Theme::Dark] {
        ctx.style_mut_of(theme, |style| {
            let v = &mut style.visuals;
            let rgb = Color32::from_rgb;
            let (back, text) = match theme {
                Theme::Light => (rgb(0xf1, 0xf2, 0xf4), rgb(0x17, 0x17, 0x17)),
                Theme::Dark => (rgb(0x1b, 0x1d, 0x23), rgb(0xed, 0xed, 0xed)),
            };
            v.override_text_color = Some(text);
            v.window_fill = back;
            // (the background of the window is already there)
            v.panel_fill = Color32::TRANSPARENT;
            v.window_stroke = Stroke::new(1.0, mark(v, 0.3));
            v.popup_shadow.blur = 18;
            v.popup_shadow.offset = [0, 5];
            // (S1 to S3)
            v.widgets.inactive.fg_stroke.color = mark(v, 0.55);
            let scroll = &mut style.spacing.scroll;
            scroll.floating = false;
            scroll.bar_width = 8.0;
            scroll.bar_inner_margin = 2.0;
            scroll.bar_outer_margin = 2.0;
            scroll.handle_min_length = 40.0;
            // (S4)
            style.spacing.interact_size = vec2(34.0, 34.0);
            // (nothing touches what is beside it)
            style.spacing.item_spacing = vec2(10.0, 10.0);
        });
    }
    ctx.options_mut(|options| {
        // A click counts however long the button was down. (S6)
        options.input_options.max_click_duration = f64::INFINITY;
    });
    apply(ctx, &Look::default());
}

/// Put what the person chose into the style.
pub(crate) fn apply(ctx: &Context, look: &Look) {
    for theme in [Theme::Light, Theme::Dark] {
        ctx.style_mut_of(theme, |style| {
            let v = &mut style.visuals;
            let accent = readable(look.accent, v, &backs(v));
            v.hyperlink_color = accent;
            // (egui writes the text that is selected in the color of this stroke)
            v.selection.bg_fill = behind_text(accent, v);
            v.selection.stroke = Stroke::new(1.0, v.text_color());
            v.text_cursor.stroke.color = accent;
            let scale = (look.corners / ROUND).min(1.0);
            v.menu_corner_radius = CornerRadius::from(12.0 * scale);
            let bar = CornerRadius::from(4.0 * scale);
            for widget in [
                &mut v.widgets.noninteractive,
                &mut v.widgets.inactive,
                &mut v.widgets.hovered,
                &mut v.widgets.active,
                &mut v.widgets.open,
            ] {
                widget.corner_radius = bar;
            }
            // (C5)
            style.animation_time = if look.is_calm { 0.0 } else { 0.1 };
            style.scroll_animation = match look.is_calm {
                true => ScrollAnimation::none(),
                false => ScrollAnimation::new(1000.0, Rangef::new(0.1, 0.2)),
            };
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colors_have_the_contrast_of_the_rules() {
        let ctx = Context::default();
        install(&ctx);
        for theme in [Theme::Light, Theme::Dark] {
            let v = &ctx.style_of(theme).visuals;
            for back in backs(v) {
                let text = contrast(dim(v), back);
                assert!(text >= 7.0, "{theme:?}: {text}");
                let dimmed = contrast(off(v), back);
                assert!(dimmed >= 4.5, "{theme:?}: {dimmed}");
                let edge = contrast(mark(v, EDGE), back);
                assert!(edge >= 3.0, "{theme:?}: {edge}");
                let ring = contrast(ring(v).color, back);
                assert!(ring >= 3.0, "{theme:?}: {ring}");
            }
            // the text on the brightest row of a menu, while it is pressed (0.24 there, and a little
            // more at the upper end of the letters)
            let lit = v.window_fill.lerp_to_gamma(v.text_color(), 0.09);
            let lit = lit.lerp_to_gamma(v.text_color(), 0.29);
            let text = contrast(v.text_color(), lit);
            assert!(text >= 4.5, "{theme:?}: {text}");
            // (S3)
            let bar = contrast(v.widgets.inactive.fg_stroke.color, v.extreme_bg_color);
            assert!(bar >= 3.0, "{theme:?}: {bar}");
        }
    }

    #[test]
    fn the_text_on_a_block_can_be_read_with_every_color() {
        let ctx = Context::default();
        install(&ctx);
        let rgb = Color32::from_rgb;
        for accent in [
            rgb(0x3a, 0x94, 0x4a),
            rgb(0x35, 0x84, 0xe4),
            rgb(0xff, 0xff, 0),
            Color32::BLACK,
            Color32::WHITE,
        ] {
            let look = Look {
                accent,
                ..Look::default()
            };
            apply(&ctx, &look);
            for theme in [Theme::Light, Theme::Dark] {
                let v = &ctx.style_of(theme).visuals;
                // a chosen tab
                let tint = chip_tint(v);
                for back in &block_colors(v, Kind::Plain, Lift::Rest)[..2] {
                    let text = contrast(v.text_color(), back.blend(tint));
                    assert!(text >= 4.5, "a tab with {accent:?} in {theme:?}: {text}");
                }
                use Kind::*;
                for kind in [Plain, Accent, Good, Warning, Bad] {
                    for lift in [Lift::Rest, Lift::Over, Lift::Down] {
                        let [top, bottom, ink] = block_colors(v, kind, lift);
                        let least = contrast(ink, top).min(contrast(ink, bottom));
                        assert!(least >= 4.5, "{kind:?} {lift:?} in {theme:?}: {least}");
                    }
                    let is_seen = |back: &Color32| contrast(color(v, kind), *back) >= 3.0;
                    assert!(backs(v).iter().all(is_seen), "{kind:?} in {theme:?}");
                }
            }
        }
    }

    /// What is behind can have any color. None of its parts gets past [`crate::blur::LIMITS`], so gray
    /// at the limit is the worst.
    #[test]
    fn text_on_a_blurred_surface_can_be_read() {
        let ctx = Context::default();
        install(&ctx);
        for (theme, limits) in [Theme::Dark, Theme::Light]
            .into_iter()
            .zip(crate::blur::LIMITS)
        {
            let v = &ctx.style_of(theme).visuals;
            for limit in limits {
                let back = Color32::from_gray((limit * 255.0) as u8);
                let back = back.lerp_to_gamma(float_fill(v), OWN);
                let lit = back.lerp_to_gamma(v.text_color(), FLOAT_LIGHT * BRIGHT);
                for back in [back, lit] {
                    for (name, color, least) in [
                        ("text", v.text_color(), 7.0),
                        ("dim", dim(v), 7.0),
                        ("off", off(v), 4.5),
                        ("red", color(v, Kind::Bad), 3.0),
                        ("yellow", color(v, Kind::Warning), 3.0),
                        ("green", color(v, Kind::Good), 3.0),
                        ("accent", color(v, Kind::Accent), 3.0),
                    ] {
                        let found = contrast(color, back);
                        assert!(found >= least, "{name} in {theme:?} on {back:?}: {found}");
                    }
                }
            }
        }
    }

    #[test]
    fn nothing_moves_if_the_person_wants_that() {
        let ctx = Context::default();
        install(&ctx);
        for is_calm in [false, true] {
            let look = Look {
                is_calm,
                ..Look::default()
            };
            apply(&ctx, &look);
            for theme in [Theme::Light, Theme::Dark] {
                let style = ctx.style_of(theme);
                let longest = style
                    .scroll_animation
                    .duration
                    .max
                    .max(style.animation_time);
                assert!(longest <= if is_calm { 0.0 } else { 0.2 }, "{longest}");
            }
        }
    }

    #[test]
    fn every_accent_color_can_be_seen() {
        let ctx = Context::default();
        install(&ctx);
        let rgb = Color32::from_rgb;
        for color in [
            rgb(0x35, 0x84, 0xe4),
            rgb(0xc8, 0x88, 0x00),
            rgb(0x6f, 0x83, 0x96),
            Color32::BLACK,
            Color32::WHITE,
            rgb(0, 0, 0xff),
            rgb(0xff, 0xff, 0),
        ] {
            apply(
                &ctx,
                &Look {
                    accent: color,
                    ..Look::default()
                },
            );
            for theme in [Theme::Light, Theme::Dark] {
                let v = &ctx.style_of(theme).visuals;
                let is_seen = |back: &Color32| contrast(accent(v), *back) >= 3.0;
                assert!(backs(v).iter().all(is_seen), "{color:?} in {theme:?}");
                let (marked, text) = (v.selection.bg_fill, v.selection.stroke.color);
                let marked = backs(v).map(|back| contrast(text, back.blend(marked)));
                assert!(
                    marked.iter().all(|it| *it >= 4.5),
                    "{color:?} in {theme:?}: {marked:?}"
                );
                let is_seen = |back: &Color32| contrast(ring(v).color, *back) >= 3.0;
                let mut all = backs(v).into_iter().chain(lit_backs(v));
                assert!(all.all(|back| is_seen(&back)), "{color:?} in {theme:?}");
            }
        }
    }
}
