//! Lets a menu reach past the edge of the window if it doesn't fit in there.
//!
//! For egui, it stays an area like any other, only that it gets the room that the desktop has given
//! it (see [`crate::desktop`]), which can be outside of the window. What egui draws there goes
//! to a surface of the desktop instead of the window, and what the pointer does on that surface
//! comes back as events of the window. So the keyboard, menus in menus and screen readers know
//! nothing of it.

// From Filespace (https://github.com/workspace-desktop/filespace, commit 62f173e), Apache-2.0.
// Changed for this crate.

mod canvas;

use crate::desktop::{Command, Desktop, Event, Key, Picture, Place, Side};
use canvas::Canvas;
use eframe::egui_glow;
use egui::epaint::{ClippedShape, Primitive};
use egui::{
    AreaState, Context, LayerId, Order, PointerButton, Popup, Pos2, RawInput, Rect, Response,
    Tooltip, Vec2, pos2,
};
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};

/// Where a menu is until the desktop has said where it goes. Nobody can see or click it there.
const NOWHERE: Pos2 = pos2(-20_000.0, -20_000.0);
/// How long the desktop has for that, in seconds. Then the menu opens in the window. (While the
/// computer is busy, GNOME can take more than 0.3.)
const PATIENCE: f64 = 1.0;
/// How long menus stay after another window has the keyboard, in seconds. A tool for screenshots takes
/// it too, and its picture should still have the menu in it. The pointer may also be on another
/// window for a moment, between two menus.
const STAYS: f64 = 0.7;
/// After so many menus in a row without an answer, the others don't ask any more.
const MAX_REFUSED: usize = 3;
/// The most space around a menu for its shadow.
const MAX_MARGIN: f32 = 64.0;

type Connect = Box<dyn Fn(&Context) -> Result<Desktop, String> + Send + Sync>;

struct Outside {
    connect: Connect,
    is_on: bool,
    /// Only while there are menus outside.
    desktop: Option<Desktop>,
    /// In the order in which they were opened.
    menus: Vec<Menu>,
    last_key: Key,
    /// Pixels per point.
    scale: f32,
    /// How many menus in a row had no answer.
    refused: usize,
    /// What the desktop has said that egui doesn't know yet.
    waiting: VecDeque<Event>,
    /// What happened in the window after a click. That is for the next frame.
    later: Vec<egui::Event>,
    /// The menu that the pointer is on, and where.
    pointer: Option<(Key, Pos2)>,
    /// Where the pointer is in the window itself.
    in_window: Option<Pos2>,
    /// The window has said that the pointer has left it, maybe for a menu.
    is_gone: bool,
    /// Since when another window has the keyboard.
    is_away: Option<f64>,
    /// What is pressed on a menu.
    down: Option<Press>,
    /// The fingers that are on a menu.
    fingers: Vec<u64>,
    /// The one of them that also counts as the pointer.
    finger: Option<u64>,
    painted: Painted,
}

/// A button, and the finger that presses it if that isn't the mouse.
type Press = (PointerButton, Option<u64>);

/// What each surface shows.
type Painted = Arc<Mutex<HashMap<Key, (Arc<Vec<ClippedShape>>, f32)>>>;

struct Menu {
    key: Key,
    layer: LayerId,
    /// The menu that it belongs to, if that is outside too.
    parent: Option<LayerId>,
    /// In points of egui.
    place: Place,
    /// The room can be higher than the menu is now.
    height: f32,
    state: State,
    since: f64,
    /// Its room is new.
    has_moved: bool,
    /// It is drawn in this pass.
    is_shown: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum State {
    New,
    /// The desktop has been asked for a surface,
    Asked,
    /// and has given it this room.
    Open(Rect),
    /// There is none, so the menu is in the window.
    Refused,
}

impl Menu {
    fn is_outside(&self) -> bool {
        self.state != State::Refused
    }

    fn is_open(&self) -> bool {
        matches!(self.state, State::Open(_))
    }

    fn room(&self) -> Option<Rect> {
        match self.state {
            State::New | State::Asked => Some(Rect::from_min_size(NOWHERE, self.place.size)),
            State::Open(room) => Some(room),
            State::Refused => None,
        }
    }
}

/// Let menus reach past the edge of this window.
pub fn install(ctx: &Context, window: &Arc<winit::window::Window>) {
    let window = Arc::downgrade(window);
    install_with(
        ctx,
        Box::new(move |ctx| {
            let window = window.upgrade().ok_or("the window is closed")?;
            Desktop::connect(&window, ctx.clone())
        }),
    );
}

fn install_with(ctx: &Context, connect: Connect) {
    ctx.add_plugin(Outside {
        connect,
        is_on: true,
        desktop: None,
        menus: Vec::new(),
        last_key: 0,
        scale: 0.0,
        refused: 0,
        waiting: VecDeque::new(),
        later: Vec::new(),
        pointer: None,
        in_window: None,
        is_gone: false,
        is_away: None,
        down: None,
        fingers: Vec::new(),
        finger: None,
        painted: Default::default(),
    });
}

/// Call when the program ends, while the window is still there.
pub fn close(ctx: &Context) {
    ctx.with_plugin(Outside::close);
    crate::desktop::join_detached();
}

/// Show a menu, or one that belongs to the menu in the layer `parent`. `show` returns the size that
/// it has if nothing is in its way, or None if it is closed. `place` says where it goes with that.
pub fn show(
    ctx: &Context,
    layer: LayerId,
    parent: Option<LayerId>,
    show: impl FnOnce() -> Option<Vec2>,
    place: impl Fn(Vec2) -> Option<Place>,
) {
    let room = ctx.with_plugin(|outside: &mut Outside| outside.room(layer));
    let size = match room.flatten() {
        Some(room) => in_room(ctx, room, show),
        None => show(),
    };
    let Some(size) = size else {
        return;
    };
    let window = ctx.content_rect();
    let is_too_high = size.y > window.height();
    // A menu beside its menu also leaves the window if it has no room there. It goes to the side that
    // the arrow points to, and only the edge of the screen turns it around. (M13)
    let is_too_wide = size.x > window.width()
        || place(size).is_some_and(|place| {
            let right = place.beside.right() + place.gap + size.x;
            place.side == Side::Right && right > window.right()
        });
    // (one pixel more than it needs, as in `menu::measure_width`)
    let size = (size + Vec2::splat(1.0 / ctx.pixels_per_point())).ceil();
    let height = size.y;
    let now = ctx.input(|i| i.time);
    ctx.with_plugin(|outside: &mut Outside| {
        let parent = parent.filter(|parent| outside.is_outside(*parent));
        if let Some(menu) = outside.menus.iter_mut().find(|menu| menu.layer == layer) {
            (menu.is_shown, menu.height) = (true, height);
            if menu.state == State::New
                && let Some(place) = place(size)
            {
                // (the menu that it belongs to may have its room only now)
                menu.place = place;
            }
            if std::mem::take(&mut menu.has_moved) {
                // (egui placed it with the size that it had before)
                ctx.request_discard("a menu has a new room");
            }
            // (while the desktop is asked, that has to wait)
            if (menu.place.size.y - size.y).abs() > 1.0
                && let (State::Open(_), Some(desktop)) = (menu.state, &outside.desktop)
            {
                // (it stays as wide as it is, as in the window)
                menu.place.size.y = size.y;
                let place = scaled(menu.place, ctx.zoom_factor());
                desktop.outbox().send(Command::Move(menu.key, place));
            }
        } else if outside.is_on
            && (is_too_high || is_too_wide || parent.is_some())
            && let Some(place) = place(size)
        {
            outside.last_key += 1;
            outside.menus.push(Menu {
                key: outside.last_key,
                layer,
                parent,
                place,
                height,
                state: State::New,
                since: now,
                has_moved: false,
                is_shown: true,
            });
            ctx.request_repaint();
        }
    });
}

/// Show the tooltip of `item`. That of a menu outside of the window is outside, too.
pub fn tooltip(item: &Response, show_it: impl FnOnce(&Response)) {
    let ctx = &item.ctx;
    let parent = item.layer_id;
    if ctx.with_plugin(|outside: &mut Outside| outside.is_outside(parent)) != Some(true) {
        return show_it(item);
    }
    let next = || Tooltip::next_tooltip_id(ctx, item.id);
    let id = next();
    let place = |size| {
        Some(Place {
            beside: item.interact_rect,
            side: Side::Below,
            gap: 4.0,
            size,
        })
    };
    let size = || {
        show_it(item);
        let is_shown = next() != id;
        AreaState::load(ctx, id)?.size.filter(|_| is_shown)
    };
    show(
        ctx,
        LayerId::new(Order::Tooltip, id),
        Some(parent),
        size,
        place,
    );
}

/// Call from `App::raw_input_hook`: what the pointer does on the menus.
pub fn inject(ctx: &Context, raw: &mut RawInput) {
    let is_dismissed = ctx.with_plugin(|outside: &mut Outside| {
        let is_dismissed = outside.inject(ctx, raw);
        if outside.has_more() {
            ctx.request_repaint();
        }
        is_dismissed
    });
    if is_dismissed == Some(true) {
        Popup::close_all(ctx);
    }
}

fn scaled(place: Place, by: f32) -> Place {
    Place {
        beside: place.beside * by,
        gap: place.gap * by,
        size: place.size * by,
        ..place
    }
}

/// For what is shown now, the window is this large and here.
fn in_room<R>(ctx: &Context, room: Rect, show: impl FnOnce() -> R) -> R {
    let options = ctx.options(|options| options.input_options);
    let window = ctx.input_mut(|input| {
        let raw = RawInput {
            screen_rect: Some(room),
            time: Some(input.time),
            events: Vec::new(),
            ..input.raw.clone()
        };
        let mut wide = input
            .clone()
            .begin_pass(raw, false, input.pixels_per_point, options);
        // (this pass goes on in there)
        wide.pointer = input.pointer.clone();
        wide.events = input.events.clone();
        wide.keys_down = input.keys_down.clone();
        wide.smooth_scroll_delta = input.smooth_scroll_delta;
        (wide.stable_dt, wide.unstable_dt) = (input.stable_dt, input.unstable_dt);
        std::mem::replace(input, wide)
    });
    let shown = show();
    ctx.input_mut(|input| {
        let wide = std::mem::replace(input, window);
        input.pointer = wide.pointer;
        input.events = wide.events;
        input.keys_down = wide.keys_down;
        input.smooth_scroll_delta = wide.smooth_scroll_delta;
    });
    shown
}

impl Outside {
    fn room(&self, layer: LayerId) -> Option<Rect> {
        self.menus.iter().find(|menu| menu.layer == layer)?.room()
    }

