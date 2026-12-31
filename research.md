# Research

Where the [guidelines](guidelines.md) come from. All pages were read on 2026-12-31. Everything here is in our own words. The rule numbers in brackets show where a finding ended up.

## Where the sources disagree

| Topic | Apple | GNOME | KDE | We follow |
| --- | --- | --- | --- | --- |
| Amount in the header bar | Several groups, people can change them | A small number of controls | Text on most buttons, the rest overflows | Apple, with words from KDE. A desktop has the room |
| Full list of commands | Menu bar with every command | Main menu for the app itself, second menu for the page | Main menu up to about 15 entries, otherwise a menu bar | Apple's complete list in GNOME's place, with KDE's limit |
| Place of the main menu | Top of the screen | Above the sidebar, or at the end | On the toolbar, or a menu bar | People choose, see M9. As a button, it is before the window buttons |
| Narrow window | Overflow menu, the sidebar folds away | The page switcher moves to the bottom, other controls can too | Toolbar moves to the bottom, no status bar | Apple. The bottom is for phones |
| Where design starts | Large displays, for the Mac | The smallest screen | The desktop. Phones get a layout of their own | Apple and KDE |
| Icons and words | Icons | One of the two, not both | Words on most buttons | KDE, until space runs out |
| Shortcuts in right-click menus | Leave them out | Not mentioned | Not mentioned | Show them, see M6 |
| Search | In the toolbar or the sidebar | A button that opens a search bar | Not compared | Always at the top left. The same place in every app was more important to us |
| Length of a right-click menu | Short, a submenu if a word repeats | 3 to 12 entries, submenus 3 to 6 | Not mentioned | Up to 15, see M5. Files have more commands than most things |
| Commands in right-click menus that can't be used | Hide | Not mentioned | Not mentioned | Apple |
| Closing tabs | Not mentioned | Entry in the right-click menu | Visible close buttons | Both, see T1 and T2 |
| Scroll bars | Usually appear while scrolling | Not mentioned | Not mentioned | None of them, see S1 |
| Show progress after | No number | 3 seconds | 1 second | KDE |
| Capital letters | Title case, alerts in sentence case | Header case for controls | Title case for controls | None of them. Sentence case is easier to translate and matches our writing rules |
| Toolbar people can change | Yes | Not mentioned | Settings are welcome, but don't replace a good default | Apple and KDE. People can change the second row and the bottom bar, but not the header bar, see H20 |

"Not mentioned" means that we didn't find it on the pages we read.

## Apple Human Interface Guidelines

