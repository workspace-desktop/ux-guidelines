//! A window for each menu that the window manager leaves alone, so the keyboard stays where it is.
//! Unlike on Wayland, the program itself finds the place on the screen.

// From Filespace (https://github.com/workspace-desktop/filespace, commit 62f173e), Apache-2.0.
// Changed for this crate.

use super::{Command, Event, Events, Inbox, Key, Picture, Place, Run, Side};
use egui::{MouseWheelUnit, PointerButton, Pos2, Rect, Vec2, pos2, vec2};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::error::Error;
use std::os::fd::AsFd;
use x11rb::connection::{Connection, RequestConnection};
use x11rb::protocol;
use x11rb::protocol::randr::ConnectionExt as _;
use x11rb::protocol::shape::{ConnectionExt as _, SK, SO};
use x11rb::protocol::xinput::{self, ConnectionExt as _};
use x11rb::protocol::xproto::{
    AtomEnum, ChangeWindowAttributesAux, ClipOrdering, Colormap, ColormapAlloc, ConfigureWindowAux,
    ConnectionExt as _, CreateGCAux, CreateWindowAux, EventMask, ImageFormat, NotifyMode, PropMode,
    Rectangle, StackMode, Visualid, Window, WindowClass,
};
use x11rb::rust_connection::RustConnection;
use x11rb::wrapper::ConnectionExt as _;

type Outcome<T> = Result<T, Box<dyn Error>>;

pub fn run(
    window: &winit::window::Window,
    mut inbox: Inbox,
    events: Events,
) -> Result<Run, String> {
    let handle = window.window_handle().map_err(|e| e.to_string())?;
    let parent = match handle.as_raw() {
        RawWindowHandle::Xlib(handle) => handle.window as Window,
        RawWindowHandle::Xcb(handle) => handle.window.get(),
        _ => return Err("not a window of X11 or Wayland".into()),
    };
    let scale = window.scale_factor() as f32;
    let run = move || -> Outcome<()> {
        let mut state = State::new(parent, scale, events)?;
        while let Some(commands) = inbox.take() {
            for command in commands {
                state.obey(command)?;
            }
            // (first, as it can read events)
            state.conn.flush()?;
            while let Some(event) = state.conn.poll_for_event()? {
                state.see(event)?;
            }
            inbox.wait(state.conn.stream().as_fd(), false)?;
        }
        // (the menus go with the connection)
        Ok(())
    };
    Ok(Box::new(move || run().map_err(|e| e.to_string())))
}

/// Whether a program puts the windows together and can show what is behind one.
pub fn shows_through() -> Option<bool> {
    let (conn, screen) = x11rb::connect(None).ok()?;
    let name = format!("_NET_WM_CM_S{screen}");
    let atom = conn.intern_atom(false, name.as_bytes()).ok()?;
    let owner = conn.get_selection_owner(atom.reply().ok()?.atom).ok()?;
    Some(owner.reply().ok()?.owner != x11rb::NONE)
}

struct State {
    conn: RustConnection,
    root: Window,
    parent: Window,
    /// Pixels per point.
    scale: f32,
    /// Where the window was when the menus were opened.
    corner: Vec2,
    look: Look,
    /// In pixels.
    screens: Vec<Rect>,
    menus: Vec<Menu>,
    events: Events,
}

/// What the pixels of a menu are.
struct Look {
    depth: u8,
    visual: Visualid,
    colors: Colormap,
    /// The screen shows what is below a pixel that isn't opaque. That takes a compositor.
    see_through: bool,
}

struct Menu {
    key: Key,
    passive: bool,
    /// On the screen, in pixels.
    rect: Rect,
    /// How much of that takes clicks, from the top.
    height: f32,
    /// Once there is something to show, with the space around the menu in there.
    window: Option<(Window, f32)>,
}

