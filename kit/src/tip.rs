//! Tooltips. They also appear for the keyboard, and for what can't be used now. (H6) Most of them are
//! a few words. A [`Hint`] is for what takes more than a line to explain: it has a picture, which can
//! move.

// Parts are from Filespace (https://github.com/workspace-desktop/filespace, commit 62f173e),
// Apache-2.0. Changed for this crate.

use crate::look::look;
use crate::{icon, outside, parts, style};
use egui::{
    Context, FocusDirection, FontId, Frame, Id, Key, Margin, Modifiers, Order, Popup, Rect,
    Response, RichText, Role, Sense, Tooltip, Ui, Vec2, WidgetInfo, WidgetText, vec2,
};
use std::sync::Arc;
use std::time::Duration;

pub trait Tip {
    /// Show this while the pointer rests here, or while the keyboard has moved here.
    fn tip(self, text: impl Into<WidgetText>) -> Response;
    /// The same with a picture, for something that is hard to explain.
    fn hint(self, hint: &Hint) -> Response;
}

/// It is there now, without waiting for the pointer.
pub(crate) fn tip_now(item: Response, text: impl Into<WidgetText>) -> Response {
    words(item, true, text.into())
}

fn words(item: Response, is_open: bool, text: WidgetText) -> Response {
    if text.is_empty() {
        return item;
    }
    show(item, is_open, |ui| {
        // (as `on_hover_text` does)
        ui.set_max_width(ui.spacing().tooltip_width);
        ui.label(text);
    })
}

impl Tip for Response {
    fn tip(self, text: impl Into<WidgetText>) -> Response {
        words(self, false, text.into())
    }

    fn hint(self, hint: &Hint) -> Response {
        show(self, false, |ui| hint.contents(ui))
    }
}

fn show(item: Response, is_open: bool, add: impl FnOnce(&mut Ui)) -> Response {
    // (a menu that is open beside it says more)
    let is_in_menu = item.layer_id.order == Order::Foreground;
    let is_covered = Popup::is_any_open(&item.ctx) && !is_in_menu;
    // (egui doesn't say that the arrow keys moved the focus in a menu)
    let is_by_keyboard = match item.focused_via() {
        Some(FocusDirection::None) => is_in_menu && !item.contains_pointer(),
        via => via.is_some(),
    };
    outside::tooltip(&item, |item| {
        let mut tooltip = Tooltip::for_enabled(item);
        if (is_by_keyboard || is_open) && !is_covered {
            tooltip.popup = tooltip.popup.open(true);
        }
        tooltip.show(|ui| {
            let around = Frame::NONE.inner_margin(Margin::symmetric(5, 3));
            around.show(ui, add);
        });
    });
    item
}

type Paint = Arc<dyn Fn(&Ui, Rect, f32) + Send + Sync>;

/// A tooltip that explains something with a picture. Use it when words alone would need more than a
/// line, such as for what "Merge" does with two folders. (H21) The words have to say all of it, too:
/// not everybody sees the picture.
#[derive(Clone)]
pub struct Hint {
    title: String,
    words: String,
    picture: Option<(Vec2, f32, Paint)>,
}

impl Hint {
    const WIDTH: f32 = 280.0;

    pub fn new(title: impl Into<String>, words: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            words: words.into(),
            picture: None,
        }
    }

    /// `paint` draws it in its rectangle. It also gets how many seconds the hint has been open.
    /// People who want no animations see it as it is after `still` seconds. (C5)
    pub fn picture(
        mut self,
        size: Vec2,
        still: f32,
        paint: impl Fn(&Ui, Rect, f32) + Send + Sync + 'static,
    ) -> Self {
        self.picture = Some((size, still, Arc::new(paint)));
        self
    }

    /// The same with another title, if there is one.
    pub(crate) fn titled(mut self, title: String) -> Self {
        if !title.is_empty() {
            self.title = title;
        }
        self
    }

    fn contents(&self, ui: &mut Ui) {
        ui.set_max_width(Self::WIDTH);
        ui.spacing_mut().item_spacing.y = 6.0;
        if let Some((size, still, paint)) = &self.picture {
            let size = *size * (Self::WIDTH / size.x).min(1.0);
            let (_, rect) = ui.allocate_space(vec2(Self::WIDTH, size.y));
            let round = style::round(ui.ctx(), 8.0);
            style::hollow(ui.painter(), ui.visuals(), rect, round, None);
            let time = match look(ui.ctx()).is_calm {
                true => *still,
                false => {
                    ui.ctx().request_repaint_after(Duration::from_millis(33));
                    since(ui.ctx(), Id::unique("kit-hint").with(&self.title))
                }
            };
            paint(ui, Rect::from_center_size(rect.center(), size), time);
        }
        ui.label(RichText::new(&self.title).font(FontId::proportional(15.0)));
        ui.label(RichText::new(&self.words).color(style::dim(ui.visuals())));
    }

    /// A question mark beside something that is hard to understand. It shows the hint while the
    /// pointer is on it, and after a click or with the keyboard.
    pub fn mark(&self, ui: &mut Ui) {
        // (S4)
        const SIZE: f32 = 28.0;
        let id = parts::own_id(ui, &self.title);
        let (_, rect) = ui.allocate_space(Vec2::splat(SIZE));
        let item = ui.interact(rect, id, Sense::click());
        let name = format!("{}: {}", self.title, self.words);
        item.widget_info(|| WidgetInfo::labeled(Role::Button, true, &name));
        if item.clicked() {
            item.request_focus();
        }
        let visuals = ui.visuals();
        let color = match item.hovered() || item.has_focus() {
            true => visuals.text_color(),
            false => style::dim(visuals),
        };
        icon::HELP.paint(ui.painter(), rect, 20.0, color);
        if style::has_ring(&item) {
            let round = style::round(ui.ctx(), SIZE / 2.0);
            let ring = style::ring(visuals);
            let inside = egui::StrokeKind::Inside;
            ui.painter().rect_stroke(rect, round, ring, inside);
        }
        let is_open = item.has_focus();
        // (Escape closes only this, and not also the question that it is in. egui has already taken
        // the focus away.)
        let shown = id.with("shown");
        if parts::kept::<()>(ui.ctx(), shown).is_some() && !is_open {
            ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
        }
        if is_open {
            parts::keep(ui.ctx(), shown, ());
        }
        show(item, is_open, |ui| self.contents(ui));
    }
}

/// How many seconds it has been there without a break.
fn since(ctx: &Context, id: Id) -> f32 {
    let (now, frame) = (ctx.input(|i| i.time), ctx.cumulative_frame_nr());
    ctx.data_mut(|d| {
        let was = d.get_temp::<(f64, u64)>(id);
        let was = was.filter(|(_, last)| last + 1 >= frame);
        let start = was.map_or(now, |(start, _)| start);
        d.insert_temp(id, (start, frame));
        (now - start) as f32
    })
}