    fn is_outside(&self, layer: LayerId) -> bool {
        self.room(layer).is_some()
    }

    fn close(&mut self) {
        self.menus.clear();
        self.desktop = None;
        self.is_away = None;
        self.waiting.clear();
        (self.pointer, self.finger) = (None, None);
        self.painted.lock().unwrap().clear();
    }

    /// The menus that are open now go on in the window. (One alone can't: it would be below the
    /// others.)
    fn go_on_in_window(&mut self) {
        let mut menus = std::mem::take(&mut self.menus);
        self.close();
        for menu in &mut menus {
            menu.state = State::Refused;
        }
        self.menus = menus;
    }

    /// The menus that are open now go on in the window, and so do those after them.
    fn give_up(&mut self, why: &str) {
        eprintln!("workspace-kit: menus stay in the window: {why}");
        self.is_on = false;
        self.close();
    }

    /// The place on a menu, in the window.
    fn in_window(&self, key: Key, at: Pos2, zoom: f32) -> Option<Pos2> {
        let menu = self.menus.iter().find(|menu| menu.key == key)?;
        match menu.state {
            State::Open(room) => Some(room.min + at.to_vec2() / zoom),
            _ => None,
        }
    }

    /// Whether this menu is on top there for egui, as it is on the screen. It isn't if the window has
    /// something above it, or if a menu opens there that the desktop doesn't show yet.
    fn is_on_top(&self, ctx: &Context, key: Key, at: Pos2) -> bool {
        let layer = ctx.layer_id_at(at);
        let is_there = |menu: &Menu| menu.key == key && Some(menu.layer) == layer;
        self.menus.iter().any(is_there)
    }

    /// Whether egui is to be told something in the next frame.
    fn has_more(&self) -> bool {
        !self.waiting.is_empty()
            || !self.later.is_empty()
            || self.desktop.is_none() && (self.down.is_some() || !self.fingers.is_empty())
    }

    /// Whether the menus are to be closed.
    fn inject(&mut self, ctx: &Context, raw: &mut RawInput) -> bool {
        use egui::Event as To;
        let (zoom, scale) = (ctx.zoom_factor(), ctx.pixels_per_point());
        let modifiers = ctx.input(|i| i.modifiers);
        let is_scaled = std::mem::replace(&mut self.scale, scale) != scale;
        raw.events.splice(..0, std::mem::take(&mut self.later));
        let is_button = |event: &To| matches!(event, To::PointerButton { .. });
        let moves = |event: &To| matches!(event, To::PointerMoved(_) | To::PointerGone);
        // For egui, all that is clicked in a frame is clicked where the pointer is at its end. So
        // when it has moved since, that waits for the next frame.
        if !self.menus.is_empty()
            && let Some(click) = raw.events.iter().position(is_button)
            && let Some(moved) = raw.events[click..].iter().position(moves)
        {
            self.later = raw.events.split_off(click + moved);
        }
        if self.menus.is_empty() {
            self.is_away = None;
        }
        for event in &raw.events {
            match event {
                To::PointerMoved(at) => (self.in_window, self.is_gone) = (Some(*at), false),
                To::PointerGone => (self.in_window, self.is_gone) = (None, true),
                To::WindowFocused(true) => self.is_away = None,
                // (a menu can also open in a window that doesn't get the keyboard)
                To::WindowFocused(false) if !self.menus.is_empty() => self.is_away = raw.time,
                _ => {}
            }
        }
        let Some(desktop) = &self.desktop else {
            self.let_go(raw);
            return false;
        };
        self.waiting.extend(desktop.events().take());
        // (the menus would stay as large as they are, but not what is in them)
        let mut dismissed = is_scaled;
        if let (Some(since), Some(now)) = (self.is_away, raw.time) {
            let left = STAYS - (now - since);
            dismissed |= left <= 0.0;
            ctx.request_repaint_after_secs(left.max(0.0) as f32 + 0.01);
        }
        // A question that opens by itself is above the menus, but on the screen they would hide it.
        let is_above = |menu: &Menu| ctx.memory(|m| m.is_above_modal_layer(menu.layer));
        dismissed |= !self.menus.iter().all(is_above);
        // The window isn't clicked where a menu is. So that menu isn't there on the screen, but only
        // for egui: it is about to open, or the window was moved. Nobody has meant its rows.
        let is_on_menu = |event: &To| match event {
            To::PointerButton {
                pos, pressed: true, ..
            } => ctx.layer_id_at(*pos).is_some_and(|at| self.is_outside(at)),
            _ => false,
        };
        raw.events.retain(|event| {
            let is_on_menu = is_on_menu(event);
            dismissed |= is_on_menu;
            !is_on_menu
        });
        // (a click elsewhere also ends a menu that was about to open in another one)
        dismissed |= self.waiting.contains(&Event::Dismissed);
        for event in &self.waiting {
            match event {
                Event::Refused(key)
                    if !dismissed && self.menus.iter().any(|menu| menu.key == *key) =>
                {
                    self.go_on_in_window();
                    self.let_go(raw);
                    return false;
                }
                Event::Failed(why) => {
                    let why = why.clone();
                    self.give_up(&why);
                    self.let_go(raw);
                    return false;
                }
                _ => {}
            }
        }
        if dismissed {
            self.close();
            self.let_go(raw);
            return true;
        }
        // And if there was a click in the window, so does what the menus have to say. For egui, that
        // click would be for what is still pressed on a menu.
        let is_click = |event: &To| matches!(event, To::PointerButton { .. } | To::Touch { .. });
        if raw.events.iter().any(is_click) {
            self.let_go(raw);
            return false;
        }
        if let Some((key, at)) = self.pointer
            && std::mem::take(&mut self.is_gone)
        {
            // (the window has only now said that the pointer has left it for the menu)
            let at = self.in_window(key, at, zoom);
            raw.events.extend(at.map(To::PointerMoved));
        }
        // (it doesn't tell the clicks of a frame apart either, whatever they were on)
        let (mut was_pressed, mut was_let_go) = (false, false);
        while let Some(event) = self.waiting.pop_front() {
            let waits = match event {
                Event::Pointer(..) | Event::PointerLeft(_) | Event::Touch(..) => {
                    was_pressed || was_let_go
                }
                Event::Button(_, pressed) => was_let_go && pressed,
                _ => false,
            };
            if waits {
                self.waiting.push_front(event);
                break;
            }
            match event {
                Event::Placed(key, room) => {
                    self.refused = 0;
                    if let Some(menu) = self.menus.iter_mut().find(|menu| menu.key == key)
                        && menu.is_outside()
                    {
                        if matches!(menu.state, State::Open(old) if old.min != room.min / zoom) {
                            // (until the desktop says where the pointer is on it now, a click could
                            // be for the row that was there, or for the one that is there)
                            self.pointer.take_if(|(on, _)| *on == key);
                        }
                        menu.state = State::Open(room / zoom);
                        menu.has_moved = true;
                    }
                    // (egui still has the rows where they were)
                    break;
                }
                Event::Pointer(key, at) => {
                    self.pointer = Some((key, at));
                    self.is_gone = false;
                    let at = self.in_window(key, at, zoom);
                    raw.events.extend(at.map(To::PointerMoved));
                }
                Event::PointerLeft(key) => {
                    if self.pointer.is_some_and(|(on, _)| on == key) {
                        self.pointer = None;
                    }
                    if self.pointer.is_none() {
                        raw.events.push(self.back_in_window());
                    }
                }
                Event::Button(button, pressed) => {
                    (was_pressed, was_let_go) = (was_pressed || pressed, was_let_go || !pressed);
                    let on = self.pointer.and_then(|(key, at)| {
                        let at = self.in_window(key, at, zoom)?;
                        Some((key, at))
                    });
                    if pressed && on.is_some_and(|(key, at)| !self.is_on_top(ctx, key, at)) {
                        self.close();
                        return true;
                    }
                    let at = on.map(|(_, at)| at);
                    self.press(raw, at, (button, None), pressed, modifiers);
                }
                Event::Wheel(unit, delta) => raw.events.push(To::MouseWheel {
                    source: match unit {
                        egui::MouseWheelUnit::Point => egui::MouseWheelSource::Trackpad,
                        _ => egui::MouseWheelSource::Wheel,
                    },
                    unit,
                    delta: match unit {
                        egui::MouseWheelUnit::Point => delta / zoom,
                        _ => delta,
                    },
                    phase: egui::TouchPhase::Move,
                    modifiers,
                }),
                Event::Touch(key, finger, phase, at) => {
                    let at = self.in_window(key, at, zoom);
                    let starts = phase == egui::TouchPhase::Start;
                    was_pressed = starts;
                    was_let_go = !starts && phase != egui::TouchPhase::Move;
                    if starts && at.is_some_and(|at| !self.is_on_top(ctx, key, at)) {
                        self.close();
                        return true;
                    }
                    self.touch(raw, finger, phase, at, modifiers);
                }
                Event::Dismissed | Event::Refused(_) | Event::Failed(_) => {}
            }
        }
        false
    }

