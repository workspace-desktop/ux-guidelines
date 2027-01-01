//! Blur behind what lies in front of the window, such as a question. (C10) The graphics card does it,
//! and only in frames that are drawn anyway. What is behind the window itself is up to the desktop.

use crate::look::look;
use eframe::egui_glow::{CallbackFn, Painter as Gl, ShaderVersion};
use eframe::glow::{self, HasContext as _};
use egui::{
    Color32, Context, CornerRadius, Id, PaintCallback, PaintCallbackInfo, Painter, Rect, Shape,
};
use std::sync::{Arc, Mutex};

/// How many pixels of the window are one pixel of the blurred picture, in each direction.
const SMALLER: i32 = 4;

/// How bright what is behind can be, on a dark and on a light surface.
const LIMITS: [[f32; 2]; 2] = [[0.0, 0.45], [0.6, 1.0]];

/// What is behind `rect`, and then the same blurred, with `part` of `color` over it. The shadow goes
/// in between, so that it can't be seen through the surface. Nothing if there is no blur now.
pub(crate) fn behind(
    painter: &Painter,
    rect: Rect,
    round: CornerRadius,
    color: Color32,
    part: f32,
) -> Option<[Shape; 2]> {
    let ctx = painter.ctx();
    let strength = look(ctx).blur;
    let gpu = gpu(ctx);
    if strength <= 0.0 || matches!(*gpu.lock().unwrap(), Gpu::CantDo) {
        return None;
    }
    let callback = |run: CallbackFn| {
        let callback = Arc::new(run);
        Shape::from(PaintCallback { rect, callback })
    };
    let (taking, showing, on) = (gpu.clone(), gpu, ctx.clone());
    // (in points)
    let wide = 2.0 + 1.6 * strength;
    let take = move |info: PaintCallbackInfo, gl: &Gl| {
        let mut gpu = taking.lock().unwrap();
        if let Err(why) = gpu.take(gl, &info, wide) {
            eprintln!("There is no blur: {why}");
            *gpu = Gpu::CantDo;
            on.request_repaint();
        }
    };
    let radius = f32::from(round.nw);
    let show = move |info: PaintCallbackInfo, gl: &Gl| {
        if let Gpu::Ready(parts) = &*showing.lock().unwrap() {
            parts.show(gl, &info, radius, color, part);
        }
    };
    Some([
        callback(CallbackFn::new(take)),
        callback(CallbackFn::new(show)),
    ])
}

/// What all surfaces of the window share.
fn gpu(ctx: &Context) -> Arc<Mutex<Gpu>> {
    let id = Id::unique("kit-blur");
    ctx.data_mut(|d| d.get_temp_mut_or_default::<Arc<Mutex<Gpu>>>(id).clone())
}

#[derive(Default)]
enum Gpu {
    #[default]
    New,
    Ready(Parts),
    /// It is too old. Surfaces are solid then.
    CantDo,
}

struct Parts {
    points: glow::VertexArray,
    blur: glow::Program,
    cover: glow::Program,
    /// Half as large as what is behind, and then twice a quarter of it.
    pictures: [Picture; 3],
    /// What was taken, in pixels from the lower left corner: x, y, width and height.
    taken: [i32; 4],
}

struct Picture {
    texture: glow::Texture,
    frame: glow::Framebuffer,
    size: [i32; 2],
}

const CORNERS: &str = "
out vec2 at;
void main() {
    at = vec2(float((gl_VertexID << 1) & 2), float(gl_VertexID & 2));
    gl_Position = vec4(at * 2.0 - 1.0, 0.0, 1.0);
}";

const BLUR: &str = "
in vec2 at;
out vec4 color;
uniform sampler2D from;
uniform vec2 towards;
uniform float wide;
void main() {
    float gap = max(1.0, wide * 2.5 / 12.0);
    vec3 sum = vec3(0.0);
    float all = 0.0;
    for (int n = -12; n <= 12; n++) {
        float far = float(n) * gap;
        float part = exp(-far * far / (2.0 * wide * wide));
        sum += part * texture(from, at + towards * far).rgb;
        all += part;
    }
    color = vec4(sum / all, 1.0);
}";

