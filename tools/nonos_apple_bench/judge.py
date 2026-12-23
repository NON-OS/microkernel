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
"""What a run showed. Silence is a failure: a run passes only when init says
its spawns ended, when nothing on the panel says the kernel refused the
stage, stopped or trapped, and when the core is still in the kernel: nothing
runs at EL2 once the kernel is entered, so a core there took a trap no one
handles, which the panel cannot show."""

DONE = "[INIT] Capsules spawned"
REFUSALS = (
    "bootloader refused",
    "bootloader not checked",
    "capsule spawn incomplete",
    "KERNEL FATAL TRAP",
    "[FATAL]",
    "stopped here (status",
)


def judge(lines, alive, samples):
    """What is wrong with the run, or nothing."""
    bad = [f"the panel says: {line.strip()}" for line in lines if any(r in line for r in REFUSALS)]
    if not any(DONE in line for line in lines):
        bad.append(f"the panel does not say {DONE!r}; its last line: {lines[-1].strip() if lines else 'none'}")
    if not alive:
        bad.append("QEMU ended before the time of the run was over")
    elif not samples:
        bad.append("QEMU gave no registers of the core")
    bad += [f"the core left the kernel for EL{el}, at {pc:#x}" for pc, el in sorted(set(samples)) if el > 1]
    return bad
