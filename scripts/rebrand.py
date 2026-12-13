"""Show the product as Open Editor. Re-run after merging upstream.

Only string literals and translation catalogs change. Crate names, ids, file
extensions and comments keep `filmcraft`, so upstream merges stay easy.

Run from the repository root:  python -I scripts/rebrand.py
"""

import pathlib
import re

OLD = "FilmCraft"
NEW = "Open Editor"
STRING = re.compile(r'"(?:[^"\\]|\\.)*"')


def renamed(text):
    return re.sub(r"\b([Aa]) " + OLD, r"\1n " + NEW, text).replace(OLD, NEW)


def rust(text):
    lines = text.split("\n")
    for at, line in enumerate(lines):
        if OLD in line and not line.lstrip().startswith("//"):
            lines[at] = STRING.sub(lambda m: renamed(m.group(0)), line)
    return "\n".join(lines)


def main():
    changed = 0
    for root in ("apps", "crates"):
        for path in pathlib.Path(root).rglob("*"):
            if path.suffix not in (".rs", ".tsv"):
                continue
            text = path.read_bytes().decode("utf-8")
            if OLD not in text:
                continue
            new = rust(text) if path.suffix == ".rs" else renamed(text)
            if new != text:
                path.write_bytes(new.encode("utf-8"))
                changed += 1
    print(f"{changed} files renamed")


if __name__ == "__main__":
    main()
