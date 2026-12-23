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
"""The machine a figure belongs to, and where the trees are."""

import os
import platform
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent


def cpu():
    """The processor model, and whether it runs under a hypervisor."""
    try:
        info = Path("/proc/cpuinfo").read_text()
    except OSError:
        return platform.processor() or "unknown processor"
    model = next((ln.split(":", 1)[1].strip() for ln in info.splitlines()
                  if ln.startswith(("model name", "Model"))), "unknown processor")
    flags = next((ln for ln in info.splitlines() if ln.startswith(("flags", "Features"))), "")
    under = "under a hypervisor" if " hypervisor" in flags else "no hypervisor flag"
    return f"{model}, {under}"


def commit():
    """The commit of the tree the bench runs from, or why there is none."""
    r = subprocess.run(["git", "rev-parse", "HEAD"], cwd=ROOT, capture_output=True, text=True)
    return r.stdout.strip() or "no git commit"


def machine():
    """System, CPU, cores, memory and commit, as one line."""
    mem = ""
    if hasattr(os, "sysconf") and "SC_PHYS_PAGES" in os.sysconf_names:
        mem = f", {os.sysconf('SC_PHYS_PAGES') * os.sysconf('SC_PAGE_SIZE') >> 30} GiB"
    return (f"{platform.system()} {platform.machine()}, {cpu()}, {os.cpu_count()} cores{mem}, "
            f"commit {commit()}")
