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
"""The boot of R4: a 16 GB machine whose disk carries the 70B planner and one
small pinned model for the launcher to lay beside it. The class pass stops
at the first member of the 16 GB class, which the disk does not carry; the R4
pass (the gate_r4.rs of capsule_tide) runs 32 agents on the 70B streamed, then
one session alone, and ends at "[TIDE-R4] done". llama.cpp runs beside it
on the same file, cap and threads."""

import os
import re

from .plan import argv as class_argv
from .speed import speed_table
from .summary import table
from .table import BOOTS

NAME = "16g-r4"
MEMORY = BOOTS[NAME]
PLANNER = ("r1-llama-70b", "planner", "streamed")
# (name, free_mib, agents, members) as table.classes() gives a class: the
# planner for llama.cpp, and coder-1.5b laid only because the launcher
# lays a pinned model beside every file it is given.
CLASS = (NAME, 12800, 32, [PLANNER])
BOOTED = (NAME, 12800, 32, [("coder-1.5b", "all", "held"), PLANNER])
DONE = "[TIDE-R4] done"


def argv(pinned, set_files, models_dir, image, serial, smp, timeout):
    """the arguments of nonos-qemu: 16 GB, the file of the planner, the data disk
    read past the page cache of the host, ended at DONE."""
    args = class_argv(BOOTED, pinned, set_files, models_dir, image, serial, smp, timeout,
                      memory=MEMORY)
    args[-1] = re.escape(DONE)
    # The model is read from the drive, not from the page cache of the host,
    # which would hold model bytes beyond the 16 GB of the guest.
    return args + ["--data-cache", "none"]


def run(a, pinned, set_files, boot):
    """Boots R4 once, writes OUT/16g-r4/serial.log and OUT/r4.md (the
    agents' and the single session tables), and returns the text of r4.md."""
    out = os.path.join(a.out, NAME)
    os.makedirs(out, exist_ok=True)
    serial = os.path.join(out, "serial.log")
    args = argv(pinned, set_files, a.models, a.image, serial, a.smp, a.timeout)
    rc, text = boot(NAME, args, serial)
    said = [line for line in text.splitlines() if "[TIDE-R4]" in line]
    found = [(NAME, MEMORY, rc, text)]
    report = (table(found) + "\n" + speed_table(found) + "\n" + "\n".join(said) + "\n"
              + f"\nNONOS guest: {MEMORY} RAM, data disk cache=none (O_DIRECT).\n")
    with open(os.path.join(a.out, "r4.md"), "w") as f:
        f.write(report)
    return report
