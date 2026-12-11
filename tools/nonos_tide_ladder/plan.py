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
"""The boot of one class: the arguments of the launcher, its models laid, and the
line that ends it."""

import os
import re

from .table import MEMORY


def expect(name, members):
    """The gate line after which the class is done: written once its timed
    runs end, finished or failed. `members` is unused, kept so every class
    is asked the same way."""
    del members
    return f"[TIDE-GATE] class {name}: timed runs done"


def missing(members, pinned, files, models_dir):
    """The unpinned files the class needs that DIR lacks at their length."""
    out = []
    for tier, _, _ in members:
        if tier in pinned:
            continue
        for name, size in files.get(tier, [("<no such tier>", 0)]):
            path = os.path.join(models_dir, name)
            if not os.path.isfile(path) or os.path.getsize(path) != size:
                out.append(path)
    return out


def argv(cls, pinned, files, models_dir, image, serial, smp, timeout, memory=None):
    """the arguments of nonos-qemu for the class: a fresh data disk with its set,
    at the memory of the class unless `memory` names another."""
    name, _, _, members = cls
    tiers = [t for t, _, _ in members]
    laid = [t for t in tiers if t in pinned]
    if not laid:
        raise ValueError(f"class {name}: --with needs one pinned member to lay beside")
    args = ["--image", image, "--tpm", "--fresh"]
    for t in laid:
        args += ["--model", t]
    for t in tiers:
        if t not in pinned:
            args += [x for f, _ in files[t] for x in ("--with", os.path.join(models_dir, f))]
    return args + ["--mem", memory or MEMORY[name], "--smp", str(smp), "--net", "off", "--headless",
                   "--lane", "data=nvme", "--lane", "iommu=intel", "--serial", serial,
                   "--timeout", str(timeout), "--expect", re.escape(expect(name, members))]
