"""Build a self-contained HTML file, plus the exact set of public Pages files."""
import base64
from pathlib import Path
from shutil import copyfile

ROOT = Path(__file__).resolve().parents[1]
WEB = ROOT / "web"
SITE = ROOT / "_site"
ASSETS = (
    "index.html", "style.css", "icon.svg", "app.js", "shell.js", "p1.js",
    "p1_bg.wasm", "sans.woff2", "round.woff2", "DM-Sans-LICENSE.txt",
    "Fredoka-LICENSE.txt",
)


def read(name):
    return (WEB / name).read_text(encoding="utf-8")


def b64(name):
    return base64.b64encode((WEB / name).read_bytes()).decode("ascii")


def bundle():
    css = read("style.css")
    for font in ("sans.woff2", "round.woff2"):
        css = css.replace(f"url({font})", f"url(data:font/woff2;base64,{b64(font)})")
    wasm = 'Uint8Array.from(atob("' + b64("p1_bg.wasm") + '"),c=>c.charCodeAt(0))'
    app = read("app.js")
    app = app[app.index("const $ ="):]
    app = app.replace("await init();", "await __wbg_init({module_or_path:" + wasm + "});")
    script = "\n".join((read("p1.js"), read("shell.js"), app))
    html = read("index.html")
    html = html.replace('href="icon.svg"', 'href="data:image/svg+xml;base64,' + b64("icon.svg") + '"')
    html = html.replace('<link rel="stylesheet" href="style.css">', f"<style>{css}</style>")
    html = html.replace('<script type="module" src="app.js"></script>', f'<script type="module">{script}</script>')
    html = html.replace('<a href="Tamagotchi.html" download>Download offline app</a>', '')
    for license_file in (ROOT / "LICENSE", WEB / "DM-Sans-LICENSE.txt", WEB / "Fredoka-LICENSE.txt"):
        html += "<!--\n" + license_file.read_text(encoding="utf-8").replace("--", "- -") + "\n-->\n"
    return html


if __name__ == "__main__":
    offline = ROOT / "Tamagotchi.html"
    offline.write_text(bundle(), encoding="utf-8")
    SITE.mkdir(exist_ok=True)
    # Refuse unexpected files rather than deploying a whole working directory.
    allowed = {*ASSETS, offline.name, "LICENSE.txt"}
    for item in SITE.iterdir():
        if item.name not in allowed or item.is_symlink() or not item.is_file():
            raise SystemExit(f"Unexpected file in _site: {item.name}")
    for name in ASSETS:
        copyfile(WEB / name, SITE / name)
    copyfile(offline, SITE / offline.name)
    copyfile(ROOT / "LICENSE", SITE / "LICENSE.txt")
    print(f"Built {offline.name} and {len(allowed)} public files in _site/")
