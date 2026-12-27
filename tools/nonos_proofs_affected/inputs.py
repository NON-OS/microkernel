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
    """(dirs, files): what `crate` compiles or reads, inside `root`. Neither
    the root nor a whole top-level directory that is not a crate is one: a
    test that joins names to them at run time (the ROOT of service_owner,
    tpm_enroll_proofs' tools/) reads what no scan can name, and the nightly
    run of every crate covers it."""
    root = root.resolve()
    dirs, files, todo = set(), set(), [crate.resolve()]
    while todo:
        p = todo.pop()
        if p == root or p in dirs or p in files or not p.exists():
            continue
        if p.parent == root and p.is_dir() and not (p / "Cargo.toml").exists():
            continue
        (dirs if p.is_dir() else files).add(p)
        todo += _edges(p)
    return {d for d in dirs if d.is_relative_to(root)}, {f for f in files if f.is_relative_to(root)}
