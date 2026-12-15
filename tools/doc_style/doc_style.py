#!/usr/bin/env python3
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The writing patterns a page of NONOS keeps out, reported per page.

  tools/doc_style/doc_style.py [PATH ...] [--summary] [--fail-on PREFIX ...]

With no PATH it reads every tracked .md file. Each hit prints as
`path:line: rule: text`. The phrase lists live in words.json beside this
file; the rules without a list are below. Code blocks and code spans are
not read. It exits 0 unless a hit falls under a --fail-on prefix.
"""

import argparse
import json
import re
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
LISTS = ("puffery", "stock", "hedge", "contrast", "summary", "vague", "preface", "trace")
EM_DASH = "\u2014"
CURLY = "\u2018\u2019\u201c\u201d"
APOS_S = re.compile(r"\b[A-Za-z][\w.-]*['\u2019]s\b")
VOICE = re.compile(r"(?<!\d )(?<!\d)\b([Ww][e]|[Oo][u]r|[Uu][s])\b")  # first person plural, not a microsecond count
EMOJI = re.compile("[\U0001F300-\U0001FAFF\u2600-\u27BF]")
HEADING = re.compile(r"^#{1,6}\s+(.*)$")
FENCE = re.compile(r"^\s*(```|~~~)")
SPAN = re.compile(r"`[^`]*`")
# Vendored upstream text, and the two pages that quote the rules they state.
SKIP = ("third_party/", "userland/upstream-src/", "userland/vendor/", "docs/contributing/writing-documentation.md",
        "tools/doc_style/README.md")
LINK = re.compile(r"\]\([^)]*\)|<https?://[^>]*>|https?://\S+")


def load(path=HERE / "words.json"):
    data = json.loads(Path(path).read_text())
    rules = {name: re.compile(r"(?<![\w-])(" + "|".join(data[name]) + r")(?![\w-])", re.I)
             for name in LISTS}
    return rules, set(data["heading_small_words"]), [a.lower() for a in data["allow"]]


def title_case(text, small):
    # A one word severity tag such as "(Note)" and a name with a capital
    # inside it, such as MacBook, are not title case; a hyphenated compound
    # such as Copy-On-Write still is.
    text = re.sub(r"\([A-Z][a-z]+\)", "", text)
    words = [w for w in re.findall(r"[A-Za-z][\w'-]*", text)][1:]
    words = [w for w in words if w.lower() not in small and not w.isupper()
             and ("-" in w or not any(c.isupper() for c in w[1:]))]
    return len(words) >= 2 and all(w[0].isupper() for w in words)


def prose(lines):
    """Yields (line number, text) of the lines outside code blocks, code spans removed."""
    fenced = False
    for n, line in enumerate(lines, 1):
        if FENCE.match(line):
            fenced = not fenced
            continue
        if not fenced:
            yield n, LINK.sub("]", SPAN.sub("``", line))


def check(text, rules, small, allow):
    hits = []
    for n, line in prose(text.splitlines()):
        low = line.lower()
        for name, rx in rules.items():
            for m in rx.finditer(line):
                if not any(m.group(0).lower() in a and a in low for a in allow):
                    hits.append((n, name, m.group(0)))
        if EM_DASH in line:
            hits.append((n, "em-dash", EM_DASH))
        if any(c in line for c in CURLY):
            hits.append((n, "curly-quote", line.strip()[:40]))
        hits += [(n, "apostrophe-s", m.group(0)) for m in APOS_S.finditer(line)]
        hits += [(n, "first-person", m.group(0)) for m in VOICE.finditer(line)]
        hits += [(n, "emoji", m.group(0)) for m in EMOJI.finditer(line)]
        h = HEADING.match(line)
        if h and title_case(h.group(1), small):
            hits.append((n, "title-case", h.group(1).strip()))
    return hits


def tracked():
    out = subprocess.run(["git", "ls-files", "*.md"], cwd=ROOT, capture_output=True, text=True, check=True)
    return [p for p in out.stdout.splitlines() if not p.startswith(SKIP) and (ROOT / p).is_file()]


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("paths", nargs="*")
    ap.add_argument("--summary", action="store_true", help="one line of counts per rule")
    ap.add_argument("--fail-on", nargs="*", default=[], metavar="PREFIX",
                    help="exit 1 when a page under one of these prefixes has a hit")
    a = ap.parse_args(argv)
    rules, small, allow = load()
    counts, failing = {}, []
    pages = tracked() if not a.paths else []
    for path in a.paths:
        full = ROOT / path
        if full.is_dir():
            pages += [p for p in tracked() if (ROOT / p).resolve().is_relative_to(full.resolve())]
        elif full.is_file():
            pages.append(path)
        else:
            print(f"doc_style: no such page: {path}", file=sys.stderr)
            return 2
    for page in pages:
        text = (ROOT / page).read_text(errors="replace")
        for n, rule, what in check(text, rules, small, allow):
            counts[rule] = counts.get(rule, 0) + 1
            if not a.summary:
                print(f"{page}:{n}: {rule}: {what}")
            if any(page.startswith(p) for p in a.fail_on):
                failing.append(page)
    if a.summary:
        print("doc_style: " + (", ".join(f"{k} {v}" for k, v in sorted(counts.items())) or "no hits"))
    if failing:
        print(f"doc_style: FAIL, {len(set(failing))} pages under {' '.join(a.fail_on)}")
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
