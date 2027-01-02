//! What the person chose for all apps: light or dark, the accent color, how round corners are, the
//! side of the window buttons, the place of the main menu, less motion, and blur. An app doesn't have to
//! do anything for that. It is read from the settings portal, which every large desktop has, and
//! from the file of Workspace. A change shows at once, except for the corners: Workspace tells nobody
//! about those, so the kit looks again when the window gets the focus.

use crate::desktop::effects;
use crate::frame::Side;
use crate::style;
use crossbeam_channel::{Receiver, Sender};
use egui::{Color32, Context, Event, Id, RawInput, Rect, Theme, Ui};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use zbus::blocking::{Connection, Proxy};
use zbus::zvariant::{OwnedValue, Structure};

/// Where the main menu is. (M9)
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MenuPlace {
    /// A button in the header bar.
    #[default]
    Button,
    /// A row of its own below the header bar.
    Bar,
}

/// Get it with [`look`]. [`set_look`] is for trying something else, as the example app does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    pub is_dark: bool,
    pub accent: Color32,
    /// The radius of the corners of the window, in points. Everything in it goes along.
    pub corners: f32,
    pub side: Side,
    pub menu: MenuPlace,
    /// No animations. (C5)
    pub is_calm: bool,
    /// The computer saves power, so what moves is drawn less often. (C14)
    pub saves_power: bool,
    /// How strongly what is in front of something blurs it, from 1 to 10. With 0, nothing is blurred,
    /// and such surfaces are solid.
    pub blur: f32,
}

/// How often something that moves is drawn while the computer saves power.
const SAVING: Duration = Duration::from_millis(33);

/// How strong the blur is if the desktop doesn't say it.
pub const BLUR: f32 = 5.0;

/// How round the corners are: round, slightly round or square.
pub const ROUND: f32 = 12.0;
pub const SLIGHTLY_ROUND: f32 = 6.0;
pub const SQUARE: f32 = 0.0;

impl Default for Look {
    fn default() -> Self {
        Self {
            is_dark: true,
            accent: Color32::from_rgb(0x3a, 0x94, 0x4a),
            corners: ROUND,
            side: Side::default(),
            menu: MenuPlace::default(),
            is_calm: false,
            saves_power: false,
            blur: BLUR,
        }
    }
}

fn look_id() -> Id {
    Id::unique("kit-look")
}

pub fn look(ctx: &Context) -> Look {
    ctx.data(|d| d.get_temp(look_id())).unwrap_or_default()
}

/// Something in `rect` moves, so the next frame comes as soon as the screen can show it. What is
/// scrolled away costs nothing. Call it in each frame for what an app moves itself. (C14)
pub fn moves(ui: &Ui, rect: Rect) {
    if !ui.is_rect_visible(rect) {
        return;
    }
    match look(ui.ctx()).saves_power {
        true => ui.ctx().request_repaint_after(SAVING),
        false => ui.ctx().request_repaint(),
    }
}

/// Use this until the person changes something in the settings of the desktop.
pub fn set_look(ctx: &Context, look: Look) {
    ctx.data_mut(|d| d.insert_temp(look_id(), look));
    ctx.set_theme(if look.is_dark {
        Theme::Dark
    } else {
        Theme::Light
    });
    style::apply(ctx, &look);
    ctx.request_repaint();
}

/// One setting of the desktop.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Setting {
    Dark(bool),
    Accent(Color32),
    Side(Side),
    Calm(bool),
    SavesPower(bool),
    Blur(Says, bool),
}

/// Who says whether there is blur. No desktop setting for it is shared, so each of them counts that
/// is there.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Says {
    /// Somebody who wants a higher contrast gets no blur.
    Contrast,
    /// Workspace has it off if the person wants that, or while the computer is too slow for it. It
    /// also says so if none of its own bars has blur.
    Workspace,
    /// The Wayland protocol for it.
    Protocol,
}

