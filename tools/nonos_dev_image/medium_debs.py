# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The Debian packages a catalogue content pins, laid beside it on the
install medium, each by the last part of its pool file, so the Linux
personality installs the content and its closure from the stick with no
mirror (userland/capsule_linux/src/linux/install/stick.rs). Each comes
from the recipe's dated pool once, held to the sha256 its recipe pins, and
is kept in CACHE for later builds; the personality holds it to the same
sha256 again when it installs it."""

import json
import os
import shutil
import sys
import urllib.request
from pathlib import Path

CATALOGUE = "userland/capsule_market/linux-catalogue.json"
# Where tools/nonos-source-asset keeps the same files.
CACHE = "target/source-asset-cache/debs"


def pins(root, packages):
    """[(pool, (name, version, pool file, sha256))] of every recipe among
    `packages` that pins a Debian closure, each sha256 once; ValueError
    when two packages would lie under one name on the medium."""
    sys.path.insert(0, str(Path(root) / "tools"))
    from nonos_market_catalogue import asset_needs
    apps = json.loads((Path(root) / CATALOGUE).read_text())["apps"]
    out, named = [], {}
    for r in apps:
        if r.get("kind") != "source" or r.get("package") not in packages or "debs" not in r:
            continue
        for p in asset_needs.parse(r["debs"]):
            name = p[2].rsplit("/", 1)[-1]
            if named.setdefault(name, p[3]) != p[3]:
                raise ValueError(f"{name}: two pinned packages have this name on the medium")
            if p[3] not in {q[1][3] for q in out}:
                out.append((r["pool"], p))
    return out


def get(url):
    with urllib.request.urlopen(url, timeout=600) as r:
        return r.read()


def unhad(root, packages, cache=CACHE, fetch=get):
    """{package: why} for each of `packages` whose pinned Debian closure can
    not be had at its pins, the first package that could not be named; each
    that can is fetched into `cache`, so lay() then finds it there."""
    sys.path.insert(0, str(Path(root) / "tools"))
    from nonos_market_catalogue import asset_debs
    kept, out = Path(root) / cache, {}
    for package in packages:
        try:
            want = pins(root, [package])
            for pool, p in want:
                asset_debs.fetched([p], pool, kept, fetch)
        except ValueError as why:
            out[package] = str(why)
    return out


def lay(root, packages, tree, cache=CACHE, fetch=get):
    """Each pinned package of `packages` into `tree`, named as on the
    medium; [] or the lines naming what could not be had. Nothing in
    `tree` is a file that does not hold its pin."""
    sys.path.insert(0, str(Path(root) / "tools"))
    from nonos_market_catalogue import asset_debs
    try:
        want = pins(root, packages)
    except ValueError as why:
        return [str(why)]
    kept = Path(root) / cache
    bad = []
    for pool, p in want:
        try:
            asset_debs.fetched([p], pool, kept, fetch)
        except ValueError as why:
            bad.append(str(why))
            continue
        at = Path(tree) / p[2].rsplit("/", 1)[-1]
        at.unlink(missing_ok=True)
        try:
            os.link(kept / f"{p[3]}.deb", at)
        except OSError:
            shutil.copyfile(kept / f"{p[3]}.deb", at)
    return bad
