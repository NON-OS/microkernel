#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""Fails when an external function of the NOX Vyper sources can reach an
external call without @nonreentrant: an extcall, a send, or a raw_call that
is not a literal static call (a bounded payout forwards gas a contract can
re-enter with).

Every function of every module is parsed with the parser of the pinned compiler.
A function reaches an extcall when its body holds one or calls a function
(self.f in its own module, mod.f in an imported one) that reaches one.
Usage: check_reentrancy.py FILE.vy... ; exit 1 on any finding."""

import os
import sys

import vyper.ast as va
from vyper.ast import nodes


def _static(call):
    kw = {k.arg: k.value for k in call.keywords}
    s = kw.get("is_static_call")
    return isinstance(s, nodes.NameConstant) and s.value is True


def _calls_out(fn):
    """An extcall, a send, or a raw_call other than a literal static call."""
    if fn.get_descendants(nodes.ExtCall):
        return True
    for c in fn.get_descendants(nodes.Call):
        if isinstance(c.func, nodes.Name) and c.func.id == "send":
            return True
        if isinstance(c.func, nodes.Name) and c.func.id == "raw_call" and not _static(c):
            return True
    return False


def _module(path):
    with open(path) as f:
        tree = va.parse_to_ast(f.read())
    name = os.path.basename(path)[:-3]
    imports = {}
    for imp in tree.get_children((nodes.Import, nodes.ImportFrom)):
        imports[imp.alias or imp.name.split(".")[-1]] = imp.name.split(".")[-1]
    return name, tree, imports


def _callees(fn, module, imports):
    out = set()
    for c in fn.get_descendants(nodes.Call):
        f = c.func
        if isinstance(f, nodes.Attribute) and isinstance(f.value, nodes.Name):
            if f.value.id == "self":
                out.add((module, f.attr))
            elif f.value.id in imports:
                out.add((imports[f.value.id], f.attr))
    return out


def findings(paths):
    funcs = {}
    for p in paths:
        module, tree, imports = _module(p)
        for fn in tree.get_children(nodes.FunctionDef):
            decos = {d.id for d in fn.decorator_list if isinstance(d, nodes.Name)}
            direct = _calls_out(fn)
            funcs[(module, fn.name)] = (p, fn, decos, direct, _callees(fn, module, imports))
    reach = {k for k, v in funcs.items() if v[3]}
    changed = True
    while changed:
        changed = False
        for k, v in funcs.items():
            if k not in reach and v[4] & reach:
                reach.add(k)
                changed = True
    out = []
    for (module, name), (p, fn, decos, _, _) in sorted(funcs.items()):
        if "external" in decos and (module, name) in reach and "nonreentrant" not in decos:
            out.append(f"{p}:{fn.lineno}: {name} reaches an extcall without @nonreentrant")
    return out


def main(paths):
    bad = findings(paths)
    for line in bad:
        print(line, file=sys.stderr)
    print(f"check_reentrancy: {len(paths)} files, {len(bad)} findings")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
