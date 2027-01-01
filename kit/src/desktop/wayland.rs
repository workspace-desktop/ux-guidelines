//! An `xdg_popup` for each menu, without a grab: so the window keeps the keyboard.

// From Filespace (https://github.com/workspace-desktop/filespace, commit 62f173e), Apache-2.0.
// Changed for this crate.

use super::{Command, Event, Events, Inbox, Key, Picture, Place, Run, Side};
use egui::{MouseWheelUnit, PointerButton, Pos2, Rect, TouchPhase, Vec2, pos2, vec2};
use raw_window_handle::{HasDisplayHandle, RawDisplayHandle};
use smithay_client_toolkit::shell::xdg::{XdgSurface as _, window};
use std::error::Error;
use std::fs::File;
use std::io::ErrorKind;
use std::os::fd::{AsFd, FromRawFd};
use std::os::unix::fs::FileExt;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use wayland_client::backend::{Backend, ObjectId, WaylandError};
use wayland_client::globals::{BindError, GlobalList, GlobalListContents, registry_queue_init};
use wayland_client::protocol::{
    wl_buffer::{self, WlBuffer},
    wl_compositor::WlCompositor,
    wl_pointer::{self, WlPointer},
    wl_region::WlRegion,
    wl_registry::{self, WlRegistry},
    wl_seat::{self, Capability, WlSeat},
    wl_shm::{self, WlShm},
    wl_shm_pool::WlShmPool,
    wl_surface::{self, WlSurface},
    wl_touch::{self, WlTouch},
};
use wayland_client::{Connection, Dispatch, EventQueue, Proxy, QueueHandle, WEnum, delegate_noop};
use wayland_cursor::CursorTheme;
use wayland_protocols::wp::cursor_shape::v1::client::{
    wp_cursor_shape_device_v1::{Shape, WpCursorShapeDeviceV1},
    wp_cursor_shape_manager_v1::WpCursorShapeManagerV1,
};
use wayland_protocols::wp::viewporter::client::{
    wp_viewport::WpViewport, wp_viewporter::WpViewporter,
};
use wayland_protocols::xdg::shell::client::{
    xdg_popup::{self, XdgPopup},
    xdg_positioner::{Anchor, ConstraintAdjustment, Gravity, XdgPositioner},
    xdg_surface::{self, XdgSurface},
    xdg_toplevel::XdgToplevel,
    xdg_wm_base::{self, XdgWmBase},
};
use winit::platform::wayland::WindowExtWayland;

/// The window that the menus belong to.
pub struct Parent {
    conn: Connection,
    surface: XdgSurface,
    /// Where its content is in what the desktop takes for the window: below a title bar that winit
    /// draws.
    content: Vec2,
}

impl Parent {
    pub fn of(window: &winit::window::Window) -> Option<Self> {
        let RawDisplayHandle::Wayland(display) = window.display_handle().ok()?.as_raw() else {
            return None;
        };
        let toplevel = window.xdg_toplevel()?;
        // SAFETY: `display` is winit's live `wl_display`. The thread that uses it ends before the
        // window does (see `super::join_detached`).
        let conn = Connection::from_backend(unsafe {
            Backend::from_foreign_display(display.display.as_ptr().cast())
        });
        // SAFETY: `toplevel` belongs to `window`, which lives for as long as this function runs.
        let id = unsafe { ObjectId::from_ptr(XdgToplevel::interface(), toplevel.as_ptr().cast()) };
        let toplevel = XdgToplevel::from_id(&conn, id.ok()?).ok()?;
        let surface = window::Window::from_xdg_toplevel(&toplevel)?;
        let surface = surface.xdg_surface().clone();
        let scale = window.scale_factor() as f32;
        let (outer, inner) = (window.outer_size(), window.inner_size());
        let around = vec2(
            outer.width as f32 - inner.width as f32,
            outer.height as f32 - inner.height as f32,
        ) / scale;
        let side = around.x / 2.0;
        Some(Self {
            conn,
            surface,
            content: vec2(side, around.y - side).round(),
        })
    }
}

/// What stays from one time to the next. The desktop may always send something to an object that
/// can't be destroyed, such as the registry, and if its queue is gone, that ends the program.
static KEPT: Mutex<Option<Kept>> = Mutex::new(None);

