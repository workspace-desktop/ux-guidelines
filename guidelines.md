# Guidelines

Draft from 2026-12-31. Silas hasn't agreed to it yet. The open points are in [decisions.md](decisions.md). [research.md](research.md) says where the rules come from, and which source we follow where they disagree.

These rules are for Workspace and its apps, such as Settings, Workspace Monitor and Filespace. Each rule has a number, so a review can say "breaks H9". Sizes are logical pixels, before the scale of the screen. An app that breaks a rule says why in its pull request.

[mockups/example-apps.html](mockups/example-apps.html) shows the rules in small example apps. Download it and open it in a browser. The pictures below come from it.

## Principles

1. Nothing is a secret. People don't use what they can't see, and many never try the keys on their keyboard. A key or a gesture is an extra, never the only way.
2. Show what people do most. Keep everything else one visible click away.
3. The same thing is in the same place in every app.
4. A narrow window moves features to another place and never drops them.
5. Everything works with the mouse alone and with the keyboard alone.
6. Color is never the only sign.
7. A mistake can be undone, and an accident never counts as an answer.

## Header bars

The header bar is the top row of a window. It holds the window buttons and the controls people use most.

![The header bar of a file manager in a wide and in a narrow window](mockups/header-files.png)

The striped part is the grab area from H9.

### What goes in

**H1. The header bar of every main window has at least one of these: tabs, a page switcher, back and forward, search, or an action.** A bar with only a title takes the best place in the window and does nothing. Small dialogs need no header bar. People move a dialog by its heading, and a button that closes it is always visible.

**H2. Window buttons and controls share one row.** A title bar above a toolbar wastes a row. A second row is fine if its controls belong to the open tab or page, such as back, the path of a folder and its actions. There is never a third row.

**H3. The order is always the same.** From the start of the row to its end:

1. Sidebar button
2. Search for the whole app, see L1
3. Back and forward, if there is no second row
4. Tabs, the tab button from T7 and the button for a new tab. Apps without tabs have a page switcher or the title here
5. Grab area
6. Actions, the most used one first
7. Main menu
8. Window buttons

People find a control by its place before they read its icon. The grab area is in the middle, so the actions stay in place when a tab opens. If someone moves the window buttons to the left, those go first and the rest keeps its order. Right-to-left languages mirror the row.

**H4. The bar is 42 px high and its buttons are 34 px high.** Then windows next to each other line up, and the shell already uses these sizes. Both grow with the text size.

**H5. An icon stands alone only if it is one of these: back, forward, up, search, add, close, pin, sidebar, main menu, more, window buttons.** Other actions show an icon and a word. Few icons are understood without one.

**H6. Every control in the bar has a tooltip with its name and its shortcut. It also appears when the control gets the keyboard focus.** That explains the icons and teaches the shortcuts. A dimmed control says there what is missing, such as "Choose a file first".

### What stays out

**H7. These don't go in the header bar:**

- The name or logo of the app as its title. The name of the open page or file says more.
- Progress and messages. They come and go and would move the controls.
- Actions that can't be undone. People click here fast and often. Such an action goes in the second row or next to the thing it changes, and it asks first.
- Settings that people change once. They take space from things people need daily.
- A search or filter for only the open page. See the part about search for its place.

**H8. Controls don't move or vanish when the selection changes.** What can't be used now is dimmed and stays in place, so people don't hit the wrong button. The controls may change when people switch to another page or tab.

### Where you grab the window

**H9. There is always a free area of at least 48 px across the full height of the bar.** Nothing covers it, not even many tabs. Buttons move the window too, see H10, but most people don't know that, and tabs only move themselves. In a split window, one such area for the whole bar is enough. No source names a size, so 48 px is our own number, twice the smallest target that WCAG allows.

**H10. The title, the gaps and the buttons move the window too.** If someone holds a button and pulls, the window moves and the button does nothing. GNOME apps do this, and it makes nearly the whole bar a handle. Tabs, text fields and sliders keep their own dragging. A single tab looks and works like a title.

**H11. In these places, a double click maximizes or restores the window, and a right click opens the window menu.** It has Move, Resize, Minimize, Maximize and Close, so nobody needs to drag. Next to Move it says "Super+drag", because that works anywhere in the window and nobody can guess it. The keyboard opens the menu too. A right click on a tab opens the menu of the tab, even if there is only one.