impl State {
    fn new(parent: Window, scale: f32, events: Events) -> Outcome<Self> {
        let (conn, screen) = x11rb::connect(None)?;
        let root = conn.setup().roots[screen].clone();
        let compositor = format!("_NET_WM_CM_S{screen}");
        let compositor = conn.intern_atom(false, compositor.as_bytes())?.reply()?;
        let owner = conn.get_selection_owner(compositor.atom)?.reply()?.owner;
        let mut depths = root.allowed_depths.iter();
        let visual = depths
            .find(|depth| depth.depth == 32 && owner != x11rb::NONE)
            .and_then(|depth| depth.visuals.first());
        let (depth, visual, see_through) = match visual {
            Some(visual) => (32, visual.visual_id, true),
            None if root.root_depth == 24 => (24, root.root_visual, false),
            None => return Err("the screen doesn't have 8 bits per color".into()),
        };
        let colors = conn.generate_id()?;
        conn.create_colormap(ColormapAlloc::NONE, colors, root.root, visual)?;
        let monitors = conn.randr_get_monitors(root.root, true)?.reply()?.monitors;
        let screens = monitors.iter().map(|monitor| {
            let corner = pos2(monitor.x.into(), monitor.y.into());
            Rect::from_min_size(corner, vec2(monitor.width.into(), monitor.height.into()))
        });
        // To see clicks on other windows, which don't always take the keyboard.
        conn.xinput_xi_query_version(2, 2)?.reply()?;
        let presses = xinput::EventMask {
            deviceid: xinput::Device::ALL_MASTER.into(),
            mask: vec![xinput::XIEventMask::RAW_BUTTON_PRESS],
        };
        conn.xinput_xi_select_events(root.root, &[presses])?;
        // To see when the window is moved.
        let moves = ChangeWindowAttributesAux::new().event_mask(EventMask::STRUCTURE_NOTIFY);
        conn.change_window_attributes(parent, &moves)?;
        let corner = corner(&conn, parent, root.root)?;
        Ok(Self {
            look: Look {
                depth,
                visual,
                colors,
                see_through,
            },
            screens: screens.collect(),
            root: root.root,
            conn,
            parent,
            scale,
            corner,
            menus: Vec::new(),
            events,
        })
    }

    fn obey(&mut self, command: Command) -> Outcome<()> {
        match command {
            Command::Open {
                key,
                place,
                passive,
                ..
            } => {
                let rect = self.place(key, place)?;
                self.menus.push(Menu {
                    key,
                    passive,
                    rect,
                    height: rect.height(),
                    window: None,
                });
            }
            Command::Move(key, place) => {
                let rect = self.place(key, place)?;
                if let Some(menu) = self.menus.iter_mut().find(|menu| menu.key == key) {
                    menu.rect = rect;
                }
            }
            Command::Paint(key, picture) => {
                if let Some(at) = self.menus.iter().position(|menu| menu.key == key) {
                    self.paint(at, &picture)?;
                }
            }
            Command::Close(key) => {
                if let Some(at) = self.menus.iter().position(|menu| menu.key == key)
                    && let Some((window, _)) = self.menus.remove(at).window
                {
                    self.conn.destroy_window(window)?;
                }
            }
            Command::End => {}
        }
        Ok(())
    }

    fn place(&self, key: Key, place: Place) -> Outcome<Rect> {
        let corner = self.corner;
        let on_screen = Place {
            beside: (place.beside * self.scale).translate(corner),
            gap: place.gap * self.scale,
            size: (place.size * self.scale).ceil(),
            ..place
        };
        let rect = fit(on_screen, &self.screens);
        let in_window = rect.translate(-corner) / self.scale;
        self.events.push(Event::Placed(key, in_window));
        Ok(rect)
    }