    /// What egui is told when the pointer has left the menus.
    fn back_in_window(&self) -> egui::Event {
        match self.in_window {
            Some(at) => egui::Event::PointerMoved(at),
            None => egui::Event::PointerGone,
        }
    }

    /// What egui is told to let go of a button without a click.
    fn let_go_of(&self, button: PointerButton) -> [egui::Event; 3] {
        let pos = NOWHERE;
        [
            // (or it would click what was pressed, wherever the pointer is now)
            egui::Event::PointerMoved(pos),
            egui::Event::PointerButton {
                pos,
                button,
                pressed: false,
                modifiers: Default::default(),
            },
            self.back_in_window(),
        ]
    }

    /// Let go of all that is pressed on the menus, without a click. (Only while `raw` is what comes
    /// from the window.)
    fn let_go(&mut self, raw: &mut RawInput) {
        let down = self.down.take().into_iter();
        let mut events: Vec<_> = down
            .flat_map(|(button, _)| self.let_go_of(button))
            .collect();
        let fingers = std::mem::take(&mut self.fingers).into_iter();
        events.extend(fingers.map(|finger| on_touch(finger, egui::TouchPhase::Cancel, NOWHERE)));
        self.finger = None;
        // (what comes from the window may already be the next click)
        raw.events.splice(..0, events);
    }

    /// `pos` is None if the menu is gone. Then a button can only be let go.
    fn press(
        &mut self,
        raw: &mut RawInput,
        pos: Option<Pos2>,
        press: Press,
        pressed: bool,
        modifiers: egui::Modifiers,
    ) {
        // One at a time: egui would click what the first one was pressed on with the others.
        let is_next = match pressed {
            true => self.down.is_none(),
            false => self.down == Some(press),
        };
        if !is_next {
            return;
        }
        self.down = None;
        let button = press.0;
        let Some(pos) = pos else {
            if !pressed {
                raw.events.extend(self.let_go_of(button));
            }
            return;
        };
        if pressed {
            self.down = Some(press);
        }
        raw.events.push(egui::Event::PointerButton {
            pos,
            button,
            pressed,
            modifiers,
        });
    }

    /// As egui-winit does it: the first finger is the pointer as well.
    fn touch(
        &mut self,
        raw: &mut RawInput,
        finger: u64,
        phase: egui::TouchPhase,
        at: Option<Pos2>,
        modifiers: egui::Modifiers,
    ) {
        use egui::TouchPhase::{Cancel, End, Move, Start};
        let press = (PointerButton::Primary, Some(finger));
        let is_known = match phase {
            Start => at.is_some(),
            // (or it was let go when its menu closed)
            _ => self.fingers.contains(&finger),
        };
        if !is_known {
            return;
        }
        self.fingers.retain(|other| *other != finger);
        if matches!(phase, Start | Move) {
            self.fingers.push(finger);
        }
        raw.events
            .push(on_touch(finger, phase, at.unwrap_or(NOWHERE)));
        if *self.finger.get_or_insert(finger) != finger {
            return;
        }
        if matches!(phase, Start | Move) {
            raw.events.extend(at.map(egui::Event::PointerMoved));
        }
        match phase {
            Start => self.press(raw, at, press, true, modifiers),
            End => self.press(raw, at, press, false, modifiers),
            // (that is no click)
            Cancel => self.press(raw, None, press, false, modifiers),
            Move => {}
        }
        if matches!(phase, End | Cancel) {
            raw.events.push(egui::Event::PointerGone);
            self.finger = None;
        }
    }

    /// Open and close surfaces for the menus that this pass has shown.
    fn update(&mut self, ctx: &Context) {
        let (zoom, now) = (ctx.zoom_factor(), ctx.input(|i| i.time));
        if let Some(first) = self.menus.iter().position(|menu| !menu.is_shown) {
            // The desktop only closes the last one. So those after it open again.
            for menu in self.menus[first..].iter_mut().rev() {
                if let (State::Asked | State::Open(_), Some(desktop)) = (menu.state, &self.desktop)
                {
                    desktop.outbox().send(Command::Close(menu.key));
                    self.painted.lock().unwrap().remove(&menu.key);
                    self.last_key += 1;
                    (menu.key, menu.state, menu.since) = (self.last_key, State::New, now);
                }
            }
            self.menus.retain(|menu| menu.is_shown);
        }
        if self.menus.is_empty() {
            if self.desktop.is_some() {
                self.close();
            }
            if self.has_more() {
                ctx.request_repaint();
            }
            return;
        }
        for at in 0..self.menus.len() {
            let menu = &self.menus[at];
            let parent = menu.parent.and_then(|parent| {
                let mut before = self.menus[..at].iter();
                before.find(|menu| menu.layer == parent)
            });
            let parent = parent.filter(|menu| menu.is_outside());
            match menu.state {
                // (then it isn't known yet where this one goes)
                State::New if parent.is_some_and(|menu| !menu.is_open()) => {}
                State::New => {
                    if self.desktop.is_none() {
                        match (self.connect)(ctx) {
                            Ok(desktop) => self.desktop = Some(desktop),
                            Err(why) => {
                                self.give_up(&why);
                                return ctx.request_repaint();
                            }
                        }
                    }
                    let command = Command::Open {
                        key: menu.key,
                        parent: parent.map(|menu| menu.key),
                        place: scaled(menu.place, zoom),
                        passive: menu.layer.order == Order::Tooltip,
                    };
                    if let Some(desktop) = &self.desktop {
                        desktop.outbox().send(command);
                    }
                    (self.menus[at].state, self.menus[at].since) = (State::Asked, now);
                    ctx.request_repaint_after_secs(PATIENCE as f32);
                }
                State::Asked if now - menu.since > PATIENCE => {
                    self.refused += 1;
                    if self.refused == MAX_REFUSED {
                        self.give_up("the desktop doesn't answer");
                    } else {
                        self.go_on_in_window();
                    }
                    // (nobody sees them in this frame)
                    return ctx.request_repaint();
                }
                State::Asked => {
                    let left = PATIENCE - (now - menu.since);
                    ctx.request_repaint_after_secs(left as f32 + 0.01);
                }
                State::Open(_) | State::Refused => {}
            }
        }
    }

