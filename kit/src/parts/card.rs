use super::text;
use crate::icon;
use crate::style::{self, Kind, veil};
use egui::{
    Align2, FontId, Frame, InnerResponse, Margin, RichText, Role, Sense, Shape, Stroke, StrokeKind,
    Ui, WidgetInfo, pos2, vec2,
};

/// A surface for things that belong together. It is as wide as there is room.
pub fn card<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
    // (its size is only known after what is in it)
    let back = ui.painter().add(Shape::Noop);
    let shown = Frame::NONE.inner_margin(Margin::same(16)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        add(ui)
    });
    let round = style::round(ui.ctx(), 12.0);
    let shape = style::sheet(ui.painter(), ui.visuals(), shown.response.rect, round);
    ui.painter().set(back, shape);
    shown
}

/// The name of a card or of a part of a page.
pub fn heading(ui: &mut Ui, text: &str) {
    let words = RichText::new(text).font(FontId::proportional(16.0));
    let item = ui.add(egui::Label::new(words).selectable(false));
    item.widget_info(|| WidgetInfo::labeled(Role::Heading, true, text));
    ui.add_space(4.0);
}

/// A line between two groups.
pub fn line(ui: &mut Ui) {
    let size = vec2(ui.available_width(), 17.0);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let line = Stroke::new(1.0, veil(ui.visuals(), 0.16));
    ui.painter().hline(rect.x_range(), rect.center().y, line);
}

pub(super) fn icon_of(kind: Kind) -> Option<icon::Icon> {
    match kind {
        Kind::Plain | Kind::Accent => None,
        Kind::Good => Some(icon::GOOD),
        Kind::Warning => Some(icon::WARNING),
        Kind::Bad => Some(icon::BAD),
    }
}

/// A word about something, such as "New" or "3 errors". The colors for good, warning and bad come
/// with an icon. (C1)
pub fn badge(ui: &mut Ui, kind: Kind, words: &str) {
    const ICON: f32 = 14.0;
    let (icon, name) = (icon_of(kind), text(ui, words));
    let before = if icon.is_some() { ICON + 5.0 } else { 0.0 };
    let size = vec2(name.size().x + before + 20.0, 24.0);
    let (rect, item) = ui.allocate_exact_size(size, Sense::hover());
    item.widget_info(|| WidgetInfo::labeled(Role::Label, true, words));
    let (painter, visuals) = (ui.painter(), ui.visuals());
    let round = style::round(ui.ctx(), 12.0);
    let color = style::color(visuals, kind);
    painter.rect_filled(rect, round, color.gamma_multiply(0.16));
    let edge = Stroke::new(1.0, color.gamma_multiply(0.7));
    painter.rect_stroke(rect, round, edge, StrokeKind::Inside);
    if let Some(icon) = icon {
        let slot = egui::Rect::from_min_size(rect.min + vec2(8.0, 0.0), vec2(ICON, rect.height()));
        icon.paint(painter, slot, ICON, color);
    }
    let at = pos2(rect.left() + 10.0 + before, rect.center().y);
    let at = Align2::LEFT_CENTER.anchor_size(at, name.size());
    painter.galley(at.min, name, visuals.text_color());
}
