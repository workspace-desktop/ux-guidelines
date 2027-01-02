use super::card::icon_of;
use super::choice::name_above;
use super::{keep, kept, lines, own_id, room, text};
use crate::icon::{self, Icon};
use crate::style::{self, Kind, accent, color, dim, hollow, off, raised};
use crate::tip::Tip;
use egui::{
    Align2, CursorIcon, Frame, Id, Key, Margin, Modifiers, Rect, Response, RichText, Role,
    ScrollArea, Sense, StrokeKind, TextEdit, TextStyle, Ui, UiBuilder, WidgetInfo, pos2, vec2,
};

/// Above and below several lines of text.
const ABOVE: f32 = 8.0;

/// A line that people write, or a few of them.
#[must_use = "it is only there after `show`"]
pub struct Field<'a> {
    name: &'a str,
    text: &'a mut String,
    hint: &'a str,
    icon: Option<Icon>,
    id: Option<Id>,
    /// It has a button that empties it, and Escape does the same.
    clears: bool,
    is_secret: bool,
    width: f32,
    /// There is a row for what is wrong, and that.
    problem: Option<Option<&'a str>>,
    missing: Option<&'a str>,
    is_bare: bool,
    rows: usize,
    /// Room at the end for something else.
    pub(super) end: f32,
}

impl<'a> Field<'a> {
    /// `name` is above the field, such as "Name of the folder".
    pub fn new(name: &'a str, text: &'a mut String) -> Self {
        Self {
            name,
            text,
            hint: "",
            icon: None,
            id: None,
            clears: false,
            is_secret: false,
            width: 260.0,
            problem: None,
            missing: None,
            is_bare: false,
            rows: 1,
            end: 0.0,
        }
    }

    /// A field that shortens what is below it. Its name is in it as long as it is empty.
    pub fn search(name: &'a str, text: &'a mut String) -> Self {
        Self {
            hint: name,
            icon: Some(icon::SEARCH),
            clears: true,
            is_bare: true,
            ..Self::new(name, text)
        }
    }

    /// An example of what to write. It is gone as soon as somebody writes, so it never says
    /// anything that people need.
    pub fn hint(mut self, hint: &'a str) -> Self {
        self.hint = hint;
        self
    }

    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// A password. A button shows it.
    pub fn secret(mut self) -> Self {
        self.is_secret = true;
        self
    }

