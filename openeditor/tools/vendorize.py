"""Point every storytold git dependency at its copy under vendor/.

Run from the repository root after merging upstream, while Cargo.toml and Cargo.lock
still name the git repositories:  python -I openeditor/tools/vendorize.py
"""

import collections
import pathlib
import re
import tomllib

# (repository name suffix, revision prefix) -> vendor folder
FOLDERS = {
    ("craft-libs", ""): "craft-libs",
    ("egui.git", ""): "egui",
    ("winit.git", ""): "winit",
    ("cpal", ""): "cpal",
    ("craft-ai-integrations", ""): "craft-ai-integrations",
    ("winprint.rs", "64e7"): "winprint",
    ("winprint.rs", "ec99"): "winprint-gdi",
}

HEADER = "\n# Vendored copies for the manifests inside vendor/ that still name the git repositories.\n"


def packages(folder):
    found = {}
    manifests = pathlib.Path("vendor", folder).rglob("Cargo.toml")
    for manifest in sorted(manifests, key=lambda m: len(m.parts)):
        name = tomllib.loads(manifest.read_text(encoding="utf-8")).get("package", {}).get("name")
        if name:
            found.setdefault(name, manifest.parent.as_posix())
    return found


def folder_for(url, rev):
    for (suffix, prefix), folder in FOLDERS.items():
        if url.endswith(suffix) and rev.startswith(prefix):
            return folder
    raise SystemExit(f"no vendor folder for {url} at {rev}")


def main():
    lock = tomllib.loads(pathlib.Path("Cargo.lock").read_text(encoding="utf-8"))
    paths = collections.defaultdict(dict)
    cache = {}
    for package in lock["package"]:
        source = package.get("source", "")
        if not source.startswith("git+"):
            continue
        url, rev = source[4:].split("?rev=")
        folder = folder_for(url, rev.split("#")[0])
        cache.setdefault(folder, packages(folder))
        paths[url][package["name"]] = cache[folder][package["name"]]
    if not paths:
        raise SystemExit("Cargo.lock names no git dependencies; nothing to do")

    manifest = pathlib.Path("Cargo.toml")
    text = manifest.read_text(encoding="utf-8").split(HEADER)[0].rstrip() + "\n"

    def local(match):
        line = match.group(0)
        url = re.search(r'git = "([^"]+)"', line).group(1)
        rev = re.search(r'rev = "([^"]+)"', line).group(1)
        renamed = re.search(r'package = "([^"]+)"', line)
        name = renamed.group(1) if renamed else match.group(1)
        folder = folder_for(url, rev)
        cache.setdefault(folder, packages(folder))
        if name not in cache[folder]:
            raise SystemExit(f"{name} is not in vendor/{folder}")
        line = re.sub(r'git = "[^"]+"', f'path = "{cache[folder][name]}"', line)
        return re.sub(r', rev = "[^"]+"', "", line)

    text = re.sub(r'(?m)^([\w-]+) = \{[^\n]*git = "[^\n]*$', local, text)
    if 'exclude = ["vendor"]' not in text:
        text = re.sub(r"(?m)^(members = .*\n)", r'\1exclude = ["vendor"]\n', text, count=1)

    crates_io = tomllib.loads(text).get("patch", {}).get("crates-io", {})
    text += HEADER
    for url, entries in sorted(paths.items()):
        lines = [f'{n} = {{ path = "{p}" }}\n' for n, p in sorted(entries.items()) if n not in crates_io]
        if lines:
            text += f'[patch."{url}"]\n' + "".join(lines) + "\n"
    manifest.write_text(text.rstrip() + "\n", encoding="utf-8", newline="\n")


if __name__ == "__main__":
    main()
