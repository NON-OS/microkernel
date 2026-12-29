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
"""The rows walked on two machines and the SimpleX rig
(tools/nonos_test_image/pairs.toml, tools/nonos-drive-pairs): each is a
walk of tools/nonos-drive-pair, held to its bound of seconds, and its
record says how it ended and what each machine said last.

A pair row: id, steps (a pair walk, nonos_drive/pair.py), seconds (its
bound: past it the walk is ended and the row fails by that name), machine
(the arguments of nonos-qemu for a side that keeps no disk) and kept (the
sides whose disk the installer writes first, which boot from it and which
a restart step starts again)."""

import re
import tomllib
from dataclasses import dataclass
from pathlib import Path

REGISTRY = "tools/nonos_test_image/pairs.toml"
# The lines of each machine its record keeps, the last it said.
TAIL = 12
# The line in which nonos-drive-pair says how long the rig over Tor took
# to come up (nonos_smp_rig/onion.py times()).
RIG = re.compile(r"the rig over Tor: bootstrap ([\d.]+) s, descriptor ([\d.]+) s, first connection ([\d.]+) s")


@dataclass(frozen=True)
class Pair:
    id: str
    steps: str
    seconds: int
    machine: tuple
    kept: tuple


def load(text):
    """The pair rows of `text`; ValueError naming the first that is wrong."""
    try:
        reg = tomllib.loads(text)
    except tomllib.TOMLDecodeError as e:
        raise ValueError(f"{REGISTRY}: {e}") from None
    out, seen = [], set()
    for n, p in enumerate(reg.get("pair", []), 1):
        where = f"{REGISTRY}: pair {n}"
        unknown = set(p) - {"id", "steps", "seconds", "machine", "kept"}
        if unknown:
            raise ValueError(f"{where}: no such key {sorted(unknown)[0]!r}")
        pid, steps, secs = p.get("id"), p.get("steps"), p.get("seconds")
        if not isinstance(pid, str) or not pid or pid in seen:
            raise ValueError(f"{where}: an id of its own is needed")
        if not isinstance(steps, str) or not steps.endswith(".steps"):
            raise ValueError(f"{where} ({pid}): steps names a .steps file")
        if not isinstance(secs, int) or isinstance(secs, bool) or secs <= 0:
            raise ValueError(f"{where} ({pid}): seconds is its bound, a whole number above 0")
        machine, kept = p.get("machine", []), p.get("kept", [])
        if not isinstance(machine, list) or not all(isinstance(a, str) for a in machine):
            raise ValueError(f"{where} ({pid}): machine is a list of nonos-qemu arguments")
        if not isinstance(kept, list) or any(k not in ("a", "b") for k in kept) or len(set(kept)) != len(kept):
            raise ValueError(f"{where} ({pid}): kept names sides a and b, each at most once")
        seen.add(pid)
        out.append(Pair(pid, steps, secs, tuple(machine), tuple(kept)))
    return out


def command(pair, image, out):
    """The walk of `pair` by tools/nonos-drive-pair, into `out`."""
    argv = ["python3", "tools/nonos-drive-pair", "--image", image, "--out", str(out), "--steps", pair.steps]
    for arg in pair.machine:
        # One word: argparse takes a value that starts with a dash no other way.
        argv.append(f"--qemu-arg={arg}")
    for side in pair.kept:
        argv += ["--kept", side]
    return argv


def tail(path, n=TAIL):
    """The last `n` lines of a log, its control bytes left out; [] for none."""
    try:
        text = Path(path).read_bytes().decode("utf-8", "replace")
    except OSError:
        return []
    lines = ["".join(c for c in line if c.isprintable()) for line in text.splitlines()]
    return [line for line in lines if line.strip()][-n:]


def why(said):
    """The reason nonos-drive-pair gave on its last line of its own."""
    mine = [line for line in said.splitlines() if line.startswith("nonos-drive-pair: ")]
    return mine[-1][len("nonos-drive-pair: "):] if mine else "nonos-drive-pair said nothing of how it ended"


def rig_seconds(said):
    """How long each part of the rig took, from what the walk printed; None
    when it never came up."""
    m = RIG.search(said)
    return dict(zip(("bootstrap", "descriptor", "first"), map(float, m.groups()))) if m else None


def walk_one(pair, root, image, out, call, clock):
    """The record of one pair row. `call(argv, cwd, secs)` gives (status,
    what it printed), or raises TimeoutError past `secs`."""
    folder = Path(out) / pair.id
    folder.mkdir(parents=True, exist_ok=True)
    began = clock.time()
    rec = {"row": pair.id, "steps": pair.steps, "bound": pair.seconds, "kept": list(pair.kept)}
    if not (Path(root) / pair.steps).is_file():
        rec.update(status="fail", seconds=0.0,
                   reason=f"its steps file {pair.steps} is not there: the pair walk is not written yet")
        return rec
    try:
        status, said = call(command(pair, image, folder), root, pair.seconds)
        (folder / "walk.log").write_text(said)
        ok = status == 0
        reason = "" if ok else why(said)
        rec["rig"] = rig_seconds(said)
    except TimeoutError as e:
        (folder / "walk.log").write_text(str(e))
        rec["rig"] = rig_seconds(str(e))
        ok, reason = False, f"it passed its bound of {pair.seconds} s and was ended"
    rec.update(status="pass" if ok else "fail", seconds=round(clock.time() - began, 3), reason=reason)
    rec["sides"] = {side: {"serial": tail(log), "logs": sorted(p.name for p in (folder / side).glob("*.log"))}
                    for side in "ab" for log in [newest(folder / side)]}
    return rec


def newest(side_folder):
    """The log of the last boot of a side: serial-N.log past a restart."""
    logs = sorted(Path(side_folder).glob("serial*.log"), key=lambda p: (len(p.name), p.name))
    return logs[-1] if logs else Path(side_folder) / "serial.log"


def table(records):
    """The results as a markdown table, a row a pair."""
    out = ["| pair | result | seconds | bound | why |", "|---|---|---|---|---|"]
    for r in records:
        out.append(f"| {r['row']} | {r['status']} | {r['seconds']} | {r['bound']} | {r.get('reason', '')} |")
    return "\n".join(out) + "\n"