/// The colors behind it get stronger, as they do behind real glass. But nothing gets so bright or so
/// dark that the text on it would be hard to read. (C3)
const COVER: &str = "
in vec2 at;
out vec4 color;
uniform sampler2D from;
uniform vec4 where;
uniform vec2 size;
uniform float radius;
uniform vec4 over;
uniform vec2 limits;
void main() {
    vec2 side = abs(at * size - size / 2.0) - (size / 2.0 - radius);
    float far = length(max(side, 0.0)) + min(max(side.x, side.y), 0.0) - radius;
    float inside = clamp(0.5 - far, 0.0, 1.0);
    vec3 back = texture(from, where.xy + at * where.zw).rgb;
    float gray = dot(back, vec3(0.3, 0.59, 0.11));
    back = clamp(clamp(gray, limits.x, limits.y) + (back - gray) * 1.6, 0.0, 1.0);
    color = vec4(mix(back, over.rgb, over.a) * inside, inside);
}";

impl Gpu {
    fn take(&mut self, gl: &Gl, info: &PaintCallbackInfo, wide: f32) -> Result<(), String> {
        if matches!(self, Self::New) {
            *self = Self::Ready(Parts::new(gl.gl())?);
        }
        match self {
            Self::Ready(parts) => parts.take(gl, info, wide * info.pixels_per_point),
            _ => Ok(()),
        }
    }
}

impl Parts {
    fn new(gl: &glow::Context) -> Result<Self, String> {
        let version = ShaderVersion::get(gl);
        if !version.is_new_shader_interface() {
            return Err("the graphics driver is too old".into());
        }
        let start = format!(
            "{}#ifdef GL_ES\nprecision highp float;\n#endif\n",
            version.version_declaration()
        );
        // SAFETY: each object is made in this context, and used only there.
        unsafe {
            let program = |fragment: &str| {
                let program = gl.create_program()?;
                for (kind, text) in [
                    (glow::VERTEX_SHADER, CORNERS),
                    (glow::FRAGMENT_SHADER, fragment),
                ] {
                    let shader = gl.create_shader(kind)?;
                    gl.shader_source(shader, &format!("{start}{text}"));
                    gl.compile_shader(shader);
                    if !gl.get_shader_compile_status(shader) {
                        return Err(gl.get_shader_info_log(shader));
                    }
                    gl.attach_shader(program, shader);
                    // (it goes together with the program)
                    gl.delete_shader(shader);
                }
                gl.link_program(program);
                match gl.get_program_link_status(program) {
                    true => Ok(program),
                    false => Err(gl.get_program_info_log(program)),
                }
            };
            let picture = || -> Result<Picture, String> {
                Ok(Picture {
                    texture: gl.create_texture()?,
                    frame: gl.create_framebuffer()?,
                    size: [0; 2],
                })
            };
            Ok(Self {
                points: gl.create_vertex_array()?,
                blur: program(BLUR)?,
                cover: program(COVER)?,
                pictures: [picture()?, picture()?, picture()?],
                taken: [0; 4],
            })
        }
    }