struct Kept {
    globals: GlobalList,
    queue: EventQueue<State>,
    /// None if the desktop doesn't have all that it takes.
    state: Option<State>,
}

pub fn run(parent: Parent, mut inbox: Inbox, events: Events) -> Run {
    Box::new(move || {
        // (this waits for the menus before these to be gone)
        let mut kept = KEPT.lock().map_err(|e| e.to_string())?;
        let kept = match &mut *kept {
            Some(kept) => kept,
            none => {
                std::mem::forget(parent.conn.clone());
                let (globals, queue) =
                    registry_queue_init::<State>(&parent.conn).map_err(|e| e.to_string())?;
                none.insert(Kept {
                    globals,
                    queue,
                    state: None,
                })
            }
        };
        let (globals, queue) = (&kept.globals, &mut kept.queue);
        let state = match &mut kept.state {
            Some(state) => {
                state.shell = bind_shell(globals, &state.queue).map_err(|e| e.to_string())?;
                state
            }
            none => {
                let state = State::new(globals, queue.handle(), &parent, events.clone());
                none.insert(state.map_err(|e| e.to_string())?)
            }
        };
        (state.parent, state.content, state.events) = (parent.surface, parent.content, events);
        let outcome = state.serve(queue, &mut inbox);
        state.end();
        outcome.map_err(|e| e.to_string())
    })
}

/// This one only stays while there are menus: the desktop may ask it for an answer at any time.
fn bind_shell(globals: &GlobalList, queue: &QueueHandle<State>) -> Result<XdgWmBase, BindError> {
    globals.bind(queue, 3..=6, ())
}

struct State {
    conn: Connection,
    queue: QueueHandle<State>,
    parent: XdgSurface,
    content: Vec2,
    compositor: WlCompositor,
    shm: WlShm,
    shell: XdgWmBase,
    viewporter: WpViewporter,
    seat: WlSeat,
    /// What the seat has. It is only listened to while there are menus.
    inputs: Capability,
    pointer: Option<WlPointer>,
    touch: Option<WlTouch>,
    cursor: Cursor,
    /// In the order in which they were opened.
    menus: Vec<Menu>,
    /// The one with the pointer.
    under_pointer: Option<Key>,
    /// The fingers, with the menu that each was put on.
    fingers: Vec<(i32, Key, Pos2)>,
    /// The wheel or the touchpad since the last `frame`: whole steps, and points.
    turned: (Vec2, Vec2),
    events: Events,
}

struct Menu {
    key: Key,
    /// The corner of what it is placed by, seen from the corner of the window's content.
    origin: Vec2,
    surface: WlSurface,
    shell_surface: XdgSurface,
    popup: XdgPopup,
    viewport: WpViewport,
    passive: bool,
    /// Where the desktop has said that it goes, until that is complete.
    configured: Rect,
    /// Until then, it must not show anything.
    is_ready: bool,
    /// Where it is to go once it shows something. (It can't be moved before that.)
    moves_to: Option<Place>,
    margin: f32,
    /// What it keeps free at its left and its right, up to what it is beside. It can't be seen.
    free: f32,
    buffers: Vec<Buffer>,
}

impl State {
    fn new(
        globals: &GlobalList,
        queue: QueueHandle<State>,
        parent: &Parent,
        events: Events,
    ) -> Result<Self, BindError> {
        let shm: WlShm = globals.bind(&queue, 1..=1, ())?;
        Ok(Self {
            compositor: globals.bind(&queue, 4..=4, ())?,
            viewporter: globals.bind(&queue, 1..=1, ())?,
            // (from version 5 on, it says which events belong together)
            seat: globals.bind(&queue, 5..=7, ())?,
            // (last, as it has to be served from then on)
            shell: bind_shell(globals, &queue)?,
            cursor: Cursor {
                shapes: globals.bind(&queue, 1..=1, ()).ok(),
                image: None,
                size: (std::env::var("XCURSOR_SIZE").ok())
                    .and_then(|size| size.parse().ok())
                    .unwrap_or(24),
            },
            conn: parent.conn.clone(),
            parent: parent.surface.clone(),
            content: parent.content,
            queue,
            shm,
            inputs: Capability::empty(),
            pointer: None,
            touch: None,
            menus: Vec::new(),
            under_pointer: None,
            fingers: Vec::new(),
            turned: Default::default(),
            events,
        })
    }