const LOOKS: &str = "org.freedesktop.appearance";
const WINDOWS: &str = "org.gnome.desktop.wm.preferences";

fn read(space: &str, key: &str, value: OwnedValue) -> Option<Setting> {
    match (space, key) {
        // (2 is light, and 0 is no wish, which is what most desktops say when they are light)
        (LOOKS, "color-scheme") => Some(Setting::Dark(u32::try_from(value).ok()? == 1)),
        (LOOKS, "accent-color") => {
            let color = Structure::try_from(value).ok()?;
            let (r, g, b) = <(f64, f64, f64)>::try_from(color).ok()?;
            // (outside of that, the person chose none)
            let is_one = [r, g, b].iter().all(|part| (0.0..=1.0).contains(part));
            let byte = |part: f64| (part * 255.0).round() as u8;
            Some(Setting::Accent(match is_one {
                true => Color32::from_rgb(byte(r), byte(g), byte(b)),
                false => Look::default().accent,
            }))
        }
        (LOOKS, "contrast") => {
            let is_higher = u32::try_from(value).ok()? == 1;
            Some(Setting::Blur(Says::Contrast, !is_higher))
        }
        (LOOKS, "reduced-motion") => Some(Setting::Calm(u32::try_from(value).ok()? == 1)),
        // (such as "close,minimize:appmenu")
        (WINDOWS, "button-layout") => {
            let layout = String::try_from(value).ok()?;
            let (left, _) = layout.split_once(':')?;
            let is_left = left.split(',').any(|button| button.trim() == "close");
            Some(Setting::Side(if is_left {
                Side::Left
            } else {
                Side::Right
            }))
        }
        _ => None,
    }
}

/// Takes the settings from two threads, one that reads all of them and one that hears of changes.
struct Out {
    to: Sender<Option<Setting>>,
    /// How many changes there were.
    changes: Mutex<u64>,
}

impl Out {
    /// Whether anybody still wants it.
    fn change(&self, setting: Setting) -> bool {
        let mut changes = self.changes.lock().unwrap();
        *changes += 1;
        self.to.send(Some(setting)).is_ok()
    }

    /// Send what `read` finds. If something changes while it reads, it has to read again, or an old
    /// setting could come after a new one.
    fn all(&self, read: impl Fn() -> zbus::Result<Vec<Setting>>) -> zbus::Result<()> {
        loop {
            let before = *self.changes.lock().unwrap();
            let all = read()?;
            // (nothing waits for the desktop while this is locked)
            let changes = self.changes.lock().unwrap();
            if *changes == before {
                for setting in all {
                    let _ = self.to.send(Some(setting));
                }
                return Ok(());
            }
        }
    }
}

fn read_all(portal: &Proxy<'_>) -> zbus::Result<Vec<Setting>> {
    let all: HashMap<String, HashMap<String, OwnedValue>> =
        portal.call("ReadAll", &(vec![LOOKS, WINDOWS],))?;
    let mut found = Vec::new();
    for (space, settings) in all {
        let settings = settings.into_iter();
        found.extend(settings.filter_map(|(key, value)| read(&space, &key, value)));
    }
    Ok(found)
}

/// Whether Workspace blurs at the moment. It says so for its own bars.
fn listen_to_workspace(out: &Out, desktop: &Connection, ctx: &Context) -> zbus::Result<()> {
    let core = Proxy::new(
        desktop,
        "org.workspacedesktop.Core",
        "/org/workspacedesktop/Core",
        "org.workspacedesktop.Core1",
    )?;
    for change in core.receive_property_changed::<bool>("BlurActive") {
        if let Ok(has_blur) = change.get() {
            if !out.change(Setting::Blur(Says::Workspace, has_blur)) {
                break;
            }
            ctx.request_repaint();
        }
    }
    Ok(())
}