    /// Take what egui has drawn for the menus outside, and paint it there if it has changed.
    fn take_shapes(&mut self, ui: &egui::Ui) {
        let ctx = ui.ctx();
        let scale = ctx.pixels_per_point();
        let mut jobs = Vec::new();
        for menu in &self.menus {
            let Some(room) = menu.room() else {
                continue;
            };
            let shapes = ctx.graphics_mut(|layers| std::mem::take(layers.entry(menu.layer)));
            if !menu.is_open() {
                continue;
            }
            let mut shapes: Vec<ClippedShape> = shapes.all_entries().cloned().collect();
            for shape in &mut shapes {
                // Only the shadow reaches past the room.
                if shape.clip_rect.contains_rect(room.shrink(1.0)) {
                    shape.clip_rect = Rect::EVERYTHING;
                }
            }
            let painted = self.painted.lock().unwrap();
            if painted
                .get(&menu.key)
                .is_none_or(|(old, at_scale)| **old != shapes || *at_scale != scale)
            {
                jobs.push(Job {
                    key: menu.key,
                    room,
                    height: menu.height,
                    gap: menu.place.gap,
                    shapes: Arc::new(shapes),
                });
            }
        }
        let Some(desktop) = self.desktop.as_ref().filter(|_| !jobs.is_empty()) else {
            return;
        };
        let (outbox, events) = (desktop.outbox().clone(), desktop.events().clone());
        let (painted, ctx) = (self.painted.clone(), ctx.clone());
        // (only then does OpenGL have the letters that are new in this frame)
        let paint = egui_glow::CallbackFn::new(move |_, window| {
            for job in &jobs {
                match job.paint(&ctx, window, scale) {
                    Ok(picture) => {
                        outbox.send(Command::Paint(job.key, picture));
                        let shows = (job.shapes.clone(), scale);
                        painted.lock().unwrap().insert(job.key, shows);
                    }
                    Err(why) => events.push(Event::Failed(why)),
                }
            }
        });
        ui.painter().add(egui::PaintCallback {
            rect: ui.ctx().content_rect(),
            callback: Arc::new(paint),
        });
    }
}

fn on_touch(finger: u64, phase: egui::TouchPhase, pos: Pos2) -> egui::Event {
    egui::Event::Touch {
        device_id: egui::TouchDeviceId(0),
        id: finger.into(),
        phase,
        pos,
        force: None,
    }
}

impl egui::Plugin for Outside {
    fn debug_name(&self) -> &'static str {
        "outside"
    }

    fn on_begin_pass(&mut self, _: &mut egui::Ui) {
        for menu in &mut self.menus {
            menu.is_shown = false;
        }
    }

    fn on_end_pass(&mut self, ui: &mut egui::Ui) {
        self.update(ui.ctx());
        self.take_shapes(ui);
    }
}

/// A menu to paint.
struct Job {
    key: Key,
    room: Rect,
    height: f32,
    /// To what it is beside. The picture has room for it, also without a shadow.
    gap: f32,
    shapes: Arc<Vec<ClippedShape>>,
}

/// How far the shapes reach out of the room, in whole points of the desktop.
fn margin(shapes: &[ClippedShape], room: Rect, zoom: f32) -> f32 {
    let drawn = shapes
        .iter()
        .map(|shape| {
            shape
                .shape
                .visual_bounding_rect()
                .intersect(shape.clip_rect)
        })
        .filter(|rect| rect.is_positive())
        .fold(room, Rect::union);
    let (before, after) = (room.min - drawn.min, drawn.max - room.max);
    (before.max(after).max_elem().min(MAX_MARGIN) * zoom).ceil()
}

/// How much of a room with this height the menu uses. Both are in points of the desktop.
fn used(menu: f32, room: f32, zoom: f32) -> f32 {
    (menu * zoom).round().min(room)
}

