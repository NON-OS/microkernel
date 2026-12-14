# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Where a #[path] of a file is resolved from, and what a macro call of the
file may mount beyond what its text writes out (mount_walk.py).

A #[path] inside an inline module resolves below that module: from
dir/inner/ in a lib.rs, main.rs or mod.rs, from dir/stem/inner/ in any other
file, and from the path of an inline module that has one. Both forms are
taken for any other file, since a file loaded by #[path] may be read either
way. A call of a macro that is not known safe (rust_macros.py) may declare
a module by a metavariable or pass it a path, so the file then reaches its
whole directory and every path literal that names a file or directory."""

import os
import re

from rust_mask import masked

PATH = re.compile(r'#\s*!?\s*\[([^\]]*?)\bpath\s*=\s*"([^"]+)"')
INLINE = re.compile(r'((?:#\s*!?\s*\[[^\]]*\]\s*)*)(?:pub\s*(?:\([^)]*\)\s*)?)?'
                    r'\bmod\s+(?:r#)?(\w+)\s*\{|[{}]')
CALL = re.compile(r"\b(\w+)\s*!\s*[(\[{]")
LITERAL = re.compile(r'"([^"\n]*(?:/|\.rs))"')
# Words before a `!` that is a negation, and the calls read elsewhere.
HANDLED = frozenset("""macro_rules include if while match return in else let
break yield""".split())


def bases(text, m, at, rel):
    """The directories a #[path] at AT of REL resolves from, M the masked TEXT
    or None when it cannot be read."""
    here = os.path.dirname(rel)
    stack, depth = [], 0
    for x in INLINE.finditer(m or "", 0, at):
        if x.group(2):
            p = PATH.search(text, x.start(1), x.end(1)) if x.group(1) else None
            stack.append((p.group(2) if p else x.group(2), depth))
            depth += 1
        elif x.group(0) == "{":
            depth += 1
        else:
            depth -= 1
            while stack and stack[-1][1] >= depth:
                stack.pop()
    segs = [s for s, _ in stack]
    if not segs:
        return [here]
    out = [os.path.join(here, *segs)]
    if os.path.basename(rel) not in ("lib.rs", "main.rs", "mod.rs"):
        out.append(os.path.join(here, os.path.splitext(os.path.basename(rel))[0], *segs))
    return out


def generated(root, rel, text, m, safe):
    """What the macro calls of REL may mount: nothing when it calls only SAFE
    macros, else its directory whole and the paths its literals name."""
    calls = set(CALL.findall(m)) - HANDLED if m is not None else {None}
    if calls <= safe:
        return set()
    here = os.path.dirname(rel)
    out = {here + "/"} if here else set()
    for x in LITERAL.finditer(text):
        if os.path.isabs(x.group(1)):
            continue
        for b in bases(text, m, x.start(), rel):
            t = os.path.normpath(os.path.join(b, x.group(1)))
            if t.startswith(".."):
                continue
            if (root / t).is_file():
                out.add(t)
            elif (root / t).is_dir():
                out.add(t + "/")
    return out