    fn take(&mut self, gl: &Gl, info: &PaintCallbackInfo, wide: f32) -> Result<(), String> {
        let (window, gl) = (gl.intermediate_fbo(), gl.gl());
        let at = info.viewport_in_pixels();
        // (the blur reaches a little past the edge)
        let more = (wide * 2.5) as i32;
        let [width, height] = info.screen_size_px.map(|side| side as i32);
        let left = (at.left_px - more).clamp(0, width);
        let low = (at.from_bottom_px - more).clamp(0, height);
        let right = (at.left_px + at.width_px + more).clamp(left, width);
        let high = (at.from_bottom_px + at.height_px + more).clamp(low, height);
        let size = [right - left, high - low];
        self.taken = [left, low, size[0], size[1]];
        if size.contains(&0) {
            return Ok(());
        }
        let [half, first, second] = &mut self.pictures;
        half.resize(gl, size.map(|side| (side / 2).max(1)))?;
        for picture in [&mut *first, &mut *second] {
            picture.resize(gl, size.map(|side| (side / SMALLER).max(1)))?;
        }
        // SAFETY: all of it is from this context. egui sets its own state again after this, but for
        // the frame that it draws to.
        unsafe {
            while gl.get_error() != glow::NO_ERROR {}
            gl.disable(glow::SCISSOR_TEST);
            gl.disable(glow::BLEND);
            let smaller = |from, [x, y, right, high]: [i32; 4], to: &Picture| {
                gl.bind_framebuffer(glow::READ_FRAMEBUFFER, from);
                gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER, Some(to.frame));
                let [width, height] = to.size;
                let (what, how) = (glow::COLOR_BUFFER_BIT, glow::LINEAR);
                gl.blit_framebuffer(x, y, right, high, 0, 0, width, height, what, how);
            };
            smaller(window, [left, low, right, high], half);
            smaller(Some(half.frame), [0, 0, half.size[0], half.size[1]], first);
            gl.bind_vertex_array(Some(self.points));
            gl.active_texture(glow::TEXTURE0);
            gl.use_program(Some(self.blur));
            let place = |name| gl.get_uniform_location(self.blur, name);
            gl.uniform_1_i32(place("from").as_ref(), 0);
            gl.uniform_1_f32(place("wide").as_ref(), (wide / SMALLER as f32).max(0.5));
            let [width, height] = first.size;
            gl.viewport(0, 0, width, height);
            for (from, to, towards) in [
                (&*first, &*second, [1.0 / width as f32, 0.0]),
                (&*second, &*first, [0.0, 1.0 / height as f32]),
            ] {
                gl.bind_framebuffer(glow::FRAMEBUFFER, Some(to.frame));
                gl.bind_texture(glow::TEXTURE_2D, Some(from.texture));
                gl.uniform_2_f32(place("towards").as_ref(), towards[0], towards[1]);
                gl.draw_arrays(glow::TRIANGLES, 0, 3);
            }
            gl.bind_framebuffer(glow::FRAMEBUFFER, window);
            match gl.get_error() {
                glow::NO_ERROR => Ok(()),
                error => Err(format!("the graphics driver says {error:#x}")),
            }
        }
    }

    fn show(&self, gl: &Gl, info: &PaintCallbackInfo, radius: f32, color: Color32, part: f32) {
        let gl = gl.gl();
        let at = info.viewport_in_pixels();
        let [left, low, width, height] = self.taken.map(|side| side as f32);
        if width * height == 0.0 {
            return;
        }
        let size = [at.width_px as f32, at.height_px as f32];
        let radius = (radius * info.pixels_per_point).min(size[0].min(size[1]) / 2.0);
        let [r, g, b, _] = color.to_array().map(|part| f32::from(part) / 255.0);
        // SAFETY: as in `take`. The viewport is already that of the surface, and the colors blend as
        // egui has set it.
        unsafe {
            gl.bind_vertex_array(Some(self.points));
            gl.active_texture(glow::TEXTURE0);
            gl.bind_texture(glow::TEXTURE_2D, Some(self.pictures[1].texture));
            gl.use_program(Some(self.cover));
            let place = |name| gl.get_uniform_location(self.cover, name);
            gl.uniform_1_i32(place("from").as_ref(), 0);
            gl.uniform_4_f32(
                place("where").as_ref(),
                (at.left_px as f32 - left) / width,
                (at.from_bottom_px as f32 - low) / height,
                size[0] / width,
                size[1] / height,
            );
            gl.uniform_2_f32(place("size").as_ref(), size[0], size[1]);
            gl.uniform_1_f32(place("radius").as_ref(), radius);
            gl.uniform_4_f32(place("over").as_ref(), r, g, b, part);
            let [dark, light] = LIMITS[usize::from(r + g + b > 1.5)];
            gl.uniform_2_f32(place("limits").as_ref(), dark, light);
            gl.draw_arrays(glow::TRIANGLES, 0, 3);
        }
    }
}

impl Picture {
    fn resize(&mut self, gl: &glow::Context, size: [i32; 2]) -> Result<(), String> {
        if self.size == size {
            return Ok(());
        }
        self.size = size;
        // SAFETY: as in `Parts::take`.
        unsafe {
            let all = glow::TEXTURE_2D;
            gl.bind_texture(all, Some(self.texture));
            let (kind, format) = (glow::RGBA8 as i32, glow::RGBA);
            let empty = glow::PixelUnpackData::Slice(None);
            let [width, height] = size;
            let bytes = glow::UNSIGNED_BYTE;
            gl.tex_image_2d(all, 0, kind, width, height, 0, format, bytes, empty);
            for (what, how) in [
                (glow::TEXTURE_MIN_FILTER, glow::LINEAR),
                (glow::TEXTURE_MAG_FILTER, glow::LINEAR),
                (glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE),
                (glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE),
            ] {
                gl.tex_parameter_i32(all, what, how as i32);
            }
            let (frame, color) = (glow::FRAMEBUFFER, glow::COLOR_ATTACHMENT0);
            gl.bind_framebuffer(frame, Some(self.frame));
            gl.framebuffer_texture_2d(frame, color, all, Some(self.texture), 0);
            match gl.check_framebuffer_status(frame) {
                glow::FRAMEBUFFER_COMPLETE => Ok(()),
                status => Err(format!("the graphics driver says {status:#x}")),
            }
        }
    }
}
