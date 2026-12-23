# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""What a crate mounts, followed to a fixed point (check_changed.py).

A crate reaches a file it mounts by #[path], a file under a directory it
mounts by #[path] or through a mounted mod.rs, and a file any of those
include!s, and every file of a crate it builds as a path dependency.
Every file reached is read again for its own #[path] and include!
until nothing new is found, so an include! inside an included file, or a
#[path] inside a file under a mounted directory, is followed too. A directory
mounted by an inline module takes only the files its body builds (mod_tree.py),
or the whole directory when that body cannot be read. A #[path] inside an
inline module resolves below it, and a file that calls a macro not known
safe takes its whole directory and the paths its literals name
(mount_scope.py)."""

import functools
import os
import re

import cargo_deps
import mod_tree
import mount_scope
import rust_macros
from rust_mask import masked

PATH = mount_scope.PATH
MOD = re.compile(r"\bmod\s+(?:r#)?(\w+)\s*;")
INCLUDE = re.compile(r'\binclude\s*!\s*\(\s*"([^"]+)"\s*\)')


@functools.lru_cache(maxsize=8192)
def _masked(text):
    """TEXT masked; many crates mount one file, so it is masked once."""
    return masked(text)


def _targets(root, rel, rules):
    """The #[path] and include! targets of one file, relative to ROOT."""
    p = root / rel
    if not p.is_file():
        return set()
    text = p.read_text(errors="replace")
    here, mk = os.path.dirname(rel), _masked(text)
    out = mount_scope.generated(root, rel, text, mk, rules[0] if rules else rust_macros.STD)
    for m in PATH.finditer(text):
        ts = [os.path.normpath(os.path.join(b, m.group(2))) for b in mount_scope.bases(text, mk, m.start(), rel)]
        if m.group(2).endswith(".rs"):
            out.update(ts)
            continue
        t = ts[0]
        out.update(x + "/" for x in ts[1:])
        # A directory mount takes the files its inline body builds, or all.
        # Only a bare #[path] is read narrowly; one under cfg_attr is taken whole.
        shut = text.find("]", m.end())
        built = (mod_tree.body(root, text, shut + 1, t + "/", rules)
                 if rules and shut > 0 and not m.group(1).strip() else None)
        out |= {t + "/"} if built is None else built
    out |= {os.path.normpath(os.path.join(here, m)) for m in INCLUDE.findall(text)}
    return out | _children(root, rel, text)


def _children(root, rel, text):
    """The files a `mod name;` of REL may load, as rustc finds them for a file
    reached by its own name or by #[path]: name.rs or name/mod.rs anywhere
    under the directory of REL, which holds the one its stem names and every
    depth an inline module may add. More than rustc takes, never less."""
    names = set(MOD.findall(text))
    d = root / os.path.dirname(rel)
    if not names or not d.is_dir():
        return set()
    return {os.path.relpath(p, root) for p in d.rglob("*.rs")
            if p.stem in names or (p.name == "mod.rs" and p.parent.name in names)}


def _files_of(root, mount):
    """The .rs files a mount takes: itself, or every file under its directory."""
    d = mount[:-len("mod.rs")] if mount.endswith("/mod.rs") else mount
    if not d.endswith("/"):
        return [mount]
    base = root / d
    if not base.is_dir():
        return []
    return sorted(os.path.relpath(p, root) for p in base.rglob("*.rs"))


def _walk(crate_dir, root, deps, rules):
    """What the crate mounts and the files read on the way, with directory
    mounts read with RULES (rust_macros.crate_rules), or whole when None."""
    out, seen = set(), set()
    todo = [os.path.relpath(p, root) for p in crate_dir.rglob("*.rs")]
    for dep in deps:
        rel = os.path.relpath(dep, root.resolve()) + "/"
        out.add(rel)
        todo.extend(_files_of(root, rel))
    while todo:
        rel = todo.pop()
        if rel in seen:
            continue
        seen.add(rel)
        for t in _targets(root, rel, rules) - out:
            out.add(t)
            todo.extend(f for f in _files_of(root, t) if f not in seen)
    return out, seen


def mounts(crate_dir, root):
    """What a crate mounts, to a fixed point; a directory ends in /. A path
    dependency is mounted whole, as its directory. Directory mounts are read
    narrowly only in a crate of path dependencies alone, with the macros of
    the files it may build, found with every directory taken whole."""
    deps, sealed = cargo_deps.path_deps(crate_dir, root)
    wide, read = _walk(crate_dir, root, deps, None)
    rules = rust_macros.crate_rules(root, frozenset(read)) if sealed else None
    return wide if rules is None else _walk(crate_dir, root, deps, rules)[0]


def reaches(ms, f):
    """A mount takes F when it is F, or a mod.rs or a directory above it."""
    for t in ms:
        if t.endswith("/mod.rs"):
            t = t[:-len("mod.rs")]
        if t == f or (t.endswith("/") and f.startswith(t)):
            return True
    return False