    /// Until there are to be no more menus.
    fn serve(
        &mut self,
        queue: &mut EventQueue<State>,
        inbox: &mut Inbox,
    ) -> Result<(), Box<dyn Error>> {
        queue.dispatch_pending(self)?;
        self.listen();
        while let Some(commands) = inbox.take() {
            for command in commands {
                self.obey(command)?;
            }
            queue.dispatch_pending(self)?;
            let is_full = self.conn.flush().is_err();
            let Some(guard) = queue.prepare_read() else {
                continue;
            };
            let woken = inbox.wait(guard.connection_fd(), is_full)?;
            if woken.by_desktop {
                match guard.read() {
                    Err(WaylandError::Io(e)) if e.kind() == ErrorKind::WouldBlock => {}
                    read => drop(read?),
                }
            }
        }
        Ok(())
    }

    fn listen(&mut self) {
        // (without its mouse, the seat never uses this pointer again, even if there is a new mouse)
        let has = self.inputs;
        if let Some(pointer) = self.pointer.take_if(|_| !has.contains(Capability::Pointer)) {
            pointer.release();
            // (nobody says any more that a button was let go)
            self.events.push(Event::Dismissed);
        }
        if let Some(touch) = self.touch.take_if(|_| !has.contains(Capability::Touch)) {
            touch.release();
            self.events.push(Event::Dismissed);
        }
        if self.inputs.contains(Capability::Pointer) && self.pointer.is_none() {
            self.pointer = Some(self.seat.get_pointer(&self.queue, ()));
        }
        if self.inputs.contains(Capability::Touch) && self.touch.is_none() {
            self.touch = Some(self.seat.get_touch(&self.queue, ()));
        }
    }

    fn end(&mut self) {
        // (the desktop only allows it from the last one to the first)
        for menu in self.menus.drain(..).rev() {
            menu.destroy();
        }
        if let Some(pointer) = self.pointer.take() {
            pointer.release();
        }
        if let Some(touch) = self.touch.take() {
            touch.release();
        }
        self.shell.destroy();
        self.under_pointer = None;
        self.fingers.clear();
        self.turned = Default::default();
        let _ = self.conn.flush();
    }

    fn obey(&mut self, command: Command) -> std::io::Result<()> {
        match command {
            Command::Open {
                key,
                parent,
                place,
                passive,
            } => self.open(key, parent, place, passive),
            Command::Move(key, place) => {
                if let Some(menu) = self.menus.iter_mut().find(|menu| menu.key == key) {
                    menu.moves_to = Some(place);
                }
                self.reposition(key);
            }
            Command::Paint(key, picture) => {
                if let Some(menu) = self.menus.iter_mut().find(|menu| menu.key == key)
                    && menu.is_ready
                {
                    menu.paint(&picture, &self.compositor, &self.shm, &self.queue)?;
                }
                self.reposition(key);
            }
            Command::Close(key) => {
                if let Some(at) = self.menus.iter().position(|menu| menu.key == key) {
                    self.menus.remove(at).destroy();
                    if self.under_pointer == Some(key) {
                        self.under_pointer = None;
                    }
                    // (the desktop may not say any more when they are lifted)
                    let on_it = self.fingers.extract_if(.., |finger| finger.1 == key);
                    for (id, key, at) in on_it {
                        let event = Event::Touch(key, id as u64, TouchPhase::Cancel, at);
                        self.events.push(event);
                    }
                }
            }
            Command::End => {}
        }
        Ok(())
    }

    fn open(&mut self, key: Key, parent: Option<Key>, place: Place, passive: bool) {
        let parent = match parent {
            None => None,
            // (it is only missing if the desktop has closed it)
            Some(key) => match self.menus.iter().find(|menu| menu.key == key) {
                Some(menu) => Some(menu),
                None => return,
            },
        };
        let origin = parent.map_or(-self.content, |menu| menu.configured.min.to_vec2());
        let positioner = self.positioner(place, origin);
        let surface = self.compositor.create_surface(&self.queue, key);
        let shell_surface = self.shell.get_xdg_surface(&surface, &self.queue, key);
        let parent = parent.map_or(&self.parent, |menu| &menu.shell_surface);
        let popup = shell_surface.get_popup(Some(parent), &positioner, &self.queue, key);
        positioner.destroy();
        surface.commit();
        self.menus.push(Menu {
            key,
            origin,
            viewport: self.viewporter.get_viewport(&surface, &self.queue, ()),
            surface,
            shell_surface,
            popup,
            passive,
            configured: Rect::ZERO,
            is_ready: false,
            moves_to: None,
            margin: 0.0,
            free: free(&place),
            buffers: Vec::new(),
        });
    }

