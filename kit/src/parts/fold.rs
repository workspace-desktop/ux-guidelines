use super::{focus_ring, own_id, room, short};
use crate::icon;
use crate::style::{self, Lift, dim, raised};
use egui::collapsing_header::CollapsingState;
use egui::{Align2, Rect, Role, Sense, Ui, Vec2, WidgetInfo, pos2, vec2};

/// Something that isn't needed all the time, below a name that people can click. `details` says what is
/// in it, so that people don't have to open it to know, such as "3 on". (F4) It stays as the person
/// left it.
pub fn fold<R>(
    ui: &mut Ui,
    name: &str,
    details: &str,
    is_open: bool,
    add: impl FnOnce(&mut Ui) -> R,
) -> Option<R> {
    const ICON: f32 = 16.0;
    let id = own_id(ui, name);
    let mut state = CollapsingState::load_with_default_open(ui.ctx(), id, is_open);
    let (_, rect) = ui.allocate_space(vec2(room(ui), ui.spacing().interact_size.y));
    let item = ui.interact(rect, id.with("head"), Sense::click());
    if item.clicked() {
        state.toggle(ui);
    }
    let is_open = state.is_open();
    item.widget_info(|| WidgetInfo::labeled(Role::DisclosureTriangle, true, name));
    ui.ctx()
        .accesskit_node_builder(item.id, |node| node.set_expanded(is_open));
    let (painter, visuals) = (ui.painter(), ui.visuals());
    let round = style::round(ui.ctx(), 9.0);
    let part = match Lift::of(&item) {
        Lift::Rest => 0.05,
        Lift::Over => 0.12,
        Lift::Down => 0.2,
    };
    painter.add(raised(painter, visuals, rect, round, part));
    focus_ring(ui, &item, rect, round);
    let slot = Rect::from_center_size(
        pos2(rect.left() + 10.0 + ICON / 2.0, rect.center().y),
        Vec2::splat(ICON),
    );
    let mark = if is_open { icon::DOWN } else { icon::MORE };
    mark.paint(painter, slot, ICON, visuals.text_color());
    let start = slot.right() + 8.0;
    let all = rect.right() - 12.0 - start;
    let details = short(ui, details, all * 0.5);
    let words = short(ui, name, all - details.size().x - 12.0);
    let at = Align2::LEFT_CENTER.anchor_size(pos2(start, rect.center().y), words.size());
    painter.galley(at.min, words, visuals.text_color());
    let at = pos2(rect.right() - 12.0, rect.center().y);
    let at = Align2::RIGHT_CENTER.anchor_size(at, details.size());
    painter.galley(at.min, details, dim(visuals));
    let shown = state.show_body_unindented(ui, |ui| {
        ui.add_space(4.0);
        add(ui)
    });
    state.store(ui.ctx());
    shown.map(|shown| shown.inner)
}