**H12. In a maximized window, controls react up to the edge of the screen.** If Close is the last button, a click in the very corner closes the window. The edge stops the pointer, so these are the easiest targets on the screen.

### When the window gets narrow

**H13. Every main window works at 480 × 360 px with normal text, and at 960 × 720 px with text at 200%.** "Works" means that every feature can still be reached. Half of a 1366 px laptop screen is 683 px, so narrow windows are normal on a desktop. Dialogs may be smaller.

**H14. The bar gives up space in this order:**

1. Free space shrinks, down to the grab area.
2. Tabs shrink from 210 to 120 px, and search fields a little too. A long title ends in three dots and has a tooltip.
3. The search field for the whole app becomes a button in the same place.
4. Tabs leave the row until two are left. The tab button from T7 shows all of them. Pinned tabs stay.
5. A page switcher becomes a button with the name of the page.
6. Actions move to the top of the main menu, the last one first. They keep their icon, their word and their shortcut.
7. New tab and forward move there too. Then only the open tab stays, and pinned tabs leave last.

Things that shrink go before things that leave, and tabs leave before actions, because the tab button is right there. Actions never turn into icons without words, because people would have to guess. The second row follows the same order, and its path field shrinks first. If its search becomes a button, the field opens in place of the row.

**H15. These never leave the window:** window buttons, grab area, sidebar button, search for the whole app, back, the open tab or title, the tab button and the main menu. Without them, people can't find the rest. The main menu may be somewhere else, see M9.

**H16. The controls of the header bar don't move to the bottom when the window gets narrow.** That is for thumbs, and people would have to look for them in a new place. The bottom bar has its own controls at every width.

**H17. The width of the window decides, not the width of the screen.** Otherwise a small window on a large screen keeps the wide layout.

![The header bar of Settings in a wide and in a narrow window](mockups/header-settings.png)

This is how Settings could use its bar.

## Bottom bar

**B1. An app that shows lists, files or long pages has a bottom bar. It is 38 px high and always visible.** It gives a visible place to things that would otherwise be only a key or a menu entry. An app such as Settings, which has nothing to put there, has none.

**B2. The order is always the same:** the filter, then information such as the number of items, then the buttons "Top" and "Bottom", then controls for the view such as the size of icons. All of it is about the page above it, so people look for it there.

**B3. Everything in it is also in the main menu.** The bottom edge of a window can be below the edge of the screen.

**B4. In a narrow window, the information gets shorter first, then the filter shrinks to 120 px.** The buttons stay with their words.

## Search and filter

**L1. The search for the whole app is always at the top left, next to the sidebar button. Ctrl+K opens it.** People learn one place and can count on it in every app. The list of results opens right below it.

**L2. It finds everything the app has: pages, places, open tabs, files, settings and commands.** Each result says what it is. A command runs right from the list, so people can find it without knowing its menu.

**L3. A search for less than the whole app says what it searches, such as "Search this folder".** It is at the end of the second row. A bare "Search" there would look like the one from L1.

**L4. A filter shortens the list that is already open. It is at the start of the bottom bar, and Ctrl+F goes there.** In a text, "Find in file" has this place. While a filter is on, the bar says how many items it shows, such as "3 of 17", and has a button to clear it. Otherwise people think their files are gone.

## Tabs and sidebars

**T1. With two or more tabs, every tab shows its close button all the time.** Buttons that appear only under the pointer are easy to miss. Pinned tabs have none, see T8.

**T2. Everything that dragging a tab can do is also in its right-click menu and in the main menu.** Dragging is hard or impossible for some people.

**T3. A visible command opens closed tabs again.** Closing a tab by accident is common.

**T4. The sidebar is visible when the app first starts in a wide window.** People should see what is there before they hide it. The app remembers their choice.

**T5. In a narrow window, the sidebar leaves the layout and its button opens it over the content.** The content needs the width more. Choosing something, Escape or a click outside closes it again.

**T6. A line between two panes can be grabbed over a width of at least 8 px, even if it looks thinner.** A thin line alone is hard to hit. When it has the focus, the arrow keys move it.

