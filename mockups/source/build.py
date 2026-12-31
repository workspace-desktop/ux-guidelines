"""Draws the mockups. Run: python3 mockups/source/build.py (needs chromium)."""
import pathlib, subprocess, tempfile

HERE = pathlib.Path(__file__).resolve().parent
ICONS = {
    "sidebar": '<rect x="2" y="3" width="14" height="12" rx="2"/><path d="M7 3v12"/>',
    "back": '<path d="M11 4 6 9l5 5"/>', "fwd": '<path d="m7 4 5 5-5 5"/>', "up": '<path d="M9 15V4M4 8.500 9 3.500l5 5"/>',
    "search": '<circle cx="8" cy="8" r="4.500"/><path d="m11.500 11.500 3.500 3.500"/>',
    "add": '<path d="M9 4v10M4 9h10"/>', "close": '<path d="m4.500 4.500 9 9m0-9-9 9"/>',
    "menu": '<path d="M3 5h12M3 9h12M3 13h12"/>', "max": '<rect x="4" y="4" width="10" height="10" rx="1"/>',
    "min": '<path d="M4 9h10"/>', "down": '<path d="m5 7 4 4 4-4"/>',
    "folder": '<path d="M2 14V4h5l2 2h7v8z"/>', "newfolder": '<path d="M2 14V4h5l2 2h7v8zM9 8v4M7 10h4"/>',
    "view": '<path d="M7 4h9M7 9h9M7 14h9M2.500 4h1M2.500 9h1M2.500 14h1"/>',
    "lock": '<rect x="4" y="8" width="10" height="7" rx="1.500"/><path d="M6 8V6a3 3 0 0 1 6 0v2"/>',
}
def i(name): return f'<svg viewBox="0 0 18 18">{ICONS[name]}</svg>'
def n(num): return f'<b class="n">{num}</b>' if num else ""
def b(icon, num=None, cls="", text=""): return f'<div class="b p {cls}">{i(icon)}{text}{n(num)}</div>'
def tab(text, on=False, num=None, width=None):
    style = f' style="width:{width}px"' if width else ""
    return f'<div class="tab p {"on" if on else ""}"{style}><span>{text}</span>{i("close")}{n(num)}</div>'
def grab(num=None): return f'<div class="grab">{n(num)}</div>'
def buttons(num=None): return f'<div class="wb p"><i>{i("min")}</i><i>{i("max")}</i><i>{i("close")}</i>{n(num)}</div>'
def win(width, *rows): return f'<div class="win" style="width:{width}px">{"".join(rows)}</div>'
def bar(*parts): return f'<div class="bar">{"".join(parts)}</div>'
def files(*names): return '<div class="list">' + "".join(f"<div>{i('folder')}{x}</div>" for x in names) + '</div><div class="sb"></div>'
def side(items, on): return '<div class="side">' + "".join(f'<div class="{"on" if x == on else ""}">{x}</div>' for x in items) + "</div>"

