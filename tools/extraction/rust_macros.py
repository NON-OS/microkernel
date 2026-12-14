# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The macro calls and attributes that cannot declare a module (mod_tree.py).

A `mod` keyword reaches an expansion only from a macro body or from the
arguments of a call. So a call is read past when its arguments name no
`mod`, hold only attributes read past as below and call only safe macros
(so no include!), and the macro is safe: a standard expression macro, or a
macro_rules! whose every definition names no `mod`, calls no macro through
a metavariable and calls only safe macros, to a fixed point. An attribute
is read past when it is a built-in one (never path or cfg_attr), and a
derive only of standard traits.

Macros are read from FILES, every file the crate may build (mount_walk.py
finds them with every directory taken whole), and from nowhere else: a
macro of the same name in another crate never vouches for one. A name
after `as` in any of them is never safe, since a macro renamed on import is
called by its new name. A crate whose files bind a macro name in a way this
cannot read (BINDS: a macro_rules! or a rename named by a metavariable, a
macro 2.0 item, a proc macro, a name built by concat_idents, an include! of
a path that is not a literal) is not narrowed at all, nor is one with a
build script (mount_walk.py). Anything else fails the read."""

import functools
import re

from rust_mask import OPEN, Unread, close_of, mask

ATTRS = frozenset("""inline doc repr cfg allow warn deny forbid expect must_use cold
track_caller non_exhaustive deprecated test ignore should_panic no_mangle
export_name link_section used rustfmt clippy derive""".split())
DERIVES = frozenset("Clone Copy Debug PartialEq Eq PartialOrd Ord Hash Default".split())
# Standard macros that expand to an expression, a statement or assembly, never a module.
STD = frozenset("""assert assert_eq assert_ne debug_assert debug_assert_eq
debug_assert_ne write writeln format format_args print println eprint eprintln
panic unreachable unimplemented todo concat stringify line column file
module_path cfg env option_env matches vec compile_error include_str
include_bytes asm naked_asm global_asm offset_of addr_of addr_of_mut dbg
is_x86_feature_detected""".split())
BINDS = re.compile(r"\bmacro_rules\s*!\s*\$|\bas\s+\$|decl_macro|proc_macro|concat_idents"
                   r"|\binclude\s*!\s*\(\s*+(?!\")")


class Scope(set):
    """The files a reader has taken, with the macros and derives a call or an
    attribute of the crate may name and still be read past."""

    def __init__(self, rules):
        super().__init__()
        self.safe, self.derives = rules


@functools.lru_cache(maxsize=None)
def crate_rules(root, files):
    """The safe macros and the standard derives of a crate that builds FILES,
    or None when they bind a macro name in a way this cannot read."""
    defs, renamed = {}, set()
    for f in sorted(files):
        p = root / f
        text = p.read_text(errors="replace") if p.is_file() else ""
        if BINDS.search(text):
            return None
        renamed |= set(re.findall(r"\bas\s+(?:r#)?(\w+)", text))
        if "macro_rules" not in text:
            continue
        try:
            m = mask(text)
        except Unread:
            for n in re.findall(r"\bmacro_rules\s*!\s*(\w+)", text):
                defs.setdefault(n, [True, set()])[0] = True
            continue
        for x in re.finditer(r"\bmacro_rules\s*!\s*(\w+)\s*([{(\[])", m):
            c = close_of(m, x.end() - 1)
            body = m[x.end():c] if c is not None else "mod"
            d = defs.setdefault(x.group(1), [False, set()])
            d[0] = d[0] or bool(re.search(r"\bmod\b|\$\s*\w+\s*!", body))
            d[1] |= set(re.findall(r"\b(\w+)\s*!(?!=)", body))
    safe = {n for n in STD if n not in defs} | {n for n, d in defs.items() if not d[0]}
    while True:
        drop = {n for n in safe if n in defs and not defs[n][1] <= safe}
        if not drop:
            return frozenset(safe - renamed), DERIVES - renamed
        safe -= drop


def call_end(scope, m, name, at, end):
    """Where the call of macro NAME whose arguments open at AT, before END,
    closes, when it cannot declare a module; None otherwise."""
    a = at
    while a < end and m[a].isspace():
        a += 1
    c = close_of(m, a) if a < end and m[a] in OPEN else None
    if c is None or c >= end or name not in scope.safe:
        return None
    args = m[a:c]
    if re.search(r"\bmod\b", args) or not set(re.findall(r"\b(\w+)\s*!(?!=)", args)) <= scope.safe:
        return None
    # Each attribute among the arguments is read as any other is.
    for x in re.finditer(r"#\s*!?\s*(\[)?", args):
        if x.group(1) is None or attr_end(scope, m, a + x.end() - 1, c) is None:
            return None
    return c


def attr_end(scope, m, at, end):
    """Where the attribute whose `[` is at AT, before END, closes, when it is
    a built-in one that cannot declare a module; None otherwise."""
    c = close_of(m, at)
    words = re.findall(r"\w+", m[at:c]) if c is not None and c < end else []
    if not words or words[0] not in ATTRS:
        return None
    if words[0] == "derive" and not set(words[1:]) <= scope.derives:
        return None
    return c