/// Whether the power saver is on. The portal has it in a place of its own.
fn listen_to_power(out: &Out, desktop: &Connection, ctx: &Context) -> zbus::Result<()> {
    let power = Proxy::new(
        desktop,
        "org.freedesktop.portal.Desktop",
        "/org/freedesktop/portal/desktop",
        "org.freedesktop.portal.PowerProfileMonitor",
    )?;
    for change in power.receive_property_changed::<bool>("power-saver-enabled") {
        // (after the portal was gone, it can't be read for a moment)
        if let Ok(saves_power) = change.get() {
            if !out.change(Setting::SavesPower(saves_power)) {
                break;
            }
            ctx.request_repaint();
        }
    }
    Ok(())
}

/// Send the settings, then that these were all (None), then each change.
fn listen(to: Sender<Option<Setting>>, ctx: &Context) -> zbus::Result<()> {
    let desktop = Connection::session()?;
    let out = Arc::new(Out {
        to,
        changes: Mutex::new(0),
    });
    let portal = Proxy::new(
        &desktop,
        "org.freedesktop.portal.Desktop",
        "/org/freedesktop/portal/desktop",
        "org.freedesktop.portal.Settings",
    )?;
    if is_workspace() {
        let (out, desktop, ctx) = (out.clone(), desktop.clone(), ctx.clone());
        std::thread::spawn(move || {
            if let Err(error) = listen_to_workspace(&out, &desktop, &ctx) {
                eprintln!("Workspace doesn't say whether it blurs: {error}");
            }
        });
    }
    let (power, bus, on) = (out.clone(), desktop.clone(), ctx.clone());
    std::thread::spawn(move || {
        if let Err(error) = listen_to_power(&power, &bus, &on) {
            eprintln!("The desktop doesn't say whether it saves power: {error}");
        }
    });
    let changes = portal.receive_signal("SettingChanged")?;
    let owners = portal.receive_owner_changed()?;
    if let Err(error) = out.all(|| read_all(&portal)) {
        // (the app looks as it does by default until there is a portal)
        eprintln!("The settings of the desktop can't be read yet: {error}");
    }
    let _ = out.to.send(None);
    ctx.request_repaint();
    // The portal can start later than the app, or again. What changed in between is only known from
    // reading everything.
    let (again, on, late) = (portal.clone(), ctx.clone(), out.clone());
    std::thread::spawn(move || {
        for _ in owners.flatten() {
            if late.all(|| read_all(&again)).is_ok() {
                on.request_repaint();
            }
        }
    });
    for change in changes {
        let change = change.body();
        let Ok((space, key, value)) = change.deserialize::<(String, String, OwnedValue)>() else {
            continue;
        };
        if let Some(setting) = read(&space, &key, value) {
            if !out.change(setting) {
                break;
            }
            ctx.request_repaint();
        }
    }
    Ok(())
}

/// What Workspace does with every window.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Windows {
    /// How round it cuts the corners, in its own points, which don't know the zoom of the app.
    radius: f32,
    /// A maximized window keeps a distance from the edges of the screen, and its round corners.
    has_gap: bool,
    /// See [`Look::blur`]. It is 0 if the person turned blur off.
    blur: f32,
}

fn is_workspace() -> bool {
    let desktop = std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default();
    desktop.split(':').any(|name| name == "Workspace")
}

/// Nothing on other desktops.
fn windows_of_workspace() -> Option<Windows> {
    if !is_workspace() {
        return None;
    }
    let home = std::env::var_os("XDG_CONFIG_HOME").filter(|home| !home.is_empty());
    let home = home.map(std::path::PathBuf::from).or_else(|| {
        let home = std::env::home_dir()?;
        Some(home.join(".config"))
    })?;
    let file = std::fs::read(home.join("workspace/config.json")).unwrap_or_default();
    Some(windows_in(&file))
}