**T7. Next to the tabs is a button with the number of tabs. It opens an overview of all of them.** The overview shows a picture and the name of each tab, and has a search, a close button, a pin button and a button for a new tab. It helps with many tabs, and in a narrow window it is the way to those that don't fit. The button is there from the second tab on.

**T8. A tab can be pinned.** Pinned tabs come first, are narrower and show a pin. They have no close button, because people pin what they want to keep. They are still there after a restart. Pinning is in the right-click menu, in the main menu and in the overview.

**T9. A pinned tab keeps its page.** If someone opens another folder from it, a new tab opens. Otherwise the pinned folder would be gone after one click.

**T10. A pinned tab shows only an icon if the icons in this app differ, such as those of websites. Otherwise it shows a short name.** In a file manager, every tab would show the same folder.

## Menus and commands

**M1. The main menu lists every command of the app.** It is the one place where people can look up what the app can do. The search from L2 finds the same commands, but it only helps people who know what to look for.

**M2. Up to 15 entries stay in one list. A longer menu is split into groups such as File, Edit, View and Tools, one level deep.** Submenus inside submenus are hard to reach with a mouse. A group also has at most 15 entries. If it gets longer, make another group.

**M3. What people do nearly every time they use the app is also visible in the window.** In a study of websites on the desktop, people used a hidden menu in 27% of the cases and a visible one in 48%.

**M4. In the main menu, commands that can't be used now are dimmed, not removed.** People can learn that the command exists, and the others keep their places.

**M5. A right-click menu shows only what fits the clicked thing.** Short menus are faster. Cut, Copy and Paste always stay and are dimmed. Everything in it can also be reached another way, because many people never right-click.

**M6. Menus show the shortcut next to the command, right-click menus too.** That is how people learn keys they don't know.

**M7. A menu can reach past the edge of its window. It scrolls only if it is taller than the screen.** If the toolkit can't do that, the menu scrolls inside the window, and its scroll bar is always visible. Otherwise a small window hides commands.

**M8. Submenus open on a click, not only when the pointer rests on them.** Waiting for a menu is slow, and a shaky hand loses it again.

**M9. The person chooses where the main menu is: as a button in the header bar, as a menu bar in the window, or as a menu bar at the top of the screen.** One setting changes it for all apps, and a desktop profile such as Infinite Loop can set it. The button is the default, because it takes no extra row. All three show the same menu.

**M10. An app describes its menu once, and the desktop or the toolkit draws it.** Then the three places can't differ. If nothing at the top of the screen shows the menu, the app shows it itself, so it never gets lost.

**M11. If the menu isn't in the header bar, a button with three dots takes its place as soon as something doesn't fit.** It has the things from H14, step 6 and 7. Otherwise they would be gone from the window.

## Features and settings

**F1. A pull request that removes, hides or moves a feature says so, and says where to find it now.** Features should never disappear without a word.

**F2. Every command is at most three clicks away from the main window.** That is the main menu, a group and the command. More steps than that are hard to remember. Settings may be deeper, because Settings has a search.

**F3. Don't name a page or group "Advanced".** The word says nothing about the content, and it scares people away from things they need. Name what is in it.

**F4. If a page is long, show the common part and a visible button such as "More options for printing".** The button names what it opens, so nobody has to guess.

**F5. Settings apply at once.** People see the effect right away and don't have to look for a save button. A change that can lock someone out, such as the screen resolution, reverts by itself unless they confirm it.

## Keyboard

**K1. Every action works without a shortcut.** The shortcut is an extra for people who know it.

**K2. No action needs Home, End, Page Up, Page Down, Insert, a function key or the number pad.** Small keyboards don't have them. They may work as a second shortcut.

**K3. The first shortcut of an action uses keys that every keyboard has in the same way.** These are letters, digits, arrows, comma, period, plus and minus together with Ctrl, Shift or Alt. Tab, Enter, Space, Backspace, Delete and Escape also work alone. Characters such as `[` and `/` need extra keys on a German keyboard. Super belongs to the desktop.

**K4. Long lists and pages have buttons that jump to the top and to the bottom.** They are in the bottom bar and have words. Home and End do the same, but few people use them.