    fn reposition(&mut self, key: Key) {
        let is_shown = |menu: &&mut Menu| menu.key == key && !menu.buffers.is_empty();
        if let Some(menu) = self.menus.iter_mut().find(is_shown)
            && let Some(place) = menu.moves_to.take()
        {
            let (popup, origin) = (menu.popup.clone(), menu.origin);
            let positioner = self.positioner(place, origin);
            popup.reposition(&positioner, 0);
            positioner.destroy();
        }
    }

    fn positioner(&self, place: Place, origin: Vec2) -> XdgPositioner {
        let positioner = self.shell.create_positioner(&self.queue, ());
        let size = place.size.ceil().max(Vec2::splat(1.0));
        let width = size.x + 2.0 * free(&place);
        positioner.set_size(width as i32, size.y as i32);
        let beside = place.beside.translate(-origin);
        let (from, to) = (beside.min.round(), beside.max.round());
        let size = (to - from).max(Vec2::splat(1.0));
        positioner.set_anchor_rect(from.x as i32, from.y as i32, size.x as i32, size.y as i32);
        let gap = place.gap.round() as i32;
        match place.side {
            Side::Below => {
                positioner.set_anchor(Anchor::BottomLeft);
                positioner.set_gravity(Gravity::BottomRight);
                positioner.set_offset(0, gap);
            }
            Side::BelowEnd => {
                positioner.set_anchor(Anchor::BottomRight);
                positioner.set_gravity(Gravity::BottomLeft);
                positioner.set_offset(0, gap);
            }
            // (the gap is a part of the menu, see `free`)
            Side::Right => {
                positioner.set_anchor(Anchor::TopRight);
                positioner.set_gravity(Gravity::BottomRight);
            }
        }
        let turn = match place.side {
            Side::Below => ConstraintAdjustment::FlipX | ConstraintAdjustment::FlipY,
            Side::BelowEnd | Side::Right => ConstraintAdjustment::FlipX,
        };
        let shift = ConstraintAdjustment::SlideX | ConstraintAdjustment::SlideY;
        positioner.set_constraint_adjustment(turn | shift | ConstraintAdjustment::ResizeY);
        positioner
    }

    fn menu(&self, surface: &WlSurface) -> Option<&Menu> {
        self.menus.iter().find(|menu| &menu.surface == surface)
    }

    /// A place on a surface, seen from the corner of the menu that is on it.
    fn on_menu(&self, key: Key, x: f64, y: f64) -> Pos2 {
        let menu = self.menus.iter().find(|menu| menu.key == key);
        let margin = menu.map_or(0.0, |menu| menu.margin);
        pos2(x as f32 - margin, y as f32 - margin)
    }
}

impl Menu {
    fn paint(
        &mut self,
        picture: &Picture,
        compositor: &WlCompositor,
        shm: &WlShm,
        queue: &QueueHandle<State>,
    ) -> std::io::Result<()> {
        self.buffers.retain(|buffer| {
            let keep = buffer.pixels == picture.pixels;
            if !keep {
                buffer.buffer.destroy();
            }
            keep
        });
        let is_free = |buffer: &Buffer| buffer.is_free.load(Ordering::Acquire);
        let free = match self.buffers.iter().position(is_free) {
            Some(free) => free,
            None => {
                self.buffers.push(Buffer::new(picture.pixels, shm, queue)?);
                self.buffers.len() - 1
            }
        };
        let buffer = &self.buffers[free];
        buffer.file.write_all_at(&picture.bgra, 0)?;
        buffer.is_free.store(false, Ordering::Release);
        self.margin = picture.margin;
        let (margin, menu) = (picture.margin as i32, picture.menu);
        let (width, height) = (menu.x as i32, menu.y as i32);
        let free = self.free as i32;
        self.shell_surface
            .set_window_geometry(margin - free, margin, width + 2 * free, height);
        // The shadow is not for clicks.
        let region = compositor.create_region(queue, ());
        if !self.passive {
            region.add(margin, margin, width, picture.height as i32);
        }
        self.surface.set_input_region(Some(&region));
        region.destroy();
        self.viewport
            .set_destination(width + 2 * margin, height + 2 * margin);
        self.surface.attach(Some(&buffer.buffer), 0, 0);
        self.surface.damage_buffer(0, 0, i32::MAX, i32::MAX);
        self.surface.commit();
        Ok(())
    }

