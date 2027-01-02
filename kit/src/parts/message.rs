use super::card::icon_of;
use super::{Button, lines, own_id, room, text};
use crate::icon::{self, Icon};
use crate::style::{self, Kind, accent, color, dim};
use egui::{
    Align2, FontId, OpenUrl, Rect, Role, Sense, Stroke, StrokeKind, Ui, WidgetInfo, pos2, vec2,
};

/// Something that is true for the whole page as long as it is there, such as "No connection. You see
/// what was saved last." It is right below the header bar. For what has just happened, use
/// [`super::Notices`]. Returns whether its button was pressed.
pub fn banner(ui: &mut Ui, kind: Kind, words: &str, button: Option<Button>) -> bool {
    const ICON: f32 = 18.0;
    const PADDING: f32 = 14.0;
    let width = room(ui);
    let high = ui.spacing().interact_size.y;
    let icon = icon_of(kind).unwrap_or(icon::PROPERTIES);
    let start = PADDING + ICON + 10.0;
    let end = button.as_ref().map_or(0.0, |it| it.width(ui) + 12.0) + PADDING;
    // (with little room, the button is below the words)
    let is_narrow = width - start - end < 180.0 && button.is_some();
    let for_words = width - start - if is_narrow { PADDING } else { end };
    let galley = lines(ui, words, for_words);
    let of_words = galley.size().y.max(high);
    let below = if is_narrow { high + 6.0 } else { 0.0 };
    let (_, rect) = ui.allocate_space(vec2(width, of_words + below + 12.0));
    let id = own_id(ui, words);
    let item = ui.interact(rect, id, Sense::hover());
    let role = if kind == Kind::Bad {
        Role::Alert
    } else {
        Role::Status
    };
    item.widget_info(|| WidgetInfo::labeled(role, true, words));
    let (painter, visuals) = (ui.painter(), ui.visuals());
    let (color, round) = (color(visuals, kind), style::round(ui.ctx(), 10.0));
    // (gray that only informs stays in the back)
    let (fill, edge) = match kind {
        Kind::Plain => (0.07, 0.25),
        _ => (0.14, 0.6),
    };
    painter.rect_filled(rect, round, color.gamma_multiply(fill));
    let edge = Stroke::new(1.0, color.gamma_multiply(edge));
    painter.rect_stroke(rect, round, edge, StrokeKind::Inside);
    let middle = rect.top() + 6.0 + of_words / 2.0;
    let slot = pos2(rect.left() + PADDING + ICON / 2.0, middle);
    icon.paint(
        painter,
        Rect::from_center_size(slot, vec2(ICON, ICON)),
        ICON,
        color,
    );
    let at = Align2::LEFT_CENTER.anchor_size(pos2(rect.left() + start, middle), galley.size());
    painter.galley(at.min, galley, visuals.text_color());
    let Some(button) = button else {
        return false;
    };
    let most = if is_narrow { for_words } else { f32::INFINITY };
    let size = vec2(button.width(ui).min(most.max(0.0)), high);
    let at = match is_narrow {
        true => pos2(rect.left() + start, rect.bottom() - 6.0 - high),
        false => pos2(rect.right() - PADDING - size.x, middle - high / 2.0),
    };
    let place = egui::UiBuilder::new()
        .max_rect(Rect::from_min_size(at, size))
        .id_salt(id);
    button.show(&mut ui.new_child(place))
}

/// A page with nothing in it says why, and what people can do. (Q5) `words` can be empty. Returns
/// whether its button was pressed.
pub fn empty(ui: &mut Ui, icon: Icon, title: &str, words: &str, button: Option<Button>) -> bool {
    const ICON: f32 = 72.0;
    let width = room(ui);
    let painter = ui.painter().clone();
    let visuals = ui.visuals().clone();
    let title_font = FontId::proportional(19.0);
    let most = width.min(420.0);
    let name = painter.layout(title.into(), title_font, visuals.text_color(), most);
    let all = lines(ui, words, most);
    let high = ui.spacing().interact_size.y;
    let of_button = button.as_ref().map_or(0.0, |_| 18.0 + high);
    let of_words = if words.is_empty() {
        0.0
    } else {
        8.0 + all.size().y
    };
    let needs = ICON + 14.0 + name.size().y + of_words + of_button;
    // (in the middle of the page, a little above the center)
    let free = ui.available_height();
    let free = if free.is_finite() {
        (free - needs).max(0.0)
    } else {
        0.0
    };
    let lift = (free - 32.0).max(0.0) * 0.4;
    let (_, rect) = ui.allocate_space(vec2(width, needs + 32.0 + lift));
    let rect = rect.translate(vec2(0.0, 16.0 + lift));
    let middle = rect.center().x;
    let slot = Rect::from_min_size(pos2(middle - ICON / 2.0, rect.top()), vec2(ICON, ICON));
    icon.paint(&painter, slot, ICON, style::mark(&visuals, 0.4));
    let mut top = slot.bottom() + 14.0;
    for (galley, color, gap) in [
        (name, visuals.text_color(), 8.0),
        (all, dim(&visuals), 18.0),
    ] {
        let size = galley.size();
        painter.galley(pos2(middle - size.x / 2.0, top), galley, color);
        top += if size.x > 0.0 { size.y + gap } else { 10.0 };
    }
    let id = own_id(ui, title);
    let item = ui.interact(rect.with_max_y(top), id, Sense::hover());
    let says = format!("{title}. {words}");
    item.widget_info(|| WidgetInfo::labeled(Role::Status, true, says.trim_end()));
    let Some(button) = button else {
        return false;
    };
    let size = vec2(button.width(ui), high);
    let at = Rect::from_min_size(pos2(middle - size.x / 2.0, top), size);
    let place = egui::UiBuilder::new().max_rect(at).id_salt(id);
    button.show(&mut ui.new_child(place))
}

/// Words that open a page in the browser. The arrow says that it leaves the app.
pub fn link(ui: &mut Ui, words: &str, url: &str) {
    const ICON: f32 = 13.0;
    let galley = text(ui, words);
    let size = vec2(galley.size().x + 4.0 + ICON, galley.size().y.max(20.0));
    let id = own_id(ui, words);
    let (_, rect) = ui.allocate_space(size);
    let item = ui.interact(rect, id, Sense::click());
    item.widget_info(|| WidgetInfo::labeled(Role::Link, true, words));
    let (painter, visuals) = (ui.painter(), ui.visuals());
    // (the accent color can be too weak for text, so the line has it)
    let at = Align2::LEFT_CENTER.anchor_size(rect.left_center(), galley.size());
    let thick = if item.hovered() { 2.0 } else { 1.0 };
    painter.hline(
        at.x_range(),
        at.bottom() - 0.5,
        Stroke::new(thick, accent(visuals)),
    );
    painter.galley(at.min, galley, visuals.text_color());
    let slot = pos2(rect.right() - ICON / 2.0, rect.center().y);
    let slot = Rect::from_center_size(slot, vec2(ICON, ICON));
    icon::OUTSIDE.paint(painter, slot, ICON, accent(visuals));
    super::focus_ring(
        ui,
        &item,
        rect.expand2(vec2(4.0, 2.0)),
        style::round(ui.ctx(), 5.0),
    );
    let item = item.on_hover_cursor(egui::CursorIcon::PointingHand);
    if item.clicked() {
        ui.ctx().open_url(OpenUrl::new_tab(url));
    }
    crate::tip::Tip::tip(item, url);
}
