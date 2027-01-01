# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""One boot for each test, driven by its script (nonos_boot_walk/walk.py)."""

import shutil
import time

from nonos_boot_walk import walk

from . import scripts

LOG = "serial.log"
KEPT_LOG = "serial.txt"
STUCK = "stuck.txt"


def machine(package_drive):
    """The machine of a test: that of the boot walk, and the packages drive."""
    return (*walk.MACHINE, *(("--package-drive", str(package_drive)) if package_drive else ()))


def why(folder):
    """Where a test stopped: the first line of its stuck.txt."""
    path = folder / STUCK
    lines = path.read_text(errors="replace").splitlines() if path.exists() else []
    return lines[0] if lines else "the machine stopped before the script ended"


def one(script, image, package_drive, out, boot=walk.boot, clock=time.time):
    """Run `script` on a boot of its own; what it came to, as a record row."""
    row = {"name": script.name, "shows": script.shows, "state": "skipped", "seconds": 0,
           "why": "", "pictures": []}
    if "packages" in script.needs and not package_drive:
        return dict(row, why="needs the packages drive")
    folder, state = out / script.name, out / script.name / "state"
    state.mkdir(parents=True)
    began = clock()
    try:
        ok, _, _ = boot(image, state, folder, ((scripts.PRELUDE, 1), (script.path, 1)),
                        machine=machine(package_drive))
    finally:
        shutil.rmtree(state, ignore_errors=True)
    if (folder / LOG).exists():
        (folder / LOG).rename(folder / KEPT_LOG)
    shots = sorted(folder.glob("*.png"), key=lambda p: (p.stat().st_mtime_ns, p.name))
    return dict(row, state="pass" if ok else "FAIL", seconds=round(clock() - began),
                why="" if ok else why(folder), pictures=[p.name for p in shots])


def every(picked, image, package_drive, out, **given):
    out.mkdir(parents=True)
    return [one(s, image, package_drive, out, **given) for s in picked]