fn windows_in(file: &[u8]) -> Windows {
    let config: serde_json::Value = serde_json::from_slice(file).unwrap_or_default();
    let radius = config["windows"]["radius"].as_f64();
    let layout = &config["layout"];
    // (without a margin of its own, the edge has the gap that is between windows)
    let margin = layout["edgeMargin"].as_i64().or(layout["gap"].as_i64());
    let shell = &config["shell"];
    let strength = shell["blurStrength"].as_f64();
    let strength = strength.map_or(BLUR, |strength| strength.clamp(1.0, 10.0) as f32);
    Windows {
        blur: if shell["blur"] == false {
            0.0
        } else {
            strength
        },
        radius: radius.map_or(ROUND, |radius| radius.clamp(0.0, 64.0) as f32),
        has_gap: layout["maximizeGap"] == true && margin.unwrap_or(8) > 0,
    }
}

/// Follows the settings of the desktop.
pub(crate) struct Follower {
    settings: Receiver<Option<Setting>>,
    windows: Option<Windows>,
    /// Who says at the moment whether there is blur.
    blur: Vec<(Says, bool)>,
}

impl Follower {
    pub fn new(ctx: &Context) -> Self {
        let (to, settings) = crossbeam_channel::unbounded();
        let (on, out) = (ctx.clone(), to.clone());
        std::thread::spawn(move || {
            effects::follow_blur(move |has_blur| {
                let setting = Setting::Blur(Says::Protocol, has_blur);
                let is_wanted = out.send(Some(setting)).is_ok();
                on.request_repaint();
                is_wanted
            });
        });
        let (on, all) = (ctx.clone(), to.clone());
        std::thread::spawn(move || {
            if let Err(error) = listen(to, &on) {
                // (there is no session bus, and the app looks as it does by default)
                eprintln!("The settings of the desktop can't be read: {error}");
                let _ = all.send(None);
            }
        });
        let windows = windows_of_workspace();
        let mut look = Look::default();
        look.corners = windows.map_or(look.corners, |windows| windows.radius);
        // It takes a few milliseconds. Without the wait, the window would flash in other colors.
        let end = Instant::now() + Duration::from_millis(200);
        let mut follower = Self {
            settings: settings.clone(),
            windows,
            blur: Vec::new(),
        };
        while let Ok(Some(setting)) = settings.recv_deadline(end) {
            follower.change(&mut look, setting);
        }
        look.blur = follower.blur();
        set_look(ctx, look);
        set_windows(ctx, windows);
        follower
    }

    fn change(&mut self, look: &mut Look, setting: Setting) {
        match setting {
            Setting::Dark(is_dark) => look.is_dark = is_dark,
            Setting::Accent(accent) => look.accent = accent,
            Setting::Side(side) => look.side = side,
            Setting::Calm(is_calm) => look.is_calm = is_calm,
            Setting::SavesPower(saves_power) => look.saves_power = saves_power,
            Setting::Blur(who, has_blur) => {
                self.blur.retain(|(says, _)| *says != who);
                self.blur.push((who, has_blur));
            }
        }
    }

    fn blur(&self) -> f32 {
        // (the protocol is about apps, and what Workspace says only about its own bars)
        let has_protocol = self.blur.iter().any(|(who, _)| *who == Says::Protocol);
        let counts = |who: Says| who != Says::Workspace || !has_protocol;
        match self.blur.iter().all(|(who, has)| *has || !counts(*who)) {
            true => self.windows.map_or(BLUR, |windows| windows.blur),
            false => 0.0,
        }
    }

