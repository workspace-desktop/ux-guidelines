# Workspace kit

The parts that all apps of Workspace share, in Rust with [egui](https://github.com/emilk/egui). They follow the [UX guidelines](../guidelines.md), so a new app looks and works right from its first day.

This is the first piece. It has the window with its header bar, and menus that can leave the window.

![A small window of a file manager. Its right-click menu and a submenu reach past the edge of the window.](menu.png)

## Try it

```sh
cd kit
cargo run --example files
cargo run --example files -- 480 360
```

The example is a file manager that only pretends. It never touches your files. The second command opens it in the smallest size, where the buttons move to the main menu and the menus leave the window. "View" in the main menu puts the window buttons on the left and switches to light colors.

You need Rust 1.95 or newer, and Wayland or X11. On Ubuntu, install `build-essential`, `pkg-config`, `libxkbcommon-dev` and `libxkbcommon-x11-dev` first.

## Use it in an app

```toml
[dependencies]
workspace-kit = { git = "https://github.com/workspace-desktop/ux-guidelines", rev = "<commit>" }
```

An app says what it can do. The kit draws it, and the keys of each command in the main menu work by themselves:

```rust,no_run
use workspace_kit::{App, eframe, egui, header::Header, icon, menu::Command};

#[derive(Clone)]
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

Use the `egui` and `eframe` that the kit passes on, so that the versions match. [examples/files.rs](examples/files.rs) also shows right-click menus and submenus.

## What it does

| Part | Rules |
| --- | --- |
| `header`: back, forward, title, actions, main menu and window buttons. What doesn't fit moves to the main menu | H3 to H8, H14, H15, without the parts that are missing below |
| The bar moves the window, also by its title and its buttons. A double click maximizes, a right click opens the window menu | H9, H10, H12 and most of H11 |
| The whole bar is mirrored if the window buttons are on the left | H18, H19 |
| Keyboard shortcuts. A text field and a focused button keep the keys that they need | M6 |
| `menu`: right-click menus, button menus and one level of submenus, always in full size. They leave the window if they don't fit | M2, M4, M6, M7, M10 |
| `tip`: tooltips for the mouse and the keyboard, also on a dimmed button, where they say what is missing | H6 |
| The focus ring, and the focus goes back after a menu | K6, K7 |
| Scroll bars that are easy to see and hit, in their own place. They are only there if something scrolls, and then the content gets narrower. S1 wants the place to stay empty instead | S2, S3 and most of S1 |
| A click counts however long you hold the button | S6 |

If the desktop gives a menu no place of its own, or doesn't answer within a second, the menu opens in the window and scrolls.

## What is missing

- Tabs, the page switcher, the sidebar button, the second row, the bottom bar and the search.
- The settings of the desktop: light or dark, the side of the window buttons, the size of the text, the time for a double click and less motion. Until then, windows start dark with the buttons on the right.
- Move and Resize in the window menu (H11). egui can only start them while a mouse button is down. The menu shows them dimmed and says how it works with the mouse.
- Arrow keys between the buttons of the bar (K5). Tab goes through all of them.
- Submenus that open in place in a narrow window (M13). They leave the window instead.
- The other places for the main menu (M9).
- Drop-down lists of egui. They still stay in the window.
- Text from right to left. egui can't show it yet.

## Where the code comes from

`src/desktop`, `src/outside.rs`, `src/outside` and parts of `src/menu.rs`, `src/frame.rs` and `src/tip.rs` come from [Filespace](https://github.com/workspace-desktop/filespace), commit `62f173e`, which has the same license. They were changed for the kit, and each file says so.

## License

[Apache 2.0](LICENSE), only for this folder. The text of the guidelines has [another license](../LICENSE).
