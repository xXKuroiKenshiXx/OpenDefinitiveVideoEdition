"""Draw the Open Editor icon over every app icon file, keeping each file's size.

Needs Pillow. Run from the repository root:  python scripts/icon.py
"""

import pathlib

from PIL import Image, ImageDraw

FOLDERS = ("assets/app-icon", "apps/openeditor-web/web")
UNIT = 512
BACK = "#17181c"
ACCENT = "#2f9bff"
NIGHTLY = "#ff9f1c"
PAPER = "#f2f4f8"
# (x0, y0, x1, y1, colour key) clip bars under the play mark, in 512-unit coordinates.
BARS = ((72, 340, 250, 384, "accent"), (264, 340, 440, 384, "paper"),
        (72, 398, 180, 442, "paper"), (194, 398, 440, 442, "accent"))
PLAY = ((188, 80), (188, 296), (372, 188))
HEAD_X = 256


def colours(nightly):
    return {"accent": NIGHTLY if nightly else ACCENT, "paper": PAPER}


def draw(size, nightly):
    scale = 4
    side = size * scale
    k = side / UNIT
    image = Image.new("RGBA", (side, side), (0, 0, 0, 0))
    pen = ImageDraw.Draw(image)
    ink = colours(nightly)
    pen.rounded_rectangle((0, 0, side - 1, side - 1), radius=112 * k, fill=BACK)
    pen.polygon([(x * k, y * k) for x, y in PLAY], fill=ink["accent"])
    for x0, y0, x1, y1, colour in BARS:
        pen.rounded_rectangle((x0 * k, y0 * k, x1 * k, y1 * k), radius=12 * k, fill=ink[colour])
    pen.rectangle(((HEAD_X - 5) * k, 316 * k, (HEAD_X + 5) * k, 466 * k), fill=PAPER)
    return image.resize((size, size), Image.LANCZOS)


def svg(nightly):
    ink = colours(nightly)
    points = " ".join(f"{x},{y}" for x, y in PLAY)
    bars = "".join(
        f'<rect x="{x0}" y="{y0}" width="{x1 - x0}" height="{y1 - y0}" rx="12" fill="{ink[c]}"/>'
        for x0, y0, x1, y1, c in BARS)
    return (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {UNIT} {UNIT}">'
            f'<rect width="{UNIT}" height="{UNIT}" rx="112" fill="{BACK}"/>'
            f'<polygon points="{points}" fill="{ink["accent"]}"/>{bars}'
            f'<rect x="{HEAD_X - 5}" y="316" width="10" height="150" fill="{PAPER}"/></svg>\n')


def main():
    for folder in FOLDERS:
        for path in sorted(pathlib.Path(folder).rglob("*")):
            nightly = "nightly" in path.name
            if path.suffix == ".svg":
                path.write_text(svg(nightly), encoding="utf-8", newline="\n")
            elif path.suffix == ".png":
                with Image.open(path) as old:
                    size = old.width
                draw(size, nightly).save(path)
            elif path.suffix == ".ico":
                draw(256, nightly).save(path, sizes=[(n, n) for n in (16, 24, 32, 48, 64, 128, 256)])
            elif path.suffix == ".icns":
                draw(1024, nightly).save(path)
            else:
                continue
            print(path.as_posix())


if __name__ == "__main__":
    main()
