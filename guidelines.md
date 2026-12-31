# Guidelines

Draft from 2026-12-31. Silas hasn't agreed to it yet. The open points are in [decisions.md](decisions.md). [research.md](research.md) says where the rules come from, and which source we follow where they disagree.

These rules are for Workspace and its apps, such as Settings, Workspace Monitor and Filespace. Each rule has a number, so a review can say "breaks H5". Sizes are logical pixels, before the scale of the screen.

"Must" rules are written as plain statements. An app that breaks one says why in its pull request.

## Principles

1. Show the thing people do most. Keep everything else one visible click away.
2. Hiding is not removing. A narrow window moves features to another place and never drops them.
3. Everything works with the mouse alone and with the keyboard alone.
4. Color is never the only sign.
5. A mistake can be undone, and an accident never counts as an answer.

## Header bars

The header bar is the top row of a window. It holds the window buttons and the controls people use most.

![A header bar at two widths](mockups/header-files.png)

The numbers in the picture: 1 sidebar button, 2 tabs, 3 new tab, 4 grab area, 5 main menu, 6 window buttons, 7 list of all tabs. The picture shows an idea, not the finished look of Filespace.

### What goes in

**H1. The header bar of every main window has at least one of these: tabs, a page switcher, back and forward, search, or an action.** A bar with only a title takes the best place in the window and does nothing. Small dialogs need no header bar. Their heading is part of the content.

**H2. Window buttons and controls share one row.** Don't put a title bar above a toolbar. A second row is fine if its controls belong to the open tab or pane, such as the path of a folder. A third row is not.

**H3. The order is always the same.** From the start of the row to its end:

1. Sidebar button, then back and forward
2. Tabs, a page switcher or the title
3. Actions, the most used one first
4. Search
5. Grab area
6. Main menu
7. Window buttons

A search that only filters the sidebar may sit above the sidebar, next to the sidebar button. People find a control by its place before they read its icon. If someone moves the window buttons to the left, those go first and the rest keeps its order. Right-to-left languages mirror the row.

**H4. The bar is 42 px high and its buttons are 34 px high.** It grows with the text size. All windows line up, and the shell already uses these sizes.

**H5. An icon stands alone only if it is one of these: back, forward, up, search, add, close, sidebar, main menu.** Other actions show an icon and a word while there is room. Few icons are understood without a word.

**H6. Every control in the bar has a tooltip with its name and its shortcut.** A disabled control also says why it is disabled, if that isn't obvious.

### What stays out

**H7. These don't go in the header bar:**

- The name or logo of the app as a title, if there is something more useful to show, such as the open folder
- Progress and messages, because they come and go and would move the controls
- Actions that destroy something and can't be undone, because people click here fast and often
- Settings that people change once

**H8. Controls don't move or vanish when the selection changes.** What can't be used now is dimmed and stays in place. The controls may change when people switch to another page or tab.

### Where you grab the window

**H9. There is always a free area of at least 48 px across the full height of the bar, right before the main menu.** Nothing covers it, not even many tabs. A full bar without it leaves nowhere to hold the window. No source names a size, so 48 px is our own number, twice the smallest target that WCAG allows.

**H10. The title, the gaps and every other part that isn't a control move the window too.** A single tab looks and works like a title. With two or more tabs, dragging a tab moves the tab.

**H11. In every place that moves the window, a double click maximizes or restores it, and a right click opens the window menu.** That menu has Move, Resize, Minimize, Maximize and Close, so nobody needs to drag.

**H12. In a maximized window, controls react up to the edge of the screen.** Pushing the pointer into the top right corner and clicking closes the window. The edge stops the pointer, so these are the easiest targets on the screen.

### When the window gets narrow

**H13. Every window works at 480 × 360 px, and at normal size with text at 200%.** "Works" means that every feature can still be reached. Half of a 1366 px laptop screen is 683 px, so narrow windows are normal on a desktop.

**H14. The bar gives up space in this order:**

1. Free space shrinks, down to the grab area.
2. Buttons with an icon and a word lose the word.
3. The search field becomes a search button. It opens the field in a row below the bar.
4. Actions move into the main menu, the least used one first. They form the top group there, in the same order.
5. Tabs shrink to 120 px each. After that the row of tabs scrolls, and a button with the number of tabs opens a list of all of them.
6. A page switcher becomes a button with the name of the page. It opens a list of the pages.

**H15. These never leave the bar:** window buttons, grab area, main menu, sidebar button, back, and the open tab or title.

**H16. Nothing moves to the bottom of the window.** Toolbars at the bottom are for thumbs. On a desktop, the bottom edge is often below the edge of the screen.

