# Decisions for Silas

The [guidelines](guidelines.md) already assume the recommendation of each point. An answer like "1 yes, 4 no" is enough.

You can try points 2, 4, 5, 6, 8, 11, 12, 14, 15, 16, 17 and 18 in the [example apps](mockups/example-apps.html). Download the file and open it in a browser.

## Decided on 2026-12-31

- The main menu can be a button, a menu bar in the window or a menu bar at the top of the screen. The button is the default. A menu bar that only appears under the mouse is rejected, because people would have to guess that it is there. (M9)
- Tabs shrink first, then buttons leave. (H14)
- Scroll bars aren't thin. (S1, S2)
- Holding a button and pulling moves the window. (H10)
- Tabs can be pinned and have an overview. Its button is always there, right before the main menu. All tabs are in one grid without gaps. (T7, T8)
- Buttons don't move or change their size, and windows keep theirs. (N1 to N4)
- Chosen things have no colored line at the edge. (C2)
- The search for the whole app is a button at the top left in every app. It becomes a text field, and the results fill the window. (L1, L5, L6)
- Apps have a bottom bar with the filter and the jump buttons. These need no words. (B1, B2, H5)
- Right-click menus are short, and similar entries share a submenu. It opens beside the menu or in place with a way back. (M5, M12, M13)
- Menus open in full size and leave the window if they have to. They never scroll inside a small window. (M7)
- People can change the right-click menu for files. (M15)
- Settings has no sidebar and no second list of its pages in the header bar. It shows all pages at once and uses the width of the window. (F6 to F9)
- The window buttons can be on the left. Then the whole frame of the window is mirrored, also the bottom bar. (H18, H19)
- The sidebar has its own setting with three choices: match the header bar, always on the left or always on the right. (T11)
- Lists of files have free space between the entries, so people can always right click the background. An entry looks plain until the pointer is on it or it is chosen. (S7)
- People can place buttons of their own in the row below the header bar and in the bottom bar. (H20)
- Dialogs can be moved and never lock or dim the window behind them, because people may have to read something there to decide. That goes for permission questions too: a click outside no longer closes them. (Q7, P3)
- Nothing is a secret. (Principle 1, K9)
- Every new app is written in Rust with egui, from the prototype on. A release candidate only gets fixes. (V1, V2, V4)

## Decided on 2027-01-01

- Every entry in a menu has an icon. (M17)
- The edge that resizes a window gets wider. (S9)
- People can choose how round the corners are, with three steps as in COSMIC. (C9)
- Apps aren't flat and show the accent color. (C8, C10) Where exactly the accent color goes is my proposal.
- Themes get a repository of their own, see point 20.
- Only the window buttons in the header bar are glass, see point 24.

The points below keep their numbers.

## 1. Same height for all header bars?

**Recommendation:** Yes, 42 px, as in the shell. Filespace goes from 46 to 42 px. Its buttons are 34 px high already and still fit. The other way round works too, but more windows would have to change.

## 2. Where is the main menu at first?

Decided: people can choose between the three places.

**Recommendation for the rest:** One setting for all apps, not one per app. The button is the default, and Infinite Loop turns on the bar at the top of the screen. In Filespace, the menu itself is real work: the app has 138 commands, and its main menu has 11 entries.

## 3. Can people turn wide scroll bars off?

Decided: they are wide and always visible.

