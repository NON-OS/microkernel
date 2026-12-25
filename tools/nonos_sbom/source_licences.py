# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Each source tools/nix/sources.txt pins holds the licence its line names.

The rest of a line after its hash is the SPDX expression of the source, and,
after a colon, the files of the source that hold its licence when they are
not the licence files at its top (LICENSE, COPYING and the like), by path
or by a pattern of file names (*.c):

    zlib  https://.../zlib-1.3.2.tar.gz  9a93...  Zlib
    lua   https://.../lua-5.4.9.tar.gz   2335...  MIT:doc/readme.html

Each SPDX id of the expression must be read in those files (spdx.py): the
full text of the licence, or for "-or-later" the notice that says so, or an
SPDX-License-Identifier tag; "-only" is the full text with no "or later"
notice. NOASSERTION is a source whose fetched bytes hold no licence; the
check names each. A blank column fails.

    python3 -m nonos_sbom.source_licences --cache DIR [--git DIR]
    python3 -m nonos_sbom.source_licences --toolchain NAME=PATH...
    python3 -m nonos_sbom.source_licences --columns

DIR holds the fetched files by the base name of their URL, as
tools/nonos-linux-userland-build caches them; --git holds a checkout of each
git pin by its name. A source not in DIR is named, not judged.

--toolchain checks tools/nix/toolchain.txt the same way, the tools the build
runs and the inputs flake.lock pins, against the store paths
tools/nix/toolchain-sources.nix names. --columns reads the two files alone,
with nothing fetched, so the change that adds a source with no licence
column fails at once (nonos-ci/local-checks.sh)."""

import argparse
import fnmatch
import json
import os
import re
import sys
import tarfile
import zipfile

from . import spdx

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
SOURCES = os.path.join(ROOT, "tools", "nix", "sources.txt")
TOOLCHAIN = os.path.join(ROOT, "tools", "nix", "toolchain.txt")
TOP = re.compile(r"^(LICEN[CS]E|COPYING|COPYRIGHT|UNLICENSE|Artistic|LICEN[CS]E[-.][A-Za-z0-9.-]+|COPYING[-.][A-Za-z0-9.-]+)$", re.I)
TERM = re.compile(r"[A-Za-z0-9][A-Za-z0-9.+-]*")
# An SPDX id or LicenseRef as an expression names it, or NOASSERTION.
SPDX = re.compile(r"(?:LicenseRef-)?[A-Za-z0-9][A-Za-z0-9.-]*(?:\+)?")
# The tools sbom.nix lists beside the flake inputs (toolchain.txt).
TOOLS = {"rust", "cmake", "clang", "python"}


def pins(text):
    """[(name, url, licence column or "")] of sources.txt."""
    out = []
    for line in text.splitlines():
        f = line.split()
        if f and not line.startswith("#"):
            out.append((f[0], f[1], " ".join(f[3:])))
    return out


def column(value):
    """(SPDX ids, evidence paths) of a licence column."""
    expr, _, paths = value.partition(":")
    ids = [t for t in TERM.findall(expr) if t not in ("AND", "OR", "WITH")]
    return ids, [p for p in paths.split(",") if p]


def members(path):
    """{path under the top directory: text} of an archive or a checkout."""
    out = {}
    def put(name, data):
        rel = name.split("/", 1)[1] if "/" in name.strip("/") else name
        out[rel] = data.decode("utf-8", "replace")
    if os.path.isdir(path):
        for d, _, files in os.walk(path):
            if "/.git" in d:
                continue
            for f in files:
                full = os.path.join(d, f)
                rel = os.path.relpath(full, path)
                if rel.count("/") <= 3:
                    with open(full, "rb") as fh:
                        out[rel] = fh.read(400000).decode("utf-8", "replace")
        return out
    if tarfile.is_tarfile(path):
        with tarfile.open(path) as t:
            for m in t.getmembers():
                if m.isfile() and m.name.count("/") <= 6:
                    put(m.name, t.extractfile(m).read(400000))
    elif zipfile.is_zipfile(path):
        with zipfile.ZipFile(path) as z:
            for n in z.namelist():
                if not n.endswith("/") and n.count("/") <= 6:
                    put(n, z.read(n)[:400000])
    return out


def evidence(files, paths):
    """The texts the licence is read from: the named paths, else the
    licence files at the top (or at the top of a Go module's directory)."""
    if paths:
        hit = lambda k, p: k == p or k.endswith("/" + p) or ("*" in p and fnmatch.fnmatch(os.path.basename(k), p))
        missing = [p for p in paths if not any(hit(k, p) for k in files)]
        if missing:
            return None, missing
        return [v for k, v in files.items() if any(hit(k, p) for p in paths)], []
    top = [k for k in files if TOP.match(os.path.basename(k))]
    least = min((k.count("/") for k in top), default=0)
    return [files[k] for k in top if k.count("/") == least], []


def judge(ids, texts):
    """Lines that fail: an id no text holds; an -only that a notice makes or-later."""
    found = set()
    for t in texts:
        found |= {i.lower() for i in spdx.ids(t)}
    bad = []
    for i in ids:
        low = i.lower()
        if low in found:
            continue
        if low.endswith("-only") and low[:-5] in found and low[:-5] + "-or-later" not in found:
            continue
        bad.append(f"{i} is in no licence text of it (it reads {', '.join(sorted(found)) or 'none'})")
    return bad


def entry(name, where, value, named=False):
    """(failures, NOASSERTION?) of one column against the files at where.
    named: a NOASSERTION may name the files whose licences settle no one
    expression (toolchain.txt); they must be there."""
    if not value:
        return [f"{name}: no licence column"], False
    ids, paths = column(value)
    files = members(where)
    texts, missing = evidence(files, paths)
    if missing:
        return [f"{name}: no {', '.join(missing)} in it"], ids == ["NOASSERTION"]
    if ids == ["NOASSERTION"]:
        if not (named and paths) and texts and any(spdx.ids(t) for t in texts):
            return [f"{name}: NOASSERTION, but its licence files name {sorted(set().union(*map(spdx.ids, texts)))}"], True
        return [], True
    return [f"{name}: {line}" for line in judge(ids, texts)], False


def check(cache, git=None, text=None):
    """(failures, NOASSERTION names, names not fetched)."""
    if text is None:
        with open(SOURCES) as f:
            text = f.read()
    bad, none, absent = [], [], []
    for name, url, value in pins(text):
        where = os.path.join(git, name) if url.startswith("git+") and git else os.path.join(cache, os.path.basename(url.split("?")[0]))
        if not value:
            bad.append(f"{name}: no licence column")
            continue
        if not os.path.exists(where):
            absent.append(name)
            continue
        b, n = entry(name, where, value)
        bad += b
        none += [name] if n else []
    return bad, none, absent


def tools(text):
    """[(name, licence column)] of toolchain.txt."""
    return [(l.split(None, 1) + [""])[:2] for l in text.splitlines() if l.strip() and not l.startswith("#")]


def check_toolchain(where, text=None):
    """(failures, NOASSERTION names) of toolchain.txt, where: {name: path}.
    A line with no path, or a path with no line, fails."""
    if text is None:
        with open(TOOLCHAIN) as f:
            text = f.read()
    lines = [(n, v.strip()) for n, v in tools(text)]
    bad = [f"{n}: no source given" for n, _ in lines if n not in where]
    bad += [f"{n}: no line in toolchain.txt" for n in sorted(set(where) - {n for n, _ in lines})]
    none = []
    for name, value in lines:
        if name in where and not os.path.exists(where[name]):
            bad.append(f"{name}: {where[name]} is not here (realise it first)")
        elif name in where:
            b, n = entry(name, where[name], value, named=True)
            bad += b
            none += [name] if n else []
    return bad, none


def columns(sources=None, toolchain=None, inputs=None):
    """Failures of the columns alone, with nothing fetched: a line of
    sources.txt or toolchain.txt that names no licence, a column with a
    term that is no SPDX id, and a tool or flake input with no line."""
    if sources is None:
        with open(SOURCES) as f:
            sources = f.read()
    if toolchain is None:
        with open(TOOLCHAIN) as f:
            toolchain = f.read()
    if inputs is None:
        with open(os.path.join(ROOT, "flake.lock")) as f:
            inputs = {n for n, v in json.load(f)["nodes"].items() if "locked" in v}
    bad = []
    lines = [(n, v) for n, _, v in pins(sources)] + [(n, v.strip()) for n, v in tools(toolchain)]
    for name, value in lines:
        ids, _ = column(value)
        if not ids:
            bad.append(f"{name}: no licence column")
        words = [w for w in re.split(r"[\s()]+", value.partition(":")[0]) if w and w not in ("AND", "OR", "WITH")]
        bad += [f"{name}: {w} is no SPDX id" for w in words if not SPDX.fullmatch(w)]
    have = {n for n, _ in tools(toolchain)}
    bad += [f"{n}: no line in toolchain.txt" for n in sorted(TOOLS | set(inputs)) if n not in have]
    return bad


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--cache")
    ap.add_argument("--git")
    ap.add_argument("--toolchain", nargs="*", metavar="NAME=PATH")
    ap.add_argument("--columns", action="store_true", help="the columns alone, nothing fetched")
    a = ap.parse_args(argv)
    if a.columns:
        bad = columns()
        for line in bad:
            print(f"source_licences: {line}")
        return 1 if bad else 0
    if a.toolchain is not None:
        bad, none = check_toolchain(dict(w.split("=", 1) for w in a.toolchain))
        for line in bad:
            print(f"source_licences: {line}")
        if none:
            print(f"source_licences: licences no one expression settles (NOASSERTION): {', '.join(none)}")
        return 1 if bad else 0
    if not a.cache:
        ap.error("--cache or --toolchain")
    bad, none, absent = check(a.cache, a.git)
    for line in bad:
        print(f"source_licences: {line}")
    if none:
        print(f"source_licences: no licence in the fetched bytes (NOASSERTION): {', '.join(none)}")
    if absent:
        print(f"source_licences: not fetched, not judged: {', '.join(absent)}")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
