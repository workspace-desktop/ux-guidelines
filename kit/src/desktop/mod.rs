//! Surfaces for menus that reach past the edge of the window, which winit 0.30 can't make.
//!
//! They are popups of the desktop: it stacks them above the window, and on Wayland it also decides
//! where they go. [`crate::outside`] draws them. A thread runs their event queue, but only while
//! there are any. Without a surface, a menu stays in the window.

// From Filespace (https://github.com/workspace-desktop/filespace, commit 62f173e), Apache-2.0.
// Changed for this crate.

pub mod effects;
mod wayland;
mod x11;

use crossbeam_channel::{Receiver, Sender};
use egui::{PointerButton, Pos2, Rect, Vec2};
use std::io::{PipeReader, PipeWriter, Read, Write};
use std::os::fd::{AsFd, AsRawFd, BorrowedFd};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

/// Names a surface. None gets the name of an earlier one.
pub type Key = u32;

/// Where a surface goes, in points of the desktop. If there is no room on the screen, it goes to
/// the other side of `beside` (but not above for `BelowEnd`), or else it is moved, or else made
/// less high.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    /// What it belongs to, such as the row of a menu, seen from the corner of the window.
    pub beside: Rect,
    pub side: Side,
    /// The space between the two.
    pub gap: f32,
    pub size: Vec2,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Side {
    Below,
    /// With the same right edge, not the left one. It never goes above: its lower edge can change
    /// while it is open.
    BelowEnd,
    Right,
}

pub enum Command {
    Open {
        key: Key,
        /// The surface that it belongs to, or else the window.
        parent: Option<Key>,
        place: Place,
        /// The pointer goes through it.
        passive: bool,
    },
    Move(Key, Place),
    Paint(Key, Picture),
    Close(Key),
    /// Close all of them, and the connection.
    End,
}

/// What a surface shows: the menu, and its shadow around it.
pub struct Picture {
    /// The room that the menu has, in points.
    pub menu: Vec2,
    /// How much of that it uses, from the top. The rest isn't for clicks.
    pub height: f32,
    pub margin: f32,
    pub pixels: [u32; 2],
    /// Rows from the top, each pixel as blue, green, red and alpha. The alpha is in the colors.
    pub bgra: Vec<u8>,
}

/// What the desktop says. Positions are in points, from the corner of the menu.
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    /// Where the surface is, seen from the corner of the window.
    Placed(Key, Rect),
    Pointer(Key, Pos2),
    PointerLeft(Key),
    Button(PointerButton, bool),
    /// In lines or in points.
    Wheel(egui::MouseWheelUnit, Vec2),
    Touch(Key, u64, egui::TouchPhase, Pos2),
    /// The desktop has closed the menus, or something else was clicked.
    Dismissed,
    /// The desktop doesn't want to show this menu.
    Refused(Key),
    /// There are no surfaces to be had.
    Failed(String),
}

/// The connection to the desktop, as long as there are menus outside of the window.
pub struct Desktop {
    outbox: Outbox,
    events: Events,
    /// If it uses the connection of the window.
    thread: Option<JoinHandle<()>>,
}

impl Desktop {
    pub fn connect(window: &winit::window::Window, ctx: egui::Context) -> Result<Self, String> {
        let events = Events(Arc::default(), ctx);
        let (commands, receiver) = crossbeam_channel::unbounded();
        let (pipe, wake) = std::io::pipe().map_err(|e| e.to_string())?;
        let inbox = Inbox(receiver, pipe);
        let (run, is_joined) = match wayland::Parent::of(window) {
            Some(parent) => (wayland::run(parent, inbox, events.clone()), true),
            // (that one has a connection of its own, so it can end with the program)
            None => (x11::run(window, inbox, events.clone())?, false),
        };
        let failed = events.clone();
        let thread = std::thread::Builder::new()
            .name("kit-menu".into())
            .spawn(move || {
                if let Err(why) = run() {
                    failed.push(Event::Failed(why));
                }
            })
            .map_err(|e| e.to_string())?;
        Ok(Self {
            outbox: Outbox(commands, Arc::new(wake)),
            events,
            thread: is_joined.then_some(thread),
        })
    }

    pub fn outbox(&self) -> &Outbox {
        &self.outbox
    }

    pub fn events(&self) -> &Events {
        &self.events
    }

