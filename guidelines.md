# Guidelines

First version from 2026-12-31. The points that are still open are in [decisions.md](decisions.md). [research.md](research.md) says where the rules come from, and which source we follow where they disagree.

These rules are for the apps of Workspace, such as Settings, Workspace Monitor and Filespace. They aren't for the shell itself, such as the bar, the dock and the launcher, or for its extensions. The shell is going to change: extensions will use an API that works with any language, without GTK and JavaScript. The one exception is the part about permission questions, because the system asks those on behalf of apps. The rules for how an app looks and behaves don't depend on a toolkit. [Stages of a new app](#stages-of-a-new-app) says which toolkit an app uses.

Each rule has a number, so a review can say "breaks H9". Sizes are logical pixels, before the scale of the screen. An app that breaks a rule says why in its pull request.

[mockups/example-apps.html](mockups/example-apps.html) shows the rules in small example apps. Download it and open it in a browser. The pictures below come from it.

## Principles

1. Nothing is a secret. People don't use what they can't see, and many never try the keys on their keyboard. A key or a gesture is an extra, never the only way.
2. Show what people do most. Keep everything else one visible click away.
3. Nothing moves by itself. The same thing is in the same place, in every app and in every state.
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

**H2. Window buttons and controls share one row.** A title bar above a toolbar wastes a row. A second row is fine if its controls belong to the open tab or page, such as back, the path of a folder and its actions. The only third row is a menu bar that the person turned on, see M9.

**H3. The order is always the same.** From the start of the row to its end:

1. Sidebar button. If the sidebar is on the other side, its button is right before the tab button in step 7, see T11. An app with a start page and no sidebar has the button to that page here, see F6
2. Search button for the whole app, see L1
3. Back, forward and up, if the app has them and no second row
4. Tabs. Apps without tabs have a page switcher or the title here
5. Grab area
6. Actions, the most used one first
7. New tab, then the tab button from T7
8. Main menu
9. Window buttons

People find a control by its place before they read its icon. Tabs come and go, so everything with a fixed place is before or after them, and the grab area takes up the difference. The button for a new tab doesn't follow the last tab. If the window buttons are on the left, the row is mirrored, see H18.

**H4. The bar is 42 px high and its buttons are 34 px high.** Then windows next to each other line up, and the shell already uses these sizes. Both grow with the text size.

**H5. An icon stands alone only if it is one of these: back, forward, up, search, add, close, pin, sidebar, start page, main menu, more, help, to the top, to the bottom, window buttons.** Other actions show an icon and a word. Few icons are understood without one.

**H6. Every control in the bar has a tooltip with its name and its shortcut. It also appears when the control gets the keyboard focus.** That explains the icons and teaches the shortcuts. A dimmed control says there what is missing, such as "Choose a file first".

**H21. A tooltip gets a picture if words alone would need more than a line.** What "Merge" does with two folders is easy to see and hard to read. The picture can move, for a few seconds and then again from the start. Without animations, it shows the moment that explains the most. The words say all of it too, for people who can't see the picture. In the window, a question mark beside such a control shows the same tooltip, also after a click.

**H20. People can place buttons of their own in the second row and in the bottom bar.** Everybody uses other commands all day, and a button is faster than a menu.

- Every command of the main menu can be a button, unless it has a fixed place in the window already. A button has an icon and a word, or only a word if the command has no icon.
- In the second row, they are where the actions are. In the bottom bar, they are between the information and the jump buttons. An app without a second row offers the bottom bar only.
- The header bar can't be changed. It is the same in every app, and it needs its free room for tabs and for grabbing the window. Back, the path, the search, the filter and the jump buttons stay where they are too.
- A right click on either bar opens "Change the buttons". It is also in the main menu. The dialog says for every command whether it is at the top, at the bottom or off, changes the order with two arrow buttons, and has a button that brings the first state back.
- A right click on such a button moves it, puts it into the other bar or removes it. Nobody has to drag anything.
- What doesn't fit goes to the main menu, the last one first, as in H14. If more than six don't fit, they share a submenu there.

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

### Window buttons on the left

**H18. People choose whether the window buttons are on the right or on the left. On the left, the whole frame of the window is mirrored.** That is the header bar, the second row and the bottom bar. The sidebar comes along, unless the person chose a side for it, see T11. If only the three buttons move, they push everything else aside, and one side gets crowded while the other one is empty. In a mirrored window, everything keeps its distance to the window buttons, so it is as easy to find as before.

**H19. These aren't mirrored:**

- Text, lists, forms and pictures. The scroll bar stays at the end of its list.
- Tabs, titles and the path. They read from left to right. In a mirrored bar, they start after the last button on the left, which is the one for a new tab or an action. The grab area follows them. New tabs still open at the end, so the others don't move.
- Back, forward and up, and the two jump buttons. They swap sides as a group and keep their order, because the arrows point that way.
- The buttons in a dialog.

Close is always in the corner of the window. On the left, minimize and maximize follow it, as on macOS. Right-to-left languages mirror the text too, and that is a matter of its own.

### When the window gets narrow

**H13. Every main window works at 480 × 360 px with normal text, and at 960 × 720 px with text at 200%.** "Works" means that every feature can still be reached. Half of a 1366 px laptop screen is 683 px, so narrow windows are normal on a desktop. Dialogs may be smaller.

**H14. The bar gives up space in this order:**

1. Free space shrinks, down to the grab area.
2. Tabs shrink from 210 to 120 px. A long title ends in three dots and has a tooltip.
3. Tabs leave the row until there is room for two. The tab button from T7 shows all of them. Pinned tabs leave last.
4. A page switcher becomes a button with the name of the page.
5. Actions move to the top of the main menu, the last one first. They keep their icon, their word and their shortcut.
6. The room for tabs shrinks to one tab. Then new tab and forward move to the main menu too.

Things that shrink go before things that leave, and tabs leave before actions, because the tab button is right there. Actions never turn into icons without words, because people would have to guess. If something that left fits again, it comes back. Only the width of the window decides what fits, never the number of tabs or which one is open. Otherwise buttons would come and go while people work. The second row follows the same order, and its path field shrinks first. If its search becomes a button, the field opens in place of the row.

**H15. These never leave the window:** window buttons, grab area, sidebar button, search for the whole app, back, the open tab or title, the tab button and the main menu. Without them, people can't find the rest. The main menu may be somewhere else, see M9.

**H16. The controls of the header bar don't move to the bottom when the window gets narrow.** That is for thumbs, and people would have to look for them in a new place. The bottom bar has its own controls at every width.

**H17. The width of the window decides, not the width of the screen.** Otherwise a small window on a large screen keeps the wide layout.

![The header bar of Settings in a wide and in a narrow window](mockups/header-settings.png)

This is how Settings could use its bar.

## Nothing moves

**N1. Only the person changes the size of a window.** If a page needs more room than another one, it scrolls. A window that jumps while people switch pages moves the thing they wanted to click.

**N2. A control has the same size in every state.** A button that switches between "Icons" and "List" has room for the longer word from the start, a counter has room for three digits, and the icons for play and pause sit in buttons of the same size. Otherwise the target gets smaller although the button still does the same job. A button may only change its size if it becomes something else, such as the search button that becomes a text field. Text doesn't become bold when something is chosen, because bold text is wider.

**N3. What comes and goes has its own place, or it opens over the content.** Messages, errors, a clear button and a scroll bar never push other things aside.

**N4. If something has to move, the person did it.** Opening the sidebar or resizing the window may move things. Loading, typing and choosing may not.

## Bottom bar

**B1. An app that shows lists, files or long pages has a bottom bar. It is 38 px high and always visible.** It gives a visible place to things that would otherwise be only a key or a menu entry. An app such as Settings, which has nothing to put there, has none.

**B2. The order is always the same:** the filter, then information such as the number of items, then the buttons people placed there, see H20, then the two buttons that jump to the top and to the bottom, then controls for the view such as the size of icons. All of it is about the page above it, so people look for it there.

**B3. Everything in it is also in the main menu.** The bottom edge of a window can be below the edge of the screen.

**B4. In a narrow window, the filter shrinks to 120 px first, then the buttons people placed there leave, then the information gets shorter.** The buttons go to the main menu, see H20. The jump buttons stay. The longest information counts when the app looks for room, so no button leaves only because someone chose a file.

## Search and filter

**L1. The search for the whole app is always at the top left, next to the sidebar button. Ctrl+K opens it.** In a mirrored window, it is at the top right. If the sidebar button is on the other side, the search is alone in the corner. It is a button with a magnifying glass at every width. People learn one place and can count on it in every app.

**L2. It finds everything people come to this app for, not only what is open or already on the computer.** In an app store, that is every app in the store, such as all of Flathub, and not only the installed ones. In the file manager, that is every file on the computer and on connected drives. In Settings, it is every single setting. In a text editor, it is the open files, the text in them and the files used lately. Pages, places, open tabs and commands are included in every app. Each result says what it is and where it is. A command runs right from the list, so people can find it without knowing its menu. The command is called "Search everything" in every app, and the empty field says what that means there, such as "Search this computer" or "Search all settings".

**L3. A search for less than the whole app says what it searches, such as "Search this folder".** It is at the end of the second row. A bare "Search" there would look like the one from L1. If the field doesn't fit, its button keeps a word too, such as "This folder".

**L4. A filter shortens the list that is already open. It is at the start of the bottom bar, and Ctrl+F goes there.** In a text, "Find in file" has this place. While a filter is on, the bar says how many items it shows, such as "3 of 17", and has a button to clear it. Otherwise people think their files are gone.

**L5. A click turns this button into the text field.** The magnifying glass stays where it was, and the text cursor is in the field. The field takes the room of the other controls in the bar, so there is enough room to type. The button before it, the grab area and the window buttons stay. A sidebar button on the other side leaves during the search, because the results cover the sidebar anyway. A close button, Escape or a click somewhere else ends the search, and everything is back in its old place.

**L6. The results fill the window below the bar. They don't hang from the field as a small list.** There is room for all of them, sorted by kind, with the place of each one next to it. The page stays as it was and comes back when the search ends. An app with tabs has a button "Keep in a tab" there, for people who want to work through the results. Opening a tab for every search would leave tabs behind that nobody asked for.

**L7. A search that takes longer shows what it has so far.** The person's own folders come first, then connected drives, then system files. Later results are added at the end of their group, so nothing moves away from the pointer. The page says that it is still searching, and where it didn't look, such as a network drive or a folder it isn't allowed to read. Otherwise people think the file doesn't exist.

## Tabs and sidebars

**T1. With two or more tabs, every tab shows its close button all the time.** Buttons that appear only under the pointer are easy to miss. Pinned tabs have none, see T8.

**T2. Everything that dragging a tab can do is also in its right-click menu and in the main menu.** Dragging is hard or impossible for some people.

**T3. A visible command opens closed tabs again.** Closing a tab by accident is common.

**T4. The sidebar is visible when the app first starts in a wide window.** People should see what is there before they hide it. The app remembers their choice.

**T5. In a narrow window, the sidebar leaves the layout and its button opens it over the content.** The content needs the width more. Choosing something, Escape or a click outside closes it again.

**T6. A line between two panes can be grabbed over a width of at least 8 px, even if it looks thinner.** A thin line alone is hard to hit. When it has the focus, the arrow keys move it.

**T7. Right before the main menu is a button with the number of tabs, up to "9+". It opens an overview of all of them.** The overview shows a picture and the name of each tab, and has a search, a close button, a pin button and a button for a new tab. All tabs are in one grid, the pinned ones first, and the pictures grow to fill the width. The search field is only as wide as a name needs, about 280 px. It helps with many tabs, and in a narrow window it is the way to those that don't fit. The button is always there, even if all tabs fit or only one is open, because people also use it to see what is in each tab.

**T8. A tab can be pinned.** Pinned tabs come first, are narrower and show a pin. They have no close button, because people pin what they want to keep. They are still there after a restart. Pinning is in the right-click menu, in the main menu and in the overview.

**T9. A pinned tab keeps its page.** If someone opens another folder from it, a new tab opens. Otherwise the pinned folder would be gone after one click.

**T10. A pinned tab shows only an icon if the icons in this app differ, such as those of websites. Otherwise it shows a short name.** In a file manager, every tab would show the same folder.

**T11. People choose the side of the sidebar: it matches the header bar, is always on the left or is always on the right.** Matching is the default, so the sidebar moves with the window buttons, see H18. Some people want it on one side, no matter where the window buttons are. One setting changes it for all apps. The sidebar button is always in the half of the header bar where the sidebar opens. If an app also has a pane with details, that pane is on the side across from the sidebar.

## Menus and commands

**M1. The main menu lists every command of the app.** It is the one place where people can look up what the app can do. The search from L2 finds the same commands, but it only helps people who know what to look for.

**M2. Up to 15 entries stay in one list. A longer menu is split into groups such as File, Edit, View and Tools, one level deep.** Submenus inside submenus are hard to reach with a mouse. A group also has at most 15 entries. If it gets longer, make another group.

**M3. What people do nearly every time they use the app is also visible in the window.** In a study of websites on the desktop, people used a hidden menu in 27% of the cases and a visible one in 48%.

**M4. In the main menu, commands that can't be used now are dimmed, not removed.** People can learn that the command exists, and the others keep their places.

**M5. A right-click menu shows only what fits the clicked thing, and at most 15 entries.** A folder can open in a new tab, a file can't. People have to read a long menu from top to bottom every time, and it covers what they clicked. The most used commands are at the top level, the rest is in submenus. Cut, Copy and Paste always stay and are dimmed. On an empty space, Paste is enough, and in the trash there is no Paste. Everything in it can also be reached another way, because many people never right-click.

**M6. Menus show the shortcut next to the command, right-click menus too.** That is how people learn keys they don't know.

**M7. A menu always opens in its full size, also when it has to leave the window for that. It is never squeezed into the window with a scroll bar.** This goes for right-click menus, the main menu, submenus and drop-down lists, in every app and from its first version on. A menu in a small scroll area hides commands, is ugly and is slow to use. Only the edge of the screen limits a menu: it moves to stay on the screen, and it scrolls only if it is taller than the screen.

A toolkit that draws menus inside the window, as egui does, is no excuse. The app then opens the menu as a surface of its own, see [the table](#what-the-toolkits-can-and-cant-do). Drawing it inside the window is only allowed if the desktop refuses that surface.

**M8. Submenus open on a click, not only when the pointer rests on them.** Waiting for a menu is slow, and a shaky hand loses it again.

**M9. The person chooses where the main menu is: as a button in the header bar, as a menu bar in the window, or as a menu bar at the top of the screen.** One setting changes it for all apps, and a desktop profile such as Infinite Loop can set it. The button is the default, because it takes no extra row. All three show the same menu. The menu never appears only because the mouse passes somewhere: nobody would know about it, and it would open by accident.

**M10. An app describes its menu once, and the desktop or the toolkit draws it.** Then the three places can't differ. If nothing at the top of the screen shows the menu, the app shows it itself, so it never gets lost.

**M11. If the menu isn't in the header bar, a button with three dots takes its place as soon as something doesn't fit.** It has the things from H14, step 5 and 6. Otherwise they would be gone from the window.

**M12. Entries that differ in only a word or two share a submenu.** "Open in split" leads to Right, Left, Top and Bottom instead of taking four entries. The name of the submenu says what is in it. "More" says nothing. In a main menu with groups, they stay in their group, because submenus are only one level deep, see M2.

**M13. A submenu opens beside its menu if there is room on the screen. If not, it opens in place: the menu shows the entries of the submenu, with "Back" at the top.** It goes to the side that its arrow points to, also past the edge of the window, and only the edge of the screen turns it around. Beside is the first choice, because people still see where they came from. In place always fits, also at the edge of the screen. "Back" appears right where the person clicked, so a wrong click is easy to take back. The Left key and Escape go back too. The second click of a double click does nothing, because it would hit an entry nobody has read yet.

**M14. A command that deletes for good isn't in the right-click menu at first, except in the trash.** It would be right next to "Move to trash", and one slip can't be undone. It is in the main menu with its shortcut, and it asks first. In the trash, deleting is what people come for, so "Delete permanently" and "Restore" are in the menu there.

**M15. People can choose what is directly in a long right-click menu.** Everybody uses other commands all day. The entry "Change this menu" is in the menu itself and in the main menu. It lists every command, says where the ones that aren't chosen are, and has a button that brings the first state back. Nothing gets lost, because the submenus and the main menu keep every command. Cut, Copy and Paste can't be taken out, see M5.

**M16. The same kind of thing has the same right-click menu in every app.** The groups always come in this order: open, clipboard, change, then delete and properties. This is what each menu has at first:

| Right click on | Entries |
| --- | --- |
| A folder | Open, Open in new tab, Open in new window, Open in split. Cut, Copy, Paste, Copy path. Rename, Create, Add to, Tools. Move to trash, Properties |
| A file | Open, Open with. Cut, Copy, Paste, Copy path. Rename, Create, Add to starred, Tools. Move to trash, Properties |
| Free space in a folder | New folder, New document. Paste, Select all. View, Sort and group. Open terminal here, Properties |
| Something in the trash | Restore. Cut, Copy. Delete permanently, Properties |
| Free space in the trash | Empty trash. Select all, Properties |
| A place in the sidebar | Open in new tab, Open in new window. Move up, Move down. Rename, Remove from sidebar, Properties. A drive also has Eject |
| A tab | Pin, Move left, Move right, Duplicate. Close, Close others |
| Free space in the header bar | Move, Resize, Minimize, Maximize, Close |
| The second row or the bottom bar | Change the buttons. On a button people placed there, also Move left, Move right, Move to the other bar, Remove |
| Text | Cut, Copy, Paste, Select all |

**M17. Every entry in a menu has an icon, and a command has the same icon everywhere.** People find an entry faster when it has a shape, and a menu where only some entries have one looks unfinished. What is on or off shows a checkbox in that place. One of several choices shows a round mark. The names of the groups in a menu bar have no icons.

"Open in split", "Open with", "Create", "Add to", "Tools", "View", "Sort and group" and "Close others" are submenus. "Tools" has what few people need every day: the terminal, scripts, Copy name and "Change this menu". An entry that isn't in this table gets in only if it is about the clicked thing and people use it every day. Everything else belongs in a submenu or only in the main menu.

## Features and settings

**F1. A pull request that removes, hides or moves a feature says so, and says where to find it now.** Features should never disappear without a word.

**F2. Every command is at most three clicks away from the main window.** That is the main menu, a group and the command. More steps than that are hard to remember. Settings may be deeper, because Settings has a search.

**F3. Don't name a page or group "Advanced".** The word says nothing about the content, and it scares people away from things they need. Name what is in it.

**F4. If a page is long, show the common part and a visible button such as "More options for printing".** The button names what it opens, so nobody has to guess.

**F5. Settings apply at once.** People see the effect right away and don't have to look for a save button. A change that can lock someone out, such as the screen resolution, reverts by itself unless they confirm it.

**F6. An app with many pages of settings starts with all of them at once, as icons with names in groups. It has no sidebar.** Settings has 39 pages. A sidebar shows a part of them, needs scrolling and takes width from every page. That is a layout for phones, where only one column fits. The first button in the header bar leads back to all pages. The name of the open page is in the bar as plain text. A second list of all pages in the bar would only repeat what the first button shows. A sidebar is right for places people switch between all day, such as folders.

**F7. While people search, the pages that have a match are marked, and the others fade.** People learn where a setting is and find it without searching the next time. The matching settings are listed above. Choosing one opens its page and marks the setting there.

**F8. A page of settings uses the width of the window.** Groups are side by side if there is room. A control is right next to its name. If the name is at the left edge and the switch at the right one, people lose the line on the way.

**F9. Settings use the controls of a desktop:** a switch for on and off, radio buttons for a few choices, a list for many. A checkbox is for what only counts later, such as in a form, and for several things in a list. A switch says with the side of its knob and with a line on it, like the one on the switch of a device, that it is on, not only with its color. All choices of a radio group are visible without a click. The words next to a switch or a checkbox can be clicked too.

## Keyboard

**K1. Every action works without a shortcut.** The shortcut is an extra for people who know it.

**K2. No action needs Home, End, Page Up, Page Down, Insert, a function key or the number pad.** Small keyboards don't have them. They may work as a second shortcut.

**K3. The first shortcut of an action uses keys that every keyboard has in the same way.** These are letters, digits, arrows, comma, period, plus and minus together with Ctrl, Shift or Alt. Tab, Enter, Space, Backspace, Delete and Escape also work alone. Characters such as `[` and `/` need extra keys on a German keyboard. Super belongs to the desktop.

**K4. Long lists and pages have buttons that jump to the top and to the bottom.** They are in the bottom bar. Their arrows point to a line, and their tooltips name the keys. Home and End do the same, but few people use them.

**K5. Tab reaches every control in reading order. A toolbar, a row of tabs, a sidebar or a list is one stop, and the arrow keys move inside it.** Otherwise people press Tab dozens of times to get to the content.

**K6. The focus has a ring at least 2 px thick, with a contrast of 3:1 against what is behind it.** People who use the keyboard lose their place without it. It only shows while somebody uses the keyboard: after a click, people know where they are, and the ring looks like a mistake. A text field shows it always, because typing goes there.

**K7. When a menu, a dialog or an open sidebar closes, the focus goes back to where it was.** Otherwise the next key goes somewhere unexpected.

**K8. One page lists all shortcuts and lets people change them. The main menu opens it.** Hands and keyboards differ. The page also lists what the mouse can do, such as Super+drag and holding a button to move the window.

**K9. A way that people can't see is named next to the way they can see.** The menu says "Move" and next to it "Super+drag", and a tooltip names the shortcut. That is how people find out.

## Scroll bars and click areas

**S1. A scroll bar is visible whenever there is more to see, without moving the pointer.** It shows that there is more and how much. It has its own space and never covers content. If there is nothing to scroll, the space stays empty, so the content doesn't jump.

**S2. The bar is at least 8 px thick, and the area that reacts is at least 12 px wide. The handle is at least 40 px long.** In a folder with a million files, the handle would otherwise be too small to hit. The area reaches the edge of its pane, and the edge of the screen in a maximized window.

**S3. The handle has a contrast of 3:1 against its track.** People overlook a pale handle.

**S4. Everything clickable reacts in an area of at least 28 × 28 px.** Smaller targets take longer to hit. Dense lists may go down to 24 px. The visible shape can be smaller than the area. Scroll bars, lines between panes and links in a sentence have their own sizes.

**S5. Nothing that people need appears only under the pointer.** They can't look for something they have never seen.

**S6. A click counts when the button goes up on the same control it went down on.** People can still change their mind and move away.

**S7. If the background of a list has its own right-click menu, there is always free space to click, even when the list is full.** In a file manager, that menu has "New folder" and "Paste". The free space is in three places:

- Between the entries, 6 px in a list and 12 px between icons. An entry gets a background only under the pointer or when it is chosen. That shows where it ends, and the list stays calm.
- Next to the entries, a strip at least 24 px wide over the whole height. A gap of 6 px is hard to hit, and this strip is easy.
- Below the last entry, at least 64 px.

**S8. A near miss costs nothing.** With gaps, people sometimes click next to an entry. A right click there opens the menu of the background and keeps what is chosen. A click with Ctrl or Shift changes nothing. Only a plain click on free space ends the choice. Otherwise someone who has just chosen 40 files would have to start again.

**S9. The edge that resizes a window is at least 8 px wide, and each corner reaches 24 px along both edges.** A thinner edge is hard to hit. At the top, 6 px are enough, because the buttons of the header bar are right below. The pointer changes its shape there. The window buttons keep their distance, so the edge never covers them.

## Meaning and looks

**C1. Every state has a second sign besides color, such as an outline, a shape, an icon or a word.** Some people can't tell the colors apart. A chosen tab, an error and a kind of star can all be told apart in a gray screenshot.

**C2. A control keeps its corner radius in every state.** This is the rule in Workspace today, and changing corners look restless. A chosen control gets a filled surface with an outline all around, or a check mark. It gets no colored line at one edge, because that looks bad on round corners.

**C3. Text has a contrast of 7:1, also the less important kind. On a button, on a chosen thing and on a dimmed control, 4.5:1 is enough.** Light gray on dark gray looks calm in a screenshot and is hard to read in a bright room. Large text, icons and the edges of fields, checkboxes, radio buttons and switches have 3:1. Buttons may have softer edges, because their label shows where they are. This goes for every bundled theme.

**C4. Every control tells screen readers its name, its role and its state, such as "selected".** A tooltip doesn't count. If the control shows a word, the name starts with that word, because people who speak commands say what they see.

**C5. Transitions take at most 200 ms and never block input.** Waiting for them gets annoying. If the person has turned animations off, there are none, and progress shows as text or a still bar. C14 says how smooth they are.

**C6. Labels use sentence case and say what happens.** "Empty trash", not "Empty Trash" or "Trash". Short known names such as "New tab" and "Back" are fine. Three dots at the end mean that the app will ask for something first.

**C7. The window in front differs from the others by more than its color, such as a stronger shadow or an outline.** People need to know where their typing goes.

**C8. The accent color shows what is chosen, what is on and what has the keyboard.** It comes from the settings of the desktop and is the same in all apps. Nothing else in the frame of a window uses it, so it keeps its meaning. Folders may have it too. If it has less than 3:1 against its background, the app makes it stronger until it has.

**C9. People choose between round, slightly round and square corners.** One setting of the desktop is for all windows and everything in them. It also counts for menus and bars, and a theme can't change it. Round is the default. The outline of a window follows its corners without a gap.

**C10. Surfaces aren't flat.** Bars, buttons and menus have a soft light from above and a fine edge. That shows what lies on top of what, and what can be pressed. The light follows the round corners and gets weaker there, as it would on a real edge. A theme can be flat on purpose, but the default theme never is.

**C11. A sidebar may be frosted: what is behind the window shows through it, blurred.** The content of the window is never see-through, because people read there. The sidebar has so much of its own color that C3 is met over white, over black and over anything in between. If the desktop can't blur, or the person has turned it off, the sidebar is solid and nothing else changes. The desktop does the blurring, so an app never gets a picture of other windows. Whether header bars may be frosted too is open, see point 22 in [decisions.md](decisions.md).

**C12. What lies in front of the window may be frosted too, such as a question or a notice.** It shows the content behind it, blurred. People see that it is a layer of its own, and that their work is still there. C3 is met over anything that can be behind it. It is solid if the person has turned blur off or wants a higher contrast, and while the desktop says that the computer is too slow for it. No setting for blur is shared by all desktops. Workspace tells apps whether it blurs, and other desktops can say it with [ext-background-effect-v1](https://wayland.app/protocols/ext-background-effect-v1).

**C13. Things keep a distance from each other.** What lights up under the pointer stays at least 4 px away from the lines and the controls beside it. A menu and its submenu have such a gap too. The first row of a list doesn't touch the line above it, and a field has free room above and below it in its bar. Without that, two edges melt into one, and the window looks cramped.

**C14. What moves is drawn at the full rate of the screen, in step with it.** That goes for small things too, such as a spinner or a progress bar that slides. Phones have screens with 120 Hz now, and next to them, 30 frames a second look broken. Or as Silas puts it: "Frame drops are generally not acceptable when things are moving on screen."

- While nothing moves, nothing is drawn again. Something that only changes now and then, such as a number, is drawn about once a second.
- It stops while the window or the moving part can't be seen.
- At 120 Hz, a frame has 8.3 ms. Slow work, such as reading a folder, copying or making thumbnails, never runs on the thread that draws.
- Check it: measure the time from frame to frame while something moves, first with nothing else to do, then during real work such as a large copy or while a big folder opens. No frame may be missing, and drawing one has to take less time than the fastest screen gives it.
- A suggestion that isn't decided yet: while the computer saves power, about 30 frames a second are enough.

## Questions, errors and undo

**Q1. Offer undo instead of asking "Are you sure?".** People click such questions away without reading. Ask only if undo is impossible.

**Q2. An undo offer stays for at least 10 seconds, and as long as the pointer or the focus is on it.** Some people need longer to read and reach it. The Undo command in the menu keeps working after that.

**Q3. Buttons say what they do, such as "Delete 3 files" and "Cancel".** People often read only the buttons, so "Yes" and "OK" aren't enough. Cancel comes first, the action last.

**Q4. If an action can't be undone, no button is chosen in advance.** Enter does nothing until the person has moved to a button. A quick Enter would otherwise destroy something.

**Q5. An error says what happened and what the person can do now, and has a button for that if possible.** An error without a way out leaves people stuck. Details for a bug report go behind a button.

**Q6. After one second, show that something is still running, and how far it is if you know.** Otherwise people click again. Long jobs can be cancelled.

**Q7. A dialog never locks the view behind it.** People often have to read something there before they can decide, such as the list of files they are about to delete.

- People can move it out of the way by its heading. So it is never attached to its window.
- The window behind it isn't dimmed. People can still scroll, switch tabs and copy text there.
- It stays in front of its window and stays open when people click behind it.
- A question stays about the thing it was opened for, also if people choose something else meanwhile. Only a change that would make the question wrong is locked, such as renaming the file it asks about.

**Q8. A notice appears where the person is looking.** It slides in from the upper edge if the pointer is in the upper half of the window, and from the lower edge otherwise. People who use the keyboard get it near what has the focus. Somebody who works at the top of a large window doesn't see what happens at the bottom.

- It never appears below a pointer that moves, so nobody clicks it by accident. A click on a notice that has just moved there does nothing either.
- All notices are in one place. The next ones join the first, also if the pointer is somewhere else by then. When one goes, the others close the gap.
- None goes by itself while the pointer or the keyboard is on one of them, because the others would move.
- It lies over the content and below the header bar.

**Q9. Work on a thing shows on the thing itself.** A spinner in a corner isn't enough. On a large screen, people look at their file, see nothing, and think that it doesn't work.

- The picture of the thing changes: a file that is being written builds up piece by piece, a deleted one gets crumpled, and a compressed one gets squeezed. One that waits for its turn or has failed is faint, with a small icon.
- Words say it too, such as "Compressing, 40%". They are where the details of the thing are otherwise, so nothing moves. A thin bar shows how far it is from a distance.
- This works in every layout that the app has: icons, lists, tables and trees. In a closed folder, the folder shows it.
- It starts after one second at the latest, as in Q6. Without animations, the picture shows how far it is and holds still.
- If all things are out of view, the bottom bar says it as well. (B1)

### Permission questions

![A permission question during and after the wait](mockups/permission.png)

These rules are for questions in which the system asks whether an app may do something. Password windows are different: the password field has the focus, Enter submits it, and nothing typed before the window appeared goes into it.

**P1. For the first 500 ms, clicks and keys can't answer the question, and its controls look inactive.** People may be clicking or typing when it appears. Escape doesn't close it yet either, because it may be meant for the window behind it. Each new click or typed key starts the time again, but after 2 seconds in total the wait ends. A held key, Tab and the arrow keys don't start it again. A press that began during the wait never counts.

**P2. The focus is on the text of the question and not on a button.** Screen readers then read the question first, and Enter or Space answers nothing by accident. Tab reaches "Don't allow" before the button that allows. If the person didn't cause the question, it doesn't take the keyboard away from the window they type in.

**P3. Only pressing one of the buttons is an answer.** Escape closes the question, allows nothing and saves nothing. A click outside does nothing to it, so people can look something up first, see Q7. The question has no time limit, because some people read slowly.

**P4. Remembering the answer is a separate choice, and it is off.** A quick answer for today shouldn't count forever. Settings lists all saved answers and can remove each one.

**P5. The question names the app, the right it gets, and what happens without it.** People can only decide what they understand. The name comes from the system. If the system can't be sure of it, the question says so and shows the path of the program. Text from the app is marked as such.

**P6. After "Don't allow" or a closed question, the app can't ask the same thing again until the person starts the action again.** Otherwise it could ask until someone gives in.

**P7. No other window can cover the question, and the app that asks can't press its buttons.** The wait from P1 starts again when the question moves or comes back to the front. On-screen keyboards and other aids keep working.

## Stages of a new app

**V1. Every new app is written in Rust with egui.** One language and one toolkit for all apps means that a part built once, such as the header bar, works everywhere.

**V2. That starts with the prototype.** A prototype in JavaScript means writing the app twice. While you work on an egui app, a small change takes about one second to build, so JavaScript saves little time.

V3 is gone. It was about moving a new app from JavaScript to Rust.

**V4. A release candidate only gets fixes.** It gets no new features, not even small ones.

**V5. The rules in this document count from the first alpha.** An alpha may lack features. But a control that breaks a rule gets copied, and people get used to it.

## What the toolkits can and can't do

egui is for every new app. GTK 4 is in the table because some of today's apps still use it. The table comes from reading the code of egui 0.36.2 and GTK 4.24, not from trying each point. "Own code" means that the app has to do it, best in a part that all apps share.

egui can keep nearly all rules. These are the two gaps that own code in an app doesn't easily close:

- **Text from right to left**, such as Arabic and Hebrew, doesn't work, also not in 0.38.1.
- **Menus outside the window** need own code. The [kit](kit) has it, see M7 below.

The [kit](kit) is the part that all apps share. It has a header bar with the window buttons, and menus that can leave the window. Its [readme](kit/README.md) lists the rules that it covers and what is missing.

New apps should start with egui 0.38.1 and not with 0.36.2. It adds arrow keys in menus, the missing roles for screen readers, the fonts of the system and color emoji. It also fixes windows on Wayland that redraw without a pause while a text field is in use. It needs Rust 1.95, the same as 0.36.2. Ubuntu 26.04 has 1.93, which is why the file picker of Workspace uses 0.35. An app that is built on such a system needs a newer Rust than the one of the system.

| Rule | egui | GTK 4 |
| --- | --- | --- |
| H3, order | All drawn by hand, no limit | `Gtk.HeaderBar` puts its title in the center. Put an own title at the start and an empty one in the center |
| H6, tooltips with the keyboard | Own code. A dimmed control has to stay reachable with Tab | Own code. The documentation promises it, but the code doesn't do it |
| H9 to H11, moving the window | `ViewportCommand::StartDrag` moves the window. The areas have to be built | `Gtk.HeaderBar` and `Gtk.WindowHandle` do it. The free area needs an own empty widget |
| H10, buttons that move the window | A little own code starts the move. egui drops the click by itself after 6 points | Built in |
| H11, double click | Always 0.3 s, unless the app reads the setting of the desktop and passes it on | Built in, with the time of the desktop |
| H11, window menu | With the mouse, winit can ask the compositor for it. With the keyboard, the app needs its own menu | The same. Workspace's own compositor doesn't answer the request yet |
| H13, text at 200% | `zoom_factor` makes everything larger. Reading the setting of the desktop is own code | Follows the setting of the desktop |
| H13 to H17, narrow windows | The width is known in every frame, so this is ordinary code | A window can't get smaller than its content asks for, and plain GTK 4 has no breakpoints. This needs an own container that reports its width |
| H18 and H19, mirrored window | Drawn by hand, so the order is free. Filespace already follows the side of the window buttons | Only moves the window buttons, with the setting `gtk-decoration-layout`. The rest is own code |
| H20, own buttons | Own code, drawn from a saved list of commands | The same |
| T7 to T10, overview and pinned tabs | Own code. Filespace can lock a tab already, which is close to T9 | libadwaita has both. Without it, own code |
| M7, menus past the window | egui draws menus inside the window and squeezes them. Never leave it like that. filespace#141 gives a menu a surface of its own on Wayland and X11. The [kit](kit) has that code now. Drop-down lists still stay in the window | Built in |
| M9 and M10, place of the menu | The app has to hand out its menu with its own code | An app can hand its menu to the desktop. Workspace has to read and draw it |
| M13, submenus | Beside is built in, in place is own code. In 0.36.2, arrow keys don't work in menus, and Escape closes all levels at once | `Gtk.PopoverMenu` can do both, with the flags `NESTED` and `SLIDING`. The app has to choose |
| F6 to F8, settings | The width is known in every frame, so this is ordinary code | `Gtk.FlowBox` for the icons. The groups need the same container as H13 |
| K5, one stop for Tab | Own code | Built in for lists, own code for toolbars |
| K6, focus ring | Own code | Built in, 2 px |
| K7, focus goes back | Own code. A dialog doesn't take the focus when it opens either | Built in for popovers |
| Q7, dialogs | `egui::Window` can be moved and blocks nothing. Don't use `egui::Modal`, because it dims and locks the window. A window of its own works too, but on Wayland egui can't keep it in front of the main window | Set `transient-for` and leave `modal` off. Some desktops attach modal windows to their parent |
| S1 to S3, scroll bars | `ScrollStyle` has the sizes. Space that stays empty without a bar is own code | The normal sizes already fit. Turn off `gtk-overlay-scrolling` and show the bars always |
| S6, letting go elsewhere | Partly built in. A press that lasts longer than 0.8 s doesn't count as a click, so buttons need own code | Built in |
| S7, free space in lists | Filespace already has the menu for free space, but its rows touch each other. Draw them a little smaller than their places | Own code. None of the lists in Workspace has it so far |
| N1 and N2, sizes | Windows keep their size. Give a control a fixed smallest size, measured from its longest text | A window grows by itself if a page needs more, so put pages into a `Gtk.ScrolledWindow`. A `Gtk.Stack` with `hhomogeneous` keeps room for the widest text |
| C4, names for screen readers | Controls painted by hand need a name from `widget_info`. 0.36.2 also has no roles for menus, tabs, lists and dialogs | Built in for most widgets. Icon buttons need a name |
| C5, less motion | A little own code that reads the setting | Built in, but some movements of the theme take 300 ms and have to be shortened |
| C14, smooth motion | `request_repaint` in each frame in which something moves. It draws the whole window again, so a frame must stay cheap. With the [kit](kit), `KIT_FRAMES=1` counts the missing frames | `add_tick_callback` runs in step with the screen. Don't use a timer for it |
| P1 to P7, permission questions | Doesn't apply, the system asks | Waiting and P7 belong in the compositor, see [workspace#168](https://github.com/workspace-desktop/workspace/issues/168) |

Some apps draw no header bar of their own. The plain bar that Workspace draws for them can't follow H1 and H4, because the desktop doesn't know their controls. See [decisions.md](decisions.md).

## Quick check for a review

1. Make the window 480 px wide. Can you still reach everything?
2. Open 20 tabs. Can you still grab the window?
3. Is there anything that only a key, a gesture or a hidden button can do?
4. Switch through all pages, tabs and states. Does any button or the window move or change its size?
5. Put the window buttons on the left. Is the whole frame mirrored, with Close in the corner? Try the sidebar on both sides too.
6. Take a gray screenshot. Can you tell what is chosen and what is wrong?
7. Put the mouse away. Then put the keyboard away. Does everything work both times?
8. Set the text to 200% in a window of 960 × 720 px. Is anything cut off?
9. Search for something with Ctrl+K. Do the results fill the window, and is the page as before when you close them?
10. Right click a few things in a window of 480 px. Are there at most 15 entries, and does every submenu fit? Do the menus open in full size and leave the window instead of scrolling? Can you reach the menu of the background in a full list?
11. Find each new command in the main menu and with the search for the whole app.
12. Open a dialog. Can you move it away, and scroll and read what is behind it?
13. For a permission question, press Enter and click quickly while it opens. Nothing may happen.
14. Copy, compress and delete a large file in each layout. Do you see it on the file itself, without looking anywhere else?
15. Make something happen with the pointer at the top of the window, and again at the bottom. Does the notice appear close to it?
16. Turn blur off on the desktop. Is everything solid and as easy to read as before?
17. Start a large copy and look at something that moves. Measure the frames. Is none of them missing?