**Recommendation for the rest:** Keep one setting for the whole desktop that makes them thin, for people with small screens. It is off. [workspace#178](https://github.com/workspace-desktop/workspace/issues/178) would become that setting.

## 4. Smallest window size?

**Recommendation:** 480 × 360 px. Two windows then fit next to each other on every laptop. Filespace needs at least 800 × 480 px today, so it can't fill half of a 1366 px screen. Smaller than 480 px is for phones, and we don't design for those. Dialogs may be smaller.

## 5. Should a permission question also wait if you caused it yourself?

[workspace#168](https://github.com/workspace-desktop/workspace/issues/168) leaves out windows that you just opened yourself.

**Recommendation:** Keep that for normal windows, but let permission questions always wait 500 ms. A double click that starts a program would otherwise answer its question with the second click. Reading the question takes longer than the wait. After 2 seconds the wait ends in any case, so nobody gets stuck.

## 6. A second sign for chosen controls?

The `AGENTS.md` of Workspace says that chosen, pressed and hovered controls look different through color only. That clashes with your wish that color is never the only sign.

**Recommendation:** Change that sentence. Controls keep their corner radius, as they do now. A chosen control also gets an outline all around or a check mark. Its text doesn't become bold, because that changes its size. Pressed and hovered can stay a matter of color, because the person is doing it at that moment.

## 7. Capital letters in labels?

**Recommendation:** "New folder" instead of "New Folder" everywhere. That matches the headings in our writing rules, and translators don't need to know English title rules. Filespace mixes both today.

## 8. What about apps without a header bar of their own?

[workspace#158](https://github.com/workspace-desktop/workspace/issues/158) is about these. Workspace can't know which tabs or buttons such an app has.

**Recommendation:** Give them a plain bar of 32 px with the title and the window buttons. This is the only exception to "no empty title bars". A bar without use should at least be small.

## 9. Which license for this repository?

Decided: CC BY 4.0. Everyone may use and change the text if they name the source. It fits into Workspace, which is GPLv3, and into Filespace, which is moving from Apache 2.0 to the GPL. The code of the starter kit has its own license, see point 19.

## 10. Make the repository public?

Decided: yes.

## 11. Does a pinned tab keep its folder?

**Recommendation:** Yes. Opening another folder from it opens a new tab. Filespace has "Lock Tab" for this today. Pinning would include it, and locking alone could stay for tabs that shouldn't be first.

## 12. Three searches in the file manager?

Decided: the search at the top left finds everything the app is for. In the file manager, it searches the whole computer. (L2)

The second row searches this folder, and the bottom bar filters the list.

**Recommendation:** Start with all three, each with a name that says what it searches. "Search this folder" also looks into the folders inside, the filter doesn't. If people still mix them up, the filter can take over with a button "Also in subfolders", as Filespace does today with "Expand".

The name stays "Search everything". "Search anything" says what people can type, but not where the app looks. The field itself says that, for example "Search this computer".

The search of the whole computer is new work, see [filespace#142](https://github.com/workspace-desktop/filespace/issues/142). Filespace only searches the open folder and the folders inside it today, and I found no index of all files. Without an index, every search has to read all folders again, which can take long on a large drive.

## 13. What belongs into API 2 for the global menu bar?

API 2 is the next version of the extension API. An extension describes what it shows as plain data, the shell draws it, and clicks come back as messages. So an extension can be written in any language. There is a first version from November on the branch `feature/extension-api-v2` of the older repository `Workspace`. Today's `workspace` doesn't have it yet. [workspace#177](https://github.com/workspace-desktop/workspace/issues/177) collects more ideas.

**Recommendation:** An extension gets the menu of the window in front as a list of entries with name, shortcut, state and submenus, hears about changes, and can run an entry. That is plain data too, so it fits API 2, and the extension doesn't need to know which toolkit the app uses. M10 asks apps for the same: they describe their menu once, as data. Workspace reads the two ways that Linux apps already use, the one of GTK and the one of KDE, so other apps work too. The bar of Infinite Loop is the first user. Without a menu from the app, it keeps showing Minimize, Maximize and Close as it does today.

A menu can contain private things, such as names of recent files. So an extension should need a permission for it.

## 14. The short menu for files

Decided: people can change it, "Copy path" is directly in it, and "Delete permanently" is only in the trash, in the main menu and on Shift+Delete. Someone who wants it in the menu for files too can add it there. (M14, M15)

The menu of a folder in Filespace has 19 entries today. The example has 14:

- Open, Open in new tab, Open in new window, Open in split
- Cut, Copy, Paste, Copy path
- Rename, Create, Add to, Tools
- Move to trash, Properties

**Recommendation for the rest:** One choice for files and folders together, as in the example. M16 has a list of what each right-click menu has at first, also for free space, tabs, the sidebar and text. Please check if something you use every day is missing at the top level. "Tools" has the terminal, the scripts and "Change this menu".

## 15. How does the new Settings start?

Decided: no sidebar. All pages are visible at once, as in the old System Preferences of macOS. (F6 to F9)

**Recommendation for the rest:** Settings always opens with all pages, not with the last one. Then people always start from the same place. The window keeps its size on every page. The old macOS changed it on each page, which would break N1.

All 39 pages fit without scrolling into a window of 1000 × 560 px, and the window of Settings is 1040 × 700 px at first. The groups and names can stay as they are. The pages themselves are the larger part of the work, because each one has to use its width.

## 16. Window buttons on the left: what else moves?

Decided: the header bar and the bottom bar are mirrored, and the sidebar has its own setting. Settings already has the choice of the side, under Appearance, and Filespace follows it. Today it only moves the window buttons.

**Recommendation for the rest:**

- Infinite Loop puts the window buttons on the left, because people who choose it expect that. The other profiles keep them on the right.
- Apps by others can't be mirrored. GTK apps, Firefox and Chromium read the same setting and only move their window buttons.

## 17. How much free space do lists of files get?

Decided: there are gaps between the entries.

**Recommendation for the rest:**

- 6 px between rows, a strip of 32 px next to them and 64 px below the last one. The gaps alone would be too thin to hit every time.
- A row is 28 px high and the gap comes on top. That is 34 px per file. Filespace uses 30, 36 or 42 px today, depending on the chosen density, so the gap can come out of the row there and no file less fits on the screen. In the densest view, the rows would be 24 px high.
- A right click on free space keeps the chosen files. Today, Filespace forgets them. With gaps, that would happen by accident more often.

## 18. Which buttons can people place, and where?

Decided: they can place buttons in the row below the header bar and in the bottom bar.

**Recommendation for the rest:**

- The header bar stays the same for everyone. It is the one place that looks alike in all apps.
- Each app has its own choice, because the commands differ.
- At first, the bottom bar has no such buttons, and the row below the header bar in the file manager has New folder, Icons or List, and Move to trash.

## 19. How do apps get to Rust and egui?

Decided: every new app is Rust with egui from the prototype on.

The code of the starter kit is under Apache 2.0, also decided. CC BY from point 9 is for text only, so the code needs its own license. The apps are under the GPL or moving to it. The kit is a library, and GPLv3 apps can use Apache 2.0 code. Code that others contribute to an app under the GPL can only move into the kit with their permission.

**Recommendation for the rest:**

- Build a shared starter kit in Rust first, with the header bar, the bottom bar, the search, menus outside the window, the focus ring and the settings of the desktop. A new app then looks right from its first day. The menu code of filespace#141 is a good first piece.
- The kit goes into this repository, next to the rules, with a small example app in egui. Then one pull request changes a rule, the code for it and the example together, and they can't drift apart. The example app replaces the HTML example once it can show the same things. Apps use the kit as a Git dependency. It can still get its own repository later.
- The first part is the header bar, the bottom bar and the menus, in [kit](kit). Filespace has to move from egui 0.36 to 0.38 before it can use them.
- Settings, Workspace Monitor, Setup, Check and Shot use JavaScript today, together about 51,000 lines. Settings alone has 38,000. V1 doesn't force them to move at once. I would move Workspace Monitor first, because it is small and shows what the kit lacks. Settings needs new pages for point 15 anyway, so that is the right moment to move it.

Slow builds are less of a problem than expected while working on an app. I changed one line and measured until the program was built again:

| Program | First build | After a small change |
| --- | --- | --- |
| Small egui window, 40 lines | 73 s | 0.7 to 1.2 s |
| File picker of Workspace, 7,500 lines of Rust with egui | 17 s | 0.9 to 1.2 s |

These are builds for development, on this computer while it was busy. The small one optimizes its libraries, the file picker doesn't. Builds for a release take longer, and I didn't measure those. The app also has to start again after each change.

Changing an egui app while it runs is possible with extra tools, but they are young. My one try with `hot-lib-reloader` built, but it didn't start, and I stopped there. I wouldn't depend on it.

## 20. Where do themes live?

Decided: in a new repository called `themes`, under Apache 2.0. It has the themes that exist today and a library that reads them, for egui, GTK and maybe other toolkits. Workspace and Filespace move to it later.

Today, the themes are nine CSS files in the repository of Workspace. The part that reads them exists twice: in JavaScript for Workspace and in Rust for Filespace. The kit has the colors of the default theme built in until there is a library.

## 21. Where do people choose the corners?

Workspace already has "Rounded corners" in Settings, under Appearance, as a number of pixels for the corners of windows. The kit reads it, and everything inside the window goes along.

**Recommendation:** Show three choices there, Round (12 px), Slightly round (6 px) and Square (0), and keep the number as "Custom". The bar, the menus and Settings itself should follow it too. Today, they have the corners of their theme.

## 22. Where may a window be frosted?

Silas wants blur, probably in sidebars and maybe in header bars, and decides after seeing it. A demo shows the sidebar, the header bar and both.

It works like this: the app leaves a part of its window see-through and tells the desktop where that part is. The desktop blurs what is behind it. There is a standard Wayland protocol for that, [ext-background-effect-v1](https://wayland.app/protocols/ext-background-effect-v1). Workspace can't do it for app windows yet, see [workspace#225](https://github.com/workspace-desktop/workspace/issues/225). Until then, and on other desktops without it, apps are solid.

Blur alone doesn't make text easy to read. With the colors of the kit, this much of the surface has to be its own color, or the contrast gets too low over a white or a black window:

| Colors | Normal text | Dimmed text |
| --- | --- | --- |
| Dark | 66% | 84% |
| Light | 53% | 86% |

**Recommendation:** Frost the sidebar and leave the header bar solid. The sidebar is a large, calm surface with few words. The header bar has the title and all the buttons, and it is how people tell the window in front from the others. A frosted sidebar has no dimmed text, so 70% is enough and the blur can still be seen.

Since then, Silas had another idea and likes how it looks: the header bar and the bottom bar are solid, the sidebar is like one pane of glass, and the page is like two, so less can be seen through it and it is more blurred. The branch `try/see-through` has it with a pretend desktop behind the window. In a window of 1900 x 1000 on a fast graphics card, both blurs together took 0.3 ms for each frame. That says nothing about slow computers yet. C11 still keeps the page solid until this is decided.

The branch `try/see-through` also has what Silas wants for the tabs: they are of the same glass as the window buttons. In the overview, the background is solid and only the pages are glass. Three of them are in a row in a window of the usual size, and it opens where the open tab is instead of scrolling there. T7 gets that once it moves into the kit.

Silas changed their mind about the other tabs: a row in which every tab has a shape looks cluttered. Only the open tab and the one under the pointer have a shape and a close button now. The others are an icon and a name, with a fine line between them. The name doesn't move when the button appears, because its room is always free. If the window buttons are on the left, the close button is on the left of the tab too, and the name is at its right end. T1 and H19 still say otherwise and change once this moves into the kit. The open tab looks like what is chosen in the sidebar and in a list: a piece of glass with light from above and an outline in the accent color. A tab filled with the accent color was too distracting.

## 23. Which font do apps use?

For now, it is Adwaita Sans. Silas likes it better than the font that comes with egui, Ubuntu Light, which is thin and makes small text harder to read. Silas wants to look at more fonts later. The list "Font" on the page `cargo run --example parts` tries the well-known fonts that the computer has.

Adwaita Sans is made for screens, and GNOME uses it already. Its license, the SIL Open Font License, allows apps to bring it along, so the kit has it built in and every app looks the same on every computer.

## 24. Which buttons in the header bar are glass?

The window buttons look like drops of glass. The menu button did too, but the buttons beside it didn't, which looked as if it belonged to the window buttons. It is flat now. These are the options:

![Three header bars. In A, only the window buttons are glass. In B, all buttons with only an icon are glass. In C, no button is glass.](mockups/header-buttons.png)

Decided: A, only the window buttons are glass.

They are the same in every app, and the glass sets them apart from the commands of the app. In B, the bar has up to eight circles, and nothing stands out any more. In C, the window buttons look like commands of the app.

## 25. How do people choose their buttons?

H20 has a dialog for it. Silas would like an edit mode as in the bars of Workspace instead: a plus sign in every gap, and a click on it shows what can go there. The app starts with few buttons. The branch `try/see-through` has a first try of it.

Silas also wants to change the header bar, which H20 and H7 don't allow yet, and to remove buttons that are always there. The try works like this:

- People can add, move and remove buttons in the header bar, the second row and the bottom bar.
- There is a small dot in every gap, also at both ends of a bar. It grows into a plus sign near the pointer, and something new goes right there.
- A space can go there too. It stretches with the window, and what is between two spaces is in the middle of the window.
- Back, up, the search, the filter, the number of items and the like keep their place. People can only remove them, and they come back to the same place.
- The main menu and the window buttons always stay, so nobody can lock themselves out.
- The bottom bar can be hidden. Ctrl+F still shows it for as long as somebody filters.
- "Restore standard" brings everything back, in the edit mode and in the main menu. It can be undone.
- In Filespace, the small arrow for recent locations isn't there at first. People can add it in the edit mode.

Silas wants this in every app. Only the main menu, as a button or as a menu bar, and the window buttons can never be removed. In the try, the title and the tabs stay too, and the path can be removed.

Silas also decided what the second row of the file manager has at first: back, forward, up, the path, the view as a button with a drop-down, a star, an eye for the preview and three dots. There is no "New folder" and no "Move to trash". All of them are icons without a word, so H5 and H20 have to allow that. Each has a tooltip with its name.

Still open: the try forgets everything when the app closes. Once apps save it, the settings of Workspace could also have a page that restores the standard of every app. That needs a change in Workspace. A button that has no room also leaves in the edit mode, and nothing says so yet.

Later, there could be profiles that make the file manager look and work like others. That is only an idea so far.

## 26. How smooth is what moves?

Decided: everything that moves is drawn at the full rate of the screen (C14), with the power mode "balanced" and with "performance". The kit drew a spinner 30 times a second to save power, and Silas saw that right away.

It costs little. The page with all parts of the kit has a dozen things that move at once. At 30 frames a second it took 8% of one core, and at 60 it takes 12%. Both are on a Ryzen with 24 threads and a Radeon RX 7900, on a hidden screen with 60 Hz. The graphics card was busy 0.7% and 1.3% of the time, and its power didn't change measurably.

Still open: what happens with the power saver. I suggest about 30 frames a second, and the kit does that for now. People turn it on because they want the battery to last.

## Where I would push back

**A full header bar still needs a free spot.** I first wrote that nobody can grab a window whose bar is full. That was wrong, because pulling on a button works. I would still keep the 48 px from H9. Pulling on a button is one of those things people can't see, and tabs only move themselves.

**"No secrets" doesn't mean a button for everything.** With 138 buttons in Filespace, nobody would find the important ones. The guidelines keep the part that matters: frequent things have a button, everything is in one complete list, and the search at the top left finds it.

**The old macOS settings had a weakness too.** Some people had trouble finding a page among the icons, see [research.md](research.md). The example has two answers to that: groups with names, and a search that marks the right icon. Going from one page to another takes two clicks instead of one.

**Bars and buttons that always stay visible cost space.** Permanent scroll bars take at least 12 px per list. I think that is worth it on a desktop, and point 3 is the way out for people who disagree.
