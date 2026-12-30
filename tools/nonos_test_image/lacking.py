# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The app images a row installs from the stick that could not be had at
their pins. The test image is built without them, and the stamp names
each with its reason: the package, the version it is pinned at, and how
its pins stand against what Alpine serves today. tools/nonos-drive-rows
and tools/nonos-drive-pairs then say every row that installs one as not
run with that reason, boot nothing for it, and end red; every other row
walks. A catalogue content keeps the same rule: a content tar, or a
Debian package of its pinned closure, that can not be had holds its rows
back the same way."""

import json
from pathlib import Path

from nonos_dev_image import medium

# Where the folder keeps the Alpine indexes read to say what Alpine has now.
INDEXES = "target/mirror/.drift"


def held_back(root, wanted, unhad=None):
    """{package: why} for each of `wanted` whose files in the folder do not
    hold their pins, or whose pinned Debian closure could not be had
    (`unhad`, {package: why}); the first why of each."""
    out = {}
    for f, why in medium.problems(root, listings=wanted):
        out.setdefault(f.package, f"{medium.FOLDER}/linux/{f.name}: {why}")
    for p, why in sorted((unhad or {}).items()):
        if p in wanted:
            out.setdefault(p, why)
    return out


def pinned_of(root, package):
    """The version `package` is pinned at: its image entry's, else the
    release of the asset the sources lock pins, else that lock's BLAKE3."""
    root = Path(root)
    from nonos_mirror_folder import pins
    at = root / pins.IMAGES / f"linux.nonos-image-{package}.json"
    if at.is_file():
        return json.loads(at.read_text())["version"]
    lock = json.loads((root / pins.LOCK).read_text())["sources"].get(package) or {}
    asset = lock.get("asset", "")
    if "/download/" in asset:
        return asset.split("/download/", 1)[1].split("/", 1)[0]
    return lock.get("B", "unpinned")[:16]


def reasons(root, held, alpine):
    """{package: what a row that installs it reads}: `held` is held_back(...),
    `alpine` {package: how its pins stand today} (drift.against_today)."""
    out = {}
    for p, why in sorted(held.items()):
        line = f"app image {p} not had at its pin {pinned_of(root, p)}: {why}"
        out[p] = line + (f"; {alpine[p]}" if p in alpine else "")
    return out


def not_run(rows, said):
    """{row id: reason} for each of `rows` that installs a package of
    `said` (reasons(...)), every such package of it named."""
    out = {}
    for r in rows:
        miss = [p for p in r.images if p in said]
        if miss:
            out[r.id] = "not run: " + "; ".join(said[p] for p in miss)
    return out


def made(wanted, held):
    """The packages of `wanted` the image carries: those not held back."""
    return [p for p in wanted if p not in held]


def records(rows, record):
    """The rows of `rows` the stamp `record` holds back, as results records
    (not run, with the stamp's reason), and the rows left to walk."""
    back = record.get("rows_not_run") or {}
    said = [{"row": r.id, "status": "not run", "reason": back[r.id], "group": "not-made", "boot": ""}
            for r in rows if r.id in back]
    return said, [r for r in rows if r.id not in back]
