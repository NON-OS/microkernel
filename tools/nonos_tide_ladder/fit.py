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
"""The class lines of the gate from the serial log of each class, as a table."""
"""B7 boot: a 32 GB machine whose disk carries only Qwen3-30B-A3B and
its fitted file (`tide-fit <file> 4096 8 16`, named tide-fitted-<digest>),
so the class pass of the gate stops at its first member, which the disk does
not carry, and the fit pass (`[TIDE-FIT]`, the gate_fit.rs of capsule_tide)
times the model whole and fitted. The boot ends at "[TIDE-FIT] done"."""

import os
import re

from .plan import argv as class_argv

NAME = "32g-fit"
MEMORY = "32768M"
# (name, free_mib, agents, members) as table.classes() gives a class.
CLASS = (NAME, 27500, 0, [("qwen3-30b-a3b", "reviewer", "streamed")])
DONE = "[TIDE-FIT] done"

LINE = re.compile(r"\[TIDE-FIT\] (\S+) fitted to (\d+) MiB: full (\S+) tokens/s, (\d+) MiB read a "
                  r"wave; fitted (\S+) tokens/s, (\d+) MiB read a wave; (the same|different) tokens")


def argv(fitted, pinned, set_files, models_dir, image, serial, smp, timeout, cls=CLASS,
         memory=MEMORY):
    """nonos-qemu arguments: the class argv at 32 GB, or `cls` at
    `memory`, the fitted file laid beside the model, the boot ended at DONE."""
    if not os.path.basename(fitted).startswith("tide-fitted-"):
        raise ValueError(f"{fitted}: tide-fit names its file tide-fitted-<digest>")
    args = class_argv(cls, pinned, set_files, models_dir, image, serial, smp, timeout,
                      memory=memory)
    args[-1] = re.escape(DONE)
    return args + ["--with", os.path.abspath(fitted)]


def fits(serial_text):
    """[(tier, budget_mib, full_rate, full_mib, fitted_rate, fitted_mib, same)]."""
    return [(m[1], int(m[2]), m[3], int(m[4]), m[5], int(m[6]), m[7] == "the same")
            for m in LINE.finditer(serial_text)]


def fit_table(serial_text):
    """The fit pass as a markdown table, or what the gate said instead."""
    rows = fits(serial_text)
    if not rows:
        said = [line for line in serial_text.splitlines() if "[TIDE-FIT]" in line]
        return "B7: " + ("; ".join(said) or "no [TIDE-FIT] line") + "\n"
    out = ["| Model | Fit | Decode tokens/s (full / fitted) | Read a wave MiB (full / fitted) "
           "| Tokens |", "|---|---|---|---|---|"]
    for tier, budget, fr, fm, tr, tm, same in rows:
        out.append(f"| {tier} | {budget} MiB | {fr} / {tr} | {fm} / {tm} "
                   f"| {'the same' if same else 'different'} |")
    return "\n".join(out) + "\n"


def run(a, pinned, set_files, boot):
    """Boots B7 once, writes OUT/32g-fit/serial.log and OUT/fit.md, and
    returns the table. `boot` is the ladder (name, args, serial)."""
    if not os.path.isfile(a.fit):
        raise SystemExit(f"nonos_tide_ladder: {a.fit}: no such fitted file")
    out = os.path.join(a.out, NAME)
    os.makedirs(out, exist_ok=True)
    serial = os.path.join(out, "serial.log")
    args = argv(a.fit, pinned, set_files, a.models, a.image, serial, a.smp, a.timeout)
    rc, text = boot(NAME, args, serial)
    table = fit_table(text) + f"\nrc {rc}, fitted file {os.path.basename(a.fit)}\n"
    with open(os.path.join(a.out, "fit.md"), "w") as f:
        f.write(table)
    return table
