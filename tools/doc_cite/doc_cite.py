#!/usr/bin/env python3
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Check that each code citation under docs/ still points at its code.

  doc_cite.py [PAGE...]          check these pages (default: every page)
  doc_cite.py --changed BASE     check the citations a unit writes in pages
                                 under docs/ since BASE: each holds, and a
                                 line cite carries a symbol; a citation the
                                 page already held at BASE is a note
  doc_cite.py --report           counts per directory, never fails
  doc_cite.py --fix [PAGE...]    repair from history what can be repaired
  doc_cite.py --selftest

Exit 1 when a checked citation does not hold.
"""
import os
import subprocess
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from cites import page_cites, top_dirs  # noqa: E402
from check import problem  # noqa: E402

ROOT = subprocess.run(["git", "rev-parse", "--show-toplevel"], capture_output=True, text=True).stdout.strip() or "."


def all_pages():
    out = []
    for d, _, files in os.walk(os.path.join(ROOT, "docs")):
        out += [os.path.relpath(os.path.join(d, f), ROOT) for f in files if f.endswith(".md")]
    return sorted(out)


def read(page):
    with open(os.path.join(ROOT, page), errors="replace") as f:
        return f.read()


def added_lines(base, page):
    diff = subprocess.run(["git", "diff", "-U0", base, "--", page], cwd=ROOT, capture_output=True, text=True).stdout
    out, n = set(), 0
    for l in diff.splitlines():
        if l.startswith("@@"):
            n = int(l.split("+")[1].split(",")[0].split()[0]) - 1
        elif l.startswith("+") and not l.startswith("+++"):
            n += 1
            out.add(n)
    return out


_was = {}


def was(base, pages):
    """The text the changed pages held at BASE, together, so a citation a
    unit only moves from one page to another counts as old."""
    if base not in _was:
        texts = [subprocess.run(["git", "show", f"{base}:{p}"], cwd=ROOT, capture_output=True, text=True).stdout for p in pages]
        _was[base] = "\n".join(texts)
    return _was[base]


def check(pages, base=None):
    tops = top_dirs(ROOT)
    bad = 0
    for page in pages:
        if not os.path.exists(os.path.join(ROOT, page)):
            continue
        new = added_lines(base, page) if base else None
        before = was(base, pages) if base else ""
        for c in page_cites(ROOT, page, read(page), tops):
            if new is not None and c.line in new and c.raw in before:
                new_line = False
            else:
                new_line = new is not None and c.line in new
            why = problem(ROOT, c)
            if why is None and c.form == "line" and new_line:
                why = 'a new line cite needs a symbol: [`path:n`](path#Ln "name")'
            if not why:
                continue
            if new is not None and not new_line:
                print(f"{c.where()}: note: {c.raw}: {why}")
                continue
            print(f"{c.where()}: {c.raw}: {why}")
            bad += 1
    return bad


def report():
    tops = top_dirs(ROOT)
    rows = {}
    for page in all_pages():
        area = os.path.dirname(page).split("/")[1] if "/" in page[5:] else "."
        r = rows.setdefault(area, [0, 0, 0, 0, 0])
        for c in page_cites(ROOT, page, read(page), tops):
            r[{"symbol": 0, "range": 1, "line": 1, "file": 2}[c.form]] += 1
            r[3] += problem(ROOT, c) is not None
        r[4] += 1
    print(f"{'area':<18}{'pages':>6}{'symbol':>8}{'line':>7}{'file':>7}{'broken':>8}")
    for a, r in sorted(rows.items()):
        print(f"{a:<18}{r[4]:>6}{r[0]:>8}{r[1]:>7}{r[2]:>7}{r[3]:>8}")
    t = [sum(r[i] for r in rows.values()) for i in range(5)]
    print(f"{'total':<18}{t[4]:>6}{t[0]:>8}{t[1]:>7}{t[2]:>7}{t[3]:>8}")


def fix(pages):
    from fix import repair

    tops = top_dirs(ROOT)
    done = left = 0
    for page in pages:
        text = read(page)
        lines = text.split("\n")
        for c in reversed(page_cites(ROOT, page, text, tops)):
            if c.form == "symbol" and problem(ROOT, c) is None:
                continue
            if c.form == "file" and problem(ROOT, c) is None:
                continue
            new = repair(ROOT, c, lines)
            if new is None:
                if problem(ROOT, c):
                    print(f"{c.where()}: {c.raw}: left for a person ({problem(ROOT, c)})")
                    left += 1
                continue
            l = lines[c.line - 1]
            lines[c.line - 1] = l[: c.col] + new + l[c.col + len(c.raw) :]
            done += 1
        with open(os.path.join(ROOT, page), "w") as f:
            f.write("\n".join(lines))
    print(f"doc_cite: {done} citations rewritten, {left} left for a person")


def changed_pages(root, base):
    """The pages of docs/ added or changed since `base`, a moved one by its new path."""
    return subprocess.run(["git", "diff", "--no-renames", "--name-only", "--diff-filter=AM", base,
                           "--", "docs/*.md", "docs/**/*.md"],
                          cwd=root, capture_output=True, text=True).stdout.split()


def main(argv):
    if argv[:1] == ["--selftest"]:
        from selftest import run

        return run()
    if argv[:1] == ["--report"]:
        report()
        return 0
    if argv[:1] == ["--fix"]:
        fix(argv[1:] or all_pages())
        return 0
    if argv[:1] == ["--changed"]:
        base = argv[1]
        bad = check(changed_pages(ROOT, base), base)
    else:
        bad = check(argv or all_pages())
    print(f"doc_cite: {'FAIL, ' + str(bad) + ' citations do not hold' if bad else 'every checked citation holds'}")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
