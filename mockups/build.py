"""Makes the pictures from example-apps.html. Run: python3 mockups/build.py (needs Chromium)."""
import pathlib
import subprocess
import tempfile

HERE = pathlib.Path(__file__).resolve().parent
# Per picture: heading, window width, height to show, settings of the page
PICTURES = {
    "header-files": [
        ("Wide window, 1000 px", 1000, 402, "app=files&grab=1"),
        ("Narrow window, 480 px, with the main menu open", 480, 490, "app=files&grab=1&menu=main"),
    ],
    "header-settings": [
        ("Wide window with all settings, 1000 px", 1000, 562, "app=settings&grab=1"),
        ("Narrow window with one page, 480 px", 480, 562, "app=settings&grab=1&pane=Displays"),
    ],
    "permission": [
        ("First 500 ms: nothing reacts", 480, 402, "app=ask&state=wait"),
        ("After that: ready", 480, 402, "app=ask&state=ready"),
    ],
}

for name, frames in PICTURES.items():
    width = max(f[1] for f in frames) + 40
    height = sum(f[2] + 58 for f in frames) + 10
    body = "".join(
        f'<h2>{title}</h2><iframe src="{(HERE / "example-apps.html").as_uri()}?bare=1&w={w}&{query}" width="{w}" height="{h}"></iframe>'
        for title, w, h, query in frames
    )
    style = "body{margin:0 20px;background:#fff;font:14px 'Adwaita Sans',Inter,sans-serif}h2{font-size:17px;margin:18px 0 10px;line-height:22px}iframe{border:0;display:block}"
    with tempfile.TemporaryDirectory(prefix="mockup-") as tmp:
        page = pathlib.Path(tmp) / "page.html"
        page.write_text(f"<!doctype html><meta charset=utf-8><style>{style}</style>{body}")
        out = HERE / f"{name}.png"
        subprocess.run(
            ["chromium", "--headless", "--disable-gpu", f"--user-data-dir={tmp}/profile", "--force-device-scale-factor=2",
             f"--window-size={width},{height}", f"--screenshot={out}", page.as_uri()],
            check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, timeout=40)
        print(out)
