//! What the title bar of a desktop does otherwise: moving and resizing the window, its buttons and
//! its menu.

// The parts that hand a pull to the desktop are from Filespace
// (https://github.com/workspace-desktop/filespace, commit 62f173e), Apache-2.0. Changed for this
// crate.

use crate::icon::{self, Icon};
use crate::look::{cut, has_gap, look};
use crate::menu::{self, Command, Item};
use crate::style::{self, mark, ring};
use crate::tip::Tip;
use egui::viewport::ResizeDirection as D;
use egui::{
    Context, CursorIcon, Event, Id, PointerButton, RawInput, Rect, Response, Role, Sense,
    StrokeKind, Ui, ViewportCommand, WidgetInfo, pos2, vec2,
};

/// On which side of the header bar the window buttons are. The whole bar is mirrored with them.
/// (H18)
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Side {
    Left,
    #[default]
    Right,
}

/// How wide each window button is.
pub(crate) const CONTROL: f32 = 34.0;
/// Within this distance, the edge of the window resizes it. (S9)
pub(crate) const EDGE: f32 = 8.0;
/// At the top, the buttons of the header bar need some of that.
const TOP_EDGE: f32 = 6.0;
/// So far from a corner, an edge resizes in both directions.
const CORNER: f32 = 24.0;

fn is_maximized(ctx: &Context) -> bool {
    ctx.input(|i| i.viewport().maximized.unwrap_or(false))
}

/// Maximized or on the full screen: then nothing can be resized.
pub(crate) fn fills_screen(ctx: &Context) -> bool {
    is_maximized(ctx) || ctx.input(|i| i.viewport().fullscreen.unwrap_or(false))
}

/// Whether its corners and its outline can be seen. Workspace can leave a gap around a maximized
/// window.
fn has_outline(ctx: &Context) -> bool {
    // (it can also put a window on the full screen without telling the app, which is then maximized)
    let touches = ctx.input(|i| {
        let (window, screen) = (i.content_rect().size(), i.viewport().monitor_size);
        i.viewport().fullscreen.unwrap_or(false)
            || screen.is_some_and(|screen| window.x > screen.x - 1.0 || window.y > screen.y - 1.0)
    });
    !fills_screen(ctx) || has_gap(ctx) && !touches
}

fn is_see_through() -> Id {
    Id::unique("kit-is-see-through")
}

/// Whether the corners of the window can show what is behind it.
pub(crate) fn set_see_through(ctx: &Context, is_it: bool) {
    ctx.data_mut(|d| d.insert_temp(is_see_through(), is_it));
}

/// The radius of the corners of the window, as they are seen.
pub(crate) fn corner(ctx: &Context) -> f32 {
    if !has_outline(ctx) {
        return 0.0;
    }
    let own = match ctx.data(|d| d.get_temp(is_see_through())) {
        Some(true) => look(ctx).corners,
        _ => 0.0,
    };
    own.max(cut(ctx))
}

fn is_grabbed() -> Id {
    Id::unique("kit-is-grabbed")
}

/// Hand what the pointer does to the desktop, which moves or resizes the window from then on. The
/// desktop also keeps the release of the button, see [`release_after_grab`].
fn hand_over(item: &Response, command: ViewportCommand) {
    let ctx = &item.ctx;
    let is_over = ctx.data(|d| d.get_temp::<bool>(is_grabbed())).is_some();
    if !item.dragged_by(PointerButton::Primary) || is_over {
        return;
    }
    ctx.send_viewport_cmd(command);
    ctx.data_mut(|d| d.insert_temp(is_grabbed(), true));
    ctx.request_repaint();
}

/// For egui, the button would stay down after that.
pub(crate) fn release_after_grab(ctx: &Context, raw: &mut RawInput) {
    if ctx
        .data_mut(|d| d.remove_temp::<bool>(is_grabbed()))
        .is_none()
    {
        return;
    }
    let (pos, modifiers) = ctx.input(|i| (i.pointer.latest_pos(), i.modifiers));
    raw.events.push(Event::PointerButton {
        pos: pos.unwrap_or_default(),
        button: PointerButton::Primary,
        pressed: false,
        modifiers,
    });
}

/// Pulling on this moves the window. A click still does what it did. (H10)
pub(crate) fn moves_window(item: &Response) {
    hand_over(item, ViewportCommand::StartDrag);
}

