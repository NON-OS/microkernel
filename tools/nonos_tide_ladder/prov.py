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
"""Where the figures of a ladder come from: the commit the image was built
from, the machine, the exact command and the time, written above
summary.md and compare.md so every number on them carries its source."""

import datetime
import os
import platform
import shlex
import subprocess


def commit(root):
    """The commit of the checkout, with "+dirty" when files differ from it."""
    run = lambda *a: subprocess.run(["git", *a], cwd=root, capture_output=True, text=True)
    head = run("rev-parse", "--short=12", "HEAD").stdout.strip() or "unknown"
    dirty = run("status", "--porcelain", "--untracked-files=no").stdout.strip()
    return head + ("+dirty" if dirty else "")


def machine(cpuinfo, meminfo, kernel, kvm):
    """The model of the CPU, its logical CPUs, the memory and the kernel, from
    the text of /proc; whether QEMU had KVM."""
    model = next((l.split(":", 1)[1].strip() for l in cpuinfo.splitlines()
                  if l.startswith("model name")), "unknown CPU")
    cpus = sum(1 for l in cpuinfo.splitlines() if l.startswith("processor"))
    kib = next((int(l.split()[1]) for l in meminfo.splitlines() if l.startswith("MemTotal:")), 0)
    accel = "KVM" if kvm else "no KVM (TCG)"
    return f"{model}, {cpus} logical CPUs, {kib / 1048576:.1f} GiB, Linux {kernel}, QEMU with {accel}"


def header(head, host, argv, when):
    return (f"Commit: {head}\n\nMachine: {host}\n\n"
            f"Command: `{shlex.join(argv)}`\n\nRun: {when}\n\n")


def here(root, argv, prog=("python3", "-m", "tools.nonos_tide_ladder")):
    """The header for this run on this host, its command `prog` and `argv`."""
    read = lambda p: open(p, errors="replace").read() if os.path.exists(p) else ""
    host = machine(read("/proc/cpuinfo"), read("/proc/meminfo"), platform.release(),
                   os.access("/dev/kvm", os.R_OK | os.W_OK))
    when = datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%d %H:%M UTC")
    return header(commit(root), host, [*prog, *argv], when)
