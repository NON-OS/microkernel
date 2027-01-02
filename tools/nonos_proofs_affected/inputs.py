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
"""What one proof crate compiles or reads: its own directory, its path
dependencies' (followed through their own manifests), and every file a
source among them names by `#[path]`, `include_str!`, `include_bytes!` or a
string after `CARGO_MANIFEST_DIR`. A `#[path]` module may have children, so
its directory, or the one named after it, counts whole. Over-counting only
tests more."""

import functools
import re
import tomllib
from pathlib import Path

PATH_ATTR = re.compile(r'#\[path\s*=\s*"([^"]+)"\]')
INCLUDE = re.compile(r'include_(?:str|bytes)!\(\s*"([^"]+)"\s*\)')
MANIFEST = re.compile(r'CARGO_MANIFEST_DIR"\s*\)\s*,\s*"([^"]+)"')
# The other form of a path after the manifest: Path::new(env!(..)).join("../..").
MANIFEST_JOIN = re.compile(r'CARGO_MANIFEST_DIR"\s*\)\s*\)\s*\.join\(\s*"([^"]+)"')
STRING = re.compile(r'"([\w./-]{2,200})"')
# A crate that walks a whole top-level directory at run time but whose tests
# are too slow to run on each change below it: `<crate> <directory> <why>`,
# one a line. Shrink-only: a line whose crate walks that directory no more fails.
WALKERS = "tools/nonos_proofs_affected/walkers.txt"


def _path_deps(crate):
    """Directories of `crate` path dependencies, in every table."""
    try:
        doc = tomllib.loads((crate / "Cargo.toml").read_text())
    except (OSError, tomllib.TOMLDecodeError):
        return []
    tables = [doc.get(k, {}) for k in ("dependencies", "dev-dependencies", "build-dependencies")]
    for t in doc.get("target", {}).values():
        tables += [t.get(k, {}) for k in ("dependencies", "dev-dependencies", "build-dependencies")]
    out = []
    for table in tables:
        for spec in table.values():
            if isinstance(spec, dict) and "path" in spec:
                out.append((crate / spec["path"]).resolve())
    return out


@functools.cache
def _crate_of(d):
    """The nearest directory with a manifest, from `d` up, or None."""
    if (d / "Cargo.toml").exists():
        return d
    return None if d == d.parent else _crate_of(d.parent)


def _named(src):
    """Paths `src` names, resolved against its directory or those of the crate."""
    try:
        text = src.read_text(errors="replace")
    except OSError:
        return []
    named = [src.parent / p for p in PATH_ATTR.findall(text) + INCLUDE.findall(text)]
    manifest = MANIFEST.findall(text)
    if manifest:
        crate = _crate_of(src.parent) or src.parent
        named += [Path(str(crate) + p) for p in manifest]
    return [p.resolve() for p in named]


def _widen(p):
    """A mounted module and the directory its children live in."""
    if p.suffix != ".rs":
        return [p]
    if p.name in ("mod.rs", "lib.rs", "main.rs"):
        return [p.parent]
    return [p, p.with_suffix("")]


@functools.cache
def _edges(p):
    """What `p` brings: for a directory its path dependencies and what each
    source in it names, for a Rust file what it names. Cached, since many
    crates mount the same trees."""
    if p.is_dir():
        out = _path_deps(p) if (p / "Cargo.toml").exists() else []
        sources = [s for s in p.rglob("*.rs") if "target" not in s.relative_to(p).parts]
    else:
        out, sources = [], [p] if p.suffix == ".rs" else []
    for src in sources:
        for named in _named(src):
            out += _widen(named)
    return tuple(out)


@functools.cache
def _mounts(p):
    """What `p` names by `#[path]`, `include_str!` or `include_bytes!`, for
    a directory from every source in it, without its path dependencies."""
    sources = [s for s in p.rglob("*.rs") if "target" not in s.relative_to(p).parts] if p.is_dir() else \
        [p] if p.suffix == ".rs" else []
    return tuple(w for src in sources for named in _named(src) for w in _widen(named))


def mounted(crate, root):
    """(directories, files) outside `crate` that it compiles or reads as its
    own sources: what its sources mount, and what those mount in turn, but
    not its path dependencies, which are crates of their own."""
    root, crate = root.resolve(), crate.resolve()
    dirs, files, todo = set(), set(), list(_mounts(crate))
    while todo:
        p = todo.pop()
        if p == root or p in dirs or p in files or not p.exists() or p.is_relative_to(crate):
            continue
        (dirs if p.is_dir() else files).add(p)
        todo += _mounts(p)
    return {d for d in dirs if d.is_relative_to(root)}, {f for f in files if f.is_relative_to(root)}


