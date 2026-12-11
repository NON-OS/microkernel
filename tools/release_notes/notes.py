#!/usr/bin/env python3
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Release notes from the commits between two revisions, by area.

    python3 tools/release_notes/notes.py BASE [HEAD]          Markdown on stdout
    python3 tools/release_notes/notes.py BASE [HEAD] --check  fail on "other"
    python3 tools/release_notes/notes.py --selftest

Each commit subject is "area: what the change does". The area before the
first colon is looked up in taxonomy.toml; a merge commit is left out. A
subject with no area, or an area no pattern takes, lands in "other", and
--check prints those and exits 1.
"""

import fnmatch
import os
import subprocess
import sys
import tomllib

HERE = os.path.dirname(os.path.abspath(__file__))
OTHER = ("other", "Other: not classified")


def load(path=os.path.join(HERE, "taxonomy.toml")):
    with open(path, "rb") as f:
        areas = tomllib.load(f)["area"]
    names = [a["name"] for a in areas]
    if len(set(names)) != len(names) or OTHER[0] in names:
        raise SystemExit("taxonomy.toml: area names must be unique and not other")
    return [(a["name"], a["title"], a["patterns"]) for a in areas]


def area_of(subject):
    """The area of a subject: the first of a comma list, and "X proofs" as
    "X_proofs". A head of more than three words is a sentence, not an area."""
    head, sep, rest = subject.partition(": ")
    head = head.split(",")[0].strip()
    if not sep or not head or not rest or len(head.split()) > 3:
        return None
    if head.endswith(" proofs"):
        head = head[: -len(" proofs")] + "_proofs"
    return head.replace(" ", "_")


def classify(subject, areas):
    """The area name of one subject, or "other"."""
    head = area_of(subject)
    if head is None:
        return OTHER[0]
    words = head.split("_") if " " not in subject.partition(": ")[0] else head.split("_")
    tries = [head, head.split("/")[0]]
    if len(words) > 1 and " " in subject.partition(": ")[0]:
        tries += [words[-1], words[0]]
    for name, _title, patterns in areas:
        if any(fnmatch.fnmatchcase(t, p) for t in tries for p in patterns):
            return name
    return OTHER[0]


def overrides(path=os.path.join(HERE, "overrides.toml"), areas=None):
    with open(path, "rb") as f:
        table = tomllib.load(f).get("override", {})
    names = {n for n, _t, _p in (areas or load())}
    bad = {h: a for h, a in table.items() if a not in names or len(h) != 10}
    if bad:
        raise SystemExit(f"overrides.toml: not a ten-digit commit or not an area: {bad}")
    return table


def commits(base, head):
    out = subprocess.run(
        ["git", "log", "--no-merges", "--abbrev=10", "--format=%h%x09%s", f"{base}..{head}"],
        capture_output=True, text=True, check=True).stdout
    return [line.split("\t", 1) for line in out.splitlines() if "\t" in line]


def render(rows, areas, base, head):
    groups = {name: [] for name, _t, _p in areas}
    groups[OTHER[0]] = []
    fixed = overrides(areas=areas)
    for h, s in rows:
        groups[fixed.get(h[:10]) or classify(s, areas)].append((h, s))
    lines = [f"# Changes from {base} to {head}", "",
             f"{len(rows)} commits, by area.", ""]
    for name, title in [(n, t) for n, t, _p in areas] + [OTHER]:
        if not groups[name]:
            continue
        lines += [f"## {title}", "", f"{len(groups[name])} commits.", ""]
        lines += [f"- `{h}` {s}" for h, s in groups[name]]
        lines.append("")
    return "\n".join(lines), groups[OTHER[0]]


def selftest():
    areas = load()
    cases = {
        "formal: the v5 leaf carries its slot": "proofs",
        "tcp_proofs: a reset closes the socket": "proofs",
        "net.nym: deliver each reply to its session": "privacy",
        "net.sockets: a short handle is refused": "platform",
        "capsule_driver_nvme: one queue per core": "platform",
        "tide_engine: AVX2 row kernels": "engine",
        "city: the dock follows the pointer": "desktop",
        "syscall: MkCapCheck answers about the own group": "kernel",
        "aarch64/apple: the DART maps a page": "apple",
        "docs/overview: the kernel page": "release",
        "build(deps): bump a crate": "release",
        "Add the verify page": "other",
        "browser proofs: built at opt-level 1": "proofs",
        "audio, editor: the long files split": "platform",
        "text editor: the code pane": "desktop",
        "process userspace: thread types": "kernel",
        "nobody-knows: a new area": "other",
    }
    bad = [(s, classify(s, areas), want) for s, want in cases.items() if classify(s, areas) != want]
    for s, got, want in bad:
        print(f"selftest: `{s}` -> {got}, not {want}")
    print(f"selftest: {len(cases) - len(bad)} of {len(cases)} pass")
    return 1 if bad else 0


def main(argv):
    if argv[1:] == ["--selftest"]:
        return selftest()
    args = [a for a in argv[1:] if not a.startswith("--")]
    if not args:
        print(__doc__.strip())
        return 2
    base, head = args[0], (args[1] if len(args) > 1 else "HEAD")
    areas = load()
    text, other = render(commits(base, head), areas, base, head)
    if "--check" in argv:
        for h, s in other:
            print(f"release_notes: other: {h} {s}")
        print(f"release_notes: {len(other)} commits in other")
        return 1 if other else 0
    print(text)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
