//! Only a try, for point 22 in `decisions.md`: a window that people can see through. No desktop can
//! blur two parts of a window in two ways yet, so there is a pretend desktop inside the window.

use crate::blur;
use crate::style;
use egui::{
    Align2, Color32, Context, CornerRadius, FontId, Id, Mesh, Painter, Rect, Shape, Ui, Visuals,
    pos2, vec2,
};
use std::f32::consts::TAU;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Glass {
    #[default]
    Solid,
    Sidebar,
    /// The bars are solid. The sidebar is one pane of glass, and the page is two.
    Capsule,
}

fn id() -> Id {
    Id::unique("kit-try-glass")
}

pub fn glass(ctx: &Context) -> Glass {
    ctx.data(|d| d.get_temp(id())).unwrap_or_default()
}

pub fn set_glass(ctx: &Context, glass: Glass) {
    ctx.data_mut(|d| d.insert_temp(id(), glass));
}

/// How much of it is its own color, and how far it blurs.
const ONE_PANE: (f32, f32) = (0.70, 8.0);
const TWO_PANES: (f32, f32) = (0.86, 22.0);

/// Where a part of the window is. The next frame needs it.
pub(crate) fn is_at(ui: &Ui, name: &str) {
    let now = (ui.ctx().cumulative_pass_nr(), ui.max_rect());
    (ui.ctx()).data_mut(|d| d.insert_temp(id().with(name), now));
}

pub(crate) fn window(ui: &Ui, corner: f32) {
    let (painter, visuals, whole) = (ui.painter(), ui.visuals(), ui.max_rect());
    let glass = glass(ui.ctx());
    if glass == Glass::Solid {
        return style::window(painter, visuals, whole, corner);
    }
    let rect = |name: &str| {
        let (at, rect) = (ui.ctx()).data(|d| d.get_temp::<(u64, Rect)>(id().with(name)))?;
        // (the part may be gone by now)
        (at + 1 >= ui.ctx().cumulative_pass_nr()).then_some(rect)
    };
    let top = ["kit-header", "kit-menu-bar", "kit-second", "kit-own"].map(rect);
    let top = (top.iter().flatten()).fold(whole.top(), |most, rect| most.max(rect.bottom()));
    let bottom = rect("kit-bottom").map_or(whole.bottom(), |rect| rect.top());
    let middle = Rect::from_x_y_ranges(whole.x_range(), top..=bottom);
    let bar = rect("kit-sidebar").map(|rect| rect.intersect(middle));
    let side = bar.filter(|rect| rect.is_positive());
    let page = match side {
        Some(side) if side.left() > whole.left() + 1.0 => middle.with_max_x(side.left()),
        Some(side) => middle.with_min_x(side.right()),
        None => middle,
    };
    let clipped = painter.with_clip_rect(middle);
    pretend(&clipped, whole);
    let color = visuals.window_fill;
    let pane = |rect: Rect, (own, wide): (f32, f32)| {
        match blur::pane(painter, rect, color, own, wide) {
            Some(shapes) => painter.extend(shapes),
            None => {
                painter.rect_filled(rect, 0.0, color);
            }
        };
    };
    if let Some(side) = side {
        pane(side, ONE_PANE);
    }
    match glass {
        Glass::Capsule => pane(page, TWO_PANES),
        _ => {
            let clipped = painter.with_clip_rect(page);
            style::window(&clipped, visuals, whole, 0.0);
        }
    }
    let radius = corner as u8;
    let (lid, base) = (
        CornerRadius {
            nw: radius,
            ne: radius,
            ..Default::default()
        },
        CornerRadius {
            sw: radius,
            se: radius,
            ..Default::default()
        },
    );
    style::window(painter, visuals, whole.with_max_y(top), lid);
    if bottom < whole.bottom() {
        let color = if visuals.dark_mode {
            Color32::from_rgb(0x1c, 0x1f, 0x25)
        } else {
            color
        };
        painter.rect_filled(whole.with_min_y(bottom), base, color);
    }
}

