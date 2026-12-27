#!/usr/bin/env python3
"""Licences of everything inside the game: tools/licenses.py windows|linux|macos LICENSES.txt.

Reads the crates that end up in the binary from cargo and puts their licence texts, and those of the fonts, into one file.
"""
import glob
import json
import os
import subprocess
import sys

TARGETS = {
    "windows": ["x86_64-pc-windows-msvc"],
    "linux": ["x86_64-unknown-linux-gnu"],
    "macos": ["aarch64-apple-darwin", "x86_64-apple-darwin"],
}
NAMES = ("licen", "copying", "notice", "copyright", "unlicense")


def shipped(target):
    """Crates linked into the game, without build scripts and tests."""
    out = subprocess.run([os.environ.get("CARGO", "cargo"), "metadata", "--format-version", "1", "--locked", "--filter-platform", target], check=True, capture_output=True).stdout
    data = json.loads(out)
    packages = {p["id"]: p for p in data["packages"]}
    nodes = {n["id"]: n for n in data["resolve"]["nodes"]}
    todo = [i for i, p in packages.items() if p["name"] == "app" and p["source"] is None]
    seen = set()
    while todo:
        i = todo.pop()
        if i in seen:
            continue
        seen.add(i)
        todo += [d["pkg"] for d in nodes[i]["deps"] if any(k["kind"] is None for k in d["dep_kinds"])]
    return [packages[i] for i in seen if packages[i]["source"]]


def read(path):
    with open(path, encoding="utf-8", errors="replace") as f:
        return "\n".join(line.rstrip() for line in f.read().splitlines()).strip()


def main():
    os.chdir(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
    crates = {(p["name"], p["version"]): p for t in TARGETS[sys.argv[1]] for p in shipped(t)}
    texts, lines = {}, []
    for (name, version), p in sorted(crates.items()):
        lines.append(f"{name} {version}: {p['license'] or 'see the text below'}, {p['repository'] or 'https://crates.io/crates/' + name}")
        folder = os.path.dirname(p["manifest_path"])
        for f in sorted(os.listdir(folder)):
            path = os.path.join(folder, f)
            if f.lower().startswith(NAMES) and os.path.isfile(path):
                texts.setdefault(read(path), []).append(name)
    for path in sorted(glob.glob("crates/**/*OFL*", recursive=True)):
        texts.setdefault(read(path), []).append("font " + os.path.basename(path))
    rule = "=" * 78
    with open(sys.argv[2], "w", encoding="utf-8", newline="\n") as out:
        out.write("Last Light is built with these open source libraries and fonts.\nThank you to everyone who made them.\n\n" + "\n".join(lines) + "\n")
        for text, users in texts.items():
            out.write(f"\n{rule}\n{', '.join(users)}\n{rule}\n\n{text}\n")
    print(f"{len(crates)} libraries, {len(texts)} licence texts")


if __name__ == "__main__":
    main()