    fn destroy(self) {
        self.viewport.destroy();
        self.popup.destroy();
        self.shell_surface.destroy();
        self.surface.destroy();
        for buffer in self.buffers {
            buffer.buffer.destroy();
        }
    }
}

/// The gap between a menu and what it is beside is a free part of the menu, at both of its sides. An
/// offset would do for the right side, but if there is no room, some desktops turn the menu around
/// without turning the offset. Then the menu would cover what it belongs to.
fn free(place: &Place) -> f32 {
    match place.side {
        Side::Right => place.gap.round(),
        Side::Below | Side::BelowEnd => 0.0,
    }
}

/// Memory that is shared with the desktop.
struct Buffer {
    buffer: WlBuffer,
    file: File,
    pixels: [u32; 2],
    /// The desktop doesn't read it now.
    is_free: Arc<AtomicBool>,
}

impl Buffer {
    fn new(pixels: [u32; 2], shm: &WlShm, queue: &QueueHandle<State>) -> std::io::Result<Self> {
        // SAFETY: the name is a valid string, and nothing else owns the new descriptor.
        let file = unsafe {
            let fd = libc::memfd_create(c"kit-menu".as_ptr(), libc::MFD_CLOEXEC);
            if fd < 0 {
                return Err(std::io::Error::last_os_error());
            }
            File::from_raw_fd(fd)
        };
        let [width, height] = pixels.map(|side| side as i32);
        let bytes = width * 4 * height;
        file.set_len(bytes as u64)?;
        let is_free = Arc::new(AtomicBool::new(true));
        let pool = shm.create_pool(file.as_fd(), bytes, queue, ());
        let format = wl_shm::Format::Argb8888;
        let user = is_free.clone();
        let buffer = pool.create_buffer(0, width, height, width * 4, format, queue, user);
        pool.destroy();
        Ok(Self {
            buffer,
            file,
            pixels,
            is_free,
        })
    }
}

/// The arrow over the menus. Desktops without `cursor-shape` get a picture of it.
struct Cursor {
    shapes: Option<WpCursorShapeManagerV1>,
    image: Option<(WlSurface, WpViewport, CursorTheme)>,
    /// How large it is on the screen, in points.
    size: u32,
}

impl Cursor {
    fn show(&mut self, pointer: &WlPointer, serial: u32, state: &mut Parts<'_>) {
        if let Some(shapes) = &self.shapes {
            let device: WpCursorShapeDeviceV1 = shapes.get_pointer(pointer, state.queue, ());
            device.set_shape(serial, Shape::Default);
            device.destroy();
            return;
        }
        if self.image.is_none() {
            let theme = std::env::var("XCURSOR_THEME").unwrap_or("default".into());
            // (twice as large, for sharp edges on screens with a high resolution)
            let (shm, size) = (state.shm.clone(), self.size * 2);
            if let Ok(theme) = CursorTheme::load_from_name(state.conn, shm, &theme, size) {
                let surface = state.compositor.create_surface(state.queue, 0);
                let viewport = state.viewporter.get_viewport(&surface, state.queue, ());
                self.image = Some((surface, viewport, theme));
            }
        }
        let Some((surface, viewport, theme)) = &mut self.image else {
            return;
        };
        let name = ["default", "left_ptr"]
            .into_iter()
            .find(|name| theme.get_cursor(name).is_some());
        if let Some(arrow) = name.and_then(|name| theme.get_cursor(name)) {
            let image = &arrow[0];
            let ((x, y), (width, height)) = (image.hotspot(), image.dimensions());
            // (some themes only have small ones)
            let by = if width * 2 > self.size * 3 { 2 } else { 1 };
            let [x, y] = [x, y].map(|at| (at / by) as i32);
            pointer.set_cursor(serial, Some(surface), x, y);
            viewport.set_destination(width.div_ceil(by) as i32, height.div_ceil(by) as i32);
            surface.attach(Some(image), 0, 0);
            surface.damage_buffer(0, 0, i32::MAX, i32::MAX);
            surface.commit();
        }
    }
}