**H17. The width of the window decides, not the width of the screen.** Otherwise a small window on a large screen keeps the wide layout.

![The header bar of Settings at two widths](mockups/header-settings.png)

This is how Settings could use its bar. Search sits above the sidebar that it filters.

## Tabs and sidebars

**T1. The open tab always shows its close button. The others show it too while they are at least 120 px wide.** Buttons that appear only under the pointer are easy to miss.

**T2. Everything that dragging a tab can do is also in its right-click menu and in the main menu.** Dragging is hard or impossible for some people.

**T3. Closed tabs can be opened again, from a visible command.** Closing a tab by accident is common.

**T4. A sidebar is visible when the app first starts. Its button in the header bar hides and shows it.** The app remembers the choice.

**T5. In a narrow window the sidebar leaves the layout, and its button opens it over the content.** Choosing something there closes it again.

**T6. A line between two panes can be grabbed over a width of at least 8 px, even if it looks thinner.** The arrow keys move it when it has the focus. A thin line alone is hard to hit.

## Menus and commands

**M1. The main menu lists every command of the app, except those of the window buttons.** It is the one place where people can look up what the app can do. A search for commands is a good addition, but doesn't replace the list.

**M2. Up to 15 entries stay in one list. A longer menu is split into groups such as File, Edit, View and Tools, one level deep.** Submenus inside submenus are hard to reach with a mouse.

**M3. What people do in most sessions is also visible in the window, not only in the menu.** In a study of websites on the desktop, people used a hidden menu in 27% of the cases and a visible one in 48%.

**M4. In the main menu, commands that can't be used now are dimmed, not removed.** People can learn that the command exists, and the others keep their places.

**M5. A right-click menu shows only what fits the clicked thing.** Cut, Copy and Paste are the exception. They are dimmed. Everything in it can also be reached another way.

**M6. Menus show the shortcut next to the command, right-click menus too.** That is how people learn keys they don't know.

**M7. A menu can reach past the edge of its window. It scrolls only if it is taller than the screen.** If the toolkit can't do that, the menu scrolls inside the window with a scroll bar that is always visible, and the last visible row is cut in half to show that there is more.

**M8. Submenus open on a click, not only when the pointer rests on them.** Waiting for a menu is slow, and a shaky hand loses it again.

## Features and settings

**F1. A pull request that removes, hides or moves a feature says so, and says where to find it now.** Features should never disappear by accident or without a word.

**F2. No feature is more than three clicks away from the main window.** Settings may be deeper, because Settings has a search.

**F3. Don't name a page or group "Advanced".** Name what is in it. The word says nothing about the content, and it scares people away from things they need.

**F4. If a page is long, show the common part and a visible button such as "More options for printing".** The button names what it opens.

**F5. Settings apply at once. A change that can lock someone out, such as the screen resolution, reverts by itself unless they confirm it.** People see the effect right away and don't have to look for a save button.

**F6. A new setting needs two groups of people who want different things.** If one choice is right for nearly everyone, make that choice. Each setting makes the others harder to find.

## Keyboard

**K1. Every action works without a shortcut.** The shortcut is an extra for people who know it.

**K2. No action needs Home, End, Page Up, Page Down, Insert, a function key or the number pad.** Small keyboards don't have them. They may work as a second shortcut.

**K3. Shortcuts use Ctrl, Shift or Alt with letters, digits, arrows, Tab, Enter, Space, Delete or Escape.** Characters such as `[` and `/` need extra keys on a German keyboard. Super belongs to the desktop.

**K4. Long lists have visible commands for "Go to top" and "Go to bottom".** They are in the main menu and in the right-click menu of the scroll bar.

**K5. Tab reaches every control, in reading order.** A toolbar or a row of tabs is one stop, and the arrow keys move inside it.

**K6. The focus has a ring at least 2 px thick with a contrast of 3:1.** It is visible in every theme.

**K7. People can change shortcuts, and one page lists them all.** The main menu opens that page.

## Scroll bars and click areas

**S1. A scroll bar is visible whenever there is more to see, without moving the pointer.** It has its own space and never covers content.

**S2. The bar is at least 8 px thick. The area that reacts is at least 12 px wide and reaches the edge of the window. The handle is at least 40 px long.** In a folder with a million files, the handle would otherwise be too small to hit.

**S3. The handle has a contrast of 3:1 against its track.** A pale handle is as good as none.

**S4. Everything clickable reacts in an area of at least 28 × 28 px.** Dense lists may go down to 24 × 24 px. The visible shape can be smaller than the area.