    /// One that only the test knows, with what is asked of it.
    #[cfg(test)]
    pub fn pretend(ctx: egui::Context) -> (Self, Receiver<Command>) {
        let (commands, receiver) = crossbeam_channel::unbounded();
        let (_, wake) = std::io::pipe().unwrap();
        let desktop = Self {
            outbox: Outbox(commands, Arc::new(wake)),
            events: Events(Arc::default(), ctx),
            thread: None,
        };
        (desktop, receiver)
    }
}

impl Drop for Desktop {
    fn drop(&mut self) {
        self.outbox.send(Command::End);
        // (it may still wait for the desktop)
        if let Some(thread) = self.thread.take() {
            detach(thread);
        }
    }
}

/// Threads that nobody waits for but that may still use the display of the window.
static DETACHED: Mutex<Vec<JoinHandle<()>>> = Mutex::new(Vec::new());

/// Leave a thread to end by itself. It is joined at the end, if it hasn't ended.
fn detach(thread: JoinHandle<()>) {
    if let Ok(mut detached) = DETACHED.lock() {
        detached.retain(|thread| !thread.is_finished());
        detached.push(thread);
    }
}

/// Whether a window can be see-through in its corners. (winit chooses the desktop in the same way.)
pub fn shows_through() -> bool {
    let is_set = |name| std::env::var_os(name).is_some_and(|value| !value.is_empty());
    is_set("WAYLAND_DISPLAY") || is_set("WAYLAND_SOCKET") || x11::shows_through().unwrap_or(false)
}

/// Wait for those threads, so none outlives the display of the window.
pub fn join_detached() {
    let detached = DETACHED.lock().map(|mut all| std::mem::take(&mut *all));
    for thread in detached.unwrap_or_default() {
        let _ = thread.join();
    }
}

/// Takes the commands of the window to the thread.
#[derive(Clone)]
pub struct Outbox(Sender<Command>, Arc<PipeWriter>);

impl Outbox {
    pub fn send(&self, command: Command) {
        if self.0.send(command).is_ok() {
            let _ = (&*self.1).write(&[0]);
        }
    }
}

type Run = Box<dyn FnOnce() -> Result<(), String> + Send>;

/// What the window is told.
#[derive(Clone)]
pub struct Events(Arc<Mutex<Vec<Event>>>, egui::Context);

impl Events {
    pub fn take(&self) -> Vec<Event> {
        std::mem::take(&mut self.0.lock().unwrap())
    }

    pub fn push(&self, event: Event) {
        self.0.lock().unwrap().push(event);
        self.1.request_repaint();
    }
}

/// What the window tells the thread, with a pipe that wakes it.
struct Inbox(Receiver<Command>, PipeReader);

impl Inbox {
    /// Wait for the desktop or the window.
    fn wait(&mut self, desktop: BorrowedFd<'_>, also_to_write: bool) -> std::io::Result<Woken> {
        let to_write = if also_to_write { libc::POLLOUT } else { 0 };
        let mut fds = [
            (desktop.as_raw_fd(), libc::POLLIN | to_write),
            (self.1.as_fd().as_raw_fd(), libc::POLLIN),
        ]
        .map(|(fd, events)| libc::pollfd {
            fd,
            events,
            revents: 0,
        });
        // SAFETY: `fds` is a valid array of two initialized pollfds for the duration of the call.
        if unsafe { libc::poll(fds.as_mut_ptr(), fds.len() as libc::nfds_t, -1) } < 0 {
            let error = std::io::Error::last_os_error();
            return match error.kind() {
                std::io::ErrorKind::Interrupted => Ok(Woken { by_desktop: false }),
                _ => Err(error),
            };
        }
        if fds[1].revents != 0 {
            let _ = self.1.read(&mut [0; 64])?;
        }
        Ok(Woken {
            by_desktop: fds[0].revents & !libc::POLLOUT != 0,
        })
    }

    /// The commands so far. None once there are to be no more menus.
    fn take(&self) -> Option<Vec<Command>> {
        let mut commands: Vec<Command> = Vec::new();
        for command in self.0.try_iter() {
            if let Command::Paint(key, _) = command {
                // (if the desktop is slow, nobody sees the pictures before the last one)
                let is_old =
                    |command: &Command| matches!(command, Command::Paint(old, _) if *old == key);
                commands.retain(|command| !is_old(command));
            }
            commands.push(command);
        }
        let ends = commands
            .iter()
            .any(|command| matches!(command, Command::End));
        (!ends).then_some(commands)
    }
}

struct Woken {
    by_desktop: bool,
}
