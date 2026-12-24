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
"""The second build of every derivation an image is made from.

A second `nix build` of an image does no work: every output is already in
the store under its input hash, so a build made twice that way compares
the seal with itself and the kernel, the loader and each capsule with
their own first copy. Here every derivation of the image that this
machine built, or fetched from a cache other than the public one, is
built again with `nix-store --realise --check`: Nix builds it a second
time from the same inputs and fails when an output differs, keeping the
second copy beside the first (`--keep-failed`) so each file that
differs can be named.

The walk starts at the image and stops at fixed-output derivations, whose
hash Nix already checks, and at outputs the public cache signed, which
nixpkgs built: the toolchains are the same store paths in both builds
and are not this tree's to reproduce."""

import hashlib
import json
import os
import re
import struct

STORE = "/nix/store"
# The signature of the public binary cache, on what nixpkgs builds.
PUBLIC = "cache.nixos.org-1:"
DIFFERS = re.compile(r"output '(/nix/store/[^']+)' differs from '(/nix/store/[^']+)'")
# The pack of tools/nonos_ruby/pack.py, the format of every NONOS-TOOLS pack.
PACK = b"NRTPACK1"


def absolute(path):
    return path if path.startswith("/") else f"{STORE}/{path}"


def graph(raw):
    """{drv: (name, outputs, fixed, inputs)} from `nix derivation show -r`,
    either the flat map of older Nix or the versioned one with base names."""
    drvs = raw.get("derivations", raw) if isinstance(raw.get("version"), int) else raw
    out = {}
    for drv, d in drvs.items():
        outs = d.get("outputs", {})
        fixed = any(o.get("hash") or o.get("method") or o.get("hashAlgo") for o in outs.values())
        paths = tuple(absolute(o["path"]) for o in outs.values() if o.get("path"))
        inputs = d.get("inputs", {}).get("drvs", d.get("inputDrvs", {}))
        out[absolute(drv)] = (d.get("name", ""), paths, fixed, tuple(absolute(i) for i in inputs))
    return out


def public(info):
    """True when the public cache signed this path's entry."""
    return info is not None and any(s.startswith(PUBLIC) for s in info.get("signatures", ()))


def plan(g, roots, local, upstream):
    """(drvs to build again, drvs to build first): every derivation from
    `roots` down to a fixed output or a publicly signed one. `local` maps an
    output to its store entry or None; `upstream(paths)` answers the same
    for the public cache, asked only of paths this store does not hold."""
    seen, check, level = set(), [], [absolute(r) for r in roots]
    while level:
        level = [d for d in dict.fromkeys(level) if d in g and d not in seen]
        seen.update(level)
        absent = sorted({o for d in level if not g[d][2] for o in g[d][1] if local.get(o) is None})
        held = {o for o, info in (upstream(absent) if absent else {}).items() if info is not None}
        below = []
        for drv in level:
            _, outs, fixed, inputs = g[drv]
            if fixed or (outs and all(public(local.get(o)) or o in held for o in outs)):
                continue
            check.append(drv)
            below.extend(inputs)
        level = below
    first = sorted(d for d in check if any(local.get(o) is None for o in g[d][1]))
    return sorted(check), first


def differing(stderr):
    """[(output, second copy)] for each output Nix found different."""
    return DIFFERS.findall(stderr)


def files(top):
    """{relative path: sha256 or the link target}, for a file or a tree."""
    def one(p):
        if os.path.islink(p):
            return "-> " + os.readlink(p)
        h = hashlib.sha256()
        with open(p, "rb") as f:
            while block := f.read(1 << 20):
                h.update(block)
        return h.hexdigest()
    if not os.path.isdir(top) or os.path.islink(top):
        return {".": one(top)}
    out = {}
    for d, _, names in os.walk(top):
        for n in names:
            p = os.path.join(d, n)
            out[os.path.relpath(p, top)] = one(p)
    return out


def named(first, second):
    """A line for each file that differs between two copies of an output."""
    a, b = files(first), files(second)
    lines = []
    for rel in sorted(set(a) | set(b)):
        if rel not in b:
            lines.append(f"{rel}: only in the first build")
        elif rel not in a:
            lines.append(f"{rel}: only in the second build")
        elif a[rel] != b[rel]:
            lines.append(f"{rel}: differs")
            if rel.endswith(".pack"):
                lines += [f"  {line}" for line in inside(os.path.join(first, rel), os.path.join(second, rel))]
    return lines


def packs(store_json):
    """The slug of each upstream build a NONOS-TOOLS pack comes from: every
    entry of tools/nix/store.json laid under /toolchains/, in order."""
    with open(store_json) as f:
        groups = json.load(f)
    out = []
    for entries in groups.values():
        for e in entries:
            if e["path"].startswith("/toolchains/"):
                m = re.fullmatch(r"target/upstream-([^/]+)/.+", e["file"])
                if not m:
                    raise ValueError(f"{e['path']} comes from no upstream build: {e['file']}")
                out.append(m.group(1))
    return sorted(set(out))


def members(path):
    """{name: sha256} of each file in a pack, or None when `path` is no
    whole pack."""
    with open(path, "rb") as f:
        raw = f.read()
    if not raw.startswith(PACK):
        return None
    out, at = {}, len(PACK)
    while at + 4 <= len(raw):
        (n,) = struct.unpack_from("<I", raw, at)
        at += 4
        if n == 0:
            return out if at == len(raw) else None
        name, at = raw[at:at + n].decode("utf-8", "replace"), at + n
        if at + 4 > len(raw):
            return None
        (size,) = struct.unpack_from("<I", raw, at)
        at += 4
        if at + size > len(raw):
            return None
        out[name] = hashlib.sha256(raw[at:at + size]).hexdigest()
        at += size
    return None


def inside(first, second):
    """A line for each file that differs between two packs; [] when either
    is no pack."""
    a, b = members(first), members(second)
    if a is None or b is None:
        return []
    lines = []
    for name in sorted(set(a) | set(b)):
        if name not in b:
            lines.append(f"{name}: only in the first pack")
        elif name not in a:
            lines.append(f"{name}: only in the second pack")
        elif a[name] != b[name]:
            lines.append(f"{name}: differs")
    if not lines and list(a) != list(b):
        lines.append("the same files in another order")
    return lines