def inputs(crate, root):
    """(dirs, files): what `crate` compiles or reads, inside `root`, and among
    the dirs each path a source names that is not in the tree. Neither
    the root nor a whole top-level directory that is not a crate is one here:
    what a test reads at run time, a whole top-level directory included, is
    added by `tested`, for the runs of tests; a build reads none of it."""
    root = root.resolve()
    dirs, files, todo = set(), set(), [crate.resolve()]
    while todo:
        p = todo.pop()
        if p == root or p in dirs or p in files:
            continue
        # A named path that is gone, file or folder: the change that took it
        # away is the one the crate must be built on.
        if not p.exists():
            dirs.add(p)
            continue
        if p.parent == root and p.is_dir() and not (p / "Cargo.toml").exists():
            continue
        (dirs if p.is_dir() else files).add(p)
        todo += _edges(p)
    return {d for d in dirs if d.is_relative_to(root)}, {f for f in files if f.is_relative_to(root)}


@functools.cache
def _read_at_run(crate, root):
    """(folders above it it names, paths) a test of `crate` reads at run
    time by a string: a relative path from the crate, where cargo test runs
    it, that climbs out of it, or one after CARGO_MANIFEST_DIR. A string that
    names a folder above the crate (the root, userland/) is where it joins
    other names: each string of the crate that names a path below that
    folder is read too, with a folder in it also when it is gone. A folder
    above the crate is never read whole."""
    texts = [s.read_text(errors="replace") for s in crate.rglob("*.rs") if "target" not in s.relative_to(crate).parts]
    strings = {lit for t in texts for lit in STRING.findall(t)}
    after = [crate.as_posix() + lit for t in texts for lit in MANIFEST.findall(t)]
    after += [(crate / lit).as_posix() for t in texts for lit in MANIFEST_JOIN.findall(t)]
    after += [(crate / lit).as_posix() for lit in strings if lit.startswith("../")]
    anchors, found = set(), set()
    for p in (Path(x).resolve() for x in after):
        if not p.is_relative_to(root):
            continue
        if crate.is_relative_to(p):
            anchors.add(p)
        else:
            found.add(p)
    for anchor in anchors:
        for lit in strings:
            lit = lit.strip("/")
            if lit and not lit.startswith(".") and ("/" in lit or (anchor / lit).exists()):
                found.add((anchor / lit).resolve())
    return frozenset(anchors), frozenset(p for p in found if not crate.is_relative_to(p))


def walkers(root):
    """{(crate, directory): why} of WALKERS, as paths of the tree."""
    out, at = {}, Path(root) / WALKERS
    text = at.read_text() if at.is_file() else ""
    for line in text.splitlines():
        if line.strip() and not line.startswith("#"):
            crate, top, why = (line.split(None, 2) + ["", ""])[:3]
            out[(crate, top)] = why
    return out


@functools.cache
def walked(crate, root):
    """The top-level directories, not crates, that `crate` reads whole at run time."""
    root, crate = root.resolve(), crate.resolve()
    return {p for p in _read_at_run(crate, root)[1]
            if p.parent == root and p.is_dir() and not (p / "Cargo.toml").exists()}


def tested(crate, root):
    """(dirs, files) a test run of `crate` rests on: its inputs, and what
    its tests read at run time (_read_at_run), a whole top-level directory
    too, but those WALKERS keeps out with a reason."""
    root, crate = root.resolve(), crate.resolve()
    dirs, files = inputs(crate, root)
    rel = crate.relative_to(root).as_posix()
    kept = {top for c, top in walkers(root) if c == rel}
    for p in _read_at_run(crate, root)[1]:
        if p in walked(crate, root) and p.name in kept:
            continue
        (files if p.is_file() else dirs).add(p)
    return dirs, files


def stale_walkers(root):
    """Each line of WALKERS that keeps nothing out: its crate walks that
    directory no more, or the line gives no reason."""
    root = root.resolve()
    out = []
    for (crate, top), why in sorted(walkers(root).items()):
        walks = (root / crate).is_dir() and (root / top) in walked(root / crate, root)
        if not walks:
            out.append(f"{WALKERS}: {crate} walks {top}/ no more, so its line goes")
        elif not why.strip():
            out.append(f"{WALKERS}: {crate} {top} gives no reason")
    return out
