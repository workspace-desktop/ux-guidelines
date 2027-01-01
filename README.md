# UX guidelines

How the apps of Workspace should look and behave. The shell and its extensions are not part of this.

This is the first version. Some points are still open.

- [guidelines.md](guidelines.md) has the rules, each with its reason. Start here if you design, build or review something.
- [decisions.md](decisions.md) lists what Silas needs to decide, with a recommendation for each point.
- [research.md](research.md) says where the rules come from, with links.
- [mockups/example-apps.html](mockups/example-apps.html) shows the rules in small example apps you can click. Download it and open it in a browser. `python3 mockups/build.py` makes the pictures from it and needs Chromium.
- [kit](kit) has the rules as code: the header bar, the bottom bar and the menus, in Rust with egui, and a small example app. It has only just started.

## Changing a rule

Open a pull request that changes the rule and its reason together. Keep the numbers of the other rules, because reviews refer to them. A new rule gets the next free number in its section.

If the kit already does what the rule is about, change the kit in the same pull request.

Write in your own words and link to the source. Don't copy text or pictures from other guidelines.

## License

The code in [kit](kit) is under [Apache 2.0](kit/LICENSE). Everything else is under [CC BY 4.0](LICENSE). You may use, share and change it, also in a product you sell. Name "Workspace UX guidelines" as the source, link to this repository and to the license, and say if you changed something.
