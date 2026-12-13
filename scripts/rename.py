"""Rename FilmCraft to Open Definitive Video Editor everywhere except credits and vendored code.

Run from the repository root:  python -I scripts/rename.py
"""

import pathlib
import subprocess

SKIP_PREFIXES = ("vendor/", "licenses/", "contributors/", "scripts/rename.py")
SKIP_FILES = {
    "LICENSE-APACHE", "LICENSE-MIT", "NOTICE", "ATTRIBUTION.md", "CHANGELOG.md", "AGENTS.md",
    "README.md", "ROADMAP.md", "CLAUDE.md", "docs/origin.md", "docs/filmcraft-readme.md",
    "docs/filmcraft-roadmap.md", "docs/contributors.md",
}
# Text that names something outside this repository and must stay as it is.
KEEP = ("suite::FILMCRAFT", "storytold/filmcraft")
REPLACEMENTS = (
    ("ai.storyteller.filmcraft", "io.github.openeditor"),
    ("a FilmCraft", "an Open Definitive Video Editor"),
    ("A FilmCraft", "An Open Definitive Video Editor"),
    ("FilmCraft", "Open Definitive Video Editor"),
    ("Filmcraft", "OpenEditor"),
    ("FILMCRAFT", "OPENEDITOR"),
    ("filmcraft", "openeditor"),
)


def renamed(text):
    for at, kept in enumerate(KEEP):
        text = text.replace(kept, f"\x00{at}\x00")
    for old, new in REPLACEMENTS:
        text = text.replace(old, new)
    for at, kept in enumerate(KEEP):
        text = text.replace(f"\x00{at}\x00", kept)
    return text


def main():
    tracked = subprocess.run(["git", "ls-files", "-z"], capture_output=True, check=True)
    files = [f for f in tracked.stdout.decode("utf-8").split("\0") if f]
    changed = moved = 0
    for name in files:
        if name.startswith(SKIP_PREFIXES) or name in SKIP_FILES:
            continue
        path = pathlib.Path(name)
        if not path.is_file():
            continue
        data = path.read_bytes()
        try:
            text = data.decode("utf-8")
        except UnicodeDecodeError:
            text = None
        if text is not None and "\x00" not in text:
            new = renamed(text)
            if new != text:
                path.write_bytes(new.encode("utf-8"))
                changed += 1
        target = pathlib.Path(renamed(name))
        if target != path:
            target.parent.mkdir(parents=True, exist_ok=True)
            path.rename(target)
            moved += 1
    print(f"{changed} files rewritten, {moved} files moved")


if __name__ == "__main__":
    main()
