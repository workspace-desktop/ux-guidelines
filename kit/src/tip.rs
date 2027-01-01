//! Tooltips. They also appear for the keyboard, and for what can't be used now. (H6)

use crate::outside;
use egui::{FocusDirection, Order, Popup, Response, Tooltip, WidgetText};

pub trait Tip {
    /// Show this while the pointer rests here, or while the keyboard has moved here.
    fn tip(self, text: impl Into<WidgetText>) -> Response;
}

impl Tip for Response {
    fn tip(self, text: impl Into<WidgetText>) -> Response {
        let text = text.into();
        if text.is_empty() {
            return self;
        }
        let is_by_keyboard = self
            .focused_via()
            .is_some_and(|via| via != FocusDirection::None);
        // (a menu that is open beside it says more)
        let is_in_menu = self.layer_id.order == Order::Foreground;
        let is_covered = Popup::is_any_open(&self.ctx) && !is_in_menu;
        outside::tooltip(&self, |item| {
            let mut tooltip = Tooltip::for_enabled(item);
            if is_by_keyboard && !is_covered {
                tooltip.popup = tooltip.popup.open(true);
            }
            tooltip.show(|ui| {
                // (as `on_hover_text` does)
                ui.set_max_width(ui.spacing().tooltip_width);
                ui.label(text);
            });
        });
        self
    }
}
