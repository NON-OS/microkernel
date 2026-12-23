# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The kernel's own refusals, read before a build.

The kernel refuses a combination of features it cannot build with a
compile_error! under a cfg: nonos-capsule-nsh-front without nsh-attest, a
development opt-in beside nonos-production, a boot proof in a production
build. Cargo says so only after the build has run for most of an hour.
This module finds every compile_error! the kernel would compile, walking
the module tree from src/lib.rs the way rustc does, with the cfg on each
`mod` that leads to it, and says which of them a set of features sets off,
in the kernel's own words.

A cfg is read with three values: true, false, and not known (a predicate
other than feature, target_arch, target_os, target_pointer_width, test and
debug_assertions). A guard is reported only when its condition is surely
true, so this never refuses what the compiler would build; the tests hold it
to the guards of the tree by name."""

import re
from dataclasses import dataclass
from pathlib import Path

from . import cargo

# The kernel's build: x86_64, no OS, 64-bit, a release build that is not a test.
TARGET = {"target_arch": "x86_64", "target_os": "none", "target_pointer_width": "64"}
FLAGS = {"test": False, "debug_assertions": False, "doc": False}


class CfgError(ValueError):
    pass


# --- cfg expressions -------------------------------------------------------

TOKEN = re.compile(r'\s*(?:(?P<name>[A-Za-z_][A-Za-z0-9_]*)|(?P<str>"(?:[^"\\]|\\.)*")|(?P<op>[(),=]))')


def tokens(text):
    out, at = [], 0
    text = text.rstrip()
    while at < len(text):
        m = TOKEN.match(text, at)
        if not m or m.end() == at:
            raise CfgError(f"cfg({text}): cannot read at {text[at:at + 12]!r}")
        at = m.end()
        out.append(m.group("name") or m.group("str") or m.group("op"))
    return out


def parse(text):
    """The cfg predicate inside #[cfg(...)] as a tree of tuples:
    ("all"|"any", [..]), ("not", x), ("is", name, value or None)."""
    toks = tokens(text)
    pos = 0

    def take(want=None):
        nonlocal pos
        if pos >= len(toks):
            raise CfgError(f"cfg({text}): ends early")
        t = toks[pos]
        if want is not None and t != want:
            raise CfgError(f"cfg({text}): {want!r} where {t!r} is")
        pos += 1
        return t

    def expr():
        name = take()
        if not re.match(r"[A-Za-z_]", name):
            raise CfgError(f"cfg({text}): {name!r} is not a predicate")
        if pos < len(toks) and toks[pos] == "(" and name in ("all", "any", "not"):
            take("(")
            items = []
            while toks[pos:pos + 1] != [")"]:
                items.append(expr())
                if toks[pos:pos + 1] == [","]:
                    take(",")
                elif toks[pos:pos + 1] != [")"]:
                    raise CfgError(f"cfg({text}): ',' or ')' expected")
            take(")")
            if name == "not":
                if len(items) != 1:
                    raise CfgError(f"cfg({text}): not() takes one predicate")
                return ("not", items[0])
            return (name, items)
        if pos < len(toks) and toks[pos] == "=":
            take("=")
            value = take()
            if not value.startswith('"'):
                raise CfgError(f"cfg({text}): {name} = needs a string")
            return ("is", name, value[1:-1])
        return ("is", name, None)

    tree = expr()
    if pos != len(toks):
        raise CfgError(f"cfg({text}): {toks[pos]!r} after the predicate")
    return tree


def holds(tree, features):
    """True, False or None (not known) for a cfg tree and a feature set."""
    kind = tree[0]
    if kind == "not":
        v = holds(tree[1], features)
        return None if v is None else not v
    if kind in ("all", "any"):
        vals = [holds(t, features) for t in tree[1]]
        if kind == "all":
            return False if False in vals else (None if None in vals else True)
        return True if True in vals else (None if None in vals else False)
    _, name, value = tree
    if name == "feature" and value is not None:
        return value in features
    if name in TARGET and value is not None:
        return TARGET[name] == value
    if name in FLAGS and value is None:
        return FLAGS[name]
    return None


# --- the module tree ---------------------------------------------------------

SPECIAL = re.compile(r"""//|/\*|(?<![A-Za-z0-9_])r#*"|"|'""")


def strip(text, keep_strings=True):
    """The text with comments blanked, offsets unchanged; string literals
    are kept, or with keep_strings=False blanked inside their quotes."""
    out, n, i = list(text), len(text), 0

    def blank(a, b):
        out[a:b] = [ch if ch == "\n" else " " for ch in text[a:b]]

    while True:
        m = SPECIAL.search(text, i)
        if not m:
            break
        i, tok = m.start(), m.group(0)
        if tok == "//":
            j = text.find("\n", i)
            j = n if j < 0 else j
            blank(i, j)
            i = j
        elif tok == "/*":
            depth, j = 1, i + 2
            while depth and j < n:
                k = re.compile(r"/\*|\*/").search(text, j)
                if not k:
                    j = n
                    break
                depth += 1 if k.group(0) == "/*" else -1
                j = k.end()
            blank(i, j)
            i = j
        elif tok.startswith("r"):
            hashes = len(tok) - 2
            end = text.find('"' + "#" * hashes, m.end())
            end = n if end < 0 else end
            if not keep_strings:
                blank(m.end(), end)
            i = end + 1 + hashes
        elif tok == '"':
            j = i + 1
            while True:
                k = re.compile(r'\\.|"', re.S).search(text, j)
                if not k:
                    j = n
                    break
                if k.group(0) == '"':
                    j = k.start()
                    break
                j = k.end()
            if not keep_strings:
                blank(i + 1, j)
            i = j + 1
        else:
            c = re.match(r"'(\\.[^']*|[^\\'])'", text[i:i + 12])
            if c and not keep_strings:
                blank(i + 1, i + len(c.group(0)) - 1)
            i += len(c.group(0)) if c else 1
    return "".join(out)