Pages for the Mac: [toolbars](https://developer.apple.com/design/human-interface-guidelines/toolbars), [windows](https://developer.apple.com/design/human-interface-guidelines/windows), [designing for macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos), [layout](https://developer.apple.com/design/human-interface-guidelines/layout), [sidebars](https://developer.apple.com/design/human-interface-guidelines/sidebars), [the menu bar](https://developer.apple.com/design/human-interface-guidelines/the-menu-bar), [menus](https://developer.apple.com/design/human-interface-guidelines/menus), [context menus](https://developer.apple.com/design/human-interface-guidelines/context-menus), [buttons](https://developer.apple.com/design/human-interface-guidelines/buttons), [alerts](https://developer.apple.com/design/human-interface-guidelines/alerts), [scroll views](https://developer.apple.com/design/human-interface-guidelines/scroll-views), [accessibility](https://developer.apple.com/design/human-interface-guidelines/accessibility), [keyboards](https://developer.apple.com/design/human-interface-guidelines/keyboards), [undo and redo](https://developer.apple.com/design/human-interface-guidelines/undo-and-redo), [settings](https://developer.apple.com/design/human-interface-guidelines/settings).

- A toolbar has a start, a middle and an end. The start and the end always stay visible. The middle moves into an overflow menu when space runs out. The designer decides what moves first. [H3, H14]
- Everything in the toolbar is also in the menu bar, because people can hide or change the toolbar. [M1]
- The menu bar shows commands that can't be used now as dimmed. A right-click menu leaves them out, except cut, copy and paste. [M4, M5]
- A submenu makes sense when the same word is in more than two entries of a group. Submenus stay one level deep and short, because they hide what is in them. [M2, M12]
- The title says what the window shows and isn't the name of the app. [H7]
- The features stay the same when the window changes its size. [H13]
- Nothing important goes to the bottom of a window, because that part is often off the screen. [H16]
- Controls on the Mac are 28 × 28 pt by default and at least 20 × 20 pt. [S4 takes the first number]
- Alerts are rare. Cancel comes first. If people should read the text, no button is the default. [Q3, Q4]
- Scroll bars usually appear when people start to scroll. [We don't follow this, see S1]

## GNOME Human Interface Guidelines

Pages: [header bars](https://developer.gnome.org/hig/patterns/containers/header-bars.html), [windows](https://developer.gnome.org/hig/patterns/containers/windows.html), [adaptive design](https://developer.gnome.org/hig/guidelines/adaptive.html), [tabs](https://developer.gnome.org/hig/patterns/nav/tabs.html), [sidebars](https://developer.gnome.org/hig/patterns/nav/sidebars.html), [view switchers](https://developer.gnome.org/hig/patterns/nav/view-switchers.html), [search](https://developer.gnome.org/hig/patterns/nav/search.html), [menus](https://developer.gnome.org/hig/patterns/controls/menus.html), [dialogs](https://developer.gnome.org/hig/patterns/feedback/dialogs.html), [toasts](https://developer.gnome.org/hig/patterns/feedback/toasts.html), [spinners](https://developer.gnome.org/hig/patterns/feedback/spinners.html), [tooltips](https://developer.gnome.org/hig/patterns/feedback/tooltips.html), [pointer and touch](https://developer.gnome.org/hig/guidelines/pointer-touch.html), [keyboard](https://developer.gnome.org/hig/guidelines/keyboard.html), [accessibility](https://developer.gnome.org/hig/guidelines/accessibility.html), [writing style](https://developer.gnome.org/hig/guidelines/writing-style.html).

- A header bar holds navigation, the title or a page switcher, and menus in one row. Some of it stays empty, so people can move the window. [H2, H9]
- Every control in a header bar has a tooltip. [H6]
- Design starts with the smallest screen, and phones count. A page switcher moves to the bottom edge in a narrow window. [We don't follow this, see H16]
- Search is hidden until someone opens it. [We don't follow this, see L1]
- Menus have 3 to 12 entries and submenus 3 to 6. There are no submenus inside submenus. [M2, M5]
- Actions don't depend on hovering or on a double click alone. [S5]
- Undo is better than asking. Enter doesn't trigger an action that destroys something. [Q1, Q4]
- Colors come with another sign, such as a shape or a position. [C1]
- The Super key belongs to the desktop. [K3]

## KDE Human Interface Guidelines

Pages: [overview](https://develop.kde.org/hig/), [simple by default](https://develop.kde.org/hig/simple_by_default/), [powerful when needed](https://develop.kde.org/hig/powerful_when_needed/), [layout and navigation](https://develop.kde.org/hig/layout_and_nav/), [displaying content](https://develop.kde.org/hig/displaying_content/), [getting input](https://develop.kde.org/hig/getting_input/), [status changes](https://develop.kde.org/hig/status_changes/), [text and labels](https://develop.kde.org/hig/text_and_labels/), [icons](https://develop.kde.org/hig/icons/), [accessibility](https://develop.kde.org/hig/accessibility/).

- An app is easy at first and still has its power. The most important functions stay visible and aren't only in a menu, a gesture or a shortcut. [Principle 1, M3, K1]
- A main menu has up to about 15 entries. A larger app gets a menu bar. Entries that can't be used are dimmed. [M2, M4]
- A page isn't called "Advanced". [F3]
- Most buttons have a word. An icon stands alone only if everyone knows it, and then has a tooltip that also appears with the keyboard focus. [H5, H6]
- Tabs that people can close have visible close buttons. [T1]
- Shortcuts don't rely on function keys alone, because of laptops. [K2]
- After about a second, the app shows that it is working. [Q6]
- More settings don't replace a good default. [Decision 3]

## Web standards

WCAG 2.2, explained by the W3C: [target size](https://www.w3.org/WAI/WCAG22/Understanding/target-size-minimum), [dragging](https://www.w3.org/WAI/WCAG22/Understanding/dragging-movements), [use of color](https://www.w3.org/WAI/WCAG22/Understanding/use-of-color), [contrast of text](https://www.w3.org/WAI/WCAG22/Understanding/contrast-minimum), [contrast of controls](https://www.w3.org/WAI/WCAG22/Understanding/non-text-contrast), [reflow](https://www.w3.org/WAI/WCAG22/Understanding/reflow), [text size](https://www.w3.org/WAI/WCAG22/Understanding/resize-text), [look of the focus](https://www.w3.org/WAI/WCAG22/Understanding/focus-appearance), [cancelling a click](https://www.w3.org/WAI/WCAG22/Understanding/pointer-cancellation), [content on hover](https://www.w3.org/WAI/WCAG22/Understanding/content-on-hover-or-focus), [time limits](https://www.w3.org/WAI/WCAG22/Understanding/timing-adjustable), [name in the label](https://www.w3.org/WAI/WCAG22/Understanding/label-in-name).

- Click targets are at least 24 × 24 px, or have enough space around them. [S4]
- Everything that works by dragging also works with clicks. [T2, H11]
- Text has a contrast of 4.5:1, large text and controls 3:1. [C3]
- Text can grow to 200%, and narrow layouts lose nothing. [H13]
- Clicks count on release and can be cancelled. [S6]
- The strictest level asks for a focus ring as large as a 2 px outline with a contrast of 3:1. [K6]

The W3C also describes how controls work with the keyboard, in the [ARIA patterns](https://www.w3.org/WAI/ARIA/apg/patterns/) for [toolbars](https://www.w3.org/WAI/ARIA/apg/patterns/toolbar/), [tabs](https://www.w3.org/WAI/ARIA/apg/patterns/tabs/) and [lines between panes](https://www.w3.org/WAI/ARIA/apg/patterns/windowsplitter/). A toolbar is one stop for Tab, and the arrow keys move inside it. [K5, T6]

## Studies and other systems

- Nielsen Norman Group tested six websites with 179 people. On the desktop, people used a fully hidden menu in 27% of the cases, a visible one in 48% and a mix of both in 50%. With hidden menus, tasks took longer and felt harder. These were websites and not desktop apps, so the numbers only show the direction. [Article](https://www.nngroup.com/articles/hamburger-menus/) [M3]
- Microsoft lets tabs and search fields use the title bar. The empty parts and the title move the window, a double click maximizes it and a right click opens the window menu. A bar is 32 px high, or 48 px with a search field. It names no smallest grab area. [Title bar design](https://learn.microsoft.com/en-us/windows/apps/design/basics/titlebar-design) [H9 to H11]
- Chromium ignores input on security dialogs for 500 ms after they appear, so that a page can't trick someone into a click. [Security for browser UI](https://chromium.googlesource.com/chromium/src/+/HEAD/docs/security/security-considerations-for-browser-ui.md) [P1]
- macOS replaced its icon grid for settings with a sidebar in 2022. [One reviewer](https://mjtsai.com/blog/2022/06/08/system-settings/) can barely see all pages in the sidebar of a large laptop, and says that it takes width from the settings. They still prefer it, because they had trouble finding things in the grid. We follow the wish of Silas for the grid and add groups and a search that marks the page. What we say about the old version comes from memory, not from a source. [F6, F7, N1]
- The file manager of KDE lets people [choose what its right-click menu shows](https://docs.kde.org/trunk_kf6/en/dolphin/dolphin/configuring-dolphin.html). [M15]

## Toolkits

- GTK: [`GtkWindowHandle`](https://docs.gtk.org/gtk4/class.WindowHandle.html) moves the window and handles double and right clicks. The setting [`gtk-overlay-scrolling`](https://docs.gtk.org/gtk4/property.Settings.gtk-overlay-scrolling.html) turns floating scroll bars off for a whole app.
- GTK buttons [count when they are released](https://gitlab.gnome.org/GNOME/gtk/-/blob/main/gtk/gtkbutton.c). [`GtkWindowHandle`](https://gitlab.gnome.org/GNOME/gtk/-/blob/main/gtk/gtkwindowhandle.c) starts to move the window as soon as the pointer has moved a few pixels. That is why pulling on a button in a header bar moves the window. [H10]
- Window buttons: the setting [`gtk-decoration-layout`](https://docs.gtk.org/gtk4/property.Settings.gtk-decoration-layout.html) says which buttons are on which side. It doesn't change the order of anything else in the bar. [H18]
- Submenus: GTK can open them [beside the menu or in its place](https://docs.gtk.org/gtk4/flags.PopoverMenuFlags.html). [M13]
- Global menus: GTK apps can hand their menu to the desktop with a request in the [GTK shell protocol](https://gitlab.gnome.org/GNOME/gtk/-/blob/main/gdk/wayland/protocol/gtk-shell.xml). The setting [`gtk-shell-shows-menubar`](https://docs.gtk.org/gtk4/property.Settings.gtk-shell-shows-menubar.html) tells the app that the desktop shows it. KDE has its own [app menu protocol](https://invent.kde.org/libraries/plasma-wayland-protocols/-/blob/master/src/protocols/appmenu.xml), which points to a menu in the dbusmenu format. The tray of Workspace already reads that format. [M9, M10]
- libadwaita: [`AdwTabOverview`](https://gnome.pages.gitlab.gnome.org/libadwaita/doc/main/class.TabOverview.html) shows all tabs with pictures and has a search. [`AdwTabButton`](https://gnome.pages.gitlab.gnome.org/libadwaita/doc/main/class.TabButton.html) shows the number of tabs and opens it. [Pinned tabs](https://gnome.pages.gitlab.gnome.org/libadwaita/doc/main/method.TabView.set_page_pinned.html) come first, show only an icon and can't be closed by default. [T7 to T10]
- egui: [`ViewportCommand`](https://docs.rs/egui/latest/egui/viewport/enum.ViewportCommand.html) has `StartDrag`. [`ScrollStyle`](https://docs.rs/egui/latest/egui/style/struct.ScrollStyle.html) sets the size of scroll bars and whether they float.
- egui: the table in [guidelines.md](guidelines.md#what-the-toolkits-can-and-cant-do) comes from the source of [egui 0.36.2](https://docs.rs/egui/0.36.2/egui/) and winit 0.30, and the [list of changes](https://github.com/emilk/egui/blob/main/CHANGELOG.md) up to 0.38.1. Nobody tried a screen reader or large text in a running app for it.
- Changing a running Rust app: [`hot-lib-reloader`](https://docs.rs/hot-lib-reloader/latest/hot_lib_reloader/) loads changed functions from a library. If the data of the app changes its shape, the app can crash. [`subsecond`](https://docs.rs/subsecond/latest/subsecond/) replaces functions directly, and its newest version is still an alpha. We found no official connection to egui. [V2]

## Our own numbers

No source gives these. They are a starting point, and trying them on a real screen may change them.

| Number | Why |
| --- | --- |
| 42 px bar, 34 px buttons | The Workspace shell uses them already |
| 38 px bottom bar | Filespace uses it already |
| 48 px grab area | Twice the smallest target of WCAG |
| 960 × 720 px for text at 200% | Twice the smallest window, and it fits on small laptops |
| 2 s until the wait of a permission question ends | Four times the normal wait. Without an end, a shaky hand could never answer |
| 480 × 360 px window | Half of a small laptop screen, with some room to spare |
| Tabs from 120 to 210 px | About ten letters and a close button at the least |
| 8 px scroll bar in 12 px of space, handle of 40 px | Easy to see without taking much from the content |
| 6 px between rows, at least 24 px beside them, 64 px below. The example has 32 px beside them | The gap has to be visible without costing many rows. 24 px is the smallest target of WCAG, and 64 px is about two rows |
| 10 s for undo | Enough to notice, read and reach it. WCAG has no number for this |
| 200 ms for transitions | Short enough not to wait for them |
| Three clicks to any feature | Main menu, group, command |

## Licenses of the sources

Rules and facts are free to use, but the wording is not. Apple's text and pictures are protected by copyright. The [KDE guidelines](https://develop.kde.org/hig/) are under CC BY-SA 4.0. The W3C has its own [document license](https://www.w3.org/copyright/document-license/). We didn't find one license name for the whole GNOME text. No text or picture from any of them is in this repository.
