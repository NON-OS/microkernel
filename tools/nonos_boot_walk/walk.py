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

from nonos_boot_walk import verdict  # noqa: E402
from nonos_drive import machine as drive  # noqa: E402
from nonos_drive.dump import FILE as STUCK  # noqa: E402
from nonos_drive.step import run  # noqa: E402
from nonos_drive.test_steps_files import steps  # noqa: E402
from nonos_qemu.machine import accel  # noqa: E402

HERE = Path(__file__).resolve().parent
FIRST, AGAIN = HERE / "first.steps", HERE / "again.steps"
TERMINAL, OFF = HERE / "terminal.steps", HERE / "off.steps"
# The agent run of make full, on coder-1.5b (profiles.py, profile_verdicts.agent_live).
AGENT = HERE / "agent-live.steps"
# The steps files each boot takes in order, each with how many times it may
# be taken before the walk stops there: the Terminal's again, as nothing on
# serial says its window came forward (terminal.steps).
STAGES = {FIRST: ((FIRST, 1), (TERMINAL, 4), (OFF, 1)), AGAIN: ((AGAIN, 1),)}
# Without KVM the guest is emulated: the boot smoke gives its boots three
# times the time there (ci-boot-smoke.yml, BOOT_TIMEOUT), and so does the walk
# to every wait of its steps.
SLOW = 3
# The machine of every boot of the CI boot smoke: no network, the Intel IOMMU;
# and held at power off (-action shutdown=pause), so a guest that powered
# itself off is told from one QEMU lost.
MACHINE = ("--stick", "--net", "off", "--lane", "iommu=intel", "--lane", "hold-at-off")
OFF_SECS = 300


def emulated():
    """Whether this machine runs the guest without a hypervisor (accel)."""
    return accel()[1].split(",")[0] not in ("kvm", "hvf")


def slowed(step, k):
    """`step` with each wait in it `k` times as long: the seconds a waiting
    step ends with, and those of a fixed wait."""
    kind, _, arg = step.partition(":")
    if kind in ("wait", "pause"):
        return f"{kind}:{float(arg) * k:g}"
    if kind in ("then", "until", "after", "none", "upto", "ends"):
        text, sep, secs = arg.rpartition(":")
        if sep and secs.isdigit():
            return f"{kind}:{text}:{int(secs) * k}"
    return step


def stuck(out, serial, step, key):
    """Put at the top of stuck.txt where the walk stopped: the step, the
    screen the serial log last named, the last key sent and the last serial
    line; the machine state nonos-drive saved, if it did, below them."""
    try:
        text = Path(serial).read_text(errors="replace")
    except OSError:
        text = ""
    lines = [l for l in text.splitlines() if l.strip()]
    head = [f"stopped at: {step}", f"screen: {verdict.screen(text) or 'none named yet'}",
            f"last key: {key or 'none sent yet'}", f"last serial line: {lines[-1] if lines else 'none'}"]
    for line in head:
        print(f"  {line}", flush=True)
    path = out / STUCK
    below = path.read_text(errors="replace") if path.exists() else ""
    path.write_text("\n".join(head) + "\n" + below)


def steps_of(stage):
    """The steps of a stage: a steps file, or the steps themselves."""
    return steps(stage) if isinstance(stage, Path) else list(stage)


def name_of(stage):
    """What a stage is called where the walk says it goes again."""
    return stage.name if isinstance(stage, Path) else "steps"


def walk(q, path, out, serial, k=1):
    """Every stage of `path` in order, each step's waits `k` times as long:
    STAGES for a steps file, or `path` itself, ((stage, tries), ...). False
    at the first step that did not happen, once its stage has been taken as
    often as it may, with stuck.txt saying where."""
    key = None
    stages = path if isinstance(path, tuple) else STAGES.get(path, ((path, 1),))
    for stage, tries in stages:
        for n in range(tries):
            failed = None
            for s in steps_of(stage):
                if s.partition(":")[0] in ("key", "type", "hold"):
                    key = s
                if not run(q, slowed(s, k), out, serial):
                    failed = s
                    break
            if failed is None:
                # What an earlier try left is not where the walk stopped.
                (out / STUCK).unlink(missing_ok=True)
                break
            if n + 1 < tries:
                print(f"  {name_of(stage)}: again, {n + 2} of {tries}", flush=True)
        if failed is not None:
            stuck(out, serial, failed, key)
            return False
    return True


def held(q, secs):
    """True once the guest powered itself off and QEMU holds it there."""
    end = time.time() + secs
    while time.time() < end:
        if q.cmd("query-status").get("return", {}).get("status") in ("shutdown", "paused"):
            return True
        time.sleep(1)
    return False


def boot(image, state, out, path, then=None, machine=MACHINE):
    """One boot of `image` in `state` on `machine`, driven by the steps of
    `path`, its log and pictures in `out`: (the steps all happened, what
    `then` found after them, the serial log)."""
    from qmp import Qmp
    out.mkdir(parents=True, exist_ok=True)
    serial = out / "serial.log"
    serial.write_text("")
    (state / "qmp.sock").unlink(missing_ok=True)
    qemu = drive.start(ROOT, str(image), out, serial, [*machine, "--state", str(state)])
    ok, found = False, False
    try:
        q = Qmp(str(state / "qmp.sock"), wait=600)
        ok = walk(q, path, out, str(serial), SLOW if emulated() else 1)
        found = bool(ok and then and then(q))
        q.quit()
    finally:
        drive.stop(qemu)
    return ok, found, serial.read_text(errors="replace")


def both(image, out):
    """The first boot from a fresh state folder, then the second from the stick
    it left: (first log, held off, second log). The state folder goes at the
    end, so the disk holds the image and one stick at most."""
    state = out / "state"
    shutil.rmtree(state, ignore_errors=True)
    state.mkdir(parents=True)
    try:
        off_secs = OFF_SECS * (SLOW if emulated() else 1)
        _, off, first = boot(image, state, out / "first", FIRST, lambda q: held(q, off_secs))
        again = ""
        if off:
            _, _, again = boot(state / "stick.img", state, out / "again", AGAIN)
        return first, off, again
    finally:
        shutil.rmtree(state, ignore_errors=True)