def strings(text):
    """The string literals of a span, unescaped, joined."""
    out = []
    for m in re.finditer(r'"((?:[^"\\]|\\.)*)"', text, re.S):
        out.append(re.sub(r"\\\n\s*", "", m.group(1)).replace('\\"', '"').replace("\\n", "\n"))
    return "".join(out)


def matching(text, at, open_, close):
    """The index past the bracket that closes the one at `at`."""
    depth, i = 0, at
    while i < len(text):
        if text[i] == open_:
            depth += 1
        elif text[i] == close:
            depth -= 1
            if depth == 0:
                return i + 1
        elif text[i] == '"':
            i += 1
            while i < len(text) and text[i] != '"':
                i += 2 if text[i] == "\\" else 1
        i += 1
    raise CfgError("a bracket that never closes")


ITEM = re.compile(r"#!?\[|(?:pub(?:\([^)]*\))?\s+)?mod\s+([A-Za-z_][A-Za-z0-9_]*)\s*([;{])|compile_error!\s*\(|[{};]")


@dataclass(frozen=True)
class Site:
    file: str
    line: int
    conditions: tuple   # cfg trees that must all hold for the guard to compile
    message: str


def cfg_of(attr_text):
    m = re.match(r"#!?\[\s*cfg\s*\((.*)\)\s*\]\Z", attr_text, re.S)
    return parse(m.group(1)) if m else None


def walk_file(root, path, conditions, sites, seen):
    """The guards of one file and of the files its `mod`s lead to."""
    rel = str(path)[len(str(root)) + 1:]
    if rel in seen:
        return
    seen.add(rel)
    raw = path.read_text(encoding="utf-8")
    if "compile_error" not in raw and not re.search(r"\bmod\s", raw):
        return                              # no guard here and no module to follow
    text = strip(raw)                       # attributes are read here, strings and all
    code = strip(raw, keep_strings=False)   # items and brackets are found here
    here = list(conditions)
    pending = []          # cfg trees of the attributes before the next item
    path_attr = None
    stack = []            # (conditions, module dir) of each open brace
    child_dir = path.parent if path.name in ("lib.rs", "main.rs", "mod.rs") else path.parent / path.stem
    i = 0
    while True:
        m = ITEM.search(code, i)
        if not m:
            break
        tok = m.group(0)
        if tok.startswith("#"):
            end = matching(code, m.end() - 1, "[", "]")
            attr = re.sub(r"\s+", " ", text[m.start():end])
            tree = cfg_of(attr)
            if tok == "#![" and tree is not None and not stack:
                here.append(tree)
            elif tree is not None:
                pending.append(tree)
            pm = re.match(r"#\[\s*path\s*=\s*\"([^\"]+)\"\s*\]", attr)
            if pm:
                path_attr = pm.group(1)
            i = end
            continue
        conds = tuple(here + [c for frame in stack for c in frame[0]] + pending)
        mod_dir = stack[-1][1] if stack and stack[-1][1] is not None else child_dir
        if m.group(1):
            name, kind = m.group(1), m.group(2)
            if kind == ";":
                base = path.parent if path_attr else mod_dir
                for cand in ([base / path_attr] if path_attr else [mod_dir / f"{name}.rs", mod_dir / name / "mod.rs"]):
                    if cand.is_file():
                        walk_file(root, cand, conds, sites, seen)
                        break
                i = m.end()
            else:
                stack.append((pending, mod_dir / name))
                i = m.end()
        elif tok.startswith("compile_error"):
            end = matching(code, m.end() - 1, "(", ")")
            line = raw.count("\n", 0, m.start()) + 1
            sites.append(Site(rel, line, conds, strings(raw[m.end() - 1:end])))
            i = end
        elif tok == "{":
            stack.append(([], None))
            i = m.end()
        elif tok == "}":
            if stack:
                stack.pop()
            i = m.end()
        else:
            i = m.end()
        pending, path_attr = [], None


def sites(root):
    """Every compile_error! of the kernel, with what must hold for it to compile."""
    root = Path(root)
    found = []
    walk_file(root, root / "src" / "lib.rs", (), found, set())
    return found


# --- features ------------------------------------------------------------------

def table_of(root):
    return cargo.features((Path(root) / "Cargo.toml").read_text(encoding="utf-8"))


def closure(root, names):
    """The features a build of `names` turns on, by Cargo.toml."""
    table = table_of(root)
    seen, todo = set(), [n for n in names if n]
    while todo:
        n = todo.pop()
        if n in seen:
            continue
        seen.add(n)
        todo += [x for x in table.get(n, []) if "/" not in x and not x.startswith("dep:")]
    return seen


def unknown(root, names):
    table = table_of(root)
    return [n for n in names if n and n not in table]


def refusals(found, features):
    """The guards a feature set sets off, in the order of the tree."""
    return [s for s in found if all(holds(c, features) is True for c in s.conditions)]
