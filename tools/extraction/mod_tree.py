# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The files an inline module body builds under a directory mount (mount_walk.py).

`#[path = "dir"] mod m { pub mod a; mod b { mod c; } }` builds only dir/a.rs
(or dir/a/mod.rs), dir/b/c.rs and what they declare, as rustc resolves it. What
this cannot follow gives None, and the caller takes the whole directory: an
attribute or a call in a module file not shown unable to declare a module
(rust_macros.py), a macro in the mount body, a `mod name;` it did not reach
(one inside any other block), a `mod $name`, a comment or literal left open,
braces that do not balance, or a module with no file or with two. An
include! is read as items, its children beside the included file."""

import os
import re

from rust_macros import Scope, attr_end, call_end
from rust_mask import close_of, masked

SKIP_ATTRS = re.compile(r'(?:\s*#\s*\[[^\]]*\])*\s*')
DECL = re.compile(r'(?:pub\s*(?:\([^)]*\)\s*)?)?mod\s+(?:r#)?(\w+)\s*([{;])')
TOKEN = re.compile(r'#\s*!?\s*\[|\b(\w+)\s*!(?!=)|\bmod\s+(?:r#)?\w+\s*[{;]|[{}]')
INCLUDE = re.compile(r'\binclude\s*!\s*\(\s*"([^"]+)"\s*\)')
FILE_DECL = re.compile(r'\bmod\s+(?:r#)?\w+\s*;|\bmod\s+\$')


def _file(root, d, name):
    """The one file of module NAME under D, or None for none or two."""
    found = [f for f in (d + name + ".rs", d + name + "/mod.rs") if (root / f).is_file()]
    return found[0] if len(found) == 1 else None


def _included(root, text, x, here, seen):
    """The files an include! at X of the file HERE builds: the included text is
    read as items, its children beside it, as rustc reads them; None if not."""
    y = INCLUDE.match(text, x.start())
    rel = y and os.path.normpath(os.path.join(os.path.dirname(here), y.group(1)))
    if rel is None or not (root / rel).is_file():
        return None
    if rel in seen:
        return set()
    seen.add(rel)
    sub = _read(root, (root / rel).read_text(errors="replace"), os.path.dirname(rel) + "/", rel, seen)
    return None if sub is None else sub | {rel}


def _items(root, text, m, i, end, d, here, seen):
    """The files the items of M[I:END] build, their children under D. HERE is
    the module file read, or None for the mount body."""
    out, taken, inner, pos = set(), set(), [], i
    while True:
        x = TOKEN.search(m, pos, end)
        if not x:
            break
        tok = x.group(0)
        if here is None and x.group(1):
            return None  # a macro of the mount body
        if x.group(1) == "include":
            sub = _included(root, text, x, here, seen)
            if sub is None:
                return None
            out |= sub
            pos = x.end()
            continue
        if x.group(1) or tok.startswith("#"):
            # An attribute or a call is read past if safe; macro_rules! defines.
            c = (attr_end(seen, m, x.end() - 1, end) if tok.startswith("#") else x.end() - 1
                 if x.group(1) == "macro_rules" else call_end(seen, m, x.group(1), x.end(), end))
            if c is None:
                return None
            pos = c + 1
            continue
        if tok in "{}":
            c = close_of(m, x.start()) if tok == "{" else None
            if c is None or c >= end:
                return None
            pos = c + 1
            continue
        y = DECL.match(m, x.start(), end)
        taken.add(x.start())
        if y.group(2) == ";":
            f = _file(root, d, y.group(1))
            sub = None if f is None else tree(root, f, seen)
            if sub is None:
                return None
            out |= {f} | sub
            pos = y.end()
            continue
        c = close_of(m, y.end() - 1)
        sub = None if c is None or c >= end else _items(root, text, m, y.end(), c, d + y.group(1) + "/", here, seen)
        if sub is None:
            return None
        out |= sub
        inner.append((y.end(), c))
        pos = c + 1
    # Every `mod name;` here was read, or sits in an inline body read above.
    left = {x.start() for x in FILE_DECL.finditer(m, i, end)} - taken
    return None if any(not any(a <= p < b for a, b in inner) for p in left) else out


def tree(root, rel, seen):
    """The files the module file REL declares, to the leaves; None as above."""
    if rel in seen:
        return set()
    seen.add(rel)
    text = (root / rel).read_text(errors="replace")
    d = os.path.dirname(rel) + "/" if rel.endswith("/mod.rs") else rel[:-len(".rs")] + "/"
    return _read(root, text, d, rel, seen)


def _read(root, text, d, rel, seen):
    """The items of the whole file REL; None when a literal is left open."""
    m = masked(text)
    return None if m is None else _items(root, text, m, 0, len(text), d, rel, seen)


def body(root, text, at, d, rules):
    """The files of an inline `mod name { .. }` whose #[path] ends at AT and
    names directory D, in a crate whose macro RULES are rust_macros.crate_rules;
    None when that body cannot be followed."""
    m = masked(text)
    y = m and DECL.match(m, SKIP_ATTRS.match(m, at).end())
    c = close_of(m, y.end() - 1) if y and y.group(2) == "{" else None
    return None if c is None else _items(root, text, m, y.end(), c, d, None, Scope(rules))
