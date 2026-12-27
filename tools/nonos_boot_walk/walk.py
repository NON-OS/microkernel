# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The two boots of a walk, each from nonos-qemu on one state folder, so the
second has the stick, the TPM and the firmware variables the first left."""

import shutil
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
sys.path.insert(0, str(ROOT / "userland/capsule_install/e2e"))

from nonos_drive import machine  # noqa: E402
from nonos_drive.step import run  # noqa: E402
from nonos_drive.test_steps_files import steps  # noqa: E402

HERE = Path(__file__).resolve().parent
FIRST, LOGIN = HERE / "first.steps", HERE / "login.steps"
# The machine of every boot of the CI boot smoke: no network, the Intel IOMMU;
# and held at power off (-action shutdown=pause), so a guest that powered
# itself off is told from one QEMU lost.
MACHINE = ("--stick", "--net", "off", "--lane", "iommu=intel", "--lane", "hold-at-off")
OFF_SECS = 300


def walk(q, path, out, serial):
    """Every step of `path` in order; False at the first that did not happen."""
    return all(run(q, s, out, serial) for s in steps(path))


def held(q, secs):
    """True once the guest powered itself off and QEMU holds it there."""
    end = time.time() + secs
    while time.time() < end:
        if q.cmd("query-status").get("return", {}).get("status") in ("shutdown", "paused"):
            return True
        time.sleep(1)
    return False


def boot(image, state, out, path, then=None):
    """One boot of `image` in `state`, driven by the steps of `path`, its log
    and pictures in `out`: (the steps all happened, what `then` found after
    them, the serial log)."""
    from qmp import Qmp
    out.mkdir(parents=True, exist_ok=True)
    serial = out / "serial.log"
    serial.write_text("")
    (state / "qmp.sock").unlink(missing_ok=True)
    qemu = machine.start(ROOT, str(image), out, serial, [*MACHINE, "--state", str(state)])
    ok, found = False, False
    try:
        q = Qmp(str(state / "qmp.sock"), wait=600)
        ok = walk(q, path, out, str(serial))
        found = bool(ok and then and then(q))
        q.quit()
    finally:
        machine.stop(qemu)
    return ok, found, serial.read_text(errors="replace")


def both(image, out):
    """The first boot from a fresh state folder, then the second from the stick
    it left: (first log, held off, second log). The state folder goes at the
    end, so the disk holds the image and one stick at most."""
    state = out / "state"
    shutil.rmtree(state, ignore_errors=True)
    state.mkdir(parents=True)
    try:
        _, off, first = boot(image, state, out / "first", FIRST, lambda q: held(q, OFF_SECS))
        login = ""
        if off:
            _, _, login = boot(state / "stick.img", state, out / "login", LOGIN)
        return first, off, login
    finally:
        shutil.rmtree(state, ignore_errors=True)