fn toggle_maximized(ctx: &Context) {
    ctx.send_viewport_cmd(ViewportCommand::Maximized(!is_maximized(ctx)));
}

/// A free part of the header bar. (H9, H11)
pub(crate) fn grab_area(item: &Response) {
    moves_window(item);
    if item.double_clicked() {
        toggle_maximized(&item.ctx);
    }
}

/// The outline of the window, and its edges, which resize it. Comes last, as it is above all else.
pub(crate) fn edges(ui: &mut Ui) {
    let ctx = ui.ctx().clone();
    if !has_outline(&ctx) {
        return;
    }
    let window = ctx.content_rect();
    // The window in front has a stronger outline. (C7)
    let has_focus = ctx.input(|i| i.viewport().focused.unwrap_or(true));
    let (width, part) = if has_focus { (1.5, 0.45) } else { (1.0, 0.25) };
    let outline = egui::Stroke::new(width, mark(ui.visuals(), part));
    ui.painter()
        .rect_stroke(window, corner(&ctx), outline, StrokeKind::Inside);
    if fills_screen(&ctx) {
        return;
    }
    let (e, c) = (EDGE, CORNER);
    let (l, t, r, b) = (window.left(), window.top(), window.right(), window.bottom());
    // (each corner is two strips, so that it covers nothing in the window)
    let zones = [
        (D::North, [l + c, t, r - c, t + TOP_EDGE]),
        (D::South, [l + c, b - e, r - c, b]),
        (D::West, [l, t + c, l + e, b - c]),
        (D::East, [r - e, t + c, r, b - c]),
        (D::NorthWest, [l, t, l + c, t + TOP_EDGE]),
        (D::NorthWest, [l, t, l + e, t + c]),
        (D::NorthEast, [r - c, t, r, t + TOP_EDGE]),
        (D::NorthEast, [r - e, t, r, t + c]),
        (D::SouthWest, [l, b - e, l + c, b]),
        (D::SouthWest, [l, b - c, l + e, b]),
        (D::SouthEast, [r - c, b - e, r, b]),
        (D::SouthEast, [r - e, b - c, r, b]),
    ];
    for (n, (direction, [l, t, r, b])) in zones.into_iter().enumerate() {
        let cursor = match direction {
            D::North => CursorIcon::ResizeNorth,
            D::South => CursorIcon::ResizeSouth,
            D::West => CursorIcon::ResizeWest,
            D::East => CursorIcon::ResizeEast,
            D::NorthWest => CursorIcon::ResizeNorthWest,
            D::NorthEast => CursorIcon::ResizeNorthEast,
            D::SouthWest => CursorIcon::ResizeSouthWest,
            D::SouthEast => CursorIcon::ResizeSouthEast,
        };
        let zone = Rect::from_min_max(pos2(l, t), pos2(r, b));
        let id = Id::unique(("kit-edge", n));
        // (not with the Tab key: it can't do anything there)
        let item = ui.interact(zone, id, Sense::DRAG);
        if item.hovered() || item.dragged() {
            ctx.set_cursor_icon(cursor);
        }
        hand_over(&item, ViewportCommand::BeginResize(direction));
    }
}

/// The three window buttons in `rect`. Close is in the corner. Returns what each of them says, for
/// the menu of the window.
pub(crate) fn controls(ui: &Ui, rect: Rect, side: Side) -> Vec<Response> {
    let ctx = ui.ctx().clone();
    let is_maximized = is_maximized(&ctx);
    let (largest, name) = match is_maximized {
        true => (icon::RESTORE, "Restore"),
        false => (icon::MAXIMIZE, "Maximize"),
    };
    let mut all: [(u8, Icon, &str, ViewportCommand); 3] = [
        (
            0,
            icon::MINIMIZE,
            "Minimize",
            ViewportCommand::Minimized(true),
        ),
        (1, largest, name, ViewportCommand::Maximized(!is_maximized)),
        (2, icon::CLOSE, "Close", ViewportCommand::Close),
    ];
    if side == Side::Left {
        // Close, then minimize and maximize. (H19)
        all.rotate_right(1);
    }
    let mut items = Vec::new();
    for (n, (key, icon, name, command)) in all.into_iter().enumerate() {
        // It reacts up to the edge of the window. (H12)
        let corner = rect.min + vec2(n as f32 * CONTROL, 0.0);
        let hit = Rect::from_min_size(corner, vec2(CONTROL, rect.height()));
        let id = Id::unique(("kit-control", key));
        let item = ui.interact(hit, id, Sense::click_and_drag());
        item.widget_info(|| WidgetInfo::labeled(Role::Button, true, name));
        moves_window(&item);
        knob(ui, &item, hit, icon, 13.0, false);
        if item.clicked() {
            ctx.send_viewport_cmd(command);
        }
        items.push(item.tip(name));
    }
    items
}

