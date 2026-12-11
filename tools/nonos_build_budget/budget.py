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
"""The build budget: phases, each a command measured by measure.run, and the
limits a record is held to.

A budget file (budget.json beside this) names, per phase, the commands run
first and not measured (`prepare`), the measured command (`run`), and for an
incremental phase the file whose content is changed before it (`touch`):
one line is added, as a one-file edit would, and the file is put back
afterwards whatever happened. `{key}` in a command is the value the caller
passed for key (the store, the checkout); `disk` names the paths whose
filesystems' growth is the disk use of the phase. `limits` gives each phase
most seconds, most peak GiB and most disk GB."""

import json
import subprocess

from . import measure

GIB = 1 << 30
PHASES = ("clean", "warm", "incremental")


def fill(cmd, values):
    return [part.format(**values) for part in cmd]


def run_phase(phase, values, cores, mem_cap, runner=measure.run, sh=subprocess.run):
    """The record of one phase: what measure.run says, with its name."""
    for cmd in phase.get("prepare", []):
        sh(fill(cmd, values), check=True)
    touched = phase.get("touch")
    if touched:
        touched = touched.format(**values)
        with open(touched, "rb") as f:
            before = f.read()
        with open(touched, "ab") as f:
            f.write(b"\n// build-budget: a one-line change\n")
    try:
        disk = fill(phase.get("disk", []), values)
        return runner(fill(phase["run"], values), cores=cores, mem_cap=mem_cap, disk=disk)
    finally:
        if touched:
            with open(touched, "wb") as f:
                f.write(before)


def judge(record, limits):
    """Each way the record passes its limits, as a line; none when within."""
    out = []
    for name in PHASES:
        got, most = record.get(name), limits.get(name)
        if most is None:
            continue
        if got is None:
            out.append(f"{name}: not measured")
            continue
        if got["returncode"] != 0 or got.get("over_memory"):
            why = "ran out of memory" if got.get("over_memory") else f"exited {got['returncode']}"
            out.append(f"{name}: the build {why}")
        if got["seconds"] > most["seconds"]:
            out.append(f"{name}: {got['seconds']} s, limit {most['seconds']} s")
        if got["peak_bytes"] > most["peak_gib"] * GIB:
            out.append(f"{name}: peak {got['peak_bytes'] / GIB:.2f} GiB, limit {most['peak_gib']} GiB")
        if "disk_gb" in most and got.get("disk_bytes", 0) > most["disk_gb"] * 10**9:
            out.append(f"{name}: disk {got['disk_bytes'] / 10**9:.1f} GB, limit {most['disk_gb']} GB")
    return out


def table(before, after):
    """Markdown: each phase time and peak, before and after."""
    rows = ["| phase | before | after |", "|---|---|---|"]

    def cell(r):
        if r is None:
            return "-"
        disk = f", {r['disk_bytes'] / 10**9:.1f} GB" if "disk_bytes" in r else ""
        return f"{r['seconds']} s, {r['peak_bytes'] / GIB:.2f} GiB{disk}"

    for name in PHASES:
        rows.append(f"| {name} | {cell(before.get(name))} | {cell(after.get(name))} |")
    return "\n".join(rows)


def load(path):
    with open(path) as f:
        return json.load(f)
