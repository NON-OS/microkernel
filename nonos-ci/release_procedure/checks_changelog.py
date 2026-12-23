# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""REL-3: the plain-English changelog of the version being released.

The notes (checks_rows.notes) list every commit by area; the changelog is
what a person reads: CHANGELOG-<version>.md at the root of the tree, for the
version in VERSION. It opens with its title, keeps its sections in the order
every changelog of the tree uses, says what was added and what is still
missing, and every link in it opens a file of this tree."""

import os
import re

from .step import BLOCKED, FAILED, PASSED, Result

SECTIONS = ("Added", "Changed", "Fixed", "Removed", "Known gaps")
NEEDED = ("Added", "Known gaps")
VERSION = re.compile(r"\d+(?:\.\d+){1,3}\Z")
# An inline link or image, with or without a title: [a](target "title").
LINK = re.compile(r"\]\(\s*<?([^)\s>]+)>?(?:\s+(?:\"[^\"]*\"|'[^']*'|\([^)]*\)))?\s*\)")
# The target of an HTML link or image.
HTML = re.compile(r"<(?:a|img)\b[^>]*?\b(?:href|src)\s*=\s*[\"']?([^\"'\s>]+)", re.I)
# A reference definition, [label]: target "title", and a use of one, [a][label].
DEFINITION = re.compile(r"^ {0,3}\[([^\]]+)\]:\s*<?(\S+?)>?(?:\s+.*)?$", re.M)
REFERENCE = re.compile(r"\[([^\]]+)\]\[([^\]]*)\]")
FENCE = re.compile(r"^ {0,3}(```|~~~)")
CODE = re.compile(r"(`+)(?:(?!\1).)+?\1", re.S)


def name(version):
    return f"CHANGELOG-{version}.md"


def sections(text):
    """[(heading, number of bullet lines under it)] of the ## sections."""
    out, fenced = [], False
    for line in text.splitlines():
        if FENCE.match(line):
            fenced = not fenced
        if fenced:
            continue
        if line.startswith("## "):
            out.append([line[3:].strip(), 0])
        elif out and line.startswith("- "):
            out[-1][1] += 1
    return [tuple(s) for s in out]


def prose(text):
    """TEXT without its fenced blocks and code spans, which show links and
    never are ones."""
    kept, fenced = [], False
    for line in text.splitlines():
        if FENCE.match(line):
            fenced = not fenced
            continue
        if not fenced:
            kept.append(line)
    return CODE.sub(lambda m: " " * len(m.group(0)), "\n".join(kept))


def label(text):
    return " ".join(text.lower().split())


def links(text):
    """The targets of the relative links, inline, titled, by reference and in
    HTML, without anchors, each kind in order."""
    out, body = [], prose(text)
    for target in LINK.findall(body) + [t for _, t in DEFINITION.findall(body)] + HTML.findall(body):
        if re.match(r"[a-z][a-z0-9+.-]*:", target) or target.startswith("#"):
            continue
        out.append(target.split("#", 1)[0])
    return out


def unread(text):
    """What follows each "](" that LINK does not read: an empty target, one
    with a space, a title that does not close. Its file cannot be checked."""
    body = prose(text)
    starts = [m.start() for m in re.finditer(r"\]\(", body)]
    return [body[i + 1:].split("\n", 1)[0][:40] for i in starts if not LINK.match(body, i)]


def undefined(text):
    """The labels of [a][label] and [label][] uses that no definition gives."""
    body = prose(text)
    defined = {label(l) for l, _ in DEFINITION.findall(body)}
    used = [ref if ref.strip() else shown for shown, ref in REFERENCE.findall(body)]
    return [r for r in used if label(r) not in defined]


def faults(text, version, exists):
    """What keeps TEXT from being the changelog of VERSION; [] when nothing.
    EXISTS says whether a path relative to the root of the tree is there."""
    out = []
    first = text.splitlines()[0] if text.strip() else ""
    if first.strip() not in (f"# NØNOS {version}", f"# NONOS {version}"):
        out.append(f"the first line is not '# NØNOS {version}'")
    found = sections(text)
    heads = [h for h, _ in found]
    for h in heads:
        if h not in SECTIONS:
            out.append(f"section '{h}' is not one of {', '.join(SECTIONS)}")
    known = [h for h in heads if h in SECTIONS]
    if len(set(known)) != len(known):
        out.append("a section comes twice")
    elif known != sorted(known, key=SECTIONS.index):
        out.append(f"the sections are not in the order {', '.join(SECTIONS)}")
    for h in NEEDED:
        if not any(x == h and n > 0 for x, n in found):
            out.append(f"no line under '{h}'")
    for target in links(text):
        if not target or target.startswith("/") or ".." in target.split("/") or not exists(target):
            out.append(f"the link {target!r} opens no file of the tree")
    for u in unread(text):
        out.append(f"the link {u!r} cannot be read")
    for r in undefined(text):
        out.append(f"the reference [{r}] has no definition")
    return out


def changelog(ctx):
    try:
        with open(os.path.join(ctx.root, "VERSION"), encoding="utf-8") as f:
            version = f.read().strip()
    except OSError as e:
        return Result(FAILED, [f"VERSION: {e.strerror}"])
    if not VERSION.match(version):
        return Result(FAILED, [f"VERSION holds {version!r}, not a version"])
    path = os.path.join(ctx.root, name(version))
    if not os.path.isfile(path):
        return Result(BLOCKED, [f"no {name(version)} for the version in VERSION"])
    with open(path, encoding="utf-8") as f:
        text = f.read()
    found = faults(text, version, lambda rel: os.path.exists(os.path.join(ctx.root, rel)))
    if found:
        return Result(FAILED, [f"{name(version)}: {l}" for l in found[:5]])
    return Result(PASSED, [f"{name(version)}: {len(links(text))} links open, sections in order"])