impl Job {
    fn paint(
        &self,
        ctx: &Context,
        window: &egui_glow::Painter,
        scale: f32,
    ) -> Result<Picture, String> {
        let zoom = ctx.zoom_factor();
        let menu = (self.room.size() * zoom).round().max(Vec2::splat(1.0));
        let margin = margin(&self.shapes, self.room, zoom).max((self.gap * zoom).ceil());
        let size = menu + Vec2::splat(2.0 * margin);
        let pixels = [size.x, size.y].map(|side| (side * scale / zoom).round() as u32);
        let corner = self.room.min - Vec2::splat(margin / zoom);
        let mut shapes = (*self.shapes).clone();
        for shape in &mut shapes {
            shape.transform(egui::emath::TSTransform::from_translation(
                -corner.to_vec2(),
            ));
        }
        let mut primitives = ctx.tessellate(shapes, scale);
        let rgba = Canvas::with(window, |canvas| {
            for primitive in &mut primitives {
                if let Primitive::Mesh(mesh) = &mut primitive.primitive {
                    mesh.texture_id = canvas.texture(window, mesh.texture_id);
                }
            }
            canvas.paint(pixels, scale, &primitives)
        })??;
        // OpenGL starts at the bottom.
        let rows = rgba.chunks_exact(pixels[0] as usize * 4).rev().flatten();
        let mut bgra: Vec<u8> = rows.copied().collect();
        bgra.chunks_exact_mut(4).for_each(|pixel| pixel.swap(0, 2));
        Ok(Picture {
            menu,
            height: used(self.height, menu.y, zoom),
            margin,
            pixels,
            bgra,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::menu::{self, Row};
    use crate::tip::Tip;
    use crossbeam_channel::Receiver;
    use egui::{Event as To, Key as Keyboard, PointerButton, Sense, vec2};

    const WINDOW: Vec2 = vec2(800.0, 300.0);
    const POINTER: Pos2 = pos2(100.0, 200.0);
    const ROWS: usize = 20;

    /// A window with a menu, on a desktop that only does what the test says.
    struct Test {
        ctx: Context,
        time: f64,
        asked: Arc<Mutex<Option<Receiver<Command>>>>,
        /// The rows that were clicked.
        clicked: Vec<usize>,
        /// How many rows there are, of which the first one has a menu, too.
        rows: usize,
        first: egui::Id,
        /// Where they are, and that of the inner menu.
        at: Vec<Rect>,
        inner: Option<Rect>,
        /// The texts that can be seen in the window.
        in_window: Vec<String>,
        /// When the next frame comes by itself, in seconds.
        next: f64,
        /// Something with a button that opens by itself, whether it is a question, and the button.
        other: Option<bool>,
        button: Option<Rect>,
        overwritten: bool,
        /// A button in the menu that is no row.
        small: Rect,
        width: f32,
        pointer: Pos2,
    }

    impl Test {
        fn new() -> Self {
            let ctx = Context::default();
            let asked: Arc<Mutex<Option<Receiver<Command>>>> = Arc::default();
            let kept = asked.clone();
            let connect = move |ctx: &Context| {
                let (desktop, commands) = Desktop::pretend(ctx.clone());
                *kept.lock().unwrap() = Some(commands);
                Ok(desktop)
            };
            install_with(&ctx, Box::new(connect));
            Self {
                ctx,
                time: 0.0,
                asked,
                clicked: vec![],
                rows: ROWS,
                first: egui::Id::NULL,
                at: vec![],
                inner: None,
                in_window: vec![],
                next: 0.0,
                other: None,
                button: None,
                overwritten: false,
                small: Rect::NOTHING,
                width: WINDOW.x,
                pointer: POINTER,
            }
        }

        /// With the menu open.
        fn open() -> Self {
            let mut test = Self::new();
            test.open_menu();
            test
        }

        fn open_menu(&mut self) {
            self.frame(vec![To::PointerMoved(self.pointer)]);
            for pressed in [true, false] {
                self.frame(vec![button(
                    self.pointer,
                    PointerButton::Secondary,
                    pressed,
                )]);
            }
        }

        /// For an answer of the desktop. The next frame has to come by itself until the menu is seen.
        fn wait_in_vain(&mut self) {
            for _ in 0..=(PATIENCE / 0.05) as usize + 1 {
                self.frame(vec![]);
                let is_seen = self.in_window.contains(&"Row 3".into());
                assert!(is_seen || self.next <= PATIENCE + 0.01, "{}", self.next);
            }
        }

        /// Everything in one frame.
        fn both(&mut self, window: Vec<To>, menus: impl IntoIterator<Item = Event>) {
            self.ctx.with_plugin(|outside: &mut Outside| {
                let desktop = outside.desktop.as_ref().expect("a menu outside");
                menus
                    .into_iter()
                    .for_each(|event| desktop.events().push(event));
            });
            self.frame(window);
        }

        fn frame(&mut self, events: Vec<To>) {
            self.time += 0.05;
            let mut input = RawInput {
                time: Some(self.time),
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(self.width, WINDOW.y))),
                events,
                ..Default::default()
            };
            inject(&self.ctx, &mut input);
            let ctx = self.ctx.clone();
            let mut output = ctx.run_ui(input, |ui| {
                (self.at, self.inner) = Default::default();
                let show = |ui: &mut egui::Ui| ui.button("Overwrite");
                let shown = self.other.map(|is_question| match is_question {
                    true => {
                        egui::Modal::new(egui::Id::unique("other"))
                            .show(ui.ctx(), show)
                            .inner
                    }
                    false => {
                        let card =
                            egui::Area::new(egui::Id::unique("other")).order(Order::Foreground);
                        card.fixed_pos(pos2(370.0, 150.0))
                            .show(ui.ctx(), show)
                            .inner
                    }
                });
                self.button = shown.as_ref().map(|button| button.rect);
                self.overwritten |= shown.is_some_and(|button| button.clicked());
                let folder = ui.interact(ui.max_rect(), egui::Id::unique("folder"), Sense::click());
                let add = |ui: &mut egui::Ui| {
                    for n in 0..self.rows {
                        if n == 0 {
                            self.first = ui.next_auto_id();
                            Row::new("More").submenu(ui, |ui| {
                                let inner = ui.add(Row::new("Inner"));
                                self.inner = Some(inner.rect);
                                if inner.clicked() {
                                    self.clicked.push(0);
                                    ui.close();
                                }
                            });
                            continue;
                        }
                        let tip = if n == 5 { "About the row" } else { "" };
                        let row = ui.add(Row::new(format!("Row {n}"))).tip(tip);
                        self.at.push(row.rect);
                        if row.clicked() {
                            self.clicked.push(n);
                            ui.close();
                        }
                    }
                    self.small = ui.button("Small").tip("About the button").rect;
                };
                menu::popup(Popup::context_menu(&folder), add);
            });
            output.textures_delta.clear();
            let window = &output.viewport_output[&egui::ViewportId::ROOT];
            self.next = window.repaint_delay.as_secs_f64();
            let window = Rect::from_min_size(Pos2::ZERO, WINDOW);
            let is_seen =
                |shape: &&ClippedShape| window.intersects(shape.shape.visual_bounding_rect());
            let shapes = output.shapes.iter().filter(is_seen);
            let texts = shapes.filter_map(|shape| match &shape.shape {
                egui::Shape::Text(text) => Some(text.galley.text().to_owned()),
                _ => None,
            });
            self.in_window = texts.collect();
        }

        fn is_open(&self) -> bool {
            Popup::is_any_open(&self.ctx)
        }

        /// What was asked of the desktop since the last time.
        fn asked(&self) -> Vec<Command> {
            let asked = self.asked.lock().unwrap();
            asked.iter().flat_map(Receiver::try_iter).collect()
        }

        /// The only surface that was asked for.
        fn opened(&self) -> (Key, Option<Key>, Place) {
            let opened = self
                .asked()
                .into_iter()
                .filter_map(|command| match command {
                    Command::Open {
                        key, parent, place, ..
                    } => Some((key, parent, place)),
                    _ => None,
                });
            let opened: Vec<_> = opened.collect();
            assert_eq!(opened.len(), 1);
            opened[0]
        }

        fn says(&mut self, events: impl IntoIterator<Item = Event>) {
            self.both(vec![], events);
        }

        /// Give the menu that was asked for a room with this corner.
        fn place(&mut self, corner: Pos2) -> (Key, Rect) {
            let (key, _, place) = self.opened();
            let room = Rect::from_min_size(corner, place.size);
            self.says([Event::Placed(key, room)]);
            (key, room)
        }
    }

    fn button(pos: Pos2, button: PointerButton, pressed: bool) -> To {
        To::PointerButton {
            pos,
            button,
            pressed,
            modifiers: Default::default(),
        }
    }

    #[test]
    fn a_menu_that_fits_stays_in_the_window() {
        let mut test = Test::new();
        test.rows = 5;
        test.open_menu();
        test.frame(vec![]);
        assert!(test.is_open() && test.asked.lock().unwrap().is_none());
        assert!(test.in_window.contains(&"Row 3".into()));
    }

    #[test]
    fn a_menu_that_is_too_high_gets_its_full_height_outside() {
        let mut test = Test::open();
        let (key, parent, place) = test.opened();
        assert_eq!((parent, place.side), (None, Side::Below));
        assert_eq!(place.beside, Rect::from_pos(POINTER));
        assert!(place.size.y > ROWS as f32 * 32.0, "{place:?}");
        // until it has its place, nobody can see it or click it
        test.frame(vec![]);
        assert!(test.in_window.is_empty(), "{:?}", test.in_window);
        assert!(test.at.iter().all(|row| row.right() < -1000.0));
        let room = Rect::from_min_size(pos2(100.0, -50.0), place.size);
        test.says([Event::Placed(key, room)]);
        // it is where it belongs from the first frame on
        assert!(test.is_open() && test.in_window.is_empty());
        assert_eq!(test.at.len(), ROWS - 1);
        assert!(test.at.iter().all(|row| room.contains_rect(*row)));
        assert!(test.at.iter().all(|row| row.height() == 32.0));
        assert!(test.at.last().unwrap().bottom() > WINDOW.y + 100.0);
        // it is the same menu, so nothing else is asked for
        assert!(test.asked().is_empty());
        // for all but the menu, the window is as large as it was
        assert_eq!(test.ctx.content_rect().size(), WINDOW);
    }

    #[test]
    fn a_click_outside_is_for_the_row_that_is_there() {
        for zoom in [1.0, 1.25] {
            let mut test = Test::new();
            test.ctx.set_zoom_factor(zoom);
            test.open_menu();
            let (key, room) = test.place(pos2(130.0, 60.0));
            test.frame(vec![]);
            let row = test.at[14];
            assert!(row.top() > WINDOW.y);
            let at = (row.center() * zoom - room.min).to_pos2();
            test.says([Event::Pointer(key, at)]);
            test.says([Event::Button(PointerButton::Primary, true)]);
            assert!(test.clicked.is_empty());
            test.says([Event::Button(PointerButton::Primary, false)]);
            assert_eq!(test.clicked, [15], "{zoom}");
            test.frame(vec![]);
            assert!(!test.is_open());
            assert!(matches!(
                test.asked()[..],
                [Command::Close(closed), Command::End] if closed == key
            ));
            assert_eq!(test.clicked, [15]);
        }
    }

    #[test]
    fn the_keyboard_works_as_in_the_window() {
        let mut test = Test::open();
        test.place(pos2(100.0, 0.0));
        test.frame(vec![]);
        let row = test.at[9].center();
        test.ctx.memory_mut(|memory| {
            let layer = memory.layer_id_at(row).unwrap();
            assert_eq!(layer.order, Order::Foreground);
        });
        let press = |key, pressed| To::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: Default::default(),
        };
        test.frame(vec![press(Keyboard::Escape, true)]);
        test.frame(vec![press(Keyboard::Escape, false)]);
        assert!(!test.is_open());
        assert!(matches!(test.asked().last(), Some(Command::End)));
    }

