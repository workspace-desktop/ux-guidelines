//! Icons as lines in a square of 18 points, so they need no font and are sharp at every size.

use egui::{Color32, Painter, Pos2, Rect, Shape, Stroke, Vec2, vec2};

/// Lines through these points. An app can make its own.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Icon(pub &'static [&'static [[f32; 2]]]);

pub const BACK: Icon = Icon(&[&[[11.0, 4.0], [6.0, 9.0], [11.0, 14.0]]]);
pub const FORWARD: Icon = Icon(&[&[[7.0, 4.0], [12.0, 9.0], [7.0, 14.0]]]);
pub const UP: Icon = Icon(&[
    &[[9.0, 15.0], [9.0, 4.0]],
    &[[4.0, 8.5], [9.0, 3.5], [14.0, 8.5]],
]);
pub const MENU: Icon = Icon(&[
    &[[3.0, 5.0], [15.0, 5.0]],
    &[[3.0, 9.0], [15.0, 9.0]],
    &[[3.0, 13.0], [15.0, 13.0]],
]);
pub const CHECK: Icon = Icon(&[&[[4.0, 9.0], [8.0, 13.0], [15.0, 5.0]]]);
pub const FOLDER: Icon = Icon(&[&[
    [2.0, 14.0],
    [2.0, 4.0],
    [7.0, 4.0],
    [9.0, 6.0],
    [16.0, 6.0],
    [16.0, 14.0],
    [2.0, 14.0],
]]);
pub const FILE: Icon = Icon(&[&[
    [10.0, 2.0],
    [4.0, 2.0],
    [4.0, 16.0],
    [14.0, 16.0],
    [14.0, 6.0],
    [10.0, 2.0],
    [10.0, 6.0],
    [14.0, 6.0],
]]);
pub const TRASH: Icon = Icon(&[
    &[[3.0, 5.0], [15.0, 5.0]],
    &[[7.0, 5.0], [7.0, 3.0], [11.0, 3.0], [11.0, 5.0]],
    &[[5.0, 5.0], [6.0, 15.0], [12.0, 15.0], [13.0, 5.0]],
]);
pub(crate) const CLOSE: Icon = Icon(&[&[[5.0, 5.0], [13.0, 13.0]], &[[13.0, 5.0], [5.0, 13.0]]]);
pub(crate) const MINIMIZE: Icon = Icon(&[&[[5.0, 9.5], [13.0, 9.5]]]);
pub(crate) const MAXIMIZE: Icon = Icon(&[&[
    [5.0, 5.0],
    [13.0, 5.0],
    [13.0, 13.0],
    [5.0, 13.0],
    [5.0, 5.0],
]]);
pub(crate) const RESTORE: Icon = Icon(&[
    &[
        [4.5, 7.0],
        [11.0, 7.0],
        [11.0, 13.5],
        [4.5, 13.5],
        [4.5, 7.0],
    ],
    &[
        [7.0, 7.0],
        [7.0, 4.5],
        [13.5, 4.5],
        [13.5, 11.0],
        [11.0, 11.0],
    ],
]);
/// The mark of an entry that has a submenu.
pub(crate) const MORE: Icon = Icon(&[&[[7.5, 5.5], [11.0, 9.0], [7.5, 12.5]]]);

impl Icon {
    /// Draw it in the middle of `rect`, this large.
    pub fn paint(self, painter: &Painter, rect: Rect, size: f32, color: Color32) {
        let corner = rect.center() - Vec2::splat(size / 2.0);
        let stroke = Stroke::new(1.5 * size / 18.0, color);
        for line in self.0 {
            let points = line
                .iter()
                .map(|[x, y]| corner + vec2(*x, *y) * size / 18.0);
            painter.add(Shape::line(points.collect::<Vec<Pos2>>(), stroke));
        }
    }
}