/// A round button of glass, such as those of the window, in the middle of `hit`.
pub(crate) fn knob(ui: &Ui, item: &Response, hit: Rect, icon: Icon, size: f32, is_open: bool) {
    let part = match (item.is_pointer_button_down_on(), item.hovered()) {
        (true, _) => 0.34,
        (_, true) => 0.24,
        _ if is_open => 0.24,
        _ => 0.12,
    };
    let (painter, visuals) = (ui.painter(), ui.visuals());
    let round = |radius: f32| {
        let shape = Rect::from_center_size(hit.center(), vec2(2.0 * radius, 2.0 * radius));
        (shape, style::round(ui.ctx(), radius))
    };
    let (shape, radius) = round(12.0);
    style::knob(painter, visuals, shape, radius, part);
    icon.paint(painter, hit, size, visuals.text_color());
    if item.has_focus() {
        let (shape, radius) = round(15.0);
        painter.rect_stroke(shape, radius, ring(visuals), StrokeKind::Inside);
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Do {
    Nothing,
    Minimize,
    Maximize,
    Close,
}

/// The menu of the window, for a right click on `bar` or on one of the `items` in it. (H11)
pub(crate) fn window_menu(bar: &Response, items: &[Response]) {
    let ctx = &bar.ctx;
    // egui can't ask the desktop to move or resize a window without a button that is down. So these
    // two only say what works.
    let only_says = |name: &str, icon: Icon, how: &str, more: &str| {
        let entry = Command::new(Do::Nothing, name).icon(icon).says(how);
        Item::from(entry.needs(false, more))
    };
    let (name, largest) = match is_maximized(ctx) {
        true => ("Restore", icon::RESTORE),
        false => ("Maximize", icon::MAXIMIZE),
    };
    let entries = [
        only_says(
            "Move",
            icon::MOVE,
            "Super+drag",
            "Drag the header bar, or hold Super and drag anywhere in the window",
        ),
        only_says(
            "Resize",
            icon::RESIZE,
            "Drag an edge",
            "Drag an edge or a corner of the window",
        ),
        Item::Line,
        Command::new(Do::Minimize, "Minimize")
            .icon(icon::MINIMIZE)
            .into(),
        Command::new(Do::Maximize, name).icon(largest).into(),
        Command::new(Do::Close, "Close").icon(icon::CLOSE).into(),
    ];
    match menu::context_of(bar, items, &entries) {
        Some(Do::Minimize) => ctx.send_viewport_cmd(ViewportCommand::Minimized(true)),
        Some(Do::Maximize) => toggle_maximized(ctx),
        Some(Do::Close) => ctx.send_viewport_cmd(ViewportCommand::Close),
        Some(Do::Nothing) | None => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::look::test_gap;

    #[test]
    fn a_maximized_window_is_only_round_if_there_is_a_gap_around_it() {
        for (gap, maximized, fullscreen, window, is_round) in [
            (false, false, false, 800.0, true),
            (false, true, false, 984.0, false),
            (true, true, false, 984.0, true),
            (true, false, true, 1000.0, false),
            // on the full screen, and only Workspace knows
            (true, true, false, 1000.0, false),
        ] {
            let ctx = Context::default();
            style::install(&ctx);
            set_see_through(&ctx, true);
            test_gap(&ctx, gap);
            let mut raw = RawInput {
                screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(window, window))),
                ..Default::default()
            };
            let info = raw.viewports.entry(egui::ViewportId::ROOT).or_default();
            info.maximized = Some(maximized);
            info.fullscreen = Some(fullscreen);
            info.monitor_size = Some(vec2(1000.0, 1000.0));
            ctx.run_ui(raw, |_| {}).textures_delta.clear();
            let what = (gap, maximized, fullscreen, window);
            assert_eq!(corner(&ctx) > 0.0, is_round, "{what:?}");
        }
    }
}
