use super::{Field, focus_ring, keep, kept, room, text};
use crate::menu::{Command, Item};
use crate::style::{self, Kind, Lift, dim, veil};
use egui::{
    Align2, Color32, EventFilter, FontId, Id, Key, Rect, Role, ScrollArea, Sense, Stroke, Ui,
    WidgetInfo, pos2, vec2,
};

/// How high a row is, and the cap of a key.
const ROW: f32 = 34.0;
const CAP: f32 = 24.0;

/// All shortcuts of an app, from its menu, with a search. (K8) Show it in a [`super::Dialog`] or on a
/// page. `others` is for what isn't in the menu: what it does, and the keys or the mouse, such as
/// ("Move the window", "Super+drag"). (K9)
pub fn shortcuts<C>(ui: &mut Ui, menu: &[Item<C>], others: &[(&str, &str)]) {
    let filter = ui.scope_id().with("kit-shortcuts");
    let mut typed = kept::<String>(ui.ctx(), filter).unwrap_or_default();
    Field::search("Search", &mut typed).width(room(ui)).show(ui);
    keep(ui.ctx(), filter, typed.clone());
    ui.add_space(6.0);
    let mut groups: Vec<(String, Vec<(String, String)>)> = Vec::new();
    let mut alone = Vec::new();
    for item in menu {
        match item {
            Item::Menu(_, name, items) => {
                let mut all = Vec::new();
                collect(ui, items, &mut all);
                groups.push((name.clone(), all));
            }
            Item::Command(command) => alone.extend(row_of(ui, command)),
            Item::Line => {}
        }
    }
    groups.insert(0, ("General".into(), alone));
    let others = others
        .iter()
        .map(|(name, keys)| (name.to_string(), keys.to_string()));
    groups.push(("Mouse and keyboard".into(), others.collect()));
    let typed = typed.to_lowercase();
    let is_found = |(name, keys): &(String, String)| {
        name.to_lowercase().contains(&typed) || keys.to_lowercase().contains(&typed)
    };
    let mut is_empty = true;
    let most = ui.available_height().clamp(160.0, 420.0);
    let area = ScrollArea::vertical().max_height(most).id_salt(filter);
    // The keyboard can scroll it. (K5)
    let id = filter.with("list");
    let has_focus = ui.memory(|m| m.has_focus(id));
    let shown = area.show(ui, |ui| {
        if has_focus {
            scroll(ui, id);
        }
        ui.set_min_height(most.min(240.0));
        ui.spacing_mut().item_spacing.y = 0.0;
        for (name, rows) in groups {
            let rows: Vec<_> = rows.into_iter().filter(is_found).collect();
            if rows.is_empty() {
                continue;
            }
            if !is_empty {
                ui.add_space(12.0);
            }
            is_empty = false;
            super::heading(ui, &name);
            rows.iter().for_each(|(name, keys)| row(ui, name, keys));
        }
        if is_empty {
            ui.add_space(8.0);
            ui.label("Nothing found");
        }
    });
    let place = shown.inner_rect;
    let list = ui.interact(place, id, Sense::focusable_noninteractive());
    list.widget_info(|| WidgetInfo::labeled(Role::List, true, "Shortcuts"));
    focus_ring(ui, &list, place.expand(3.0), style::round(ui.ctx(), 8.0));
}

/// As far as the keys say, which belong to the list then.
fn scroll(ui: &Ui, id: Id) {
    let arrows = EventFilter {
        vertical_arrows: true,
        ..Default::default()
    };
    ui.memory_mut(|m| m.set_focus_lock_filter(id, arrows));
    let page = ui.clip_rect().height() - ROW;
    let by: f32 = [
        (Key::ArrowDown, ROW),
        (Key::ArrowUp, -ROW),
        (Key::PageDown, page),
        (Key::PageUp, -page),
        (Key::End, 1e6),
        (Key::Home, -1e6),
    ]
    .into_iter()
    .map(|(key, by)| ui.input(|i| i.num_presses(key)) as f32 * by)
    .sum();
    if by != 0.0 {
        let at_once = egui::style::ScrollAnimation::none();
        ui.scroll_with_delta_animation(vec2(0.0, -by), at_once);
    }
}

