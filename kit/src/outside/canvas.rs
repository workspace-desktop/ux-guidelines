//! Paints with the OpenGL of the window, but into memory.

// From Filespace (https://github.com/workspace-desktop/filespace, commit 62f173e), Apache-2.0.
// Changed for this crate.

use eframe::egui_glow::Painter;
use eframe::glow::{self, HasContext};
use egui::{ClippedPrimitive, TextureId};
use std::cell::RefCell;
use std::collections::HashMap;

/// A second painter, which borrows the textures of the one for the window. It is made for the first
/// menu and then kept, as its shaders take a while. (It must not be destroyed: it would delete the
/// textures. But everything goes with the window.)
pub struct Canvas {
    painter: Painter,
    /// What the textures of the window are called here.
    textures: HashMap<glow::Texture, TextureId>,
}

thread_local! {
    /// OpenGL belongs to the thread of the window.
    static CANVAS: RefCell<Option<Canvas>> = const { RefCell::new(None) };
}

impl Canvas {
    /// Only while `window` paints.
    pub fn with<R>(window: &Painter, paint: impl FnOnce(&mut Self) -> R) -> Result<R, String> {
        CANVAS.with_borrow_mut(|canvas| {
            if canvas.is_none() {
                let painter = Painter::new(window.gl().clone(), "", None, false);
                *canvas = Some(Self {
                    painter: painter.map_err(|e| e.to_string())?,
                    textures: HashMap::new(),
                });
            }
            Ok(paint(canvas.as_mut().expect("it was just made")))
        })
    }

    /// What a texture of `window` is called here.
    pub fn texture(&mut self, window: &Painter, id: TextureId) -> TextureId {
        let Some(texture) = window.texture(id) else {
            return id;
        };
        let register = || self.painter.register_native_texture(texture);
        *self.textures.entry(texture).or_insert_with(register)
    }

    /// The pixels as red, green, blue and alpha, with the lowest row first.
    pub fn paint(
        &mut self,
        [width, height]: [u32; 2],
        scale: f32,
        primitives: &[ClippedPrimitive],
    ) -> Result<Vec<u8>, String> {
        let gl = self.painter.gl().clone();
        let most = self.painter.max_texture_side() as u32;
        if width == 0 || height == 0 || width > most || height > most {
            return Err(format!("{width} × {height} pixels"));
        }
        let mut pixels = vec![0; width as usize * height as usize * 4];
        // SAFETY: the OpenGL of the window is current while it paints. The buffer has the size that
        // is read into it, and everything made here is deleted here.
        unsafe {
            let buffer = gl.create_framebuffer()?;
            let target = gl.create_renderbuffer().inspect_err(|_| {
                gl.delete_framebuffer(buffer);
            })?;
            gl.bind_renderbuffer(glow::RENDERBUFFER, Some(target));
            let (w, h) = (width as i32, height as i32);
            gl.renderbuffer_storage(glow::RENDERBUFFER, glow::RGBA8, w, h);
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(buffer));
            gl.framebuffer_renderbuffer(
                glow::FRAMEBUFFER,
                glow::COLOR_ATTACHMENT0,
                glow::RENDERBUFFER,
                Some(target),
            );
            let status = gl.check_framebuffer_status(glow::FRAMEBUFFER);
            if status == glow::FRAMEBUFFER_COMPLETE {
                self.painter.clear([width, height], [0.0; 4]);
                self.painter
                    .paint_primitives([width, height], scale, primitives);
                gl.pixel_store_i32(glow::PACK_ALIGNMENT, 4);
                gl.read_pixels(
                    0,
                    0,
                    w,
                    h,
                    glow::RGBA,
                    glow::UNSIGNED_BYTE,
                    glow::PixelPackData::Slice(Some(&mut pixels)),
                );
            }
            // (egui paints right onto the window)
            gl.bind_framebuffer(glow::FRAMEBUFFER, self.painter.intermediate_fbo());
            gl.bind_renderbuffer(glow::RENDERBUFFER, None);
            gl.delete_framebuffer(buffer);
            gl.delete_renderbuffer(target);
            match status {
                glow::FRAMEBUFFER_COMPLETE => Ok(pixels),
                _ => Err(format!("framebuffer status {status:#x}")),
            }
        }
    }
}