    #[test]
    fn a_menu_in_a_menu_outside_is_outside_too() {
        let mut test = Test::open();
        let (key, room) = test.place(pos2(100.0, 0.0));
        test.frame(vec![]);
        test.says([Event::Pointer(key, pos2(50.0, 20.0))]);
        for _ in 0..3 {
            test.frame(vec![]);
        }
        let (inner, parent, place) = test.opened();
        assert_eq!((parent, place.side), (Some(key), Side::Right));
        assert!(room.contains_rect(place.beside), "{place:?}");
        let corner = pos2(place.beside.right() + place.gap, place.beside.top());
        test.says([Event::Placed(
            inner,
            Rect::from_min_size(corner, place.size),
        )]);
        test.frame(vec![]);
        assert!(test.inner.unwrap().left() > room.right());
        // they don't touch each other
        let menus = test.ctx.with_plugin(|outside: &mut Outside| {
            let ids = outside.menus.iter().map(|menu| menu.layer.id);
            ids.collect::<Vec<_>>()
        });
        let drawn = |id| AreaState::load(&test.ctx, id).unwrap().rect();
        let drawn: Vec<_> = menus.unwrap().into_iter().map(drawn).collect();
        let between = drawn[1].left() - drawn[0].right();
        assert!((3.0..=5.0).contains(&between), "{drawn:?}");
        // and the second one stays while the pointer is between them
        test.says([Event::PointerLeft(key)]);
        for _ in 0..30 {
            test.frame(vec![]);
        }
        assert!(test.inner.is_some());
        // it closes before the other one
        test.says([Event::Pointer(inner, pos2(50.0, 20.0))]);
        test.frame(vec![]);
        assert!(test.inner.is_some() && test.is_open());
        test.says([
            Event::Button(PointerButton::Primary, true),
            Event::Button(PointerButton::Primary, false),
        ]);
        test.frame(vec![]);
        assert!(!test.is_open());
        assert_eq!(test.clicked, [0]);
        let closed: Vec<_> = test
            .asked()
            .into_iter()
            .filter_map(|command| match command {
                Command::Close(key) => Some(key),
                _ => None,
            })
            .collect();
        assert_eq!(closed, [inner, key]);
    }

    #[test]
    fn a_tooltip_in_a_menu_outside_is_outside_too() {
        for is_row in [true, false] {
            let mut test = Test::open();
            let (key, room) = test.place(pos2(100.0, 0.0));
            test.frame(vec![]);
            let item = if is_row { test.at[4] } else { test.small };
            let at = (item.center() - room.min).to_pos2();
            test.says([Event::Pointer(key, at)]);
            for _ in 0..15 {
                test.frame(vec![]);
                assert!(test.in_window.is_empty(), "{:?}", test.in_window);
            }
            let asked = test.asked();
            let [
                Command::Open {
                    parent,
                    place,
                    passive,
                    ..
                },
            ] = asked[..]
            else {
                panic!("{} commands for {is_row}", asked.len());
            };
            assert_eq!(
                (parent, place.side, passive),
                (Some(key), Side::Below, true)
            );
            assert!(place.beside.contains_rect(item.shrink(1.0)), "{place:?}");
        }
    }

    #[test]
    fn a_submenu_without_room_at_the_right_leaves_the_window() {
        // (the one in the middle has room at the left)
        for (width, x, is_outside) in [
            (WINDOW.x, 100.0, false),
            (WINDOW.x, 600.0, true),
            (200.0, 100.0, true),
        ] {
            let mut test = Test::new();
            (test.width, test.rows, test.pointer.x) = (width, 3, x);
            test.open_menu();
            test.frame(vec![]);
            assert!(test.asked.lock().unwrap().is_none(), "the first menu fits");
            let more = test.at[0].center() - vec2(0.0, test.at[0].height());
            test.frame(vec![To::PointerMoved(more)]);
            for _ in 0..3 {
                test.frame(vec![]);
            }
            assert!(test.inner.is_some());
            assert_eq!(
                test.asked.lock().unwrap().is_some(),
                is_outside,
                "{x} of {width}"
            );
            if is_outside {
                let (_, parent, place) = test.opened();
                assert_eq!((parent, place.side), (None, Side::Right));
            }
        }
    }

    #[test]
    fn only_what_can_be_seen_takes_clicks() {
        assert_eq!(used(550.0, 700.0, 1.0), 550.0);
        assert_eq!(used(550.0, 875.0, 1.25), 688.0);
        // (the screen has less room than it needs)
        assert_eq!(used(550.0, 500.0, 1.0), 500.0);
    }

    #[test]
    fn without_a_surface_the_menu_is_in_the_window() {
        // no answer
        let mut test = Test::open();
        test.wait_in_vain();
        assert!(test.is_open() && test.in_window.contains(&"Row 3".into()));
        let asked = test.asked();
        assert!(matches!(asked[..], [Command::Open { .. }, Command::End]));
        // not even for the menu in it: below the first one, nobody would see it, but could click it
        let mut test = Test::open();
        let (key, _) = test.place(pos2(100.0, 0.0));
        test.frame(vec![]);
        test.says([Event::Pointer(key, pos2(50.0, 20.0))]);
        for _ in 0..3 {
            test.frame(vec![]);
        }
        test.wait_in_vain();
        assert!(test.is_open() && test.in_window.contains(&"Row 3".into()));
        let asked = test.asked();
        assert!(matches!(asked[..], [Command::Open { .. }, Command::End]));
        // an error, also later
        let mut test = Test::open();
        test.place(pos2(100.0, 0.0));
        test.says([Event::Failed("gone".into())]);
        test.frame(vec![]);
        assert!(test.is_open() && test.in_window.contains(&"Row 3".into()));
    }

    #[test]
    fn a_click_elsewhere_closes_it() {
        // on another window
        let mut test = Test::open();
        test.place(pos2(100.0, 0.0));
        test.frame(vec![To::WindowFocused(false)]);
        // (a picture of the screen still has it)
        assert!(test.is_open());
        test.frame(vec![To::WindowFocused(true)]);
        for _ in 0..100 {
            test.frame(vec![]);
        }
        assert!(test.is_open());
        test.frame(vec![To::WindowFocused(false)]);
        for _ in 0..100 {
            test.frame(vec![]);
        }
        assert!(!test.is_open());
        assert!(matches!(test.asked()[..], [Command::End]));
        // (a menu can also open in a window that doesn't get the keyboard)
        let mut test = Test::open();
        test.place(pos2(100.0, 0.0));
        test.says([Event::Dismissed]);
        for lost in [vec![To::WindowFocused(false)], vec![]] {
            test.frame(lost);
        }
        for _ in 0..100 {
            test.frame(vec![]);
        }
        test.open_menu();
        test.frame(vec![]);
        for _ in 0..100 {
            test.frame(vec![]);
        }
        assert!(test.is_open());
        // the desktop knows
        let mut test = Test::open();
        test.place(pos2(100.0, 0.0));
        test.says([Event::Dismissed]);
        assert!(!test.is_open());
        // (also before the window has drawn the menu in its place)
        let mut test = Test::open();
        let (key, _, _) = test.opened();
        let room = Rect::from_min_size(pos2(100.0, 0.0), vec2(200.0, 200.0));
        test.says([Event::Placed(key, room), Event::Dismissed]);
        assert!(!test.is_open());
        // (what it doesn't want to show goes on in the window)
        let mut test = Test::open();
        let (key, _, _) = test.opened();
        test.says([Event::Refused(key)]);
        test.frame(vec![]);
        assert!(test.is_open() && test.in_window.contains(&"Row 3".into()));
        // in the window, beside the menu
        let mut test = Test::open();
        test.place(pos2(100.0, 0.0));
        test.frame(vec![To::PointerMoved(pos2(20.0, 20.0))]);
        for pressed in [true, false] {
            let at = pos2(20.0, 20.0);
            test.frame(vec![button(at, PointerButton::Primary, pressed)]);
        }
        test.frame(vec![]);
        assert!(!test.is_open() && test.clicked.is_empty());
    }

    #[test]
    fn the_pointer_is_never_lost_between_the_window_and_the_menu() {
        let mut test = Test::open();
        let (key, room) = test.place(pos2(100.0, 0.0));
        let on_menu = pos2(50.0, 100.0);
        let pointer = |test: &Test| test.ctx.input(|i| i.pointer.latest_pos());
        // the window says only later that the pointer has left it
        test.says([Event::Pointer(key, on_menu)]);
        test.frame(vec![To::PointerGone]);
        assert_eq!(pointer(&test), Some(room.min + on_menu.to_vec2()));
        // and first that it is back
        let back = pos2(20.0, 20.0);
        test.frame(vec![To::PointerMoved(back)]);
        test.says([Event::PointerLeft(key)]);
        assert_eq!(pointer(&test), Some(back));
        // to nowhere
        test.says([Event::Pointer(key, on_menu)]);
        test.frame(vec![To::PointerGone]);
        test.says([Event::PointerLeft(key)]);
        assert_eq!(pointer(&test), None);
    }