    fn paint(&mut self, at: usize, picture: &Picture) -> Outcome<()> {
        let menu = &self.menus[at];
        let (conn, look) = (&self.conn, &self.look);
        let [width, height] = picture.pixels.map(|side| side as u16);
        let margin = (picture.margin * self.scale).round();
        let corner = menu.rect.min - Vec2::splat(margin);
        let is_new = menu.window.is_none();
        let window = match menu.window {
            Some((window, _)) => window,
            None => {
                let window = conn.generate_id()?;
                let settings = CreateWindowAux::new()
                    .override_redirect(1)
                    .border_pixel(0)
                    .colormap(look.colors)
                    .event_mask(
                        EventMask::BUTTON_PRESS
                            | EventMask::BUTTON_RELEASE
                            | EventMask::POINTER_MOTION
                            | EventMask::ENTER_WINDOW
                            | EventMask::LEAVE_WINDOW,
                    );
                conn.create_window(
                    look.depth,
                    window,
                    self.root,
                    corner.x as i16,
                    corner.y as i16,
                    width,
                    height,
                    0,
                    WindowClass::INPUT_OUTPUT,
                    look.visual,
                    &settings,
                )?;
                self.describe(window, menu.passive)?;
                window
            }
        };
        let moved = ConfigureWindowAux::new()
            .x(corner.x as i32)
            .y(corner.y as i32)
            .width(u32::from(width))
            .height(u32::from(height));
        // As the background, it stays when another window was on it.
        let (pixmap, gc) = (conn.generate_id()?, conn.generate_id()?);
        conn.create_pixmap(look.depth, pixmap, window, width, height)?;
        conn.create_gc(gc, pixmap, &CreateGCAux::new())?;
        let row = usize::from(width) * 4;
        let rows = (conn.maximum_request_bytes().min(1 << 20) - 64) / row;
        for (part, pixels) in picture.bgra.chunks(rows.max(1) * row).enumerate() {
            conn.put_image(
                ImageFormat::Z_PIXMAP,
                pixmap,
                gc,
                width,
                (pixels.len() / row) as u16,
                0,
                (part * rows) as i16,
                0,
                look.depth,
                pixels,
            )?;
        }
        let background = ChangeWindowAttributesAux::new().background_pixmap(pixmap);
        conn.change_window_attributes(window, &background)?;
        conn.free_gc(gc)?;
        conn.free_pixmap(pixmap)?;
        conn.configure_window(window, &moved)?;
        let shape = |kind, rects: &[Rectangle]| {
            conn.shape_rectangles(SO::SET, kind, ClipOrdering::UNSORTED, window, 0, 0, rects)
        };
        if !look.see_through {
            shape(SK::BOUNDING, &solid(&picture.bgra, width))?;
        }
        let height = (picture.height * self.scale).round();
        let inside = Rectangle {
            x: margin as i16,
            y: margin as i16,
            width: menu.rect.width() as u16,
            height: used(menu.rect, height).height() as u16,
        };
        // The shadow is not for clicks.
        let clickable = if menu.passive { vec![] } else { vec![inside] };
        shape(SK::INPUT, &clickable)?;
        conn.clear_area(false, window, 0, 0, 0, 0)?;
        if is_new {
            // (later, the menus that belong to it may be on it)
            let on_top = ConfigureWindowAux::new().stack_mode(StackMode::ABOVE);
            conn.configure_window(window, &on_top)?;
            conn.map_window(window)?;
        }
        (self.menus[at].window, self.menus[at].height) = (Some((window, margin)), height);
        Ok(())
    }

