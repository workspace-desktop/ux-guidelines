//! Colors and sizes, for light and dark. (winit doesn't know yet which of them the desktop uses on
//! Linux, so a window is dark until the app calls [`Context::set_theme`].)

use egui::{Color32, Context, CornerRadius, Stroke, Theme, Visuals, vec2};

/// How strong a mark is: a part of the text color over the background.
pub(crate) fn mark(visuals: &Visuals, part: f32) -> Color32 {
    visuals.panel_fill.lerp_to_gamma(visuals.text_color(), part)
}

/// For text that says something less important. It can still be read well.
pub(crate) fn dim(visuals: &Visuals) -> Color32 {
    mark(visuals, 0.68)
}

/// For text that can't be used now.
pub(crate) fn off(visuals: &Visuals) -> Color32 {
    mark(visuals, 0.5)
}

/// The ring around what has the keyboard focus. (K6)
pub(crate) fn ring(visuals: &Visuals) -> Stroke {
    let color = match visuals.dark_mode {
        true => Color32::from_rgb(0x6f, 0xa5, 0xff),
        false => Color32::from_rgb(0x1f, 0x5f, 0xc6),
    };
    Stroke::new(2.0, color)
}

pub(crate) fn install(ctx: &Context) {
    for theme in [Theme::Light, Theme::Dark] {
        ctx.style_mut_of(theme, |style| {
            let v = &mut style.visuals;
            let (back, text) = match theme {
                Theme::Light => (Color32::WHITE, Color32::from_rgb(0x1b, 0x1b, 0x1f)),
                Theme::Dark => (
                    Color32::from_rgb(0x1a, 0x1a, 0x1c),
                    Color32::from_rgb(0xf2, 0xf2, 0xf4),
                ),
            };
            v.override_text_color = Some(text);
            (v.panel_fill, v.window_fill) = (back, back);
            v.window_stroke = Stroke::new(1.0, mark(v, 0.35));
            v.menu_corner_radius = CornerRadius::same(10);
            v.popup_shadow.blur = 18;
            v.popup_shadow.offset = [0, 5];
            // (S1 to S3)
            v.widgets.inactive.fg_stroke.color = mark(v, 0.55);
            let scroll = &mut style.spacing.scroll;
            scroll.floating = false;
            scroll.bar_width = 8.0;
            scroll.bar_inner_margin = 2.0;
            scroll.bar_outer_margin = 2.0;
            scroll.handle_min_length = 40.0;
            // (S4)
            style.spacing.interact_size = vec2(34.0, 34.0);
            // (C5)
            style.animation_time = 0.1;
        });
    }
    ctx.options_mut(|options| {
        // A click counts however long the button was down. (S6)
        options.input_options.max_click_duration = f64::INFINITY;
    });
}
