"""Draw the Open Editor icon over every app icon file, keeping each file's size.

Needs Pillow. Run from the repository root:  python scripts/icon.py
"""

import math
import pathlib

from PIL import Image, ImageDraw

FOLDERS = ("assets/app-icon", "apps/openeditor-web/web")
UNIT = 512
BACK = "#17181c"
# One colour for each initial of Open Definitive Video Editor.
BLUE, RED, YELLOW, GREEN = "#4285f4", "#ea4335", "#fbbc05", "#34a853"
NIGHTLY_BACK = "#3a2350"
THICK = 46
CELL_W, CELL_H = 164, 176
LEFT, TOP, GAP_X, GAP_Y = 72, 62, 40, 36


def arc(cx, cy, rx, ry, start, end, steps=48):
    angles = (math.radians(start + (end - start) * i / steps) for i in range(steps + 1))
    return [(round(cx + rx * math.cos(a), 1), round(cy + ry * math.sin(a), 1)) for a in angles]


def shapes(back):
    """The four letters as filled polygons, in drawing order: (points, colour)."""
    w, h, t = CELL_W, CELL_H, THICK
    x0, x1 = LEFT, LEFT + w + GAP_X
    y0, y1 = TOP, TOP + h + GAP_Y
    ring = lambda inset: arc(x0 + w / 2, y0 + h / 2, w / 2 - inset, h / 2 - inset, 0, 360)
    bowl = lambda inset: ([(x1 + inset, y0 + inset)]
                          + arc(x1 + w - h / 2, y0 + h / 2, h / 2 - inset, h / 2 - inset, -90, 90)
                          + [(x1 + inset, y0 + h - inset)])
    vee = [(x0, y1), (x0 + 52, y1), (x0 + w / 2, y1 + 110), (x0 + w - 52, y1), (x0 + w, y1),
           (x0 + w / 2 + 30, y1 + h), (x0 + w / 2 - 30, y1 + h)]
    mid = y1 + (h - t) / 2
    e = [(x1, y1), (x1 + w, y1), (x1 + w, y1 + t), (x1 + t, y1 + t), (x1 + t, mid), (x1 + w - 24, mid),
         (x1 + w - 24, mid + t), (x1 + t, mid + t), (x1 + t, y1 + h - t), (x1 + w, y1 + h - t),
         (x1 + w, y1 + h), (x1, y1 + h)]
    return [(ring(0), BLUE), (ring(t), back), (bowl(0), RED), (bowl(t), back), (vee, YELLOW), (e, GREEN)]


def draw(size, nightly):
    scale = 4
    side = size * scale
    k = side / UNIT
    back = NIGHTLY_BACK if nightly else BACK
    image = Image.new("RGBA", (side, side), (0, 0, 0, 0))
    pen = ImageDraw.Draw(image)
    pen.rounded_rectangle((0, 0, side - 1, side - 1), radius=112 * k, fill=back)
    for points, colour in shapes(back):
        pen.polygon([(x * k, y * k) for x, y in points], fill=colour)
    return image.resize((size, size), Image.LANCZOS)


def svg(nightly):
    back = NIGHTLY_BACK if nightly else BACK
    letters = "".join(
        f'<polygon points="{" ".join(f"{x:g},{y:g}" for x, y in points)}" fill="{colour}"/>'
        for points, colour in shapes(back))
    return (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {UNIT} {UNIT}">'
            f'<rect width="{UNIT}" height="{UNIT}" rx="112" fill="{back}"/>{letters}</svg>\n')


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