**S5. Nothing important appears only under the pointer.** That includes the only button for an action, and text that people need.

**S6. A click counts when the button goes up on the same control it went down on.** Moving away first cancels it.

## Meaning and looks

**C1. Every state has a second sign besides color, such as a shape, an icon, bold text or a word.** A chosen tab, an error and a kind of star can all be told apart in a gray screenshot.

**C2. A control keeps its corner radius in every state.** This is the rule in Workspace today. A chosen control gets a line, a check mark or bold text instead.

**C3. Text has a contrast of 4.5:1. Large text, icons and the edges of controls have 3:1.** This also goes for windows in the background and for every bundled theme.

**C4. Every control has a name and a role for screen readers.** A tooltip doesn't count. If the control shows a word, the name starts with that word.

**C5. Animations take at most 200 ms, never block input, and stop when the person has turned animations off.** Motion makes some people sick, and waiting for it annoys the rest.

**C6. Labels use sentence case and start with a verb if they do something.** "Empty trash", not "Empty Trash" or "Trash". Three dots at the end mean that the app will ask for something first.

## Questions, errors and undo

**Q1. Offer undo instead of asking "Are you sure?".** People click such questions away without reading. Ask only if undo is impossible.

**Q2. An undo offer stays for at least 10 seconds, and as long as the pointer or the focus is on it.** The Undo command in the menu keeps working after that.

**Q3. Buttons say what they do, such as "Delete 3 files" and "Cancel".** Never "Yes", "No" or a bare "OK". Cancel comes first, the action last.

**Q4. Enter never triggers something that can't be undone.** Such a window has no default button.

**Q5. An error says what happened and what the person can do now.** It has a button for that if possible. Details for a bug report go behind a button.

**Q6. After one second, show that something is still running. Show how far it is if you know.** Long jobs can be cancelled.

### Permission questions

![A permission question, before and after the wait](mockups/permission.png)

These rules are for every question that gives an app or a program more rights.

**P1. For the first 500 ms the question ignores clicks, taps and keys, and its buttons look inactive.** The time starts again with every click or key during the wait. It also starts again when the question comes back to the front. A press that began before the question appeared never counts.

**P2. No button has the focus at the start, and Enter does nothing until the person has moved to a button.** An accidental "Don't allow" is a wrong answer too.

**P3. Only pressing one of the buttons is an answer.** Escape, a click outside or a time limit closes the question, allows nothing and saves nothing. The app may ask again later.

**P4. Remembering the answer is a separate choice, and it is off.** Settings lists all saved answers and can remove each one.

**P5. The question names the app, the right it gets, and what happens without it.** The name comes from the system. Text from the app is marked as such.

## What the toolkits can't do

The Workspace shell uses GTK 4 without libadwaita. Filespace uses egui.

| Rule | GTK 4 | egui |
| --- | --- | --- |
| H9 to H11, moving the window | `Gtk.HeaderBar` and `Gtk.WindowHandle` handle dragging and clicks. The free area needs an own empty widget | `ViewportCommand::StartDrag` moves the window. The areas and the window menu have to be built |
| H13 to H17, narrow windows | A window can't get smaller than its content asks for, and plain GTK 4 has no breakpoints. They are in libadwaita. The shell needs a small shared container that reports its width and allows less | The width is known in every frame, so this is ordinary code |
| M7, menus past the window | Works, a popover is a surface of its own | Not built in, menus stay inside the window. Use the second half of M7 until [filespace#117](https://github.com/workspace-desktop/filespace/issues/117) is solved |
| S1 to S3, scroll bars | Turn off the `gtk-overlay-scrolling` setting, set sizes in CSS | `ScrollStyle` has all the sizes |
| C4, names for screen readers | Built in for most widgets. Icon buttons need a name | Controls painted by hand have no name until the code sets one with `widget_info` |
| P1, waiting | Best done in the compositor for all questions, see [workspace#168](https://github.com/workspace-desktop/workspace/issues/168) | Filespace asks no permission questions |

Some apps draw no header bar of their own. The plain bar that Workspace draws for them can't follow H1, because the desktop doesn't know their controls. See [decisions.md](decisions.md).

## Quick check for a review

1. Make the window 480 px wide. Can you still reach everything?
2. Open 20 tabs. Can you still grab the window?
3. Take a gray screenshot. Can you tell what is chosen and what is wrong?
4. Put the mouse away. Then put the keyboard away. Does everything work both times?
5. Set the text to 200%. Is anything cut off?
6. Find each new command in the main menu.
7. Press Enter and click quickly while a question opens. Nothing may happen.
