# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Repair a citation from history. The commit that wrote the citation line
(git blame) shows the cited line as it was; its symbol is found again in
the file today, following renames, and the citation becomes a symbol link
to the new line. A citation whose symbol cannot be found once, or at one
nearest definition, is left for a person."""
import os
import re
import subprocess

DEF = [
    re.compile(r"\b(?:fn|struct|enum|trait|type|const|static|mod|union|macro_rules!)\s+([A-Za-z_]\w*)"),
    re.compile(r"\bimpl(?:<[^>]*>)?\s+(?:[\w:<>, ]+\s+for\s+)?([A-Za-z_]\w*)"),
    re.compile(r"^\s*(?:async\s+)?(?:def|class)\s+([A-Za-z_]\w*)"),
    re.compile(r"^\s*(?:private\s+|protected\s+)?(?:theorem|lemma|def|structure|inductive|abbrev|instance|axiom)\s+([\w.']+)"),
    re.compile(r"^\s*\[+([\w.-]+)\]+\s*$"),
    re.compile(r"^\s*([A-Za-z_][\w-]*)\s*="),
    re.compile(r"^\s*([A-Za-z_]\w*)\s*\(\)\s*\{"),
    re.compile(r"\b([A-Za-z_]\w*)\s*\("),
]
WORD = re.compile(r"[A-Za-z_][A-Za-z0-9_]{3,}")
NOISE = {"self", "Self", "true", "false", "None", "Some", "return", "const", "static", "unsafe", "match", "where", "struct", "impl", "pub", "crate", "super", "else", "loop", "while", "break", "continue", "elif", "import", "from"}


def git(root, *args):
    r = subprocess.run(["git", *args], cwd=root, capture_output=True, text=True)
    return r.stdout if r.returncode == 0 else None


def symbol_of(line):
    """The name a source line defines or calls, else its longest word."""
    for d in DEF:
        m = d.search(line)
        if m and m.group(1) not in NOISE:
            return m.group(1)
    words = [w for w in WORD.findall(line) if w not in NOISE]
    return max(words, key=len) if words else None


def written_in(root, cite):
    out = git(root, "blame", "--porcelain", "-L", f"{cite.line},{cite.line}", "--", cite.page)
    return out.split()[0] if out else None


def renamed(root, path, since):
    """The path today of a file that `since` had at `path`."""
    seen = 0
    while not os.path.exists(os.path.join(root, path)) and seen < 8:
        log = git(root, "log", "--format=", "--name-status", "-M", "--diff-filter=RD", f"{since}..HEAD", "--", path) or ""
        step = [l.split("\t") for l in log.splitlines() if l.startswith("R")]
        if not step:
            return None
        path = step[-1][2]
        seen += 1
    return path if os.path.exists(os.path.join(root, path)) else None


def find(lines, symbol, near):
    """The line of `symbol` nearest to `near`, preferring a definition."""
    defs, uses = [], []
    for i, l in enumerate(lines, 1):
        if symbol in l:
            (defs if any((m := d.search(l)) and m.group(1) == symbol for d in DEF[:7]) else uses).append(i)
    pool = defs or uses
    if not pool:
        return None
    best = sorted(pool, key=lambda i: abs(i - near))
    if len(best) > 1 and abs(best[0] - near) == abs(best[1] - near):
        return None
    return best[0]


PROSE = re.compile(r"`([A-Za-z_][A-Za-z0-9_:]*)(?:\(\))?`")


def prose_names(page_lines, cite):
    """Identifiers in backticks on the citation line and the line before,
    nearest to the citation first."""
    here = page_lines[cite.line - 1]
    before = [m for m in PROSE.finditer(here[: cite.col])]
    after = [m for m in PROSE.finditer(here[cite.col + len(cite.raw) :])]
    prev = [m for m in PROSE.finditer(page_lines[cite.line - 2])] if cite.line > 1 else []
    ordered = [m.group(1) for m in reversed(before)] + [m.group(1) for m in after] + [m.group(1) for m in reversed(prev)]
    return [n.split("::")[-1] for n in ordered if len(n.split("::")[-1]) >= 5]


def choose(cite, old_text, page_lines):
    """The symbol a citation means: its own, else a name the sentence uses
    that the cited lines held when the citation was written, else the name
    the first cited line defined."""
    if cite.symbol:
        return cite.symbol
    for name in prose_names(page_lines, cite):
        if re.search(r"\b" + re.escape(name) + r"\b", old_text):
            return name
    first = old_text.split("\n")[0]
    for d in DEF[:7]:
        m = d.search(first)
        if m and m.group(1) not in NOISE:
            return m.group(1)
    return None


def introduced(root, cite):
    """The oldest commit under docs/ that gained this citation text; a page
    split moves a citation without writing it."""
    out = git(root, "log", "--format=%H", "-S", cite.raw, "--reverse", "--", "docs")
    return out.split()[0] if out else None


def old_range(root, commit, cite):
    old = git(root, "show", f"{commit}:{cite.path}") if commit else None
    if old is None:
        return None
    lines = old.split("\n")
    return "\n".join(lines[cite.first - 1 : cite.last]) if cite.last <= len(lines) else None


def defined_once(root, symbol, top, stem=None):
    """The one file under `top` that defines `symbol`, if exactly one does;
    among several, the one under `stem`, the old file split into a directory."""
    out = git(root, "grep", "-nE", rf"\b(fn|struct|enum|trait|type|const|static|mod|def|class|theorem|lemma)\s+{re.escape(symbol)}\b", "--", top) or ""
    files = {l.split(":", 1)[0] for l in out.splitlines()}
    if len(files) > 1 and stem:
        files = {f for f in files if f.startswith(stem + "/")}
    return files.pop() if len(files) == 1 else None


def repair(root, cite, page_lines):
    """The replacement text for a citation, or None."""
    commits = [c for c in (written_in(root, cite),) if c]
    if cite.first is not None and not any(old_range(root, c, cite) for c in commits):
        commits += [c for c in (introduced(root, cite),) if c]
    path = cite.path
    if commits and not os.path.exists(os.path.join(root, path)):
        path = renamed(root, path, commits[-1])
    if cite.first is None:
        if path and path != cite.path and cite.raw.startswith("`"):
            return cite.raw.replace(cite.path, path)
        return None
    symbol = None
    for commit in commits:
        text = old_range(root, commit, cite)
        if text is not None:
            symbol = choose(cite, text, page_lines)
            if symbol:
                break
    parts = cite.path.split("/")
    scope = "/".join(parts[:2]) if parts[0] in ("userland", "tools") and len(parts) > 2 else parts[0]
    stem = os.path.splitext(cite.path)[0]
    def holds(p, name):
        return p and os.path.isfile(os.path.join(root, p)) and name in open(os.path.join(root, p), errors="replace").read()
    def defines(p, name):
        if not holds(p, name):
            return False
        text = open(os.path.join(root, p), errors="replace").read().split("\n")
        return any((m := d.search(l)) and m.group(1) == name for l in text for d in DEF[:7])
    if symbol is None or not (holds(path, symbol) or defined_once(root, symbol, scope, stem)):
        # The sentence names the code; take a name it gives that is defined
        # in the cited file now, or once in the same crate.
        for name in prose_names(page_lines, cite):
            if defines(path, name):
                symbol = name
                break
            elsewhere = defined_once(root, name, scope, stem)
            if elsewhere:
                symbol, path = name, elsewhere
                break
    if symbol is None:
        return None
    if not holds(path, symbol):
        path = defined_once(root, symbol, scope, stem)
        if path is None:
            return None
    with open(os.path.join(root, path), errors="replace") as f:
        lines = f.read().split("\n")
    first = find(lines, symbol, cite.first)
    if first is None:
        return None
    count = len(lines) - (1 if lines and lines[-1] == "" else 0)
    last = min(first + (cite.last - cite.first), count)
    return link(root, cite.page, path, first, last, symbol)


def link(root, page, path, first, last, symbol):
    rel = os.path.relpath(os.path.join(root, path), os.path.join(root, os.path.dirname(page)))
    span = f"{first}" + (f"-{last}" if last != first else "")
    anchor = f"#L{first}" + (f"-L{last}" if last != first else "")
    return f'[`{path}:{span}`]({rel}{anchor} "{symbol}")'