**K5. Tab reaches every control in reading order. A toolbar, a row of tabs, a sidebar or a list is one stop, and the arrow keys move inside it.** Otherwise people press Tab dozens of times to get to the content.

**K6. The focus has a ring at least 2 px thick, with a contrast of 3:1 against what is behind it.** People who use the keyboard lose their place without it.

**K7. When a menu, a dialog or an open sidebar closes, the focus goes back to where it was.** Otherwise the next key goes somewhere unexpected.

**K8. One page lists all shortcuts and lets people change them. The main menu opens it.** Hands and keyboards differ. The page also lists what the mouse can do, such as Super+drag and holding a button to move the window.

**K9. A way that people can't see is named next to the way they can see.** The menu says "Move" and next to it "Super+drag", and a tooltip names the shortcut. That is how people find out.

## Scroll bars and click areas

**S1. A scroll bar is visible whenever there is more to see, without moving the pointer.** It shows that there is more and how much. It has its own space and never covers content.

**S2. The bar is at least 8 px thick, and the area that reacts is at least 12 px wide. The handle is at least 40 px long.** In a folder with a million files, the handle would otherwise be too small to hit. The area reaches the edge of its pane, and the edge of the screen in a maximized window.

**S3. The handle has a contrast of 3:1 against its track.** People overlook a pale handle.

**S4. Everything clickable reacts in an area of at least 28 × 28 px.** Smaller targets take longer to hit. Dense lists may go down to 24 px. The visible shape can be smaller than the area. Scroll bars, lines between panes and links in a sentence have their own sizes.

**S5. Nothing that people need appears only under the pointer.** They can't look for something they have never seen.

**S6. A click counts when the button goes up on the same control it went down on.** People can still change their mind and move away.

## Meaning and looks

**C1. Every state has a second sign besides color, such as a shape, an icon, bold text or a word.** Some people can't tell the colors apart. A chosen tab, an error and a kind of star can all be told apart in a gray screenshot.

**C2. A control keeps its corner radius in every state.** This is the rule in Workspace today, and changing corners look restless. A chosen control gets a line, a check mark or bold text instead.

**C3. Text has a contrast of 4.5:1. Large text, icons and edges that people need to recognize a control have 3:1.** Less is hard to read in a bright room. This goes for every bundled theme. Dimmed controls have at least 3:1, so people can still read them.

**C4. Every control tells screen readers its name, its role and its state, such as "selected".** A tooltip doesn't count. If the control shows a word, the name starts with that word, because people who speak commands say what they see.

**C5. Transitions take at most 200 ms and never block input.** Waiting for them gets annoying. If the person has turned animations off, there are none, and progress shows as text or a still bar.

**C6. Labels use sentence case and say what happens.** "Empty trash", not "Empty Trash" or "Trash". Short known names such as "New tab" and "Back" are fine. Three dots at the end mean that the app will ask for something first.

**C7. The window in front differs from the others by more than its color, such as a bold title or a stronger shadow.** People need to know where their typing goes.

## Questions, errors and undo

**Q1. Offer undo instead of asking "Are you sure?".** People click such questions away without reading. Ask only if undo is impossible.

**Q2. An undo offer stays for at least 10 seconds, and as long as the pointer or the focus is on it.** Some people need longer to read and reach it. The Undo command in the menu keeps working after that.

**Q3. Buttons say what they do, such as "Delete 3 files" and "Cancel".** People often read only the buttons, so "Yes" and "OK" aren't enough. Cancel comes first, the action last.

**Q4. If an action can't be undone, no button is chosen in advance.** Enter does nothing until the person has moved to a button. A quick Enter would otherwise destroy something.

**Q5. An error says what happened and what the person can do now, and has a button for that if possible.** An error without a way out leaves people stuck. Details for a bug report go behind a button.

**Q6. After one second, show that something is still running, and how far it is if you know.** Otherwise people click again. Long jobs can be cancelled.

### Permission questions

![A permission question during and after the wait](mockups/permission.png)

These rules are for questions in which the system asks whether an app may do something. Password windows are different: the password field has the focus, Enter submits it, and nothing typed before the window appeared goes into it.

