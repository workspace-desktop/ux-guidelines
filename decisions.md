# Decisions for Silas

The [guidelines](guidelines.md) already assume the recommendation of each point. An answer like "1 yes, 4 no" is enough.

You can try points 2, 3, 4, 5, 6 and 8 in the [example apps](mockups/example-apps.html). Download the file and open it in a browser.

## 1. Same height for all header bars?

**Recommendation:** Yes, 42 px, as in the shell. Filespace goes from 46 to 42 px. Its buttons are 34 px high already and still fit. The other way round works too, but more windows would have to change.

## 2. One main menu with every command?

**Recommendation:** Yes, and no menu bar with File, Edit and View across the window. The menu button before the window buttons opens a list with these groups. A menu bar would show the groups all the time, but it takes a row of its own or fills the header bar. In Filespace this is real work: it has 138 commands, and its main menu has 11 entries.

## 3. Scroll bars always visible?

**Recommendation:** Yes, as the default in every app. [workspace#178](https://github.com/workspace-desktop/workspace/issues/178) asks for an option that turns this on. It would become an option that turns it off.

## 4. Smallest window size?

**Recommendation:** 480 × 360 px. Two windows then fit next to each other on every laptop. Filespace needs at least 800 × 480 px today, so it can't fill half of a 1366 px screen. Smaller than 480 px is for phones, and we don't design for those. Dialogs may be smaller.

## 5. Should a permission question also wait if you caused it yourself?

[workspace#168](https://github.com/workspace-desktop/workspace/issues/168) leaves out windows that you just opened yourself.

**Recommendation:** Keep that for normal windows, but let permission questions always wait 500 ms. A double click that starts a program would otherwise answer its question with the second click. Reading the question takes longer than the wait. After 2 seconds the wait ends in any case, so nobody gets stuck.

## 6. A second sign for chosen controls?

The `AGENTS.md` of Workspace says that chosen, pressed and hovered controls look different through color only. That clashes with your wish that color is never the only sign.

**Recommendation:** Change that sentence. Controls keep their corner radius, as they do now. A chosen control also gets a line, a check mark or bold text. Pressed and hovered can stay a matter of color, because the person is doing it at that moment.

## 7. Capital letters in labels?

**Recommendation:** "New folder" instead of "New Folder" everywhere. That matches the headings in our writing rules, and translators don't need to know English title rules. Filespace mixes both today.

## 8. What about apps without a header bar of their own?

[workspace#158](https://github.com/workspace-desktop/workspace/issues/158) is about these. Workspace can't know which tabs or buttons such an app has.

**Recommendation:** Give them a plain bar of 32 px with the title and the window buttons. This is the only exception to "no empty title bars". A bar without use should at least be small.

## 9. Which license for this repository?

**Recommendation:** CC BY 4.0. Everyone may use and change the text if they name the source. Text under it can be used in Workspace, which is GPLv3, and in Filespace, which is Apache 2.0. CC BY-SA 4.0 would force changed versions to stay under the same license, but then its text doesn't fit into Filespace. This is not legal advice.

## 10. Make the repository public?

**Recommendation:** Yes, after you agree to the text and a license file is in place. Before that, others can't use it anyway.

## Where I would push back

**"Header bars that do stuff" has a limit.** If tabs and buttons fill the whole bar, nobody can grab the window. That is why H9 keeps 48 px free, even if a tab gets shorter for it.

**"Never hide anything" doesn't work word for word.** If all 138 commands of Filespace had a button, nobody would find the important ones. The guidelines keep the part that matters: nothing gets removed, frequent things are visible, and the rest is in one complete list.

**Bars and buttons that always stay visible cost space.** Permanent scroll bars take at least 12 px per list. I think that is worth it on a desktop, and people who disagree get the option from point 3.
