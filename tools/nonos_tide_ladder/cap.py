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
"""The memory cap llama-bench runs under: the memory of the class, held by a
user systemd scope (MemoryMax, swap off) where the machine has one, else
by RLIMIT_AS set in the child before it starts. MemoryMax caps what the
process holds in memory; RLIMIT_AS caps its address space, the model
mapping included, so it is the stricter of the two and a run it refuses
is named as refused, not run uncapped. The table names the cap each run
had."""

import resource
import subprocess

UNITS = {"K": 1 << 10, "M": 1 << 20, "G": 1 << 30}


def to_bytes(memory):
    """"8192M" (the MEMORY of the ladder) as a byte count."""
    return int(memory[:-1]) * UNITS[memory[-1]]


def scope_works():
    """Whether this machine runs a command in a user systemd scope."""
    try:
        argv = ["systemd-run", "--user", "--scope", "--quiet", "-p", "MemoryMax=64M", "true"]
        return subprocess.run(argv, capture_output=True, timeout=30).returncode == 0
    except (OSError, subprocess.TimeoutExpired):
        return False


def capped(argv, memory, scope):
    """(argv, preexec_fn, cap): `argv` held to `memory`, and the cap named."""
    if scope:
        wrap = ["systemd-run", "--user", "--scope", "--quiet", "-p", f"MemoryMax={memory}",
                "-p", "MemorySwapMax=0"]
        return wrap + argv, None, f"systemd scope MemoryMax={memory}, swap off"
    limit = to_bytes(memory)

    def address_space():
        resource.setrlimit(resource.RLIMIT_AS, (limit, limit))

    return argv, address_space, f"RLIMIT_AS={memory}"