**P1. For the first 500 ms, clicks and keys can't answer the question, and its controls look inactive.** People may be clicking or typing when it appears. Each new click or typed key starts the time again, but after 2 seconds in total the wait ends. A held key, Tab and the arrow keys don't start it again. A press that began during the wait never counts.

**P2. The focus is on the text of the question and not on a button.** Screen readers then read the question first, and Enter or Space answers nothing by accident. Tab reaches "Don't allow" before the button that allows. If the person didn't cause the question, it doesn't take the keyboard away from the window they type in.

**P3. Only pressing one of the buttons is an answer.** Escape or a click outside closes the question, allows nothing and saves nothing. The question has no time limit, because some people read slowly.

**P4. Remembering the answer is a separate choice, and it is off.** A quick answer for today shouldn't count forever. Settings lists all saved answers and can remove each one.

**P5. The question names the app, the right it gets, and what happens without it.** People can only decide what they understand. The name comes from the system. If the system can't be sure of it, the question says so and shows the path of the program. Text from the app is marked as such.

**P6. After "Don't allow" or a closed question, the app can't ask the same thing again until the person starts the action again.** Otherwise it could ask until someone gives in.

**P7. No other window can cover the question, and the app that asks can't press its buttons.** The wait from P1 starts again when the question moves or comes back to the front. On-screen keyboards and other aids keep working.

## What the toolkits can't do

The Workspace shell uses GTK 4 without libadwaita. Filespace uses egui.

| Rule | GTK 4 | egui |
| --- | --- | --- |
| H3, order | `Gtk.HeaderBar` puts its title in the center. Put an own title at the start and an empty one in the center | All drawn by hand, no limit |
| H9 to H11, moving the window | `Gtk.HeaderBar` and `Gtk.WindowHandle` handle dragging and double clicks. The free area needs an own empty widget | `ViewportCommand::StartDrag` moves the window. The areas have to be built |
| H11, window menu | GTK asks the compositor to show it. Workspace's own compositor doesn't answer that yet | egui has no command for it. The app has to draw the menu itself |
| H10, buttons that move the window | Built in. A button counts when it is released, and the bar takes over once the pointer moves | The app has to notice the pull, start the move and drop the click |
| T7 to T10, overview and pinned tabs | libadwaita has both. Without it, they have to be built | Have to be built. Filespace can lock a tab already, which is close to T9 |
| M9 and M10, place of the menu | An app can hand its menu to the desktop, and GTK hides it in the window if the setting `gtk-shell-shows-menubar` is on. Workspace has to read and draw it | The app has to hand out its menu with its own code |
| H13 to H17, narrow windows | A window can't get smaller than its content asks for, and plain GTK 4 has no breakpoints. They are in libadwaita. The shell needs a small shared container that reports its width and allows less | The width is known in every frame, so this is ordinary code |
| M7, menus past the window | Works, a popover is a surface of its own | Not built in. Menus scroll inside the window until [filespace#117](https://github.com/workspace-desktop/filespace/issues/117) is solved |
| S1 to S3, scroll bars | Turn off the `gtk-overlay-scrolling` setting, set sizes in CSS | `ScrollStyle` has all the sizes |
| C4, names for screen readers | Built in for most widgets. Icon buttons need a name | Controls painted by hand have no name until the code sets one with `widget_info` |
| P1 to P7, permission questions | Waiting and P7 belong in the compositor, see [workspace#168](https://github.com/workspace-desktop/workspace/issues/168) | Doesn't apply, the system asks |

Some apps draw no header bar of their own. The plain bar that Workspace draws for them can't follow H1 and H4, because the desktop doesn't know their controls. See [decisions.md](decisions.md).

## Quick check for a review

1. Make the window 480 px wide. Can you still reach everything?
2. Open 20 tabs. Can you still grab the window?
3. Is there anything that only a key, a gesture or a hidden button can do?
4. Take a gray screenshot. Can you tell what is chosen and what is wrong?
5. Put the mouse away. Then put the keyboard away. Does everything work both times?
6. Set the text to 200% in a window of 960 × 720 px. Is anything cut off?
7. Find each new command in the main menu and with the search at the top left.
8. For a permission question, press Enter and click quickly while it opens. Nothing may happen.