    /// Room for so many lines. Enter starts a new one, and what doesn't fit scrolls.
    pub fn lines(mut self, rows: usize) -> Self {
        self.rows = rows.max(1);
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// What is wrong and what to do, such as "This name is taken. Choose another." (Q5) Call it with
    /// nothing if all is well: the field then keeps the room for one line. (N3) Longer text needs
    /// more lines, which push what is below.
    pub fn problem(mut self, problem: Option<&'a str>) -> Self {
        self.problem = Some(problem);
        self
    }

    /// See [`super::Button::needs`].
    pub fn needs(mut self, has: bool, missing: &'a str) -> Self {
        if !has {
            self.missing.get_or_insert(missing);
        }
        self
    }

    pub(crate) fn id(mut self, id: Id) -> Self {
        self.id = Some(id);
        self
    }

    /// Only screen readers get the name.
    pub(super) fn bare(mut self) -> Self {
        self.is_bare = true;
        self
    }

    /// Returns what egui says about the text: `changed`, `has_focus` or `lost_focus`.
    pub fn show(mut self, ui: &mut Ui) -> Response {
        // (several lines would show it)
        if self.is_secret {
            self.rows = 1;
        }
        if !self.is_bare {
            name_above(ui, self.name);
        }
        let width = self.width.min(room(ui));
        let id = self.id.unwrap_or_else(|| own_id(ui, self.name));
        let high = match self.rows {
            1 => ui.spacing().interact_size.y,
            rows => rows as f32 * ui.text_style_height(&TextStyle::Body) + 2.0 * ABOVE,
        };
        let (_, rect) = ui.allocate_space(vec2(width, high));
        let problem = self.problem;
        let can_run = self.missing.is_none();
        let edit = match self.rows {
            2.. if can_run => self.many(ui, id, rect),
            _ => self.id(id).at(ui, rect, rect),
        };
        if can_run && super::dialog::takes_keyboard(ui) {
            edit.request_focus();
        }
        if let Some(problem) = problem {
            const ICON: f32 = 21.0;
            let most = room(ui).min(width.max(380.0)) - ICON;
            let words = lines(ui, problem.unwrap_or_default(), most);
            let size = vec2(words.size().x + ICON, words.size().y.max(18.0));
            let (_, row) = ui.allocate_space(size);
            if let Some(problem) = problem {
                let color = color(ui.visuals(), Kind::Bad);
                let slot = Rect::from_min_size(row.min, vec2(16.0, 18.0));
                if let Some(icon) = icon_of(Kind::Bad) {
                    icon.paint(ui.painter(), slot, 15.0, color);
                }
                let at = pos2(row.left() + ICON, row.center().y);
                let at = Align2::LEFT_CENTER.anchor_size(at, words.size());
                let label = ui.interact(at, id.with("problem"), Sense::hover());
                label.widget_info(|| WidgetInfo::labeled(Role::Alert, true, problem));
                ui.painter()
                    .galley(at.min, words, ui.visuals().text_color());
            }
        }
        edit
    }

    /// Several lines of text, which scroll if there are more.
    fn many(self, ui: &mut Ui, id: Id, rect: Rect) -> Response {
        let visuals = ui.visuals().clone();
        let round = style::round(ui.ctx(), 9.0);
        let around = ui.interact(rect, id.with("around"), Sense::CLICK);
        let edge = self.problem.flatten().map(|_| color(&visuals, Kind::Bad));
        hollow(ui.painter(), &visuals, rect, round, edge);
        let inner = rect.shrink2(vec2(0.0, 1.0));
        let mut inside = ui.new_child(UiBuilder::new().max_rect(inner).id_salt(id));
        inside.set_clip_rect(ui.clip_rect().intersect(inner));
        let area = ScrollArea::vertical().auto_shrink(false).id_salt(id);
        let edit = area.show(&mut inside, |ui| {
            let margin = Margin::symmetric(11, ABOVE as i8 - 1);
            let edit = TextEdit::multiline(self.text)
                .id(id)
                .frame(Frame::NONE.inner_margin(margin))
                .desired_width(f32::INFINITY)
                .min_size(vec2(0.0, inner.height()))
                .hint_text(RichText::new(self.hint).color(dim(&visuals)));
            ui.add(edit)
        });
        let edit = edit.inner;
        edit.widget_info(|| WidgetInfo::labeled(Role::MultilineTextInput, true, self.name));
        if edit.has_focus() {
            let ring = style::field_ring(&visuals);
            ui.painter()
                .rect_stroke(rect, round, ring, StrokeKind::Inside);
        }
        if around.on_hover_cursor(CursorIcon::Text).clicked() {
            edit.request_focus();
        }
        edit
    }

    /// The field itself in `rect`. A click anywhere in `around` goes to the text.
    pub(crate) fn at(self, ui: &mut Ui, rect: Rect, around: Rect) -> Response {
        let id = self.id.unwrap_or(ui.scope_id().with(self.name));
        let visuals = ui.visuals().clone();
        let can_run = self.missing.is_none();
        let (has_focus, is_on) = (
            ui.memory(|memory| memory.has_focus(id)),
            !self.text.is_empty(),
        );
        let round = style::round(ui.ctx(), (rect.height() * 0.27).min(9.2));
        // (all around the text, which is smaller than what people aim at)
        let room = ui.interact(around, id.with("around"), Sense::CLICK);
        let painter = ui.painter();
        let edge = match &self.problem {
            Some(Some(_)) => Some(color(&visuals, Kind::Bad)),
            _ => None,
        };
        match can_run {
            true => hollow(painter, &visuals, rect, round, edge),
            false => super::flat(painter, &visuals, rect, round),
        }
        if has_focus {
            let ring = style::field_ring(&visuals);
            painter.rect_stroke(rect, round, ring, StrokeKind::Inside);
        }
        let side = rect.height();
        let slot = |x: f32| Rect::from_min_size(pos2(x, rect.top()), vec2(side, side));
        let mut inner = rect;
        match self.icon {
            Some(icon) => {
                let color = match is_on && self.clears {
                    _ if !can_run => off(&visuals),
                    true => accent(&visuals),
                    false => dim(&visuals),
                };
                icon.paint(painter, slot(rect.left()), 16.0, color);
                inner.min.x += side;
            }
            None => inner.min.x += 11.0,
        }
        let has_button = (self.clears && is_on || self.is_secret) && can_run;
        inner.max.x -= self.end + if has_button { side } else { 8.0 };
        if !can_run {
            let words = match (is_on, self.is_secret) {
                (false, _) => self.hint.to_owned(),
                (_, true) => "•".repeat(self.text.chars().count()),
                _ => self.text.clone(),
            };
            let words = text(ui, &words);
            let at = Align2::LEFT_CENTER.anchor_size(inner.left_center(), words.size());
            let clipped = ui.painter().with_clip_rect(inner);
            clipped.galley(at.min, words, off(&visuals));
            let item = ui.interact(rect, id, Sense::click());
            item.widget_info(|| WidgetInfo::labeled(Role::TextInput, false, self.name));
            super::focus_ring(ui, &item, rect, round);
            return item.tip(self.missing.unwrap_or_default());
        }
        let is_shown = id.with("is shown");
        // (a password that was away, such as in a dialog, is hidden again)
        let mut shows = kept::<bool>(ui.ctx(), is_shown).unwrap_or(false);
        let edit = TextEdit::singleline(self.text)
            .id(id)
            .frame(Frame::NONE)
            .align(Align2::LEFT_CENTER)
            .margin(Margin::ZERO)
            .password(self.is_secret && !shows)
            .min_size(inner.size())
            .hint_text(RichText::new(self.hint).color(dim(&visuals)));
        // (otherwise it gets higher than there is room for)
        // (in a place of its own, or what comes next would start at the end of the text and not at that
        // of the field)
        let mut inside = ui.new_child(UiBuilder::new().max_rect(inner).id_salt(id));
        inside.spacing_mut().interact_size.y = side;
        let mut edit = inside.put(inner, edit);
        let role = match self.is_secret && !shows {
            true => Role::PasswordInput,
            false => Role::TextInput,
        };
        edit.widget_info(|| WidgetInfo::labeled(role, true, self.name));
        let is_escape = self.clears && ui.input(|i| i.key_pressed(Key::Escape));
        let mut clears = edit.lost_focus() && is_escape;
        let mut types = room.on_hover_cursor(CursorIcon::Text).clicked();
        if has_button {
            let shape = slot(rect.right() - side);
            let mut area = around;
            (area.min.x, area.max.x) = (shape.left(), shape.right());
            let (icon, name, tip) = match (self.is_secret, shows) {
                (false, _) => (icon::CLOSE, "Clear", "Clear (Escape)"),
                (_, false) => (icon::SHOW, "Show the password", "Show the password"),
                (_, true) => (icon::HIDE, "Hide the password", "Hide the password"),
            };
            let button = ui.interact(area, id.with("button"), Sense::click());
            button.widget_info(|| WidgetInfo::labeled(Role::Button, true, name));
            let (painter, shape) = (ui.painter(), shape.shrink(side * 0.14));
            let round = style::round(ui.ctx(), 5.0);
            if button.hovered() {
                painter.add(raised(painter, &visuals, shape, round, 0.16));
            }
            super::focus_ring(ui, &button, shape, round);
            icon.paint(painter, shape, side * 0.46, visuals.text_color());
            if self.is_secret {
                shows ^= button.clicked();
                keep(ui.ctx(), is_shown, shows);
            } else {
                // (the button is gone after that, so the keyboard goes back to the text)
                types |= button.clicked();
                clears |= button.clicked() || button.lost_focus() && is_escape;
            }
            button.tip(tip);
        }
        if clears && is_on {
            // (so that the same Escape doesn't also close the dialog)
            ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
            self.text.clear();
            edit.mark_changed();
        }
        if types {
            edit.request_focus();
        }
        edit
    }
}
