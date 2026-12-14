#!/usr/bin/env python3
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Every Markdown page of the tree, with what a documentation rewrite must fix.

  tools/doc_inventory/doc_inventory.py [--out FILE] [--summary] [PREFIX ...]

One tab-separated row per tracked .md page (under PREFIX when given): last
change, lines, citations tools/doc_cite fails, 0.9.4 numbers that disagree
with docs/release/0.9.4/os-apps.md, mermaid blocks without the init line and
doc_style hits; then the docs/ directories without README.md. Kept out of git.
"""

import argparse
import re
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
sys.path.insert(0, str(HERE.parent / "doc_style"))
sys.path.insert(0, str(HERE.parent / "doc_cite"))
import check as cite_check  # noqa: E402
import cites  # noqa: E402
import doc_style  # noqa: E402

LIMIT = 125
OS_APPS = "docs/release/0.9.4/os-apps.md"
KEYS = ("over", "dead", "numbers", "bare", "style")
# name: (regex in os-apps.md, regex on a page); both capture the same numbers in order.
FACTS = {
    "rust-std": (r"A1: (\d+) of (\d+) booted", r"(?i)\bstd\b[^|\n]{0,60}?\b(\d+) of (\d+) booted"),
    "libc-test": (r"SUMMARY total (\d+) pass (\d+)", r"(?i)libc-test[^|\n]{0,60}?\btotal (\d+) pass (\d+)"),
    "libc-test-of": (r"SUMMARY total (\d+) pass (\d+)", r"(?i)libc-test[^|\n]{0,60}?\b(\d+) of (\d+)"),
    "cxx-runner": (r"links (\d+) tests", r"(?i)c\+\+[^|\n]{0,80}?\b(\d{3,5}) tests"),
    "go-batches": (r"batches (\d+)-(\d+) of (\d+)", r"(?i)\bgo\b[^|\n]{0,60}?batch(?:es)? (\d+)(?:-| to )(\d+) of (\d+)"),
}


def facts(text):
    """The numbers os-apps.md holds now, by fact name; libc-test-of reads as pass of total."""
    out = {}
    for name, (src, _) in FACTS.items():
        m = re.search(src, text)
        if m:
            g = m.groups()
            out[name] = (g[1], g[0]) if name == "libc-test-of" else g
    return out


def disagree(text, known):
    return [f"{name} {'/'.join(m.groups())}!={'/'.join(known[name])}"
            for name, (_, page) in FACTS.items() if name in known
            for m in re.finditer(page, text) if m.groups() != tuple(known[name])]


def dead(page, text, tops):
    """The citations of a page that tools/doc_cite fails, as path or path:line."""
    out = []
    for c in cites.page_cites(str(ROOT), page, text, tops):
        if cite_check.problem(str(ROOT), c):
            out.append(c.path + (f":{c.first}" if c.first else ""))
    return out


def mermaid_bare(text):
    """Mermaid blocks on a page, and how many lack the init line on their first line."""
    blocks = re.findall(r"```mermaid\n(.*?)```", text, re.S)
    return len(blocks), sum(1 for b in blocks if "%%{init:" not in b.split("\n", 1)[0])


def last_changes():
    out = subprocess.run(["git", "log", "--format=@%cs", "--name-only", "--", "*.md"],
                         cwd=ROOT, capture_output=True, text=True, check=True).stdout
    seen, date = {}, ""
    for line in out.splitlines():
        if line.startswith("@"):
            date = line[1:]
        elif line and line not in seen:
            seen[line] = date
    return seen


def readmeless(pages):
    dirs = {str(Path(p).parent) for p in pages if p.startswith("docs/")}
    return sorted(d for d in dirs if not (ROOT / d / "README.md").is_file())


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("prefix", nargs="*")
    ap.add_argument("--out", help="write the report here (default: stdout)")
    ap.add_argument("--summary", action="store_true", help="counts only")
    a = ap.parse_args(argv)
    known = facts((ROOT / OS_APPS).read_text())
    rules, small, allow = doc_style.load()
    pages = [p for p in doc_style.tracked()
             if (ROOT / p).is_file() and (not a.prefix or p.startswith(tuple(a.prefix)))]
    dates, tops = last_changes(), cites.top_dirs(str(ROOT))
    rows, n = ["page\tlast\tlines\tover\tdead\tnumbers\tmermaid\tbare\tstyle"], dict.fromkeys(KEYS, 0)
    for p in pages:
        text = (ROOT / p).read_text(errors="replace")
        lines, (blocks, bare) = text.count("\n"), mermaid_bare(text)
        d, num = dead(p, text, tops), disagree(text, known) if p != OS_APPS else []
        hits = len(doc_style.check(text, rules, small, allow))
        for k, v in zip(KEYS, (lines > LIMIT, d, num, bare, hits)):
            n[k] += bool(v)
        rows.append("\t".join(map(str, (p, dates.get(p, ""), lines, int(lines > LIMIT), " ".join(d),
                                        " ".join(num), blocks, bare, hits))))
    missing = readmeless(pages)
    rows += [f"no-readme\t{d}" for d in missing]
    if a.out:
        Path(a.out).write_text("\n".join(rows) + "\n")
    elif not a.summary:
        print("\n".join(rows))
    print(f"doc_inventory: {len(pages)} pages, {n['over']} over {LIMIT} lines, {n['dead']} with dead cites, "
          f"{n['numbers']} with numbers off {OS_APPS}, {n['bare']} with bare mermaid, "
          f"{n['style']} with style hits, {len(missing)} docs dirs without README")
    return 0


if __name__ == "__main__":
    sys.exit(main())