/// What it takes to make a cursor.
struct Parts<'a> {
    conn: &'a Connection,
    queue: &'a QueueHandle<State>,
    compositor: &'a WlCompositor,
    viewporter: &'a WpViewporter,
    shm: &'a WlShm,
}

impl Dispatch<XdgPopup, Key> for State {
    fn event(
        state: &mut Self,
        _: &XdgPopup,
        event: xdg_popup::Event,
        key: &Key,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            xdg_popup::Event::Configure {
                x,
                y,
                width,
                height,
            } => {
                if let Some(menu) = state.menus.iter_mut().find(|menu| menu.key == *key) {
                    let corner = pos2(x as f32, y as f32) + menu.origin;
                    let size = vec2(width as f32, height as f32);
                    let whole = Rect::from_min_size(corner, size);
                    menu.configured = whole.shrink2(vec2(menu.free, 0.0));
                }
            }
            xdg_popup::Event::PopupDone => {
                // (before it had a place, nobody can have closed it)
                let was_shown = |menu: &Menu| menu.key != *key || menu.is_ready;
                state.events.push(match state.menus.iter().all(was_shown) {
                    true => Event::Dismissed,
                    false => Event::Refused(*key),
                });
            }
            _ => {}
        }
    }
}

impl Dispatch<XdgSurface, Key> for State {
    fn event(
        state: &mut Self,
        surface: &XdgSurface,
        event: xdg_surface::Event,
        key: &Key,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let xdg_surface::Event::Configure { serial } = event {
            surface.ack_configure(serial);
            if let Some(menu) = state.menus.iter_mut().find(|menu| menu.key == *key) {
                menu.is_ready = true;
                state.events.push(Event::Placed(*key, menu.configured));
            }
        }
    }
}

impl Dispatch<XdgWmBase, ()> for State {
    fn event(
        _: &mut Self,
        shell: &XdgWmBase,
        event: xdg_wm_base::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let xdg_wm_base::Event::Ping { serial } = event {
            shell.pong(serial);
        }
    }
}

impl Dispatch<WlSeat, ()> for State {
    fn event(
        state: &mut Self,
        _: &WlSeat,
        event: wl_seat::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let wl_seat::Event::Capabilities {
            capabilities: WEnum::Value(has),
        } = event
        {
            state.inputs = has;
            state.listen();
        }
    }
}

impl Dispatch<WlPointer, ()> for State {
    fn event(
        state: &mut Self,
        pointer: &WlPointer,
        event: wl_pointer::Event,
        _: &(),
        conn: &Connection,
        queue: &QueueHandle<Self>,
    ) {
        // (all surfaces of the program get their events here, also the window)
        match event {
            wl_pointer::Event::Enter {
                serial,
                surface,
                surface_x,
                surface_y,
            } => {
                state.under_pointer = state.menu(&surface).map(|menu| menu.key);
                if let Some(key) = state.under_pointer {
                    let mut parts = Parts {
                        conn,
                        queue,
                        compositor: &state.compositor,
                        viewporter: &state.viewporter,
                        shm: &state.shm,
                    };
                    state.cursor.show(pointer, serial, &mut parts);
                    let at = state.on_menu(key, surface_x, surface_y);
                    state.events.push(Event::Pointer(key, at));
                }
            }
            wl_pointer::Event::Leave { .. } => {
                if let Some(key) = state.under_pointer.take() {
                    state.events.push(Event::PointerLeft(key));
                }
            }
            wl_pointer::Event::Motion {
                surface_x,
                surface_y,
                ..
            } => {
                if let Some(key) = state.under_pointer {
                    let at = state.on_menu(key, surface_x, surface_y);
                    state.events.push(Event::Pointer(key, at));
                }
            }
            wl_pointer::Event::Button {
                button,
                state: WEnum::Value(now),
                ..
            } if state.under_pointer.is_some() => {
                let button = match button {
                    0x110 => PointerButton::Primary,
                    0x111 => PointerButton::Secondary,
                    0x112 => PointerButton::Middle,
                    0x113 => PointerButton::Extra1,
                    0x114 => PointerButton::Extra2,
                    _ => return,
                };
                let pressed = now == wl_pointer::ButtonState::Pressed;
                state.events.push(Event::Button(button, pressed));
            }
            wl_pointer::Event::Axis {
                axis: WEnum::Value(axis),
                value,
                ..
            } => *along(&mut state.turned.1, axis) -= value as f32,
            wl_pointer::Event::AxisDiscrete {
                axis: WEnum::Value(axis),
                discrete,
            } => *along(&mut state.turned.0, axis) -= discrete as f32,
            wl_pointer::Event::Frame => {
                let (steps, points) = std::mem::take(&mut state.turned);
                if state.under_pointer.is_none() {
                    return;
                }
                if steps != Vec2::ZERO {
                    state.events.push(Event::Wheel(MouseWheelUnit::Line, steps));
                } else if points != Vec2::ZERO {
                    let event = Event::Wheel(MouseWheelUnit::Point, points);
                    state.events.push(event);
                }
            }
            _ => {}
        }
    }
}

