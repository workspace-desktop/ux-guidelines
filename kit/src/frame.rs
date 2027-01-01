//! What the title bar of a desktop does otherwise: moving and resizing the window, its buttons and
//! its menu.

// The parts that hand a pull to the desktop are from Filespace
// (https://github.com/workspace-desktop/filespace, commit 62f173e), Apache-2.0. Changed for this
// crate.

use crate::icon::{self, Icon};
use crate::menu::{self, Command, Item};
use crate::style::{mark, ring};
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
/// Within this distance, the edge of the window resizes it.
const EDGE: f32 = 5.0;
const CORNER: f32 = 10.0;

fn is_maximized(ctx: &Context) -> bool {
    ctx.input(|i| i.viewport().maximized.unwrap_or(false))
}

/// Maximized or on the full screen: then nothing can be resized.
pub(crate) fn fills_screen(ctx: &Context) -> bool {
    is_maximized(ctx) || ctx.input(|i| i.viewport().fullscreen.unwrap_or(false))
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
    if fills_screen(&ctx) {
        return;
    }
    let window = ctx.content_rect();
    // The window in front has a stronger outline. (C7)
    let has_focus = ctx.input(|i| i.viewport().focused.unwrap_or(true));
    let (width, part) = if has_focus { (2.0, 0.55) } else { (1.0, 0.35) };
    let outline = egui::Stroke::new(width, mark(ui.visuals(), part));
    ui.painter()
        .rect_stroke(window, 0.0, outline, StrokeKind::Inside);
    let (e, c) = (EDGE, CORNER);
    let (l, t, r, b) = (window.left(), window.top(), window.right(), window.bottom());
    let zones = [
        (D::North, [l + c, t, r - c, t + e], CursorIcon::ResizeNorth),
        (D::South, [l + c, b - e, r - c, b], CursorIcon::ResizeSouth),
        (D::West, [l, t + c, l + e, b - c], CursorIcon::ResizeWest),
        (D::East, [r - e, t + c, r, b - c], CursorIcon::ResizeEast),
        (
            D::NorthWest,
            [l, t, l + c, t + c],
            CursorIcon::ResizeNorthWest,
        ),
        (
            D::NorthEast,
            [r - c, t, r, t + c],
            CursorIcon::ResizeNorthEast,
        ),
        (
            D::SouthWest,
            [l, b - c, l + c, b],
            CursorIcon::ResizeSouthWest,
        ),
        (
            D::SouthEast,
            [r - c, b - c, r, b],
            CursorIcon::ResizeSouthEast,
        ),
    ];
    for (direction, [l, t, r, b], cursor) in zones {
        let zone = Rect::from_min_max(pos2(l, t), pos2(r, b));
        let id = Id::unique(("kit-edge", direction as u8));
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
        let part = match (item.is_pointer_button_down_on(), item.hovered()) {
            (true, _) => 0.42,
            (_, true) => 0.32,
            _ => 0.2,
        };
        let (painter, visuals) = (ui.painter(), ui.visuals());
        painter.circle_filled(hit.center(), 12.0, mark(visuals, part));
        icon.paint(painter, hit, 15.0, visuals.text_color());
        if item.has_focus() {
            painter.circle_stroke(hit.center(), 14.0, ring(visuals));
        }
        if item.clicked() {
            ctx.send_viewport_cmd(command);
        }
        items.push(item.tip(name));
    }
    items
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
    let only_says = |name: &str, how: &str, more: &str| {
        let entry = Command::new(Do::Nothing, name).says(how);
        Item::from(entry.needs(false, more))
    };
    let name = if is_maximized(ctx) {
        "Restore"
    } else {
        "Maximize"
    };
    let entries = [
        only_says(
            "Move",
            "Super+drag",
            "Drag the header bar, or hold Super and drag anywhere in the window",
        ),
        only_says(
            "Resize",
            "Drag an edge",
            "Drag an edge or a corner of the window",
        ),
        Item::Line,
        Command::new(Do::Minimize, "Minimize").into(),
        Command::new(Do::Maximize, name).into(),
        Command::new(Do::Close, "Close").into(),
    ];
    match menu::context_of(bar, items, &entries) {
        Some(Do::Minimize) => ctx.send_viewport_cmd(ViewportCommand::Minimized(true)),
        Some(Do::Maximize) => toggle_maximized(ctx),
        Some(Do::Close) => ctx.send_viewport_cmd(ViewportCommand::Close),
        Some(Do::Nothing) | None => {}
    }
}
