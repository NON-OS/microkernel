# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify
# it under the terms of the GNU Affero General Public License as published by
# the Free Software Foundation, either version 3 of the License, or
# (at your option) any later version.
#
# This program is distributed in the hope that it will be useful,
# but WITHOUT ANY WARRANTY; without even the implied warranty of
# MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
# GNU Affero General Public License for more details.
#
# You should have received a copy of the GNU Affero General Public License
# along with this program. If not, see <https://www.gnu.org/licenses/>.
"""Reads a gclient DEPS file without running it: the file is Python, so it is
parsed, and only the forms DEPS uses are evaluated (strings, numbers, truth
values, lists, dicts, +, Var() and Str()). Anything else is refused. A
condition is evaluated the same way, for the host the runtime is built on."""

import ast

# The host of the build machine, as gclient names it in conditions.
HOST = {"host_os": "linux", "host_cpu": "x64", "checkout_linux": True, "checkout_x64": True,
        "checkout_win": False, "checkout_mac": False, "checkout_ios": False, "checkout_android": False,
        "checkout_fuchsia": False, "checkout_arm64": False, "checkout_arm": False}


class DepsError(ValueError):
    pass


def value(node, env):
    if isinstance(node, ast.Constant) and isinstance(node.value, (str, int, bool)):
        return node.value
    if isinstance(node, ast.List):
        return [value(n, env) for n in node.elts]
    if isinstance(node, ast.Dict) and None not in node.keys:
        return {value(k, env): value(v, env) for k, v in zip(node.keys, node.values)}
    if isinstance(node, ast.BinOp) and isinstance(node.op, ast.Add):
        return value(node.left, env) + value(node.right, env)
    if (isinstance(node, ast.Call) and isinstance(node.func, ast.Name) and node.func.id in ("Var", "Str")
            and len(node.args) == 1 and not node.keywords):
        name = value(node.args[0], env)
        if node.func.id == "Str":
            return name
        if name not in env:
            raise DepsError(f"Var({name!r}) names no var")
        return env[name]
    raise DepsError(f"line {getattr(node, 'lineno', '?')}: {type(node).__name__} is not a form of DEPS")


def entry(path, spec):
    """One deps entry: where it goes, the repository and commit of a git
    entry, the type, and its condition (None when it has none)."""
    if isinstance(spec, str):
        spec = {"url": spec}
    if not isinstance(spec, dict):
        raise DepsError(f"{path}: not a string or dict")
    kind = spec.get("dep_type", "git")
    url = rev = None
    if kind == "git":
        url, sep, rev = spec.get("url", "").partition("@")
        if not sep or len(rev) != 40 or any(c not in "0123456789abcdef" for c in rev):
            raise DepsError(f"{path}: {spec.get('url')} is not pinned to a commit")
    elif kind != "cipd":
        raise DepsError(f"{path}: dep_type {kind} is not git or cipd")
    return {"path": path, "type": kind, "url": url, "rev": rev, "condition": spec.get("condition")}


def load(text, root="sdk"):
    """(vars, entries) of a DEPS file, each path relative to ROOT."""
    names = {}
    for node in ast.parse(text).body:
        if isinstance(node, ast.Assign) and len(node.targets) == 1 and isinstance(node.targets[0], ast.Name):
            names[node.targets[0].id] = node.value
    if "deps" not in names:
        raise DepsError("no deps")
    env = value(names["vars"], {}) if "vars" in names else {}
    entries = []
    for path, spec in value(names["deps"], env).items():
        if not path.startswith(root + "/"):
            raise DepsError(f"{path} is not under {root}/")
        entries.append(entry(path[len(root) + 1:], spec))
    return env, entries


def holds(condition, env):
    """Whether CONDITION holds on HOST with the vars of DEPS. A bare name that
    is no var compares as its own text, as gclient takes host_os == linux."""
    if condition is None:
        return True
    names = dict(env, **HOST)

    def ev(n, compared=False):
        if isinstance(n, ast.BoolOp):
            parts = [ev(v) for v in n.values]
            return all(parts) if isinstance(n.op, ast.And) else any(parts)
        if isinstance(n, ast.UnaryOp) and isinstance(n.op, ast.Not):
            return not ev(n.operand)
        if isinstance(n, ast.Compare) and len(n.ops) == 1 and isinstance(n.ops[0], (ast.Eq, ast.NotEq)):
            same = ev(n.left, True) == ev(n.comparators[0], True)
            return same if isinstance(n.ops[0], ast.Eq) else not same
        if isinstance(n, ast.Name):
            if n.id in names:
                return names[n.id]
            if compared:
                return n.id
            raise DepsError(f"condition {condition!r}: {n.id} is no var")
        if isinstance(n, ast.Constant) and isinstance(n.value, (str, bool)):
            return n.value
        raise DepsError(f"condition {condition!r}: {type(n).__name__} is not a form of a condition")
    return bool(ev(ast.parse(condition, mode="eval").body))
