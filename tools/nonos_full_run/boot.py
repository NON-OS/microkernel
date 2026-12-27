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
"""One boot stage of a full run, in a process of its own so the run can end
it, QEMU with it, at its limit: the machine of stages.py started headless
by nonos-drive's runner on its state folder, its blocks of steps taken, and
the verdict written to verdict.json beside the serial log and the pictures."""

import json
import shutil
import sys
from pathlib import Path

from . import stages as st

ROOT = st.ROOT
sys.path.insert(0, str(ROOT / "tools"))
sys.path.insert(0, str(ROOT / "userland/capsule_install/e2e"))


def walked(q, blocks, out, serial, run, k=1, slowed=None, say=print):
    """Take each block in turn: (the way there held, [(item, result)]). A
    block with no label that fails ends the walk; an item that fails is said
    and the next is taken. `run` takes one step (nonos_drive.step.run)."""
    got = []
    for block in blocks:
        failed = None
        for s in block.steps:
            if not run(q, slowed(s, k) if slowed else s, out, serial):
                failed = s
                break
        if not block.label:
            if failed:
                say(f"nonos-full-run: stopped at {failed}")
                return False, got
            continue
        got.append((block.label, "pass" if failed is None else f"fail at {failed}"))
        say(f"nonos-full-run: {block.label}: {got[-1][1]}")
    return True, got


def judged(boot, walked_ok, got, held_ok, serial_text, crashes):
    """(passed, why) of a boot once its steps are taken."""
    if not walked_ok:
        return False, "a step of the way there did not happen (stuck.txt)"
    bad = [name for name, res in got if res != "pass"]
    if bad:
        return False, f"{', '.join(bad)} failed"
    if boot.held and not held_ok:
        return False, "the guest did not power itself off"
    said = [line for line in boot.never if line in serial_text]
    if said:
        return False, f"the serial log says {said[0]}"
    crashed = crashes(serial_text)
    if crashed:
        return False, f"a crash on serial: {crashed[0]}"
    return True, ""


def run_stage(name, out, cores):
    """Boot for stage `name` in `out`/name; 0 when its verdict holds."""
    from nonos_boot_walk import walk
    from nonos_drive import machine as drive
    from nonos_drive.step import run
    from nonos_full_walk import crashes
    from qmp import Qmp

    boot = st.boot_of(name, cores)
    folder = Path(out) / name
    folder.mkdir(parents=True, exist_ok=True)
    state = Path(out) / boot.state
    if boot.fresh:
        shutil.rmtree(state, ignore_errors=True)
    elif not state.is_dir():
        return finish(folder, False, [], f"no {state}: run the stage install first (--from install)", boot)
    state.mkdir(parents=True, exist_ok=True)
    serial = folder / "serial.log"
    serial.write_text("")
    (state / "qmp.sock").unlink(missing_ok=True)
    k = walk.SLOW if walk.emulated() else 1
    qemu = drive.start(ROOT, str(ROOT / st.FULL_IMAGE), folder, serial, [*boot.machine, "--state", str(state)])
    ok, got, held = False, [], False
    try:
        q = Qmp(str(state / "qmp.sock"), wait=600)
        ok, got = walked(q, boot.blocks, folder, str(serial), run, k, walk.slowed)
        held = bool(ok and boot.held and walk.held(q, walk.OFF_SECS * k))
        q.quit()
    finally:
        drive.stop(qemu)
        if boot.fresh and boot.state != "disk":
            shutil.rmtree(state, ignore_errors=True)
    text = serial.read_text(errors="replace")
    passed, why = judged(boot, ok, got, held, text, crashes)
    return finish(folder, passed, got, why, boot)


def finish(folder, passed, got, why, boot):
    items = list(got) + [(n, f"absent: {why_absent}") for n, why_absent in boot.absent]
    (folder / "verdict.json").write_text(json.dumps({"passed": passed, "why": why, "items": items}, indent=1) + "\n")
    print(f"nonos-full-run: {'passed' if passed else 'failed'}" + (f": {why}" if why else ""), flush=True)
    return 0 if passed else 1