    /// Tell the window manager, or rather the compositor, what this is.
    fn describe(&self, window: Window, is_tooltip: bool) -> Outcome<()> {
        let atom = |name: &str| -> Outcome<u32> {
            Ok(self.conn.intern_atom(false, name.as_bytes())?.reply()?.atom)
        };
        let kind = match is_tooltip {
            true => "_NET_WM_WINDOW_TYPE_TOOLTIP",
            false => "_NET_WM_WINDOW_TYPE_POPUP_MENU",
        };
        let (replace, window_type) = (PropMode::REPLACE, atom("_NET_WM_WINDOW_TYPE")?);
        self.conn.change_property32(
            replace,
            window,
            window_type,
            AtomEnum::ATOM,
            &[atom(kind)?],
        )?;
        let (transient, of) = (AtomEnum::WM_TRANSIENT_FOR, AtomEnum::WINDOW);
        self.conn
            .change_property32(replace, window, transient, of, &[self.parent])?;
        let class = b"workspace-kit\0workspace-kit\0";
        self.conn
            .change_property8(replace, window, AtomEnum::WM_CLASS, AtomEnum::STRING, class)?;
        Ok(())
    }

    /// The menu in a window, and the place in it that is at these pixels of the window.
    fn on_menu(&self, window: Window, x: i16, y: i16) -> Option<(Key, Pos2)> {
        self.menus.iter().find_map(|menu| {
            let (_, margin) = menu.window.filter(|(own, _)| *own == window)?;
            let at = (vec2(x.into(), y.into()) - Vec2::splat(margin)) / self.scale;
            Some((menu.key, at.to_pos2()))
        })
    }

    fn see(&mut self, event: protocol::Event) -> Outcome<()> {
        use protocol::Event as From;
        match event {
            From::EnterNotify(event) => {
                self.point(event.event, event.event_x, event.event_y);
            }
            From::MotionNotify(event) => {
                self.point(event.event, event.event_x, event.event_y);
            }
            From::LeaveNotify(event) if event.mode == NotifyMode::NORMAL => {
                if let Some((key, _)) = self.on_menu(event.event, 0, 0) {
                    self.events.push(Event::PointerLeft(key));
                }
            }
            From::ButtonPress(event) => {
                self.point(event.event, event.event_x, event.event_y);
                let turned = match event.detail {
                    4 => vec2(0.0, 1.0),
                    5 => vec2(0.0, -1.0),
                    6 => vec2(1.0, 0.0),
                    7 => vec2(-1.0, 0.0),
                    _ => Vec2::ZERO,
                };
                if turned != Vec2::ZERO {
                    let event = Event::Wheel(MouseWheelUnit::Line, turned);
                    self.events.push(event);
                } else if let Some(button) = button(event.detail) {
                    self.events.push(Event::Button(button, true));
                }
            }
            From::ButtonRelease(event) => {
                self.point(event.event, event.event_x, event.event_y);
                if let Some(button) = button(event.detail) {
                    self.events.push(Event::Button(button, false));
                }
            }
            From::XinputRawButtonPress(event) if !(4..=7).contains(&event.detail) => {
                let pointer = self.conn.query_pointer(self.parent)?.reply()?;
                let window = self.conn.get_geometry(self.parent)?.reply()?;
                // (the middle of the pixel)
                let on_screen = pos2(pointer.root_x.into(), pointer.root_y.into()) + vec2(0.5, 0.5);
                let size = vec2(window.width.into(), window.height.into());
                let in_window = pos2(pointer.win_x.into(), pointer.win_y.into());
                let is_on = |menu: &Menu| used(menu.rect, menu.height).contains(on_screen);
                let is_ours = Rect::from_min_size(Pos2::ZERO, size).contains(in_window)
                    || self.menus.iter().any(is_on);
                if !is_ours {
                    self.events.push(Event::Dismissed);
                }
            }
            From::ConfigureNotify(event)
                if event.window == self.parent
                    && corner(&self.conn, self.parent, self.root)? != self.corner =>
            {
                // (the menus would stay behind)
                self.events.push(Event::Dismissed);
            }
            From::Error(error) => return Err(format!("{error:?}").into()),
            _ => {}
        }
        Ok(())
    }

    fn point(&self, window: Window, x: i16, y: i16) {
        if let Some((key, at)) = self.on_menu(window, x, y) {
            self.events.push(Event::Pointer(key, at));
        }
    }
}