/// What is behind a page that isn't as large as the window, such as in the overview of the tabs: the
/// same glass as behind the page itself.
pub(crate) fn page(ui: &Ui, visuals: &Visuals, rect: Rect, round: CornerRadius) -> Shape {
    let (own, _) = TWO_PANES;
    let pane = || blur::again(ui.painter(), rect, round, visuals.window_fill, own);
    let has_glass = glass(ui.ctx()) == Glass::Capsule;
    (has_glass.then(pane).flatten())
        .unwrap_or_else(|| style::window_shape(ui.painter(), visuals, rect, round))
}

/// What is behind the overview of the tabs. Only the pages in it are glass.
pub(crate) fn below_overview(ui: &Ui) {
    if glass(ui.ctx()) == Glass::Capsule {
        let (rect, visuals) = (ui.max_rect(), ui.visuals());
        let color = match visuals.dark_mode {
            true => Color32::from_rgb(0x12, 0x14, 0x19),
            false => Color32::from_rgb(0xd3, 0xd6, 0xdd),
        };
        ui.painter().rect_filled(rect, 0.0, color);
    }
}

/// A desktop with a picture and two windows, one light and one dark.
fn pretend(painter: &Painter, rect: Rect) {
    let rgb = Color32::from_rgb;
    let at = |x: f32, y: f32| rect.min + rect.size() * vec2(x, y);
    let mut sky = Mesh::default();
    for (n, color) in [
        rgb(0x2b, 0x1e, 0x6b),
        rgb(0xd1, 0x3f, 0x7c),
        rgb(0xff, 0xb3, 0x4d),
    ]
    .into_iter()
    .enumerate()
    {
        let y = n as f32 / 2.0;
        sky.colored_vertex(at(0.0, y), color);
        sky.colored_vertex(at(1.0, y), color);
    }
    for n in [0, 2] {
        sky.add_triangle(n, n + 1, n + 2);
        sky.add_triangle(n + 1, n + 2, n + 3);
    }
    painter.add(Shape::mesh(sky));
    painter.circle_filled(at(0.1, 0.42), 46.0, rgb(0xff, 0xe2, 0x8a));
    for (high, wave, color) in [
        (0.66, 1.3, rgb(0x5d, 0x2d, 0x84)),
        (0.78, 2.1, rgb(0x1f, 0x6f, 0x8b)),
        (0.88, 1.7, rgb(0x0f, 0x3d, 0x3e)),
    ] {
        for n in 0..60 {
            let (from, to) = (n as f32 / 60.0, (n + 1) as f32 / 60.0);
            let y = high + 0.05 * (from * TAU * wave).sin();
            painter.rect_filled(Rect::from_min_max(at(from, y), at(to, 1.0)), 0.0, color);
        }
    }
    let window = |from, to, back: Color32, ink: Color32, words: &str| {
        let rect = Rect::from_min_max(from, to);
        painter.rect_filled(rect, 10.0, back);
        let clipped = painter.with_clip_rect(rect.intersect(painter.clip_rect()));
        for n in 0..40 {
            let at = pos2(rect.left() + 18.0, rect.top() + 24.0 + 24.0 * n as f32);
            clipped.text(
                at,
                Align2::LEFT_CENTER,
                words,
                FontId::proportional(16.0),
                ink,
            );
        }
    };
    let words = "The quick brown fox jumps over the lazy dog, and the dog sleeps on.";
    window(
        at(0.13, 0.5),
        at(0.5, 1.2),
        rgb(0xfa, 0xfa, 0xfa),
        rgb(0x22, 0x22, 0x22),
        words,
    );
    window(
        at(0.62, 0.1),
        at(0.93, 0.62),
        rgb(0x10, 0x14, 0x1c),
        rgb(0x7d, 0xe0, 0x9a),
        words,
    );
}