    /// Call at the start of each frame, with what is new in it.
    pub fn follow(&mut self, ctx: &Context, raw: &RawInput) {
        let before = look(ctx);
        let mut now = before;
        let had_blur = self.blur();
        while let Ok(setting) = self.settings.try_recv() {
            if let Some(setting) = setting {
                self.change(&mut now, setting);
            }
        }
        // (nobody can change it without leaving this window)
        if raw.events.contains(&Event::WindowFocused(true)) {
            let windows = windows_of_workspace();
            let radius = |windows: Option<Windows>| windows.map(|windows| windows.radius);
            if radius(windows) != radius(self.windows) {
                now.corners = radius(windows).unwrap_or(now.corners);
            }
            if windows != self.windows {
                self.windows = windows;
                set_windows(ctx, windows);
            }
        }
        // (as with the corners: what the app tries stays until the desktop changes)
        if self.blur() != had_blur {
            now.blur = self.blur();
        }
        if now != before {
            set_look(ctx, now);
        }
    }
}

fn windows_id() -> Id {
    Id::unique("kit-windows")
}

fn set_windows(ctx: &Context, windows: Option<Windows>) {
    ctx.data_mut(|d| d.insert_temp(windows_id(), windows));
}

fn windows(ctx: &Context) -> Option<Windows> {
    ctx.data(|d| d.get_temp(windows_id())).flatten()
}

/// How much the desktop cuts off the corners of the window itself. The outline has to go along, or
/// it would end before each corner.
pub(crate) fn cut(ctx: &Context) -> f32 {
    windows(ctx).map_or(0.0, |windows| windows.radius / ctx.zoom_factor())
}

/// Whether the desktop leaves a gap around a maximized window.
pub(crate) fn has_gap(ctx: &Context) -> bool {
    windows(ctx).is_some_and(|windows| windows.has_gap)
}