/// The corner of a window on the screen, in pixels.
fn corner(conn: &RustConnection, window: Window, root: Window) -> Outcome<Vec2> {
    let corner = conn.translate_coordinates(window, root, 0, 0)?.reply()?;
    Ok(vec2(corner.dst_x.into(), corner.dst_y.into()))
}

fn button(number: u8) -> Option<PointerButton> {
    Some(match number {
        1 => PointerButton::Primary,
        2 => PointerButton::Middle,
        3 => PointerButton::Secondary,
        8 => PointerButton::Extra1,
        9 => PointerButton::Extra2,
        _ => return None,
    })
}

/// The part of its room that a menu uses if it is this high.
fn used(room: Rect, height: f32) -> Rect {
    room.with_max_y(room.bottom().min(room.top() + height))
}

/// Where a menu goes, on the screen with what it belongs to. As desktops with Wayland do it.
fn fit(place: Place, screens: &[Rect]) -> Rect {
    let Place {
        beside,
        side,
        gap,
        size,
    } = place;
    let distance = |screen: &&Rect| screen.distance_sq_to_pos(beside.center());
    let nearest = |a: &&Rect, b: &&Rect| distance(a).total_cmp(&distance(b));
    let screen = screens.iter().min_by(nearest);
    let screen = screen.copied().unwrap_or(Rect::EVERYTHING);
    // One direction: the usual place, that on the other side, and the nearest that is on the screen.
    let along = |usual: f32, other: f32, size: f32, from: f32, to: f32| {
        let fits = |at: &f32| *at >= from && at + size <= to;
        let turned = [usual, other].into_iter().find(fits);
        turned.unwrap_or(usual.min(to - size).max(from))
    };
    let (left, right) = (beside.left(), beside.right() - size.x);
    let below = (beside.bottom() + gap, beside.top() - gap - size.y);
    let ((x, other_x), (y, other_y)) = match side {
        Side::Below => ((left, right), below),
        Side::BelowEnd => ((right, left), (below.0, below.0)),
        Side::Right => (
            (beside.right() + gap, beside.left() - gap - size.x),
            (beside.top(), beside.top()),
        ),
    };
    let corner = pos2(
        along(x, other_x, size.x, screen.left(), screen.right()),
        along(y, other_y, size.y, screen.top(), screen.bottom()),
    );
    let height = size.y.min(screen.height());
    Rect::from_min_size(corner.round(), vec2(size.x, height))
}

/// Without a compositor: the pixels of the menu, without its shadow and what is around its corners.
fn solid(bgra: &[u8], width: u16) -> Vec<Rectangle> {
    let mut rects: Vec<Rectangle> = Vec::new();
    for (y, row) in bgra.chunks_exact(usize::from(width) * 4).enumerate() {
        let is_solid = |pixel: &[u8]| pixel[3] >= 0xc0;
        let mut pixels = row.chunks_exact(4);
        let Some(from) = pixels.position(is_solid) else {
            continue;
        };
        let to = from + 1 + pixels.rposition(is_solid).map_or(0, |last| last + 1);
        let (x, width) = (from as i16, (to - from) as u16);
        match rects.last_mut() {
            Some(last) if (last.x, last.width) == (x, width) => last.height += 1,
            _ => rects.push(Rectangle {
                x,
                y: y as i16,
                width,
                height: 1,
            }),
        }
    }
    rects
}

#[cfg(test)]
mod tests {
    use super::*;

    const LEFT: Rect = Rect::from_min_max(pos2(0.0, 0.0), pos2(1000.0, 800.0));
    const RIGHT: Rect = Rect::from_min_max(pos2(1000.0, 200.0), pos2(3000.0, 1200.0));

