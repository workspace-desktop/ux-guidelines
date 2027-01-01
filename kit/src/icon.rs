//! Icons. They are those of Phosphor, which Filespace uses too. The ones here are for commands that
//! many apps have, so that the same command has the same icon everywhere. (M17)

use egui::epaint::text::{FontInsert, FontPriority, InsertFontFamily};
use egui::{Align2, Color32, Context, FontData, FontFamily, FontId, Painter, Rect};
use egui_phosphor::{Variant, regular};

/// One character of the icon font. An app can use any other, see <https://phosphoricons.com>:
/// `Icon(egui_phosphor::regular::GUITAR)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Icon(pub &'static str);

pub const BACK: Icon = Icon(regular::CARET_LEFT);
pub const FORWARD: Icon = Icon(regular::CARET_RIGHT);
pub const UP: Icon = Icon(regular::ARROW_UP);
pub const TO_TOP: Icon = Icon(regular::ARROW_LINE_UP);
pub const TO_BOTTOM: Icon = Icon(regular::ARROW_LINE_DOWN);
pub const GO: Icon = Icon(regular::COMPASS);
pub const MENU: Icon = Icon(regular::LIST);
pub const SEARCH: Icon = Icon(regular::MAGNIFYING_GLASS);
pub const FILTER: Icon = Icon(regular::FUNNEL);
pub const VIEW: Icon = Icon(regular::EYE);
pub const SPLIT: Icon = Icon(regular::SQUARE_SPLIT_HORIZONTAL);
pub const TOOLS: Icon = Icon(regular::WRENCH);
pub const CHANGE: Icon = Icon(regular::SLIDERS_HORIZONTAL);
pub const OPEN: Icon = Icon(regular::FOLDER_OPEN);
pub const NEW_WINDOW: Icon = Icon(regular::APP_WINDOW);
pub const TERMINAL: Icon = Icon(regular::TERMINAL_WINDOW);
pub const CUT: Icon = Icon(regular::SCISSORS);
pub const COPY: Icon = Icon(regular::COPY);
pub const PASTE: Icon = Icon(regular::CLIPBOARD);
pub const PATH: Icon = Icon(regular::PATH);
pub const NAME: Icon = Icon(regular::TEXT_T);
pub const RENAME: Icon = Icon(regular::PENCIL_SIMPLE);
pub const TRASH: Icon = Icon(regular::TRASH);
pub const PROPERTIES: Icon = Icon(regular::INFO);
pub const FOLDER: Icon = Icon(regular::FOLDER);
pub const NEW_FOLDER: Icon = Icon(regular::FOLDER_PLUS);
pub const FILE: Icon = Icon(regular::FILE);
pub const CLOSE: Icon = Icon(regular::X);
pub const ADD: Icon = Icon(regular::PLUS);
pub const SAVE: Icon = Icon(regular::FLOPPY_DISK);
pub const UNDO: Icon = Icon(regular::ARROW_COUNTER_CLOCKWISE);
pub const SETTINGS: Icon = Icon(regular::GEAR);
pub const SIDEBAR: Icon = Icon(regular::SIDEBAR_SIMPLE);
pub const PIN: Icon = Icon(regular::PUSH_PIN);
pub const TILES: Icon = Icon(regular::SQUARES_FOUR);
pub const CALENDAR: Icon = Icon(regular::CALENDAR_BLANK);
pub const TODAY: Icon = Icon(regular::CALENDAR_DOT);
pub const STAR: Icon = Icon(regular::STAR);
/// A few more commands, for what is open.
pub const DOTS: Icon = Icon(regular::DOTS_THREE_VERTICAL);
pub const HELP: Icon = Icon(regular::QUESTION);
/// What something says: that it worked, that it needs attention, and that it failed.
pub const GOOD: Icon = Icon(regular::CHECK_CIRCLE);
pub const WARNING: Icon = Icon(regular::WARNING);
pub const BAD: Icon = Icon(regular::WARNING_OCTAGON);

pub(crate) const MINIMIZE: Icon = Icon(regular::MINUS);
pub(crate) const MAXIMIZE: Icon = Icon(regular::SQUARE);
pub(crate) const RESTORE: Icon = Icon(regular::COPY_SIMPLE);
pub(crate) const MOVE: Icon = Icon(regular::ARROWS_OUT_CARDINAL);
pub(crate) const RESIZE: Icon = Icon(regular::ARROWS_OUT);
pub(crate) const ON: Icon = Icon(regular::CHECK_SQUARE);
pub(crate) const OFF: Icon = Icon(regular::SQUARE);
pub(crate) const CHOSEN: Icon = Icon(regular::RADIO_BUTTON);
pub(crate) const NOT_CHOSEN: Icon = Icon(regular::CIRCLE);
pub(crate) const CHECK: Icon = Icon(regular::CHECK_FAT);
pub(crate) const DOWN: Icon = Icon(regular::CARET_DOWN);
pub(crate) const PINNED: Icon = Icon(regular::PUSH_PIN_SLASH);
pub(crate) const LEFT: Icon = Icon(regular::ARROW_LEFT);
pub(crate) const RIGHT: Icon = Icon(regular::ARROW_RIGHT);
pub(crate) const CLOSE_OTHERS: Icon = Icon(regular::X_SQUARE);
pub(crate) const ABOVE: Icon = Icon(regular::CARET_UP);
/// A page outside of the app.
pub(crate) const OUTSIDE: Icon = Icon(regular::ARROW_UP_RIGHT);
pub(crate) const WAIT: Icon = Icon(regular::HOURGLASS_MEDIUM);
pub(crate) const SHOW: Icon = Icon(regular::EYE);
pub(crate) const HIDE: Icon = Icon(regular::EYE_SLASH);
/// The mark of an entry that has a submenu.
pub(crate) const MORE: Icon = Icon(regular::CARET_RIGHT);
/// For what had no room, if the main menu isn't in the bar. (M11)
pub(crate) const REST: Icon = Icon(regular::DOTS_THREE_VERTICAL);

const FONT: &str = "kit-icons";

/// The font of all words: Adwaita Sans, under the SIL Open Font License. Its license is beside it.
const WORDS: &[u8] = include_bytes!("../assets/adwaita-sans/AdwaitaSans-Regular.ttf");

pub(crate) fn install(ctx: &Context) {
    ctx.add_font(FontInsert {
        name: "Adwaita Sans".into(),
        data: FontData::from_static(WORDS),
        families: vec![InsertFontFamily {
            family: FontFamily::Proportional,
            priority: FontPriority::Highest,
        }],
    });
    ctx.add_font(FontInsert {
        name: FONT.into(),
        data: FontData::from_static(Variant::Regular.font_bytes()),
        families: vec![InsertFontFamily {
            family: FontFamily::Name(FONT.into()),
            priority: FontPriority::Highest,
        }],
    });
}

impl Icon {
    /// The character that it is, in white.
    pub(crate) fn galley(self, painter: &Painter, size: f32) -> std::sync::Arc<egui::Galley> {
        let font = FontId::new(size, FontFamily::Name(FONT.into()));
        painter.layout_no_wrap(self.0.into(), font, Color32::WHITE)
    }

    /// Draw it in the middle of `rect`, this large.
    pub fn paint(self, painter: &Painter, rect: Rect, size: f32, color: Color32) {
        let font = FontId::new(size, FontFamily::Name(FONT.into()));
        painter.text(rect.center(), Align2::CENTER_CENTER, self.0, font, color);
    }
}
