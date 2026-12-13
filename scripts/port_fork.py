"""Bring selected files of a FilmCraft fork into this tree, translated to our names.

Usage, from the repository root:  python scripts/port_fork.py <fork-ref> <path>...

Each file is a three-way merge: ours, FilmCraft's version as the base and the fork's version as
theirs, the last two passed through scripts/rename.py. Conflicts are left marked and listed.
"""

import os
import pathlib
import subprocess
import sys
import tempfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from rename import renamed  # noqa: E402


def git(*args, check=True):
    return subprocess.run(["git", *args], capture_output=True, check=check)


def blob(tree, path):
    out = git("show", f"{tree}:{path}", check=False)
    if out.returncode:
        return None
    return renamed(out.stdout.decode("utf-8").replace("\r\n", "\n"))


def main():
    fork, paths = sys.argv[1], sys.argv[2:]
    base_commit = git("merge-base", "upstream/main", fork).stdout.decode().strip()
    for path in paths:
        theirs = blob(fork, path)
        if theirs is None:
            print(f"missing in fork: {path}")
            continue
        base = blob(base_commit, path)
        target = pathlib.Path(renamed(path))
        if base is None or not target.exists():
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_bytes(theirs.encode("utf-8"))
            print(f"added {target}")
            continue
        ours = target.read_bytes().decode("utf-8").replace("\r\n", "\n")
        with tempfile.TemporaryDirectory() as scratch:
            files = []
            for name, text in (("ours", ours), ("base", base), ("theirs", theirs)):
                file = pathlib.Path(scratch, name)
                file.write_bytes(text.encode("utf-8"))
                files.append(str(file))
            merged = git("merge-file", "-p", "-L", "ours", "-L", "base", "-L", "fork", *files, check=False)
        target.write_bytes(merged.stdout)
        state = "conflicts" if merged.returncode > 0 else "merged"
        print(f"{state} {target}")


if __name__ == "__main__":
    main()
