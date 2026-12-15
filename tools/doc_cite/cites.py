# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The code citations of one Markdown page.

Three forms are read, outside fenced code blocks:

  symbol link  [`src/x.rs:42`](../../src/x.rs#L42 "name"), or #L42-L50:
               the line range must hold the name in the link title; a link
               whose text is one identifier in backticks, with no title,
               names that identifier;
  line cite    `src/x.rs:42` or `src/x.rs:42-50`, repository-rooted, with
               no symbol (the older form, still checked for range);
  file ref     [text](../../src/x.rs) or `src/x.rs`: the file must exist.

A path in backticks counts only when its first part is a top-level
directory of the repository, so a placeholder such as `name.rs` is not a
citation.
"""
import os
import re
import subprocess

FENCE = re.compile(r"^\s*(`{3,}|~{3,})(.*)$")
LINK = re.compile(r"\[((?:[^\[\]]|\[[^\]]*\])*)\]\(([^)\s]+)(?:\s+\"([^\"]*)\")?\)")
TICK = re.compile(r"`([A-Za-z0-9_][A-Za-z0-9_./+-]*\.[A-Za-z0-9]+)(?::(\d+)(?:-(\d+))?)?`")
LINES = re.compile(r"^L(\d+)(?:-L?(\d+))?$")
SYMBOL = re.compile(r"^`([^`]+)`$")
CODE_EXT = {".rs", ".py", ".sh", ".toml", ".lean", ".c", ".h", ".S", ".s", ".mk", ".nix", ".json", ".ld", ".go", ".js", ".yml", ".yaml", ".txt", ".tsv", ".csv"}


class Cite:
    """One citation: where it is, what it names, and the form it takes."""

    def __init__(self, page, line, col, form, path, first=None, last=None, symbol=None, raw=""):
        self.page, self.line, self.col, self.form = page, line, col, form
        self.path, self.first, self.last, self.symbol, self.raw = path, first, last, symbol, raw

    def where(self):
        return f"{self.page}:{self.line}"


def top_dirs(root):
    """The top-level directories that hold a tracked file. Build output such
    as target/ is not tracked, so a path into it is never a citation."""
    out = subprocess.run(["git", "ls-files", "-z"], cwd=root, capture_output=True, text=True).stdout
    return {f.split("/")[0] for f in out.split("\0") if "/" in f and not f.startswith(".")}


def repo_path(root, page, target):
    """A link target on `page` as a repository-relative path, or None when
    it leaves the repository or is not a path."""
    if re.match(r"^[a-z]+:", target) or target.startswith("#"):
        return None
    full = os.path.normpath(os.path.join(root, os.path.dirname(page), target))
    rel = os.path.relpath(full, root)
    return None if rel.startswith("..") else rel


def prose_lines(text):
    """Yield numbered lines outside fenced code blocks."""
    opened = ""
    for n, line in enumerate(text.split("\n"), 1):
        match = FENCE.match(line)
        if opened:
            if match:
                marker, tail = match.groups()
                if marker[0] == opened[0] and len(marker) >= len(opened) and not tail.strip():
                    opened = ""
            continue
        if match:
            marker, tail = match.groups()
            if marker[0] == "~" or "`" not in tail:
                opened = marker
                continue
        yield n, line


def page_cites(root, page, text, tops):
    """Every citation on a page, in order."""
    out = []
    for n, line in prose_lines(text):
        spans = []
        for m in LINK.finditer(line):
            spans.append(m.span())
            target = m.group(2)
            path, _, anchor = target.partition("#")
            rel = repo_path(root, page, path) if path else None
            if rel is None or os.path.splitext(rel)[1] not in CODE_EXT:
                continue
            lm = LINES.match(anchor)
            sym = SYMBOL.match(m.group(1).strip())
            symbol = m.group(3) or (sym.group(1) if sym and not set("/:. ") & set(sym.group(1)) else None)
            if lm:
                first = int(lm.group(1))
                last = int(lm.group(2) or first)
                out.append(Cite(page, n, m.start(), "symbol" if symbol else "range", rel, first, last, symbol, m.group(0)))
            else:
                out.append(Cite(page, n, m.start(), "file", rel, raw=m.group(0)))
        for m in TICK.finditer(line):
            if any(a <= m.start() < b for a, b in spans):
                continue
            path = m.group(1)
            if path.split("/")[0] not in tops or "/" not in path:
                continue
            # A crate README names its own files from its own directory:
            # `src/lib.rs` in userland/x/README.md is userland/x/src/lib.rs.
            if not os.path.exists(os.path.join(root, path)):
                near = os.path.normpath(os.path.join(os.path.dirname(page), path))
                if os.path.exists(os.path.join(root, near)):
                    path = near
            if m.group(2):
                first = int(m.group(2))
                last = int(m.group(3) or first)
                out.append(Cite(page, n, m.start(), "line", path, first, last, raw=m.group(0)))
            else:
                out.append(Cite(page, n, m.start(), "file", path, raw=m.group(0)))
    return out