    #[test]
    fn a_click_beside_the_menu_is_never_for_a_row() {
        let beside = pos2(20.0, 20.0);
        let click = |at| {
            let mut events = vec![To::PointerMoved(at)];
            events.extend([true, false].map(|pressed| button(at, PointerButton::Primary, pressed)));
            events
        };
        // in the frame in which the pointer has left the menu, which may only be told later
        for is_told in [true, false] {
            let mut test = Test::open();
            let (key, room) = test.place(pos2(100.0, 0.0));
            test.frame(vec![]);
            let on_row = Event::Pointer(key, (test.at[4].center() - room.min).to_pos2());
            let left = is_told.then_some(Event::PointerLeft(key));
            test.both(click(beside), [on_row].into_iter().chain(left));
            test.frame(vec![]);
            assert!(!test.is_open() && test.clicked.is_empty());
        }
        // the pointer has gone on to where a row is for egui
        let mut test = Test::open();
        test.place(pos2(100.0, 0.0));
        test.frame(vec![]);
        let mut events = click(beside);
        events.push(To::PointerMoved(test.at[4].center()));
        test.frame(events);
        test.frame(vec![]);
        assert!(!test.is_open() && test.clicked.is_empty());
        // where only egui has the menu, as the window was moved
        let mut test = Test::open();
        test.place(pos2(100.0, 0.0));
        test.frame(vec![]);
        let row = test.at[4].center();
        test.frame(click(row));
        test.frame(vec![]);
        assert!(!test.is_open() && test.clicked.is_empty());
    }

    #[test]
    fn what_a_menu_hides_is_never_clicked() {
        for is_question in [true, false] {
            let mut test = Test::open();
            let (key, room) = test.place(pos2(360.0, 0.0));
            test.frame(vec![]);
            test.other = Some(is_question);
            test.frame(vec![]);
            test.frame(vec![]);
            let button = test.button.unwrap().center();
            assert!(room.contains(button), "{button:?} {room:?}");
            // a question can be seen then, but anything else is behind the menu
            assert_eq!(test.is_open(), !is_question);
            if is_question {
                continue;
            }
            let left = |pressed| Event::Button(PointerButton::Primary, pressed);
            let at = (button - room.min).to_pos2();
            test.says([Event::Pointer(key, at), left(true), left(false)]);
            test.frame(vec![]);
            assert!(!test.is_open() && !test.overwritten && test.clicked.is_empty());
        }
    }

    #[test]
    fn a_click_is_for_what_the_pointer_was_on() {
        let left = |pressed| Event::Button(PointerButton::Primary, pressed);
        // the pointer has gone on to another row in the same frame
        let mut test = Test::open();
        let (key, room) = test.place(pos2(100.0, 0.0));
        test.frame(vec![]);
        let on = |row: Rect| Event::Pointer(key, (row.center() - room.min).to_pos2());
        let (first, second) = (on(test.at[4]), on(test.at[9]));
        test.says([first, left(true), left(false), second]);
        test.frame(vec![]);
        assert_eq!(test.clicked, [5]);
        // the menu was moved right before
        let mut test = Test::open();
        let (key, room) = test.place(pos2(100.0, 0.0));
        test.frame(vec![]);
        let on_row = Event::Pointer(key, (test.at[4].center() - room.min).to_pos2());
        let moved = room.translate(vec2(0.0, -96.0));
        test.says([on_row.clone()]);
        test.says([Event::Placed(key, moved), on_row, left(true), left(false)]);
        test.frame(vec![]);
        test.frame(vec![]);
        assert_eq!(test.clicked, [5]);
        // the pointer rests, so it is on another row as soon as the menu has moved on the screen
        let mut test = Test::open();
        let (key, room) = test.place(pos2(100.0, 0.0));
        test.frame(vec![]);
        let on_row = Event::Pointer(key, (test.at[4].center() - room.min).to_pos2());
        test.says([on_row.clone()]);
        let moved = room.translate(vec2(0.0, -96.0));
        test.says([Event::Placed(key, moved), left(true), left(false)]);
        test.frame(vec![]);
        test.frame(vec![]);
        assert!(test.is_open() && test.clicked.is_empty());
        test.says([on_row, left(true), left(false)]);
        assert_eq!(test.clicked, [5]);
        // a menu in it opens above the row right before
        let mut test = Test::open();
        let (key, room) = test.place(pos2(100.0, 0.0));
        test.frame(vec![]);
        let on_row = Event::Pointer(key, (test.at[4].center() - room.min).to_pos2());
        test.says([Event::Pointer(key, pos2(50.0, 20.0))]);
        for _ in 0..3 {
            test.frame(vec![]);
        }
        let (inner, _, place) = test.opened();
        let above = Rect::from_center_size(test.at[4].center(), place.size);
        test.says([Event::Placed(inner, above), on_row, left(true), left(false)]);
        assert!(test.inner.unwrap().contains(test.at[4].center()));
        test.frame(vec![]);
        test.frame(vec![]);
        assert!(!test.is_open() && test.clicked.is_empty());
    }

    #[test]
    fn a_click_right_after_a_menu_got_too_high_is_never_for_a_row() {
        let mut test = Test::new();
        test.rows = 5;
        test.open_menu();
        test.frame(vec![]);
        let row = test.at[1].center();
        test.rows = ROWS;
        test.frame(vec![To::PointerMoved(row)]);
        for pressed in [true, false] {
            test.frame(vec![button(row, PointerButton::Primary, pressed)]);
        }
        test.frame(vec![]);
        assert!(!test.is_open() && test.clicked.is_empty());
    }

    #[test]
    fn a_button_never_clicks_what_another_was_pressed_on() {
        let mut test = Test::open();
        let (key, room) = test.place(pos2(100.0, 0.0));
        test.frame(vec![]);
        let on = |row: Rect| Event::Pointer(key, (row.center() - room.min).to_pos2());
        let (first, second) = (on(test.at[4]), on(test.at[9]));
        let (middle, left) = (PointerButton::Middle, PointerButton::Primary);
        test.says([first, Event::Button(middle, true)]);
        test.says([second, Event::Button(left, true)]);
        test.says([Event::Button(left, false)]);
        test.says([Event::Button(middle, false)]);
        assert!(test.is_open() && test.clicked.is_empty());
        test.says([Event::Button(left, true), Event::Button(left, false)]);
        assert_eq!(test.clicked, [10]);
        // nor does one in the window, before that other one is let go, whatever else happens
        for more in [
            None,
            Some(Event::Dismissed),
            Some(Event::Failed("gone".into())),
        ] {
            let mut test = Test::open();
            let (key, room) = test.place(pos2(100.0, 0.0));
            test.frame(vec![]);
            let on_row = Event::Pointer(key, (test.at[4].center() - room.min).to_pos2());
            test.says([on_row, Event::Button(middle, true)]);
            let at = pos2(20.0, 20.0);
            let mut events = vec![To::PointerMoved(at)];
            events.extend([true, false].map(|pressed| button(at, left, pressed)));
            let told = [Event::Button(middle, false), Event::PointerLeft(key)];
            test.both(events, told.into_iter().chain(more));
            assert!(test.clicked.is_empty());
            test.frame(vec![]);
            assert!(!test.is_open() && test.clicked.is_empty());
            assert!(!test.ctx.input(|i| i.pointer.any_down()));
        }
    }