fn along(turned: &mut Vec2, axis: wl_pointer::Axis) -> &mut f32 {
    match axis {
        wl_pointer::Axis::HorizontalScroll => &mut turned.x,
        _ => &mut turned.y,
    }
}

impl Dispatch<WlTouch, ()> for State {
    fn event(
        state: &mut Self,
        _: &WlTouch,
        event: wl_touch::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        let push = |id: i32, key, phase, at| {
            let event = Event::Touch(key, id as u64, phase, at);
            state.events.push(event);
        };
        match event {
            wl_touch::Event::Down {
                surface, id, x, y, ..
            } => {
                let menu = state.menus.iter().find(|menu| menu.surface == surface);
                if let Some(menu) = menu {
                    let at = pos2(x as f32 - menu.margin, y as f32 - menu.margin);
                    state.fingers.push((id, menu.key, at));
                    push(id, menu.key, TouchPhase::Start, at);
                }
            }
            wl_touch::Event::Motion { id, x, y, .. } => {
                let finger = state.fingers.iter().position(|finger| finger.0 == id);
                if let Some(finger) = finger {
                    let key = state.fingers[finger].1;
                    let menu = state.menus.iter().find(|menu| menu.key == key);
                    let margin = menu.map_or(0.0, |menu| menu.margin);
                    let at = pos2(x as f32 - margin, y as f32 - margin);
                    state.fingers[finger].2 = at;
                    push(id, key, TouchPhase::Move, at);
                }
            }
            wl_touch::Event::Up { id, .. } => {
                let finger = state.fingers.iter().position(|finger| finger.0 == id);
                if let Some(finger) = finger {
                    let (_, key, at) = state.fingers.swap_remove(finger);
                    push(id, key, TouchPhase::End, at);
                }
            }
            wl_touch::Event::Cancel => {
                for (id, key, at) in state.fingers.drain(..) {
                    push(id, key, TouchPhase::Cancel, at);
                }
            }
            _ => {}
        }
    }
}

impl Dispatch<WlBuffer, Arc<AtomicBool>> for State {
    fn event(
        _: &mut Self,
        _: &WlBuffer,
        event: wl_buffer::Event,
        is_free: &Arc<AtomicBool>,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let wl_buffer::Event::Release = event {
            is_free.store(true, Ordering::Release);
        }
    }
}

impl Dispatch<WlRegistry, GlobalListContents> for State {
    fn event(
        _: &mut Self,
        _: &WlRegistry,
        _: wl_registry::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

/// (Which screens a menu is on doesn't matter: it is drawn for the screen of the window.)
impl Dispatch<WlSurface, Key> for State {
    fn event(
        _: &mut Self,
        _: &WlSurface,
        _: wl_surface::Event,
        _: &Key,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

delegate_noop!(State: WlCompositor);
delegate_noop!(State: WlRegion);
delegate_noop!(State: WlShmPool);
delegate_noop!(State: WpViewport);
delegate_noop!(State: WpViewporter);
delegate_noop!(State: XdgPositioner);
delegate_noop!(State: WpCursorShapeManagerV1);
delegate_noop!(State: WpCursorShapeDeviceV1);
delegate_noop!(State: ignore WlShm);
