//! Tooltips. They also appear for the keyboard, and for what can't be used now. (H6)

// Parts are from Filespace (https://github.com/workspace-desktop/filespace, commit 62f173e),
// Apache-2.0. Changed for this crate.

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
        // (a menu that is open beside it says more)
        let is_in_menu = self.layer_id.order == Order::Foreground;
        let is_covered = Popup::is_any_open(&self.ctx) && !is_in_menu;
        // (egui doesn't say that the arrow keys moved the focus in a menu)
        let is_by_keyboard = match self.focused_via() {
            Some(FocusDirection::None) => is_in_menu && !self.contains_pointer(),
            via => via.is_some(),
        };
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