    #[test]
    fn the_mouse_never_clicks_what_a_finger_is_on() {
        use egui::TouchPhase::{End, Start};
        let left = |pressed| Event::Button(PointerButton::Primary, pressed);
        let mut test = Test::open();
        let (key, room) = test.place(pos2(100.0, 0.0));
        test.frame(vec![]);
        let [first, second] = [4, 9].map(|n| (test.at[n].center() - room.min).to_pos2());
        test.says([Event::Pointer(key, second)]);
        test.says([Event::Touch(key, 1, Start, first)]);
        test.says([Event::Pointer(key, second), left(true)]);
        test.says([left(false)]);
        assert!(test.is_open() && test.clicked.is_empty());
        // (nor does it lift the finger)
        assert!(test.ctx.input(|i| i.pointer.primary_down()));
        test.says([Event::Touch(key, 1, End, first)]);
        // the other way around
        test.says([Event::Pointer(key, second), left(true)]);
        test.says([Event::Touch(key, 1, Start, first)]);
        test.says([Event::Touch(key, 1, End, first)]);
        assert!(test.is_open() && test.clicked.is_empty());
        test.says([left(false)]);
        // one alone
        test.says([Event::Pointer(key, second), left(true), left(false)]);
        assert_eq!(test.clicked, [10]);
        // another button of the mouse, which rests on another row, right after the finger
        let mut test = Test::open();
        let (key, _) = test.place(pos2(100.0, 0.0));
        test.frame(vec![]);
        test.says([Event::Pointer(key, second)]);
        test.says([Event::Touch(key, 1, Start, first)]);
        let middle = |pressed| Event::Button(PointerButton::Middle, pressed);
        let lifted = Event::Touch(key, 1, End, first);
        test.says([lifted, middle(true), middle(false)]);
        test.frame(vec![]);
        test.frame(vec![]);
        assert_eq!(test.clicked, [5]);
        // the window says only then that the mouse, which is on the next row, has left it
        let mut test = Test::open();
        let (key, room) = test.place(pos2(100.0, 0.0));
        test.frame(vec![]);
        let [end, start] = [
            test.at[4].center_bottom() - vec2(0.0, 1.0),
            test.at[5].center_top() + vec2(0.0, 1.0),
        ];
        assert!(end.distance(start) < 6.0);
        let [first, second] = [end, start].map(|at| (at - room.min).to_pos2());
        test.says([Event::Pointer(key, second)]);
        let finger = |phase| Event::Touch(key, 1, phase, first);
        test.both(vec![To::PointerGone], [finger(Start)]);
        test.says([finger(End)]);
        assert_eq!(test.clicked, [5]);
    }

    #[test]
    fn a_menu_gets_the_room_that_it_needs_later() {
        // (such as for the programs of "Open With", also if the desktop hasn't answered yet)
        for is_open in [true, false] {
            let mut test = Test::open();
            let (key, _, place) = test.opened();
            let room = Rect::from_min_size(pos2(100.0, 0.0), place.size);
            let placed = Event::Placed(key, room);
            if is_open {
                test.says([placed.clone()]);
            }
            test.rows += 3;
            test.frame(vec![]);
            test.frame(vec![]);
            if !is_open {
                test.says([placed]);
                test.frame(vec![]);
            }
            let asked = test.asked();
            let [Command::Move(moved, larger)] = &asked[..] else {
                panic!("{} commands", asked.len());
            };
            assert_eq!((*moved, larger.size.x), (key, place.size.x));
            assert!(larger.size.y > place.size.y + 90.0);
        }
    }

    #[test]
    fn a_menu_closes_when_all_gets_larger() {
        let mut test = Test::open();
        test.place(pos2(100.0, 0.0));
        test.frame(vec![]);
        test.ctx.set_zoom_factor(1.25);
        test.frame(vec![]);
        test.frame(vec![]);
        assert!(!test.is_open());
        assert!(matches!(test.asked()[..], [Command::End]));
    }

    #[test]
    fn no_button_stays_down_when_a_menu_closes() {
        use egui::TouchPhase::{Cancel, End, Move, Start};
        let is_down = |test: &Test| test.ctx.input(|i| i.pointer.any_down() || i.any_touches());
        // (with two fingers)
        let mut test = Test::open();
        let (key, room) = test.place(pos2(100.0, 0.0));
        test.frame(vec![]);
        let at = (test.at[4].center() - room.min).to_pos2();
        test.says([Event::Touch(key, 1, Start, at)]);
        test.says([Event::Touch(key, 2, Start, at)]);
        assert!(is_down(&test));
        test.says([Event::Dismissed]);
        test.frame(vec![]);
        assert!(!is_down(&test) && test.clicked.is_empty());
        // (and what they do then is for no menu that opens later)
        test.open_menu();
        let (key, _) = test.place(pos2(100.0, 0.0));
        let pointer = |test: &Test| test.ctx.input(|i| i.pointer.latest_pos());
        let before = pointer(&test);
        for phase in [Move, End] {
            test.says([Event::Touch(key, 1, phase, at)]);
            assert!(!is_down(&test) && test.is_open() && test.clicked.is_empty());
            assert_eq!(pointer(&test), before);
        }
        for closed in [true, false] {
            let mut test = Test::open();
            let (key, room) = test.place(pos2(100.0, 0.0));
            test.frame(vec![]);
            let at = (test.at[4].center() - room.min).to_pos2();
            if closed {
                let press = Event::Button(PointerButton::Primary, true);
                test.says([Event::Pointer(key, at), press]);
                assert!(is_down(&test));
                test.says([Event::Dismissed]);
                test.frame(vec![]);
            } else {
                test.says([Event::Touch(key, 1, Start, at)]);
                assert!(is_down(&test));
                test.says([Event::Touch(key, 1, Cancel, at)]);
            }
            assert!(!is_down(&test) && test.clicked.is_empty());
        }
    }

    #[test]
    fn a_menu_in_a_menu_waits_until_that_has_its_place() {
        let mut test = Test::open();
        let (key, _, place) = test.opened();
        // the keyboard opens it at once
        test.ctx
            .memory_mut(|memory| memory.request_focus(test.first));
        test.frame(vec![]);
        test.frame(vec![To::Key {
            key: Keyboard::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
        }]);
        test.frame(vec![]);
        assert!(test.inner.is_some() && test.asked().is_empty());
        let room = Rect::from_min_size(pos2(100.0, -50.0), place.size);
        test.says([Event::Placed(key, room)]);
        test.frame(vec![]);
        let (inner_key, parent, inner) = test.opened();
        assert_eq!(parent, Some(key));
        assert!(room.contains_rect(inner.beside), "{inner:?}");
        // without a place for it, both go on in the window
        test.says([Event::Refused(inner_key)]);
        test.frame(vec![]);
        assert!(test.is_open() && test.in_window.contains(&"Row 3".into()));
    }

    #[test]
    fn a_desktop_that_never_answers_is_not_asked_for_ever() {
        let mut test = Test::new();
        for menu in 1..=5 {
            test.open_menu();
            test.wait_in_vain();
            assert!(test.is_open() && test.in_window.contains(&"Row 3".into()));
            let asks = |command: &Command| matches!(command, Command::Open { .. });
            assert_eq!(test.asked().iter().any(asks), menu <= MAX_REFUSED);
            Popup::close_all(&test.ctx);
            test.frame(vec![]);
        }
    }

    #[test]
    fn a_finger_is_a_pointer_as_well() {
        use egui::TouchPhase::{End, Start};
        let mut test = Test::open();
        let (key, room) = test.place(pos2(100.0, 0.0));
        test.frame(vec![]);
        let at = (test.at[14].center() - room.min).to_pos2();
        for phase in [Start, End] {
            // (the second finger only does what egui makes of two)
            test.says([Event::Touch(key, 1, phase, at)]);
        }
        assert_eq!(test.clicked, [15]);
    }

    #[test]
    fn a_menu_that_grows_asks_for_more_room() {
        let mut test = Test::open();
        let (key, _) = test.place(pos2(100.0, 0.0));
        test.frame(vec![]);
        test.rows += 1;
        test.frame(vec![]);
        test.frame(vec![]);
        let asked = test.asked();
        let [Command::Move(moved, place)] = asked[..] else {
            panic!("{}", asked.len());
        };
        assert_eq!(moved, key);
        assert!(place.size.y > (ROWS + 1) as f32 * 32.0);
    }

    #[test]
    fn the_shadow_makes_the_picture_larger() {
        let room = Rect::from_min_size(pos2(10.0, 10.0), vec2(100.0, 100.0));
        let shape = |rect: Rect, clip_rect| ClippedShape {
            transform_after_tessellation: Default::default(),
            clip_rect,
            shape: egui::epaint::RectShape::filled(rect, 0.0, egui::Color32::BLACK).into(),
        };
        let shadow = room.expand(12.0).translate(vec2(0.0, 5.0));
        let shapes = [
            shape(shadow, Rect::EVERYTHING),
            shape(room.expand(40.0), room),
        ];
        assert_eq!(margin(&shapes, room, 1.0), 17.0);
        assert_eq!(margin(&shapes, room, 1.5), 26.0);
        assert_eq!(margin(&shapes[1..], room, 1.0), 0.0);
    }
}
