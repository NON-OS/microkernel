# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""What a crate mounts, followed to a fixed point (check_changed.py).

A crate reaches a file it mounts by #[path], a file under a directory it
mounts by #[path] or through a mounted mod.rs, and a file any of those
include!s. Every file reached is read again for its own #[path] and include!
until nothing new is found, so an include! inside an included file, or a
#[path] inside a file under a mounted directory, is followed too."""

import os
import re

PATH = re.compile(r'#\[path\s*=\s*"([^"]+)"\]')
INCLUDE = re.compile(r'\binclude!\(\s*"([^"]+\.rs)"\s*\)')


def _targets(root, rel):
    """The #[path] and include! targets of one file, relative to ROOT."""
    p = root / rel
    if not p.is_file():
        return set()
    text = p.read_text(errors="replace")
    here = os.path.dirname(rel)
    out = set()
    for m in PATH.findall(text):
        t = os.path.normpath(os.path.join(here, m))
        out.add(t if t.endswith(".rs") else t + "/")
    out |= {os.path.normpath(os.path.join(here, m)) for m in INCLUDE.findall(text)}
    return out


def _files_of(root, mount):
    """The .rs files a mount takes: itself, or every file under its directory."""
    d = mount[:-len("mod.rs")] if mount.endswith("/mod.rs") else mount
    if not d.endswith("/"):
        return [mount]
    base = root / d
    if not base.is_dir():
        return []
    return sorted(os.path.relpath(p, root) for p in base.rglob("*.rs"))


def mounts(crate_dir, root):
    """What a crate mounts, to a fixed point; a directory ends in /."""
    out = set()
    seen = set()
    todo = [os.path.relpath(p, root) for p in crate_dir.rglob("*.rs")]
    while todo:
        rel = todo.pop()
        if rel in seen:
            continue
        seen.add(rel)
        for t in _targets(root, rel) - out:
            out.add(t)
            todo.extend(f for f in _files_of(root, t) if f not in seen)
    return out


def reaches(ms, f):
    """A mount takes F when it is F, or a mod.rs or a directory above it."""
    for t in ms:
        if t.endswith("/mod.rs"):
            t = t[:-len("mod.rs")]
        if t == f or (t.endswith("/") and f.startswith(t)):
            return True
    return False
