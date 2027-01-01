//! The parts that all apps of Workspace share, so that a new app follows the
//! [UX guidelines](https://github.com/workspace-desktop/ux-guidelines/blob/main/guidelines.md)
//! from its first day. Names such as H9 or M7 in the code are the rules in there.
//!
//! An app implements [`App`] and starts with [`run`]. `examples/files.rs` shows all of it.

mod desktop;
mod frame;
pub mod header;
pub mod icon;
pub mod menu;
mod outside;
pub mod style;
pub mod tip;

pub use eframe;
pub use egui;
pub use frame::Side;

use egui::{Context, RawInput, Ui, Vec2};

pub trait App {
    /// Draw the window. Start with a [`header::Header`]: the window has no other title bar.
    fn ui(&mut self, ui: &mut Ui);

    /// The window closes.
    fn on_exit(&mut self) {}
}

/// Open a window and show the app in it, until that closes. `id` is the name of the desktop file
/// of the app, and `size` how large the window is at first, in points.
pub fn run<A: App + 'static>(
    id: &str,
    title: &str,
    size: Vec2,
    app: impl FnOnce(&Context) -> A + 'static,
) -> eframe::Result {
    let viewport = egui::ViewportBuilder::default()
        .with_app_id(id)
        .with_title(title)
        .with_inner_size(size)
        // (H13)
        .with_min_inner_size(Vec2::new(480.0, 360.0))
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
            if let Some(window) = cc.winit_window() {
                outside::install(ctx, window);
            }
            let app = app(ctx);
            let ctx = ctx.clone();
            Ok(Box::new(Shell { app, ctx }))
        }),
    )
}

/// Does for each app what it could forget.
struct Shell<A> {
    app: A,
    ctx: Context,
}

impl<A: App> eframe::App for Shell<A> {
    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        ui.painter()
            .rect_filled(ui.max_rect(), 0.0, ui.visuals().panel_fill);
        self.app.ui(ui);
        frame::edges(ui);
    }

    fn raw_input_hook(&mut self, ctx: &Context, raw: &mut RawInput) {
        outside::inject(ctx, raw);
        frame::release_after_grab(ctx, raw);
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