    fn placed(side: Side, beside: [f32; 4], size: [f32; 2]) -> [f32; 4] {
        let [left, top, right, bottom] = beside;
        let place = Place {
            beside: Rect::from_min_max(pos2(left, top), pos2(right, bottom)),
            side,
            gap: if side == Side::Right { 5.0 } else { 0.0 },
            size: size.into(),
        };
        let rect = fit(place, &[LEFT, RIGHT]);
        [rect.left(), rect.top(), rect.right(), rect.bottom()]
    }

    #[test]
    fn a_menu_stays_on_the_screen() {
        let at = |x, y, size| placed(Side::Below, [x, y, x, y], size);
        let size = [300.0, 600.0];
        assert_eq!(at(100.0, 100.0, size), [100.0, 100.0, 400.0, 700.0]);
        // to the left of the pointer, and above it
        assert_eq!(at(900.0, 100.0, size), [600.0, 100.0, 900.0, 700.0]);
        assert_eq!(at(100.0, 700.0, size), [100.0, 100.0, 400.0, 700.0]);
        // moved up, as there is no room on either side
        assert_eq!(at(100.0, 500.0, size), [100.0, 200.0, 400.0, 800.0]);
        // on the screen with the pointer, even if the other one has room
        assert_eq!(at(1010.0, 250.0, size), [1010.0, 250.0, 1310.0, 850.0]);
        assert_eq!(at(2990.0, 1190.0, size), [2690.0, 590.0, 2990.0, 1190.0]);
        // only as high as the screen
        let high = [300.0, 5000.0];
        assert_eq!(at(100.0, 100.0, high), [100.0, 0.0, 400.0, 800.0]);
        assert_eq!(at(1500.0, 700.0, high), [1500.0, 200.0, 1800.0, 1200.0]);
        // at the right end of a button, if there is room
        let at = |left, right| placed(Side::BelowEnd, [left, 10.0, right, 40.0], size);
        assert_eq!(at(500.0, 530.0), [230.0, 40.0, 530.0, 640.0]);
        assert_eq!(at(100.0, 130.0), [100.0, 40.0, 400.0, 640.0]);
        // never above it: with another height it would be below it again
        let low = placed(Side::BelowEnd, [500.0, 700.0, 530.0, 730.0], size);
        assert_eq!(low, [230.0, 200.0, 530.0, 800.0]);
    }

    #[test]
    fn a_click_below_a_menu_is_not_on_it() {
        let room = Rect::from_min_size(pos2(100.0, 200.0), vec2(300.0, 700.0));
        let low = used(room, 550.0);
        assert!(low.contains(pos2(250.0, 740.0)) && !low.contains(pos2(250.0, 760.0)));
        // (the screen has less room than it needs)
        assert_eq!(used(room, 900.0), room);
    }

    #[test]
    fn a_menu_in_a_menu_is_beside_it() {
        let at = |left, top| {
            placed(
                Side::Right,
                [left, top, left + 300.0, top + 40.0],
                [200.0; 2],
            )
        };
        assert_eq!(at(100.0, 100.0), [405.0, 100.0, 605.0, 300.0]);
        assert_eq!(at(600.0, 100.0), [395.0, 100.0, 595.0, 300.0]);
        assert_eq!(at(100.0, 750.0), [405.0, 600.0, 605.0, 800.0]);
    }

    #[test]
    fn only_the_menu_is_solid() {
        // a shadow, and corners that are cut off
        let rows: [[u8; 5]; 4] = [
            [0, 40, 60, 40, 0],
            [40, 90, 255, 90, 40],
            [40, 255, 255, 255, 40],
            [40, 255, 255, 255, 40],
        ];
        let pixels = rows.iter().flatten().flat_map(|alpha| [0, 0, 0, *alpha]);
        let pixels: Vec<u8> = pixels.collect();
        let rects: Vec<_> = solid(&pixels, 5)
            .iter()
            .map(|r| (r.x, r.y, r.width, r.height))
            .collect();
        assert_eq!(rects, [(2, 1, 1, 1), (1, 2, 3, 2)]);
    }
}
