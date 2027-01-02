# Workspace kit

The parts that all apps of Workspace share, in Rust with [egui](https://github.com/emilk/egui). They follow the [UX guidelines](../guidelines.md), so a new app looks and works right from its first day.

It has the window with its header bar, tabs, sidebar, search and bottom bar, menus that can leave the window, and what goes in between: lists, tables, buttons, text fields, choices, cards, notices and questions.

![A small window of a file manager. Its main menu is open, and a submenu reaches past the edge of the window.](menu.png)

## Try it

```sh
cd kit
cargo run --example files
cargo run --example files -- 480 360
cargo run --example parts
```

The first example is a file manager that only pretends, with tabs, a sidebar, a search and a table. It never touches your files. The second command opens it in the smallest size, where the buttons move to the main menu and the menus leave the window. "Appearance" in the main menu lets you try what the desktop sets for all apps: light colors, window buttons on the left, the corners and the accent color. It also has the menu bar, which no desktop can choose yet.

![The example: tabs in the header bar, the path below it, a sidebar with places, and a table with three files chosen.](files.png)

The third command opens a page with every part of the kit in each of its states. It can change the look too, also the font. That is only for trying: the kit uses Adwaita Sans.

![Some of the parts: a calendar, buttons, files at work, a number, a color, choices and a table.](parts.png)

You need Rust 1.95 or newer, and Wayland or X11. On Ubuntu, install `build-essential`, `pkg-config`, `libxkbcommon-dev` and `libxkbcommon-x11-dev` first.

## Use it in an app

```toml
[dependencies]
workspace-kit = { git = "https://github.com/workspace-desktop/ux-guidelines", rev = "<commit>" }
```

An app says what it can do. The kit draws it, and the keys of each command in the main menu work by themselves:

```rust,no_run
use workspace_kit::{App, eframe, egui, header::Header, icon, menu::Command};

#[derive(Clone, PartialEq)]
enum Do {
    New,
}

struct Notes;

impl App for Notes {
    fn ui(&mut self, ui: &mut egui::Ui) {
        let new = Command::new(Do::New, "New note")
            .icon(icon::FILE)
            .keys(egui::Modifiers::COMMAND, egui::Key::N);
        let menu = [new.clone().into()];
        let chosen = Header::new("Shopping list", &menu).actions([new]).show(ui);
        if let Some(Do::New) = chosen {
            // make a new note
        }
    }
}

fn main() -> eframe::Result {
    workspace_kit::run("org.example.Notes", "Notes", egui::vec2(800.0, 480.0), |_| Notes)
}
```

Use the `egui` and `eframe` that the kit passes on, so that the versions match. [examples/files.rs](examples/files.rs) also shows tabs, the sidebar, the search, the second row, the bottom bar and right-click menus. Every command needs an icon. `icon` has those that many apps share, and any other from [Phosphor](https://phosphoricons.com) works too.

## Parts for the content

They are in `parts`, and [examples/parts.rs](examples/parts.rs) uses each of them. They take their colors and corners from the desktop, so an app sets neither.

```rust,no_run
use workspace_kit::egui::Ui;
use workspace_kit::parts::{Button, Check, Field, OneOf, card, heading};

fn page(ui: &mut Ui, name: &mut String, sort: &mut u8, hidden: &mut bool) {
    card(ui, |ui| {
        heading(ui, "New folder");
        Field::new("Name", name).hint("Tax 2027").show(ui);
        OneOf::new("Sort by", sort, [(0, "Name"), (1, "Size")]).radios(ui);
        Check::new("Hidden files", hidden).show(ui);
        let create = Button::new("Create").important();
        if create.needs(!name.is_empty(), "Write a name first").show(ui) {
            // make the folder
        }
    });
}
```

| Part | What it is for | Rules |
| --- | --- | --- |
| `Button` | Plain, important, dangerous or without a surface, with an icon or only an icon. It can be busy, and `needs` dims it and says what is missing. `menu` opens a menu, and `split` has a second half with other ways to do the same | H5, H6, N2, Q3, Q4, Q6 |
| `Check` | Something that is on or off: `switch` for what happens at once, and `show` draws a checkbox | C1, F9 |
| `OneOf` | One of several: radio buttons, tabs, or a list that can leave the window, is as high as what is in it, and has a search if it is long | F9, K5, M7, N2 |
| `Field` | A line of text, a password or a search, or longer text with `lines`. It keeps room for what is wrong | N3, Q5 |
| `Number` | An exact number, to type or to change with plus and minus, with limits and a unit | K5, N2 |
| `PickColor` | A color from a palette, from an area for all colors, or typed as a code | K5, N2 |
| `Slider` | A number that people choose by feel | K5 |
| `card`, `heading`, `line`, `badge` | Things that belong together, and a word about something | C1 |
| `Progress`, `spinner` | Something that takes a while | C5, C14, Q6 |
| `fold` | Something that isn't needed all the time, below its name | F4 |
| `banner`, `empty`, `link` | A message that stays at the top of a page, a page with nothing in it, and a link to the web | N3, Q5 |
| `person` | The picture of a person, or the first letters of the name | C1 |
| `About`, `shortcuts` | The windows that every app has: what it is, and all of its keys with a search | K8 |
| `Calendar`, `Day` | A month to look at or to choose a day, with dots for events, limits and the numbers of the weeks. `field` is a button that opens it. Names and the start of the week come from the region | C1, K5, N2 |
| `Thing` | Something that people have, such as a file, as a tile or as a row. Its picture shows what happens to it: it builds up, gets crumpled or gets squeezed. A `Folder` has pictures of what is in it, as in Filespace, and they move along. With `Picture::paint`, an app can do the same in layouts of its own | C5, N2, Q9 |
| `List`, `Picked`, `Order` | Things that people can choose: a list, a table with columns, a tree or a grid. It works with Ctrl, Shift, the arrow keys and a frame around things, gives a new name in place, and has a right-click menu, also when it is empty. A million things are no problem | K5, M5, S7, S8 |
| `Split` | Two views with a line between them that people can move | T6 |
| `Notices` | What has just happened, with a button such as "Undo". They slide in from the edge that is closest to the pointer or the focus, and all of them stay together. An error stays until somebody closes it | N3, Q1, Q2, Q8 |
| `Dialog` | A question or a small form. People can move it, and it doesn't lock the window. If one of its buttons is a `danger`, Enter presses none of them at first | C12, K7, Q3, Q4, Q7 |

## Check for missing frames

Start any app that uses the kit with `KIT_FRAMES=1`. While something moves, it says every five seconds how many frames were dropped and how long it took to draw one:

```sh
KIT_FRAMES=1 cargo run --release --example parts
```

```text
299 frames at 60 a second, 0 dropped. Longest wait 16.9 ms. Drawing took 1.7 ms, 99% below 2.5 ms, longest 2.7 ms.
```

Do it again while the app copies something large or opens a big folder. At 120 Hz, drawing has to take less than 8.3 ms. Use `--release`, because without it egui is many times slower.

## What it does

| Part | Rules |
| --- | --- |
| `header`: back, forward, title, actions, main menu and window buttons. What doesn't fit moves to the main menu | H3 to H8, H14, H15, without the parts that are missing below |
| The bar moves the window, also by its title and its buttons. A double click maximizes, a right click opens the window menu | H9, H10, H12 and most of H11 |
| `bottom`: the filter, the information and the buttons that jump to the top and to the bottom | B1, B2, L4, most of K4 and B4 |
| `look`: light or dark, the accent color, the corners, the side of the window buttons, less motion and blur. They come from the desktop and change at once. The corners and the strength of the blur come only from Workspace, and new ones wait until the window gets the focus | C5, C8, C9, C12, H18 |
| `tabs`: tabs with pins, an overview with pictures of what is in them, and closed ones that come back. What isn't saved doesn't just close | T1 to T3, T7 to T10, H14 |
| `sidebar`: places and groups of them. In a narrow window, it opens over the page | T4, T5, T6, K7 |
| `search`: the button that becomes a text field, and the results, which fill the window. The commands of the main menu are among them | L1, L2, L5 to L7 |
| `second`: back, the path, actions and the search for the open page | H2, H14, L3 |
| `Header::pages`: a few pages side by side, or a button for all of them | H14 |
| The main menu as a button or as a menu bar in the window | M9, M11 |
| The edge of the window resizes it, and the outline follows the corners | S9, C7 |
| `style`: soft light on bars, buttons and menus | C10 |
| What moves is as smooth as the screen, and only drawn while it is scrolled into view. An app does the same for its own things with `look::moves`. With the power saver, it is about 30 frames a second | C14 |
| The whole bar is mirrored if the window buttons are on the left | H18, H19 |
| Keyboard shortcuts. A text field and a focused button keep the keys that they need | M6 |
| `menu`: right-click menus, button menus and one level of submenus, always in full size. They leave the window if they don't fit | M2, M4, M6, M7, M10 |
| `tip`: tooltips for the mouse and the keyboard, also on a dimmed button, where they say what is missing. A `Hint` has a picture that can move | H6, H21 |
| Blur behind questions and notices. There is none if Workspace has it off, if the desktop says so with `ext-background-effect-v1`, or if the person wants a higher contrast. Until Workspace has that protocol, it only says whether its own bars have blur, so with blur off for each bar, apps have none either. On an old graphics driver, they are solid | C3, C12 |
| The focus ring, and the focus goes back after a menu | K6, K7 |
| Scroll bars that are easy to see and hit, in their own place. They are only there if something scrolls, and then the content gets narrower. S1 wants the place to stay empty instead | S2, S3 and most of S1 |
| A click counts however long you hold the button | S6 |

If the desktop gives a menu no place of its own, or doesn't answer within a second, the menu opens in the window and scrolls.

## What is missing

- Themes. The kit has the colors of the theme "Workspace" built in. A library for all themes is planned in a repository of its own.
- Buttons that people place themselves in the second row and the bottom bar (H20), and menus that they change (M15).
- The button "Keep in a tab" in the search (L6), the setting for the side of the sidebar (T11), and a tab that moves to another window.
- Files that are pulled from a list to another place or another app. Cut, copy and paste have to do until then.
- Some settings of the desktop: the size of the text, the time for a double click, which window buttons there are and the place of the main menu. Apps can't know that place yet, so it starts as a button.
- The left and right keys between the groups of the menu bar. Tab and Enter work.
- Move and Resize in the window menu (H11). egui can only start them while a mouse button is down. The menu shows them dimmed and says how it works with the mouse.
- Arrow keys between the buttons of the bar (K5). Tab goes through all of them.
- Submenus that open in place if the screen has no room beside the menu (M13).
- The main menu at the top of the screen (M9).
- Drop-down lists of egui itself stay in the window. Use `OneOf::list` instead.
- Changing the keyboard shortcuts (K8). The kit only lists them.
- Text from right to left. egui can't show it yet.

## Where the code comes from

`src/desktop`, `src/outside.rs`, `src/outside` and parts of `src/menu.rs`, `src/frame.rs`, `src/tip.rs` and `src/parts/folder.rs` come from [Filespace](https://github.com/workspace-desktop/filespace), commit `62f173e`, which was under Apache 2.0. They were changed for the kit, and each file says so. The icons are from [Phosphor](https://phosphoricons.com), under the MIT license, through [egui-phosphor](https://github.com/amPerl/egui-phosphor). The font is Adwaita Sans from [GNOME](https://gitlab.gnome.org/GNOME/adwaita-fonts), under the [SIL Open Font License](assets/adwaita-sans/LICENSE).

## License

[Apache 2.0](LICENSE), only for this folder and without the font. The text of the guidelines has [another license](../LICENSE).