/// As if Workspace was there.
#[cfg(test)]
pub(crate) fn test_gap(ctx: &Context, has_gap: bool) {
    let radius = ROUND;
    let blur = BLUR;
    set_windows(
        ctx,
        Some(Windows {
            radius,
            has_gap,
            blur,
        }),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use zbus::zvariant::Value;

    #[test]
    fn the_settings_of_the_desktop_are_understood() {
        let read = |space, key, value: Value<'_>| read(space, key, value.try_to_owned().unwrap());
        assert_eq!(
            read(LOOKS, "color-scheme", 2u32.into()),
            Some(Setting::Dark(false))
        );
        // (a light desktop often only says that there is no wish)
        for (says, is_dark) in [(0u32, false), (1, true), (7, false)] {
            let found = read(LOOKS, "color-scheme", says.into());
            assert_eq!(found, Some(Setting::Dark(is_dark)), "{says}");
        }
        assert_eq!(read(LOOKS, "color-scheme", "dark".into()), None);
        let green = Color32::from_rgb(0x3a, 0x94, 0x4a);
        let color = (58.0 / 255.0, 148.0 / 255.0, 74.0 / 255.0);
        assert_eq!(
            read(LOOKS, "accent-color", color.into()),
            Some(Setting::Accent(green))
        );
        // (also when somebody takes their color away again)
        assert_eq!(
            read(LOOKS, "accent-color", (-1.0, -1.0, -1.0).into()),
            Some(Setting::Accent(Look::default().accent))
        );
        for (layout, side) in [
            ("appmenu:close", Side::Right),
            ("close,minimize,maximize:", Side::Left),
            ("appmenu:minimize,maximize,close", Side::Right),
        ] {
            let found = read(WINDOWS, "button-layout", layout.into());
            assert_eq!(found, Some(Setting::Side(side)), "{layout}");
        }
    }

    #[test]
    fn an_old_setting_never_comes_after_a_new_one() {
        let (to, settings) = crossbeam_channel::unbounded();
        let changes = Mutex::new(0);
        let out = Out { to, changes };
        let is_dark = std::cell::Cell::new(true);
        let read = || {
            let found = vec![Setting::Dark(is_dark.get())];
            // the person changes it just after that
            if is_dark.replace(false) {
                out.change(Setting::Dark(false));
            }
            Ok(found)
        };
        out.all(read).unwrap();
        let all: Vec<_> = settings.try_iter().flatten().collect();
        assert_eq!(all, [Setting::Dark(false), Setting::Dark(false)]);
    }

    #[test]
    fn the_corners_are_those_of_workspace() {
        let radius_in = |file: &[u8]| windows_in(file).radius;
        assert_eq!(radius_in(b"{\"windows\": {\"radius\": 4}}"), 4.0);
        assert_eq!(radius_in(b"{\"windows\": {\"radius\": 0}}"), 0.0);
        assert_eq!(radius_in(b"{\"windows\": {\"radius\": 900}}"), 64.0);
        for broken in ["", "{", "{}", "[]", "{\"windows\": {\"radius\": \"big\"}}"] {
            assert_eq!(radius_in(broken.as_bytes()), ROUND, "{broken}");
        }
        // it cuts the same piece off a window whose app is zoomed
        let ctx = Context::default();
        set_windows(&ctx, Some(windows_in(b"{}")));
        assert_eq!(cut(&ctx), 12.0);
        ctx.set_zoom_factor(2.0);
        ctx.run_ui(RawInput::default(), |_| {})
            .textures_delta
            .clear();
        assert_eq!(cut(&ctx), 6.0);
    }

    #[test]
    fn the_gap_of_maximized_windows_is_that_of_workspace() {
        for (layout, has_gap) in [
            (r#"{}"#, false),
            (r#"{"maximizeGap": false, "edgeMargin": 8}"#, false),
            (r#"{"maximizeGap": true}"#, true),
            (r#"{"maximizeGap": true, "gap": 0}"#, false),
            (r#"{"maximizeGap": true, "gap": 0, "edgeMargin": 1}"#, true),
            (r#"{"maximizeGap": true, "gap": 8, "edgeMargin": 0}"#, false),
        ] {
            let file = format!("{{\"layout\": {layout}}}");
            assert_eq!(windows_in(file.as_bytes()).has_gap, has_gap, "{layout}");
        }
    }

    #[test]
    fn there_is_blur_unless_somebody_says_no() {
        let higher = read(LOOKS, "contrast", Value::from(1u32).try_to_owned().unwrap());
        assert_eq!(higher, Some(Setting::Blur(Says::Contrast, false)));
        for (shell, blur) in [
            (r#"{}"#, BLUR),
            (r#"{"blur": true, "blurStrength": 10}"#, 10.0),
            (r#"{"blur": null, "blurStrength": 99}"#, 10.0),
            (r#"{"blur": false, "blurStrength": 10}"#, 0.0),
        ] {
            let file = format!("{{\"shell\": {shell}}}");
            assert_eq!(windows_in(file.as_bytes()).blur, blur, "{shell}");
        }
        let (to, settings) = crossbeam_channel::unbounded();
        let mut follower = Follower {
            settings,
            windows: None,
            blur: Vec::new(),
        };
        let ctx = Context::default();
        style::install(&ctx);
        let mut after = |who, has_blur| {
            to.send(Some(Setting::Blur(who, has_blur))).unwrap();
            follower.follow(&ctx, &RawInput::default());
            look(&ctx).blur > 0.0
        };
        assert!(!after(Says::Contrast, false));
        // (one of them isn't enough)
        assert!(!after(Says::Workspace, false));
        assert!(!after(Says::Contrast, true));
        assert!(after(Says::Workspace, true));
        assert!(!after(Says::Protocol, false));
        // (Workspace says it about its bars, and the protocol about apps)
        assert!(after(Says::Protocol, true));
        assert!(after(Says::Workspace, false));
    }

    /// Only reads, and only if somebody asks for it: `cargo test -- --ignored --nocapture`.
    #[test]
    #[ignore = "needs a desktop"]
    fn what_this_desktop_says() {
        let ctx = Context::default();
        style::install(&ctx);
        Follower::new(&ctx);
        println!("{:?}, cut by {}", look(&ctx), cut(&ctx));
    }
}
