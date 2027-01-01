//! What the person chose for all apps: light or dark, the accent color, how round corners are, the
//! side of the window buttons, the place of the main menu, and less motion. An app doesn't have to
//! do anything for that. It is read from the settings portal, which every large desktop has, and
//! from the file of Workspace. A change shows at once.

use crate::frame::Side;
use crate::style;
use crossbeam_channel::{Receiver, Sender};
use egui::{Color32, Context, Id, Theme};
use std::collections::HashMap;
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
}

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
        }
    }
}

fn look_id() -> Id {
    Id::unique("kit-look")
}

pub fn look(ctx: &Context) -> Look {
    ctx.data(|d| d.get_temp(look_id())).unwrap_or_default()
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
}

const LOOKS: &str = "org.freedesktop.appearance";
const WINDOWS: &str = "org.gnome.desktop.wm.preferences";

fn read(space: &str, key: &str, value: OwnedValue) -> Option<Setting> {
    match (space, key) {
        (LOOKS, "color-scheme") => match u32::try_from(value).ok()? {
            1 => Some(Setting::Dark(true)),
            2 => Some(Setting::Dark(false)),
            _ => None,
        },
        (LOOKS, "accent-color") => {
            let color = Structure::try_from(value).ok()?;
            let (r, g, b) = <(f64, f64, f64)>::try_from(color).ok()?;
            // (outside of that, there is none)
            let is_one = [r, g, b].iter().all(|part| (0.0..=1.0).contains(part));
            let byte = |part: f64| (part * 255.0).round() as u8;
            is_one.then(|| Setting::Accent(Color32::from_rgb(byte(r), byte(g), byte(b))))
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

/// Send the settings, then that these were all (None), then each change.
fn listen(to: &Sender<Option<Setting>>, ctx: &Context) -> zbus::Result<()> {
    let desktop = Connection::session()?;
    let portal = Proxy::new(
        &desktop,
        "org.freedesktop.portal.Desktop",
        "/org/freedesktop/portal/desktop",
        "org.freedesktop.portal.Settings",
    )?;
    let changes = portal.receive_signal("SettingChanged")?;
    let all: HashMap<String, HashMap<String, OwnedValue>> =
        portal.call("ReadAll", &(vec![LOOKS, WINDOWS],))?;
    for (space, settings) in all {
        for (key, value) in settings {
            if let Some(setting) = read(&space, &key, value) {
                let _ = to.send(Some(setting));
            }
        }
    }
    let _ = to.send(None);
    ctx.request_repaint();
    for change in changes {
        let change = change.body();
        let (space, key, value): (String, String, OwnedValue) = change.deserialize()?;
        if let Some(setting) = read(&space, &key, value) {
            if to.send(Some(setting)).is_err() {
                break;
            }
            ctx.request_repaint();
        }
    }
    Ok(())
}

/// How round Workspace makes the corners of every window. Nothing on other desktops.
fn round_by_workspace() -> Option<f32> {
    let desktop = std::env::var("XDG_CURRENT_DESKTOP").ok()?;
    if !desktop.split(':').any(|name| name == "Workspace") {
        return None;
    }
    let home = std::env::var_os("XDG_CONFIG_HOME").filter(|home| !home.is_empty());
    let home = home.map(std::path::PathBuf::from).or_else(|| {
        let home = std::env::home_dir()?;
        Some(home.join(".config"))
    })?;
    let file = std::fs::read(home.join("workspace/config.json")).unwrap_or_default();
    Some(radius_in(&file))
}

fn radius_in(file: &[u8]) -> f32 {
    let config: serde_json::Value = serde_json::from_slice(file).unwrap_or_default();
    let radius = config["windows"]["radius"].as_f64();
    radius.map_or(ROUND, |radius| radius.clamp(0.0, 64.0) as f32)
}

/// Follows the settings of the desktop.
pub(crate) struct Follower {
    settings: Receiver<Option<Setting>>,
    /// See [`round_by_workspace`].
    round: Option<f32>,
}

impl Follower {
    pub fn new(ctx: &Context) -> Self {
        let (to, settings) = crossbeam_channel::unbounded();
        let on = ctx.clone();
        std::thread::spawn(move || {
            if let Err(error) = listen(&to, &on) {
                // (there is no portal, and the app looks as it does by default)
                eprintln!("The settings of the desktop can't be read: {error}");
            }
        });
        let round = round_by_workspace();
        let mut look = Look::default();
        look.corners = round.unwrap_or(look.corners);
        // It takes a few milliseconds. Without the wait, the window would flash in other colors.
        let end = Instant::now() + Duration::from_millis(200);
        while let Ok(Some(setting)) = settings.recv_deadline(end) {
            change(&mut look, setting);
        }
        set_look(ctx, look);
        let new = Self { settings, round };
        new.tell_round(ctx);
        new
    }

    /// Call at the start of each frame.
    pub fn follow(&mut self, ctx: &Context) {
        let before = look(ctx);
        let mut now = before;
        for setting in self.settings.try_iter().flatten() {
            change(&mut now, setting);
        }
        // (nobody can change it without leaving this window)
        if ctx.input(|i| i.events.contains(&egui::Event::WindowFocused(true))) {
            let round = round_by_workspace();
            if round != self.round {
                self.round = round;
                now.corners = round.unwrap_or(now.corners);
                self.tell_round(ctx);
            }
        }
        if now != before {
            set_look(ctx, now);
        }
    }

    fn tell_round(&self, ctx: &Context) {
        ctx.data_mut(|d| d.insert_temp(cut_id(), self.round.unwrap_or_default()));
    }
}

fn change(look: &mut Look, setting: Setting) {
    match setting {
        Setting::Dark(is_dark) => look.is_dark = is_dark,
        Setting::Accent(accent) => look.accent = accent,
        Setting::Side(side) => look.side = side,
        Setting::Calm(is_calm) => look.is_calm = is_calm,
    }
}

fn cut_id() -> Id {
    Id::unique("kit-cut")
}

/// How much the desktop cuts off the corners of the window itself. The outline has to go along, or
/// it would end before each corner.
pub(crate) fn cut(ctx: &Context) -> f32 {
    ctx.data(|d| d.get_temp(cut_id())).unwrap_or_default()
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
        assert_eq!(read(LOOKS, "color-scheme", 0u32.into()), None);
        assert_eq!(read(LOOKS, "color-scheme", "dark".into()), None);
        let green = Color32::from_rgb(0x3a, 0x94, 0x4a);
        let color = (58.0 / 255.0, 148.0 / 255.0, 74.0 / 255.0);
        assert_eq!(
            read(LOOKS, "accent-color", color.into()),
            Some(Setting::Accent(green))
        );
        assert_eq!(read(LOOKS, "accent-color", (-1.0, -1.0, -1.0).into()), None);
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
    fn the_corners_are_those_of_workspace() {
        assert_eq!(radius_in(b"{\"windows\": {\"radius\": 4}}"), 4.0);
        assert_eq!(radius_in(b"{\"windows\": {\"radius\": 0}}"), 0.0);
        assert_eq!(radius_in(b"{\"windows\": {\"radius\": 900}}"), 64.0);
        for broken in ["", "{", "{}", "[]", "{\"windows\": {\"radius\": \"big\"}}"] {
            assert_eq!(radius_in(broken.as_bytes()), ROUND, "{broken}");
        }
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
