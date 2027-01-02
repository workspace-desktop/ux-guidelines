//! The parts that all apps of Workspace share, so that a new app follows the
//! [UX guidelines](https://github.com/workspace-desktop/ux-guidelines/blob/main/guidelines.md)
//! from its first day. Names such as H9 or M7 in the code are the rules in there.
//!
//! An app implements [`App`] and starts with [`run`]. `examples/files.rs` shows all of it.

mod blur;
pub mod bottom;
mod desktop;
mod frame;
mod frames;
pub mod header;
pub mod icon;
pub mod look;
pub mod menu;
mod middle;
mod outside;
pub mod parts;
pub mod search;
pub mod second;
pub mod sidebar;
pub mod style;
pub mod tabs;
pub mod tip;

pub use eframe;
pub use egui;
pub use egui_phosphor;
pub use frame::Side;

use egui::{Context, RawInput, Ui, Vec2, ViewportCommand};

/// How small a window can get, in points, so twice as many pixels with text at 200%. (H13)
const SMALLEST: Vec2 = Vec2::new(480.0, 360.0);

pub trait App {
    /// Draw the window. Start with a [`header::Header`]: the window has no other title bar.
    fn ui(&mut self, ui: &mut Ui);

    /// The window closes.
    fn on_exit(&mut self) {}
}

/// Open a window and show the app in it, until that closes. `id` is the name of the desktop file
/// of the app, and `size` how large the window is at first, in points. The window looks as the person
/// wants all apps to look, see [`look`].
pub fn run<A: App + 'static>(
    id: &str,
    title: &str,
    size: Vec2,
    app: impl FnOnce(&Context) -> A + 'static,
) -> eframe::Result {
    let is_see_through = desktop::shows_through();
    let viewport = egui::ViewportBuilder::default()
        .with_app_id(id)
        .with_title(title)
        .with_inner_size(size)
        .with_min_inner_size(SMALLEST)
        .with_transparent(is_see_through)
        .with_decorations(false);
    let options = eframe::NativeOptions {
        viewport,
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };
    eframe::run_native(
        id,
        options,
        Box::new(move |cc| {
            let ctx = &cc.egui_ctx;
            style::install(ctx);
            frame::set_see_through(ctx, is_see_through);
            let follower = look::Follower::new(ctx);
            if let Some(window) = cc.winit_window() {
                outside::install(ctx, window);
            }
            let app = app(ctx);
            let ctx = ctx.clone();
            Ok(Box::new(Shell {
                app,
                ctx,
                zoom: 1.0,
                follower,
                frames: frames::Frames::new(),
            }))
        }),
    )
}

/// Does for each app what it could forget.
struct Shell<A> {
    app: A,
    ctx: Context,
    /// For which size of the text the window knows its smallest size.
    zoom: f32,
    follower: look::Follower,
    frames: Option<frames::Frames>,
}

impl<A: App> eframe::App for Shell<A> {
    fn ui(&mut self, ui: &mut Ui, frame: &mut eframe::Frame) {
        if let Some(frames) = &mut self.frames {
            frames.start(frame.info().cpu_usage);
        }
        let zoom = ui.zoom_factor();
        if std::mem::replace(&mut self.zoom, zoom) != zoom {
            ui.send_viewport_cmd(ViewportCommand::MinInnerSize(SMALLEST));
        }
        let corner = frame::corner(ui.ctx());
        style::window(ui.painter(), ui.visuals(), ui.max_rect(), corner);
        self.app.ui(ui);
        frame::edges(ui);
        if let Some(frames) = &mut self.frames {
            frames.end(ui.ctx());
        }
    }

    fn raw_input_hook(&mut self, ctx: &Context, raw: &mut RawInput) {
        self.follower.follow(ctx, raw);
        outside::inject(ctx, raw);
        frame::release_after_grab(ctx, raw);
    }

    /// (what is behind the corners of the window)
    fn clear_color(&self, _: &egui::Visuals) -> [f32; 4] {
        [0.0; 4]
    }

    fn on_exit(&mut self, _: Option<&eframe::glow::Context>) {
        self.app.on_exit();
        outside::close(&self.ctx);
    }
}

/// The example in the readme has to compile.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct Readme;