FILES = (
    "<h2>Wide window, 1000 px</h2>"
    + win(1000,
        bar(b("sidebar", 1), b("back"), b("fwd", cls="off"), tab("Pictures", True, 2), tab("Projects"), tab("Downloads"),
            b("add", 3), grab(4), b("menu", 5), buttons(6)),
        f'<div class="row2">{b("up")}<div class="field" style="flex:1;color:inherit">Home / Pictures</div>{b("view", cls="w", text="List")}{b("newfolder", cls="w", text="New folder")}<div class="field" style="width:190px">{i("search")}Search</div></div>',
        '<div class="body">' + side(["Home", "Pictures", "Downloads", "Trash"], "Pictures") + files("Holidays", "Screenshots", "Wallpapers") + "</div>")
    + "<h2>Narrow window, 480 px, with the main menu open</h2><div class='pair'><div>"
    + win(480,
        bar(b("sidebar", 1), b("back"), tab("Pictures", True, 2, 120), f'<div class="b p w" style="padding:0 6px 0 9px;gap:2px">3{i("down")}{n(7)}</div>',
            grab(4), b("menu", 5), buttons(6)),
        f'<div class="row2">{b("up")}<div class="field" style="flex:1;color:inherit">Pictures</div>{b("view", cls="w")}{b("newfolder", cls="w")}{b("search", cls="w")}</div>',
        '<div class="body">' + files("Holidays", "Screenshots", "Wallpapers") + "</div>")
    + '</div><div><div class="menu">'
    + f'<div style="color:#77777f">{i("fwd")}Forward<kbd>Alt+Right</kbd></div><div>{i("add")}New tab<kbd>Ctrl+T</kbd></div><hr>'
    + "".join(f'<div>{x}<kbd>{i("fwd")}</kbd></div>' for x in ("File", "Edit", "View", "Go", "Tools"))
    + '<hr><div>Settings</div></div><p class="cap">What left the bar is at the top of the menu.</p></div></div>'
)
SETTINGS = (
    "<h2>Wide window, 960 px</h2>"
    + win(960,
        bar(b("sidebar"), f'<div class="field" style="width:166px">{i("search")}Search</div>', b("back"), b("fwd", cls="off"),
            '<strong style="padding:0 10px">Displays</strong>', grab(), b("menu"), buttons()),
        '<div class="body">' + side(["Network", "Displays", "Sound", "Keyboard"], "Displays")
        + '<div class="list"><div>Resolution</div><div>Scale</div><div>Night light</div></div><div class="sb"></div></div>')
    + "<h2>Narrow window, 480 px</h2>"
    + win(480,
        bar(b("sidebar"), b("search"), b("back"), b("fwd", cls="off"), '<strong style="padding:0 10px">Displays</strong>', grab(), b("menu"), buttons()),
        '<div class="body"><div class="list"><div>Resolution</div><div>Scale</div><div>Night light</div></div><div class="sb"></div></div>')
)
def ask(waiting):
    dim = "color:#77777f;border:1px dashed #a5a5ad;background:#f1f1f4" if waiting else ""
    btn = f'style="flex:1;{dim}"'
    return (f'<div class="win" style="width:440px;padding:22px">{i("lock")}'
            '<p style="font-size:18px;font-weight:650;margin:8px 0">Let Example record the screen?</p>'
            "<p>Example can see everything on the screen until you stop it. Without this, sharing your screen won't work.</p>"
            '<p style="margin:14px 0;display:flex;gap:9px;align-items:center"><span style="width:18px;height:18px;border:1.500px solid #5d5d66;border-radius:4px"></span>Remember my answer</p>'
            f'<div style="display:flex;gap:10px"><div class="b w" {btn}>Don\'t allow</div><div class="b w" {btn}>Allow recording</div></div></div>')
PERMISSION = ("<div class='pair'><div><h2>First 500 ms: nothing reacts</h2>" + ask(True) + "</div><div><h2>After that: ready</h2>" + ask(False) + "</div></div>")

PAGES = {"header-files": (FILES, 744), "header-settings": (SETTINGS, 560), "permission": (PERMISSION, 336)}

css = (HERE / "style.css").read_text()
for name, (body, height) in PAGES.items():
    with tempfile.TemporaryDirectory(prefix="mockup-") as tmp:
        page = pathlib.Path(tmp) / "page.html"
        page.write_text(f"<!doctype html><meta charset=utf-8><style>{css}</style>{body}")
        out = HERE.parent / f"{name}.png"
        subprocess.run(["chromium", "--headless", "--disable-gpu", f"--user-data-dir={tmp}/profile", "--hide-scrollbars",
                        "--force-device-scale-factor=2", f"--window-size=1080,{height}", f"--screenshot={out}", page.as_uri()],
                       check=True, stderr=subprocess.DEVNULL, stdout=subprocess.DEVNULL, timeout=60)
        print(out)
