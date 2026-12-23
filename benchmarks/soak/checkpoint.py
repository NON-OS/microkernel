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
"""A soak in pieces: a runner that cannot hold one job for 24 hours runs
it as pieces of a few hours each, and the guest goes on between them as if
it had never stopped. At the end of a piece the guest is paused and its
whole state, memory and devices, is written to a file through QEMU
migration; the next piece starts QEMU taking that file in and resumes the
guest where it was, so its uptime, its programs and the soak load go on.
What the pieces have run so far is kept beside it in soak.json."""

import hashlib
import json
import time
from pathlib import Path

STATE, VM = "soak.json", "vm.state"


def load(out):
    """What the earlier pieces ran, or None before the first."""
    path = Path(out) / STATE
    return json.loads(path.read_text()) if path.exists() else None


def save(out, done):
    (Path(out) / STATE).write_text(json.dumps(done, indent=1) + "\n")


def plan(done, total, piece):
    """(hours this piece runs, whether it ends the soak); a soak an earlier
    piece failed or finished is refused, never begun again."""
    if done and done.get("failed"):
        raise SystemExit(f"soak: an earlier piece failed: {done['failed']}")
    left = total - (done["hours"] if done else 0.0)
    if left <= 0:
        raise SystemExit(f"soak: the {total} hours are already run")
    return (left, True) if left <= piece else (piece, False)


def incoming(out):
    """The QEMU arguments that take the guest in from the last piece."""
    return ["-incoming", f"exec:cat {Path(out) / VM}"]


def resume(q, wait=600, clock=time.monotonic, sleep=time.sleep):
    """Wait for the state to come in, then let the guest run."""
    end = clock() + wait
    while clock() < end:
        status = q.cmd("query-status").get("return", {}).get("status")
        migrated = q.cmd("query-migrate").get("return", {}).get("status") in (None, "completed")
        if status in ("paused", "prelaunch", "postmigrate") and migrated:
            q.cmd("cont")
            return
        if status == "running":
            return
        sleep(1)
    raise SystemExit("soak: the guest state did not come in")


def suspend(q, out, wait=600, clock=time.monotonic, sleep=time.sleep):
    """Pause the guest and write its state for the next piece; a device
    that cannot be migrated stops the soak here, with the reason QEMU gives."""
    q.cmd("stop")
    reply = q.cmd("migrate", uri=f"exec:cat > {Path(out) / VM}")
    if "error" in reply:
        raise SystemExit(f"soak: QEMU will not save the guest: {reply['error'].get('desc', reply['error'])}")
    end = clock() + wait
    while clock() < end:
        got = q.cmd("query-migrate").get("return", {})
        if got.get("status") == "completed":
            return
        if got.get("status") == "failed":
            raise SystemExit(f"soak: saving the guest failed: {got.get('error-desc', 'no reason given')}")
        sleep(1)
    raise SystemExit("soak: saving the guest did not finish")


def sha256(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for block in iter(lambda: f.read(1 << 20), b""):
            h.update(block)
    return h.hexdigest()