fn collect<C>(ui: &Ui, items: &[Item<C>], all: &mut Vec<(String, String)>) {
    for item in items {
        match item {
            Item::Command(command) => all.extend(row_of(ui, command)),
            Item::Menu(_, _, items) => collect(ui, items, all),
            Item::Line => {}
        }
    }
}

fn row_of<C>(ui: &Ui, command: &Command<C>) -> Option<(String, String)> {
    let keys = || (command.name.clone(), command.keys_text(ui.ctx()));
    command.has_keys().then(keys)
}

fn row(ui: &mut Ui, name: &str, keys: &str) {
    let (_, rect) = ui.allocate_space(vec2(room(ui), ROW));
    let id: Id = ui.scope_id().with(("shortcut", name, keys));
    let item = ui.interact(rect, id, Sense::hover());
    item.widget_info(|| WidgetInfo::labeled(Role::ListItem, true, format!("{name}, {keys}")));
    let (painter, visuals) = (ui.painter(), ui.visuals());
    painter.hline(
        rect.x_range(),
        rect.bottom() - 0.5,
        Stroke::new(1.0, veil(visuals, 0.1)),
    );
    let caps = width_of_keys(ui, keys);
    let words = super::short(ui, name, rect.width() - caps - 16.0);
    let at = Align2::LEFT_CENTER.anchor_size(rect.left_center(), words.size());
    painter.galley(at.min, words, visuals.text_color());
    let start = pos2(rect.right() - caps - 2.0, rect.center().y - CAP / 2.0);
    paint_keys(ui, start, keys);
}

/// Each key, with a plus between them. The plus can be a key too.
fn parts(keys: &str) -> Vec<&str> {
    let (keys, plus) = match keys.strip_suffix("++").or((keys == "+").then_some("")) {
        Some(keys) => (keys, Some("+")),
        None => (keys, None),
    };
    keys.split('+')
        .filter(|key| !key.is_empty())
        .chain(plus)
        .collect()
}

const BETWEEN: f32 = 14.0;

fn width_of(ui: &Ui, key: &str) -> f32 {
    (text(ui, key).size().x + 14.0).max(CAP)
}

fn width_of_keys(ui: &Ui, keys: &str) -> f32 {
    let parts = parts(keys);
    let gaps = parts.len().saturating_sub(1) as f32 * BETWEEN;
    parts.iter().map(|key| width_of(ui, key)).sum::<f32>() + gaps
}

fn paint_keys(ui: &Ui, start: egui::Pos2, keys: &str) {
    let (painter, visuals) = (ui.painter(), ui.visuals());
    let mut x = start.x;
    for (n, key) in parts(keys).into_iter().enumerate() {
        if n > 0 {
            let at = pos2(x + BETWEEN / 2.0, start.y + CAP / 2.0);
            let font = FontId::proportional(12.0);
            painter.text(at, Align2::CENTER_CENTER, "+", font, dim(visuals));
            x += BETWEEN;
        }
        let words = text(ui, key);
        let rect = Rect::from_min_size(pos2(x, start.y), vec2(width_of(ui, key), CAP));
        let round = style::round(ui.ctx(), 6.0);
        let ink: Color32 = style::block(painter, visuals, rect, round, Kind::Plain, Lift::Rest);
        let at = Align2::CENTER_CENTER.anchor_size(rect.center(), words.size());
        painter.galley(at.min, words, ink);
        x = rect.right();
    }
}

#[cfg(test)]
mod tests {
    use super::parts;

    #[test]
    fn the_plus_can_be_a_key_too() {
        assert_eq!(parts("Ctrl+Shift+N"), ["Ctrl", "Shift", "N"]);
        assert_eq!(parts("Ctrl++"), ["Ctrl", "+"]);
        assert_eq!(parts("+"), ["+"]);
        assert_eq!(parts("F2"), ["F2"]);
    }
}
